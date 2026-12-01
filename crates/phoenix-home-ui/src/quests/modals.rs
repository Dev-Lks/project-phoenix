use gpui::{AnyElement, Context, FontWeight, IntoElement, ParentElement, Styled, div, img, prelude::*};

use phoenix_modals_ui::card::{card, close_action};
use phoenix_theme::{c, generated::idx, tok, z};
use phoenix_ui_kit::controls::{BtnKind, button};

use crate::{
    host::HomeHost,
    quests::page::{Quest, privacy_url},
};

pub const VIDEO_MAX_W: f32 = 1900.;
pub const FOOTER_H: f32 = 80.;
pub const PORTRAIT_FOOTER_H: f32 = 142.;
pub const FOOTER_PAD_X: f32 = 20.;
pub const RING: f32 = 48.;

fn tk(i: usize) -> gpui::Hsla {
    c(tok(i))
}

pub fn video_size(viewport_w: f32, viewport_h: f32, portrait: bool) -> (f32, f32) {
    if portrait {
        let h = (viewport_h - 160.).max(240.);
        let w = ((h + 2. - PORTRAIT_FOOTER_H) * 9. / 16.).ceil().min((viewport_w - 160.).max(375.)).max(375.);
        (w, h)
    } else {
        let w = (viewport_w - 110.).min((viewport_h - 310.) * 16. / 9.).min(VIDEO_MAX_W).ceil().max(500.);
        (w, ((w - 2.) * 9. / 16.).round() + FOOTER_H + 2.)
    }
}

fn ring(q: &Quest) -> AnyElement {
    let pct = if q.completed { 1. } else { q.progress.min(0.99) };
    div()
        .size(z(RING))
        .flex_none()
        .rounded_full()
        .border_2()
        .border_color(if pct > 0. { tk(idx::TEXT_BRAND) } else { tk(idx::BORDER_NORMAL) })
        .bg(tk(idx::BACKGROUND_MOD_SUBTLE))
        .flex()
        .items_center()
        .justify_center()
        .child(img(crate::quests::page::REWARD_ART_SMALL).size(z(36.)).rounded_full().object_fit(gpui::ObjectFit::Cover))
        .into_any_element()
}

