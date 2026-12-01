pub use phoenix_desktop::notify::*;

pub fn spawn(cx: &mut gpui::App) {
    phoenix_desktop::notify::spawn::<crate::app::PhoenixApp>(cx);
}
