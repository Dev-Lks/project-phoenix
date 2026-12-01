
use crate::ui::tooltip::Tipped as _;
use gpui::{
    AnyElement, App, Context, Entity, IntoElement, ParentElement, SharedString, Styled,
    div, prelude::*,
};

use crate::{
    app::{PhoenixApp, SidebarRow},
    assets::Icon,
    model::{ChannelKind, Id},
    theme::{Palette, c, generated::idx, m, z},
};
pub use phoenix_nav_ui::channel_list::*;
pub use phoenix_nav_ui::sidebar_view::{panels, sync_prompt};
pub use phoenix_nav_ui::sidebar_list::{build_rows, render, thread_unread, voice_sort_key, voice_user_name};


pub use phoenix_nav_ui::channel_row_parts::{channel_row_parts, is_rules_channel};

impl phoenix_nav_ui::channel_row_parts::ChannelRowHost for PhoenixApp {
    fn typing_cutout(&self, content: AnyElement, size: f32) -> AnyElement {
        crate::ui::typing_cutout(content, size, crate::model::Presence::Online).into_any_element()
    }

    fn group_dm_lead(&self, id: Id, size: f32, ring: gpui::Hsla, typing: bool) -> AnyElement {
        if typing {
            crate::ui::typing_cutout(crate::ui::group_dm::group_avatar(self, id, size, ring), size, crate::model::Presence::Online).into_any_element()
        } else {
            crate::ui::group_dm::group_avatar_with_status(self, id, size, ring)
        }
    }

    fn dm_lead(&self, id: Id, u: Option<&crate::model::User>, p: crate::model::Presence, selected: bool, typing: bool) -> AnyElement {
        let g = SharedString::from(format!("chrow{}", id.0));
        let deco = crate::ui::avatar_deco::source(u, None);
        if typing {
            return crate::ui::avatar_typing(u, 32., p, deco).into_any_element();
        }
        crate::ui::avatar_with_status_deco(
            u,
            32.,
            p,
            c(Palette::BG_TERTIARY),
            move |d| {
                if selected {
                    d.bg(t(idx::INTERACTIVE_BACKGROUND_SELECTED))
                } else {
                    d.group_hover(g, |s| s.bg(t(idx::INTERACTIVE_BACKGROUND_HOVER)))
                }
            },
            deco,
        )
        .into_any_element()
    }

    fn row_nickname(&self, ch: &crate::model::Channel) -> Option<SharedString> {
        crate::ui::dm_profile_panel::friend_nickname(self, ch).or_else(|| crate::ui::favorites::nickname(self, ch.id))
    }

    fn dm_sub(&self, user: Id, selected: bool) -> Option<AnyElement> {
        crate::ui::members::dm_sub_text(self, user, selected).map(|s| s.into_any_element())
    }

    fn wave_button(&self, entity: &Entity<Self>, id: Id) -> Option<AnyElement> {
        crate::ui::wave::row_visible(self, id).map(|name| crate::ui::wave::row_button(entity, id, name).into_any_element())
    }

    fn close_dm(&mut self, id: Id, cx: &mut Context<Self>) {
        PhoenixApp::close_dm(self, id, cx);
    }

    fn channel_a11y(&self, ch: &crate::model::Channel, is_dm: bool, is_group: bool, unread: bool, name: &str) -> SharedString {
        let id = ch.id;
        let extra = self.nav.extras.get(&id);
        let info = crate::ui::a11y::ChannelInfo {
            unread,
            mentions: ch.mentions,
            locked: extra.is_some_and(|e| e.locked),
            nsfw: extra.is_some_and(|e| e.nsfw),
            voice_users: if is_dm { Vec::new() } else { ch.voice_users.iter().map(|u| voice_user_name(self, *u)).collect() },
            members: extra.map(|e| e.recipients as u32 + 1).unwrap_or(1),
            user_limit: (ch.kind == ChannelKind::Voice).then(|| self.backend.channel_user_limit(id)).flatten(),
            call_secs: (matches!(ch.kind, ChannelKind::Voice | ChannelKind::Stage) && !ch.voice_users.is_empty())
                .then(|| crate::voice::start_time::get(id.0))
                .flatten()
                .map(|st| crate::voice::start_time::now_s() - st),
            activities: if ch.kind == ChannelKind::Voice {
                crate::ui::call_activity::channel_activities(self, id).iter().filter_map(|(a, _)| crate::ui::call_activity::info(*a).name).collect()
            } else {
                Vec::new()
            },
        };
        crate::ui::a11y::channel(crate::ui::a11y::Kind::of(ch.kind, is_dm, is_group), name, &info)
    }