pub fn render_video<H: HomeHost>(q: &Quest, cx: &mut Context<H>) -> AnyElement {
    let portrait = q.video_portrait;
    let (w, h) = video_size(H::viewport_w_css(), H::viewport_h_css(), portrait);
    let footer_h = if portrait { PORTRAIT_FOOTER_H } else { FOOTER_H };
    let id = q.id;
    let play = div()
        .id("quest-video-play")
        .size(z(64.))
        .rounded_full()
        .bg(gpui::black().opacity(0.6))
        .hover(|s| s.bg(gpui::black().opacity(0.8)))
        .cursor_pointer()
        .flex()
        .items_center()
        .justify_center()
        .on_click(cx.listener(move |a, _, _, cx| a.blocked_write(phoenix_backend::guard::GuardedWrite::quest_video_progress(id, 0.), cx)))
        .child(gpui::svg().path(phoenix_theme::icons::path("play")).size(z(32.)).text_color(gpui::white()));
    let video = div()
        .relative()
        .w_full()
        .flex_1()
        .min_h_0()
        .overflow_hidden()
        .bg(gpui::black())
        .children(q.video_thumb.clone().map(|u| img(u).absolute().inset_0().size_full().object_fit(gpui::ObjectFit::Contain)))
        .child(div().absolute().inset_0().flex().items_center().justify_center().child(play));
    let more = {
        let quest = q.clone();
        div()
            .id("quest-video-more")
            .size(z(40.))
            .flex_none()
            .rounded(z(8.))
            .cursor_pointer()
            .bg(tk(idx::CONTROL_SECONDARY_BACKGROUND_DEFAULT))
            .hover(|s| s.bg(tk(idx::CONTROL_SECONDARY_BACKGROUND_HOVER)))
            .flex()
            .items_center()
            .justify_center()
            .on_click(move |ev, win, _| H::open_quest_menu(quest.clone(), false, ev.position(), win))
            .child(gpui::svg().path(phoenix_theme::icons::path("more-horizontal")).size(z(20.)).text_color(tk(idx::INTERACTIVE_TEXT_DEFAULT)))
    };
    let advertiser = {
        let link = q.cta_link.clone();
        div()
            .id("quest-video-advertiser")
            .group("quest-adv")
            .flex()
            .min_w_0()
            .items_center()
            .gap(z(16.))
            .py(z(4.))
            .pl(z(8.))
            .pr(z(10.))
            .rounded(z(10.))
            .cursor_pointer()
            .hover(|s| s.bg(tk(idx::BACKGROUND_MOD_SUBTLE)))
            .when_some(link, |d, url| d.on_click(move |_, _, cx| cx.open_url(&url)))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(z(4.))
                    .child(div().truncate().text_size(z(16.)).line_height(z(20.)).font_weight(FontWeight::MEDIUM).text_color(tk(idx::TEXT_STRONG)).child(phoenix_i18n::t!("quests.quest_name", name = q.name.clone())))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(z(4.))
                            .text_size(z(14.))
                            .line_height(z(18.))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(tk(idx::TEXT_SUBTLE))
                            .group_hover("quest-adv", |s| s.text_color(tk(idx::TEXT_STRONG)))
                            .child(gpui::svg().flex_none().path(phoenix_theme::icons::path("circle-check")).size(z(12.)).text_color(tk(idx::ICON_MUTED)).group_hover("quest-adv", |s| s.text_color(tk(idx::ICON_STRONG))))
                            .child(div().flex_none().child(q.publisher.clone()))
                            .when_some(q.cta.clone(), |d, sub| {
                                d.child(div().flex_none().mx(z(2.)).size(z(4.)).rounded_full().bg(tk(idx::BORDER_STRONG))).child(div().min_w_0().truncate().child(sub))
                            }),
                    ),
            )
    };
    let primary = q.cta.clone().zip(q.cta_link.clone()).map(|(label, url)| {
        button("quest-video-cta", label, BtnKind::Primary).flex_none().on_click(move |_, _, cx| cx.open_url(&url)).into_any_element()
    });
    let prefix = Some(ring(q));
    let footer = if portrait {
        div()
            .w_full()
            .flex_none()
            .h(z(footer_h))
            .px(z(FOOTER_PAD_X))
            .py(z(16.))
            .bg(tk(idx::BACKGROUND_BASE_LOWER))
            .flex()
            .flex_col()
            .justify_center()
            .gap(z(16.))
            .child(div().w_full().flex().items_start().gap(z(8.)).children(prefix).child(advertiser))
            .child(div().w_full().flex().gap(z(12.)).child(div().flex_1().min_w_0().flex().items_center().gap(z(8.)).child(more)).children(primary))
    } else {
        div()
            .w_full()
            .flex_none()
            .h(z(footer_h))
            .px(z(FOOTER_PAD_X))
            .py(z(16.))
            .flex()
            .items_center()
            .justify_between()
            .gap(z(12.))
            .child(div().min_w_0().flex().items_center().gap(z(8.)).children(prefix).child(advertiser))
            .child(div().flex_none().flex().items_center().justify_end().gap(z(12.)).child(more).children(primary))
    };
    let close = div()
        .id("quest-video-close")
        .absolute()
        .top(z(18.))
        .right(z(18.))
        .size(z(32.))
        .rounded_full()
        .cursor_pointer()
        .bg(tk(idx::CONTROL_OVERLAY_SECONDARY_BACKGROUND_DEFAULT))
        .hover(|s| s.bg(tk(idx::CONTROL_OVERLAY_SECONDARY_BACKGROUND_HOVER)))
        .flex()
        .items_center()
        .justify_center()
        .on_click(cx.listener(|a, _, _, cx| a.close_modal(cx)))
        .child(gpui::svg().path(phoenix_theme::icons::path("close")).size(z(18.)).text_color(gpui::white()));
    let el = div()
        .id("quest-video-modal")
        .relative()
        .w(z(w))
        .h(z(h))
        .rounded(z(16.))
        .border_1()
        .border_color(tk(idx::BORDER_SUBTLE))
        .overflow_hidden()
        .bg(tk(idx::BACKGROUND_BASE_LOWER))
        .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .flex()
        .flex_col()
        .child(video)
        .child(footer)
        .child(close);
    phoenix_ui_kit::modal::frame("quest-video-frame", close_action(cx), el)
}

pub fn render_disclosure<H: HomeHost>(q: &Quest, cx: &mut Context<H>) -> AnyElement {
    let url = privacy_url();
    let body = div()
        .flex()
        .flex_col()
        .gap(z(16.))
        .child(div().text_size(z(14.)).line_height(z(18.)).font_weight(FontWeight::MEDIUM).text_color(tk(idx::TEXT_DEFAULT)).child(crate::quests::page::disclosure(q)))
        .child(
            div()
                .id("quest-privacy-link")
                .text_size(z(12.))
                .line_height(z(16.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(tk(idx::TEXT_MUTED))
                .cursor_pointer()
                .on_click(move |_, _, cx| cx.open_url(&url))
                .child(phoenix_i18n::t!("quests.privacy_hint")),
        );
    let close = close_action(cx);
    let footer = div().flex().justify_end().child(button("quest-why-close", phoenix_i18n::t!("common.close"), BtnKind::Primary).on_click(move |_, w, cx| close(w, cx))).into_any_element();
    card(440., phoenix_i18n::t!("quests.why"), None, body.into_any_element(), Some(footer), cx)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn video_fits_the_window_and_keeps_its_ratio() {
        assert_eq!(video_size(1600., 1000., false), (1227., 771.));
        assert_eq!(video_size(800., 700., false), (690., 469.));
        assert_eq!(video_size(400., 700., false).0, 500.);
        let (w, h) = video_size(1600., 1000., true);
        assert_eq!((w, h), (394., 840.));
    }
}
