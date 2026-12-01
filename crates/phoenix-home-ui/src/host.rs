use gpui::{AnyElement, App, Context, Entity, Pixels, Point, SharedString, Window};
use gpui_component::input::InputState;
use phoenix_backend::{backend::BackendError, types::home::{NavReply, NavRequest, RelAction}};
use phoenix_backend::types::presence::Activity;
use phoenix_model::{ChannelKind, Id, User};
use phoenix_ui_kit::icon::Icon;
use phoenix_host::AppHost;

use crate::{nitro::model::Cta, state::{NavState, Overlay}};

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
    fn home_nav_mut(&mut self) -> &mut NavState;
    fn nav_request(
        &mut self,
        req: NavRequest,
        cx: &mut Context<Self>,
        done: impl FnOnce(&mut Self, Result<NavReply, BackendError>, &mut Context<Self>) + 'static,
    );
    fn relationship_action(&mut self, user: Id, action: RelAction, cx: &mut Context<Self>);
    fn accept_friend_request(&mut self, user: Id, cx: &mut Context<Self>);
    fn open_profile_modal(&mut self, user: Id, cx: &mut Context<Self>);
    fn confirm_clear_pending(&mut self, count: usize, cx: &mut Context<Self>);
    fn open_spam_requests(&mut self, cx: &mut Context<Self>);
    fn open_group_dm_picker(&mut self, cx: &mut Context<Self>);
    fn ensure_dm_profile(&self, user: Id, cx: &mut Context<Self>);
    fn show_overlay(&mut self, overlay: Overlay, cx: &mut Context<Self>);
    fn close_overlay(&mut self, cx: &mut Context<Self>);
    fn markdown(&self, text: &str) -> AnyElement;
    fn keep_placeholder(input: &Entity<InputState>, key: &str, window: &mut Window, cx: &mut App);
    fn open_notice_dialog(title: SharedString, body: SharedString, ok: SharedString);
    fn open_friend_row_menu(user: Id, at: Point<Pixels>, window: &mut Window);
    fn open_user_menu(user: Id, at: Point<Pixels>, window: &mut Window);
    fn open_discovery_servers();
    fn server_tag(tag: &(SharedString, Option<SharedString>)) -> gpui::Div;
    fn activity_icon(a: &Activity) -> Option<&'static str>;
    fn activity_text(a: &Activity) -> Option<SharedString>;
    fn status_emoji(token: &str, size: f32) -> gpui::Div;
    fn channel_icon(kind: ChannelKind) -> Icon;
    fn emoji_label(text: SharedString, font_px: f32) -> AnyElement;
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

pub trait DiscoveryHost: AppHost {
    fn select_guild_from_discovery(&mut self, guild: Option<phoenix_model::Id>, cx: &mut Context<Self>);
    fn open_discovery_popout(&mut self, guild: phoenix_model::Id, click: gpui::Point<gpui::Pixels>, window: &mut gpui::Window, cx: &mut Context<Self>);
    fn mark_lurking(guild: phoenix_model::Id);
    fn app_profile_current() -> Option<u64>;
    fn open_app_profile(id: u64);
    fn app_profile_page(&self, id: u64, window: &mut gpui::Window, cx: &mut Context<Self>) -> AnyElement;
    fn keep_placeholder(input: &gpui::Entity<gpui_component::input::InputState>, key: &str, window: &mut gpui::Window, cx: &mut App);
    fn sidebar_width() -> f32;
}
