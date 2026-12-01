use crate::ui::chat::state::ChatActionsHost;
use std::rc::Rc;

use gpui::{
    AnyElement, Context, Div, Entity, FontWeight, IntoElement, ParentElement, SharedString, Styled, Window,
    div,
};
pub use phoenix_chat_ui::menu_targets::{arm_menu_media, set_menu_item, set_menu_link, set_menu_media};
pub use phoenix_chat_ui::panels::*;
pub use phoenix_chat_ui::panels_view::{drop_overlay, jump_bar, new_messages_bar, overlays, thread_panel};
use phoenix_chat_ui::panels_view::{ChatPanelsHost, Zone};
use phoenix_chat_ui::thread_panel::ThreadHost;

use phoenix_chat_ui::favorites::apply_favorite;

use super::state::EmojiTarget;
use crate::{
    app::{PhoenixApp, format_time_short},
    model::Message,
    theme::z,
    ui::context_menu,
};

pub use phoenix_chat_ui::favorites::unicode_fav_key;

impl phoenix_chat_ui::favorites::FavoritesHost for PhoenixApp {
    fn favorites(cx: &gpui::App) -> Option<&phoenix_backend::types::pickers::Frecency> {
        cx.try_global::<crate::ui::pickers::Pickers>().and_then(|p| p.frecency.as_ref())
    }

    fn favorites_mut(cx: &mut gpui::App) -> Option<&mut phoenix_backend::types::pickers::Frecency> {
        if !cx.has_global::<crate::ui::pickers::Pickers>() {
            return None;
        }
        cx.global_mut::<crate::ui::pickers::Pickers>().frecency.as_mut()
    }

    fn set_favorite_expression(&mut self, req: crate::actions::ActionRequest, cx: &mut Context<Self>) {
        PhoenixApp::set_favorite_expression(self, req, cx)
    }
}

impl phoenix_chat_ui::favorites::ReactionPickerHost for PhoenixApp {
    fn reaction_choices(&self, cx: &mut Context<Self>) -> Vec<phoenix_chat_ui::favorites::ReactionChoice> {
        use crate::ui::pickers::grid::PickItem;
        crate::ui::pickers::grid::build(self, "", true, cx)
            .items
            .into_iter()
            .take(12)
            .map(|it| {
                let (token, emoji_id): (SharedString, _) = match &it {
                    PickItem::Unicode(ix) => (crate::ui::pickers::emoji::glyph(*ix).into(), None),
                    PickItem::Custom(em) => (em.token().into(), Some(em.id)),
                };
                phoenix_chat_ui::favorites::ReactionChoice { token, emoji_id, name: it.name() }
            })
            .collect()
    }
}

impl PhoenixApp {
    pub(crate) fn set_favorite_expression(&mut self, req: crate::actions::ActionRequest, cx: &mut Context<Self>) {
        apply_favorite::<Self>(&req, false, cx);
        let back = req.clone();
        self.action(req, cx, move |a, r, cx| {
            if let Err(e) = r {
                apply_favorite::<Self>(&back, true, cx);
                crate::ui::pickers::soundboard::refresh(a, cx);
                a.parity_toast(e.0, cx);
            }
            cx.notify();
        });
        cx.notify();
    }
}

impl phoenix_chat_ui::message_menu::MenuHost for PhoenixApp {
    fn menu_message(&self, channel: crate::model::Id, msg: crate::model::Id) -> Option<&Message> {
        self.messages.get(&channel).and_then(|x| x.msgs.iter().find(|x| x.id == msg))
    }

    fn menu_is_local(msg: &Message) -> bool {
        super::pending::is_local(msg)
    }

    fn menu_can_edit(&self, msg: &Message) -> bool {
        self.can_edit(msg)
    }

    fn menu_quick_reactions(&self, guild: Option<crate::model::Id>) -> Vec<phoenix_chat_ui::state::QuickReaction> {
        self.chat.quick_reactions_for(guild, self.backend.has_premium(), 4)
    }

