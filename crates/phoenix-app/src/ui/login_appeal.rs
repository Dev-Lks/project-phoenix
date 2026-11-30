use std::ops::Range;

use gpui::{
    AnyElement, Context, FontWeight, HighlightStyle, InteractiveText, IntoElement, ParentElement, SharedString, Styled, StyledText,
    div, prelude::*, svg,
};

use crate::{
    app::PhoenixApp,
    auth::gate::{self, Appeal, AppealStep, GUIDELINES_LINK, HELP_LINK, SIGNALS, TOS_LINK},
    backend::Violation,
    theme::{c, generated::idx, tok, z},
    ui::controls::{BtnKind, button, radio_option},
};

type Cx<'a> = Context<'a, PhoenixApp>;

fn text(t: impl Into<SharedString>, size: f32, line: f32, weight: FontWeight, color: usize) -> gpui::Div {
    div().text_size(z(size)).line_height(z(line)).font_weight(weight).text_color(c(tok(color))).child(t.into())
}

pub fn bracket_links(t: &str) -> (String, Vec<Range<usize>>) {
    let mut plain = String::new();
    let mut ranges = Vec::new();
    let mut start = None;
    for ch in t.chars() {
        match ch {
            '[' => start = Some(plain.len()),
            ']' => {
                if let Some(s) = start.take() {
                    ranges.push(s..plain.len());
                }
            }
            _ => plain.push(ch),
        }
    }
    (plain, ranges)
}

fn link_style() -> HighlightStyle {
    HighlightStyle { color: Some(c(tok(idx::TEXT_LINK))), ..Default::default() }
}

