use std::cell::{Cell, RefCell};

use gpui::{AnyElement, Context, FontWeight, InteractiveElement, IntoElement, ParentElement, SharedString, StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder};
use serde_json::Value;

use crate::app::PhoenixApp;
use crate::theme::{generated::idx, z};
use crate::ui::shop_page::tk;
pub use phoenix_shop_ui::catalog::*;

thread_local! {
    static SORT_OPEN: Cell<bool> = const { Cell::new(false) };
    static ASKED: RefCell<String> = const { RefCell::new(String::new()) };
    static RESULTS: RefCell<Option<(String, Results)>> = const { RefCell::new(None) };
}

pub fn active() -> bool {
    FILTERS.with(|f| f.borrow().has_filters())
}

fn edit(cx: &mut Context<PhoenixApp>, f: impl FnOnce(&mut Filters)) {
    FILTERS.with(|x| f(&mut x.borrow_mut()));
    SORT_OPEN.with(|s| s.set(false));
    cx.notify();
}

fn ensure_results(app: &PhoenixApp, query: &str, cx: &mut Context<PhoenixApp>) {
    if ASKED.with(|a| *a.borrow() == query) {
        return;
    }
    ASKED.with(|a| *a.borrow_mut() = query.to_owned());
    let fut = app.backend.shop_search(query.to_owned());
    let q = query.to_owned();
    cx.spawn(async move |this, cx| {
        let v = fut.await.unwrap_or(Value::Null);
        RESULTS.with(|r| *r.borrow_mut() = Some((q, parse_results(&v))));
        let _ = this.update(cx, |_, cx| cx.notify());
    })
    .detach();
}

fn heading(text: SharedString) -> gpui::Div {
    div().mb(z(2.)).text_size(z(16.)).line_height(z(20.)).font_weight(FontWeight::SEMIBOLD).text_color(tk(idx::TEXT_STRONG)).child(text)
}

fn section() -> gpui::Div {
    div().flex().flex_col().gap(z(8.))
}

