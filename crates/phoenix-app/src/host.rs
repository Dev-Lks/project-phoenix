use std::sync::Arc;

use gpui::{AnyElement, Context, IntoElement, ParentElement, SharedString, Styled, Window};
pub use phoenix_host::{AppHost, Nav};

use crate::{
    app::PhoenixApp,
    actions::{ActionRequest, channel::Dest},
    commands::ParityRequest,
    backend::Backend,
    model::{Channel, Guild, Id, Presence, User},
    ui,
};

mod forum;
mod keybinds;
mod login;
mod rail;

impl AppHost for PhoenixApp {
    type Backend = dyn Backend;
    type Prefs = ui::settings::Prefs;
    type Settings = ui::settings::SettingsState;
    type Modal = crate::actions::Modal;
    type Chat = ui::chat::ChatState;

    fn backend(&self) -> &Arc<dyn Backend> {
        &self.backend
    }

    fn me(&self) -> &User {
        &self.me
    }

    fn user(&self, id: Id) -> Option<&User> {
        if id == self.me.id { Some(&self.me) } else { self.users.get(&id) }
    }

    fn guilds(&self) -> &[Guild] {
        &self.guilds
    }

    fn channel(&self, id: Id) -> Option<&Channel> {
        self.channels.get(&id)
    }

    fn presence_of(&self, user: Id) -> Presence {
        PhoenixApp::presence_of(self, user)
    }

    fn selected_guild(&self) -> Option<Id> {
        self.sel.guild
    }

    fn selected_channel(&self) -> Option<Id> {
        self.sel.channel
    }

    fn chat(&self) -> &ui::chat::ChatState {
        &self.chat
    }

    fn chat_mut(&mut self) -> &mut ui::chat::ChatState {
        &mut self.chat
    }

    fn synced(&self) -> &phoenix_backend::types::synced::SyncedSettings {
        &self.prefs.synced
    }

    fn local_prefs(&self) -> &phoenix_backend::types::local_prefs::LocalPrefs {
        &self.prefs.local
    }

