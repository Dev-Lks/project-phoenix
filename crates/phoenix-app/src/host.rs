use std::sync::Arc;

use gpui::{AnyElement, Context, IntoElement, ParentElement, SharedString, Styled, Window, prelude::FluentBuilder};
pub use phoenix_host::{AppHost, Nav};

use crate::{
    app::PhoenixApp,
    actions::{ActionRequest, channel::Dest},
    commands::ParityRequest,
    backend::Backend,
    model::{Channel, Guild, Id, Presence, User},
    ui,
};

impl AppHost for PhoenixApp {
    type Backend = dyn Backend;
    type Prefs = ui::settings::Prefs;
    type Settings = ui::settings::SettingsState;
    type Modal = crate::actions::Modal;
    type Chat = ui::chat::ChatState;
    type Inbox = phoenix_inbox_ui::state::InboxState;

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

    fn channel_guild(&self, channel: Id) -> Option<Id> {
        PhoenixApp::channel_guild(self, channel)
    }

    fn find_channel(&self, channel: Id) -> Option<&Channel> {
        self.channels.get(&channel).or_else(|| self.nav.find_thread(channel))
    }

    fn guild_nick(&self, guild: Option<Id>, user: Id) -> Option<SharedString> {
        PhoenixApp::member_nick_in(self, guild, user)
    }

    fn author_role_style_in(&self, guild: Option<Id>, user: Id) -> (Option<u32>, Option<crate::ui::role_gradient::RoleGradient>) {
        PhoenixApp::author_role_style_in(self, guild, user)
    }

    fn dm_label(&self, channel: Id) -> SharedString {
        ui::search::dm_label(self, channel)
    }

    fn channel_kind_svg(&self, kind: crate::model::ChannelKind) -> SharedString {
        ui::sidebar::channel_icon(kind).path()
    }

    fn format_timestamp_full(&self, ts: i64) -> SharedString {
        crate::app::format_time_full(ts)
    }

    fn jump_to_message(&mut self, channel: Id, msg: Id, cx: &mut Context<Self>) {
        PhoenixApp::jump_to_message(self, channel, msg, cx);
    }

    fn focus_chat_composer(&self, window: &mut Window, cx: &mut Context<Self>) {
        PhoenixApp::focus_chat_composer(self, window, cx);
    }

    fn message_extras(&self, msg: &crate::model::Message, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let entity = cx.entity();
        ui::chat::list_message::body(self, &entity, msg, None, cx)
    }

    fn markdown_highlighted(&self, text: &str, msg: Id, query: &str, cx: &mut Context<Self>) -> AnyElement {
        let hl = crate::search_highlight::Highlighter::new(query, false);
        ui::components::markdown_highlighted(self, text, &cx.entity(), msg, &hl)
    }

    fn role_name_label(&self, shown: SharedString, user: Option<&User>, size: f32, in_guild: bool, gradient: Option<crate::ui::role_gradient::RoleGradient>) -> AnyElement {
        crate::fonts::role_name_text(shown, user, size, in_guild, gradient, false)
    }

    fn author_badges(&self, guild: Option<Id>, user: Id, author: Option<&User>) -> Vec<AnyElement> {
        let mut out = Vec::new();
        if let Some(tg) = author.and_then(|u| u.tag.clone()) {
            out.push(ui::chat::server_tag_chip(&tg, false).into_any_element());
        }
        if let Some(icon) = self.author_role_icon_in(guild, user) {
            out.push(ui::chat::role_icon(icon).into_any_element());
        }
        if author.is_some_and(|u| u.bot) {
            out.push(ui::chat::bot_tag(author).into_any_element());
        }
        out
    }

    fn avatar_deco(&self, user: Option<&User>, size: f32) -> Option<AnyElement> {
        ui::avatar_deco::source(user, None).map(|src| ui::avatar_deco::layer(src, size).into_any_element())
    }

    fn reply_placeholder(&self, msg: &crate::model::Message, preview_empty: bool) -> (Option<&'static str>, Option<AnyElement>) {
        let (key, trailing) = ui::chat::reply_placeholder(self, msg.reply_ref.as_deref(), msg.reply_voice, preview_empty);
        (key, trailing.map(ui::call_toasts::themed_trailing_icon))
    }

