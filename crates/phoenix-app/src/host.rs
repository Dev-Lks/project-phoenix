use std::sync::Arc;

use gpui::{AnyElement, Context, IntoElement, SharedString, Window};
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

    fn connect_account(&mut self, kind: &str, cx: &mut Context<Self>) {
        crate::ui::settings::connections::connect(self, kind, cx);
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
    fn channel_guild(&self, channel: Id) -> Option<Id> {
        PhoenixApp::channel_guild(self, channel)
    }

    fn find_channel(&self, channel: Id) -> Option<&Channel> {
        self.channels.get(&channel).or_else(|| self.nav.find_thread(channel))
    }

    fn member_nick_in(&self, guild: Option<Id>, user: Id) -> Option<SharedString> {
        PhoenixApp::member_nick_in(self, guild, user)
    }

    fn author_role_style_in(&self, guild: Option<Id>, user: Id) -> (Option<u32>, Option<crate::ui::role_gradient::RoleGradient>) {
        PhoenixApp::author_role_style_in(self, guild, user)
    }

    fn dm_label(&self, channel: Id) -> SharedString {
        ui::search::dm_label(self, channel)
    }

    fn channel_icon(&self, kind: crate::model::ChannelKind) -> SharedString {
        ui::sidebar::channel_icon(kind).path()
    }

    fn format_time_full(&self, ts: i64) -> SharedString {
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

    fn role_name(&self, shown: SharedString, user: Option<&User>, size: f32, in_guild: bool, gradient: Option<crate::ui::role_gradient::RoleGradient>) -> AnyElement {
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

    fn open_user_click(&self, user: Id, channel: Id, cx: &mut Context<Self>) -> Box<dyn Fn(&gpui::ClickEvent, &mut Window, &mut gpui::App)> {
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
}