    fn member_user(&self, guild: Option<Id>, user: Id) -> Option<std::borrow::Cow<'_, User>> {
        PhoenixApp::member_user(self, guild, user)
    }

    fn member_nick(&self, user: Id) -> Option<SharedString> {
        PhoenixApp::member_nick(self, user)
    }

    fn author_role_style(&self, user: Id) -> (Option<u32>, Option<phoenix_backend::role_gradient::RoleGradient>) {
        PhoenixApp::author_role_style(self, user)
    }

    fn author_role_dot(&self, user: Id) -> Option<(u32, Option<phoenix_backend::role_gradient::RoleGradient>)> {
        PhoenixApp::author_role_dot(self, user)
    }

    fn compose(&self) -> &phoenix_backend::state::compose::ComposeState {
        &self.composing
    }

    fn compose_mut(&mut self) -> &mut phoenix_backend::state::compose::ComposeState {
        &mut self.composing
    }

    fn side(&self) -> &phoenix_backend::state::side::SideState {
        &self.side
    }

    fn side_mut(&mut self) -> &mut phoenix_backend::state::side::SideState {
        &mut self.side
    }

    fn prefs(&self) -> &ui::settings::Prefs {
        &self.prefs
    }

    fn prefs_mut(&mut self) -> &mut ui::settings::Prefs {
        &mut self.prefs
    }

    fn settings(&self) -> Option<&ui::settings::SettingsState> {
        self.settings.as_ref()
    }

    fn settings_mut(&mut self) -> Option<&mut ui::settings::SettingsState> {
        self.settings.as_mut()
    }

    fn navigate(&mut self, to: Nav, cx: &mut Context<Self>) {
        match to {
            Nav::Home => self.select_guild(None, cx),
            Nav::Guild(g) => self.select_guild(Some(g), cx),
            Nav::Channel(c) => self.select_channel(c, cx),
            Nav::DirectMessage(u) => self.open_dm_with(u, cx),
            Nav::Profile(u) => self.open_profile_modal(u, cx),
            Nav::ProfileSettings => self.open_profile_settings(cx),
        }
    }

    fn toast(&mut self, msg: SharedString, cx: &mut Context<Self>) {
        self.parity_toast(msg, cx);
    }

    fn profile(&self, user: Id) -> Option<&phoenix_backend::types::presence::Profile> {
        self.people.profiles.get(&user)
    }

    fn profile_mut(&mut self, user: Id) -> Option<&mut phoenix_backend::types::presence::Profile> {
        self.people.profiles.get_mut(&user)
    }

    fn open_profile_modal_at(&mut self, user: Id, tab: u8, cx: &mut Context<Self>) {
        PhoenixApp::open_profile_modal_at(self, user, tab, cx);
    }

    fn call_mic_muted(&self) -> bool {
        self.vc.mic_muted || self.vc.deafened
    }

    fn call_self_video(&self) -> bool {
        ui::voice_panel::flags(self.me.id).video
    }

    fn toggle_call_mic(&mut self, cx: &mut Context<Self>) {
        self.vc.mic_muted = !self.vc.mic_muted;
        crate::voice::sync_self_state(self);
        cx.notify();
    }

    fn set_call_camera(&mut self, on: bool, cx: &mut Context<Self>) {
        ui::camera_preview::set_camera(self, on, cx);
    }

    fn toggle_call_audio_menu(&mut self, pos: gpui::Point<gpui::Pixels>, cx: &mut Context<Self>) {
        ui::voice_panel::toggle_call_audio_menu(pos);
        cx.notify();
    }

    fn call_audio_menu_open(&self) -> bool {
        ui::voice_panel::audio_menu_open(ui::voice_panel::Audio::Mic)
    }

    fn toggle_call_camera_menu(&mut self, pos: gpui::Point<gpui::Pixels>, cx: &mut Context<Self>) {
        ui::voice_panel::toggle_camera_menu(pos);
        cx.notify();
    }

    fn call_camera_menu_open(&self) -> bool {
        ui::voice_panel::camera_menu_open()
    }

    fn call_stream_live(&self) -> bool {
        ui::call_menus::stream_live(self)
    }

    fn toggle_go_live(&mut self, cx: &mut Context<Self>) {
        ui::go_live::toggle(self, cx);
    }

    fn call_tray_open(&self, more: bool) -> bool {
        ui::call_menus::opened() == Some(tray_menu(more))
    }

    fn toggle_call_tray(&mut self, more: bool, cx: &mut Context<Self>) {
        ui::call_menus::toggle(tray_menu(more));
        cx.notify();
    }

    fn call_tray_probe(&self, more: bool) -> gpui::AnyElement {
        use gpui::IntoElement as _;
        ui::call_menus::probe(tray_menu(more)).into_any_element()
    }

    fn open_call_activities(&mut self, cx: &mut Context<Self>) {
        ui::hover_icon::clicked(ui::call_view::call_key("call-activity"));
        ui::chat::app_launcher::open_activities(self, cx);
    }

    fn call_soundboard_button(&self, cx: &mut Context<Self>) -> gpui::AnyElement {
        ui::pickers::soundboard::call_button(self, cx)
    }

    fn call_volume_control(&self, user: Id, stream: bool, cx: &mut Context<Self>) -> gpui::AnyElement {
        ui::chat::voice_message::call_volume(user, stream, cx)
    }

    fn open_call_popout(&mut self, cx: &mut Context<Self>) {
        let app_entity = cx.entity();
        cx.defer(move |cx| ui::call_popout::open(app_entity, cx));
        cx.notify();
    }

    fn invite_to_voice(&mut self, cx: &mut Context<Self>) {
        let Some(ch) = self.vc.voice_channel else { return };
        match self.channels.get(&ch).and_then(|c| c.guild) {
            Some(g) => self.open_invite_to(g, Some(ch), cx),
            None => self.open_add_to_dm(ch, cx),
        }
    }

    fn call_hangup_disconnects(&self) -> bool {
        ui::go_live::HangupAction::current(self).disconnects()
    }

    fn call_hangup_icon(&self) -> SharedString {
        ui::go_live::HangupAction::current(self).icon()
    }

    fn call_hangup_label(&self) -> SharedString {
        ui::go_live::HangupAction::current(self).label()
    }

    fn run_call_hangup(&mut self, cx: &mut Context<Self>) {
        ui::go_live::HangupAction::current(self).run(self, cx);
    }

    fn watch_call_stream(&mut self, key: String, _cx: &mut Context<Self>) {
        drop(self.backend.voice_control(crate::voice::VoiceControl::WatchStream(key)));
    }

    fn toggle_call_stream_mute(&mut self, owner: Id) {
        ui::call_view::toggle_stream_mute(owner);
    }

    fn open_call_tile_menu(user: Id, guild: Option<Id>, pos: gpui::Point<gpui::Pixels>, window: &mut gpui::Window) {
        ui::user_menu::open_tile(user, guild, pos, window);
    }

    fn call_tile_menu_open() -> bool {
        ui::user_menu::is_open()
    }

    fn action_toast(&mut self, req: ActionRequest, ok: Option<SharedString>, cx: &mut Context<Self>) {
        PhoenixApp::action_toast(self, req, ok, cx);
    }

    fn close_modal(&mut self, cx: &mut Context<Self>) {
        crate::actions::close_modal();
        cx.notify();
    }

    fn open_modal(&mut self, modal: crate::actions::Modal, window: Option<&mut Window>, cx: &mut Context<Self>) {
        crate::actions::open_modal(modal, window);
        cx.notify();
    }

    fn modal_open(&self) -> bool {
        crate::actions::with_modal(|m| m.is_some())
    }

    fn open_settings(&mut self, cx: &mut Context<Self>) {
        ui::settings::open(self, cx);
    }

    fn start_edit(&mut self, msg: Id, window: &mut Window, cx: &mut Context<Self>) {
        PhoenixApp::start_edit(self, msg, window, cx);
    }

    fn delete_message(&mut self, msg: Id, cx: &mut Context<Self>) {
        PhoenixApp::delete_message(self, msg, cx);
    }

    fn copy_message_text(&mut self, channel: Id, msg: Id, cx: &mut Context<Self>) {
        PhoenixApp::copy_message_text(self, channel, msg, cx);
    }

    fn copy_message_link(&mut self, channel: Id, msg: Id, cx: &mut Context<Self>) {
        PhoenixApp::copy_message_link(self, channel, msg, cx);
    }

    fn open_forward(&mut self, channel: Id, msg: Id, cx: &mut Context<Self>) {
        PhoenixApp::open_forward(self, channel, msg, cx);
    }

    fn open_thread_form(&mut self, channel: Id, msg: Id, cx: &mut Context<Self>) {
        PhoenixApp::open_thread_form(self, channel, msg, cx);
    }

    fn remind_message(&mut self, channel: Id, msg: Id, due_unix: u64, cx: &mut Context<Self>) {
        PhoenixApp::remind_message(self, channel, msg, due_unix, cx);
    }

    fn report_message(&mut self, channel: Id, msg: Id, cx: &mut Context<Self>) {
        PhoenixApp::report_message(self, channel, msg, cx);
    }

    fn toggle_channel_pin(&mut self, channel: Id, cx: &mut Context<Self>) {
        PhoenixApp::toggle_channel_pin(self, channel, cx);
    }

    fn move_channel(&mut self, guild: Id, channel: Id, dest: Dest, cx: &mut Context<Self>) {
        PhoenixApp::move_channel(self, guild, channel, dest, cx);
    }

    fn move_category(&mut self, guild: Id, category: Id, last: bool, cx: &mut Context<Self>) {
        PhoenixApp::move_category(self, guild, category, last, cx);
    }

    fn open_server_settings(&mut self, guild: Id, section: usize, cx: &mut Context<Self>) {
        PhoenixApp::open_server_settings(self, guild, section, cx);
    }

    fn open_server_profile(&mut self, guild: Id, cx: &mut Context<Self>) {
        PhoenixApp::open_server_profile(self, guild, cx);
    }

    fn open_voice_chat(&mut self, channel: Id, cx: &mut Context<Self>) {
        PhoenixApp::open_voice_chat(self, channel, cx);
    }

    fn open_call_ui(&mut self, user: Id, cx: &mut Context<Self>) {
        PhoenixApp::open_call_ui(self, user, cx);
    }

    fn toggle_ignore(&mut self, user: Id, cx: &mut Context<Self>) {
        PhoenixApp::toggle_ignore(self, user, cx);
    }

    fn report_user(&mut self, user: Id, guild: Option<Id>, cx: &mut Context<Self>) {
        PhoenixApp::report_user(self, user, guild, cx);
    }

    fn open_nitro_home(&mut self, cx: &mut Context<Self>) {
        self.settings = None;
        self.open_home_view(crate::ui::home::data::HomeView::Nitro, cx);
    }

    fn open_nitro_settings(&mut self, cx: &mut Context<Self>) {
        crate::ui::settings::view::go_to_page(self, crate::ui::settings::Page::Nitro, cx);
    }

    fn open_subscriptions_settings(&mut self, cx: &mut Context<Self>) {
        crate::ui::settings::view::go_to_page(self, crate::ui::settings::Page::Subscriptions, cx);
    }

    fn open_gift_nitro(&mut self, recipient: Option<Id>, cx: &mut Context<Self>) {
        PhoenixApp::open_gift_nitro(self, recipient, cx);
    }

    fn connect_account(&mut self, kind: &str, cx: &mut Context<Self>) {
        crate::ui::settings::connections::connect(self, kind, cx);
    }

    fn preview_sound(&self, name: &str) {
        crate::sounds::preview(name);
    }

    fn local_prefs_changed(&mut self, cx: &mut Context<Self>) {
        crate::ui::settings::local_prefs_changed(self, cx);
    }

    fn voice_channel(&self) -> Option<Id> {
        self.vc.voice_channel
    }

    fn voice(&self) -> &crate::voice::VoiceUi {
        &self.voice
    }

    fn own_stream_pending(&self) -> bool {
        crate::voice::call::own_stream_pending()
    }

    fn join_voice(&mut self, channel: Option<Id>, cx: &mut Context<Self>) {
        PhoenixApp::join_voice(self, channel, cx);
    }

    fn open_create_event(&mut self, guild: Id, cx: &mut Context<Self>) {
        PhoenixApp::open_create_event(self, guild, cx);
    }

    fn inline_markdown(&self, src: &str, base: gpui::Hsla, weight: gpui::FontWeight, font_px: f32, custom: bool) -> gpui::AnyElement {
        ui::emoji_text::inline_markdown(self, src, base, weight, font_px, custom)
    }

    fn save_settings(&mut self, patch: ui::settings::SettingsPatch, cx: &mut Context<Self>) {
        ui::settings::save(self, patch, cx);
    }

    fn parity_toast_request(&mut self, req: ParityRequest, ok: Option<SharedString>, cx: &mut Context<Self>) {
        self.parity_request(req, cx, move |a, r, cx| match r {
            Ok(_) => {
                if let Some(ok) = ok {
                    a.parity_toast(ok, cx)
                }
            }
            Err(e) => a.parity_toast(e.0, cx),
        });
    }

    fn self_presence(&self) -> Presence {
        self.presence
    }

    fn custom_status(&self) -> Option<&SharedString> {
        self.people.custom_status.as_ref()
    }

    fn activities(&self, user: Id) -> Option<&[crate::presence::Activity]> {
        self.people.activities.get(&user).map(|v| v.as_slice())
    }

    fn self_avatar(&self, size: f32, deco_key: u64) -> AnyElement {
        ui::avatar_with_status_speaking(
            Some(&self.me),
            size,
            self.presence,
            crate::theme::c(crate::theme::Palette::BG_SECONDARY_ALT),
            ui::avatar_deco::source(Some(&self.me), Some(deco_key)),
            false,
            ui::voice_panel::self_speaking_ring(self),
        )
        .into_any_element()
    }

    fn styled_user_name(&self, user: Id, font_px: f32) -> AnyElement {
        let u = AppHost::user(self, user);
        let name = u.map(|u| u.display_name.clone()).unwrap_or_default();
        crate::fonts::styled_name(gpui::div().text_ellipsis(), u, false).child(ui::emoji_text::label(name, font_px)).into_any_element()
    }

    fn self_sub_text(&self) -> Option<AnyElement> {
        ui::members::self_sub_text(self).map(|r| r.into_any_element())
    }

    fn status_text(&self, text: SharedString, font_px: f32) -> AnyElement {
        ui::emoji_text::status_label(text, font_px)
    }

    fn account_nameplate(&self, h: f32) -> Option<AnyElement> {
        ui::nameplate::layer(&self.me, h, ui::nameplate::Place::Account, false, false)
    }

    fn self_audio_controls(&self, cx: &mut Context<Self>) -> AnyElement {
        ui::sidebar::self_audio_controls(self, cx).into_any_element()
    }

    fn toggle_status_picker(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        PhoenixApp::toggle_status_picker(self, window, cx)
    }

    fn avatar_hover_guard(&self, key: u64) -> AnyElement {
        ui::avatar_deco::guard(key)
    }

    fn set_avatar_hover(key: u64, on: bool, cx: &mut gpui::App) -> bool {
        ui::avatar_deco::set_hover(key, on, cx)
    }

    fn avatar_hover_key(kind: u8, id: u64) -> u64 {
        ui::avatar_deco::hover_key(kind, id)
    }

    fn hover_roll(&self, key: u64, line: f32, rest: AnyElement, hovered: AnyElement) -> gpui::Div {
        ui::states::hover_roll(key, line, rest, hovered)
    }

    fn stream_key(&self, owner: Id) -> Option<String> {
        ui::call_view::stream_key(self, owner)
    }

    fn call_view_active(&self) -> bool {
        ui::call_view::active(self)
    }

    fn call_popout_open(&self) -> bool {
        ui::call_popout::is_open()
    }

    fn user_video_disabled(&self, user: Id) -> bool {
        crate::voice::prefs::prefs().lock().user(user).video_disabled
    }
}

