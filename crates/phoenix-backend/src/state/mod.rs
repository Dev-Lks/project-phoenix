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
}
