pub use phoenix_voice_ui::call_popout::{CallPopoutHost, clear_handle, close, is_open, open};

impl CallPopoutHost for crate::app::PhoenixApp {
    fn popout_avatar_color(url: &str) -> Option<u32> {
        crate::ui::avatar_color::get(url)
    }
}
