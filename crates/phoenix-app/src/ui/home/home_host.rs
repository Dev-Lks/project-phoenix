use gpui::{AnyElement, App, Context, SharedString};
use phoenix_home_ui::{host::HomeHost, nitro::model::Cta, state::HomeView};

use crate::app::PhoenixApp;

fn nitro_sku() -> u64 {
    crate::ui::extra_menus::NITRO_SKU.parse().unwrap_or_default()
}

impl HomeHost for PhoenixApp {
    fn run_nitro_cta(&mut self, cta: Cta, cx: &mut Context<Self>) {
        let page = match cta {
            Cta::Quests => return self.open_home_view(HomeView::Quests, cx),
            Cta::Shop => return self.open_home_view(HomeView::Shop, cx),
            Cta::VoiceVideo => crate::ui::settings::Page::VoiceVideo,
            Cta::Profiles => crate::ui::settings::Page::Profiles,
            Cta::Themes | Cta::AppIcons => crate::ui::settings::Page::Appearance,
        };
        crate::ui::settings::open(self, cx);
        if let Some(s) = self.settings.as_mut() {
            s.page = page;
        }
        cx.notify();
    }

    fn open_gift_nitro(&mut self, cx: &mut Context<Self>) {
        PhoenixApp::open_gift_nitro(self, None, cx);
    }

    fn ensure_wishlist(&self, cx: &mut Context<Self>) {
        crate::ui::shop_page::ensure_wishlist(self, cx);
    }

    fn toggle_nitro_wish(&mut self, cx: &mut Context<Self>) {
        let sku = nitro_sku();
        let current = crate::ui::shop_page::wished(sku);
        self.blocked_write(crate::ui::shop_page::wishlist_write(sku, current.as_ref()), cx);
    }

    fn nitro_wish_state() -> (bool, bool) {
        (crate::ui::shop_page::wished(nitro_sku()).is_some(), crate::ui::shop_page::wishlist_empty())
    }

    fn ensure_quests(&self, cx: &mut Context<Self>) {
        crate::ui::quests_page::ensure_loaded(self, cx);
    }

    fn quest_premium_multiplier() -> Option<f64> {
        crate::ui::quests_page::premium_multiplier()
    }

    fn gifv(key: SharedString, src: SharedString, plays: bool, cx: &App) -> AnyElement {
        crate::ui::chat::video_player::gifv(key, src, SharedString::default(), plays, cx)
    }
}
