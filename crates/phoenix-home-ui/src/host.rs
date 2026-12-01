use gpui::{AnyElement, App, Context, SharedString};
use phoenix_backend::types::presence::Activity;
use phoenix_model::{Id, User};
use phoenix_host::AppHost;

use crate::{nitro::model::Cta, state::NavState};

pub trait HomeHost: AppHost {
    fn run_nitro_cta(&mut self, cta: Cta, cx: &mut Context<Self>);
    fn ensure_wishlist(&self, cx: &mut Context<Self>);
    fn toggle_nitro_wish(&mut self, cx: &mut Context<Self>);
    fn nitro_wish_state() -> (bool, bool);
    fn ensure_quests(&self, cx: &mut Context<Self>);
    fn quest_premium_multiplier() -> Option<f64>;
    fn gifv(key: SharedString, src: SharedString, plays: bool, cx: &App) -> AnyElement;
}

pub trait FriendsHost: AppHost {
    fn home_nav(&self) -> &NavState;
    fn known_user(&self, id: Id) -> Option<&User>;
    fn all_activities(&self) -> Box<dyn Iterator<Item = (Id, &[Activity])> + '_>;
    fn voice_channel_of(&self, user: Id) -> Option<Id>;
    fn open_dm_with(&mut self, user: Id, cx: &mut Context<Self>);
    fn select_guild(&mut self, guild: Option<Id>, cx: &mut Context<Self>);
    fn select_channel(&mut self, channel: Id, cx: &mut Context<Self>);
    fn stream_key_in(&self, owner: Id) -> Option<String>;
    fn fetch_stream_preview(&self, key: String, cx: &mut App);
    fn stream_preview_allowed(&self, key: &str) -> bool;
    fn watch_stream_from_sidebar(&mut self, key: String, cx: &mut Context<Self>);
    fn stream_preview_url(key: &str) -> Option<SharedString>;
    fn stream_preview_loading(key: &str) -> bool;
    fn watching_stream(key: &str) -> bool;
    fn stream_empty_preview(light: bool) -> &'static str;
    fn active_now_width() -> f32;
    fn deco_source(user: Option<&User>) -> Option<SharedString>;
    fn now() -> i64;
    fn since_short(start_ms: i64, now_s: i64) -> String;
    fn elapsed(start_ms: i64, now_s: i64) -> String;
    fn connection_icon(kind: &str) -> Option<(String, bool)>;
    fn mana_button(id: impl Into<gpui::ElementId>, label: impl Into<SharedString>, primary: bool, md: bool) -> gpui::Stateful<gpui::Div>;
}
