use phoenix_api::rest::collectibles::LookSku;

pub use crate::model::kind;
use crate::model::card_of_look;

pub const MODAL_W: f32 = 960.;
pub const MODAL_H: f32 = 650.;
pub const RAIL_W: f32 = 330.;
pub const PREVIEW_AVATAR: f32 = 152.;

#[derive(Clone, Debug, PartialEq)]
pub struct Price {
    pub shown: (i64, u32, String),
    pub former: Option<(i64, u32, String)>,
    pub nitro: bool,
}

pub fn price(l: &LookSku, premium: bool) -> Option<Price> {
    let card = card_of_look(l)?;
    let base = card.base.clone();
    match (premium, card.nitro.clone(), base) {
        (true, Some(n), Some(b)) if n.0 < b.0 => Some(Price { shown: n, former: Some(b), nitro: true }),
        (true, Some(n), None) => Some(Price { shown: n, former: None, nitro: true }),
        (_, _, Some(b)) => Some(Price { shown: b, former: None, nitro: false }),
        _ => None,
    }
}

pub fn modal_width(viewport_w: f32) -> f32 {
    if viewport_w > 0. { MODAL_W.min(viewport_w - 32.) } else { MODAL_W }
}

pub fn fmt(p: &(i64, u32, String)) -> String {
    crate::model::format_price(p.0, p.1, &p.2)
}
