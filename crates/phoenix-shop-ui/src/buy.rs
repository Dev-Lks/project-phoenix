use phoenix_api::rest::collectibles::LookSku;
use phoenix_model::Id;

use crate::model::{ORB_CURRENCY, Shown, card_of_look, format_price, shown_price};

pub const WIDTH: f32 = 480.;
pub const REVIEW_WIDTH: f32 = 720.;
pub const FRIENDS_MAX_H: f32 = 220.;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Step {
    Gift,
    Review,
}

pub struct State {
    pub look: LookSku,
    pub gift: bool,
    pub recipient: Option<Id>,
    pub step: Step,
}

pub fn first_step(gift: bool) -> Step {
    if gift { Step::Gift } else { Step::Review }
}

pub fn steps(gift: bool) -> Vec<Step> {
    if gift { vec![Step::Gift, Step::Review] } else { vec![Step::Review] }
}

pub struct Invoice {
    pub subtotal: String,
    pub tax: String,
    pub total: String,
}

pub fn demo_invoice(l: &LookSku, premium: bool, balance: Option<u64>) -> Option<Invoice> {
    let k = card_of_look(l)?;
    Some(match shown_price(&k, premium, balance)? {
        Shown::Fiat { price, .. } => Invoice { subtotal: format_price(price.0, price.1, &price.2), tax: format_price(0, price.1, &price.2), total: format_price(price.0, price.1, &price.2) },
        Shown::Orbs(o) => {
            let v = phoenix_i18n::t!("shop.orbs_amount", n = o).to_string();
            Invoice { subtotal: v.clone(), tax: phoenix_i18n::t!("shop.orbs_amount", n = 0).to_string(), total: v }
        }
    })
}

pub fn charge(l: &LookSku, premium: bool, balance: Option<u64>) -> Option<(i64, String)> {
    let k = card_of_look(l)?;
    match shown_price(&k, premium, balance)? {
        Shown::Fiat { price, .. } => Some((price.0, price.2)),
        Shown::Orbs(o) => Some((o as i64, ORB_CURRENCY.to_owned())),
    }
}

pub fn label(l: &LookSku, premium: bool, balance: Option<u64>) -> Option<String> {
    let k = card_of_look(l)?;
    Some(match shown_price(&k, premium, balance)? {
        Shown::Fiat { price, .. } => format_price(price.0, price.1, &price.2),
        Shown::Orbs(o) => phoenix_i18n::t!("shop.orbs_amount", n = o).to_string(),
    })
}

pub fn can_confirm(s: &State) -> bool {
    !s.gift || s.recipient.is_some()
}

pub fn can_advance(s: &State) -> bool {
    match s.step {
        Step::Gift => s.recipient.is_some(),
        Step::Review => can_confirm(s),
    }
}
