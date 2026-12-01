use gpui::Context;

pub use phoenix_modals_ui::gift_nitro::*;

use crate::{app::PhoenixApp, model::Id, ui::modals::Modal};

impl PhoenixApp {
    pub fn open_gift_nitro(&mut self, recipient: Option<Id>, cx: &mut Context<Self>) {
        crate::actions::open_modal(Modal::GiftNitro(State::new(recipient)), None);
        cx.notify();
    }
}