fn filter_bar(f: &Filters, cx: &mut Context<PhoenixApp>) -> gpui::Div {
    let mut types = div().flex().flex_col().gap(z(16.));
    for (t, key) in ITEM_TYPES {
        let on = f.types.contains(&t);
        types = types.child(crate::ui::controls::checkbox_option(("shop-ftype", t as usize), crate::t!(key), on).on_click(cx.listener(move |_, _, _, cx| edit(cx, |f| toggle(&mut f.types, t)))));
    }
    let only = div()
        .flex()
        .flex_col()
        .gap(z(16.))
        .child(crate::ui::controls::checkbox_option("shop-forbs", crate::t!("shop.f_orbs"), f.orbs).on_click(cx.listener(|_, _, _, cx| edit(cx, |f| f.orbs = !f.orbs))))
        .child(crate::ui::controls::checkbox_option("shop-fcollab", crate::t!("shop.f_collabs"), f.third_party).on_click(cx.listener(|_, _, _, cx| edit(cx, |f| f.third_party = !f.third_party))));
    let mut colors = section().child(heading(crate::t!("shop.f_colors")));
    for (r, row) in COLORS.iter().enumerate() {
        let mut line = div().flex().gap(z(8.));
        for (i, (code, rgb, key)) in row.iter().copied().enumerate() {
            let on = f.colors.contains(&code);
            let check = if rgb == 0xFFFFFF { idx::PRIMARY_530 } else { idx::WHITE };
            line = line.child(
                div()
                    .id(("shop-fcolor", r * 5 + i))
                    .relative()
                    .size(z(36.))
                    .flex_none()
                    .rounded_full()
                    .cursor_pointer()
                    .bg(gpui::rgb(rgb))
                    .border_1()
                    .border_color(tk(idx::BORDER_NORMAL))
                    .when(on, |d| d.child(div().absolute().inset(z(-4.)).rounded_full().border_2().border_color(tk(idx::BRAND_500))))
                    .child(div().absolute().inset_0().rounded_full().bg(gpui::linear_gradient(180., gpui::linear_color_stop(gpui::transparent_black(), 0.), gpui::linear_color_stop(gpui::black().opacity(0.3), 1.))))
                    .when(on, |d| d.child(div().absolute().inset_0().flex().items_center().justify_center().child(gpui::svg().path(crate::icons::path("check")).size(z(16.)).text_color(tk(check)))))
                    .tooltip(crate::ui::tooltip::tip(crate::t!(key)))
                    .on_click(cx.listener(move |_, _, _, cx| edit(cx, |f| toggle(&mut f.colors, code)))),
            );
        }
        colors = colors.child(line);
    }
    let mut themes = div().flex().flex_wrap().gap(z(8.));
    for (i, (code, icon, key)) in THEMES.iter().copied().enumerate() {
        let on = f.themes.contains(&code);
        let fg = if on { tk(idx::WHITE) } else { tk(idx::INTERACTIVE_TEXT_DEFAULT) };
        themes = themes.child(
            div()
                .id(("shop-ftheme", i))
                .flex()
                .items_center()
                .gap(z(6.))
                .p(z(8.))
                .rounded(z(8.))
                .border_1()
                .border_color(tk(idx::BORDER_NORMAL))
                .whitespace_nowrap()
                .cursor_pointer()
                .when(on, |d| d.bg(tk(idx::BRAND_500)))
                .child(gpui::svg().path(crate::icons::path(icon)).size(z(16.)).flex_none().text_color(fg))
                .child(div().text_size(z(16.)).line_height(z(20.)).font_weight(FontWeight::MEDIUM).text_color(if on { tk(idx::WHITE) } else { tk(idx::TEXT_DEFAULT) }).child(crate::t!(key)))
                .on_click(cx.listener(move |_, _, _, cx| edit(cx, |f| toggle(&mut f.themes, code)))),
        );
    }
    div()
        .flex()
        .flex_col()
        .gap(z(24.))
        .bg(tk(idx::BACKGROUND_BASE_LOWER))
        .child(section().child(heading(crate::t!("shop.f_item_type"))).child(types))
        .child(section().child(heading(crate::t!("shop.f_show_only"))).child(only))
        .child(colors)
        .child(section().child(heading(crate::t!("shop.f_theme"))).child(themes))
        .when(f.has_filters(), |d| {
            d.child(
                crate::ui::controls::button("shop-freset", crate::t!("shop.f_clear"), crate::ui::controls::BtnKind::Secondary)
                    .w_full()
                    .on_click(cx.listener(|_, _, _, cx| edit(cx, |f| *f = Filters::default()))),
            )
        })
}

fn title(f: &Filters, res: Option<&Results>) -> SharedString {
    if !f.has_filters() {
        return SharedString::default();
    }
    let Some(r) = res else { return crate::t!("common.loading") };
    let n = r.total;
    if !f.third_party && f.types.len() == 1 {
        match f.types[0] {
            0 => return crate::t!("shop.count_decorations", n = n),
            2 => return crate::t!("shop.count_nameplates", n = n),
            1 => return crate::t!("shop.count_effects", n = n),
            3 => return crate::t!("shop.count_frames", n = n),
            1000 => return crate::t!("shop.count_bundles", n = n),
            _ => {}
        }
    }
    if f.types.is_empty() && f.third_party {
        return crate::t!("shop.count_collabs", n = n);
    }
    crate::t!("shop.count_results", n = n)
}

