use gpui::{Context, SharedString};
use phoenix_api::{models::Snowflake, rest::guild_manage::AdminCall};
use phoenix_host::AppHost;
use phoenix_model::Id;
use serde_json::Value;

pub fn sf(id: Id) -> Snowflake {
    Snowflake(id.0)
}

pub trait ModalsHost: AppHost {
    fn viewport_w_css() -> f32;
    fn admin(&mut self, call: AdminCall, cx: &mut Context<Self>, done: impl FnOnce(&mut Self, Result<Value, String>, &mut Context<Self>) + 'static);
    fn admin_toast(&mut self, call: AdminCall, ok: Option<SharedString>, cx: &mut Context<Self>);
    fn set_guild_privacy(&mut self, guild: Id, key: &'static str, restricted: bool, current: Value, cx: &mut Context<Self>);
}
