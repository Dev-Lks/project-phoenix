pub use phoenix_modals_ui::member::*;

pub fn open_call(channel: crate::model::Id, user: crate::model::Id) {
    super::simple((channel, user), |a, (c, u), cx| call_card(a, *c, *u, cx)).open(None);
}
