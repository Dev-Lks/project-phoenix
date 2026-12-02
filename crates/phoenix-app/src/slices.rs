use gpui::Entity;
use gpui_component::input::TextareaState;
use phoenix_backend::state::{Slices, lists::ListsSlice, selection::Selection, view::ViewSlice, voice::VoiceSlice};
use phoenix_home_ui::{slices::UiSlices, state::NavState};
use phoenix_model::Id;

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

    fn my_id(&self) -> Id {
        self.me.id
    }

    fn sidebar_lists(&self) -> &ListsSlice {
        &self.lists
    }

    fn sidebar_lists_mut(&mut self) -> &mut ListsSlice {
        &mut self.lists
    }
}

impl UiSlices for PhoenixApp {
    fn nav(&self) -> &NavState {
        &self.nav
    }

    fn nav_mut(&mut self) -> &mut NavState {
        &mut self.nav
    }

    fn composer(&self) -> &Entity<TextareaState> {
        &self.composer
    }
}
