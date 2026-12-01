use std::rc::Rc;

use gpui::{AnyElement, Context, IntoElement, ParentElement, SharedString, Styled, Window, div, prelude::*};

use crate::{
    app::PhoenixApp,
    backend::{AccountStatus, BackendError},
    theme::z,
    ui::{
        controls::{BtnKind, button},
        login,
        modals::Modal,
    },
};

pub const WIDTH: f32 = 800.;

pub fn is_open() -> bool {
    crate::actions::with_modal(|m| matches!(m, Some(Modal::AddAccount)))
}

fn close_action(cx: &mut Context<PhoenixApp>) -> crate::ui::modal::Action {
    let e = cx.entity();
    Rc::new(move |_, cx| {
        crate::actions::close_modal();
        e.update(cx, |a, cx| {
            end(a);
            cx.notify();
        });
    })
}

fn back(a: &mut PhoenixApp, cx: &mut Context<PhoenixApp>) {
    crate::actions::close_modal();
    end(a);
    a.open_switch_accounts(cx);
}

pub fn end(a: &mut PhoenixApp) {
    if !a.login_ui.adding {
        return;
    }
    a.login_ui.adding = false;
    a.login_ui.clear_fields = true;
    a.backend.cancel_remote_auth();
    a.backend.reset_mfa();
    a.login_ui.qr = crate::auth::QrState::Idle;
    a.login_ui.qr_retry_gen += 1;
    a.login_ui.mfa = Default::default();
    a.login_ui.reveal_password = false;
    a.login.mfa_step = false;
    a.login.account = None;
    a.login.error = None;
}

pub fn sync(a: &mut PhoenixApp, window: &mut Window, cx: &mut Context<PhoenixApp>) {
    if a.login_ui.adding && !is_open() {
        end(a);
    }
    if !a.login_ui.clear_fields || a.screen != crate::app::Screen::Main {
        return;
    }
    a.login_ui.clear_fields = false;
    for f in [a.login.email.clone(), a.login.password.clone(), a.login.mfa.clone()] {
        f.update(cx, |s, cx| s.set_value("", window, cx));
    }
    a.login.password.update(cx, |s, cx| s.set_masked(true, window, cx));
}

fn form(app: &PhoenixApp, window: &Window, cx: &mut Context<PhoenixApp>) -> gpui::Div {
    let err: Option<&str> = app.login.error.as_ref().map(AsRef::<str>::as_ref);
    let (err_login, err_password) = match err.and_then(BackendError::field_errors) {
        Some(fields) => fields,
        None => (err, err),
    };
    let reveal = login::reveal_button(app.login_ui.reveal_password, cx);
    div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(z(20.))
        .child(
            div()
                .flex()
                .flex_col()
                .child(login::label(crate::t!("login.email")))
                .child(login::field(&app.login.email, 44., 10., err_login.is_some(), None, window, cx))
                .children(login::error_line(err_login)),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .child(login::label(crate::t!("login.password")))
                .child(login::field(&app.login.password, 40., 12., err_password.is_some(), Some(reveal), window, cx))
                .children(login::error_line(err_password))
                .child(div().mt(z(4.)).flex().child(login::text_link("addacct-forgot", crate::t!("login.forgot")))),
        )
}

