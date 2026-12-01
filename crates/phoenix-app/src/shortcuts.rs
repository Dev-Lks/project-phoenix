use std::cell::RefCell;

use gpui::{App, ClipboardItem, Context, InteractiveElement, IntoElement, KeyBinding, Stateful, actions};

pub mod escape;
pub mod message;

pub use phoenix_desktop::shortcuts::*;

use crate::{
    app::{CONTEXT, PhoenixApp},
    model::{ChannelKind, Id},
    ui,
};

actions!(
    phoenix_shortcuts,
    [
        ToggleHelp,
        PrevChannel,
        NextChannel,
        PrevUnread,
        NextUnread,
        PrevMention,
        NextMention,
        PrevGuild,
        NextGuild,
        ToggleLastGuild,
        HistoryBack,
        HistoryForward,
        ToggleInbox,
        TogglePins,
        UploadFile,
        FocusSearch,
        ToggleMute,
        ToggleDeafen,
        ToggleEmoji,
        ToggleGif,
        ToggleSticker,
        PageUp,
        PageDown,
        ChatTop,
        ChatBottom,
        JumpOldestUnread,
        MarkServerRead,
        CreateGuild,
        CreateGroupDm,
        CopyChannelLink,
        GetHelp,
        MarkInboxRead,
        CallDm,
        JumpToCall,
        CreateThread,
        RecordVoiceMessage,
        ToggleSoundboard,
        ZoomIn,
        ZoomOut,
        ZoomReset,
        ToggleFullscreen,
        QuickSwitcherAlt,
        JumpToPresent,
        ToggleAllCategories,
        JumpToVoiceGuild,
        Quit,
    ]
);

const COMPOSER: Option<&str> = Some("Composer > Input");

pub fn bind_keys(cx: &mut App) {
    let ctx = Some(CONTEXT);
    cx.on_action(|_: &Quit, cx| escape::quit_app(cx));
    cx.bind_keys([
        KeyBinding::new(QUIT_KEY, Quit, None),
        KeyBinding::new(platform_keys("ctrl-/"), ToggleHelp, ctx),
        KeyBinding::new(platform_keys("ctrl-shift-/"), ToggleHelp, ctx),
        KeyBinding::new("alt-up", PrevChannel, ctx),
        KeyBinding::new("alt-down", NextChannel, ctx),
        KeyBinding::new("alt-shift-up", PrevUnread, ctx),
        KeyBinding::new("alt-shift-down", NextUnread, ctx),
        KeyBinding::new(platform_keys("ctrl-shift-alt-up"), PrevMention, ctx),
        KeyBinding::new(platform_keys("ctrl-shift-alt-down"), NextMention, ctx),
        KeyBinding::new(platform_keys("ctrl-alt-up"), PrevGuild, ctx),
        KeyBinding::new(platform_keys("ctrl-shift-["), PrevGuild, ctx),
        KeyBinding::new(platform_keys("ctrl-shift-tab"), PrevGuild, ctx),
        KeyBinding::new(platform_keys("ctrl-alt-down"), NextGuild, ctx),
        KeyBinding::new(platform_keys("ctrl-shift-]"), NextGuild, ctx),
        KeyBinding::new(platform_keys("ctrl-tab"), NextGuild, ctx),
        KeyBinding::new(platform_keys("ctrl-alt-right"), ToggleLastGuild, ctx),
        KeyBinding::new("alt-left", HistoryBack, ctx),
        KeyBinding::new("alt-right", HistoryForward, ctx),
        KeyBinding::new(platform_keys("ctrl-i"), ToggleInbox, ctx),
        KeyBinding::new(platform_keys("ctrl-p"), TogglePins, ctx),
        KeyBinding::new(platform_keys("ctrl-shift-u"), UploadFile, ctx),
        KeyBinding::new(platform_keys("ctrl-f"), FocusSearch, ctx),
        KeyBinding::new(platform_keys("ctrl-shift-f"), FocusSearch, ctx),
        KeyBinding::new(platform_keys("ctrl-shift-m"), ToggleMute, ctx),
        KeyBinding::new(platform_keys("ctrl-shift-d"), ToggleDeafen, ctx),
        KeyBinding::new(platform_keys("ctrl-e"), ToggleEmoji, ctx),
        KeyBinding::new(platform_keys("ctrl-g"), ToggleGif, ctx),
        KeyBinding::new(platform_keys("ctrl-s"), ToggleSticker, ctx),
        KeyBinding::new("pageup", PageUp, COMPOSER),
        KeyBinding::new("pagedown", PageDown, COMPOSER),
        KeyBinding::new("shift-pageup", JumpOldestUnread, COMPOSER),
        KeyBinding::new("shift-pagedown", JumpToPresent, COMPOSER),
        KeyBinding::new("pageup", PageUp, ctx),
        KeyBinding::new("pagedown", PageDown, ctx),
        KeyBinding::new(platform_keys("ctrl-home"), ChatTop, ctx),
        KeyBinding::new(platform_keys("ctrl-end"), ChatBottom, ctx),
        KeyBinding::new("shift-pageup", JumpOldestUnread, ctx),
        KeyBinding::new("shift-escape", MarkServerRead, ctx),
        KeyBinding::new(platform_keys("ctrl-shift-n"), CreateGuild, ctx),
        KeyBinding::new(platform_keys("ctrl-shift-t"), CreateGroupDm, ctx),
        KeyBinding::new(platform_keys("ctrl-shift-l"), CopyChannelLink, ctx),
        KeyBinding::new(platform_keys("ctrl-shift-h"), GetHelp, ctx),
        KeyBinding::new("f1", GetHelp, ctx),
        KeyBinding::new(platform_keys("ctrl-shift-e"), MarkInboxRead, ctx),
        KeyBinding::new(platform_keys("ctrl-'"), CallDm, ctx),
        KeyBinding::new(platform_keys("ctrl-shift-'"), CallDm, ctx),
        KeyBinding::new(platform_keys("ctrl-shift-alt-v"), JumpToCall, ctx),
        KeyBinding::new(platform_keys("ctrl-shift-alt-n"), CreateThread, ctx),
        KeyBinding::new("alt-r", RecordVoiceMessage, ctx),
        KeyBinding::new(platform_keys("ctrl-shift-b"), ToggleSoundboard, ctx),
        KeyBinding::new(platform_keys("ctrl-="), ZoomIn, ctx),
        KeyBinding::new(platform_keys("ctrl-+"), ZoomIn, ctx),
        KeyBinding::new(platform_keys("ctrl-shift-="), ZoomIn, ctx),
        KeyBinding::new(platform_keys("ctrl-shift-+"), ZoomIn, ctx),
        KeyBinding::new(platform_keys("ctrl--"), ZoomOut, ctx),
        KeyBinding::new(platform_keys("ctrl-shift--"), ZoomOut, ctx),
        KeyBinding::new(platform_keys("ctrl-0"), ZoomReset, ctx),
        KeyBinding::new(platform_keys("ctrl-shift-0"), ZoomReset, ctx),
        KeyBinding::new(platform_keys("ctrl-à"), ZoomReset, ctx),
        KeyBinding::new("f11", ToggleFullscreen, ctx),
        KeyBinding::new(platform_keys("ctrl-t"), QuickSwitcherAlt, ctx),
        KeyBinding::new("shift-pagedown", JumpToPresent, ctx),
        KeyBinding::new(platform_keys("ctrl-shift-a"), ToggleAllCategories, ctx),
        KeyBinding::new(platform_keys("ctrl-alt-left"), JumpToVoiceGuild, ctx),
    ]);
}

