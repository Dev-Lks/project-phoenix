use gpui::{AnyElement, Context, Pixels, Point, Window};
use phoenix_backend::guard::GuardedWrite;
use phoenix_home_ui::{host::HomeHost, quests::page::Quest, state::HomeView};

use crate::{
    app::PhoenixApp,
    ui::extra_menus::{self, Target},
};

impl HomeHost for PhoenixApp {
    fn blocked_write(&mut self, write: GuardedWrite, cx: &mut Context<Self>) {
        PhoenixApp::blocked_write(self, write, cx);
    }

    fn open_home_view(&mut self, view: HomeView, cx: &mut Context<Self>) {
        PhoenixApp::open_home_view(self, view, cx);
    }

    fn open_orbs_shop(&mut self, cx: &mut Context<Self>) {
        crate::ui::shop_page::select_tab(crate::ui::shop_page::ORBS_TAB);
        PhoenixApp::open_home_view(self, HomeView::Shop, cx);
    }

    fn open_quest_video(&mut self, quest: Quest, cx: &mut Context<Self>) {
        PhoenixApp::open_quest_video(self, quest, cx);
    }

    fn open_quest_menu(quest: Quest, bar: bool, at: Point<Pixels>, window: &mut Window) {
        let target = if bar { Target::QuestBarMore(Box::new(quest)) } else { Target::QuestMore(Box::new(quest)) };
        extra_menus::open(target, at, window);
    }

    fn quest_bar_menu_open() -> bool {
        matches!(extra_menus::opened(), Some(Target::QuestBarMore(_)))
    }

    fn verified_check_badge() -> AnyElement {
        crate::ui::discovery::verified_check_badge()
    }

    fn sidebar_width() -> f32 {
        crate::ui::sidebar_resize::width()
    }

    fn viewport_w_css() -> f32 {
        crate::ui::title_bar::viewport_w_css()
    }

    fn viewport_h_css() -> f32 {
        crate::ui::title_bar::viewport_h_css()
    }
}
