use gpui::{Context, SharedString, Window};

use crate::{
    app::PhoenixApp,
    backend::{AccountStatus, SUSPENDED_EXPIRED, SuspendedHub},
};

pub const CODE_LEN: usize = 6;
pub const PAGE: usize = 3;
pub const HELP_LINK: &str = "https://support.discord.com/hc/articles/18210965981847";

#[derive(Default)]
pub struct PhoneForm {
    pub error: Option<SharedString>,
    pub submitting: bool,
    pub pending_focus: bool,
    generation: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum HubState {
    #[default]
    Loading,
    Failed,
    Expired,
    Ready(SuspendedHub),
}

#[derive(Default)]
pub struct SuspendedView {
    pub hub: HubState,
    pub open: [bool; 2],
    pub shown: [usize; 2],
    generation: u64,
}

impl SuspendedView {
    pub fn shown(&self, list: usize, total: usize) -> usize {
        (PAGE + self.shown[list]).min(total)
    }

    pub fn next_page(&self, list: usize, total: usize) -> usize {
        total.saturating_sub(self.shown(list, total)).min(PAGE)
    }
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
    if app.login_account != Some(AccountStatus::PhoneAuthorization) || !app.login_ui.phone.pending_focus {
        return;
    }
    app.login_ui.phone.pending_focus = false;
    app.login_phone.update(cx, |s, cx| {
        s.set_value("", window, cx);
        s.focus(window, cx);
    });
}

pub fn on_phone_change(app: &mut PhoenixApp, window: &mut Window, cx: &mut Context<PhoenixApp>) {
    let value = app.login_phone.read(cx).value().to_string();
    let code = digits(&value);
    if code != value {
        app.login_phone.update(cx, |s, cx| s.set_value(code.clone(), window, cx));
    }
    if code.len() == CODE_LEN {
        submit_phone(app, code, window, cx);
    }
    cx.notify();
}

pub fn submit_phone(app: &mut PhoenixApp, code: String, window: &mut Window, cx: &mut Context<PhoenixApp>) {
    if app.login_ui.phone.submitting || app.login_account != Some(AccountStatus::PhoneAuthorization) {
        return;
    }
    let login = app.login_email.read(cx).value().to_string();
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
    let login = app.login_email.read(cx).value().to_string();
    let fut = app.backend.resend_phone_code(login);
    cx.background_executor().spawn(async move {
        let _ = fut.await;
    })
    .detach();
}

pub fn cancel_phone(app: &mut PhoenixApp, cx: &mut Context<PhoenixApp>) {
    let generation = app.login_ui.phone.generation + 1;
    app.login_ui.phone = PhoneForm { generation, ..Default::default() };
    app.login_account = None;
    app.login_error = None;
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