    fn open_user_click(&self, user: Id, channel: Id, cx: &mut Context<Self>) -> phoenix_host::ClickHandler {
        Box::new(ui::chat::message_ext::open_user(&cx.entity(), user, channel))
    }

    fn open_search_result_menu(&mut self, msg: &crate::model::Message, pos: gpui::Point<gpui::Pixels>, window: &mut Window, _cx: &mut Context<Self>) {
        self.chat.search_menu_msg = Some(msg.clone());
        let link = ui::chat::mention::any_hovered_link(msg.id);
        let target = ui::extra_menus::Target::SearchResult {
            channel: msg.channel,
            msg: msg.id,
            author: msg.author,
            pinned: msg.pinned,
            kind: ui::chat::panels::wire_type(msg),
            link,
        };
        ui::extra_menus::open(target, pos, window);
    }

    fn adopt_search_threads(&mut self, page: &crate::ui::search::SearchPage, cx: &mut Context<Self>) {
        ui::search::adopt_threads(self, page, cx);
    }

    fn open_search_filters(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        ui::search_filters::open(self, window, cx);
    }

    fn search_filters_modal(&self, window: &Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        ui::search_filters::render(self, window, cx)
    }

    fn inbox(&self) -> &Self::Inbox {
        &self.parity.inbox
    }

    fn inbox_mut(&mut self) -> &mut Self::Inbox {
        &mut self.parity.inbox
    }

    fn jump_from_inbox(&mut self, channel: Id, msg: Id, cx: &mut Context<Self>) {
        PhoenixApp::jump_from_inbox(self, channel, msg, cx);
    }

    fn channel_glyph(&self, channel: Id) -> &'static str {
        let ch = AppHost::find_channel(self, channel);
        let kind = ch.map_or(crate::model::ChannelKind::Text, |c| c.kind);
        let locked = self.nav.extras.get(&channel).is_some_and(|e| e.locked);
        let rules = ch.is_some_and(|c| ui::sidebar::is_rules_channel(self, c));
        ui::sidebar::channel_icon_override(kind, rules, locked).unwrap_or(match kind {
            crate::model::ChannelKind::Voice => "speaker",
            crate::model::ChannelKind::Announcement => "megaphone",
            crate::model::ChannelKind::Forum => "forum",
            crate::model::ChannelKind::Stage => "stage",
            _ => "hash",
        })
    }

    fn unread_badge(&self, count: u32) -> AnyElement {
        ui::badge(count).into_any_element()
    }

    fn system_message(&self, msg: &crate::model::Message, cx: &mut Context<Self>) -> Option<AnyElement> {
        ui::chat::list_message::system(self, &cx.entity(), msg)
    }

    fn message_body(&self, msg: &crate::model::Message, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let entity = cx.entity();
        let text = (!ui::chat::list_message::hides_text(self, msg)).then(|| {
            gpui::div()
                .text_size(crate::theme::z(16.))
                .line_height(crate::theme::z(22.))
                .text_color(crate::theme::c(crate::theme::tok(crate::theme::generated::idx::TEXT_DEFAULT)))
                .child(ui::components::markdown_in(self, &msg.content, &entity, msg.id))
                .into_any_element()
        });
        ui::chat::list_message::body(self, &entity, msg, text, cx)
    }

    fn author_role_dot_in(&self, guild: Option<Id>, user: Id) -> Option<(u32, Option<crate::ui::role_gradient::RoleGradient>)> {
        PhoenixApp::author_role_dot_in(self, guild, user)
    }

    fn role_dot(&self, id: gpui::ElementId, color: u32, gradient: Option<crate::ui::role_gradient::RoleGradient>) -> AnyElement {
        ui::role_dot::role_dot(id, color, gradient, false, crate::theme::z(20.)).into_any_element()
    }

    fn member_server_tag(&self, user: Id, author: Option<&User>) -> Option<AnyElement> {
        let tag = if user == self.me.id { self.me.tag.clone() } else { author.and_then(|u| u.tag.clone()) };
        tag.map(|t| ui::members::server_tag(&t).ml(crate::theme::z(2.)).mr(crate::theme::z(4.)).into_any_element())
    }

    fn role_icon(&self, guild: Option<Id>, user: Id) -> Option<AnyElement> {
        self.author_role_icon_in(guild, user).map(|icon| ui::chat::role_icon(icon).into_any_element())
    }

    fn bot_tag_chip(&self, user: Option<&User>, flush: bool) -> AnyElement {
        ui::chat::bot_tag(user).when(flush, |d| d.ml_0()).into_any_element()
    }

    fn reply_server_tag(&self, tag: &(SharedString, Option<SharedString>)) -> AnyElement {
        ui::chat::server_tag_chip(tag, true).opacity(0.64).into_any_element()
    }

    fn reply_preview_text(&self, text: &str) -> SharedString {
        crate::richtext::preview_with_mentions(&crate::markdown::parse(text, &self.resolver())).0.into()
    }

    fn emoji_text_label(&self, text: SharedString, size: f32) -> AnyElement {
        ui::emoji_text::label_with_custom(text, size).into_any_element()
    }
}

