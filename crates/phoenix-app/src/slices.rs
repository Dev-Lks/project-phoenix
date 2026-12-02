use phoenix_backend::state::{Slices, selection::Selection, view::ViewSlice, voice::VoiceSlice};

use crate::app::PhoenixApp;

impl Slices for PhoenixApp {
    fn sel(&self) -> &Selection {
        &self.sel
    }

    fn vc(&self) -> &VoiceSlice {
        &self.vc
    }

    fn view(&self) -> &ViewSlice {
        &self.view
    }
}