fn sort_select(f: &Filters, cx: &mut Context<PhoenixApp>) -> AnyElement {
    let cur = f.effective_sort();
    let open = SORT_OPEN.with(Cell::get);
    let options: Vec<Sort> = Sort::ALL.into_iter().filter(|s| *s != Sort::Relevance || f.relevance_allowed()).collect();
    let field = div()
        .id("shop-fsort")
        .w(z(200.))
        .h(z(40.))
        .px(z(12.))
        .rounded(z(8.))
        .bg(tk(idx::INPUT_BACKGROUND_DEFAULT))
        .border_1()
        .border_color(tk(idx::INPUT_BORDER_DEFAULT))
        .flex()
        .items_center()
        .justify_between()
        .gap(z(8.))
        .cursor_pointer()
        .text_size(z(16.))
        .line_height(z(20.))
        .text_color(tk(idx::TEXT_STRONG))
        .child(div().min_w_0().truncate().child(cur.label()))
        .child(gpui::svg().path(crate::icons::path("chevron")).size(z(18.)).flex_none().text_color(tk(idx::ICON_DEFAULT)))
        .on_click(cx.listener(|_, _, _, cx| {
            SORT_OPEN.with(|s| s.set(!s.get()));
            cx.notify();
        }));
    let mut list = div()
        .id("shop-fsort-list")
        .occlude()
        .absolute()
        .top(z(44.))
        .left_0()
        .w(z(200.))
        .p(z(4.))
        .rounded(z(8.))
        .bg(tk(idx::BACKGROUND_SURFACE_HIGH))
        .border_1()
        .border_color(tk(idx::BORDER_SUBTLE))
        .shadow_lg()
        .flex()
        .flex_col()
        .on_mouse_down_out(cx.listener(|_, _, _, cx| {
            SORT_OPEN.with(|s| s.set(false));
            cx.notify();
        }));
    for (i, s) in options.into_iter().enumerate() {
        list = list.child(
            div()
                .id(("shop-fsort-opt", i))
                .h(z(40.))
                .px(z(8.))
                .rounded(z(4.))
                .flex()
                .items_center()
                .cursor_pointer()
                .text_size(z(16.))
                .text_color(tk(if s == cur { idx::TEXT_STRONG } else { idx::TEXT_DEFAULT }))
                .when(s == cur, |d| d.bg(tk(idx::BACKGROUND_MOD_NORMAL)))
                .hover(|d| d.bg(tk(idx::BACKGROUND_MOD_SUBTLE)))
                .child(s.label())
                .on_click(cx.listener(move |_, _, _, cx| edit(cx, |f| f.sort = Some(s)))),
        );
    }
    div().relative().child(field).when(open, |d| d.child(gpui::deferred(list).with_priority(30))).into_any_element()
}

