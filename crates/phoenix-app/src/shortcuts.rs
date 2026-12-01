use std::cell::RefCell;

use gpui::{App, ClipboardItem, Context, InteractiveElement, IntoElement, Stateful};

pub mod escape;
pub mod message;

pub use phoenix_desktop::keymap::{self, *};
pub use phoenix_desktop::shortcuts::*;

use crate::{
    app::{CONTEXT, PhoenixApp},
    model::{ChannelKind, Id},
    ui,
};

pub fn bind_keys(cx: &mut App) {
    phoenix_desktop::keymap::bind_quit::<PhoenixApp>(cx);
    phoenix_desktop::keymap::bind_keys(cx, CONTEXT);
}

thread_local! {
    static STATE: RefCell<State> = RefCell::default();
}

#[derive(Default)]
struct State {
    keys: Option<gpui::Subscription>,
    app: Option<gpui::WeakEntity<PhoenixApp>>,
}

fn with<R>(f: impl FnOnce(&mut State) -> R) -> R {
    STATE.with(|s| f(&mut s.borrow_mut()))
}

pub fn main_app() -> Option<gpui::Entity<PhoenixApp>> {
    with(|s| s.app.clone())?.upgrade()
}

impl PhoenixApp {
    pub fn open_support(&mut self, window: &mut gpui::Window, cx: &mut Context<Self>) {
        if support_is_joined(self.guilds.iter().map(|g| g.id)) {
            self.go_to_invite(SUPPORT_GUILD, Some(SUPPORT_CHANNEL), cx);
            return;
        }
        self.open_add_server(window, cx);
        ui::add_server::set_step(ui::add_server::Step::Join);
        if let Some(input) = self.nav.invite_input.clone() {
            input.update(cx, |s, cx| {
                s.set_value(SUPPORT_INVITE, window, cx);
                s.focus(window, cx);
            });
            self.preview_invite(cx);
        } else {
            cx.open_url(SUPPORT_INVITE);
        }
        cx.notify();
    }
}

fn texty(kind: ChannelKind) -> bool {
    !matches!(kind, ChannelKind::Voice | ChannelKind::Stage | ChannelKind::Category)
}

impl PhoenixApp {
    fn shortcut_channels(&self) -> Vec<Id> {
        let Some(g) = self.sel.guild else { return self.dms.clone() };
        let ok = |id: &Id| {
            self.channels.get(id).is_some_and(|c| c.guild == Some(g) && (texty(c.kind) || self.vc.voice_channel == Some(*id)))
        };
        let rows: Vec<Id> = self
            .lists.sidebar_rows
            .iter()
            .filter_map(|r| match r {
                crate::app::SidebarRow::Channel(id) | crate::app::SidebarRow::Thread(id) => Some(*id),
                _ => None,
            })
            .filter(ok)
            .collect();
        if rows.is_empty() { self.guild_channels.get(&g).into_iter().flatten().copied().filter(ok).collect() } else { rows }
    }

    fn shortcut_rail(&self) -> Vec<Option<Id>> {
        let guilds: Vec<Id> = self.guilds.iter().map(|g| g.id).collect();
        let folders: Vec<Vec<Id>> = self.nav.folders.iter().map(|f| f.guilds.clone()).collect();
        rail_order(&guilds, &folders)
    }

    fn shortcut_all_channels(&self) -> Vec<Id> {
        let mut out = Vec::new();
        for g in self.shortcut_rail() {
            match g {
                _ if g == self.sel.guild => out.extend(self.shortcut_channels()),
                None => out.extend(self.dms.iter().copied()),
                Some(g) => out.extend(
                    self.guild_channels.get(&g).into_iter().flatten().copied().filter(|id| self.channels.get(id).is_some_and(|c| texty(c.kind))),
                ),
            }
        }
        out
    }

    fn goto_channel(&mut self, id: Id, cx: &mut Context<Self>) {
        self.open_channel_chat(id, cx);
        cx.notify();
    }

    fn step_channel(&mut self, step: i32, cx: &mut Context<Self>) {
        if let Some(id) = cycle(&self.shortcut_channels(), self.sel.channel, step) {
            self.goto_channel(id, cx);
        }
    }

