pub mod channel_target;
pub mod compose;
pub mod side;
pub mod voice;
pub mod lists;
pub mod selection;
pub mod view;

pub trait Slices {
    fn sel(&self) -> &selection::Selection;
    fn vc(&self) -> &voice::VoiceSlice;
    fn view(&self) -> &view::ViewSlice;
    fn my_id(&self) -> phoenix_model::Id;
    fn sidebar_lists(&self) -> &lists::ListsSlice;
    fn sidebar_lists_mut(&mut self) -> &mut lists::ListsSlice;
}