fn linked(id: &'static str, raw: &str, urls: &'static [&'static str], size: f32, line: f32, color: usize) -> gpui::Div {
    let (plain, ranges) = bracket_links(raw);
    let styled = StyledText::new(plain).with_highlights(ranges.iter().map(|r| (r.clone(), link_style())));
    div().text_size(z(size)).line_height(z(line)).text_color(c(tok(color))).child(InteractiveText::new(id, styled).on_click(
        ranges,
        move |i, _, cx| {
            if let Some(url) = urls.get(i) {
                cx.open_url(url);
            }
        },
    ))
}

fn close_button(id: &'static str, on: impl Fn(&mut PhoenixApp, &mut Cx) + 'static, cx: &mut Cx) -> AnyElement {
    div()
        .id(id)
        .absolute()
        .top(z(8.))
        .right(z(8.))
        .size(z(40.))
        .rounded(z(8.))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .hover(|s| s.bg(c(tok(idx::CONTROL_ICON_ONLY_BACKGROUND_HOVER))))
        .on_click(cx.listener(move |a, _, _, cx| on(a, cx)))
        .child(svg().path(crate::icons::path("close")).size(z(20.)).text_color(c(tok(idx::CONTROL_ICON_ONLY_ICON_DEFAULT))))
        .into_any_element()
}

fn card(width: f32) -> gpui::Div {
    div()
        .relative()
        .w(z(width))
        .max_h(z(720.))
        .rounded(z(12.))
        .bg(c(tok(idx::BACKGROUND_SURFACE_HIGH)))
        .border_1()
        .border_color(c(tok(idx::BORDER_SUBTLE)))
        .flex()
        .flex_col()
}

fn section_label(t: impl Into<SharedString>, plain: bool) -> gpui::Div {
    text(t, 14., 18., FontWeight::MEDIUM, if plain { idx::TEXT_SUBTLE } else { idx::TEXT_MUTED })
}

fn bullet(t: impl Into<SharedString>) -> gpui::Div {
    div()
        .flex()
        .gap(z(8.))
        .child(text("\u{2022}", 16., 20., FontWeight::MEDIUM, idx::TEXT_DEFAULT))
        .child(div().flex_1().min_w_0().child(text(t, 16., 20., FontWeight::MEDIUM, idx::TEXT_DEFAULT)))
}

fn row_link(id: &'static str, label: SharedString, url: SharedString) -> AnyElement {
    div()
        .id(id)
        .w_full()
        .p(z(12.))
        .rounded(z(8.))
        .bg(c(tok(idx::BACKGROUND_MOD_SUBTLE)))
        .hover(|s| s.bg(c(tok(idx::BACKGROUND_MOD_NORMAL))))
        .cursor_pointer()
        .flex()
        .items_center()
        .gap(z(8.))
        .on_click(move |_, _, cx| cx.open_url(&url))
        .child(div().flex_1().min_w_0().child(text(label, 16., 20., FontWeight::MEDIUM, idx::TEXT_DEFAULT)))
        .child(svg().path(crate::icons::path("chevron-right")).size(z(20.)).text_color(c(tok(idx::INTERACTIVE_TEXT_DEFAULT))))
        .into_any_element()
}

fn expiration(v: &Violation) -> Option<String> {
    let date = v.expires?.with_timezone(&chrono::Local).date_naive();
    Some(crate::t!("login.appeal.until", date = crate::i18n::medium_date(date)).to_string())
}

fn policy_url(v: &Violation) -> SharedString {
    match v.explainer_link.as_deref() {
        Some(u) if !u.is_empty() => u.to_owned().into(),
        _ => GUIDELINES_LINK.into(),
    }
}

fn appeal_line(v: &Violation, cx: &mut Cx) -> AnyElement {
    if v.appealed {
        return text(crate::t!("login.appeal.requested"), 16., 20., FontWeight::NORMAL, idx::TEXT_MUTED).into_any_element();
    }
    let (plain, ranges) = bracket_links(&crate::t!("login.appeal.let_us_know"));
    let styled = StyledText::new(plain).with_highlights(ranges.iter().map(|r| (r.clone(), link_style())));
    let this = cx.entity().downgrade();
    div()
        .text_size(z(16.))
        .line_height(z(20.))
        .text_color(c(tok(idx::TEXT_MUTED)))
        .child(InteractiveText::new("appeal-let-us-know", styled).on_click(ranges, move |_, _, cx| {
            let _ = this.update(cx, gate::let_us_know);
        }))
        .into_any_element()
}

fn detail_card(v: &Violation, cx: &mut Cx) -> AnyElement {
    let (body, range) = super::login_gate::violation_text(v);
    let bold = HighlightStyle { font_weight: Some(FontWeight::BOLD), ..Default::default() };
    let heading = div()
        .pr(z(40.))
        .text_size(z(24.))
        .line_height(z(30.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(c(tok(idx::TEXT_STRONG)))
        .child(StyledText::new(body).with_highlights([(range, bold)]));
    let mut means = div().flex().flex_col().gap(z(8.)).child(section_label(crate::t!("login.appeal.means"), false));
    if let Some(until) = expiration(v) {
        means = means.child(bullet(until));
    }
    let url = policy_url(v);
    let policy = div()
        .id("appeal-policy")
        .w_full()
        .mt(z(16.))
        .p(z(16.))
        .rounded(z(8.))
        .border_1()
        .border_color(c(tok(idx::BORDER_SUBTLE)))
        .cursor_pointer()
        .hover(|s| s.bg(c(tok(idx::BACKGROUND_MOD_SUBTLE))))
        .flex()
        .items_center()
        .gap(z(12.))
        .on_click(move |_, _, cx| cx.open_url(&url))
        .child(svg().path(crate::icons::path("shield")).size(z(24.)).flex_none().text_color(c(tok(idx::BORDER_FOCUS))))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(text(crate::t!("login.appeal.learn_policy", policy = v.description.clone()), 16., 20., FontWeight::NORMAL, idx::TEXT_DEFAULT)),
        )
        .child(svg().path(crate::icons::path("chevron-right")).size(z(24.)).text_color(c(tok(idx::INTERACTIVE_TEXT_DEFAULT))));
    let can_do = div()
        .flex()
        .flex_col()
        .child(section_label(crate::t!("login.appeal.can_do"), false))
        .child(div().mt(z(8.)).child(linked(
            "appeal-standing-links",
            &crate::t!("login.appeal.good_standing"),
            &[TOS_LINK, GUIDELINES_LINK],
            14.,
            18.,
            idx::TEXT_DEFAULT,
        )))
        .child(policy)
        .child(div().mt(z(16.)).child(appeal_line(v, cx)));
    card(600.)
        .child(div().pt(z(24.)).px(z(24.)).child(heading))
        .child(div().id("appeal-detail-body").overflow_y_scroll().p(z(24.)).flex().flex_col().gap(z(24.)).child(means).child(can_do))
        .child(close_button("appeal-detail-close", gate::close_detail, cx))
        .into_any_element()
}

fn header(title: SharedString, subtitle: SharedString) -> gpui::Div {
    div()
        .pt(z(24.))
        .px(z(24.))
        .pb(z(16.))
        .flex()
        .flex_col()
        .items_center()
        .gap(z(8.))
        .text_center()
        .child(text(title, 24., 30., FontWeight::SEMIBOLD, idx::TEXT_STRONG))
        .child(text(subtitle, 16., 20., FontWeight::NORMAL, idx::TEXT_DEFAULT))
}

fn footer(children: Vec<AnyElement>) -> gpui::Div {
    div().px(z(24.)).pb(z(24.)).pt(z(8.)).flex().flex_row_reverse().gap(z(8.)).children(children)
}

fn speed_bump(v: &Violation, cx: &mut Cx) -> Vec<AnyElement> {
    let body = div()
        .px(z(24.))
        .pb(z(16.))
        .flex()
        .flex_col()
        .gap(z(8.))
        .child(text(crate::t!("login.appeal.policy"), 12., 16., FontWeight::SEMIBOLD, idx::TEXT_DEFAULT))
        .child(
            div()
                .p(z(16.))
                .rounded(z(8.))
                .bg(c(tok(idx::BACKGROUND_MOD_SUBTLE)))
                .child(text(capitalize(&v.description), 16., 20., FontWeight::SEMIBOLD, idx::TEXT_DEFAULT)),
        )
        .child(row_link("appeal-policy-link", crate::t!("login.appeal.policy_link"), policy_url(v)));
    let next = button("appeal-next", crate::t!("login.appeal.next"), BtnKind::Primary).on_click(cx.listener(|a, _, _, cx| gate::appeal_next(a, cx)));
    vec![
        header(crate::t!("login.appeal.title"), crate::t!("login.appeal.mistake")).into_any_element(),
        body.into_any_element(),
        footer(vec![next.into_any_element()]).into_any_element(),
    ]
}

pub fn capitalize(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(f) => f.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

fn collect_signal(appeal: &Appeal, cx: &mut Cx) -> Vec<AnyElement> {
    let mut list = div().px(z(24.)).pb(z(16.)).flex().flex_col().gap(z(8.));
    for s in SIGNALS {
        let selected = appeal.signal == Some(s);
        list = list.child(
            radio_option(("appeal-signal", s as usize), gate::signal_label(s), selected)
                .p(z(12.))
                .bg(c(tok(if selected { idx::BACKGROUND_MOD_NORMAL } else { idx::BACKGROUND_MOD_SUBTLE })))
                .hover(|d| d.bg(c(tok(idx::BACKGROUND_MOD_NORMAL))))
                .on_click(cx.listener(move |a, _, _, cx| gate::select_signal(a, s, cx))),
        );
    }
    list = list.child(div().mt(z(8.)).child(linked(
        "appeal-false-reports",
        &crate::t!("login.appeal.false_reports"),
        &[GUIDELINES_LINK],
        14.,
        18.,
        idx::TEXT_DEFAULT,
    )));
    let next = button("appeal-next", crate::t!("login.appeal.next"), BtnKind::Primary).on_click(cx.listener(|a, _, _, cx| gate::appeal_next(a, cx)));
    let back = button("appeal-back", crate::t!("login.appeal.back"), BtnKind::Secondary).on_click(cx.listener(|a, _, _, cx| gate::appeal_back(a, cx)));
    vec![
        header(crate::t!("login.appeal.title"), crate::t!("login.appeal.select_reason")).into_any_element(),
        list.into_any_element(),
        footer(vec![next.into_any_element(), back.into_any_element()]).into_any_element(),
    ]
}

fn confirm(appeal: &Appeal, v: &Violation, cx: &mut Cx) -> Vec<AnyElement> {
    let mut body = div().px(z(24.)).pb(z(16.)).flex().flex_col().gap(z(16.));
    if let Some(s) = appeal.signal {
        body = body.child(bullet(gate::signal_label(s)));
    }
    body = body
        .child(
            div()
                .p(z(16.))
                .rounded(z(8.))
                .bg(c(tok(idx::BACKGROUND_MOD_SUBTLE)))
                .child(text(capitalize(&v.description), 16., 20., FontWeight::SEMIBOLD, idx::TEXT_DEFAULT)),
        )
        .child(text(crate::t!("login.appeal.sent_to_team"), 12., 16., FontWeight::MEDIUM, idx::TEXT_DEFAULT));
    let error = appeal.error.clone().map(|e| div().px(z(24.)).pb(z(8.)).child(text(e, 16., 20., FontWeight::NORMAL, idx::TEXT_FEEDBACK_CRITICAL)));
    let submitting = appeal.submitting;
    let submit = button("appeal-submit", crate::t!("login.appeal.submit"), BtnKind::Critical)
        .when(submitting, |b| b.opacity(0.5))
        .on_click(cx.listener(|a, _, _, cx| gate::appeal_next(a, cx)));
    let back = button("appeal-back", crate::t!("login.appeal.back"), BtnKind::Secondary)
        .when(submitting, |b| b.opacity(0.5))
        .on_click(cx.listener(|a, _, _, cx| gate::appeal_back(a, cx)));
    let mut out = vec![header(crate::t!("login.appeal.title"), crate::t!("login.appeal.summary")).into_any_element(), body.into_any_element()];
    out.extend(error.map(IntoElement::into_any_element));
    out.push(footer(vec![submit.into_any_element(), back.into_any_element()]).into_any_element());
    out
}

fn sent(cx: &mut Cx) -> Vec<AnyElement> {
    let body = div()
        .px(z(24.))
        .pb(z(16.))
        .flex()
        .flex_col()
        .gap(z(8.))
        .child(div().mb(z(4.)).child(text(crate::t!("login.appeal.more"), 14., 18., FontWeight::SEMIBOLD, idx::TEXT_STRONG)))
        .child(row_link("appeal-guidelines", crate::t!("login.appeal.guidelines"), GUIDELINES_LINK.into()))
        .child(row_link("appeal-enforce", crate::t!("login.appeal.enforce"), HELP_LINK.into()));
    let done = button("appeal-done", crate::t!("login.appeal.done"), BtnKind::Primary).w_full().on_click(cx.listener(|a, _, _, cx| gate::appeal_next(a, cx)));
    vec![
        header(crate::t!("login.appeal.sent_title"), crate::t!("login.appeal.sent_body")).into_any_element(),
        body.into_any_element(),
        div().px(z(24.)).pb(z(24.)).child(done).into_any_element(),
    ]
}

fn appeal_card(appeal: &Appeal, v: &Violation, cx: &mut Cx) -> AnyElement {
    let children = match appeal.step {
        AppealStep::SpeedBump => speed_bump(v, cx),
        AppealStep::Signal => collect_signal(appeal, cx),
        AppealStep::Confirm => confirm(appeal, v, cx),
        AppealStep::Sent => sent(cx),
    };
    let mut el = card(500.).children(children);
    if appeal.step != AppealStep::Sent {
        el = el.child(close_button("appeal-close", gate::close_appeal, cx));
    }
    el.into_any_element()
}

fn overlay(id: &'static str, card: AnyElement, on_close: impl Fn(&mut PhoenixApp, &mut Cx) + 'static, cx: &mut Cx) -> AnyElement {
    div()
        .id(id)
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .occlude()
        .flex()
        .items_center()
        .justify_center()
        .on_mouse_down(gpui::MouseButton::Left, cx.listener(move |a, _, _, cx| on_close(a, cx)))
        .child(div().absolute().top_0().left_0().size_full().bg(c(tok(idx::BACKGROUND_SCRIM))))
        .child(div().occlude().on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation()).child(card))
        .into_any_element()
}

pub fn layers(app: &PhoenixApp, cx: &mut Cx) -> Vec<AnyElement> {
    let view = &app.login_ui.suspended;
    let mut out = Vec::new();
    let Some(id) = view.detail else { return out };
    let Some(v) = gate::violation(app, id).cloned() else { return out };
    let detail = detail_card(&v, cx);
    out.push(overlay("appeal-detail-layer", detail, gate::close_detail, cx));
    if let Some(appeal) = view.appeal.clone() {
        let card = appeal_card(&appeal, &v, cx);
        out.push(overlay("appeal-layer", card, gate::close_appeal, cx));
    }
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn bracket_links_strip_the_markers() {
        let (plain, ranges) = super::bracket_links("See our [Terms] and [Rules].");
        assert_eq!(plain, "See our Terms and Rules.");
        assert_eq!(ranges.iter().map(|r| &plain[r.clone()]).collect::<Vec<_>>(), ["Terms", "Rules"]);
        assert_eq!(super::capitalize("spam"), "Spam");
        assert_eq!(super::capitalize(""), "");
    }
}
