use gpui::{Context, SharedString, Window};

pub use phoenix_modals_ui::app_install::*;

use super::Modal;
use crate::{actions::open_modal, app::PhoenixApp};

pub fn start(app: &mut PhoenixApp, app_id: u64, window: &mut Window, cx: &mut Context<PhoenixApp>) {
    open_modal(Modal::AppInstall(Box::new(State::new(app_id))), Some(window));
    load(app, app_id, window, cx);
}

impl AppInstallHost for PhoenixApp {
    fn permission_order() -> &'static [u32] {
        &crate::ui::app_profile::PERMISSION_ORDER
    }

    fn permission_label(bit: u32) -> SharedString {
        crate::ui::app_profile::permission_label(bit)
    }

    fn format_date(ts: i64) -> SharedString {
        crate::presence::format_date(ts)
    }

    fn open_install_link(&mut self, url: &str, window: &mut Window, cx: &mut Context<Self>) {
        crate::ui::modals::leave_link::click(self, url, url, window, cx);
    }
}