    fn dm_name(&self, id: Id, name: SharedString, dm_user: Option<&crate::model::User>, selected: bool) -> AnyElement {
        let hovered = crate::ui::avatar_deco::hovered(crate::ui::avatar_deco::hover_key(4, id.0));
        let effect = selected || hovered;
        let motion = if hovered {
            crate::fonts::Motion::Loop
        } else if selected {
            crate::fonts::Motion::Once
        } else {
            crate::fonts::Motion::Still
        };
        crate::fonts::styled_name(div().min_w_0().text_ellipsis(), dm_user, false)
            .child(crate::fonts::role_name_text_moving(name, dm_user, 16., false, None, effect, motion))
            .into_any_element()
    }

    fn system_tag(&self) -> AnyElement {
        crate::ui::chat::bot_tag_label(true, crate::t!("sys.official")).mt_0().into_any_element()
    }

    fn server_tag(&self, tag: &(SharedString, Option<SharedString>)) -> gpui::Div {
        crate::ui::members::server_tag(tag)
    }

    fn deco_guard(&self, id: Id) -> AnyElement {
        crate::ui::avatar_deco::guard(crate::ui::avatar_deco::hover_key(4, id.0))
    }

    fn voice_status(&self, entity: &Entity<Self>, id: Id, status: &str) -> AnyElement {
        crate::ui::emoji_text::voice_status(self, entity, id, status, 12.).into_any_element()
    }
}

pub fn self_audio_controls(app: &PhoenixApp, cx: &mut Context<PhoenixApp>) -> impl IntoElement {
    use crate::ui::voice_panel::{Audio, audio_button, panel_button, panel_glyph};
    let muted = app.vc.mic_muted || app.vc.deafened;
    div()
        .flex()
        .flex_none()
        .gap(z(8.))
        .child(audio_button(
            Audio::Mic,
            if muted { Icon::MicOff } else { Icon::Mic },
            muted,
            if muted { crate::t!("voice.unmute") } else { crate::t!("voice.mute") },
            |a, cx| {
                a.vc.mic_muted = !a.vc.mic_muted;
                crate::voice::sync_self_state(a);
                cx.notify();
            },
            cx,
        ))
        .child(audio_button(
            Audio::Deafen,
            if app.vc.deafened { Icon::HeadphonesOff } else { Icon::Headphones },
            app.vc.deafened,
            if app.vc.deafened { crate::t!("voice.undeafen") } else { crate::t!("voice.deafen") },
            |a, cx| {
                a.vc.deafened = !a.vc.deafened;
                crate::voice::sync_self_state(a);
                cx.notify();
            },
            cx,
        ))
        .child(
            panel_button(
                "settings",
                crate::ui::voice_panel::lottie_glyph(
                    crate::ui::voice_panel::panel_key("settings", false),
                    crate::icons::lottie_icons::Lottie::Settings,
                    false,
                    false,
                    || panel_glyph(Icon::Gear, false),
                ),
                false,
            )
                .tip(crate::t!("settings.user_settings"))
                .map(|d| crate::ui::a11y::named(d, gpui::Role::Button, || crate::t!("a11y.user_settings")))
                .on_click(cx.listener(|a, _, _, cx| crate::ui::settings::open(a, cx))),
        )
}

impl phoenix_nav_ui::sidebar_view::SidebarHost for PhoenixApp {
    fn favorites_view(&self) -> bool {
        self.side.favorites_view
    }

    fn open_favorites_add(pos: gpui::Point<gpui::Pixels>, window: &mut gpui::Window) {
        crate::ui::nav_menus::open(crate::ui::nav_menus::Target::FavoritesAdd, pos, window)
    }

    fn open_boost_bar_menu(guild: Id, pos: gpui::Point<gpui::Pixels>, window: &mut gpui::Window) {
        crate::ui::extra_menus::open(crate::ui::extra_menus::Target::BoostBar(guild), pos, window)
    }

    fn open_boost_layer(guild: Id) {
        crate::ui::boost_layer::open(guild)
    }

    fn guild_permissions(&self, guild: Id) -> u64 {
        self.backend.guild_permissions(guild)
    }

    fn channel_permissions(&self, channel: Id) -> Option<u64> {
        self.backend.channel_permissions(channel)
    }

    fn overwrites_match(&self, a: Id, b: Id) -> Option<bool> {
        self.backend.overwrites_match(a, b)
    }

    fn guild_channel_ids(&self, guild: Id) -> Vec<Id> {
        self.guild_channels.get(&guild).cloned().unwrap_or_default()
    }

    fn favorites_guild() -> Id {
        crate::ui::favorites::GUILD
    }

    fn batch_channel_update(&mut self, guild: Id, body: serde_json::Value, cx: &mut Context<Self>) {
        self.blocked_write(crate::actions::guard::GuardedWrite::batch_channel_update(guild.0, body), cx);
    }

