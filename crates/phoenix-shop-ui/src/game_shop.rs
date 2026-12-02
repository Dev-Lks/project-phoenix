use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use gpui::{AnyElement, Context, FontWeight, IntoElement, ParentElement, SharedString, Styled, Window, div, img, prelude::*};
use serde_json::Value;

use phoenix_backend::backend::Backend as _;
use phoenix_theme::{generated::idx, z};

use crate::host::ShopHost;
use crate::model::{GameShop, format_price};
use crate::page::tk;
use phoenix_ui_kit::tag::Tag as _;

pub const CONTENT_MAX_W: f32 = 1056.;
pub const CONTENT_PAD: f32 = 24.;
pub const GRID_GAP: f32 = 24.;
pub const CARD_MIN_W: f32 = 246.;
pub const MEDIUM_MAX_W: f32 = 516.;
pub const SMALL_H: f32 = 246.;
pub const MEDIUM_H: f32 = 270.;
pub const SECTION_TITLE_TOP: f32 = 48.;
pub const TITLE_GRID_TOP: f32 = 12.;
pub const BG_MAX_H: f32 = 550.;
pub const BG_FADE: f32 = 485.;
pub const HEADER_GAP: f32 = 24.;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Item {
    pub sku: u64,
    pub name: SharedString,
    pub price: Option<(i64, u32, String)>,
    pub card_image: Option<u64>,
    pub card_background: Option<u64>,
    pub exclusive: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Section {
    pub title: SharedString,
    pub skus: Vec<u64>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Page {
    pub title: SharedString,
    pub skus: Vec<u64>,
    pub background: Option<u64>,
    pub leaderboard: bool,
    pub sections: Vec<Section>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Storefront {
    pub app: u64,
    pub name: SharedString,
    pub icon: Option<SharedString>,
    pub pages: Vec<Page>,
    pub items: HashMap<u64, Item>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Variant {
    Small,
    Medium,
}

thread_local! {
    static OPEN: Cell<Option<(u64, usize)>> = const { Cell::new(None) };
    static FRONTS: RefCell<HashMap<u64, Option<Rc<Storefront>>>> = RefCell::new(HashMap::new());
    static MENU: Cell<bool> = const { Cell::new(false) };
    static TRIGGER: Cell<Option<gpui::Bounds<gpui::Pixels>>> = const { Cell::new(None) };
}

fn id_of(v: &Value) -> Option<u64> {
    v.as_str().and_then(|s| s.parse().ok()).or_else(|| v.as_u64())
}

fn ids(v: Option<&Value>) -> Vec<u64> {
    v.and_then(Value::as_array).map(|a| a.iter().filter_map(id_of).collect()).unwrap_or_default()
}

pub fn parse_item(v: &Value) -> Option<Item> {
    let sku = v.get("sku").unwrap_or(v);
    let id = sku.get("id").and_then(id_of)?;
    let meta = sku.pointer("/tenant_metadata/social_layer");
    let price = sku.get("price").and_then(|p| {
        Some((p.get("amount")?.as_i64()?, p.get("currency_exponent").and_then(Value::as_u64).unwrap_or(2) as u32, p.get("currency")?.as_str()?.to_owned()))
    });
    let card_image = meta.and_then(|m| m.get("card_image_asset_id")).and_then(id_of).or_else(|| v.get("thumbnail_asset_id").and_then(id_of)).or_else(|| sku.get("thumbnail_asset_id").and_then(id_of));
    Some(Item {
        sku: id,
        name: sku.get("name").and_then(Value::as_str).unwrap_or_default().to_owned().into(),
        price,
        card_image,
        card_background: meta.and_then(|m| m.get("card_background_image_asset_id")).and_then(id_of),
        exclusive: sku.get("exclusive").and_then(Value::as_bool).unwrap_or(false),
    })
}

pub fn parse_storefront(v: &Value) -> Option<Storefront> {
    let app = v.get("application_id").and_then(id_of)?;
    let a = v.get("application");
    let pages = v
        .get("pages")
        .and_then(Value::as_array)
        .map(|ps| {
            ps.iter()
                .map(|p| Page {
                    title: p.get("title").and_then(Value::as_str).unwrap_or_default().to_owned().into(),
                    skus: ids(p.get("sku_ids")),
                    background: p.pointer("/leaderboard/background_image_asset_id").and_then(id_of),
                    leaderboard: p.get("leaderboard").is_some_and(|l| !l.is_null()),
                    sections: p
                        .get("sections")
                        .and_then(Value::as_array)
                        .map(|ss| ss.iter().map(|s| Section { title: s.get("title").and_then(Value::as_str).unwrap_or_default().to_owned().into(), skus: ids(s.get("sku_ids")) }).collect())
                        .unwrap_or_default(),
                })
                .collect()
        })
        .unwrap_or_default();
    let items = v.get("store_listings").and_then(Value::as_array).map(|l| l.iter().filter_map(parse_item).map(|i| (i.sku, i)).collect()).unwrap_or_default();
    Some(Storefront {
        app,
        name: a.and_then(|a| a.get("name")).and_then(Value::as_str).unwrap_or_default().to_owned().into(),
        icon: a.and_then(|a| a.get("icon")).and_then(Value::as_str).map(|h| format!("https://cdn.discordapp.com/app-icons/{app}/{h}.webp?size=32").into()),
        pages,
        items,
    })
}

pub fn store_asset(app: u64, asset: u64, size: u32) -> SharedString {
    format!("https://cdn.discordapp.com/app-assets/{app}/store/{asset}.webp?size={size}").into()
}

const KEPT_WORDS: [&str; 4] = ["DLC", "XP", "VIP", "V-Bucks"];

fn kept_word(w: &str) -> Option<&'static str> {
    let l = w.to_lowercase();
    KEPT_WORDS.iter().copied().find(|k| k.to_lowercase() == l || k.replace('-', "").to_lowercase() == l)
}

fn title_word(w: &str) -> String {
    let mut c = w.chars();
    match c.next() {
        Some(f) => f.to_uppercase().chain(c.flat_map(char::to_lowercase)).collect(),
        None => String::new(),
    }
}

pub fn page_title(t: &str) -> String {
    let upper = t == t.to_uppercase();
    let mut out = String::new();
    let mut word = String::new();
    let flush = |word: &mut String, out: &mut String| {
        if word.is_empty() {
            return;
        }
        if let Some(k) = kept_word(word) {
            out.push_str(k);
        } else {
            let parts: Vec<String> = word.split('-').map(|p| kept_word(p).map(str::to_owned).unwrap_or_else(|| if upper { title_word(p) } else { p.to_owned() })).collect();
            out.push_str(&parts.join("-"));
        }
        word.clear();
    };
    for ch in t.chars() {
        if ch.is_alphanumeric() || ch == '_' || ch == '-' || ch == '\'' || ch == '\u{2019}' {
            word.push(ch);
        } else {
            flush(&mut word, &mut out);
            out.push(ch);
        }
    }
    flush(&mut word, &mut out);
    out
}

pub fn split_featured(skus: &[u64], width: f32, leaderboard: bool) -> (Vec<u64>, Vec<u64>) {
    let w = width.round();
    if skus.is_empty() {
        return (Vec::new(), Vec::new());
    }
    if !leaderboard || w < 564. {
        return (Vec::new(), skus.to_vec());
    }
    if w < 1104. {
        if skus.len() >= 2 {
            return (Vec::new(), skus.to_vec());
        }
        return (skus[..1].to_vec(), skus[1..].to_vec());
    }
    let n = skus.len().min(2);
    (skus[..n].to_vec(), skus[n..].to_vec())
}

pub fn small_columns(inner: f32) -> (usize, f32) {
    let cols = (((inner + GRID_GAP) / (CARD_MIN_W + GRID_GAP)).floor() as usize).max(1);
    (cols, (inner - GRID_GAP * (cols as f32 - 1.)) / cols as f32)
}

pub fn medium_columns(inner: f32, n: usize) -> (usize, f32) {
    let fit = (((inner + GRID_GAP) / (CARD_MIN_W + GRID_GAP)).floor() as usize).max(1);
    let cols = fit.min(n.max(1));
    (cols, ((inner - GRID_GAP * (cols as f32 - 1.)) / cols as f32).min(MEDIUM_MAX_W))
}

pub fn open_game_shop(app: u64) {
    OPEN.with(|o| o.set(Some((app, 0))));
    MENU.with(|m| m.set(false));
}

pub fn close_game_shop() {
    OPEN.with(|o| o.set(None));
    MENU.with(|m| m.set(false));
}

pub fn open() -> Option<(u64, usize)> {
    OPEN.with(Cell::get)
}

fn select_page(i: usize) {
    OPEN.with(|o| o.set(o.get().map(|(a, _)| (a, i))));
}

fn ensure<H: ShopHost>(app: &H, id: u64, cx: &mut Context<H>) -> Option<Rc<Storefront>> {
    if let Some(v) = FRONTS.with(|f| f.borrow().get(&id).cloned()) {
        return v;
    }
    FRONTS.with(|f| f.borrow_mut().insert(id, None));
    let fut = app.backend().game_storefront(id);
    cx.spawn(async move |this, cx| {
        let v = fut.await.ok().and_then(|v| parse_storefront(&v)).map(Rc::new);
        FRONTS.with(|f| f.borrow_mut().insert(id, v));
        let _ = this.update(cx, |_, cx| cx.notify());
    })
    .detach();
    None
}

fn glyph(name: &str, size: f32, color: gpui::Hsla) -> gpui::Svg {
    gpui::svg().path(phoenix_theme::icons::path(name)).size(z(size)).flex_none().text_color(color)
}

fn icon_button(id: &'static str, icon: &'static str) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .node("button", move || id.into())
        .flex_none()
        .size(z(32.))
        .rounded(z(8.))
        .border_1()
        .border_color(tk(idx::CONTROL_SECONDARY_BORDER_DEFAULT))
        .bg(tk(idx::CONTROL_SECONDARY_BACKGROUND_DEFAULT))
        .hover(|s| s.bg(tk(idx::CONTROL_SECONDARY_BACKGROUND_HOVER)))
        .active(|s| s.bg(tk(idx::CONTROL_SECONDARY_BACKGROUND_HOVER)))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .child(glyph(icon, 16., tk(idx::CONTROL_SECONDARY_TEXT_DEFAULT)))
}

fn header<H: ShopHost>(front: &Storefront, page: usize, width: f32, shops: &[GameShop], orbs: Option<u64>, cx: &mut Context<H>) -> AnyElement {
    let open_menu = MENU.with(Cell::get);
    let underline = |d: gpui::Stateful<gpui::Div>, on: bool| {
        d.h_full().flex().items_center().border_b_1().pt(z(1.)).border_color(if on { tk(idx::ICON_STRONG) } else { gpui::transparent_black() }).hover(|s| s.border_color(tk(idx::BRAND_500)))
    };
    let trigger = underline(div().id("game-shop-dropdown").node("button", || "game-shop-dropdown".into()).flex_none().gap(z(8.)).cursor_pointer(), false)
        .ml(z(HEADER_GAP))
        .when(width >= 948., |d| d.children(front.icon.clone().map(|u| img(u).size(z(24.)).min_w(z(24.)).rounded(z(4.)).flex_none())))
        .child(div().text_size(z(16.)).line_height(z(20.)).font_weight(FontWeight::MEDIUM).text_color(tk(idx::TEXT_DEFAULT)).whitespace_nowrap().child(front.name.clone()))
        .child(glyph(if open_menu { "chevron-up" } else { "chevron" }, 16., tk(idx::TEXT_DEFAULT)))
        .child(gpui::canvas(|b, _, _| TRIGGER.with(|t| t.set(Some(b))), |_, _, _, _| {}).absolute().size_full())
        .relative()
        .on_click(cx.listener(|_, _, _, cx| {
            MENU.with(|m| m.set(!m.get()));
            cx.notify();
        }));
    let titles = (front.pages.len() > 1).then(|| {
        div().h_full().flex().items_center().gap(z(HEADER_GAP)).ml(z(HEADER_GAP)).children(front.pages.iter().enumerate().map(|(i, p)| {
            underline(div().id(SharedString::from(format!("game-shop-page-{i}"))).node("tab", move || format!("game-shop-page-{i}")).flex_none().cursor_pointer(), i == page)
                .text_size(z(14.))
                .line_height(z(18.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(tk(idx::TEXT_DEFAULT))
                .child(page_title(&p.title))
                .on_click(cx.listener(move |_, _, _, cx| {
                    select_page(i);
                    phoenix_ui_kit::scrollbar::handle("game-shop-scroll").set_offset(gpui::point(gpui::px(0.), gpui::px(0.)));
                    cx.notify();
                }))
        }))
    });
    let menu = open_menu.then(|| TRIGGER.with(Cell::get)).flatten().map(|b| {
        use phoenix_ui_kit::context_menu::{Dismiss, Handler, MenuItem};
        let items: Vec<MenuItem> = shops
            .iter()
            .map(|g| {
                let id = g.id;
                let on_click: Handler = Rc::new(move |_: &gpui::ClickEvent, w: &mut Window, _: &mut gpui::App| {
                    open_game_shop(id);
                    w.refresh();
                });
                let leading = match &g.icon {
                    Some(u) => img(u.clone()).size(z(20.)).rounded(z(4.)).flex_none().into_any_element(),
                    None => div().size(z(20.)).flex_none().into_any_element(),
                };
                let label: SharedString = g.name.clone();
                MenuItem::Leading { label, leading, subtext: None, on_click: Some(on_click) }
            })
            .collect();
        let dismiss: Dismiss = Rc::new(|w: &mut Window, _: &mut gpui::App| {
            MENU.with(|m| m.set(false));
            w.refresh();
        });
        phoenix_ui_kit::context_menu::render_anchored(gpui::point(b.left(), b.bottom()), gpui::Anchor::TopLeft, items, dismiss)
    });
    div()
        .node("header", || "game-shop-header".into())
        .flex_none()
        .w_full()
        .min_w_0()
        .overflow_hidden()
        .h(z(49.))
        .pl(z(20.))
        .pr(z(12.))
        .border_b_1()
        .border_color(tk(idx::BORDER_SUBTLE))
        .bg(tk(idx::BACKGROUND_BASE_LOWER))
        .flex()
        .items_center()
        .child(
            div()
                .id("game-shop-home")
                .node("button", || "game-shop-home".into())
                .flex_none()
                .cursor_pointer()
                .child(glyph("shop", 24., tk(idx::TEXT_DEFAULT)))
                .on_click(cx.listener(|_, _, _, cx| {
                    close_game_shop();
                    cx.notify();
                })),
        )
        .child(div().flex_none().ml(z(HEADER_GAP)).w(z(1.)).h(z(32.)).bg(tk(idx::BORDER_STRONG)))
        .child(trigger)
        .children(titles)
        .child(
            div()
                .ml_auto()
                .pl(z(10.))
                .flex()
                .flex_none()
                .items_center()
                .gap(z(10.))
                .child(icon_button("game-shop-wishlist", "heart"))
                .child(
                    div()
                        .flex_none()
                        .h(z(32.))
                        .px(z(12.))
                        .gap(z(2.))
                        .rounded(z(8.))
                        .bg(tk(idx::BACKGROUND_MOD_SUBTLE))
                        .flex()
                        .items_center()
                        .child(glyph("orbs", 20., tk(idx::INTERACTIVE_TEXT_DEFAULT)))
                        .children(orbs.map(|b| div().text_size(z(16.)).line_height(z(20.)).font_weight(FontWeight::SEMIBOLD).text_color(tk(idx::TEXT_STRONG)).child(b.to_string()))),
                )
                .child(icon_button("game-shop-info", "info")),
        )
        .children(menu)
        .into_any_element()
}

fn card(front: &Storefront, sku: u64, variant: Variant, w: f32, n: usize) -> Option<AnyElement> {
    let it = front.items.get(&sku)?;
    let h = match variant {
        Variant::Small => SMALL_H,
        Variant::Medium => MEDIUM_H,
    };
    let group: SharedString = format!("game-shop-card-{n}-{sku}").into();
    let (bg_size, fg_size) = (1024, 512);
    let price = it.price.as_ref().map(|p| format_price(p.0, p.1, &p.2));
    let buy: SharedString = match &price {
        Some(p) => phoenix_i18n::t!("shop.buy_for", price = p.clone()),
        None => phoenix_i18n::t!("shop.buy"),
    };
    Some(
        div()
            .id(group.clone())
            .group(group.clone())
            .node_opt("card", phoenix_ui_kit::tag::seq("game-shop-card"))
            .w(z(w))
            .h(z(h))
            .flex_none()
            .relative()
            .overflow_hidden()
            .rounded(z(8.))
            .border_2()
            .border_color(tk(idx::BORDER_SUBTLE))
            .bg(tk(idx::BACKGROUND_BASE_LOW))
            .cursor_pointer()
            .flex()
            .flex_col()
            .justify_end()
            .children(it.card_background.map(|a| img(store_asset(front.app, a, bg_size)).absolute().inset_0().size_full().object_fit(gpui::ObjectFit::Cover)))
            .children(it.card_image.map(|a| img(store_asset(front.app, a, fg_size)).absolute().inset_0().size_full().object_fit(gpui::ObjectFit::Cover)))
            .child(
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .bottom(z(-0.25 * h))
                    .h(z(h))
                    .bg(gpui::linear_gradient(0., gpui::linear_color_stop(gpui::black().opacity(0.9), 0.3), gpui::linear_color_stop(gpui::black().opacity(0.), 0.8))),
            )
            .child(
                div()
                    .relative()
                    .p(z(16.))
                    .flex()
                    .flex_col()
                    .gap(z(4.))
                    .child(
                        div()
                            .flex()
                            .gap(z(4.))
                            .group_hover(group.clone(), |s| s.opacity(0.))
                            .child(div().min_w_0().truncate().text_size(z(16.)).line_height(z(20.)).font_weight(FontWeight::MEDIUM).text_color(tk(idx::TEXT_OVERLAY_LIGHT)).child(it.name.clone())),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(z(4.))
                            .group_hover(group.clone(), |s| s.opacity(0.))
                            .children(price.map(|p| div().truncate().text_size(z(16.)).line_height(z(20.)).font_weight(FontWeight::SEMIBOLD).text_color(tk(idx::TEXT_OVERLAY_LIGHT)).child(p))),
                    ),
            )
            .child(
                div()
                    .absolute()
                    .left(z(16.))
                    .right(z(16.))
                    .bottom(z(16.))
                    .opacity(0.)
                    .group_hover(group, |s| s.opacity(1.))
                    .child(phoenix_ui_kit::controls::button(SharedString::from(format!("game-shop-buy-{n}-{sku}")), buy, phoenix_ui_kit::controls::BtnKind::Primary).w_full().h(z(40.))),
            )
            .into_any_element(),
    )
}

fn grid(front: &Storefront, skus: &[u64], variant: Variant, inner: f32, top: f32, base: usize) -> AnyElement {
    let (cols, w) = match variant {
        Variant::Small => small_columns(inner),
        Variant::Medium => medium_columns(inner, skus.len()),
    };
    let shown: Vec<u64> = skus.iter().copied().filter(|s| front.items.contains_key(s)).collect();
    let mut col = div().w_full().mt(z(top)).flex().flex_col().items_center().gap(z(GRID_GAP));
    for (r, row) in shown.chunks(cols).enumerate() {
        let mut line = div().w_full().flex().gap(z(GRID_GAP)).when(variant == Variant::Medium, |d| d.justify_center());
        for (k, s) in row.iter().enumerate() {
            line = line.children(card(front, *s, variant, w, base + r * cols + k));
        }
        col = col.child(line);
    }
    col.into_any_element()
}

fn section(front: &Storefront, title: &SharedString, skus: &[u64], variant: Variant, inner: f32, base: usize) -> Option<AnyElement> {
    if skus.is_empty() {
        return None;
    }
    let titled = !title.is_empty();
    Some(
        div()
            .w_full()
            .when(titled, |d| {
                d.child(
                    div()
                        .mt(z(SECTION_TITLE_TOP))
                        .truncate()
                        .text_size(z(20.))
                        .line_height(z(24.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(tk(idx::TEXT_STRONG))
                        .child(title.clone()),
                )
            })
            .child(grid(front, skus, variant, inner, if titled { TITLE_GRID_TOP } else { GRID_GAP }, base))
            .into_any_element(),
    )
}

pub fn render<H: ShopHost>(app: &mut H, shops: &[GameShop], orbs: Option<u64>, window: &mut Window, cx: &mut Context<H>) -> Option<AnyElement> {
    let (id, page) = open()?;
    let zoom = phoenix_theme::zoom();
    let width = f32::from(window.viewport_size().width) / zoom - H::sidebar_width() - 72.;
    let Some(front) = ensure(app, id, cx) else {
        return Some(
            div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .bg(tk(idx::BACKGROUND_BASE_LOWEST))
                .child(phoenix_ui_kit::spinner::spinner())
                .into_any_element(),
        );
    };
    let page = page.min(front.pages.len().saturating_sub(1));
    let head = header(&front, page, width, shops, orbs, cx);
    let Some(p) = front.pages.get(page) else {
        return Some(div().size_full().flex().flex_col().bg(tk(idx::BACKGROUND_BASE_LOWEST)).child(head).into_any_element());
    };
    let content_w = (width - 16.).min(CONTENT_MAX_W);
    let inner = content_w - 2. * CONTENT_PAD;
    let (featured, rest) = split_featured(&p.skus, content_w, p.leaderboard);
    let mut body = div().relative().mx_auto().w(z(content_w)).p(z(CONTENT_PAD)).flex().flex_col();
    let empty = SharedString::default();
    let mut base = 0;
    body = body.children(section(&front, &empty, &featured, Variant::Medium, inner, base));
    base += featured.len();
    body = body.children(section(&front, &empty, &rest, Variant::Small, inner, base));
    base += rest.len();
    for s in &p.sections {
        body = body.children(section(&front, &s.title, &s.skus, Variant::Small, inner, base));
        base += s.skus.len();
    }
    let bg_color = tk(idx::BACKGROUND_BASE_LOWEST);
    let background = p.background.map(|a| {
        div()
            .absolute()
            .top_0()
            .left_0()
            .right_0()
            .h(z(BG_MAX_H))
            .child(img(store_asset(front.app, a, 2048)).absolute().inset_0().size_full().object_fit(gpui::ObjectFit::Cover).opacity(0.5))
            .child(div().absolute().top_0().left_0().right_0().h(z(BG_FADE)).bg(gpui::linear_gradient(180., gpui::linear_color_stop(bg_color.opacity(0.), 0.), gpui::linear_color_stop(bg_color, 1.))))
            .child(div().absolute().top(z(BG_FADE)).left_0().right_0().bottom_0().bg(bg_color))
    });
    let handle = phoenix_ui_kit::scrollbar::handle("game-shop-scroll");
    Some(
        div()
            .size_full()
            .min_w_0()
            .overflow_hidden()
            .flex()
            .flex_col()
            .bg(bg_color)
            .child(head)
            .child(
                phoenix_ui_kit::scrollbar::host(phoenix_ui_kit::scrollbar::Bar::Thin)
                    .flex_1()
                    .min_h_0()
                    .child(
                        div()
                            .id("game-shop-scroll")
                            .node("scroller", || "game-shop-scroll".into())
                            .flex_1()
                            .min_h_0()
                            .min_w_0()
                            .overflow_y_scroll()
                            .track_scroll(&handle)
                            .child(div().relative().w_full().min_h_full().children(background).child(body)),
                    )
                    .children(phoenix_ui_kit::scrollbar::bar_for("game-shop-scroll", phoenix_ui_kit::scrollbar::Bar::Thin)),
            )
            .into_any_element(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn front() -> Value {
        json!({
            "application_id": "10",
            "application": {"id": "10", "name": "Game", "icon": "ab"},
            "pages": [
                {"title": "NEW", "leaderboard": {"background_image_asset_id": "7"}, "sku_ids": ["1"], "sections": [{"title": "", "sku_ids": ["2", "3"]}]},
                {"title": "HOT", "leaderboard": null, "sku_ids": [], "sections": [{"title": "Bundles", "sku_ids": ["3"]}]}
            ],
            "store_listings": [
                {"sku": {"id": "1", "name": "One", "price": {"amount": 1870, "currency": "eur", "currency_exponent": 2},
                  "tenant_metadata": {"social_layer": {"card_image_asset_id": "11", "card_background_image_asset_id": "12"}}}},
                {"thumbnail_asset_id": "21", "sku": {"id": "2", "name": "Two", "exclusive": true}},
                {"sku": {"id": "3", "name": "Three"}}
            ]
        })
    }

    #[test]
    fn storefront_parses_like_the_client() {
        let f = parse_storefront(&front()).unwrap();
        assert_eq!(f.app, 10);
        assert_eq!(f.name.as_ref(), "Game");
        assert_eq!(f.icon.as_deref(), Some("https://cdn.discordapp.com/app-icons/10/ab.webp?size=32"));
        assert_eq!(f.pages.len(), 2);
        assert_eq!(f.pages[0].skus, vec![1]);
        assert_eq!(f.pages[0].background, Some(7));
        assert!(f.pages[0].leaderboard);
        assert!(!f.pages[1].leaderboard);
        assert_eq!(f.pages[1].sections[0].title.as_ref(), "Bundles");
        let one = &f.items[&1];
        assert_eq!(one.price, Some((1870, 2, "eur".into())));
        assert_eq!((one.card_image, one.card_background), (Some(11), Some(12)));
        assert_eq!(f.items[&2].card_image, Some(21));
        assert!(f.items[&2].exclusive);
        assert!(parse_storefront(&Value::Null).is_none());
    }

    #[test]
    fn featured_split_follows_the_page_width() {
        assert_eq!(split_featured(&[1, 2, 3], 1104., true), (vec![1, 2], vec![3]));
        assert_eq!(split_featured(&[1, 2, 3], 1056., true), (vec![], vec![1, 2, 3]));
        assert_eq!(split_featured(&[1], 1056., true), (vec![1], vec![]));
        assert_eq!(split_featured(&[1, 2], 563., true), (vec![], vec![1, 2]));
        assert_eq!(split_featured(&[1, 2], 1200., false), (vec![], vec![1, 2]));
    }

    #[test]
    fn grids_follow_the_css_tracks() {
        assert_eq!(small_columns(1008.), (3, 320.));
        assert_eq!(small_columns(1007.), (3, 1007. / 3. - 16.));
        assert_eq!(small_columns(300.).0, 1);
        assert_eq!(medium_columns(1008., 1), (1, 516.));
        assert_eq!(medium_columns(1008., 2), (2, 492.));
    }

    #[test]
    fn asset_urls_and_titles_follow_the_client() {
        assert_eq!(store_asset(10, 7, 2048).as_ref(), "https://cdn.discordapp.com/app-assets/10/store/7.webp?size=2048");
        assert_eq!(page_title("NEW"), "New");
        assert_eq!(page_title(""), "");
        assert_eq!(page_title("BUY XP DLC"), "Buy XP DLC");
        assert_eq!(page_title("Mixed Case"), "Mixed Case");
        assert_eq!(page_title("NEW-HOT"), "New-Hot");
    }
}
