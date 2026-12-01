use gpui::Context;

use crate::{app::PhoenixApp, ui::settings::LocalPrefs};

pub use phoenix_desktop::streamer::*;

impl StreamerHost for PhoenixApp {
    fn streamer_prefs(&self) -> &LocalPrefs {
        &self.prefs.local
    }

    fn update_local(&mut self, f: impl FnOnce(&mut LocalPrefs), cx: &mut Context<Self>) {
        crate::ui::settings::update_local(self, f, cx);
    }
}
