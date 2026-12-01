use gpui::{AppContext as _, Context, Window};
use gpui_component::input::TextareaState;

pub use phoenix_login_ui::state::{
    AGE_VERIFICATION_LINK, APPEALS_LINK, Appeal, AppealStep, CODE_LEN, DSA_LINK, GUIDELINES_LINK, HELP_LINK, HubState, NOTE_MAX, PAGE, PhoneForm, SIGNALS, SOMETHING_ELSE,
    SuspendedView, TOS_LINK, signal_label,
};

use crate::{
    app::PhoenixApp,
    backend::{AccountStatus, SUSPENDED_EXPIRED, Violation},
};

pub fn dsa_eligible(app: &PhoenixApp) -> bool {
    phoenix_login_ui::state::dsa_eligible(&app.login_ui)
}

pub fn age_verify(app: &PhoenixApp, v: &Violation) -> bool {
    phoenix_login_ui::state::age_verify(&app.login_ui, v)
}

pub fn underage_decided(app: &PhoenixApp, v: &Violation) -> bool {
    phoenix_login_ui::state::underage_decided(&app.login_ui, v)
}

pub fn digits(value: &str) -> String {
    value.chars().filter(char::is_ascii_digit).take(CODE_LEN).collect()
}

pub fn enter(app: &mut PhoenixApp, status: AccountStatus, cx: &mut Context<PhoenixApp>) {
    match status {
        AccountStatus::PhoneAuthorization => {
            let generation = app.login_ui.phone.generation + 1;
            app.login_ui.phone = PhoneForm { pending_focus: true, generation, ..Default::default() };
        }
        AccountStatus::Suspended => load_hub(app, cx),
        _ => {}
    }
}

pub fn sync(app: &mut PhoenixApp, window: &mut Window, cx: &mut Context<PhoenixApp>) {
    if app.login.account != Some(AccountStatus::PhoneAuthorization) || !app.login_ui.phone.pending_focus {
        return;
    }
    app.login_ui.phone.pending_focus = false;
    app.login.phone.update(cx, |s, cx| {
        s.set_value("", window, cx);
        s.focus(window, cx);
    });
}

pub fn on_phone_change(app: &mut PhoenixApp, window: &mut Window, cx: &mut Context<PhoenixApp>) {
    let value = app.login.phone.read(cx).value().to_string();
    let code = digits(&value);
    if code != value {
        app.login.phone.update(cx, |s, cx| s.set_value(code.clone(), window, cx));
    }
    if code.len() == CODE_LEN {
        submit_phone(app, code, window, cx);
    }
    cx.notify();
}

pub fn submit_phone(app: &mut PhoenixApp, code: String, window: &mut Window, cx: &mut Context<PhoenixApp>) {
    if app.login_ui.phone.submitting || app.login.account != Some(AccountStatus::PhoneAuthorization) {
        return;
    }
    let login = app.login.email.read(cx).value().to_string();
    let generation = app.login_ui.phone.generation;
    let fut = app.backend.authorize_ip(login, code);
    app.login_ui.phone.submitting = true;
    cx.spawn_in(window, async move |this, cx| {
        let res = fut.await;
        let _ = this.update_in(cx, |a, window, cx| {
            if a.login_ui.phone.generation != generation {
                return;
            }
            a.login_ui.phone.submitting = false;
            match res {
                Ok(()) => a.submit_login(window, cx),
                Err(e) if !e.0.is_empty() => a.login_ui.phone.error = Some(e.0.into()),
                Err(_) => {}
            }
            cx.notify();
        });
    })
    .detach();
    cx.notify();
}

pub fn resend(app: &mut PhoenixApp, cx: &mut Context<PhoenixApp>) {
    let login = app.login.email.read(cx).value().to_string();
    let fut = app.backend.resend_phone_code(login);
    cx.background_executor().spawn(async move {
        let _ = fut.await;
    })
    .detach();
}

