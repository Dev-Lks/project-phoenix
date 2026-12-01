use gpui::{AnyElement, App, Context, SharedString};
use phoenix_host::AppHost;

use crate::nitro::model::Cta;

pub trait HomeHost: AppHost {
    fn run_nitro_cta(&mut self, cta: Cta, cx: &mut Context<Self>);
    fn open_gift_nitro(&mut self, cx: &mut Context<Self>);
    fn ensure_wishlist(&self, cx: &mut Context<Self>);
    fn toggle_nitro_wish(&mut self, cx: &mut Context<Self>);
    fn nitro_wish_state() -> (bool, bool);
    fn ensure_quests(&self, cx: &mut Context<Self>);
    fn quest_premium_multiplier() -> Option<f64>;
    fn gifv(key: SharedString, src: SharedString, plays: bool, cx: &App) -> AnyElement;
}
