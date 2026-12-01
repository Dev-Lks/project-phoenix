use gpui::{AnyElement, Context, Pixels, Point, SharedString, Window};
use phoenix_backend::backend::Backend as _;
use phoenix_host::AppHost;
use phoenix_model::Id;

use crate::{
    nav_access::NavAccess,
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
    Channel(Id),
    Thread(Id),
}

pub trait RailHost: AppHost + NavAccess {
    fn rail_entries(&self) -> Vec<RailEntry>;
    fn guild_media(&self, guild: Id) -> MediaState;
    fn folder_media(&self, guilds: &[Id]) -> MediaState;
    fn dm_media(&self, dm: Id) -> MediaState;
    fn guild_tooltip(&self, guild: Id) -> GuildTooltipState;
    fn rail_dms(&self) -> Vec<Id>;
    fn guild_features(&self, guild: Id) -> Vec<String> {
        self.backend().guild_features(guild)
    }
    fn dm_a11y_label(&self, name: &str, mentions: u32, unread: bool) -> SharedString;
    fn home_pending(&self) -> u32 {
        self.nav_ref().pending_requests() + self.nav_ref().message_requests.len() as u32
    }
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
    fn guild_banner(&self, guild: Id) -> Option<String> {
        self.nav_ref().banners.get(&guild).cloned()
    }
    fn sidebar_scrolled(&self) -> f32;
    fn guild_menu_open(&self) -> bool {
        self.nav_ref().guild_menu
    }
    fn toggle_guild_menu(&mut self, _: &mut Context<Self>) {
        let nav = self.nav_ref_mut();
        nav.guild_menu = !nav.guild_menu;
    }
    fn open_switcher(&mut self, window: &mut Window, cx: &mut Context<Self>);
    fn open_invite_people(&mut self, guild: Id, cx: &mut Context<Self>);
    fn home_view(&self) -> phoenix_home_ui::state::HomeView {
        self.nav_ref().home
    }
    fn message_request_count(&self) -> u32 {
        self.nav_ref().message_requests.len() as u32
    }
    fn pending_friend_requests(&self) -> u32 {
        self.nav_ref().pending_requests()
    }
    fn premium_tier2(&self) -> bool {
        self.backend().premium_tier2()
    }
    fn quest_row(&self) -> crate::dm_list::QuestRow;
    fn mark_quest_hero_seen();
    fn open_home_view(&mut self, view: phoenix_home_ui::state::HomeView, cx: &mut Context<Self>);
    fn stub(&mut self, what: &str, cx: &mut Context<Self>);
    fn dm_more_open() -> bool;
    fn open_dm_more(pos: Point<Pixels>, window: &mut Window);
    fn open_group_dm_picker(&mut self, cx: &mut Context<Self>);
    fn nav_thread(&self, id: Id) -> Option<&phoenix_model::Channel> {
        self.nav_ref().find_thread(id)
    }
    fn thread_unread(&self, id: Id) -> (bool, u32);
    fn emoji_label(text: SharedString, font_px: f32) -> AnyElement;
    fn toggle_category(&mut self, id: Id, cx: &mut Context<Self>);
    fn select_thread(&mut self, id: Id, cx: &mut Context<Self>);
    fn open_create_channel(&mut self, guild: Id, parent: Option<Id>, kind: phoenix_model::ChannelKind, cx: &mut Context<Self>);
    fn channel_row_parts(&self, entity: &gpui::Entity<Self>, id: Id) -> Option<crate::channel_row::ChannelRowParts>;
    fn set_row_avatar_hover(id: Id, hovered: bool, cx: &mut gpui::App) -> bool;
    fn hover_channel(&mut self, id: Id, cx: &mut Context<Self>);
    fn preload_channel(&mut self, id: Id, cx: &mut Context<Self>);
    fn select_channel(&mut self, id: Id, cx: &mut Context<Self>);
    fn open_invite_to(&mut self, guild: Id, channel: Option<Id>, cx: &mut Context<Self>);
    fn open_channel_settings(&mut self, id: Id, cx: &mut Context<Self>);
    fn open_voice_status(&mut self, id: Id, cx: &mut Context<Self>);
    fn open_rail_menu(target: RailMenu, pos: Point<Pixels>, window: &mut Window);
}
