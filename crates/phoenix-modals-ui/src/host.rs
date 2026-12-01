use gpui::{Context, SharedString, Window};
use phoenix_api::{models::Snowflake, rest::guild_manage::AdminCall};
use phoenix_host::AppHost;
use phoenix_model::{Id, Member, Role};
use serde_json::Value;

pub fn sf(id: Id) -> Snowflake {
    Snowflake(id.0)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    ChannelName,
    ChannelTopic,
    ForumReaction,
    TagEmoji,
    VoiceStatus,
}

pub trait ModalsHost: AppHost {
    fn roles(&self, guild: Id) -> Option<&[Role]>;
    fn members(&self, guild: Id) -> Option<&[Member]>;
    fn guild_channels(&self, guild: Id) -> Option<&[Id]>;
    fn parity_toast(&mut self, msg: impl Into<SharedString>, cx: &mut Context<Self>);
    fn confirm_delete_thread(&mut self, thread: Id, post: bool, cx: &mut Context<Self>);
    fn apply_channel_overview(&mut self, channel: Id, name: &str, topic: &str);
    fn delete_channel(&mut self, channel: Id, cx: &mut Context<Self>);
    fn security_state(&self, guild: Id) -> crate::privacy::Security;
    fn open_emoji_field(&mut self, field: Field, window: &mut Window, cx: &mut Context<Self>);
    fn viewport_w_css() -> f32;
    fn admin(&mut self, call: AdminCall, cx: &mut Context<Self>, done: impl FnOnce(&mut Self, Result<Value, String>, &mut Context<Self>) + 'static);
    fn admin_toast(&mut self, call: AdminCall, ok: Option<SharedString>, cx: &mut Context<Self>);
    fn set_guild_privacy(&mut self, guild: Id, key: &'static str, restricted: bool, current: Value, cx: &mut Context<Self>);
}