    fn menu_app_items(&self, ch: crate::model::Id, id: crate::model::Id, cx: &mut Context<Self>) -> Vec<context_menu::MenuItem> {
        if self.sel.channel != Some(ch) {
            return Vec::new();
        }
        super::slash::ensure_loaded(self, cx);
        let e = cx.entity();
        super::slash::message_commands(self, cx)
            .into_iter()
            .map(|c| {
                let ee = e.clone();
                let icon = super::slash::app_icon(&c, 20.);
                let label: SharedString = c.name.clone().into();
                let run: context_menu::Handler = Rc::new(move |_, _, cx| {
                    let c = c.clone();
                    ee.update(cx, |a, cx| {
                        a.chat.menu = None;
                        super::slash::run_message_command(a, c, ch, id, cx)
                    })
                });
                context_menu::MenuItem::leading(label, icon, None, Some(run))
            })
            .collect()
    }

    fn menu_interaction_item(&self, id: crate::model::Id, e: &Entity<Self>) -> Option<context_menu::MenuItem> {
        use context_menu::MenuItem;
        let info = crate::commands::store::interaction_info(id)?;
        let installed = crate::t!("msg.interaction_installed", app = info.app_name.clone());
        let profile = |u: crate::model::Id| -> context_menu::Handler {
            let ee = e.clone();
            Rc::new(move |_, _, cx| ee.update(cx, |a, cx| a.open_profile_modal(u, cx)))
        };
        let mut sub = Vec::new();
        if let Some(g) = info.guild_owner.and_then(|g| self.guilds.iter().find(|x| x.id == g)) {
            let icon = crate::ui::invite::guild_icon(Some(&g.icon), &g.name, 18.);
            sub.push(MenuItem::leading(g.name.clone(), icon, Some(installed), None));
        } else if let Some(u) = info.user_owner.and_then(|u| self.users.get(&u)) {
            sub.push(MenuItem::leading(u.name.clone(), crate::ui::avatar(Some(u), 18.), Some(installed), Some(profile(u.id))));
        }
        if let Some(u) = info.user.as_ref() {
            let known = self.users.get(&u.id).unwrap_or(u);
            sub.push(MenuItem::leading(known.name.clone(), crate::ui::avatar(Some(known), 18.), Some(crate::t!("msg.interaction_triggered")), Some(profile(u.id))));
        }
        Some(MenuItem::submenu_with_icon(crate::t!("msg.view_interaction_info"), "info", sub))
    }

    fn menu_tail_items(&self, id: crate::model::Id, voice_file: Option<SharedString>, cx: &mut Context<Self>) -> Vec<context_menu::MenuItem> {
        let e = cx.entity();
        let target = phoenix_chat_ui::menu_targets::armed_item();
        let favorite = target.as_ref().and_then(|t| phoenix_chat_ui::favorites::favorite_item(&e, t, cx));
        let voice = voice_file.map(|url| {
            let ee = e.clone();
            context_menu::MenuItem::action(crate::t!("msg.save_voice_file"), Some(crate::icons::path("download")), move |_, _, cx| {
                let u = url.clone();
                ee.update(cx, |a, cx| {
                    a.chat.menu = None;
                    phoenix_menus_ui::host::MenusHost::save_image(a, u, cx)
                })
            })
        });
        phoenix_chat_ui::menu_targets::tail_items(phoenix_chat_ui::menu_targets::TailItems {
            developer_mode: self.prefs.synced.developer_mode,
            msg: id,
            target,
            favorite,
            voice,
            media: |url| crate::ui::extra_menus::image_items(&e, url),
            link: |url| crate::ui::extra_menus::native_link_items(&e, url),
        })
    }

    fn menu_close(&mut self) {
        self.chat.menu = None;
    }

    fn menu_retry_send(&mut self, ch: crate::model::Id, id: crate::model::Id, cx: &mut Context<Self>) {
        self.retry_send(ch, id, cx)
    }

