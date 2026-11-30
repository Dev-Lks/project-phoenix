use gpui::{
    AnyElement, Context, Focusable, FontWeight, HighlightStyle, InteractiveText, IntoElement, ParentElement, SharedString, Styled,
    StyledText, Window, div, prelude::*, px, svg,
};
use gpui_component::input::Input;

use crate::{
    app::PhoenixApp,
    auth::gate::{self, CODE_LEN, HubState},
    backend::Violation,
    theme::{c, generated::idx, tok, z},
    ui::{
        controls::{BtnKind, button},
        settings::nested::{Standing, standing_card},
    },
};

type Cx<'a> = Context<'a, PhoenixApp>;

fn text(t: impl Into<SharedString>, size: f32, line: f32, weight: FontWeight, color: usize) -> gpui::Div {
    div().text_size(z(size)).line_height(z(line)).font_weight(weight).text_color(c(tok(color))).child(t.into())
}

fn code_boxes(app: &PhoenixApp, window: &Window, cx: &Cx) -> AnyElement {
    let state = app.login_phone.read(cx);
    let focused = state.focus_handle(cx).is_focused(window);
    let value: Vec<char> = state.value().chars().collect();
    let mut row = div().relative().flex().items_center().justify_center();
    for i in 0..CODE_LEN {
        if i == CODE_LEN / 2 {
            row = row.child(div().w(z(16.)));
        }
        let active = focused && i == value.len().min(CODE_LEN - 1);
        row = row.child(
            div()
                .mx(z(4.))
                .w(z(40.))
                .h(z(48.))
                .rounded(z(8.))
                .border_1()
                .border_color(c(tok(if active { idx::INPUT_BORDER_ACTIVE } else { idx::INPUT_BORDER_DEFAULT })))
                .bg(c(tok(idx::INPUT_BACKGROUND_DEFAULT)))
                .flex()
                .items_center()
                .justify_center()
                .text_size(z(24.))
                .text_color(c(tok(idx::INPUT_TEXT_DEFAULT)))
                .children(value.get(i).map(|ch| SharedString::from(ch.to_string()))),
        );
    }
    let hidden = div().absolute().top_0().left_0().w(px(1.)).h(px(1.)).overflow_hidden().opacity(0.).child(Input::new(&app.login_phone));
    div()
        .id("login-phone-code")
        .relative()
        .cursor_text()
        .on_click(cx.listener(|a, _, window, cx| a.login_phone.update(cx, |s, cx| s.focus(window, cx))))
        .child(row)
        .child(hidden)
        .into_any_element()
}

fn resend_subtitle(cx: &Cx) -> AnyElement {
    let lead = crate::t!("login.phone.subtitle").to_string();
    let link = crate::t!("login.phone.resend").to_string();
    let full = format!("{lead}{link}");
    let range = lead.len()..full.len();
    let style = HighlightStyle { color: Some(c(tok(idx::TEXT_LINK))), ..Default::default() };
    let styled = StyledText::new(full).with_highlights([(range.clone(), style)]);
    let this = cx.entity().downgrade();
    div()
        .mb(z(20.))
        .text_size(z(16.))
        .line_height(z(20.))
        .text_color(c(tok(idx::TEXT_DEFAULT)))
        .text_center()
        .child(InteractiveText::new("login-phone-resend", styled).on_click(vec![range], move |_, _, cx| {
            let _ = this.update(cx, gate::resend);
        }))
        .into_any_element()
}

