use gpui::{AnyElement, FontWeight, IntoElement, ParentElement, SharedString, div, prelude::*, px};

use phoenix_api::models as api;
use phoenix_theme::{c, generated::idx, tok, z};

fn t(i: usize) -> gpui::Hsla {
    c(tok(i))
}

pub fn heading_px(level: u8) -> f32 {
    match level {
        1 => 24.,
        2 => 20.,
        _ => 16.,
    }
}

pub fn spoiler_overlay(key: SharedString) -> AnyElement {
    spoiler_cover(key, false).inset_0().into_any_element()
}

pub fn spoiler_cover(key: SharedString, veil: bool) -> gpui::Stateful<gpui::Div> {
    let group: SharedString = format!("{key}-cover").into();
    div()
        .id(gpui::ElementId::Name(key.clone()))
        .absolute()
        .cursor_pointer()
        .rounded(z(8.))
        .overflow_hidden()
        .bg(t(idx::SPOILER_BACKGROUND_COLOR_HIDDEN))
        .hover(|s| s.bg(t(idx::SPOILER_BACKGROUND_COLOR_HIDDEN_HOVER)))
        .shadow(vec![gpui::BoxShadow {
            color: t(idx::SPOILER_CONTAINER_BOX_SHADOW_COLOR),
            offset: gpui::point(z(0.5), z(0.5)),
            blur_radius: z(1.),
            spread_radius: z(1.),
            inset: false,
        }])
        .group(group.clone())
        .flex()
        .items_center()
        .justify_center()
        .when(veil, |d| d.child(blurred_veil(t(idx::BACKGROUND_SURFACE_HIGH), 44. * phoenix_theme::zoom(), 8. * phoenix_theme::zoom())))
        .child(
            div()
                .px(z(12.))
                .py(z(8.))
                .rounded(z(20.))
                .bg(t(idx::SPOILER_WARNING_BACKGROUND_COLOR))
                .text_size(z(15.))
                .line_height(z(15.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(t(idx::SPOILER_WARNING_TEXT_COLOR))
                .group_hover(group, |s| s.bg(t(idx::SPOILER_WARNING_BACKGROUND_COLOR_HOVER)).text_color(t(idx::SPOILER_WARNING_TEXT_COLOR_HOVER)))
                .child(phoenix_i18n::t!("chat.spoiler")),
        )
        .on_click(move |_, _, cx| phoenix_media::reveal(key.clone(), cx))
}

pub fn erf(x: f32) -> f32 {
    let s = x.signum();
    let x = x.abs();
    let t = 1. / (1. + 0.327_591_1 * x);
    let y = 1. - (((((1.061_405_4 * t - 1.453_152_1) * t) + 1.421_413_7) * t - 0.284_496_74) * t + 0.254_829_6) * t * (-x * x).exp();
    s * y
}

pub fn blur_coverage(x: f32, len: f32, sigma: f32) -> f32 {
    let k = 1. / (sigma * std::f32::consts::SQRT_2);
    0.5 * (erf((len - x) * k) + erf(x * k))
}

pub fn blurred_veil(color: gpui::Hsla, sigma: f32, radius: f32) -> impl IntoElement {
    gpui::canvas(
        |_, _, _| {},
        move |b, _, window, _| {
            let (w, h) = (f32::from(b.size.width), f32::from(b.size.height));
            if w <= 0. || h <= 0. {
                return;
            }
            let cell = (w.max(h) / 64.).max(4.);
            let (nx, ny) = ((w / cell).ceil() as usize, (h / cell).ceil() as usize);
            let (cw, chh) = (w / nx as f32, h / ny as f32);
            let cols: Vec<f32> = (0..nx).map(|i| blur_coverage((i as f32 + 0.5) * cw, w, sigma)).collect();
            for j in 0..ny {
                let cy = (j as f32 + 0.5) * chh;
                let ay = blur_coverage(cy, h, sigma);
                for (i, ax) in cols.iter().enumerate() {
                    let cx = (i as f32 + 0.5) * cw;
                    let (dx, dy) = ((radius - cx).max(cx - (w - radius)).max(0.), (radius - cy).max(cy - (h - radius)).max(0.));
                    if dx * dx + dy * dy > radius * radius {
                        continue;
                    }
                    let mut c = color;
                    c.a *= ax * ay;
                    let o = gpui::point(b.origin.x + gpui::px(i as f32 * cw), b.origin.y + gpui::px(j as f32 * chh));
                    window.paint_quad(gpui::fill(gpui::Bounds::new(o, gpui::size(gpui::px(cw), gpui::px(chh))), c));
                }
            }
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

pub fn button_tokens(style: api::ButtonStyle) -> [usize; 5] {
    use api::ButtonStyle as S;
    match style {
        S::Primary | S::Premium => [
            idx::CONTROL_PRIMARY_BACKGROUND_DEFAULT,
            idx::CONTROL_PRIMARY_BACKGROUND_HOVER,
            idx::CONTROL_PRIMARY_BACKGROUND_ACTIVE,
            idx::CONTROL_PRIMARY_BORDER_DEFAULT,
            idx::CONTROL_PRIMARY_TEXT_DEFAULT,
        ],
        S::Success => [
            idx::CONTROL_CONNECTED_BACKGROUND_DEFAULT,
            idx::CONTROL_CONNECTED_BACKGROUND_HOVER,
            idx::CONTROL_CONNECTED_BACKGROUND_ACTIVE,
            idx::CONTROL_CONNECTED_BORDER_DEFAULT,
            idx::WHITE,
        ],
        S::Danger => [
            idx::CONTROL_CRITICAL_PRIMARY_BACKGROUND_DEFAULT,
            idx::CONTROL_CRITICAL_PRIMARY_BACKGROUND_HOVER,
            idx::CONTROL_CRITICAL_PRIMARY_BACKGROUND_ACTIVE,
            idx::CONTROL_CRITICAL_PRIMARY_BORDER_DEFAULT,
            idx::WHITE,
        ],
        _ => [
            idx::CONTROL_SECONDARY_BACKGROUND_DEFAULT,
            idx::CONTROL_SECONDARY_BACKGROUND_HOVER,
            idx::CONTROL_SECONDARY_BACKGROUND_ACTIVE,
            idx::BORDER_MUTED,
            idx::CONTROL_SECONDARY_TEXT_DEFAULT,
        ],
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ButtonAction {
    Open(String),
    Store,
    Interact(String),
    None,
}

pub fn button_action(b: &api::Button) -> ButtonAction {
    match b.style {
        api::ButtonStyle::Link => b.url.clone().filter(|u| !u.is_empty()).map_or(ButtonAction::None, ButtonAction::Open),
        api::ButtonStyle::Premium => ButtonAction::Store,
        _ => b.custom_id.clone().map_or(ButtonAction::None, ButtonAction::Interact),
    }
}

pub fn icon_svg(name: &str, size: f32, color: gpui::Hsla) -> gpui::Svg {
    gpui::svg().path(phoenix_theme::icons::path(name)).flex_none().size(z(size)).text_color(color)
}

pub fn checkbox(on: bool) -> AnyElement {
    div()
        .size(px(20.))
        .flex_none()
        .rounded(px(3.))
        .when(!on, |d| d.border_2().border_color(c(tok(idx::TEXT_DEFAULT))))
        .when(on, |d| d.bg(c(tok(idx::BRAND_500))))
        .flex()
        .items_center()
        .justify_center()
        .when(on, |d| d.child(gpui::svg().path(phoenix_theme::icons::path("check")).size(px(17.)).text_color(gpui::white())))
        .into_any_element()
}

pub fn circle_check(size: f32, color: gpui::Hsla, secondary: gpui::Hsla) -> gpui::Div {
    div()
        .relative()
        .size(px(size))
        .flex_none()
        .child(gpui::svg().absolute().top_0().left_0().path(phoenix_theme::icons::path("circle-check-bg")).size(px(size)).text_color(secondary))
        .child(gpui::svg().absolute().top_0().left_0().path(phoenix_theme::icons::path("circle-check")).size(px(size)).text_color(color))
}

pub fn voted_check(size: f32, victor: bool, expired: bool) -> gpui::Div {
    let (fg, bg) = match (expired, victor) {
        (true, true) => (c(tok(idx::CONTROL_CONNECTED_BACKGROUND_DEFAULT)), gpui::white()),
        (true, false) => (c(tok(idx::ICON_STRONG)), c(tok(idx::BACKGROUND_MOD_MUTED))),
        _ => (c(tok(idx::BRAND_500)), gpui::white()),
    };
    circle_check(size, fg, bg)
}

pub fn radio(on: bool) -> AnyElement {
    div()
        .size(px(24.))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .child(
            div()
                .size(px(20.))
                .rounded_full()
                .border_2()
                .border_color(c(tok(idx::TEXT_DEFAULT)))
                .flex()
                .items_center()
                .justify_center()
                .when(on, |d| d.child(div().size(px(10.)).rounded_full().bg(c(tok(idx::CONTROL_BRAND_FOREGROUND))))),
        )
        .into_any_element()
}

pub fn hash(s: &str) -> u64 {
    s.bytes().fold(1469598103934665603u64, |h, b| (h ^ b as u64).wrapping_mul(1099511628211))
}

pub fn votes_text(n: u32) -> String {
    let one = if phoenix_i18n::locale() == "fr" { n < 2 } else { n == 1 };
    if one { phoenix_i18n::t!("poll.vote_one", n = n).to_string() } else { phoenix_i18n::t!("poll.votes", n = n).to_string() }
}

pub fn time_left(secs: i64) -> String {
    let one = |n: i64| if phoenix_i18n::locale() == "fr" { n < 2 } else { n == 1 };
    match secs {
        s if s >= 86_400 => phoenix_i18n::t!("poll.days_left", n = s / 86_400).to_string(),
        s if s >= 3_600 && one(s / 3_600) => phoenix_i18n::t!("poll.hours_left_one", n = s / 3_600).to_string(),
        s if s >= 3_600 => phoenix_i18n::t!("poll.hours_left", n = s / 3_600).to_string(),
        s if s >= 60 => phoenix_i18n::t!("poll.minutes_left", n = s / 60).to_string(),
        _ => phoenix_i18n::t!("poll.lt_minute").to_string(),
    }
}

pub fn percent(count: u32, total: u32) -> u32 {
    if total == 0 { 0 } else { ((count as f64 * 100.) / total as f64).round() as u32 }
}

pub fn answer_style(expired: bool, leader: bool, self_vote: bool) -> (Option<usize>, usize) {
    match (expired, leader, self_vote) {
        (true, true, _) => (Some(idx::STATUS_POSITIVE), idx::POLLS_VICTOR_FILL),
        (false, _, true) => (Some(idx::CONTROL_BRAND_FOREGROUND), idx::POLLS_VOTED_FILL),
        _ => (None, idx::INTERACTIVE_BACKGROUND_ACTIVE),
    }
}

pub fn pill_button(id: &'static str, label: SharedString, primary: bool, enabled: bool) -> gpui::Stateful<gpui::Div> {
    let (bg, hover) = if primary { (0x5865F2, 0x4752C4) } else { (0x4E5058, 0x6D6F78) };
    div()
        .id(id)
        .h(px(32.))
        .px(px(16.))
        .rounded(px(8.))
        .bg(c(bg))
        .flex()
        .items_center()
        .text_size(px(14.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(gpui::white())
        .child(label)
        .when(enabled, move |d| d.cursor_pointer().hover(move |s| s.bg(c(hover))))
        .when(!enabled, |d| d.opacity(0.5).cursor_not_allowed())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_display_headings_keep_their_size_and_emoji_follow_it() {
        assert_eq!([1, 2, 3].map(heading_px), [24., 20., 16.]);
        assert_eq!(heading_px(1) / 16. * 22., 33.);
        assert_eq!(heading_px(2) / 16. * 22., 27.5);
    }

    #[test]
    fn spoiler_veil_matches_the_client_blur() {
        let a = blur_coverage(26.4, 52.85, 44.);
        assert!((0.42..0.47).contains(&a), "{a}");
        assert!(blur_coverage(500., 1000., 44.) > 0.99);
        assert!((blur_coverage(0., 1000., 44.) - 0.5).abs() < 0.01);
    }

    #[test]
    fn poll_answer_styles_follow_the_client() {
        assert_eq!(answer_style(true, true, true), (Some(idx::STATUS_POSITIVE), idx::POLLS_VICTOR_FILL));
        assert_eq!(answer_style(true, true, false), (Some(idx::STATUS_POSITIVE), idx::POLLS_VICTOR_FILL));
        assert_eq!(answer_style(true, false, true), (None, idx::INTERACTIVE_BACKGROUND_ACTIVE));
        assert_eq!(answer_style(false, true, true), (Some(idx::CONTROL_BRAND_FOREGROUND), idx::POLLS_VOTED_FILL));
        assert_eq!(answer_style(false, true, false), (None, idx::INTERACTIVE_BACKGROUND_ACTIVE));
    }

    #[test]
    fn button_actions() {
        use phoenix_api::models::{Button, ButtonStyle};
        let link = Button { style: ButtonStyle::Link, url: Some("https://example.com/a?b=1".into()), ..Default::default() };
        assert_eq!(button_action(&link), ButtonAction::Open("https://example.com/a?b=1".into()));
        let go = Button { style: ButtonStyle::Success, custom_id: Some("go".into()), ..Default::default() };
        assert_eq!(button_action(&go), ButtonAction::Interact("go".into()));
        assert_eq!(button_action(&Button { style: ButtonStyle::Premium, ..Default::default() }), ButtonAction::Store);
        assert_eq!(button_action(&Button { style: ButtonStyle::Link, ..Default::default() }), ButtonAction::None);
        assert_eq!(button_tokens(ButtonStyle::Premium), button_tokens(ButtonStyle::Primary));
        assert_eq!(button_tokens(ButtonStyle::Link), button_tokens(ButtonStyle::Secondary));
        assert_eq!(button_tokens(ButtonStyle::Danger)[0], idx::CONTROL_CRITICAL_PRIMARY_BACKGROUND_DEFAULT);
    }

    #[test]
    fn percents() {
        assert_eq!(percent(1, 3), 33);
        assert_eq!(percent(2, 3), 67);
        assert_eq!(percent(0, 0), 0);
    }

    #[test]
    fn hours_left() {
        assert_eq!(time_left(7_200), phoenix_i18n::t!("poll.hours_left", n = 2).to_string());
        assert_eq!(time_left(90_000), phoenix_i18n::t!("poll.days_left", n = 1).to_string());
    }
}
