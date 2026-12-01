pub use phoenix_voice_ui::clips::*;

use crate::app::PhoenixApp;

impl ClipsHost for PhoenixApp {
    fn clips(&self) -> &Clips {
        &self.clips
    }

    fn clips_mut(&mut self) -> &mut Clips {
        &mut self.clips
    }
}
