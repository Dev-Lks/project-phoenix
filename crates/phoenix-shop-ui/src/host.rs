use gpui::{AnyElement, App, Context, Entity, Window};
use gpui_component::input::InputState;
use phoenix_api::rest::collectibles::LookSku;
use phoenix_backend::types::wishlist::WishItem;
use phoenix_host::AppHost;

pub trait ShopHost: AppHost {
    fn shop_visible(&self) -> bool;
    fn open_shop_product(&mut self, look: LookSku, cx: &mut Context<Self>);
    fn open_shop_purchase(&mut self, look: LookSku, gift: bool, cx: &mut Context<Self>);
    fn write_wish(&mut self, sku: u64, current: Option<&WishItem>, cx: &mut Context<Self>);
    fn shop_collection(&self, sku: u64, width: f32, cx: &mut Context<Self>) -> AnyElement;
    fn shop_catalog(&mut self, width: f32, window: &mut Window, default_body: AnyElement, cx: &mut Context<Self>) -> AnyElement;
    fn sidebar_width() -> f32;
    fn keep_placeholder(input: &Entity<InputState>, key: &str, window: &mut Window, cx: &mut App);
}

pub trait QuestHost: ShopHost {
    fn run_quest_cta(&mut self, cta: &crate::quests::Cta, cx: &mut Context<Self>);
    fn open_shop_home(&mut self, cx: &mut Context<Self>);
    fn open_quest_menu(quest: crate::quests::Quest, at: gpui::Point<gpui::Pixels>, window: &mut Window);
    fn verified_check_badge() -> AnyElement;
    fn quest_enroll(&mut self, id: u64, location: u8, cx: &mut Context<Self>);
    fn quest_claim(&mut self, id: u64, location: u8, cx: &mut Context<Self>);
    fn quest_video_progress(&mut self, id: u64, progress: f64, cx: &mut Context<Self>);
    fn open_quest_bar_menu(quest: crate::quests::Quest, at: gpui::Point<gpui::Pixels>, window: &mut Window);
    fn quest_bar_menu_open() -> bool;
    fn close_quest_modal();
    fn viewport_h_css() -> f32;
}