impl phoenix_nav_ui::rail_host::RailHost for PhoenixApp {
    fn rail_entries(&self) -> Vec<phoenix_nav_ui::rail_host::RailEntry> {
        ui::server_bar::rail_entries(self)
    }

    fn guild_media(&self, guild: Id) -> ui::server_bar::MediaState {
        self.guilds.iter().find(|g| g.id == guild).map(|g| ui::server_bar::guild_media(self, g)).unwrap_or_default()
    }

    fn folder_media(&self, guilds: &[Id]) -> ui::server_bar::MediaState {
        let gs: Vec<&Guild> = guilds.iter().filter_map(|id| self.guilds.iter().find(|g| g.id == *id)).collect();
        ui::server_bar::folder_media(self, &gs)
    }

    fn dm_media(&self, dm: Id) -> ui::server_bar::MediaState {
        ui::server_bar::dm_media(self, dm)
    }

    fn guild_tooltip(&self, guild: Id) -> ui::server_bar::GuildTooltipState {
        self.guilds.iter().find(|g| g.id == guild).map(|g| ui::server_bar::collect_guild_tooltip(self, g)).unwrap_or_default()
    }

    fn guild_features(&self, guild: Id) -> Vec<String> {
        self.backend.guild_features(guild)
    }

    fn rail_dms(&self) -> Vec<Id> {
        ui::server_bar::unread_dm_ids(self)
    }

    fn dm_a11y_label(&self, name: &str, mentions: u32, unread: bool) -> SharedString {
        ui::a11y::channel(ui::a11y::Kind::Dm, name, &ui::a11y::ChannelInfo { mentions, unread, ..Default::default() })
    }

    fn home_pending(&self) -> u32 {
        self.nav.pending_requests() + self.nav.message_requests.len() as u32
    }

    fn home_label(&self) -> SharedString {
        ui::server_bar::home_label(self)
    }

    fn home_click(&mut self, cx: &mut Context<Self>) {
        ui::server_bar::on_home_click(self, cx)
    }

    fn favorites_enabled(&self) -> bool {
        ui::favorites::enabled(self)
    }

    fn favorites_badge(&self) -> (bool, u32) {
        ui::favorites::badge(self)
    }

    fn favorites_voice_users(&self) -> Vec<Id> {
        ui::favorites::voice_users(self)
    }

    fn open_favorites(&mut self, cx: &mut Context<Self>) {
        ui::favorites::open(self, cx)
    }

    fn discovery_open(&self) -> bool {
        ui::discovery::current().is_some()
    }

    fn open_discovery(&mut self, _: &mut Context<Self>) {
        ui::discovery::open(ui::discovery::Tab::Servers)
    }

    fn hover_guild(&mut self, guild: Id, cx: &mut Context<Self>) {
        crate::history_ui::hover_guild(self, guild, cx)
    }

    fn toggle_folder(&mut self, id: u64, cx: &mut Context<Self>) {
        PhoenixApp::toggle_folder(self, id, cx)
    }

    fn open_join_server(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        PhoenixApp::open_join_server(self, window, cx)
    }

    fn drop_on_rail(&mut self, src: ui::rail_dnd::RailNode, at: Option<ui::rail_dnd::RailDrop>, cx: &mut Context<Self>) {
        PhoenixApp::drop_on_rail(self, src, at, cx)
    }