    fn menu_discard_local(&mut self, ch: crate::model::Id, id: crate::model::Id, cx: &mut Context<Self>) {
        self.discard_local(ch, id, cx)
    }

    fn menu_react(&mut self, ch: crate::model::Id, id: crate::model::Id, emoji: SharedString, emoji_id: Option<crate::model::Id>, cx: &mut Context<Self>) {
        self.react_with(ch, id, emoji, emoji_id, cx)
    }

    fn menu_reaction_picker(&mut self, ch: crate::model::Id, id: crate::model::Id, cx: &mut Context<Self>) {
        self.open_emoji_picker(EmojiTarget::Reaction { channel: ch, msg: id }, cx)
    }

    fn menu_view_reactions(&mut self, ch: crate::model::Id, id: crate::model::Id, cx: &mut Context<Self>) {
        self.open_reactions(ch, id, 0, cx)
    }

    fn menu_reply(&mut self, id: crate::model::Id, window: &mut Window, cx: &mut Context<Self>) {
        self.start_reply(id, window, cx)
    }

    fn menu_create_thread(&mut self, ch: crate::model::Id, id: crate::model::Id, window: &mut Window, cx: &mut Context<Self>) {
        self.open_create_thread_from(ch, id, window, cx)
    }

    fn menu_pin(&mut self, ch: crate::model::Id, id: crate::model::Id, skip_confirm: bool, cx: &mut Context<Self>) {
        self.request_pin(ch, id, skip_confirm, cx)
    }

    fn menu_bookmark(&mut self, ch: crate::model::Id, id: crate::model::Id, cx: &mut Context<Self>) {
        self.save_message(ch, id, cx)
    }

    fn menu_custom_reminder(&mut self, ch: crate::model::Id, id: crate::model::Id, cx: &mut Context<Self>) {
        self.open_custom_reminder(ch, id, cx)
    }

    fn menu_mark_unread(&mut self, ch: crate::model::Id, id: crate::model::Id, cx: &mut Context<Self>) {
        self.mark_unread_from(ch, id, cx)
    }

    fn menu_configure(&mut self, guild: crate::model::Id, cx: &mut Context<Self>) {
        self.open_server_settings(guild, crate::ui::modals::server_settings::section_index("menu.gs.engagement"), cx)
    }

    fn menu_speaking(ch: crate::model::Id, id: crate::model::Id) -> bool {
        crate::tts::speaking(ch, id)
    }

    fn menu_toggle_speak(&mut self, ch: crate::model::Id, id: crate::model::Id, cx: &mut Context<Self>) {
        crate::tts::toggle_message(self, ch, id, cx)
    }

    fn menu_remove_reactions(&mut self, ch: crate::model::Id, id: crate::model::Id, emoji: Option<crate::model::Reaction>, cx: &mut Context<Self>) {
        self.remove_reactions(ch, id, emoji, cx)
    }

    fn menu_delete(&mut self, ch: crate::model::Id, id: crate::model::Id, skip_confirm: bool, cx: &mut Context<Self>) {
        self.request_delete(ch, id, skip_confirm, cx)
    }
}

impl ThreadHost for PhoenixApp {
    fn thread_add_reaction(&mut self, channel: crate::model::Id, msg: crate::model::Id, cx: &mut Context<Self>) {
        self.open_emoji_picker(EmojiTarget::Reaction { channel, msg }, cx)
    }

    fn thread_set_followed(&mut self, thread: crate::model::Id, follow: bool, cx: &mut Context<Self>) {
        if follow {
            self.join_thread(thread, crate::actions::thread::Place::ForumToolbar, cx);
        } else {
            self.leave_thread(thread, crate::actions::thread::Place::ForumToolbar, cx);
        }
    }

    fn thread_close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.close_thread_and_focus(window, cx)
    }

    fn thread_bell(thread: crate::model::Id, at: gpui::Point<gpui::Pixels>, window: &mut Window) {
        crate::ui::nav_menus::toggle_bell(thread, at, window)
    }

    fn thread_more(thread: crate::model::Id, at: gpui::Point<gpui::Pixels>, window: &mut Window) {
        crate::ui::thread_menu::open_at(thread, crate::actions::thread::Place::Sidebar, at, window)
    }
}