pub fn render(app: &PhoenixApp, window: &mut Window, cx: &mut Context<PhoenixApp>) -> AnyElement {
    let close = close_action(cx);
    if app.login.mfa_step {
        return crate::ui::modal::frame("addacct-mfa", close, crate::ui::login_mfa::render(app, window, cx));
    }
    match app.login.account {
        Some(AccountStatus::PhoneAuthorization) => return crate::ui::modal::frame("addacct-gate", close, crate::ui::login_gate::phone_form(app, window, cx)),
        Some(s @ (AccountStatus::Disabled | AccountStatus::ScheduledForDeletion)) => return crate::ui::modal::frame("addacct-gate", close, login::account_status(app, s, cx)),
        _ => {}
    }
    let body = div().pb(z(8.)).flex().items_center().gap(z(32.)).child(form(app, window, cx)).child(login::qr_panel(app, cx));
    let back_btn = button("addacct-back", crate::t!("addacct.back"), BtnKind::Secondary).on_click(cx.listener(|a, _, _, cx| back(a, cx)));
    let label: SharedString = if app.login.busy { "…".into() } else { crate::t!("addacct.continue") };
    let go = button("addacct-continue", label, BtnKind::Primary).on_click(cx.listener(|a, _, w, cx| a.submit_login(w, cx)));
    let footer = div().w_full().flex().items_center().justify_between().child(back_btn).child(go);
    crate::ui::modals::card_with(WIDTH, crate::t!("addacct.title"), Some(crate::t!("addacct.subtitle")), body.into_any_element(), Some(footer.into_any_element()), close)
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::{app::Screen, mock::MockBackend};

    fn type_login(app: &mut PhoenixApp, who: &str, window: &mut Window, cx: &mut Context<PhoenixApp>) {
        app.login.email.update(cx, |s, cx| s.set_value(who, window, cx));
        app.login.password.update(cx, |s, cx| s.set_value("pw", window, cx));
        app.submit_login(window, cx);
    }

    fn signed_in(cx: &mut gpui::TestAppContext) -> gpui::WindowHandle<PhoenixApp> {
        crate::actions::close_modal();
        let backend = Arc::new(MockBackend::synchronous());
        cx.update(gpui_component::init);
        let window = cx.add_window(|w, cx| PhoenixApp::new(backend.clone(), w, cx));
        window.update(cx, |app, window, cx| type_login(app, "first@phoenix.demo", window, cx)).unwrap();
        cx.run_until_parked();
        window.update(cx, |app, _, _| assert!(app.screen == Screen::Main)).unwrap();
        window
    }

    #[gpui::test]
    fn adding_an_account_opens_a_modal_over_the_session(cx: &mut gpui::TestAppContext) {
        let window = signed_in(cx);
        window
            .update(cx, |app, _, cx| {
                let me = app.store.me.id;
                app.add_account(cx);
                assert!(is_open());
                assert!(app.login_ui.adding);
                assert!(app.screen == Screen::Main);
                assert_eq!(app.store.me.id, me);
            })
            .unwrap();
        crate::actions::close_modal();
    }

    #[gpui::test]
    fn cancelling_changes_nothing(cx: &mut gpui::TestAppContext) {
        let window = signed_in(cx);
        window
            .update(cx, |app, window, cx| {
                let me = app.store.me.id;
                app.add_account(cx);
                app.login.email.update(cx, |s, cx| s.set_value("other@phoenix.demo", window, cx));
                crate::actions::close_modal();
                sync(app, window, cx);
                assert!(!app.login_ui.adding);
                assert!(app.screen == Screen::Main);
                assert_eq!(app.store.me.id, me);
                assert!(app.login.email.read(cx).value().is_empty());
            })
            .unwrap();
    }

    #[gpui::test]
    fn a_failed_login_keeps_the_session_and_the_modal(cx: &mut gpui::TestAppContext) {
        let window = signed_in(cx);
        window
            .update(cx, |app, window, cx| {
                app.add_account(cx);
                type_login(app, "invalid@phoenix.demo", window, cx);
            })
            .unwrap();
        cx.run_until_parked();
        window
            .update(cx, |app, _, _| {
                assert!(is_open());
                assert!(app.login.error.is_some());
                assert!(app.screen == Screen::Main);
            })
            .unwrap();
        crate::actions::close_modal();
    }

    #[gpui::test]
    fn a_successful_login_closes_the_modal(cx: &mut gpui::TestAppContext) {
        let window = signed_in(cx);
        window
            .update(cx, |app, window, cx| {
                app.add_account(cx);
                type_login(app, "second@phoenix.demo", window, cx);
            })
            .unwrap();
        cx.run_until_parked();
        window
            .update(cx, |app, _, _| {
                assert!(!is_open());
                assert!(!app.login_ui.adding);
                assert!(app.screen == Screen::Main);
            })
            .unwrap();
    }

    #[gpui::test]
    fn a_suspended_account_closes_the_modal_and_opens_the_safety_hub(cx: &mut gpui::TestAppContext) {
        let window = signed_in(cx);
        window
            .update(cx, |app, window, cx| {
                app.add_account(cx);
                type_login(app, "suspended@phoenix.demo", window, cx);
            })
            .unwrap();
        cx.run_until_parked();
        window
            .update(cx, |app, window, cx| {
                assert!(!is_open());
                assert!(!app.login_ui.adding);
                assert!(app.screen == Screen::Main);
                assert_eq!(app.login.account, Some(AccountStatus::Suspended));
                assert!(matches!(app.login_ui.suspended.hub, crate::auth::gate::HubState::Ready(_)));
                crate::auth::gate::close_suspended(app, window, cx);
                assert_eq!(app.login.account, None);
                assert!(app.screen == Screen::Main);
            })
            .unwrap();
    }

    #[gpui::test]
    fn five_saved_accounts_show_the_limit_instead_of_the_modal(cx: &mut gpui::TestAppContext) {
        use crate::ui::modals::accounts::{MAX_ACCOUNTS, limit_shown, request_add};
        let window = signed_in(cx);
        window
            .update(cx, |app, _, cx| {
                app.open_switch_accounts(cx);
                assert!(!limit_shown());
                request_add(app, MAX_ACCOUNTS, cx);
                assert!(limit_shown());
                assert!(!is_open());
                assert!(!app.login_ui.adding);
                app.open_switch_accounts(cx);
                assert!(!limit_shown());
                request_add(app, MAX_ACCOUNTS - 1, cx);
                assert!(!limit_shown());
                assert!(is_open());
                assert!(app.login_ui.adding);
            })
            .unwrap();
        crate::actions::close_modal();
    }
}
