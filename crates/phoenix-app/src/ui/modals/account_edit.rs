use gpui::{Context, Window};

pub use phoenix_modals_ui::account_edit::*;

use super::Modal;
use crate::{actions::open_modal, app::PhoenixApp};

pub fn open(flow: Flow, username: String, window: Option<&mut Window>) {
    open_modal(Modal::Account(State::new(flow, username)), window);
}

impl PhoenixApp {
    pub fn open_account_edit(&mut self, flow: Flow, window: &mut Window, cx: &mut Context<Self>) {
        open(flow, self.me.name.to_string(), Some(window));
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use crate::actions::guard::GuardedWrite;

    #[test]
    fn the_demo_backend_refuses_guarded_writes() {
        let b = crate::mock::MockBackend::new();
        let res = futures::executor::block_on(crate::backend::Backend::guarded_write(&b, GuardedWrite::change_password("a", "b")));
        assert!(res.is_err());
    }
}
