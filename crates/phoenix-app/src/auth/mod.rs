pub mod gate;

use gpui::Context;

use crate::{app::PhoenixApp, backend::ReadyData};
pub use phoenix_backend::types::auth::{MfaMethod, MfaOptions, MfaSlide, RemoteAuthUpdate};
pub use phoenix_backend::session::scanned_avatar;
pub use phoenix_login_ui::state::{BACKUP_WAIT, LoginForm, LoginUi, MfaFlow, QR_BACKOFF_MAX_MS, QR_BACKOFF_MIN_MS, QrState, clamp_code, next_backoff, qr_matrix};

pub fn ensure_qr(app: &mut PhoenixApp, cx: &mut Context<PhoenixApp>) {
    if (app.screen != crate::app::Screen::Login && !app.login_ui.adding) || app.login.busy || app.login.mfa_step || app.login.account.is_some() || app.login_ui.qr != QrState::Idle {
        return;
    }
    let Some(fut) = app.backend.remote_auth() else {
        app.login_ui.qr = QrState::Unavailable("QR login isn't available offline.".into());
        return;
    };
    app.login_ui.qr = QrState::Connecting;
    cx.spawn(async move |this, cx| {
        let res = fut.await;
        let _ = this.update(cx, |this, cx| finish(this, res, cx));
    })
    .detach();
}

fn finish(app: &mut PhoenixApp, res: Result<ReadyData, crate::backend::BackendError>, cx: &mut Context<PhoenixApp>) {
    match res {
        Ok(ready) => {
            app.login_ui.qr = QrState::Idle;
            app.login.error = None;
            app.apply_ready(ready, cx);
        }
        Err(e) if e.0.is_empty() => {
            if !matches!(app.login_ui.qr, QrState::Unavailable(_)) {
                app.login_ui.qr = QrState::Idle;
            }
        }
        Err(e) => {
            app.login_ui.qr = QrState::Unavailable(e.0);
            schedule_qr_retry(app, cx);
        }
    }
    cx.notify();
}

fn schedule_qr_retry(app: &mut PhoenixApp, cx: &mut Context<PhoenixApp>) {
    let delay = next_backoff(app.login_ui.qr_backoff_ms);
    app.login_ui.qr_backoff_ms = delay;
    app.login_ui.qr_retry_gen += 1;
    let generation = app.login_ui.qr_retry_gen;
    cx.spawn(async move |this, cx| {
        cx.background_executor().timer(std::time::Duration::from_millis(delay)).await;
        let _ = this.update(cx, |this, cx| {
            if this.login_ui.qr_retry_gen == generation && matches!(this.login_ui.qr, QrState::Unavailable(_)) {
                this.login_ui.qr = QrState::Idle;
                cx.notify();
            }
        });
    })
    .detach();
}

pub fn on_remote_auth(app: &mut PhoenixApp, u: RemoteAuthUpdate, cx: &mut Context<PhoenixApp>) {
    app.login_ui.qr = match u {
        RemoteAuthUpdate::Qr(url) => match qr_matrix(&url) {
            Some((modules, size)) => {
                app.login_ui.qr_backoff_ms = 0;
                QrState::Code { url, modules, size }
            }
            None => QrState::Unavailable("Could not draw the QR code.".into()),
        },
        RemoteAuthUpdate::Scanned { username, avatar } => QrState::Scanned { name: username, avatar },
        RemoteAuthUpdate::Ended(Some(msg)) => QrState::Unavailable(msg),
        RemoteAuthUpdate::Ended(None) => return,
    };
    if matches!(app.login_ui.qr, QrState::Unavailable(_)) {
        schedule_qr_retry(app, cx);
    }
}

pub fn retry_qr(app: &mut PhoenixApp, cx: &mut Context<PhoenixApp>) {
    app.backend.cancel_remote_auth();
    app.login_ui.qr = QrState::Idle;
    cx.notify();
}

pub fn start_mfa(app: &mut PhoenixApp, cx: &mut Context<PhoenixApp>) {
    app.backend.cancel_remote_auth();
    app.login_ui.qr = QrState::Idle;
    app.login.error = None;
    app.login.mfa_step = true;
    let flow = MfaFlow::new(app.backend.mfa_options());
    let slide = flow.slide;
    app.login_ui.mfa = flow;
    set_slide(app, slide, cx);
}

