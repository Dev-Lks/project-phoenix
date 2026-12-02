use gpui::Context;
use phoenix_backend::types::actions::{ActionReply, ActionRequest};
use phoenix_i18n::t;
use phoenix_model::Id;

use crate::ActionHost;

pub fn remind_message<H: ActionHost>(h: &mut H, channel: Id, msg: Id, due_unix: u64, cx: &mut Context<H>) {
    h.close_chat_menu();
    h.send_action(ActionRequest::Remind { channel, msg, due_unix }, Some(t!("msg.remind_set")), cx);
}

pub fn load_reminders_tab<H: ActionHost>(h: &mut H, cx: &mut Context<H>) {
    h.action(ActionRequest::Reminders, cx, move |a, r, cx| match r {
        Ok(ActionReply::Messages(m)) => crate::reminders::set(m),
        Ok(_) => {}
        Err(e) => a.toast(e.0.into(), cx),
    });
}
