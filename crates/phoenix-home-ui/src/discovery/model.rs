use gpui::SharedString;
use phoenix_backend::rest::discovery::encode;
use serde_json::Value;

pub const HEADER_H: f32 = 49.;

pub const HERO_H: f32 = 348.;

pub const CARD_MIN_W: f32 = 280.;

pub const CARD_H: f32 = 322.;

pub const GRID_GAP: f32 = 20.;

pub const GRID_PAD_X: f32 = 24.;

pub const BANNER_H: f32 = 146.;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    Apps,
    Servers,
}

pub const TABS: [Tab; 2] = [Tab::Apps, Tab::Servers];

#[derive(Clone, Debug, PartialEq)]
pub struct DiscoverableGuild {
    pub id: u64,
    pub name: SharedString,
    pub description: SharedString,
    pub icon: Option<SharedString>,
    pub banner: Option<SharedString>,
    pub online: u64,
    pub members: u64,
    pub verified: bool,
    pub partnered: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Category {
    Home,
    Id(u32),
    Hubs,
}

pub const CATEGORIES: [Category; 7] = [Category::Home, Category::Id(1), Category::Id(2), Category::Id(3), Category::Id(5), Category::Id(6), Category::Hubs];

pub struct CategoryText {
    pub tab: &'static str,
    pub title: &'static str,
    pub desc: &'static str,
    pub section: Option<&'static str>,
}

pub fn category_text(c: Category) -> CategoryText {
    let (tab, title, desc, section) = match c {
        Category::Home => ("discovery.cat.home", "discovery.hero_title", "discovery.hero_desc", Some("discovery.popular")),
        Category::Id(1) => ("discovery.cat.gaming", "discovery.cat.gaming", "discovery.cat_desc.gaming", Some("discovery.cat_popular.gaming")),
        Category::Id(2) => ("discovery.cat.music", "discovery.cat.music", "discovery.cat_desc.music", Some("discovery.cat_popular.music")),
        Category::Id(3) => ("discovery.cat.entertainment", "discovery.cat.entertainment", "discovery.cat_desc.entertainment", Some("discovery.cat_popular.entertainment")),
        Category::Id(5) => ("discovery.cat.science", "discovery.cat.science", "discovery.cat_desc.science", Some("discovery.cat_popular.science")),
        Category::Id(6) => ("discovery.cat.education", "discovery.cat.education", "discovery.cat_desc.education", Some("discovery.cat_popular.education")),
        _ => ("discovery.cat.hubs", "discovery.cat.hubs", "discovery.cat_desc.hubs", None),
    };
    CategoryText { tab, title, desc, section }
}

pub const SEARCH_LIMIT: u32 = 12;

pub fn search_path(query: &str, offset: u32, category: Option<i64>, language: Option<&str>, with_counts: bool) -> String {
    let mut p = format!("/discoverable-guilds/search?query={}", encode(query));
    if let Some(c) = category.filter(|c| *c >= 0) {
        p.push_str(&format!("&category_id={c}"));
    }
    p.push_str(&format!("&offset={offset}&limit={SEARCH_LIMIT}"));
    if let Some(l) = language {
        p.push_str(&format!("&language_code={}", encode(l)));
    }
    p.push_str(&format!("&with_counts={with_counts}"));
    p
}

pub const EXCLUDED_LANGUAGES: &[&str] = &["en-GB"];

pub fn search_languages() -> Vec<&'static phoenix_i18n::languages::Language> {
    phoenix_i18n::languages::LANGUAGES.iter().filter(|l| !EXCLUDED_LANGUAGES.contains(&l.code)).collect()
}

pub fn default_search_language(locale: &str) -> &'static str {
    let list = search_languages();
    list.iter().find(|l| l.code == locale).or(list.first()).map_or("en-US", |l| l.code)
}

pub fn language_name(code: &str) -> SharedString {
    if code == "en-US" {
        return phoenix_i18n::t!("discovery.lang_en_us");
    }
    phoenix_i18n::languages::LANGUAGES.iter().find(|l| l.code == code).map_or_else(|| SharedString::from(code.to_owned()), |l| l.native.into())
}

pub const APP_SEARCH_PAGE_SIZE: u32 = 24;