    fn guild_banner(&self, guild: Id) -> Option<String> {
        self.nav.banners.get(&guild).cloned()
    }

    fn sidebar_scrolled(&self) -> f32 {
        let top = self.lists.sidebar_list.logical_scroll_top();
        if top.item_ix > 0 { f32::MAX } else { f32::from(top.offset_in_item) }
    }

    fn guild_menu_open(&self) -> bool {
        self.nav.guild_menu
    }

    fn toggle_guild_menu(&mut self, _: &mut Context<Self>) {
        self.nav.guild_menu = !self.nav.guild_menu;
    }

    fn open_switcher(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        PhoenixApp::open_switcher(self, window, cx)
    }

    fn open_invite_people(&mut self, guild: Id, cx: &mut Context<Self>) {
        PhoenixApp::open_invite_people(self, guild, cx)
    }

    fn home_view(&self) -> phoenix_home_ui::state::HomeView {
        self.nav.home
    }

    fn message_request_count(&self) -> u32 {
        self.nav.message_requests.len() as u32
    }

    fn pending_friend_requests(&self) -> u32 {
        self.nav.pending_requests()
    }

    fn premium_tier2(&self) -> bool {
        self.backend.premium_tier2()
    }

    fn quest_row(&self) -> phoenix_nav_ui::dm_list::QuestRow {
        let e = ui::quests_page::sidebar_entry(self.nav.quest_onboarding_dismissed);
        phoenix_nav_ui::dm_list::QuestRow {
            onboarding: e.onboarding,
            hero_badge: e.hero_badge,
            hero: e.hero.map(|h| phoenix_nav_ui::dm_list::QuestHero { image: h.image, tooltip: h.tooltip }),
        }
    }

    fn mark_quest_hero_seen() {
        ui::quests_page::mark_hero_seen()
    }

    fn open_home_view(&mut self, view: phoenix_home_ui::state::HomeView, cx: &mut Context<Self>) {
        PhoenixApp::open_home_view(self, view, cx)
    }

    fn stub(&mut self, what: &str, cx: &mut Context<Self>) {
        PhoenixApp::stub(self, what, cx)
    }

    fn dm_more_open() -> bool {
        ui::extra_menus::opened() == Some(ui::extra_menus::Target::DmMore)
    }

    fn open_dm_more(pos: gpui::Point<gpui::Pixels>, window: &mut Window) {
        ui::extra_menus::open(ui::extra_menus::Target::DmMore, pos, window)
    }

    fn open_group_dm_picker(&mut self, cx: &mut Context<Self>) {
        PhoenixApp::open_group_dm_picker(self, cx)
    }

    fn nav_thread(&self, id: Id) -> Option<&Channel> {
        self.nav.find_thread(id)
    }

    fn thread_unread(&self, id: Id) -> (bool, u32) {
        ui::sidebar::thread_unread(self, id)
    }

    fn emoji_label(text: SharedString, font_px: f32) -> gpui::AnyElement {
        ui::emoji_text::label(text, font_px)
    }

    fn toggle_category(&mut self, id: Id, cx: &mut Context<Self>) {
        PhoenixApp::toggle_category_saved(self, id, cx)
    }

    fn select_thread(&mut self, id: Id, cx: &mut Context<Self>) {
        PhoenixApp::select_thread(self, id, cx)
    }

    fn open_create_channel(&mut self, guild: Id, parent: Option<Id>, kind: crate::model::ChannelKind, cx: &mut Context<Self>) {
        PhoenixApp::open_create_channel(self, guild, parent, kind, cx)
    }

    fn channel_row_parts(&self, entity: &gpui::Entity<Self>, id: Id) -> Option<phoenix_nav_ui::channel_row::ChannelRowParts> {
        ui::sidebar::channel_row_parts(self, entity, id)
    }

    fn set_row_avatar_hover(id: Id, hovered: bool, cx: &mut gpui::App) -> bool {
        ui::avatar_deco::set_hover(ui::avatar_deco::hover_key(4, id.0), hovered, cx)
    }

    fn hover_channel(&mut self, id: Id, cx: &mut Context<Self>) {
        crate::history_ui::hover_channel(self, id, cx)
    }

