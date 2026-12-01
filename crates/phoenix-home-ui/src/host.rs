use gpui::{AnyElement, Context, Pixels, Point, Window};
use phoenix_backend::guard::GuardedWrite;
use phoenix_host::AppHost;

use crate::{quests::page::Quest, state::HomeView};

pub trait HomeHost: AppHost {
    fn blocked_write(&mut self, write: GuardedWrite, cx: &mut Context<Self>);
    fn open_home_view(&mut self, view: HomeView, cx: &mut Context<Self>);
    fn open_orbs_shop(&mut self, cx: &mut Context<Self>);
    fn open_quest_video(&mut self, quest: Quest, cx: &mut Context<Self>);
    fn open_quest_menu(quest: Quest, bar: bool, at: Point<Pixels>, window: &mut Window);
    fn quest_bar_menu_open() -> bool;
    fn verified_check_badge() -> AnyElement;
    fn sidebar_width() -> f32;
    fn viewport_w_css() -> f32;
    fn viewport_h_css() -> f32;
}