pub fn render(app: &mut PhoenixApp, width: f32, window: &mut Window, default_body: AnyElement, cx: &mut Context<PhoenixApp>) -> AnyElement {
    let window_w = f32::from(window.viewport_size().width);
    let window_h = f32::from(window.viewport_size().height);
    let f = FILTERS.with(|f| f.borrow().clone());
    let bar_open = BAR_OPEN.with(Cell::get);
    let dock = bar_open && docked(window_w);
    let float = bar_open && overlay(window_w);
    let inner = (width - if dock { BAR_W + 13. } else { 0. }).min(INVENTORY_MAX_W) - 40.;
    let cols = grid_columns(inner);
    let query = f.query(5 * cols);
    let res = if f.has_filters() {
        ensure_results(app, &query, cx);
        RESULTS.with(|r| r.borrow().as_ref().filter(|(q, _)| *q == query).map(|(_, r)| r.clone()))
    } else {
        None
    };
    let toggle_btn = crate::ui::controls::button("shop-fbar", SharedString::default(), crate::ui::controls::BtnKind::Secondary)
        .gap(z(4.))
        .child(if bar_open { crate::t!("shop.f_hide") } else { crate::t!("shop.f_show") })
        .child(gpui::svg().path(crate::icons::path("inbox/filter")).size(z(20.)).flex_none().text_color(tk(idx::CONTROL_SECONDARY_TEXT_DEFAULT)))
        .on_click(cx.listener(|_, _, _, cx| {
            BAR_OPEN.with(|b| b.set(!b.get()));
            cx.notify();
        }));
    let controls = div()
        .relative()
        .flex()
        .justify_between()
        .gap(z(8.))
        .min_h(z(40.))
        .pt(z(20.))
        .pb(z(24.))
        .child(div().flex().items_center().text_size(z(20.)).line_height(z(24.)).font_weight(FontWeight::SEMIBOLD).text_color(tk(idx::TEXT_STRONG)).child(title(&f, res.as_ref())))
        .child(
            div()
                .flex()
                .items_center()
                .gap(z(8.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(z(12.))
                        .child(div().text_size(z(16.)).line_height(z(20.)).font_weight(FontWeight::SEMIBOLD).text_color(tk(idx::TEXT_DEFAULT)).child(crate::t!("shop.sort_by")))
                        .child(sort_select(&f, cx)),
                )
                .child(toggle_btn),
        )
        .when(float, |d| {
            d.child(gpui::deferred(
                div()
                    .id("shop-filter-overlay")
                    .occlude()
                    .absolute()
                    .top(gpui::relative(1.))
                    .right_0()
                    .w(z(BAR_W))
                    .max_h(z((window_h - 160.).max(120.)))
                    .overflow_y_scroll()
                    .rounded(z(8.))
                    .bg(tk(idx::BACKGROUND_BASE_LOWER))
                    .border_1()
                    .border_color(tk(idx::BORDER_SUBTLE))
                    .shadow_lg()
                    .pt(z(16.))
                    .pb(z(16.))
                    .pl(z(16.))
                    .on_mouse_down_out(cx.listener(|_, _, _, cx| {
                        BAR_OPEN.with(|b| b.set(false));
                        cx.notify();
                    }))
                    .child(filter_bar(&f, cx)),
            )
            .with_priority(20))
        });
    let body: AnyElement = if !f.has_filters() {
        default_body
    } else if let Some(r) = res {
        let cards = crate::ui::shop_page::cards_by_sku(&r.skus);
        let card_w = ((inner - GRID_GAP * (cols as f32 - 1.)) / cols as f32).max(GRID_MIN);
        let mut grid = div().flex().flex_col().gap(z(GRID_GAP)).mb(z(40.));
        for row in cards.chunks(cols) {
            let mut line = div().flex().gap(z(GRID_GAP));
            for k in row {
                line = line.child(crate::ui::shop_page::card(app, k, card_w, 0, cx));
            }
            grid = grid.child(line);
        }
        grid.into_any_element()
    } else {
        div().text_color(tk(idx::TEXT_MUTED)).child(crate::t!("common.loading")).into_any_element()
    };
    let inventory = div().flex_1().min_w_0().flex().justify_center().child(div().w_full().max_w(z(INVENTORY_MAX_W)).px(z(20.)).mb(z(60.)).flex().flex_col().child(controls).child(body));
    div()
        .w_full()
        .flex()
        .items_start()
        .child(inventory)
        .when(dock, |d| {
            d.child(div().flex_none().w(z(BAR_W + 1.)).border_l_1().border_color(tk(idx::BORDER_SUBTLE)).pl(z(12.)).pt(z(15.)).child(filter_bar(&f, cx)))
        })
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn query_follows_the_client_search_params() {
        let mut f = Filters::default();
        assert!(!f.has_filters());
        toggle(&mut f.types, 2);
        toggle(&mut f.colors, "COLLECTIBLES_COLOR_RED");
        f.third_party = true;
        assert_eq!(
            f.query(20),
            "item_types=2&colors=COLLECTIBLES_COLOR_RED&is_first_party=false&offset=0&limit=20&sort_type=popularity&sort_direction=desc&published_collections_only=true"
        );
        toggle(&mut f.types, 2);
        assert_eq!(f.effective_sort(), Sort::Recent);
        assert!(f.relevance_allowed());
    }

    #[test]
    fn filter_bar_docks_above_1400_and_floats_below() {
        assert!(overlay(940.) && !docked(940.));
        assert!(!overlay(1400.) && !docked(1400.));
        assert!(docked(1920.) && !overlay(1920.));
        assert_eq!(grid_columns(1084.), 4);
        assert_eq!(grid_columns(500.), 1);
    }

    #[test]
    fn results_read_sku_ids_and_total() {
        let v = serde_json::json!({"skus": ["11", "12"], "pagination": {"total": 40, "has_more": true}});
        assert_eq!(parse_results(&v), Results { skus: vec![11, 12], total: 40 });
    }
}
