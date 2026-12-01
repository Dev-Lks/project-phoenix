use gpui::{
    AnyElement, FontWeight, IntoElement, ParentElement, SharedString, Styled, div, prelude::*, px,
};
use phoenix_model::User;
use phoenix_theme::{Palette, c, generated::idx, icons, space, tok, z};
use phoenix_ui_kit::tooltip::Tipped as _;

pub fn server_tag(tag: &(SharedString, Option<SharedString>)) -> gpui::Div {
    div()
        .flex_none()
        .flex()
        .items_center()
        .px(z(4.))
        .rounded(z(4.))
        .bg(c(tok(idx::BACKGROUND_MOD_STRONG)))
        .text_size(z(12.))
        .line_height(z(16.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(c(Palette::TEXT_NORMAL))
        .whitespace_nowrap()
        .when_some(tag.1.clone(), |d, url| {
            d.child(gpui::img(url).size(z(14.)).mr(z(2.)).flex_none())
        })
        .child(tag.0.clone())
}

pub fn header(t: SharedString) -> AnyElement {
    div()
        .pt(z(space::lg()))
        .pb(z(space::xxs()))
        .pl(z(space::md()))
        .pr(z(space::xxs()))
        .text_size(z(14.))
        .line_height(z(18.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(c(Palette::TEXT_MUTED))
        .text_ellipsis()
        .child(t)
        .into_any_element()
}

pub fn streaming_dot() -> gpui::Div {
    let ring = c(Palette::BG_SECONDARY);
    div()
        .absolute()
        .right(px(-4.))
        .bottom(px(-4.))
        .size(px(16.))
        .rounded_full()
        .bg(ring)
        .flex()
        .items_center()
        .justify_center()
        .child(
            div()
                .size(px(10.))
                .rounded_full()
                .bg(c(tok(idx::PLATFORM_TWITCH)))
                .flex()
                .items_center()
                .justify_center()
                .child(
                    gpui::svg()
                        .path(icons::path("play"))
                        .size(px(6.))
                        .text_color(ring),
                ),
        )
}

pub fn bot_tag_px(user: Option<&User>) -> gpui::Div {
    let system = user.is_some_and(User::is_system);
    bot_tag_px_with(system || user.is_some_and(|u| u.verified_bot), system)
}

pub fn bot_tag_px_with(verified: bool, system: bool) -> gpui::Div {
    div()
        .flex_none()
        .h(z(16.))
        .px(z(4.))
        .rounded(z(4.))
        .bg(c(tok(idx::BACKGROUND_BRAND)))
        .flex()
        .items_center()
        .text_size(z(12.))
        .line_height(z(16.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(gpui::white())
        .when(verified, |d| {
            d.child(
                if system {
                    verified_check_plain()
                } else {
                    verified_check()
                }
                .ml(z(-2.)),
            )
        })
        .child(
            if system {
                phoenix_i18n::t!("sys.official")
            } else {
                phoenix_i18n::t!("common.app")
            }
            .to_uppercase(),
        )
}

fn verified_check_plain() -> gpui::Div {
    div().flex_none().size(z(16.)).child(
        gpui::svg()
            .path(icons::path("check-small-bold"))
            .size_full()
            .text_color(gpui::white()),
    )
}

pub fn verified_check() -> gpui::Div {
    div()
        .relative()
        .flex_none()
        .size(z(16.))
        .child(
            gpui::svg()
                .path(icons::path("check-small-bold"))
                .size_full()
                .text_color(gpui::white()),
        )
        .tip(phoenix_i18n::t!("common.verified_app"))
}
