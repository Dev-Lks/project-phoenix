use gpui::{AnyElement, App, Context, Entity, Window};
use gpui_component::input::InputState;
use phoenix_api::rest::collectibles::LookSku;

use crate::app::PhoenixApp;
pub use phoenix_shop_ui::host::ShopHost;
pub use phoenix_shop_ui::model::*;
pub use phoenix_shop_ui::page::*;

pub fn wishlist_write(sku: u64, current: Option<&crate::ui::profile_wishlist::WishItem>) -> crate::actions::guard::GuardedWrite {
    let sku = sku.to_string();
    match current {
        Some(it) => crate::actions::guard::GuardedWrite::wishlist_remove_sku(&it.wishlist, &sku),
        None => crate::actions::guard::GuardedWrite::wishlist_add_sku(&sku),
    }
}

impl ShopHost for PhoenixApp {
    fn shop_visible(&self) -> bool {
        self.sel.guild.is_none() && self.nav.home == crate::ui::home::data::HomeView::Shop
    }

    fn open_shop_product(&mut self, look: LookSku, cx: &mut Context<Self>) {
        PhoenixApp::open_shop_product(self, look, cx);
    }

    fn open_shop_purchase(&mut self, look: LookSku, gift: bool, cx: &mut Context<Self>) {
        PhoenixApp::open_shop_purchase(self, look, gift, cx);
    }

    fn write_wish(&mut self, sku: u64, current: Option<&crate::ui::profile_wishlist::WishItem>, cx: &mut Context<Self>) {
        self.blocked_write(wishlist_write(sku, current), cx);
    }

    fn shop_collection(&self, sku: u64, width: f32, cx: &mut Context<Self>) -> AnyElement {
        crate::ui::shop_collection::render(self, sku, width, cx)
    }

    fn shop_catalog(&mut self, width: f32, window: &mut Window, default_body: AnyElement, cx: &mut Context<Self>) -> AnyElement {
        crate::ui::shop_catalog::render(self, width, window, default_body, cx)
    }

    fn sidebar_width() -> f32 {
        crate::ui::sidebar_resize::width()
    }

    fn keep_placeholder(input: &Entity<InputState>, key: &str, window: &mut Window, cx: &mut App) {
        crate::ui::locale_inputs::keep_placeholder(input, key, window, cx);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn card_heart_adds_or_removes_through_the_guard() {
        let add = super::wishlist_write(42, None);
        assert_eq!((add.method.as_str(), add.path.as_str()), ("POST", "/users/@me/wishlist/items"));
        let it = crate::ui::profile_wishlist::WishItem { sku: "42".into(), wishlist: "9".into(), ..Default::default() };
        let rm = super::wishlist_write(42, Some(&it));
        assert_eq!((rm.method.as_str(), rm.path.as_str()), ("DELETE", "/users/@me/wishlists/9/items/42"));
        assert!(!crate::actions::guard::read_only_write(&rm) && !crate::actions::guard::read_only_write(&add));
    }
}
