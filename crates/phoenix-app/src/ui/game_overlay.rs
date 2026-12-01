use gpui::SharedString;

use crate::app::{PhoenixApp, Screen};
pub use phoenix_voice_ui::game_overlay::*;

impl OverlayHost for PhoenixApp {
    fn main_screen(&self) -> bool {
        self.screen == Screen::Main
    }

    fn clip_message(&self) -> Option<SharedString> {
        self.clips.message.clone()
    }
}
