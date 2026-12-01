pub use phoenix_profile_ui::app_directory::*;

use crate::app::PhoenixApp;

impl AppProfileHost for PhoenixApp {
    fn app_profile_stub(&mut self, what: &str, cx: &mut gpui::Context<Self>) {
        PhoenixApp::stub(self, what, cx)
    }
}
