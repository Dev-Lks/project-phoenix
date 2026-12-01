use gpui::SharedString;
use serde_json::Value;

use crate::model::url;

pub const PRODUCT_EFFECT: u64 = 1;
pub const PRODUCT_BUNDLE: u64 = 1000;
pub const PRODUCT_VARIANTS: u64 = 2000;
pub const SECTION_MAX_W: f32 = 1124.;
pub const SECTION_PAD: f32 = 20.;
pub const GRID_GAP: f32 = 24.;
pub const RELATED_MAX: usize = 8;
pub const CAROUSEL_SCOPE: usize = 10_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    Square,
    Tall,
    Wide,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Category {
    pub sku: u64,
    pub name: SharedString,
    pub hero_banner: Option<SharedString>,
    pub hero_logo: Option<SharedString>,
    pub backdrop: Option<(u32, u32)>,
    pub hero_ranking: Vec<u64>,
    pub catalog_banner: Option<SharedString>,
    pub featured_block: Option<SharedString>,
    pub products: Vec<(u64, Shape)>,
    pub unpublished: bool,
}

pub fn shape(p: &Value) -> Shape {
    let ty = p.get("type").and_then(Value::as_u64);
    let variants: Vec<Option<u64>> = p.get("variants").and_then(Value::as_array).into_iter().flatten().map(|v| v.get("type").and_then(Value::as_u64)).collect();
    match ty {
        Some(PRODUCT_EFFECT) => Shape::Tall,
        Some(PRODUCT_BUNDLE) => Shape::Wide,
        Some(PRODUCT_VARIANTS) if !variants.is_empty() && variants.iter().all(|t| *t == Some(PRODUCT_EFFECT)) => Shape::Tall,
        _ => Shape::Square,
    }
}

pub fn parse_categories(v: &Value) -> Vec<Category> {
    v.get("categories")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|c| {
            let ids = |k: &str| -> Vec<u64> { c.get(k).and_then(Value::as_array).into_iter().flatten().filter_map(|s| s.as_str()?.parse().ok()).collect() };
            Some(Category {
                sku: c.get("sku_id")?.as_str()?.parse().ok()?,
                name: c.get("name").and_then(Value::as_str).unwrap_or_default().to_owned().into(),
                hero_banner: url(c, "hero_banner_url"),
                hero_logo: url(c, "hero_logo_url"),
                backdrop: c
                    .get("hero_banner_display_config")
                    .and_then(|d| d.get("background_style"))
                    .and_then(Value::as_str)
                    .and_then(crate::model::backdrop),
                hero_ranking: ids("hero_ranking"),
                catalog_banner: url(c, "catalog_banner_url"),
                featured_block: url(c, "featured_block_url"),
                products: c
                    .get("products")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter_map(|p| Some((p.get("sku_id")?.as_str()?.parse().ok()?, shape(p))))
                    .collect(),
                unpublished: c.get("unpublished_at").is_some_and(|u| !u.is_null()),
            })
        })
        .collect()
}

pub fn columns(container: f32) -> usize {
    match container {
        w if w <= 480. => 1,
        w if w <= 768. => 2,
        w if w <= 896. => 3,
        _ => 4,
    }
}

pub fn pack(shapes: &[Shape], cols: usize) -> (Vec<(usize, usize)>, usize) {
    let cols = cols.max(1);
    let mut taken: Vec<Vec<bool>> = Vec::new();
    let mut out = Vec::with_capacity(shapes.len());
    for s in shapes {
        let (w, h) = match s {
            Shape::Square => (1, 1),
            Shape::Tall => (1, 2),
            Shape::Wide => (2.min(cols), 1),
        };
        let mut r = 0;
        let spot = loop {
            while taken.len() < r + h {
                taken.push(vec![false; cols]);
            }
            if let Some(c) = (0..=cols - w).find(|&c| (r..r + h).all(|rr| (c..c + w).all(|cc| !taken[rr][cc]))) {
                break (r, c);
            }
            r += 1;
        };
        for row in taken.iter_mut().skip(spot.0).take(h) {
            for cell in row.iter_mut().skip(spot.1).take(w) {
                *cell = true;
            }
        }
        out.push(spot);
    }
    let rows = taken.iter().rposition(|r| r.iter().any(|c| *c)).map_or(0, |i| i + 1);
    (out, rows)
}

pub fn related(all: &[Category], current: u64) -> Vec<Category> {
    let start = all.iter().position(|c| c.sku == current).map_or(0, |i| i + 1);
    all.iter().skip(start).chain(all.iter().take(start)).filter(|c| c.sku != current && c.featured_block.is_some() && !c.unpublished).take(RELATED_MAX).cloned().collect()
}