    fn step_unread(&mut self, step: i32, mentions_only: bool, cx: &mut Context<Self>) {
        let list = self.shortcut_all_channels();
        let pred = |id: Id| {
            self.channels.get(&id).is_some_and(|c| if mentions_only { c.mentions > 0 } else { (c.unread && !c.muted) || c.mentions > 0 })
        };
        if let Some(id) = seek(&list, self.sel.channel, step, pred) {
            self.goto_channel(id, cx);
        }
    }

    fn step_guild(&mut self, step: i32, cx: &mut Context<Self>) {
        if let Some(g) = cycle(&self.shortcut_rail(), Some(self.sel.guild), step) {
            self.select_guild(g, cx);
        }
    }

    fn toggle_last_guild(&mut self, cx: &mut Context<Self>) {
        let target = match self.sel.guild {
            Some(g) => {
                keymap::set_last_guild(g);
                None
            }
            None => match keymap::last_guild() {
                Some(g) => Some(g),
                None => return,
            },
        };
        self.select_guild(target, cx);
    }

    pub(crate) fn history_step(&mut self, back: bool, cx: &mut Context<Self>) {
        let to = keymap::history_step(back);
        if let Some(id) = to.filter(|id| self.channels.contains_key(id)) {
            self.goto_channel(id, cx);
        }
    }

    fn page(&mut self, up: bool, window: &mut gpui::Window, cx: &mut Context<Self>) {
        let reduced = ui::settings::effects::reduced_motion();
        ui::chat::page_scroll::page(&self.lists.message_list, up, cx.entity_id(), window, reduced);
    }

    fn toggle_all_categories(&mut self, cx: &mut Context<Self>) {
        let Some(g) = self.sel.guild else { return };
        let cats: Vec<Id> = self
            .guild_channels
            .get(&g)
            .into_iter()
            .flatten()
            .copied()
            .filter(|c| self.channels.get(c).is_some_and(|c| c.kind == ChannelKind::Category))
            .collect();
        if collapse_all_target(&cats, &self.side.collapsed) {
            self.side.collapsed.extend(cats);
        } else {
            for c in &cats {
                self.side.collapsed.remove(c);
            }
        }
        self.rebuild_sidebar();
        self.save_nav_prefs();
        cx.notify();
    }

    fn jump_to_voice_guild(&mut self, cx: &mut Context<Self>) {
        let Some(v) = self.vc.voice_channel else { return };
        let guild = self.channels.get(&v).and_then(|c| c.guild);
        if self.sel.guild != guild || self.side.favorites_view {
            self.select_guild(guild, cx);
        }
        if let Some(ix) = self.lists.sidebar_rows.iter().position(|r| matches!(r, crate::app::SidebarRow::Channel(id) if *id == v)) {
            self.lists.sidebar_list.scroll_to_reveal_item(ix + 1);
        }
        cx.notify();
    }

    fn copy_channel_link(&self, cx: &mut Context<Self>) {
        let Some(ch) = self.sel.channel else { return };
        let guild = self.channels.get(&ch).and_then(|c| c.guild).map_or("@me".to_string(), |g| g.0.to_string());
        cx.write_to_clipboard(ClipboardItem::new_string(format!("https://discord.com/channels/{guild}/{}", ch.0)));
    }
}