impl phoenix_chat_ui::bars::BarsHost for PhoenixApp {
    fn bar_time_short(ts: i64) -> SharedString {
        format_time_short(ts)
    }

    fn bar_day(ts: i64) -> SharedString {
        crate::app::format_day(ts)
    }

    fn bar_jump_to_first_unread(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.jump_to_first_unread(window, cx)
    }

    fn bar_mark_read(&mut self, cx: &mut Context<Self>) {
        PhoenixApp::mark_channel_read(self, cx)
    }

    fn bar_jump_to_message(&mut self, channel: crate::model::Id, msg: crate::model::Id, cx: &mut Context<Self>) {
        self.jump_to_message(channel, msg, cx)
    }

    fn bar_jump_to_present(&mut self, cx: &mut Context<Self>) {
        self.jump_to_present(cx)
    }
}

pub fn pins_popout(app: &PhoenixApp, cx: &mut Context<PhoenixApp>) -> Option<AnyElement> {
    crate::ui::inbox::pins_popout(app, cx)
}

pub fn track_drop(el: gpui::Stateful<Div>, zone: Zone) -> gpui::Stateful<Div> {
    phoenix_chat_ui::panels_view::track_drop::<PhoenixApp>(el, zone)
}

pub fn drop_ended() {
    super::file_drop::ended();
}

impl ChatPanelsHost for PhoenixApp {
    fn pan_author_name(&self, m: &Message, size: f32) -> AnyElement {
        let u = self.users.get(&m.author);
        let author_name: SharedString = m
            .author_nick
            .clone()
            .or_else(|| self.member_nick(m.author))
            .or_else(|| u.map(|u| u.display_name.clone()))
            .unwrap_or_else(|| crate::t!("common.unknown"));
        let (role_color, role_gradient) = self.author_role_style(m.author);
        crate::fonts::styled_name(div().text_size(z(size)).font_weight(FontWeight::MEDIUM).text_color(crate::theme::role_color(role_color)), u, false)
            .child(crate::fonts::role_name_text(author_name, u, size, self.sel.guild.is_some(), role_gradient, false))
            .into_any_element()
    }

    fn pan_confirm_delete(&mut self, cx: &mut Context<Self>) {
        self.confirm_delete(cx)
    }

    fn pan_confirm_pin(&mut self, cx: &mut Context<Self>) {
        self.confirm_pin(cx)
    }

    fn pan_forum_reaction(r: &crate::model::Reaction, thread: crate::model::Id, msg: crate::model::Id, cx: &mut Context<Self>) -> AnyElement {
        crate::ui::forum::card_reaction(r, false, thread, Some(msg), cx).into_any_element()
    }

    fn pan_default_emoji_token(id: Option<crate::model::Id>, name: &str) -> String {
        crate::ui::forum::default_emoji_token(id, name)
    }

    fn pan_drop_title(&self, channel: crate::model::Id, zone: Zone, cx: &gpui::App) -> Option<SharedString> {
        super::file_drop::title(self, channel, zone, cx)
    }

    fn pan_drag_moved(zone: Zone, inside: bool, shift: bool) -> bool {
        super::file_drop::drag_moved(zone, inside, shift)
    }

    fn pan_drag_start(zone: Zone) -> Option<std::time::Instant> {
        super::file_drop::drag_start(zone)
    }

    fn pan_shift_held() -> bool {
        super::file_drop::shift_held()
    }

    fn pan_drop_ended() {
        super::file_drop::ended()
    }

    fn pan_reduced_motion() -> bool {
        crate::ui::settings::effects::reduced_motion()
    }

    fn pan_drop_in_thread(&mut self, thread: crate::model::Id, paths: Vec<std::path::PathBuf>, direct: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.drop_in_thread(thread, paths, direct, window, cx)
    }
}