pub fn app_search_path(query: &str, page: u32, locale: &str) -> String {
    format!("/application-directory-static/search?query={}&page={}&page_size={}&locale={}&source=0", encode(query), page, APP_SEARCH_PAGE_SIZE, encode(locale))
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SearchResults {
    pub guilds: Vec<DiscoverableGuild>,
    pub total: u64,
    pub counts: Vec<(i64, u64)>,
}

pub fn parse_search(v: &Value) -> SearchResults {
    let counts = v["categories"]
        .as_array()
        .map(|a| a.iter().filter_map(|c| Some((c["id"].as_str()?.parse().ok()?, c["count"].as_u64().unwrap_or(0)))).collect())
        .unwrap_or_default();
    SearchResults { guilds: parse_guilds(v), total: v["total_count"].as_u64().unwrap_or(0), counts }
}

pub const SEARCH_SIDEBAR_ROWS: usize = 8;

pub fn parse_category_names(v: &Value, locale: &str) -> std::collections::HashMap<i64, SharedString> {
    let list = v.as_array().or_else(|| v.get("categories").and_then(Value::as_array)).cloned().unwrap_or_default();
    list.iter()
        .filter_map(|c| {
            let id = c["id"].as_i64().or_else(|| c["id"].as_str()?.parse().ok())?;
            let n = &c["name"];
            let name = n
                .as_str()
                .or_else(|| n["localizations"][locale].as_str())
                .or_else(|| n["localizations"][locale.split('-').next().unwrap_or(locale)].as_str())
                .or_else(|| n["default"].as_str())?;
            Some((id, SharedString::from(name.to_owned())))
        })
        .collect()
}

#[derive(Default)]
pub struct Search {
    pub query: String,
    pub category: Option<i64>,
    pub results: SearchResults,
    pub loading: bool,
    pub done: bool,
    pub generation: u64,
}

#[derive(Default)]
pub struct State {
    pub category: Option<Category>,
    pub lists: std::collections::HashMap<Category, Option<Vec<DiscoverableGuild>>>,
    pub names: Option<std::collections::HashMap<i64, SharedString>>,
    pub names_requested: bool,
    pub search: Option<Search>,
    pub language: Option<&'static str>,
    pub language_open: bool,
}

pub fn cdn(path: String) -> SharedString {
    format!("https://cdn.discordapp.com/{path}").into()
}

pub fn parse_guilds(v: &Value) -> Vec<DiscoverableGuild> {
    let list = v.get("guilds").and_then(Value::as_array).or_else(|| v.as_array()).cloned().unwrap_or_default();
    list.iter()
        .filter_map(|g| {
            let id = g["id"].as_str()?.parse().ok()?;
            let s = |k: &str| g[k].as_str().filter(|x| !x.is_empty()).map(str::to_owned);
            let features: Vec<&str> = g["features"].as_array().map(|a| a.iter().filter_map(Value::as_str).collect()).unwrap_or_default();
            let ext = |h: &str| if h.starts_with("a_") { "gif" } else { "webp" };
            Some(DiscoverableGuild {
                id,
                name: s("name").unwrap_or_default().into(),
                description: s("description").unwrap_or_default().into(),
                icon: s("icon").map(|h| cdn(format!("icons/{id}/{h}.{}?size=128", ext(&h)))),
                banner: s("discovery_splash").or_else(|| s("splash")).map(|h| cdn(format!("discovery-splashes/{id}/{h}.jpg?size=600"))),
                online: g["approximate_presence_count"].as_u64().unwrap_or(0),
                members: g["approximate_member_count"].as_u64().unwrap_or(0),
                verified: features.contains(&"VERIFIED"),
                partnered: features.contains(&"PARTNERED"),
            })
        })
        .collect()
}

pub fn group_digits(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push('\u{202f}');
        }
        out.push(ch);
    }
    out
}

pub fn columns(width: f32) -> usize {
    (((width - 2. * GRID_PAD_X + GRID_GAP) / (CARD_MIN_W + GRID_GAP)).floor() as usize).max(1)
}

pub fn tab_label(t: Tab) -> SharedString {
    match t {
        Tab::Apps => phoenix_i18n::t!("discovery.apps"),
        Tab::Servers => phoenix_i18n::t!("discovery.servers"),
    }
}

pub fn tab_icon(t: Tab) -> &'static str {
    match t {
        Tab::Apps => "apps",
        Tab::Servers => "server/server",
    }
}

pub const STATIC_SPLASH_DARK: &str = "https://discord.com/assets/b00e3f0a7090b61f.svg";

pub const STATIC_SPLASH_LIGHT: &str = "https://discord.com/assets/90bd7fcad4aab8ed.svg";

pub const STATIC_CARD_W: f32 = 200.;

pub const STATIC_CARD_H: f32 = 258.;

pub const ACRONYM_SIZES: [f32; 7] = [16., 16., 14., 14., 12., 10., 8.];