    fn preload_channel(&mut self, id: Id, cx: &mut Context<Self>) {
        crate::history_ui::preload(self, id, cx)
    }

    fn select_channel(&mut self, id: Id, cx: &mut Context<Self>) {
        PhoenixApp::select_channel(self, id, cx)
    }

    fn open_invite_to(&mut self, guild: Id, channel: Option<Id>, cx: &mut Context<Self>) {
        PhoenixApp::open_invite_to(self, guild, channel, cx)
    }

    fn open_channel_settings(&mut self, id: Id, cx: &mut Context<Self>) {
        PhoenixApp::open_channel_settings(self, id, cx)
    }

    fn open_voice_status(&mut self, id: Id, cx: &mut Context<Self>) {
        PhoenixApp::open_voice_status(self, id, cx)
    }

    fn open_rail_menu(target: phoenix_nav_ui::rail_host::RailMenu, pos: gpui::Point<gpui::Pixels>, window: &mut Window) {
        use phoenix_nav_ui::rail_host::RailMenu;
        let t = match target {
            RailMenu::Guild(g) => ui::nav_menus::Target::Guild(g),
            RailMenu::Folder(f) => ui::nav_menus::Target::Folder(f),
            RailMenu::Favorites => ui::nav_menus::Target::Favorites,
            RailMenu::Channel(c) => ui::nav_menus::Target::Channel(c),
            RailMenu::Thread(c) => ui::nav_menus::Target::Thread(c),
        };
        ui::nav_menus::open(t, pos, window)
    }
}

impl phoenix_login_ui::host::LoginHost for PhoenixApp {
    fn login(&self) -> &crate::auth::LoginForm {
        &self.login
    }

    fn login_mut(&mut self) -> &mut crate::auth::LoginForm {
        &mut self.login
    }

    fn login_ui(&self) -> &crate::auth::LoginUi {
        &self.login_ui
    }

    fn login_ui_mut(&mut self) -> &mut crate::auth::LoginUi {
        &mut self.login_ui
    }

    fn login_action(&mut self, action: phoenix_login_ui::host::LoginAction, window: &mut Window, cx: &mut Context<Self>) {
        use crate::auth::{self, gate};
        use phoenix_login_ui::host::LoginAction as A;
        match action {
            A::Submit => self.submit_login(window, cx),
            A::ReturnToLogin => self.return_to_login(window, cx),
            A::RestoreAccount => self.restore_account(window, cx),
            A::RetryQr => auth::retry_qr(self, cx),
            A::MfaBack => auth::go_back(self, cx),
            A::MfaSlide(slide) => auth::set_slide(self, slide, cx),
            A::MfaSubmit => auth::submit_mfa(self, cx),
            A::MfaWebauthn => auth::webauthn(self, cx),
            A::MfaResendSms => auth::send_sms(self, false, cx),
            A::PhoneResend => gate::resend(self, cx),
            A::PhoneCancel => gate::cancel_phone(self, cx),
            A::CloseSuspended => gate::close_suspended(self, window, cx),
            A::LoadHub => gate::load_hub(self, cx),
            A::ToggleList(list) => gate::toggle(self, list, cx),
            A::More(list, total) => gate::more(self, list, total, cx),
            A::OpenDetail(id) => gate::open_detail(self, id, cx),
            A::CloseDetail => gate::close_detail(self, cx),
            A::CloseAppeal => gate::close_appeal(self, cx),
            A::LetUsKnow => gate::let_us_know(self, window, cx),
            A::AppealNext => gate::appeal_next(self, cx),
            A::AppealBack => gate::appeal_back(self, cx),
            A::SelectSignal(signal) => gate::select_signal(self, signal, window, cx),
            A::ToggleNote => gate::toggle_note(self, cx),
            A::AddAccount => self.add_account(cx),
            A::AddAccountBack => ui::modals::add_account::back(self, cx),
            A::AddAccountClose => ui::modals::add_account::close(self, cx),
            A::SwitchTo(id) => {
                crate::actions::close_modal();
                self.switch_account(id, cx);
            }
            A::LeaveDemo => {
                crate::actions::close_modal();
                self.leave_demo(cx);
            }
            A::LogOut => {
                let fut = self.backend.forget_account(self.me.id.0);
                cx.spawn(async move |_, _| {
                    let _ = fut.await;
                })
                .detach();
                crate::actions::close_modal();
                self.logout(cx);
            }
        }
    }