pub fn handlers(app: &PhoenixApp, root: Stateful<gpui::Div>, window: &gpui::Window, cx: &mut Context<PhoenixApp>) -> Stateful<gpui::Div> {
    let handle = window.window_handle();
    let me = cx.entity().downgrade();
    keymap::set_main_window(handle);
    with(|s| s.app = Some(me));
    crate::keybinds::listen(cx);
    crate::keybinds::sync_global(app);
    if let Some(ch) = app.sel.channel {
        keymap::visit(ch);
    }
    if let Some(g) = app.sel.guild {
        keymap::set_last_guild(g);
    }
    if with(|s| s.keys.is_none()) {
        let weak = cx.entity().downgrade();
        let sub = cx.intercept_keystrokes(move |ev, window, cx| {
            if ui::pickers::take_routed() {
                return;
            }
            if is_main_window(window) && ui::context_menu::on_key(&ev.keystroke, window, cx) {
                cx.stop_propagation();
                return;
            }
            let ks = &ev.keystroke;
            if is_main_window(window)
                && ks.key == "c"
                && (ks.modifiers.control || ks.modifiers.platform)
                && !ks.modifiers.shift
                && !ks.modifiers.alt
                && ui::chat::selection::copy(cx)
            {
                cx.stop_propagation();
                return;
            }
            let Some(app) = weak.upgrade() else { return };
            app.update(cx, |app, cx| {
                if app.shortcut_keystroke(&ev.keystroke, window, cx) {
                    cx.stop_propagation();
                }
            });
        });
        with(|s| s.keys = Some(sub));
    }
    use ui::pickers::{EmojiTarget, Tab};
    root.on_action(cx.listener(|_, _: &ToggleHelp, _, cx| {
        keymap::toggle_help();
        cx.notify();
    }))
    .on_action(cx.listener(|a, _: &PrevChannel, _, cx| a.step_channel(-1, cx)))
    .on_action(cx.listener(|a, _: &NextChannel, _, cx| a.step_channel(1, cx)))
    .on_action(cx.listener(|a, _: &PrevUnread, _, cx| a.step_unread(-1, false, cx)))
    .on_action(cx.listener(|a, _: &NextUnread, _, cx| a.step_unread(1, false, cx)))
    .on_action(cx.listener(|a, _: &PrevMention, _, cx| a.step_unread(-1, true, cx)))
    .on_action(cx.listener(|a, _: &NextMention, _, cx| a.step_unread(1, true, cx)))
    .on_action(cx.listener(|a, _: &PrevGuild, _, cx| a.step_guild(-1, cx)))
    .on_action(cx.listener(|a, _: &NextGuild, _, cx| a.step_guild(1, cx)))
    .on_action(cx.listener(|a, _: &ToggleLastGuild, _, cx| a.toggle_last_guild(cx)))
    .on_action(cx.listener(|a, _: &HistoryBack, _, cx| a.history_step(true, cx)))
    .on_action(cx.listener(|a, _: &HistoryForward, _, cx| a.history_step(false, cx)))
    .on_action(cx.listener(|a, _: &ToggleInbox, _, cx| a.toggle_inbox(cx)))
    .on_action(cx.listener(|a, _: &TogglePins, _, cx| a.toggle_pins(cx)))
    .on_action(cx.listener(|a, _: &UploadFile, _, cx| {
        if a.sel.channel.is_some() {
            a.prompt_attach(cx)
        }
    }))
    .on_action(cx.listener(|a, _: &FocusSearch, w, cx| ui::search::open(a, w, cx)))
    .on_action(cx.listener(|a, _: &ToggleMute, _, cx| {
        a.vc.mic_muted = !a.vc.mic_muted;
        crate::voice::sync_self_state(a);
        cx.notify();
    }))
    .on_action(cx.listener(|a, _: &ToggleDeafen, _, cx| {
        a.vc.deafened = !a.vc.deafened;
        crate::voice::sync_self_state(a);
        cx.notify();
    }))
    .on_action(cx.listener(|a, _: &ToggleEmoji, w, cx| ui::pickers::toggle(a, Tab::Emoji, EmojiTarget::Composer, w, cx)))
    .on_action(cx.listener(|a, _: &ToggleGif, w, cx| ui::pickers::toggle(a, Tab::Gif, EmojiTarget::Composer, w, cx)))
    .on_action(cx.listener(|a, _: &ToggleSticker, w, cx| ui::pickers::toggle(a, Tab::Sticker, EmojiTarget::Composer, w, cx)))
    .on_action(cx.listener(|a, _: &PageUp, w, cx| a.page(true, w, cx)))
    .on_action(cx.listener(|a, _: &PageDown, w, cx| a.page(false, w, cx)))
    .on_action(cx.listener(|a, _: &ChatTop, w, cx| {
        let reduced = ui::settings::effects::reduced_motion();
        ui::chat::page_scroll::to_top(&a.lists.message_list, cx.entity_id(), w, reduced);
    }))
    .on_action(cx.listener(|a, _: &ChatBottom, _, cx| {
        ui::chat::page_scroll::stop();
        a.jump_to_present(cx);
    }))
    .on_action(cx.listener(|a, _: &JumpOldestUnread, _, cx| {
        if let Some((ch, msg)) = a.chat.unread_marker {
            a.jump_to_message(ch, msg, cx);
        }
    }))
    .on_action(cx.listener(|a, _: &MarkServerRead, _, cx| a.mark_server_read_shortcut(cx)))
    .on_action(cx.listener(|a, _: &CreateGuild, w, cx| a.open_join_server(w, cx)))
    .on_action(cx.listener(|a, _: &CreateGroupDm, _, cx| {
        if a.screen == crate::app::Screen::Login {
            crate::ui::login::toggle_token(a, cx);
        } else {
            a.open_group_dm_picker(cx);
        }
    }))
    .on_action(cx.listener(|a, _: &CopyChannelLink, _, cx| a.copy_channel_link(cx)))
    .on_action(cx.listener(|a, _: &MarkInboxRead, _, cx| a.mark_inbox_read(cx)))
    .on_action(cx.listener(|a, _: &CallDm, _, cx| a.call_current_dm(cx)))
    .on_action(cx.listener(|a, _: &JumpToCall, _, cx| a.jump_to_call(cx)))
    .on_action(cx.listener(|a, _: &CreateThread, w, cx| a.create_thread_shortcut(w, cx)))
    .on_action(cx.listener(|a, _: &ZoomIn, _, cx| ui::settings::update_local(a, |p| p.zoom = zoom_step(p.zoom, 1), cx)))
    .on_action(cx.listener(|a, _: &ZoomOut, _, cx| ui::settings::update_local(a, |p| p.zoom = zoom_step(p.zoom, -1), cx)))
    .on_action(cx.listener(|a, _: &ZoomReset, _, cx| ui::settings::update_local(a, |p| p.zoom = ZOOM_DEFAULT, cx)))
    .on_action(cx.listener(|_, _: &ToggleFullscreen, w, _| w.toggle_fullscreen()))
    .on_action(cx.listener(|a, _: &RecordVoiceMessage, _, cx| crate::ui::chat::voice_message::start(a, cx)))
    .on_action(cx.listener(|a, _: &ToggleSoundboard, w, cx| {
        if a.vc.voice_channel.is_some() {
            crate::ui::pickers::soundboard::toggle(a, w, cx);
        }
    }))
    .on_action(cx.listener(|a, _: &GetHelp, w, cx| a.open_support(w, cx)))
    .on_action(cx.listener(|a, _: &QuickSwitcherAlt, w, cx| a.open_switcher(w, cx)))
    .on_action(cx.listener(|a, _: &JumpToPresent, w, cx| {
        a.escape_stack(w, cx);
        cx.notify();
    }))
    .on_action(cx.listener(|a, _: &ToggleAllCategories, _, cx| a.toggle_all_categories(cx)))
    .on_action(cx.listener(|a, _: &JumpToVoiceGuild, _, cx| a.jump_to_voice_guild(cx)))
}