pub struct StaticCard {
    pub guild: DiscoverableGuild,
    pub online: Option<u64>,
    pub members: Option<u64>,
    pub local_splash: Option<std::path::PathBuf>,
}

pub fn acronym_size(acronym: &str) -> f32 {
    ACRONYM_SIZES.get(acronym.chars().count()).copied().unwrap_or(ACRONYM_SIZES[ACRONYM_SIZES.len() - 1])
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SearchBar {
    #[default]
    Default,
    Collapsed,
    Floating,
}

pub const TAB_MEASURE_GAP: f32 = 20.;

pub const SEARCH_BAR_W: f32 = 240.;

pub const SEARCH_ICON_W: f32 = 24.;

pub fn next_search_bar(state: SearchBar, available: f32, empty: bool) -> SearchBar {
    let i = available.round();
    match state {
        SearchBar::Default if i < 20. => {
            if empty {
                SearchBar::Collapsed
            } else {
                SearchBar::Floating
            }
        }
        SearchBar::Collapsed if i > 236. => SearchBar::Default,
        SearchBar::Floating if i > 284. => SearchBar::Default,
        s => s,
    }
}

pub fn tabs_container_width(bar_w: f32, state: SearchBar) -> f32 {
    let search = match state {
        SearchBar::Default => SEARCH_BAR_W + 20.,
        SearchBar::Collapsed => SEARCH_ICON_W + 20.,
        SearchBar::Floating => 0.,
    };
    bar_w - 32. - 24. - 20. - search
}

pub fn measured_sum(widths: &[f32]) -> f32 {
    widths.iter().enumerate().map(|(n, w)| w + if n == 0 { 0. } else { TAB_MEASURE_GAP }).sum()
}

pub fn settle_search_bar(state: SearchBar, bar_w: f32, widths: &[f32], empty: bool) -> SearchBar {
    let sum = measured_sum(widths);
    let mut s = state;
    for _ in 0..3 {
        let n = next_search_bar(s, tabs_container_width(bar_w, s) - sum, empty);
        if n == s {
            break;
        }
        s = n;
    }
    s
}

pub fn last_visible(widths: &[f32], container: f32, overflow: f32) -> usize {
    let (mut used, mut last) = (0., 0);
    for (e, d) in widths.iter().copied().enumerate() {
        if d.is_nan() || d > container {
            continue;
        }
        let tail = if e + 1 == widths.len() { 0. } else { overflow + TAB_MEASURE_GAP };
        if (used + d + tail).round() >= container.round() {
            break;
        }
        last = e;
        used += d + TAB_MEASURE_GAP;
    }
    last
}

pub type TabItem = (gpui::ElementId, SharedString, bool, Option<Category>);

pub const HERO_STOPS: [(f32, [f32; 4]); 3] = [(0., [47., 114., 193., 1.]), (0.3573, [37., 34., 154., 0.8]), (1., [25., 23., 92., 0.])];

pub const HERO_OPACITY: f32 = 0.7;

pub fn hero_pixel(x: f32, y: f32) -> [u8; 3] {
    let dx = (x + 0.0395) / 1.3066;
    let dy = y / 3.2498;
    let t = (dx * dx + dy * dy).sqrt().clamp(0., 1.);
    let (mut a, mut b) = (HERO_STOPS[0], HERO_STOPS[1]);
    for w in HERO_STOPS.windows(2) {
        if t >= w[0].0 && t <= w[1].0 {
            (a, b) = (w[0], w[1]);
        }
    }
    let f = if b.0 > a.0 { (t - a.0) / (b.0 - a.0) } else { 0. };
    let ch = |i: usize| a.1[i] + (b.1[i] - a.1[i]) * f;
    let alpha = ch(3) * HERO_OPACITY;
    let px = |i: usize| (ch(i) * alpha).round().clamp(0., 255.) as u8;
    [px(0), px(1), px(2)]
}

pub const HERO_LIGHT_STOPS: [(f32, [f32; 3]); 3] = [(0., [239., 248., 255.]), (0.3028, [215., 220., 255.]), (1., [253., 253., 255.])];

pub const HERO_LIGHT_OPACITY: f32 = 0.8;

pub fn hero_pixel_light(x: f32, y: f32, under: [f32; 3]) -> [u8; 3] {
    let dx = (x + 0.0404) / 1.2223;
    let dy = y / 3.5184;
    let t = (dx * dx + dy * dy).sqrt().clamp(0., 1.);
    let (mut a, mut b) = (HERO_LIGHT_STOPS[0], HERO_LIGHT_STOPS[1]);
    for w in HERO_LIGHT_STOPS.windows(2) {
        if t >= w[0].0 && t <= w[1].0 {
            (a, b) = (w[0], w[1]);
        }
    }
    let f = if b.0 > a.0 { (t - a.0) / (b.0 - a.0) } else { 0. };
    let px = |i: usize| ((a.1[i] + (b.1[i] - a.1[i]) * f) * HERO_LIGHT_OPACITY + under[i] * (1. - HERO_LIGHT_OPACITY)).round().clamp(0., 255.) as u8;
    [px(0), px(1), px(2)]
}

pub fn search_columns(width: f32) -> usize {
    let inner = width - 8. - SEARCH_SIDEBAR_W - 32. - 16.;
    (((inner + 16.) / (SEARCH_CARD_MIN_W + 16.)).floor() as usize).max(1)
}

pub const SEARCH_SIDEBAR_W: f32 = 178.;

pub const SEARCH_CARD_MIN_W: f32 = 260.;

#[derive(Clone, Debug, PartialEq)]
pub struct DirectoryApp {
    pub id: u64,
    pub name: SharedString,
    pub description: SharedString,
    pub icon: Option<SharedString>,
    pub banner: Option<SharedString>,
    pub category: Option<SharedString>,
    pub promoted: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Collection {
    pub title: SharedString,
    pub apps: Vec<DirectoryApp>,
}

pub const PROMOTED_FLAG: u64 = 1 << 29;

pub fn parse_app(a: &Value) -> Option<DirectoryApp> {
    let id: u64 = a["id"].as_str()?.parse().ok()?;
    let s = |v: &Value| v.as_str().filter(|x| !x.is_empty()).map(str::to_owned);
    let bot = &a["bot"];
    let banner = match (s(&bot["id"]), s(&bot["banner"])) {
        (Some(b), Some(h)) => Some(cdn(format!("banners/{b}/{h}.png?size=600"))),
        _ => s(&a["cover_image"]).map(|h| cdn(format!("app-icons/{id}/{h}.png?size=600"))),
    };
    Some(DirectoryApp {
        id,
        name: s(&a["name"]).unwrap_or_default().into(),
        description: s(&a["description"]).unwrap_or_default().into(),
        icon: s(&a["icon"]).map(|h| cdn(format!("app-icons/{id}/{h}.png?size=64"))),
        banner,
        category: a["categories"].get(0).and_then(|c| s(&c["name"])).map(Into::into),
        promoted: a["flags"].as_u64().unwrap_or(0) & PROMOTED_FLAG != 0,
    })
}

pub fn parse_collections(v: &Value) -> Vec<Collection> {
    let mut list: Vec<&Value> = v.as_array().map(|a| a.iter().collect()).unwrap_or_default();
    list.sort_by_key(|c| c["position"].as_i64().unwrap_or(i64::MAX));
    list.into_iter()
        .filter_map(|c| {
            let mut items: Vec<&Value> = c["application_directory_collection_items"].as_array()?.iter().filter(|i| i["type"].as_u64() == Some(1)).collect();
            items.sort_by_key(|i| i["position"].as_i64().unwrap_or(i64::MAX));
            let apps: Vec<DirectoryApp> = items.into_iter().filter_map(|i| parse_app(&i["application"])).collect();
            (!apps.is_empty()).then(|| Collection { title: s_of(&c["title"]), apps })
        })
        .collect()
}

pub fn s_of(v: &Value) -> SharedString {
    v.as_str().unwrap_or_default().to_owned().into()
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AppSearchResults {
    pub apps: Vec<DirectoryApp>,
    pub num_pages: u32,
}

pub fn parse_app_search(v: &Value) -> AppSearchResults {
    let apps = v["results"].as_array().map(|a| a.iter().filter(|r| r["type"].as_u64().unwrap_or(1) == 1).filter_map(|r| parse_app(&r["data"])).collect()).unwrap_or_default();
    AppSearchResults { apps, num_pages: v["num_pages"].as_u64().unwrap_or(0) as u32 }
}

pub fn app_columns(window_w: f32) -> usize {
    if window_w >= 1200. {
        4
    } else if window_w >= 800. {
        2
    } else {
        1
    }
}

#[derive(Default)]
pub struct AppSearch {
    pub query: String,
    pub apps: Vec<DirectoryApp>,
    pub page: u32,
    pub num_pages: u32,
    pub loading: bool,
    pub done: bool,
    pub generation: u64,
}
