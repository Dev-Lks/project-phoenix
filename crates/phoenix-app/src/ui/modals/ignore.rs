use gpui::Context;

pub use phoenix_modals_ui::ignore::*;

use crate::{app::PhoenixApp, model::Id};

impl PhoenixApp {
    pub fn request_ignore(&mut self, user: Id, cx: &mut Context<Self>) {
        if crate::actions::user::is_ignored(user) {
            phoenix_actions::user::toggle_ignore(self, user, cx);
            return;
        }
        crate::actions::open_modal(crate::ui::modals::Modal::Ignore(user), None);
        cx.notify();
    }
}
