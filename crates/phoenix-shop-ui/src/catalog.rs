use std::cell::{Cell, RefCell};

use gpui::SharedString;
use serde_json::Value;

use crate::model::ShopCard;

pub const DOCKED_MIN_W: f32 = 1400.;
pub const BAR_W: f32 = 260.;
pub const INVENTORY_MAX_W: f32 = 1124.;
pub const GRID_MIN: f32 = 246.;
pub const GRID_GAP: f32 = 24.;

pub const ITEM_TYPES: [(u32, &str); 5] =
    [(0, "shop.cat_decorations"), (2, "shop.cat_nameplates"), (1, "shop.cat_effects"), (3, "shop.cat_frames"), (1000, "shop.cat_bundles")];

pub const COLORS: [[(&str, u32, &str); 5]; 2] = [
    [
        ("COLLECTIBLES_COLOR_PURPLE", 0x9B59B6, "shop.color_purple"),
        ("COLLECTIBLES_COLOR_BLUE", 0x3498DB, "shop.color_blue"),
        ("COLLECTIBLES_COLOR_GREEN", 0x2ECC71, "shop.color_green"),
        ("COLLECTIBLES_COLOR_BROWN", 0xA0522D, "shop.color_brown"),
        ("COLLECTIBLES_COLOR_YELLOW", 0xF1C40F, "shop.color_yellow"),
    ],
    [
        ("COLLECTIBLES_COLOR_ORANGE", 0xE67E22, "shop.color_orange"),
        ("COLLECTIBLES_COLOR_RED", 0xE74C3C, "shop.color_red"),
        ("COLLECTIBLES_COLOR_PINK", 0xEC407A, "shop.color_pink"),
        ("COLLECTIBLES_COLOR_WHITE", 0xFFFFFF, "shop.color_white"),
        ("COLLECTIBLES_COLOR_BLACK", 0x262626, "shop.color_black"),
    ],
];

pub const THEMES: [(&str, &str, &str); 10] = [
    ("COLLECTIBLES_THEME_ANIME", "shop/theme-anime", "shop.theme_anime"),
    ("COLLECTIBLES_THEME_GAMING", "shop/theme-gaming", "shop.theme_gaming"),
    ("COLLECTIBLES_THEME_CUTE_COZY", "shop/theme-cozy", "shop.theme_cozy"),
    ("COLLECTIBLES_THEME_SCI_FI", "shop/theme-scifi", "shop.theme_scifi"),
    ("COLLECTIBLES_THEME_FOOD_DRINKS", "shop/theme-food", "shop.theme_food"),
    ("COLLECTIBLES_THEME_FANTASY", "shop/theme-fantasy", "shop.theme_fantasy"),
    ("COLLECTIBLES_THEME_ANIMALS_PETS", "shop/theme-animals", "shop.theme_animals"),
    ("COLLECTIBLES_THEME_NATURE", "shop/theme-nature", "shop.theme_nature"),
    ("COLLECTIBLES_THEME_MOVIES_TV_SHOWS", "shop/theme-movies", "shop.theme_movies"),
    ("COLLECTIBLES_THEME_DARK_MOODY", "shop/theme-dark", "shop.theme_dark"),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sort {
    Relevance,
    Recent,
    PriceAsc,
    PriceDesc,
    Popular,
}

impl Sort {
    pub const ALL: [Sort; 5] = [Sort::Relevance, Sort::Recent, Sort::PriceAsc, Sort::PriceDesc, Sort::Popular];

    pub fn params(self) -> (&'static str, &'static str) {
        match self {
            Sort::Relevance => ("relevance", "desc"),
            Sort::Recent => ("recency", "desc"),
            Sort::PriceAsc => ("price", "asc"),
            Sort::PriceDesc => ("price", "desc"),
            Sort::Popular => ("popularity", "desc"),
        }
    }

    pub fn label(self) -> SharedString {
        match self {
            Sort::Relevance => phoenix_i18n::t!("shop.sort_relevance"),
            Sort::Recent => phoenix_i18n::t!("shop.sort_recent"),
            Sort::PriceAsc => phoenix_i18n::t!("shop.sort_price_asc"),
            Sort::PriceDesc => phoenix_i18n::t!("shop.sort_price_desc"),
            Sort::Popular => phoenix_i18n::t!("shop.sort_popular"),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Filters {
    pub types: Vec<u32>,
    pub colors: Vec<&'static str>,
    pub themes: Vec<&'static str>,
    pub orbs: bool,
    pub third_party: bool,
    pub sort: Option<Sort>,
}

pub fn toggle<T: PartialEq>(v: &mut Vec<T>, x: T) {
    match v.iter().position(|y| *y == x) {
        Some(i) => {
            v.remove(i);
        }
        None => v.push(x),
    }
}

impl Filters {
    pub fn has_filters(&self) -> bool {
        !self.types.is_empty() || !self.colors.is_empty() || !self.themes.is_empty() || self.orbs || self.third_party
    }

    pub fn relevance_allowed(&self) -> bool {
        !self.colors.is_empty() || !self.themes.is_empty()
    }

    pub fn effective_sort(&self) -> Sort {
        self.sort.unwrap_or(if self.types.is_empty() { Sort::Recent } else { Sort::Popular })
    }

    pub fn query(&self, limit: usize) -> String {
        let mut q: Vec<String> = Vec::new();
        q.extend(self.types.iter().map(|t| format!("item_types={t}")));
        q.extend(self.colors.iter().map(|c| format!("colors={c}")));
        q.extend(self.themes.iter().map(|t| format!("themes={t}")));
        if self.orbs {
            q.push("orbs_eligible=true".into());
        }
        if self.third_party {
            q.push("is_first_party=false".into());
        }
        let (st, sd) = self.effective_sort().params();
        q.push("offset=0".into());
        q.push(format!("limit={limit}"));
        q.push(format!("sort_type={st}"));
        q.push(format!("sort_direction={sd}"));
        q.push("published_collections_only=true".into());
        q.join("&")
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Results {
    pub skus: Vec<u64>,
    pub total: u64,
}

pub fn parse_results(v: &Value) -> Results {
    let skus = v
        .get("skus")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|s| s.as_str().and_then(|s| s.parse().ok()).or_else(|| s.as_u64()))
        .collect();
    let total = v.pointer("/pagination/total").and_then(Value::as_u64).unwrap_or(0);
    Results { skus, total }
}

thread_local! {
    pub static FILTERS: RefCell<Filters> = RefCell::new(Filters::default());
    pub static BAR_OPEN: Cell<bool> = const { Cell::new(true) };
}

pub fn docked(window_w: f32) -> bool {
    window_w > DOCKED_MIN_W
}

pub fn overlay(window_w: f32) -> bool {
    window_w < DOCKED_MIN_W
}

pub fn reserved_width(window_w: f32) -> f32 {
    if BAR_OPEN.with(Cell::get) && docked(window_w) { BAR_W + 1. } else { 0. }
}

pub fn grid_columns(width: f32) -> usize {
    (((width + GRID_GAP) / (GRID_MIN + GRID_GAP)).floor() as usize).max(1)
}

pub fn shown_cards(cards: &[ShopCard], skus: &[u64]) -> Vec<ShopCard> {
    skus.iter().filter_map(|s| cards.iter().find(|k| k.sku == *s).cloned()).collect()
}
