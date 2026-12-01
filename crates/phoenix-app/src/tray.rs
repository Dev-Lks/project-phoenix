pub use phoenix_desktop::tray::*;

pub fn spawn(cx: &mut gpui::App) {
    phoenix_desktop::tray::spawn::<crate::app::PhoenixApp>(cx);
}
