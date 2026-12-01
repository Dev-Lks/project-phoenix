use gpui::Context;

use crate::app::PhoenixApp;
use crate::commands::state::CallRegion;
use crate::model::Id;
use crate::ui::settings::Page;
pub use phoenix_voice_ui::call_menus::*;
pub use phoenix_voice_ui::call_menus_view::*;

impl CallMenusHost for PhoenixApp {
    fn call_region(&self, channel: Id) -> Option<&CallRegion> {
        self.parity.call_regions.get(&channel)
    }

    fn invite_to_call(&mut self, guild: Id, channel: Id, cx: &mut Context<Self>) {
        self.open_invite_to(guild, Some(channel), cx);
    }

    fn open_settings_page(&mut self, page: Page, cx: &mut Context<Self>) {
        crate::ui::settings::open(self, cx);
        if let Some(s) = self.settings.as_mut() {
            s.page = page;
        }
    }

    fn open_stream_feedback() {
        crate::ui::modals::stream_feedback::open();
    }
}