pub fn render_help(_app: &PhoenixApp, window: &mut gpui::Window, cx: &mut Context<PhoenixApp>) -> Option<gpui::AnyElement> {
    if !help_open() {
        return None;
    }
    crate::ui::easter::preload();
    if crate::ui::easter::demon_active() {
        return crate::ui::easter::render_demon(window, cx);
    }
    if crate::ui::easter::arrows_animating() {
        window.request_animation_frame();
    }
    let entity = cx.entity().downgrade();
    let close: ui::modal::Action = std::rc::Rc::new(move |_, cx| {
        keymap::close_help();
        let _ = entity.update(cx, |_, cx| cx.notify());
    });
    Some(ui::modal::frame("shortcuts-modal", close, help_card(window, crate::ui::easter::arrows().into_any_element())))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn support_goes_to_the_channel_only_for_members() {
        assert!(support_is_joined([Id(1), SUPPORT_GUILD].into_iter()));
        assert!(!support_is_joined([Id(1), Id(2)].into_iter()));
        assert!(!support_is_joined(std::iter::empty()));
        assert_eq!(crate::ui::home::data::invite_code(SUPPORT_INVITE).as_deref(), Some("uF3wtckHkN"));
    }

    #[test]
    fn every_listed_key_is_bound() {
        let cx = gpui::TestAppContext::single();
        cx.update(|cx| {
            bind_keys(cx);
            crate::app::bind_keys(cx);
            for s in SHORTCUTS {
                for k in s.keys {
                    let ks = gpui::Keystroke::parse(k).unwrap();
                    let keymap = cx.key_bindings();
                    let keymap = keymap.borrow();
                    assert!(
                        keymap.bindings().any(|b| b.keystrokes().len() == 1 && b.keystrokes()[0].inner().modifiers == ks.modifiers && b.keystrokes()[0].inner().key == ks.key),
                        "{k} not bound"
                    );
                }
            }
        });
    }
}
