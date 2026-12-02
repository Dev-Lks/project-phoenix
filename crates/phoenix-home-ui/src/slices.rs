use gpui::Entity;
use gpui_component::input::TextareaState;
use phoenix_backend::state::Slices;

use crate::state::NavState;

pub trait UiSlices: Slices {
    fn nav(&self) -> &NavState;
    fn nav_mut(&mut self) -> &mut NavState;
    fn composer(&self) -> &Entity<TextareaState>;
}
