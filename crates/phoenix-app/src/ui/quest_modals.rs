use gpui::Context;

use crate::app::PhoenixApp;
pub use phoenix_shop_ui::quest::*;
pub use phoenix_shop_ui::quest_modals::*;
use phoenix_shop_ui::quests::Quest;

impl PhoenixApp {
    pub fn open_quest_video(&mut self, q: Quest, cx: &mut Context<Self>) {
        crate::ui::extra_menus::close();
        crate::ui::modals::simple(q, |_, q, cx| render_video(q, cx)).open(None);
        cx.notify();
    }

    pub fn open_quest_disclosure(&mut self, q: Quest, cx: &mut Context<Self>) {
        crate::ui::extra_menus::close();
        crate::ui::modals::simple(q, |_, q, cx| render_disclosure(q, cx)).open(None);
        cx.notify();
    }
}