pub fn phone_form(app: &PhoenixApp, window: &Window, cx: &mut Cx) -> AnyElement {
    let error = app.login_ui.phone.error.clone().map(|e| div().mt(z(8.)).child(text(e, 14., 18., FontWeight::NORMAL, idx::TEXT_FEEDBACK_CRITICAL)));
    let cancel = button("login-phone-cancel", crate::t!("common.cancel"), BtnKind::Secondary)
        .w_full()
        .on_click(cx.listener(|a, _, _, cx| gate::cancel_phone(a, cx)));
    super::login::card()
        .w(z(480.))
        .p(z(32.))
        .flex()
        .flex_col()
        .child(
            div()
                .mb(z(8.))
                .text_size(z(24.))
                .line_height(z(32.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(c(tok(idx::TEXT_STRONG)))
                .text_center()
                .child(crate::t!("login.phone.title")),
        )
        .child(resend_subtitle(cx))
        .child(div().flex().flex_col().child(code_boxes(app, window, cx)).children(error))
        .child(div().mt(z(20.)).child(cancel))
        .into_any_element()
}

fn notice_button(id: &'static str, label: SharedString) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .ml(z(10.))
        .h(z(24.))
        .px(z(10.))
        .flex()
        .items_center()
        .rounded(z(3.))
        .border_1()
        .border_color(c(tok(idx::TEXT_OVERLAY_LIGHT)))
        .line_height(z(22.))
        .cursor_pointer()
        .hover(|s| s.bg(c(tok(idx::BACKGROUND_MOD_SUBTLE))))
        .child(label)
}

fn nagbar(message: SharedString, action: gpui::Stateful<gpui::Div>) -> gpui::Div {
    div()
        .w_full()
        .min_h(z(36.))
        .px(z(28.))
        .bg(c(tok(idx::NOTICE_BACKGROUND_CRITICAL)))
        .flex()
        .flex_wrap()
        .items_center()
        .justify_center()
        .text_size(z(16.))
        .line_height(z(36.))
        .text_color(c(tok(idx::TEXT_OVERLAY_LIGHT)))
        .child(message)
        .child(action)
}

pub(crate) fn inline_notice(message: SharedString, action: Option<AnyElement>) -> gpui::Div {
    div()
        .w_full()
        .flex()
        .items_start()
        .gap(z(16.))
        .p(z(12.))
        .rounded(z(8.))
        .bg(c(tok(idx::BACKGROUND_FEEDBACK_MOD_CRITICAL)))
        .border_1()
        .border_color(c(tok(idx::INLINENOTICE_BORDER_CRITICAL)))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .gap(z(8.))
                .child(
                    div().h(z(18.)).flex().flex_none().items_center().child(
                        svg().path(crate::icons::path("settings/circle-error")).size(z(16.)).text_color(c(tok(idx::ICON_FEEDBACK_CRITICAL))),
                    ),
                )
                .child(div().flex_1().min_w_0().child(text(message, 14., 18., FontWeight::NORMAL, idx::TEXT_DEFAULT))),
        )
        .children(action)
}

fn badge(label: SharedString, new: bool) -> gpui::Div {
    div()
        .px(z(6.))
        .py(z(3.))
        .rounded(z(8.))
        .bg(c(tok(if new { idx::BRAND_500 } else { idx::BACKGROUND_BASE_LOWEST })))
        .text_size(z(12.))
        .line_height(z(16.))
        .font_weight(if new { FontWeight::SEMIBOLD } else { FontWeight::NORMAL })
        .text_color(if new { gpui::white() } else { c(tok(idx::TEXT_DEFAULT)) })
        .child(label)
}

pub fn violation_text(v: &Violation) -> (String, std::ops::Range<usize>) {
    let mark = "\u{1}";
    let raw = match &v.guild {
        Some((name, true)) => crate::t!("login.suspended.guild_owner", guild = name.clone(), description = mark),
        Some((name, false)) => crate::t!("login.suspended.guild_member", guild = name.clone(), description = mark),
        None => crate::t!("login.suspended.broke_rules", description = mark),
    };
    let (head, tail) = raw.split_once(mark).unwrap_or((raw.as_ref(), ""));
    let start = head.len();
    (format!("{head}{}{tail}", v.description), start..start + v.description.len())
}

fn violation_row(v: &Violation, now: chrono::DateTime<chrono::Utc>, cx: &mut Cx) -> AnyElement {
    let at = ((v.id >> 22) as i64 + 1_420_070_400_000) / 1000;
    let age = now.timestamp() - at;
    let label = if age.abs() < 86_400 {
        badge(crate::t!("login.suspended.new"), true)
    } else {
        badge(crate::ui::settings::sessions::from_now(age).into(), false)
    };
    let (body, range) = violation_text(v);
    let hl = HighlightStyle { font_weight: Some(FontWeight::SEMIBOLD), ..Default::default() };
    let id = v.id;
    div()
        .id(("suspended-violation", id as usize))
        .cursor_pointer()
        .on_click(cx.listener(move |a, _, _, cx| gate::open_detail(a, id, cx)))
        .w_full()
        .mt(z(8.))
        .mx(z(4.))
        .p(z(16.))
        .rounded(z(8.))
        .bg(c(tok(idx::BACKGROUND_MOD_STRONG)))
        .when(age.abs() < 86_400, |d| d.border_1().border_color(c(tok(idx::BRAND_500))))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(z(8.))
                .child(div().flex().child(label))
                .child(
                    div()
                        .text_size(z(20.))
                        .line_height(z(24.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(c(tok(idx::TEXT_STRONG)))
                        .child(StyledText::new(body).with_highlights([(range, hl)])),
                ),
        )
        .into_any_element()
}

fn violations(app: &PhoenixApp, list: usize, items: &[Violation], now: chrono::DateTime<chrono::Utc>, cx: &mut Cx) -> AnyElement {
    let view = &app.login_ui.suspended;
    let open = view.open[list];
    let active = list == 0;
    let count = items.len().to_string();
    let title = if active {
        crate::t!("login.suspended.active", count = count)
    } else {
        crate::t!("login.suspended.expired", count = count)
    };
    let subtitle = if active { crate::t!("login.suspended.active_d") } else { crate::t!("login.suspended.expired_d") };
    let header = div()
        .id(("suspended-violations", list))
        .w_full()
        .p(z(8.))
        .flex()
        .items_center()
        .cursor_pointer()
        .on_click(cx.listener(move |a, _, _, cx| gate::toggle(a, list, cx)))
        .child(
            div().m(z(5.)).size(z(40.)).flex_none().rounded(z(16.)).bg(c(tok(idx::BACKGROUND_BASE_LOWEST))).flex().items_center().justify_center().child(
                svg()
                    .path(crate::icons::path("standing/warning"))
                    .size(z(24.))
                    .text_color(c(tok(if active { idx::INTERACTIVE_TEXT_ACTIVE } else { idx::ICON_MUTED }))),
            ),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .mx(z(10.))
                .flex()
                .flex_col()
                .child(text(title, 16., 20., FontWeight::SEMIBOLD, idx::TEXT_DEFAULT))
                .child(text(subtitle, 14., 18., FontWeight::NORMAL, idx::TEXT_MUTED)),
        )
        .child(
            svg()
                .path(crate::icons::path("chevron"))
                .m(z(8.))
                .size(z(18.))
                .text_color(c(tok(idx::INTERACTIVE_TEXT_DEFAULT)))
                .when(open, |s| s.with_transformation(gpui::Transformation::rotate(gpui::radians(std::f32::consts::PI)))),
        );
    let mut body = None;
    if open {
        let shown = view.shown(list, items.len());
        let step = view.next_page(list, items.len());
        let total = items.len();
        let mut col = div().w_full().p(z(8.)).flex().flex_col().items_center().gap(z(8.)).child(div().w_full().h(px(1.)).bg(c(tok(idx::BORDER_SUBTLE))));
        col = col.children(items[..shown].iter().map(|v| violation_row(v, now, cx)).collect::<Vec<_>>());
        if shown < total {
            col = col.child(div().w_full().h(px(1.)).bg(c(tok(idx::BORDER_SUBTLE)))).child(
                div()
                    .id(("suspended-more", list))
                    .mt(z(-8.))
                    .px(z(64.))
                    .py(z(8.))
                    .rounded_b(z(8.))
                    .bg(c(tok(idx::BACKGROUND_MOD_SUBTLE)))
                    .text_size(z(13.))
                    .text_color(gpui::white())
                    .cursor_pointer()
                    .on_click(cx.listener(move |a, _, _, cx| gate::more(a, list, total, cx)))
                    .child(crate::t!("login.suspended.more", count = step.to_string())),
            );
        }
        if items.is_empty() {
            let empty = if active {
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(z(8.))
                    .child(text(crate::t!("login.suspended.no_active"), 16., 20., FontWeight::SEMIBOLD, idx::TEXT_STRONG))
                    .child(text(crate::t!("login.suspended.no_active_d"), 12., 16., FontWeight::NORMAL, idx::TEXT_DEFAULT))
            } else {
                div().child(text(crate::t!("login.suspended.no_expired"), 12., 16., FontWeight::NORMAL, idx::TEXT_DEFAULT))
            };
            col = col.child(div().my(z(12.)).child(empty));
        }
        body = Some(col);
    }
    div().w_full().mb(z(8.)).rounded(z(8.)).bg(c(tok(idx::BACKGROUND_BASE_LOWER))).child(header).children(body).into_any_element()
}

pub fn suspended_page(app: &PhoenixApp, cx: &mut Cx) -> AnyElement {
    let learn = notice_button("suspended-learn-more", crate::t!("login.suspended.learn_more")).on_click(|_, _, cx| cx.open_url(gate::HELP_LINK));
    let now = chrono::Utc::now();
    let mut page = div().w_full().max_w(z(740.)).px(z(40.)).pt(z(64.)).pb(z(80.)).flex().flex_col().gap(z(32.));
    match &app.login_ui.suspended.hub {
        HubState::Expired => {
            let login = button("suspended-login", crate::t!("login.suspended.log_in"), BtnKind::Secondary)
                .on_click(cx.listener(|a, _, window, cx| gate::close_suspended(a, window, cx)));
            page = page.child(inline_notice(crate::t!("login.suspended.expired_session"), Some(login.into_any_element())));
        }
        HubState::Loading => page = page.child(div().flex().justify_center().child(crate::ui::spinner::spinner())),
        HubState::Failed => {
            let retry = notice_button("suspended-retry", crate::t!("login.suspended.retry")).on_click(cx.listener(|a, _, _, cx| gate::load_hub(a, cx)));
            page = page.child(div().rounded_b(z(10.)).mt(z(-24.)).overflow_hidden().child(nagbar(crate::t!("login.suspended.fetch_failed"), retry)));
        }
        HubState::Ready(hub) => {
            let (active, expired) = hub.split(now);
            let mut col = div().flex().flex_col().child(standing_card(Standing::from_state(hub.state), None));
            if !active.is_empty() || !expired.is_empty() {
                col = col.child(violations(app, 0, &active, now, cx)).child(violations(app, 1, &expired, now, cx));
            }
            page = page.child(col);
        }
    }
    let layers = super::login_appeal::layers(app, cx);
    let page = div()
        .id("suspended-page")
        .size_full()
        .pt(z(crate::theme::m::TITLE_BAR_H))
        .bg(c(tok(idx::BACKGROUND_BASE_LOW)))
        .flex()
        .flex_col()
        .items_center()
        .overflow_y_scroll()
        .child(nagbar(crate::t!("login.suspended.banner"), learn))
        .child(page);
    div().relative().size_full().child(page).children(layers).into_any_element()
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use crate::{app::PhoenixApp, auth::gate, backend::AccountStatus, mock::MockBackend};

    fn login(app: &mut PhoenixApp, who: &str, window: &mut gpui::Window, cx: &mut gpui::Context<PhoenixApp>) {
        app.login_email.update(cx, |s, cx| s.set_value(who, window, cx));
        app.login_password.update(cx, |s, cx| s.set_value("pw", window, cx));
        app.submit_login(window, cx);
    }

    #[test]
    fn violation_lines_follow_the_client_strings() {
        let v = |guild: Option<(&str, bool)>| crate::backend::Violation {
            id: 1,
            description: "Spam".into(),
            expires: None,
            guild: guild.map(|(n, o)| (n.to_owned(), o)),
            ..Default::default()
        };
        let (text, range) = super::violation_text(&v(None));
        assert_eq!(&text[range], "Spam");
        assert!(text.ends_with("Spam."));
        let (text, range) = super::violation_text(&v(Some(("Srv", true))));
        assert!(text.contains("Srv") && text.ends_with("Spam.") && &text[range] == "Spam");
        let (text, range) = super::violation_text(&v(Some(("Srv", false))));
        assert!(text.contains("Srv") && text.ends_with("Spam") && &text[range] == "Spam");
    }

    #[gpui::test]
    fn new_location_code_authorizes_then_logs_in(cx: &mut gpui::TestAppContext) {
        let backend = Arc::new(MockBackend::synchronous());
        cx.update(gpui_component::init);
        let window = cx.add_window(|w, cx| PhoenixApp::new(backend.clone(), w, cx));
        window.update(cx, |app, window, cx| login(app, "location@phoenix.demo", window, cx)).unwrap();
        cx.run_until_parked();
        window
            .update(cx, |app, window, cx| {
                assert_eq!(app.login_account, Some(AccountStatus::PhoneAuthorization));
                assert!(app.login_error.is_none());
                gate::submit_phone(app, "000000".into(), window, cx);
            })
            .unwrap();
        cx.run_until_parked();
        window
            .update(cx, |app, window, cx| {
                assert_eq!(app.login_ui.phone.error.as_deref(), Some("Invalid verification code"));
                assert_eq!(app.login_account, Some(AccountStatus::PhoneAuthorization));
                gate::submit_phone(app, "123456".into(), window, cx);
            })
            .unwrap();
        cx.run_until_parked();
        window
            .update(cx, |app, _, _| {
                assert_eq!(app.login_account, None);
                assert!(app.screen != crate::app::Screen::Login);
            })
            .unwrap();
    }

    #[gpui::test]
    fn cancel_keeps_the_typed_login(cx: &mut gpui::TestAppContext) {
        let backend = Arc::new(MockBackend::synchronous());
        cx.update(gpui_component::init);
        let window = cx.add_window(|w, cx| PhoenixApp::new(backend.clone(), w, cx));
        window.update(cx, |app, window, cx| login(app, "location@phoenix.demo", window, cx)).unwrap();
        cx.run_until_parked();
        window
            .update(cx, |app, _, cx| {
                gate::cancel_phone(app, cx);
                assert_eq!(app.login_account, None);
                assert_eq!(app.login_email.read(cx).value().as_ref(), "location@phoenix.demo");
            })
            .unwrap();
    }

    #[gpui::test]
    fn suspended_login_opens_the_safety_hub_and_log_in_goes_back(cx: &mut gpui::TestAppContext) {
        let backend = Arc::new(MockBackend::synchronous());
        cx.update(gpui_component::init);
        let window = cx.add_window(|w, cx| PhoenixApp::new(backend.clone(), w, cx));
        window.update(cx, |app, window, cx| login(app, "suspended@phoenix.demo", window, cx)).unwrap();
        cx.run_until_parked();
        window
            .update(cx, |app, window, cx| {
                assert_eq!(app.login_account, Some(AccountStatus::Suspended));
                let gate::HubState::Ready(hub) = &app.login_ui.suspended.hub else { panic!("hub not loaded") };
                assert_eq!(hub.state, 500);
                let (active, _) = hub.split(chrono::Utc::now());
                let id = active[0].id;
                assert!(!active[0].appealed);
                gate::toggle(app, 0, cx);
                gate::more(app, 0, 4, cx);
                assert_eq!(app.login_ui.suspended.shown(0, 4), 4);
                gate::open_detail(app, id, cx);
                gate::let_us_know(app, window, cx);
                assert_eq!(app.login_ui.suspended.appeal.as_ref().map(|a| a.step), Some(gate::AppealStep::SpeedBump));
                assert!(app.login_ui.suspended.appeal.as_ref().is_some_and(|a| a.note.is_some()));
                gate::appeal_back(app, cx);
                assert!(app.login_ui.suspended.appeal.is_none());
                assert_eq!(app.login_ui.suspended.detail, Some(id));
                gate::let_us_know(app, window, cx);
                gate::appeal_next(app, cx);
                gate::select_signal(app, gate::SOMETHING_ELSE, window, cx);
                let note = app.login_ui.suspended.appeal.as_ref().and_then(|a| a.note.clone()).unwrap();
                note.update(cx, |s, cx| s.set_value("context", window, cx));
                assert_eq!(app.login_ui.suspended.appeal.as_ref().unwrap().note_text(cx), "context");
                gate::select_signal(app, 2, window, cx);
                assert_eq!(app.login_ui.suspended.appeal.as_ref().unwrap().note_text(cx), "");
                gate::toggle_note(app, cx);
                assert!(app.login_ui.suspended.appeal.as_ref().unwrap().editing_note);
                gate::appeal_next(app, cx);
                assert_eq!(app.login_ui.suspended.appeal.as_ref().map(|a| a.step), Some(gate::AppealStep::Confirm));
                gate::appeal_next(app, cx);
            })
            .unwrap();
        cx.run_until_parked();
        window
            .update(cx, |app, window, cx| {
                let appeal = app.login_ui.suspended.appeal.clone().expect("appeal open");
                assert_eq!((appeal.step, appeal.signal, appeal.error), (gate::AppealStep::Sent, Some(2), None));
                assert!(gate::violation(app, appeal.violation).is_some_and(|v| v.appealed));
                gate::appeal_next(app, cx);
                assert!(app.login_ui.suspended.appeal.is_none());
                gate::close_detail(app, cx);
                assert!(app.login_ui.suspended.detail.is_none());
                gate::close_suspended(app, window, cx);
                assert_eq!(app.login_account, None);
                assert!(app.login_email.read(cx).value().is_empty());
                assert_eq!(app.login_ui.suspended.hub, gate::HubState::Loading);
            })
            .unwrap();
        window.update(cx, |app, window, cx| login(app, "suspended-expired@phoenix.demo", window, cx)).unwrap();
        cx.run_until_parked();
        window
            .update(cx, |app, _, _| {
                assert_eq!(app.login_account, Some(AccountStatus::Suspended));
                assert_eq!(app.login_ui.suspended.hub, gate::HubState::Expired);
            })
            .unwrap();
    }
}