    fn guild_boosts(&self, guild: Id) -> Option<(u32, bool)> {
        self.backend.guild_boosts(guild)
    }

    fn is_admin(&self, guild: Id) -> bool {
        crate::actions::has(self, Some(guild), crate::actions::ADMINISTRATOR)
    }

    fn has_guide(features: &[String]) -> bool {
        crate::ui::guide::has_guide(features)
    }

    fn guide_open(&self, cx: &App) -> bool {
        crate::ui::guide::is_open(self, cx)
    }

    fn community_open(&self, cx: &App) -> bool {
        crate::ui::community::is_open(self, cx)
    }

    fn open_guide(&mut self, guild: Id, cx: &mut Context<Self>) {
        crate::ui::guide::open(self, guild, cx)
    }

    fn open_events(&mut self, guild: Id, cx: &mut Context<Self>) {
        crate::ui::events::open(self, guild, cx)
    }

    fn open_community(&mut self, guild: Id, cx: &mut Context<Self>) {
        crate::ui::community::open(self, guild, cx)
    }

    fn quest_probe() -> AnyElement {
        crate::ui::quest_bar::host_probe()
    }

    fn quest_bar(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        crate::ui::quest_bar::render(self, cx)
    }

    fn quest_overlay(&self, bottom: f32, inset: f32, cx: &mut Context<Self>) -> Option<AnyElement> {
        crate::ui::quest_bar::overlay(self, bottom, inset, cx)
    }

    fn voice_panel(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        self.vc.voice_channel.is_some().then(|| crate::ui::voice_panel::voice_panel(self, cx).into_any_element())
    }

    fn clips_activity(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        self.clips.active().then(|| crate::clips::activity(self, cx).into_any_element())
    }
}

impl phoenix_nav_ui::sidebar_list::SidebarListHost for PhoenixApp {
    fn lists(&self) -> &phoenix_backend::state::lists::ListsSlice {
        &self.lists
    }

    fn lists_mut(&mut self) -> &mut phoenix_backend::state::lists::ListsSlice {
        &mut self.lists
    }

    fn dm_ids(&self) -> &[Id] {
        &self.dms
    }

    fn channel_visible(&self, guild: Id, channel: Id) -> bool {
        crate::ui::view_as::visible(self, guild, channel)
    }

    fn view_as_active(guild: Id) -> bool {
        crate::ui::view_as::roles_for(guild).is_some()
    }

    fn favorites_rows(&mut self) -> Vec<SidebarRow> {
        crate::ui::favorites::rows(self)
    }

    fn apply_pins(rows: &mut Vec<SidebarRow>) {
        crate::actions::pins::apply(rows)
    }

    fn voice_names_hidden(channel: Id) -> bool {
        crate::ui::voice_row::names_hidden(channel)
    }

    fn hidden_voice_channel(&self, user: Id) -> Option<Id> {
        self.channels.values().find(|c| c.voice_users.contains(&user) && crate::ui::voice_row::names_hidden(c.id)).map(|c| c.id)
    }

    fn discovery_sidebar(cx: &mut Context<Self>) -> Option<AnyElement> {
        crate::ui::discovery::current().is_some().then(|| crate::ui::discovery::sidebar(cx))
    }

    fn ensure_home_quests(&self, cx: &mut Context<Self>) {
        crate::ui::quests_page::ensure_loaded(self, cx);
        crate::ui::quests_page::ensure_hero(self, cx);
    }

    fn open_sidebar_blank_menu(guild: Id, pos: gpui::Point<gpui::Pixels>, window: &mut gpui::Window) {
        crate::ui::nav_menus::open(crate::ui::nav_menus::Target::SidebarBlank(guild), pos, window)
    }

    fn unread_bars(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        crate::ui::channel_unread_bar::render(self, cx)
    }

    fn guild_menu_overlay(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !self.nav.guild_menu {
            return None;
        }
        if self.side.favorites_view {
            return Some(crate::ui::guild_menu::render_favorites(m::HEADER_H + 4., cx));
        }
        self.sel.guild.map(|g| crate::ui::guild_menu::render(self, g, m::HEADER_H + 4., cx))
    }

    fn stage_audience(&self, channel: Id) -> AnyElement {
        crate::ui::voice_row::stage_audience(self, channel)
    }

    fn collapsed_voice_list(&self, users: &[Id]) -> AnyElement {
        crate::ui::voice_row::collapsed_list(self, users)
    }

    fn voice_user_row(&self, entity: &Entity<Self>, user: Id) -> AnyElement {
        crate::ui::voice_panel::voice_user_row(self, entity, user)
    }
}