impl phoenix_menus_ui::host::MenusHost for PhoenixApp {
    fn channel_guild(&self, channel: Id) -> Option<Id> {
        PhoenixApp::channel_guild(self, channel)
    }

    fn copy_image(&mut self, url: SharedString, cx: &mut Context<Self>) {
        PhoenixApp::copy_image(self, url, cx);
    }

    fn save_image(&mut self, url: SharedString, cx: &mut Context<Self>) {
        PhoenixApp::save_image(self, url, cx);
    }

    fn save_file_as(&mut self, url: SharedString, name: String, cx: &mut Context<Self>) {
        PhoenixApp::save_file_as(self, url, name, cx);
    }

    fn confirm_remove_friend(&mut self, user: Id, cx: &mut Context<Self>) {
        PhoenixApp::confirm_remove_friend(self, user, cx);
    }

    fn confirm_block(&mut self, user: Id, cx: &mut Context<Self>) {
        PhoenixApp::confirm_block(self, user, cx);
    }

    fn insert_mention(&mut self, raw: String, window: &mut Window, cx: &mut Context<Self>) {
        ui::chat::rich_input::insert_mention(self, raw, window, cx);
    }

    fn open_role_settings(&mut self, guild: Id, role: u64, cx: &mut Context<Self>) {
        PhoenixApp::open_role_settings(self, guild, role, cx);
    }