    fn standing_card(&self, state: u64) -> gpui::AnyElement {
        use gpui::IntoElement as _;
        use ui::settings::nested::{Standing, standing_card};
        standing_card(Standing::from_state(state), None).into_any_element()
    }

    fn scanned_avatar(&self, url: &str, size: f32) -> gpui::AnyElement {
        use gpui::IntoElement as _;
        ui::members::mobile_avatar_at(ui::avatar_ref(crate::model::ImageRef::Url(url.to_owned().into()), size), size).into_any_element()
    }

    fn time_ago(&self, secs: i64) -> String {
        ui::settings::sessions::from_now(secs)
    }

    fn accounts(&self) -> phoenix_login_ui::accounts::AccountsProps {
        phoenix_login_ui::accounts::AccountsProps {
            me: self.users.get(&self.me.id).cloned(),
            name: SharedString::from(self.me.name.to_string()),
            demo_id: crate::demo_account::ID,
            demo_shown: crate::demo_account::shown(),
            demo_active: crate::demo_account::active(),
            demo_parked: crate::demo_account::parked_id().is_some(),
            targets: crate::demo_account::targets(self.me.id.0),
            saved: crate::saved_accounts::load().len(),
        }
    }

    fn demo_badge(&self) -> gpui::AnyElement {
        use gpui::IntoElement as _;
        crate::demo_account::badge().into_any_element()
    }
}

fn tray_menu(more: bool) -> ui::call_menus::TrayMenu {
    if more { ui::call_menus::TrayMenu::More } else { ui::call_menus::TrayMenu::Streams }
}

impl phoenix_forum_ui::ForumHost for PhoenixApp {
    fn thread_guild(&self, thread: Id) -> Option<Id> {
        self.nav.find_thread(thread).and_then(|c| c.guild)
    }

    fn thread_unread(&self, thread: Id) -> bool {
        ui::sidebar::thread_unread(self, thread).0
    }

    fn author_style_in(&self, guild: Option<Id>, user: Id) -> (Option<u32>, Option<ui::role_gradient::RoleGradient>) {
        self.author_role_style_in(guild, user)
    }

    fn role_name(&self, name: gpui::SharedString, user: Option<&crate::model::User>, size: f32, in_guild: bool, gradient: Option<ui::role_gradient::RoleGradient>) -> gpui::AnyElement {
        crate::fonts::role_name_text(name, user, size, in_guild, gradient, false)
    }

    fn unread_label(&self, thread: u64, message_count: u32, unread: bool) -> Option<String> {
        crate::discord_backend::forum_unreads::label(thread, message_count, unread)
    }

    fn reply_preview(&self, text: &gpui::SharedString) -> gpui::SharedString {
        ui::chat::reply_preview_text(self, text)
    }

    fn favorite_item(&self, entity: &gpui::Entity<Self>, channel: Id) -> ui::context_menu::MenuItem {
        crate::actions::channel::favorite_item(self, entity, channel)
    }

    fn mute_thread_for(&mut self, thread: Id, secs: i64, cx: &mut Context<Self>) {
        PhoenixApp::mute_thread_for(self, thread, secs, cx);
    }

    fn unmute_thread(&mut self, thread: Id, cx: &mut Context<Self>) {
        PhoenixApp::unmute_thread(self, thread, cx);
    }

    fn set_thread_notify(&mut self, thread: Id, level: u8, cx: &mut Context<Self>) {
        PhoenixApp::set_thread_notify(self, thread, level, cx);
    }

    fn set_thread_archived(&mut self, thread: Id, archived: bool, cx: &mut Context<Self>) {
        PhoenixApp::set_thread_archived(self, thread, archived, cx);
    }

    fn set_thread_locked(&mut self, thread: Id, lock: bool, cx: &mut Context<Self>) {
        PhoenixApp::set_thread_locked(self, thread, lock, cx);
    }

    fn set_thread_pinned(&mut self, thread: Id, pin: bool, cx: &mut Context<Self>) {
        PhoenixApp::set_thread_pinned(self, thread, pin, cx);
    }