pub fn cancel_phone(app: &mut PhoenixApp, cx: &mut Context<PhoenixApp>) {
    let generation = app.login_ui.phone.generation + 1;
    app.login_ui.phone = PhoneForm { generation, ..Default::default() };
    app.login.account = None;
    app.login.error = None;
    cx.notify();
}

pub fn load_hub(app: &mut PhoenixApp, cx: &mut Context<PhoenixApp>) {
    let generation = app.login_ui.suspended.generation + 1;
    app.login_ui.suspended = SuspendedView { generation, ..Default::default() };
    let fut = app.backend.suspended_hub();
    cx.spawn(async move |this, cx| {
        let res = fut.await;
        let _ = this.update(cx, |a, cx| {
            if a.login_ui.suspended.generation != generation {
                return;
            }
            a.login_ui.suspended.hub = match res {
                Ok(hub) => HubState::Ready(hub),
                Err(e) if e.0 == SUSPENDED_EXPIRED => HubState::Expired,
                Err(_) => HubState::Failed,
            };
            cx.notify();
        });
    })
    .detach();
    cx.notify();
}

pub fn toggle(app: &mut PhoenixApp, list: usize, cx: &mut Context<PhoenixApp>) {
    app.login_ui.suspended.open[list] = !app.login_ui.suspended.open[list];
    cx.notify();
}

pub fn more(app: &mut PhoenixApp, list: usize, total: usize, cx: &mut Context<PhoenixApp>) {
    let step = app.login_ui.suspended.next_page(list, total);
    app.login_ui.suspended.shown[list] += step;
    cx.notify();
}

pub fn violation(app: &PhoenixApp, id: u64) -> Option<&Violation> {
    phoenix_login_ui::state::violation(&app.login_ui, id)
}

pub fn open_detail(app: &mut PhoenixApp, id: u64, cx: &mut Context<PhoenixApp>) {
    app.login_ui.suspended.detail = Some(id);
    cx.notify();
}

pub fn close_detail(app: &mut PhoenixApp, cx: &mut Context<PhoenixApp>) {
    app.login_ui.suspended.detail = None;
    app.login_ui.suspended.appeal = None;
    cx.notify();
}

pub fn let_us_know(app: &mut PhoenixApp, window: &mut Window, cx: &mut Context<PhoenixApp>) {
    let Some(id) = app.login_ui.suspended.detail else { return };
    let age = violation(app, id).is_some_and(|v| age_verify(app, v));
    let eligible = age || matches!(&app.login_ui.suspended.hub, HubState::Ready(h) if h.appeal_eligible);
    if !eligible {
        cx.open_url(APPEALS_LINK);
        return;
    }
    let note = dsa_eligible(app).then(|| cx.new(|cx| TextareaState::new(window, cx).auto_grow(4, 4).placeholder(crate::t!("login.appeal.note_placeholder"))));
    app.login_ui.suspended.appeal =
        Some(Appeal { violation: id, step: AppealStep::SpeedBump, signal: None, submitting: false, error: None, note, editing_note: false });
    cx.notify();
}

pub fn toggle_note(app: &mut PhoenixApp, cx: &mut Context<PhoenixApp>) {
    if let Some(a) = app.login_ui.suspended.appeal.as_mut() {
        a.editing_note = !a.editing_note;
    }
    cx.notify();
}

pub fn close_appeal(app: &mut PhoenixApp, cx: &mut Context<PhoenixApp>) {
    app.login_ui.suspended.appeal = None;
    cx.notify();
}

pub fn select_signal(app: &mut PhoenixApp, signal: u8, window: &mut Window, cx: &mut Context<PhoenixApp>) {
    let Some(a) = app.login_ui.suspended.appeal.as_mut() else { return };
    a.signal = Some(signal);
    if signal != SOMETHING_ELSE
        && let Some(note) = a.note.clone()
    {
        note.update(cx, |s, cx| s.set_value("", window, cx));
    }
    cx.notify();
}