pub fn set_slide(app: &mut PhoenixApp, slide: MfaSlide, cx: &mut Context<PhoenixApp>) {
    app.login_ui.mfa.enter(slide);
    match slide {
        MfaSlide::Sms => send_sms(app, true, cx),
        MfaSlide::Backup => tick_backup(app, cx),
        _ => {}
    }
    cx.notify();
}

fn tick_backup(app: &mut PhoenixApp, cx: &mut Context<PhoenixApp>) {
    let generation = app.login_ui.mfa.generation;
    cx.spawn(async move |this, cx| {
        loop {
            cx.background_executor().timer(std::time::Duration::from_secs(1)).await;
            let more = this
                .update(cx, |this, cx| {
                    let flow = &mut this.login_ui.mfa;
                    if flow.generation != generation || flow.slide != MfaSlide::Backup || flow.backup_wait == 0 {
                        return false;
                    }
                    flow.backup_wait -= 1;
                    cx.notify();
                    flow.backup_wait > 0
                })
                .unwrap_or(false);
            if !more {
                break;
            }
        }
    })
    .detach();
}

pub fn send_sms(app: &mut PhoenixApp, initial: bool, cx: &mut Context<PhoenixApp>) {
    let generation = app.login_ui.mfa.generation;
    if initial {
        app.login_ui.mfa.sms_sending = true;
    }
    let fut = app.backend.send_mfa_sms();
    cx.spawn(async move |this, cx| {
        let res = fut.await;
        let _ = this.update(cx, |this, cx| {
            let flow = &mut this.login_ui.mfa;
            if flow.generation != generation {
                return;
            }
            if initial {
                flow.sms_sending = false;
            }
            match res {
                Ok(phone) => flow.sms_phone = Some(phone.into()),
                Err(e) => flow.error = Some(e.0.into()),
            }
            cx.notify();
        });
    })
    .detach();
}

pub fn sync(app: &mut PhoenixApp, window: &mut gpui::Window, cx: &mut Context<PhoenixApp>) {
    if !app.login.mfa_step || !app.login_ui.mfa.pending_input {
        return;
    }
    app.login_ui.mfa.pending_input = false;
    let placeholder = crate::i18n::t(app.login_ui.mfa.slide.placeholder_key(), &[]);
    app.login.mfa.update(cx, |s, cx| {
        s.set_value("", window, cx);
        s.set_placeholder(placeholder, window, cx);
        s.focus(window, cx);
    });
}

pub fn on_code_change(app: &mut PhoenixApp, window: &mut gpui::Window, cx: &mut Context<PhoenixApp>) {
    let Some(max) = app.login_ui.mfa.slide.max_len() else { return };
    let value = app.login.mfa.read(cx).value().to_string();
    if let Some(cut) = clamp_code(&value, max) {
        app.login.mfa.update(cx, |s, cx| s.set_value(cut, window, cx));
    }
    if app.login_ui.mfa.slide == MfaSlide::BackupAck {
        app.login_ui.mfa.error = None;
    }
    cx.notify();
}

pub fn go_back(app: &mut PhoenixApp, cx: &mut Context<PhoenixApp>) {
    app.backend.reset_mfa();
    app.login.mfa_step = false;
    app.login_ui.mfa = MfaFlow::default();
    app.login.error = None;
    app.login.busy = false;
    cx.notify();
}

pub fn webauthn(app: &mut PhoenixApp, cx: &mut Context<PhoenixApp>) {
    app.login_ui.mfa.error = Some(crate::t!("login_mfa.error_generic"));
    cx.notify();
}

pub fn submit_mfa(app: &mut PhoenixApp, cx: &mut Context<PhoenixApp>) {
    let flow = &app.login_ui.mfa;
    if flow.submitting {
        return;
    }
    let code = app.login.mfa.read(cx).value().to_string();
    let Some((method, data)) = flow.slide.payload(&code) else { return };
    let generation = flow.generation;
    let fut = app.backend.login_mfa(method, data);
    app.login_ui.mfa.submitting = true;
    app.login_ui.mfa.error = None;
    cx.notify();
    cx.spawn(async move |this, cx| {
        let res = fut.await;
        let _ = this.update(cx, |this, cx| {
            match res {
                Ok(ready) => {
                    this.login.mfa_step = false;
                    this.login_ui = LoginUi::default();
                    this.backend.cancel_remote_auth();
                    this.apply_ready(ready, cx);
                }
                Err(e) if this.login_ui.mfa.generation == generation => {
                    this.login_ui.mfa.submitting = false;
                    this.login_ui.mfa.error = Some(e.0.into());
                }
                Err(_) => {}
            }
            cx.notify();
        });
    })
    .detach();
}
