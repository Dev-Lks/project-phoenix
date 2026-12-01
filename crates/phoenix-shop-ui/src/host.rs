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
