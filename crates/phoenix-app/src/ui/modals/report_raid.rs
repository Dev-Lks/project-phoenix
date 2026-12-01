use gpui::Context;

pub use phoenix_modals_ui::report_raid::*;

use crate::{actions::open_modal, app::PhoenixApp, model::Id, ui::modals::Modal};

impl PhoenixApp {
    pub fn open_report_raid(&mut self, guild: Id, cx: &mut Context<Self>) {
        open_modal(Modal::ReportRaid(State { guild, selected: Vec::new() }), None);
        cx.notify();
    }
}
