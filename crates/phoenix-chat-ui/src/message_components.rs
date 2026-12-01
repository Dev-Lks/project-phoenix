use gpui::{AnyElement, FontWeight, IntoElement, ParentElement, SharedString, Styled, div, prelude::*};
use phoenix_api::models as api;
use phoenix_theme::{generated::idx, z};

use crate::tk;

pub fn unknown() -> AnyElement {
    div()
        .p(z(16.))
        .rounded(z(12.))
        .border_1()
        .border_color(tk(idx::STATUS_WARNING))
        .text_size(z(14.))
        .line_height(z(18.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(tk(idx::TEXT_SUBTLE))
        .child(phoenix_i18n::t!("components.unsupported"))
        .into_any_element()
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
        .bg(tk(idx::SPOILER_BACKGROUND_COLOR_HIDDEN))
        .hover(|s| s.bg(tk(idx::SPOILER_BACKGROUND_COLOR_HIDDEN_HOVER)))
        .shadow(vec![gpui::BoxShadow {
            color: tk(idx::SPOILER_CONTAINER_BOX_SHADOW_COLOR),
            offset: gpui::point(z(0.5), z(0.5)),
            blur_radius: z(1.),
            spread_radius: z(1.),
            inset: false,
        }])
        .group(group.clone())
        .flex()
        .items_center()
        .justify_center()
        .when(veil, |d| d.child(blurred_veil(tk(idx::BACKGROUND_SURFACE_HIGH), 44. * phoenix_theme::zoom(), 8. * phoenix_theme::zoom())))
        .child(
            div()
                .px(z(12.))
                .py(z(8.))
                .rounded(z(20.))
                .bg(tk(idx::SPOILER_WARNING_BACKGROUND_COLOR))
                .text_size(z(15.))
                .line_height(z(15.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(tk(idx::SPOILER_WARNING_TEXT_COLOR))
                .group_hover(group, |s| s.bg(tk(idx::SPOILER_WARNING_BACKGROUND_COLOR_HOVER)).text_color(tk(idx::SPOILER_WARNING_TEXT_COLOR_HOVER)))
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

pub fn as_attachment(m: &api::UnfurledMedia, name: Option<&str>, size: u64, spoiler: bool) -> phoenix_model::Attachment {
    use phoenix_model::AttachmentKind as K;
    let ct = m.content_type.as_deref().unwrap_or("");
    let sized = m.size().is_some();
    let kind = if ct.starts_with("video/") && sized {
        K::Video
    } else if (ct.starts_with("image/") || ct.is_empty()) && sized {
        K::Image
    } else if ct.starts_with("audio/") {
        K::Audio
    } else {
        K::File
    };
    let base = name.map(str::to_owned).unwrap_or_else(|| {
        let path = m.url.split(['?', '#']).next().unwrap_or_default();
        path.rsplit('/').next().unwrap_or("file").to_owned()
    });
    let (w, h) = m.size().unwrap_or((0, 0));
    phoenix_model::Attachment {
        id: Default::default(),
        filename: base.into(),
        url: if matches!(kind, K::Image | K::Video) { m.fetch_url().to_owned() } else { m.url.clone() }.into(),
        width: w,
        height: h,
        is_image: kind == K::Image,
        size,
        kind,
        original: m.url.clone().into(),
        spoiler,
        harm: 0,
        unscanned: 0,
        description: None,
        voice: None,
    }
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

pub fn heading_px(level: u8) -> f32 {
    match level {
        1 => 24.,
        2 => 20.,
        _ => 16.,
    }
}
