use gpui::{AnyElement, SharedString};

pub trait MembersHost: 'static {
    fn status_label(text: SharedString, font_px: f32) -> AnyElement;
    fn emoji_tip(token: &str) -> SharedString;
}