    fn open_gdm_cleanup(&mut self, cx: &mut Context<Self>) {
        PhoenixApp::open_gdm_cleanup(self, cx);
    }

    fn open_changelog(&mut self, cx: &mut Context<Self>) {
        if let Some(s) = self.settings.as_mut() {
            s.show_changelog = true;
        }
        crate::updater::spawn_changelog(cx);
        cx.notify();
    }

    fn open_shop(&mut self, cx: &mut Context<Self>) {
        self.open_home_view(ui::home::data::HomeView::Shop, cx);
    }

    fn wishlist_add_nitro(&mut self, cx: &mut Context<Self>) {
        self.blocked_write(crate::actions::guard::GuardedWrite::wishlist_add_sku(ui::extra_menus::NITRO_SKU), cx);
    }

    fn set_wishlist_public(&mut self, wishlist: &str, public: bool, cx: &mut Context<Self>) {
        self.blocked_write(crate::actions::guard::GuardedWrite::wishlist_visibility(wishlist, public), cx);
    }

    fn cached_user(&self, id: Id) -> Option<&User> {
        self.users.get(&id)
    }

    fn member_roles(&self, guild: Id, user: Id) -> Vec<Id> {
        self.members.get(&guild).and_then(|m| m.iter().find(|m| m.user == user)).map(|m| m.roles.clone()).unwrap_or_default()
    }

