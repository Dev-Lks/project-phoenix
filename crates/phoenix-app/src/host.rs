use std::sync::Arc;

use gpui::{Context, SharedString, Window};
pub use phoenix_host::{AppHost, Nav};

use crate::{
    app::PhoenixApp,
    actions::ActionRequest,
    backend::Backend,
    model::{Channel, Guild, Id, Presence, User},
    ui,
};

impl AppHost for PhoenixApp {
    type Backend = dyn Backend;
    type Prefs = ui::settings::Prefs;
    type Settings = ui::settings::SettingsState;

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
        self.selected_guild
    }

    fn selected_channel(&self) -> Option<Id> {
        self.selected_channel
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

    fn action_toast(&mut self, req: ActionRequest, ok: Option<SharedString>, cx: &mut Context<Self>) {
        PhoenixApp::action_toast(self, req, ok, cx);
    }

    fn close_modal(&mut self, cx: &mut Context<Self>) {
        crate::actions::close_modal();
        cx.notify();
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
}
