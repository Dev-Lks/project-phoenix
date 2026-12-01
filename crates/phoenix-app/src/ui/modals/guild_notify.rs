use gpui::Context;

pub use phoenix_modals_ui::guild_notify::*;

use crate::{app::PhoenixApp, ui::home::data::NavRequest};

impl NotifyHost for PhoenixApp {
    fn notify_request(&mut self, req: NavRequest, cx: &mut Context<Self>) {
        self.nav_request(req, cx, |_, _, _| {});
    }

    fn mute_durations() -> &'static [(i64, &'static str)] {
        &crate::ui::thread_menu::MUTE_DURATIONS
    }
}
