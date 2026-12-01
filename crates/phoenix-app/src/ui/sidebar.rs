
use crate::ui::tooltip::Tipped as _;
use gpui::{
    AnyElement, App, Context, Entity, IntoElement, ParentElement, SharedString, Styled,
    div, list, prelude::*,
};

use crate::{
    app::{PhoenixApp, SidebarRow},
    assets::Icon,
    model::{ChannelKind, Id},
    theme::{Palette, c, generated::idx, m, tok, z},
    ui::icon,
};
pub use phoenix_nav_ui::channel_list::*;
pub use phoenix_nav_ui::sidebar_view::{panels, sync_prompt};
pub use phoenix_nav_ui::sidebar_list::{build_rows, render, thread_unread, voice_sort_key, voice_user_name};


pub(crate) fn is_rules_channel(app: &PhoenixApp, ch: &crate::model::Channel) -> bool {
    app.guilds.iter().any(|guild| Some(guild.id) == ch.guild && guild.rules_channel == Some(ch.id))
}


pub fn channel_row_parts(app: &PhoenixApp, entity: &Entity<PhoenixApp>, id: Id) -> Option<phoenix_nav_ui::channel_row::ChannelRowParts> {
    let ch = app.channels.get(&id)?;
    let selected = app.sel.channel == Some(id);
    let is_dm = ch.guild.is_none();
    let connected = !is_dm && app.vc.voice_channel == Some(id);
    let extra = app.nav.extras.get(&id);
    let is_group = extra.is_some_and(|e| e.recipients > 1 || e.group_icon.is_some());
    let unread = ch.unread && !ch.muted && (is_dm || app.backend.unreads_all(id));
    let guild_dim = !is_dm && ch.muted && !selected;
    let dm_dim = is_dm && ch.muted && !selected;
    let fg = if (selected || connected) && !is_dm {
        tok(idx::TEXT_STRONG)
    } else if selected || connected || unread {
        tok(idx::INTERACTIVE_TEXT_ACTIVE)
    } else if ch.muted {
        tok(idx::TEXT_MUTED)
    } else {
        tok(idx::CHANNELS_DEFAULT)
    };
    let lead: AnyElement = if is_dm && is_group {
        let ex = extra.cloned().unwrap_or_default();
        match ex.group_icon {
            Some(crate::model::ImageRef::Url(u)) => {
                let pic = gpui::img(u).size(z(32.)).rounded_full().flex_none();
                if app.composing.typing.get(&id).is_some_and(|v| v.iter().any(|(who, _)| *who != app.me.id)) {
                    crate::ui::typing_cutout(pic, 32. * crate::theme::zoom(), crate::model::Presence::Online).into_any_element()
                } else {
                    pic.into_any_element()
                }
            }
            _ if !ex.members.is_empty() => {
                let size = 32. * crate::theme::zoom();
                let ring = if selected { t(idx::INTERACTIVE_BACKGROUND_SELECTED) } else { c(Palette::BG_TERTIARY) };
                if app.composing.typing.get(&id).is_some_and(|v| v.iter().any(|(who, _)| *who != app.me.id)) {
                    crate::ui::typing_cutout(crate::ui::group_dm::group_avatar(app, id, size, ring), size, crate::model::Presence::Online).into_any_element()
                } else {
                    crate::ui::group_dm::group_avatar_with_status(app, id, size, ring)
                }
            }
            _ => div()
                .size(z(32.))
                .flex_none()
                .rounded_full()
                .bg(c(crate::theme::DEFAULT_AVATAR[(id.0 % 5) as usize]))
                .flex()
                .items_center()
                .justify_center()
                .child(icon(Icon::Members, 18., gpui::white()))
                .into_any_element(),
        }
    } else if is_dm {
        let u = ch.voice_users.first().and_then(|u| app.users.get(u));
        let p = ch.voice_users.first().map(|u| app.presence_of(*u)).unwrap_or_default();
        let g = SharedString::from(format!("chrow{}", id.0));
        let deco = crate::ui::avatar_deco::source(u, None);
        let typing = ch.voice_users.first().is_some_and(|r| app.composing.typing.get(&id).is_some_and(|v| v.iter().any(|(who, _)| who == r)));
        if typing {
            crate::ui::avatar_typing(u, 32., p, deco).into_any_element()
        } else {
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
    } else {
        let col = t(if app.vc.voice_channel == Some(id) {
            idx::TEXT_FEEDBACK_POSITIVE
        } else if selected {
            idx::ICON_STRONG
        } else if ch.muted {
            idx::ICON_MUTED
        } else if unread {
            idx::ICON_SUBTLE
        } else {
            idx::CHANNEL_ICON
        });
        decorated_icon(
            ch.kind,
            if is_rules_channel(app, ch) {
                Some("rules-channel")
            } else if ch.kind == ChannelKind::Forum && app.backend.is_media_channel(id) {
                Some("image")
            } else {
                None
            },
            col,
            extra.is_some_and(|e| e.locked),
            extra.is_some_and(|e| e.nsfw),
            if selected { t(idx::INTERACTIVE_BACKGROUND_SELECTED) } else { c(Palette::BG_TERTIARY) },
            (!selected && !ch.muted && app.vc.voice_channel != Some(id)).then(|| SharedString::from(format!("chrow{}", id.0))),
        )
    };
    let name: SharedString = extra
        .and_then(|e| e.group_name.clone())
        .filter(|_| is_dm)
        .or_else(|| crate::ui::dm_profile_panel::friend_nickname(app, ch))
        .or_else(|| crate::ui::favorites::nickname(app, id))
        .unwrap_or_else(|| ch.name.clone());
    let members: Option<SharedString> =
        (is_dm && is_group).then(|| crate::t!("invite.members", n = extra.map(|e| e.recipients + 1).unwrap_or(1)));
    let dm_sub = (is_dm && !is_group).then(|| ch.voice_users.first().and_then(|u| crate::ui::members::dm_sub_text(app, *u, selected))).flatten();
    let dm_tag = (is_dm && !is_group)
        .then(|| ch.voice_users.first().and_then(|u| app.users.get(u)).and_then(|u| u.tag.clone()))
        .flatten();
    let dm_system = is_dm && !is_group && ch.voice_users.first().and_then(|u| app.users.get(u)).is_some_and(crate::model::User::is_system);
    let group = SharedString::from(format!("chrow{}", id.0));
    let plated = is_dm
        && !is_group
        && ch.voice_users.first().and_then(|u| app.users.get(u)).is_some_and(|u| u.nameplate.is_some());
    let wave = (is_dm && !is_group).then(|| crate::ui::wave::row_visible(app, id)).flatten();
    let close = is_dm.then(|| {
        if let Some(name) = wave {
            return div().flex().flex_none().items_center().pl(z(4.)).child(crate::ui::wave::row_button(entity, id, name));
        }
        let e = entity.clone();
        let fg = if plated { gpui::hsla(0., 0., 1., 0.9) } else { c(fg) };
        let (plate_bg, plate_hover) = if crate::theme::is_light() {
            (gpui::hsla(0., 0., 1., 0.22), gpui::hsla(0., 0., 1., 0.33))
        } else {
            (gpui::hsla(0., 0., 0., 0.22), gpui::hsla(0., 0., 0., 0.33))
        };
        div()
            .flex()
            .flex_none()
            .justify_end()
            .items_center()
            .pl(z(4.))
            .when(plated && selected, |d| d.min_w(z(32.)))
            .when(plated && !selected, |d| d.group_hover(group.clone(), |s| s.min_w(z(32.))))
            .child(
                div()
                    .id(("dm-close", id.0))
                    .hidden()
                    .group_hover(group.clone(), |s| s.flex())
                    .size(z(24.))
                    .p(z(3.))
                    .mr(z(6.))
                    .when(!plated, |d| d.opacity(0.7).hover(|s| s.opacity(1.)))
                    .tip(if is_group { crate::t!("menu.leave_group") } else { crate::t!("menu.close_dm") })
                    .on_click(move |_, _, cx| {
                        cx.stop_propagation();
                        e.update(cx, |a, cx| a.close_dm(id, cx));
                    })
                    .child(
                        div()
                            .p(z(1.))
                            .rounded_full()
                            .when(plated, |d| d.bg(plate_bg).hover(|s| s.bg(plate_hover)))
                            .child(icon(Icon::Close, 16., fg)),
                    ),
            )
    });
    let can_edit = ch.guild.is_some_and(|g| {
        crate::ui::inbox::has_perm(app.backend.guild_permissions(g), 1 << 4)
    });
    let vc_status = (ch.kind == ChannelKind::Voice).then(|| crate::voice::start_time::status(id.0)).flatten();
    let can_set_status = connected && app.backend.channel_permissions(id).is_none_or(|p| p & (1 << 48) != 0);
    let a11y_label = if crate::ui::a11y::on() {
        let info = crate::ui::a11y::ChannelInfo {
            unread,
            mentions: ch.mentions,
            locked: extra.is_some_and(|e| e.locked),
            nsfw: extra.is_some_and(|e| e.nsfw),
            voice_users: if is_dm { Vec::new() } else { ch.voice_users.iter().map(|u| voice_user_name(app, *u)).collect() },
            members: extra.map(|e| e.recipients as u32 + 1).unwrap_or(1),
            user_limit: (ch.kind == ChannelKind::Voice).then(|| app.backend.channel_user_limit(id)).flatten(),
            call_secs: (matches!(ch.kind, ChannelKind::Voice | ChannelKind::Stage) && !ch.voice_users.is_empty())
                .then(|| crate::voice::start_time::get(id.0))
                .flatten()
                .map(|st| crate::voice::start_time::now_s() - st),
            activities: if ch.kind == ChannelKind::Voice {
                crate::ui::call_activity::channel_activities(app, id).iter().filter_map(|(a, _)| crate::ui::call_activity::info(*a).name).collect()
            } else {
                Vec::new()
            },
        };
        crate::ui::a11y::channel(crate::ui::a11y::Kind::of(ch.kind, is_dm, is_group), &name, &info)
    } else {
        SharedString::default()
    };
    let dm_user = (is_dm && !is_group).then(|| ch.voice_users.first().and_then(|u| app.users.get(u))).flatten();
    let name_el = {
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
            .child(crate::fonts::role_name_text_moving(name.clone(), dm_user, 16., false, None, effect, motion))
            .into_any_element()
    };
    let nameplate = dm_user
        .and_then(|u| {
            let fade = crate::ui::nameplate::Fade::Measured {
                place: crate::ui::nameplate::Place::Channel,
                id: id.0,
                offset: 32. + 12. - 5.,
                fallback: 220.,
            };
            crate::ui::nameplate::layer_with_fade(u, dm_row_h(), crate::ui::nameplate::Place::Channel, !selected, selected, fade)
        })
        .map(|l| {
            div()
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .when(!selected, |w| w.opacity(0.).group_hover(SharedString::from(format!("chrow{}", id.0)), |s| s.opacity(1.)))
                .child(l)
                .into_any_element()
        });
    Some(phoenix_nav_ui::channel_row::ChannelRowParts {
        kind: ch.kind,
        guild: ch.guild,
        mentions: ch.mentions,
        voice_users: ch.voice_users.len() as u32,
        selected,
        is_dm,
        unread,
        guild_dim,
        dm_dim,
        fg: c(fg),
        lead,
        name: name_el,
        system_tag: dm_system.then(|| crate::ui::chat::bot_tag_label(true, crate::t!("sys.official")).mt_0().into_any_element()),
        server_tag: dm_tag.map(|t| {
            crate::ui::members::server_tag(&t)
                .ml(z(4.))
                .when(dm_dim, |d| d.opacity(0.3).group_hover(SharedString::from(format!("chrow{}", id.0)), |s| s.opacity(1.)))
                .into_any_element()
        }),
        width_probe: plated.then(|| crate::ui::nameplate::width_probe(crate::ui::nameplate::Place::Channel, id.0).into_any_element()),
        nameplate,
        deco_guard: is_dm.then(|| crate::ui::avatar_deco::guard(crate::ui::avatar_deco::hover_key(4, id.0))),
        dm_sub: dm_sub.map(|s| s.into_any_element()),
        members,
        close: close.map(|c| c.into_any_element()),
        status_text: vc_status.as_ref().map(|st| crate::ui::emoji_text::voice_status(app, entity, id, st, 12.).into_any_element()),
        has_status: vc_status.is_some(),
        can_set_status,
        can_edit,
        user_limit: (ch.kind == ChannelKind::Voice).then(|| app.backend.channel_user_limit(id)).flatten(),
        a11y_label,
    })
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

    fn nav_state(&self) -> &crate::ui::home::data::NavState {
        &self.nav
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
