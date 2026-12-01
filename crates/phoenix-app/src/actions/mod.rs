pub mod admin;
pub mod channel;
pub mod exec;
pub mod guard;
pub mod message;
pub mod mock;
pub mod pins;
pub mod thread;
pub mod user;

use std::cell::RefCell;

use gpui::{AnyElement, Context, Window};

use crate::{
    app::PhoenixApp,
    backend::BackendError,
    model::Id,
};

pub use crate::ui::modals::Modal;
pub use phoenix_backend::types::actions::{ActionReply, ActionRequest, EventPlace};

thread_local! {
    pub(crate) static MODAL: RefCell<Option<Modal>> = const { RefCell::new(None) };
}

pub fn open_modal(m: Modal, window: Option<&mut Window>) {
    MODAL.with(|s| *s.borrow_mut() = Some(m));
    if let Some(w) = window {
        w.refresh();
    }
}

pub fn close_modal() {
    MODAL.with(|s| *s.borrow_mut() = None);
    crate::ui::unsaved::clear();
}

pub fn with_modal<R>(f: impl FnOnce(&mut Option<Modal>) -> R) -> R {
    MODAL.with(|s| f(&mut s.borrow_mut()))
}

pub fn overlays(app: &mut PhoenixApp, window: &mut Window, cx: &mut Context<PhoenixApp>) -> Vec<AnyElement> {
    crate::ui::modals::prepare(window, cx);
    if crate::ui::modals::add_account::is_open() {
        return vec![crate::ui::modals::add_account::render(app, window, cx)];
    }
    crate::ui::modals::render(app, cx).into_iter().collect()
}

impl PhoenixApp {
    pub fn action(
        &mut self,
        req: ActionRequest,
        cx: &mut Context<Self>,
        done: impl FnOnce(&mut Self, Result<ActionReply, BackendError>, &mut Context<Self>) + 'static,
    ) {
        let fut = self.backend.action(req);
        cx.spawn(async move |this, cx| {
            let res = fut.await;
            let _ = this.update(cx, |this, cx| {
                done(this, res, cx);
                cx.notify();
            });
        })
        .detach();
    }

    pub fn action_toast(&mut self, req: ActionRequest, ok: Option<gpui::SharedString>, cx: &mut Context<Self>) {
        self.action(req, cx, move |a, r, cx| match r {
            Ok(_) => {
                if let Some(ok) = ok {
                    a.parity_toast(ok, cx)
                }
            }
            Err(e) => a.parity_toast(e.0, cx),
        });
    }
}

pub use phoenix_backend::perms::{
    ADMINISTRATOR, CREATE_PUBLIC_THREADS, DEAFEN_MEMBERS, MANAGE_CHANNELS, MANAGE_GUILD, MANAGE_MESSAGES, MANAGE_NICKNAMES, MANAGE_ROLES,
    MODERATE_MEMBERS, MOVE_MEMBERS, MUTE_MEMBERS,
};
pub use phoenix_backend::reminders::now_unix;

pub fn has(app: &PhoenixApp, guild: Option<Id>, bit: u64) -> bool {
    guild.is_some_and(|g| phoenix_backend::perms::has_perm(app.backend.guild_permissions(g), bit))
}
