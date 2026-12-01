use gpui::{AnyElement, IntoElement, Styled, div, prelude::*, px};
use phoenix_model::{ImageRef, User};
use phoenix_theme::{DEFAULT_AVATAR, c};

pub fn avatar(user: Option<&User>, size: f32) -> AnyElement {
    avatar_ref(user.map(|u| u.avatar.clone()).unwrap_or(ImageRef::Default(0)), size)
}

pub fn avatar_cdn(user: Option<&User>, size: f32, cdn: u32) -> AnyElement {
    match user.map(|u| &u.avatar) {
        Some(ImageRef::Url(url)) => phoenix_media::avatar_image(phoenix_media::with_cdn_size(url, cdn), size),
        _ => avatar(user, size),
    }
}

pub fn avatar_hover(user: Option<&User>, size: f32, play: bool) -> AnyElement {
    match user.map(|u| &u.avatar) {
        Some(ImageRef::Url(url)) if play && phoenix_media::emoji::window_focused() && phoenix_media::is_animated(url) => {
            gpui::img(url.clone()).id(phoenix_media::anim_id(url)).size(px(size)).rounded_full().flex_none().into_any_element()
        }
        _ => avatar(user, size),
    }
}

pub fn avatar_ref(img_ref: ImageRef, size: f32) -> AnyElement {
    match img_ref {
        ImageRef::Url(url) => phoenix_media::avatar_image(url, size),
        ImageRef::Default(ix) => div()
            .size(px(size))
            .flex_none()
            .rounded_full()
            .bg(c(DEFAULT_AVATAR[ix as usize % DEFAULT_AVATAR.len()]))
            .child(phoenix_media::avatar_image(format!("https://cdn.discordapp.com/embed/avatars/{ix}.png").into(), size))
            .into_any_element(),
    }
}