#[derive(Default)]
struct State {
    help_open: bool,
    keys: Option<gpui::Subscription>,
    app: Option<gpui::WeakEntity<PhoenixApp>>,
    window: Option<gpui::AnyWindowHandle>,
    history: History,
    last_guild: Option<Id>,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::default();
}

fn with<R>(f: impl FnOnce(&mut State) -> R) -> R {
    STATE.with(|s| f(&mut s.borrow_mut()))
}

pub fn main_app() -> Option<gpui::Entity<PhoenixApp>> {
    with(|s| s.app.clone())?.upgrade()
}

pub fn is_main_window(window: &gpui::Window) -> bool {
    with(|s| s.window) == Some(window.window_handle())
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

pub fn open_help() {
    with(|s| s.help_open = true);
}

pub fn help_open() -> bool {
    with(|s| s.help_open)
}

pub fn on_escape() -> bool {
    with(|s| std::mem::take(&mut s.help_open))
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
                with(|s| s.last_guild = Some(g));
                None
            }
            None => match with(|s| s.last_guild) {
                Some(g) => Some(g),
                None => return,
            },
        };
        self.select_guild(target, cx);
    }

    pub(crate) fn history_step(&mut self, back: bool, cx: &mut Context<Self>) {
        let to = with(|s| if back { s.history.back() } else { s.history.forward() });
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
    with(|s| {
        s.window = Some(handle);
        s.app = Some(me);
    });
    crate::keybinds::listen(cx);
    crate::keybinds::sync_global(app);
    if let Some(ch) = app.sel.channel {
        with(|s| s.history.visit(ch));
    }
    if let Some(g) = app.sel.guild {
        with(|s| s.last_guild = Some(g));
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
        with(|s| s.help_open = !s.help_open);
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
        with(|s| s.help_open = false);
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
    fn zoom_shortcuts_match_the_client() {
        let cx = gpui::TestAppContext::single();
        cx.update(|cx| {
            bind_keys(cx);
            for (k, name) in [("ctrl-=", "ZoomIn"), ("ctrl-+", "ZoomIn"), ("ctrl--", "ZoomOut"), ("ctrl-0", "ZoomReset")] {
                let ks = gpui::Keystroke::parse(k).unwrap();
                let keymap = cx.key_bindings();
                let keymap = keymap.borrow();
                let hit = keymap.bindings().find(|b| b.keystrokes().len() == 1 && b.keystrokes()[0].inner().modifiers == ks.modifiers && b.keystrokes()[0].inner().key == ks.key);
                let hit = hit.unwrap_or_else(|| panic!("{k} not bound"));
                assert!(hit.action().name().ends_with(name), "{k} -> {}", hit.action().name());
            }
        });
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

    #[test]
    fn client_only_binds_are_wired() {
        let cx = gpui::TestAppContext::single();
        cx.update(|cx| {
            bind_keys(cx);
            for (k, name) in [
                ("ctrl-t", "QuickSwitcherAlt"),
                ("shift-pagedown", "JumpToPresent"),
                ("ctrl-shift-a", "ToggleAllCategories"),
                ("ctrl-alt-left", "JumpToVoiceGuild"),
                ("ctrl-shift-tab", "PrevGuild"),
                ("ctrl-tab", "NextGuild"),
                ("f1", "GetHelp"),
            ] {
                let ks = gpui::Keystroke::parse(k).unwrap();
                let keymap = cx.key_bindings();
                let keymap = keymap.borrow();
                let hit = keymap.bindings().find(|b| b.keystrokes().len() == 1 && b.keystrokes()[0].inner().modifiers == ks.modifiers && b.keystrokes()[0].inner().key == ks.key);
                let hit = hit.unwrap_or_else(|| panic!("{k} not bound"));
                assert!(hit.action().name().ends_with(name), "{k} -> {}", hit.action().name());
            }
        });
    }
}
