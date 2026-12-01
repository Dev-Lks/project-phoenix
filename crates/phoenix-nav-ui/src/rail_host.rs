use gpui::{Context, Pixels, Point, SharedString, Window};
use phoenix_host::AppHost;
use phoenix_model::Id;

use crate::{
    rail::{GuildTooltipState, MediaState},
    rail_dnd::{RailDrop, RailNode},
};

#[derive(Clone, Debug, PartialEq)]
pub enum RailEntry {
    Guild(Id),
    Folder { id: u64, name: SharedString, color: u32, guilds: Vec<Id>, open: bool },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RailMenu {
    Guild(Id),
    Folder(u64),
    Favorites,
}

pub trait RailHost: AppHost {
    fn rail_entries(&self) -> Vec<RailEntry>;
    fn guild_media(&self, guild: Id) -> MediaState;
    fn folder_media(&self, guilds: &[Id]) -> MediaState;
    fn dm_media(&self, dm: Id) -> MediaState;
    fn guild_tooltip(&self, guild: Id) -> GuildTooltipState;
    fn rail_dms(&self) -> Vec<Id>;
    fn guild_features(&self, guild: Id) -> Vec<String>;
    fn dm_a11y_label(&self, name: &str, mentions: u32, unread: bool) -> SharedString;
    fn home_pending(&self) -> u32;
    fn home_label(&self) -> SharedString;
    fn home_click(&mut self, cx: &mut Context<Self>);
    fn favorites_enabled(&self) -> bool;
    fn favorites_badge(&self) -> (bool, u32);
    fn favorites_voice_users(&self) -> Vec<Id>;
    fn open_favorites(&mut self, cx: &mut Context<Self>);
    fn discovery_open(&self) -> bool;
    fn open_discovery(&mut self, cx: &mut Context<Self>);
    fn hover_guild(&mut self, guild: Id, cx: &mut Context<Self>);
    fn toggle_folder(&mut self, id: u64, cx: &mut Context<Self>);
    fn open_join_server(&mut self, window: &mut Window, cx: &mut Context<Self>);
    fn drop_on_rail(&mut self, src: RailNode, at: Option<RailDrop>, cx: &mut Context<Self>);
    fn guild_banner(&self, guild: Id) -> Option<String>;
    fn sidebar_scrolled(&self) -> f32;
    fn guild_menu_open(&self) -> bool;
    fn toggle_guild_menu(&mut self, cx: &mut Context<Self>);
    fn open_switcher(&mut self, window: &mut Window, cx: &mut Context<Self>);
    fn open_invite_people(&mut self, guild: Id, cx: &mut Context<Self>);
    fn open_rail_menu(target: RailMenu, pos: Point<Pixels>, window: &mut Window);
}
