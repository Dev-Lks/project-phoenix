use std::sync::Arc;

use gpui::{Context, SharedString, Window};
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

    fn open_subscriptions_settings(&mut self, cx: &mut Context<Self>) {
        crate::ui::settings::view::go_to_page(self, crate::ui::settings::Page::Subscriptions, cx);
    }

    fn open_gift_nitro(&mut self, recipient: Option<Id>, cx: &mut Context<Self>) {
        PhoenixApp::open_gift_nitro(self, recipient, cx);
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
}
