pub use phoenix_login_ui::accounts::{AccountsProps, MAX_ACCOUNTS, limit_shown, render, request_add, reset};

use gpui::Context;

use crate::app::PhoenixApp;

impl PhoenixApp {
    pub fn open_switch_accounts(&mut self, cx: &mut Context<Self>) {
        self.people.close_overlays();
        phoenix_login_ui::accounts::reset();
        crate::actions::open_modal(crate::ui::modals::Modal::SwitchAccounts, None);
        cx.notify();
    }
}
