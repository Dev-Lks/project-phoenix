use gpui::{AnyElement, Context, Div, IntoElement, ParentElement, SharedString, Styled, div, prelude::*};
use phoenix_theme::{c, generated::idx, tok, z};
use phoenix_ui_kit::controls::{self, BtnKind};

use crate::blocks::{desc_text, eid, title_text, tr};
use crate::host::SettingsHost;

pub const LIMITED_THEME_END_ALL: i64 = 1_797_184_800_000;
pub const LIMITED_THEME_END_NITRO: i64 = 1_803_146_400_000;

#[derive(Debug, PartialEq, Eq)]
pub enum TimeLeft {
    Days(i64),
    Hours(i64),
    UnderHour,
}

pub fn limited_time_left(now_ms: i64, end_ms: i64) -> Option<TimeLeft> {
    let secs = (end_ms - now_ms) / 1000;
    if secs <= 0 {
        return None;
    }
    let (mut d, mut h, mut m, sec) = (secs / 86_400, secs % 86_400 / 3600, secs % 3600 / 60, secs % 60);
    if sec > 0 {
        m += 1;
    }
    if m == 60 {
        h += 1;
        m = 0;
    }
    if h == 24 {
        d += 1;
        h = 0;
    }
    Some(if d > 0 {
        TimeLeft::Days(d + i64::from(h > 0))
    } else if h > 0 {
        let h = h + i64::from(m > 45);
        if h > 11 { TimeLeft::Days(1) } else { TimeLeft::Hours(h) }
    } else if m > 45 {
        TimeLeft::Hours(1)
    } else {
        TimeLeft::UnderHour
    })
}

pub fn time_left_label(t: TimeLeft) -> SharedString {
    match t {
        TimeLeft::Days(n) => phoenix_i18n::t!("sp.ap.limited_left", n = n),
        TimeLeft::Hours(n) => phoenix_i18n::t!("sp.ap.limited_left_h", n = n),
        TimeLeft::UnderHour => phoenix_i18n::t!("sp.ap.limited_left_m"),
    }
}

pub fn nitro_app_icon<H: SettingsHost>(_: &H, _: &mut Context<H>) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap(z(4.))
        .child(
            div()
                .flex()
                .items_start()
                .justify_between()
                .child(div().flex().flex_col().gap(z(4.)).child(controls::section_title(tr("sp.ap.app_icon"))).child(desc_text(tr("sp.ap.app_icon_d"))))
                .child(controls::button(eid("icon-preview"), tr("sp.ap.icon_preview"), BtnKind::Secondary)),
        )
        .child(div().pt(z(20.)).flex().flex_wrap().gap(z(8.)).children(crate::art::app_icons().into_iter().enumerate().map(|(i, u)| app_icon_tile(i, u))))
        .child(div().pt(z(30.)).child(title_text(tr("sp.ap.limited_icon"))))
        .child(div().pt(z(72.)).child(app_icon_tile(99, crate::art::limited_app_icon())))
        .into_any_element()
}

fn app_icon_tile(i: usize, url: String) -> gpui::Stateful<Div> {
    div()
        .id(eid(format!("nitro-icon-{i}")))
        .size(z(48.))
        .rounded(z(8.))
        .overflow_hidden()
        .bg(c(tok(idx::BACKGROUND_MOD_SUBTLE)))
        .shadow(vec![gpui::BoxShadow {
            color: c(tok(idx::INTERACTIVE_TEXT_DEFAULT)),
            offset: gpui::point(gpui::px(0.), gpui::px(0.)),
            blur_radius: gpui::px(2.),
            spread_radius: gpui::px(0.),
            inset: false,
        }])
        .child(gpui::img(SharedString::from(url)).size_full().rounded(z(8.)))
}

#[cfg(test)]
mod limited_tests {
    use super::*;

    #[test]
    fn time_left_rounds_like_the_client_pill() {
        let h = 3_600_000;
        let now = 1_795_617_000_000;
        assert_eq!(limited_time_left(now, LIMITED_THEME_END_NITRO), Some(TimeLeft::Days(88)));
        assert_eq!(limited_time_left(now, LIMITED_THEME_END_ALL), Some(TimeLeft::Days(19)));
        assert_eq!(limited_time_left(0, 2 * 24 * h), Some(TimeLeft::Days(2)));
        assert_eq!(limited_time_left(0, 2 * 24 * h + 1000), Some(TimeLeft::Days(2)));
        assert_eq!(limited_time_left(0, 2 * 24 * h + h), Some(TimeLeft::Days(3)));
        assert_eq!(limited_time_left(0, 5 * h + 50 * 60_000), Some(TimeLeft::Hours(6)));
        assert_eq!(limited_time_left(0, 11 * h + 50 * 60_000), Some(TimeLeft::Days(1)));
        assert_eq!(limited_time_left(0, 50 * 60_000), Some(TimeLeft::Hours(1)));
        assert_eq!(limited_time_left(0, 10 * 60_000), Some(TimeLeft::UnderHour));
        assert_eq!(limited_time_left(10, 10), None);
    }
}
