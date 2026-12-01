use gpui::Context;

use crate::{app::PhoenixApp, ui::modals::Modal};
pub use phoenix_shop_ui::quest::*;
pub use phoenix_shop_ui::quest_modals::*;
use phoenix_shop_ui::quests::Quest;

impl PhoenixApp {
    pub fn open_quest_video(&mut self, q: Quest, cx: &mut Context<Self>) {
        crate::ui::extra_menus::close();
        crate::actions::open_modal(Modal::QuestVideo(Box::new(q)), None);
        cx.notify();
    }

    pub fn open_quest_disclosure(&mut self, q: Quest, cx: &mut Context<Self>) {
        crate::ui::extra_menus::close();
        crate::actions::open_modal(Modal::QuestDisclosure(Box::new(q)), None);
        cx.notify();
    }
}