    fn set_thread_tags(&mut self, thread: Id, tags: Vec<Id>, cx: &mut Context<Self>) {
        PhoenixApp::set_thread_tags(self, thread, tags, cx);
    }

    fn open_thread_settings(&mut self, thread: Id, cx: &mut Context<Self>) {
        PhoenixApp::open_thread_settings(self, thread, cx);
    }

    fn confirm_delete_thread(&mut self, thread: Id, post: bool, cx: &mut Context<Self>) {
        PhoenixApp::confirm_delete_thread(self, thread, post, cx);
    }

    fn join_thread(&mut self, thread: Id, place: crate::actions::thread::Place, cx: &mut Context<Self>) {
        PhoenixApp::join_thread(self, thread, place, cx);
    }

    fn leave_thread(&mut self, thread: Id, place: crate::actions::thread::Place, cx: &mut Context<Self>) {
        PhoenixApp::leave_thread(self, thread, place, cx);
    }

    fn mark_thread_read(&mut self, thread: Id, cx: &mut Context<Self>) {
        self.mark_nav_read(ui::nav_menus::Target::Thread(thread), cx);
    }

    fn mark_channel_read(&mut self, channel: Id, cx: &mut Context<Self>) {
        self.mark_nav_read(ui::nav_menus::Target::Channel(channel), cx);
    }

    fn open_thread_full(&mut self, thread: Id, cx: &mut Context<Self>) {
        PhoenixApp::open_thread_full(self, thread, cx);
    }

    fn open_thread_split(&mut self, thread: Id, window: &mut Window, cx: &mut Context<Self>) {
        PhoenixApp::open_thread_split(self, thread, window, cx);
    }

    fn jump_thread_top(&mut self, thread: Id, cx: &mut Context<Self>) {
        PhoenixApp::jump_thread_top(self, thread, cx);
    }

    fn toggle_reaction(&mut self, channel: Id, msg: Id, reaction: &crate::model::Reaction, cx: &mut Context<Self>) {
        PhoenixApp::toggle_reaction(self, channel, msg, reaction, cx);
    }

    fn open_thread(&mut self, thread: crate::model::ThreadRef, window: &mut Window, cx: &mut Context<Self>) {
        PhoenixApp::open_thread(self, thread, window, cx);
    }

    fn toggle_pins(&mut self, cx: &mut Context<Self>) {
        PhoenixApp::toggle_pins(self, cx);
    }

    fn focus_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        ui::search::open(self, window, cx);
    }
}

impl phoenix_settings_ui::keybinds_view::KeybindsHost for PhoenixApp {
    fn keybind_recording() -> Option<u64> {
        crate::keybinds::recording()
    }

    fn set_keybind_recording(id: Option<u64>) {
        crate::keybinds::set_recording(id);
    }

    fn set_ptt_recording(on: bool) {
        crate::voice::ptt::set_recording(on);
    }

    fn shortcut_label(shortcut: &str) -> String {
        crate::voice::ptt::label(shortcut)
    }

    fn add_keybind(list: &mut Vec<crate::keybinds::Keybind>) {
        crate::keybinds::add(list);
    }

    fn edit_keybind(&mut self, id: u64, f: impl FnOnce(&mut crate::keybinds::Keybind), cx: &mut Context<Self>) {
        crate::keybinds::edit(self, id, f, cx);
    }

    fn keybind_portal_active() -> bool {
        crate::keybinds::portal_active()
    }

    fn keybind_portal_trigger(id: u64) -> Option<Option<String>> {
        crate::keybinds::portal_trigger(id)
    }

    fn configure_keybind_portal() {
        crate::voice::call::configure_portal();
    }

    fn strong_text(text: &str) -> gpui::StyledText {
        phoenix_modals_ui::card::strong_marked(text)
    }

    fn voice_channel_row(&self, id: Id, name: SharedString, guild: SharedString) -> AnyElement {
        crate::ui::modals::voice_pick::channel_row(self, id, name, guild).into_any_element()
    }

    fn open_voice_pick(&mut self, keybind: u64) {
        crate::actions::open_modal(crate::ui::modals::Modal::VoicePick(crate::ui::modals::voice_pick::VoicePick { keybind, search: None }), None);
    }
}
