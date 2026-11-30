use gpui::SharedString;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct WishItem {
    pub name: SharedString,
    pub image: Option<SharedString>,
    pub sku: SharedString,
    pub wishlist: SharedString,
    pub added_at: Option<i64>,
}
