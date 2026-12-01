use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
};

use gpui::SharedString;
use phoenix_api::rest::collectibles::LookSku;
use phoenix_backend::types::collectibles::Kind;

pub use crate::model::kind;

pub const BUTTON_EXPERIMENT: &str = "2026-11-shop-this-look-full-profile-button";
pub const PLACEHOLDER_AVATAR: &str = "https://cdn.discordapp.com/embed/avatars/0.png";

thread_local! {
    pub static LOOKS: RefCell<HashMap<Vec<u64>, Option<Vec<LookSku>>>> = RefCell::new(HashMap::new());
    pub static BUTTON_EXP: Cell<Option<bool>> = const { Cell::new(None) };
    pub static EXP_FETCHING: Cell<bool> = const { Cell::new(false) };
}

#[derive(Clone, Debug, PartialEq)]
pub enum Look {
    Hidden,
    Loading(usize),
    Ready(Vec<LookSku>),
}

pub fn state(skus: &[u64]) -> Look {
    if skus.is_empty() {
        return Look::Hidden;
    }
    match LOOKS.with(|l| l.borrow().get(skus).cloned()) {
        Some(Some(v)) => Look::Ready(v),
        _ => Look::Loading(skus.len()),
    }
}

pub fn set_loaded(skus: Vec<u64>, items: Vec<LookSku>) {
    LOOKS.with(|l| l.borrow_mut().insert(skus, Some(items)));
}

pub fn renderable(look: &Look) -> bool {
    match look {
        Look::Hidden => false,
        Look::Loading(_) => true,
        Look::Ready(v) => !v.is_empty(),
    }
}

pub fn set_button_experiment(list: &[(u32, i64)]) {
    BUTTON_EXP.with(|e| e.set(Some(phoenix_api::rest::experiments::bucket(list, BUTTON_EXPERIMENT) == 1)));
}

pub fn button_experiment_cached() -> bool {
    BUTTON_EXP.with(Cell::get).unwrap_or(false)
}

pub fn type_label(k: u64) -> Option<SharedString> {
    Some(match kind(k)? {
        Kind::Decoration => phoenix_i18n::t!("shop_look.decoration"),
        Kind::Effect => phoenix_i18n::t!("shop_look.effect"),
        Kind::Nameplate => phoenix_i18n::t!("shop_look.nameplate"),
        Kind::Frame => phoenix_i18n::t!("shop_look.frame"),
    })
}

pub fn button_shown(experiment: bool, look: &Look) -> bool {
    experiment && renderable(look)
}