pub fn appeal_next(app: &mut PhoenixApp, cx: &mut Context<PhoenixApp>) {
    let Some(step) = app.login_ui.suspended.appeal.as_ref().map(|a| a.step) else { return };
    match step.next() {
        Some(AppealStep::Sent) => return submit_appeal(app, cx),
        Some(next) => {
            if let Some(a) = app.login_ui.suspended.appeal.as_mut() {
                a.step = next;
            }
        }
        None => app.login_ui.suspended.appeal = None,
    }
    cx.notify();
}

pub fn appeal_back(app: &mut PhoenixApp, cx: &mut Context<PhoenixApp>) {
    let Some(a) = app.login_ui.suspended.appeal.as_mut() else { return };
    if a.submitting {
        return;
    }
    match a.step.prev() {
        Some(step) => a.step = step,
        None => app.login_ui.suspended.appeal = None,
    }
    cx.notify();
}

fn submit_appeal(app: &mut PhoenixApp, cx: &mut Context<PhoenixApp>) {
    let Some(a) = app.login_ui.suspended.appeal.as_mut() else { return };
    if a.submitting {
        return;
    }
    a.submitting = true;
    a.error = None;
    let (id, signal) = (a.violation, a.signal);
    let note = a.note_text(cx);
    let generation = app.login_ui.suspended.generation;
    let fut = app.backend.request_suspended_review(id, signal, note);
    cx.spawn(async move |this, cx| {
        let res = fut.await;
        let _ = this.update(cx, |app, cx| {
            let view = &mut app.login_ui.suspended;
            if view.generation != generation {
                return;
            }
            let Some(a) = view.appeal.as_mut().filter(|a| a.violation == id) else { return };
            a.submitting = false;
            match res {
                Ok(()) => {
                    a.step = AppealStep::Sent;
                    if let HubState::Ready(hub) = &mut view.hub
                        && let Some(v) = hub.violations.iter_mut().find(|v| v.id == id)
                    {
                        v.appealed = true;
                    }
                }
                Err(e) => a.error = Some(if e.0.is_empty() { crate::t!("login.appeal.error") } else { e.0.into() }),
            }
            cx.notify();
        });
    })
    .detach();
    cx.notify();
}

pub fn close_suspended(app: &mut PhoenixApp, window: &mut Window, cx: &mut Context<PhoenixApp>) {
    app.backend.close_suspended();
    let generation = app.login_ui.suspended.generation + 1;
    app.login_ui.suspended = SuspendedView { generation, ..Default::default() };
    app.return_to_login(window, cx);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_code_keeps_six_digits_like_the_client_boxes() {
        assert_eq!(digits("12a3 4-5"), "12345");
        assert_eq!(digits("123456789"), "123456");
        assert_eq!(digits("abc"), "");
        assert_eq!(digits("١٢٣"), "");
    }

    #[test]
    fn appeal_slides_follow_the_client_order() {
        assert_eq!(AppealStep::SpeedBump.next(), Some(AppealStep::Signal));
        assert_eq!(AppealStep::Signal.next(), Some(AppealStep::Confirm));
        assert_eq!(AppealStep::Confirm.next(), Some(AppealStep::Sent));
        assert_eq!(AppealStep::Sent.next(), None);
        assert_eq!(AppealStep::SpeedBump.prev(), None);
        assert_eq!(AppealStep::Confirm.prev(), Some(AppealStep::Signal));
        assert_eq!(AppealStep::Sent.prev(), None);
        assert_eq!(SIGNALS.len(), 4);
    }

    #[test]
    fn violations_page_by_three() {
        let v = SuspendedView::default();
        assert_eq!((v.shown(0, 7), v.next_page(0, 7)), (3, 3));
        let v = SuspendedView { shown: [3, 0], ..Default::default() };
        assert_eq!((v.shown(0, 7), v.next_page(0, 7)), (6, 1));
        let v = SuspendedView { shown: [6, 0], ..Default::default() };
        assert_eq!((v.shown(0, 7), v.next_page(0, 7)), (7, 0));
        assert_eq!(v.shown(1, 2), 2);
    }
}