    fn guild_roles(&self, guild: Id) -> &[crate::model::Role] {
        self.roles.get(&guild).map(Vec::as_slice).unwrap_or_default()
    }

    fn set_member_role(&mut self, guild: Id, user: Id, role: Id, add: bool, cx: &mut Context<Self>) {
        PhoenixApp::set_member_role(self, guild, user, role, add, cx);
    }

    fn open_full_profile(&mut self, user: Id, cx: &mut Context<Self>) {
        self.open_profile_modal(user, cx);
    }

    fn open_invite_people(&mut self, guild: Id, cx: &mut Context<Self>) {
        PhoenixApp::open_invite_people(self, guild, cx);
    }

    fn shop_look_item(&self, e: &gpui::Entity<Self>, user: Id) -> Option<ui::context_menu::MenuItem> {
        ui::shop_look::menu_item(self, e, user)
    }

    fn user_ignored(&self, user: Id) -> bool {
        crate::actions::user::is_ignored(user)
    }

    fn request_ignore(&mut self, user: Id, cx: &mut Context<Self>) {
        PhoenixApp::request_ignore(self, user, cx);
    }

    fn user_blocked(&self, user: Id) -> bool {
        self.nav.relationship(user).is_some_and(|r| r.kind == ui::home::data::RelationshipKind::Blocked)
    }

    fn unblock_user(&mut self, user: Id, cx: &mut Context<Self>) {
        self.relationship_action(user, ui::home::data::RelAction::Remove, cx);
    }

    fn soundboard_settings_section(&self) -> usize {
        ui::modals::server_settings::section_index("menu.gs.soundboard")
    }

    fn sound_url(&self, sound: Id) -> String {
        crate::voice::soundboard::sound_url(sound)
    }

    fn set_boost_bar(&mut self, guild: Id, on: bool, cx: &mut Context<Self>) {
        let edit = phoenix_api::rest::guild_server::SafetyEdit { premium_progress_bar_enabled: Some(on), ..Default::default() };
        ui::server_pages::write(self, phoenix_api::rest::guild_server::ServerCall::EditSafety { guild: ui::server_pages::sf(guild), edit }, None, cx);
    }
}

fn tray_menu(more: bool) -> ui::call_menus::TrayMenu {
    if more { ui::call_menus::TrayMenu::More } else { ui::call_menus::TrayMenu::Streams }
}
