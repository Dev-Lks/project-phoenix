use std::time::Instant;

use crate::automation::Tag as _;
use gpui::{AnyElement, App, Context, ElementId, Entity, FontWeight, IntoElement, ParentElement, SharedString, Styled, div, prelude::*, svg};

use crate::{
    app::PhoenixApp,
    assets::Icon,
    model::{Guild, Id, ImageRef},
    theme::{Palette, c, generated::idx, m, tok, z},
    ui::{
        blob_mask::masked,
        icon,
        rail_dnd::{self, RailDrop, RailNode},
    },
};

pub use phoenix_nav_ui::rail::*;

enum RailItem<'a> {
    Guild(&'a Guild),
    Folder { id: u64, name: SharedString, color: u32, guilds: Vec<&'a Guild>, open: bool },
}

fn rail(app: &PhoenixApp) -> Vec<RailItem<'_>> {
    let by_id = |g: Id| app.guilds.iter().find(|x| x.id == g);
    let in_folders: std::collections::HashSet<Id> =
        app.nav.folders.iter().flat_map(|f| f.guilds.iter().copied()).collect();
    let mut out: Vec<RailItem> =
        app.guilds.iter().filter(|g| !in_folders.contains(&g.id)).map(RailItem::Guild).collect();
    for f in &app.nav.folders {
        let guilds: Vec<&Guild> = f.guilds.iter().filter_map(|g| by_id(*g)).collect();
        match f.id {
            Some(id) if !guilds.is_empty() => {
                let name = f.name.clone().unwrap_or_else(|| {
                    guilds.iter().map(|g| g.name.as_ref()).collect::<Vec<_>>().join(", ").into()
                });
                out.push(RailItem::Folder {
                    id,
                    name,
                    color: f.color.filter(|c| *c != 0).unwrap_or(FOLDER_DEFAULT),
                    open: app.nav.expanded_folders.contains(&id),
                    guilds,
                });
            }
            _ => out.extend(guilds.into_iter().map(RailItem::Guild)),
        }
    }
    out
}

pub fn flat_guild_order(app: &PhoenixApp) -> Vec<Id> {
    rail(app)
        .into_iter()
        .flat_map(|item| match item {
            RailItem::Guild(g) => vec![g.id],
            RailItem::Folder { guilds, .. } => guilds.iter().map(|g| g.id).collect(),
        })
        .collect()
}

pub fn render(app: &PhoenixApp, cx: &mut Context<PhoenixApp>) -> impl IntoElement {
    if !cx.has_active_drag() {
        rail_dnd::set_over(None);
        rail_dnd::set_dragging(None);
    }
    let entity = cx.entity();
    let scroll = RAIL_SCROLL.with(|h| h.clone());
    let mut col = crate::ui::a11y::role(div().id("guild-rail").tag(|| "guilds".into()), gpui::Role::Tree)
        .size_full()
        .overflow_y_scroll()
        .track_scroll(&scroll)
        .pt(z(PAD_TOP))
        .pb(z(pad_bottom()))
        .flex()
        .flex_col()
        .gap(z(gap()))
        .child(home(app, &entity));
    let fav = favorites(app, &entity);
    let fav_n = usize::from(fav.is_some());
    col = col.children(fav);
    let dms = unread_dm_items(app, &entity);
    let dm_n = dms.len();
    let base = 2 + fav_n + dm_n;
    col = col.children(dms).child(separator());
    let mut slots: Vec<Option<Jump>> = vec![None; 1 + dm_n];
    let cull = !cx.has_active_drag() && !crate::ui::a11y::on();
    let window_y = rail_window(&scroll);
    for (i, item) in rail(app).into_iter().enumerate() {
        let ix = base + i;
        match &item {
            RailItem::Guild(g) => slots.push((g.mentions > 0).then_some(Jump { ix, y: 0., h: ICON })),
            RailItem::Folder { guilds, open: false, .. } => {
                slots.push(guilds.iter().any(|g| g.mentions > 0).then_some(Jump { ix, y: 0., h: FOLDER }))
            }
            RailItem::Folder { guilds, open: true, .. } => {
                slots.push(None);
                for (k, g) in guilds.iter().enumerate() {
                    let y = FOLDER + gap() - FOLDER_PAD + k as f32 * (ICON + gap());
                    slots.push((g.mentions > 0).then_some(Jump { ix, y, h: ICON }));
                }
            }
        }
        if cull {
            let h = match &item {
                RailItem::Guild(_) => Some(ICON),
                RailItem::Folder { open: false, .. } => Some(FOLDER),
                RailItem::Folder { open: true, .. } => None,
            };
            if let Some(h) = h.filter(|_| offscreen(&scroll, ix, window_y)) {
                col = col.child(div().w_full().h(z(h)).flex_none());
                continue;
            }
        }
        col = match item {
            RailItem::Guild(g) => col.child(guild(app, &entity, g, None, false)),
            RailItem::Folder { id, name, color, guilds, open } => {
                col.child(folder(app, &entity, id, name, color, &guilds, open))
            }
        };
    }
    let e = entity.clone();
    col = col
        .child(separator())
        .child(
            action(&entity, "add-server", Icon::PlusCircle, crate::t!("rail.add_server"))
                .on_click(move |_, w, cx| e.update(cx, |a, cx| a.open_join_server(w, cx))),
        )
        .child({
            let e = entity.clone();
            action(&entity, "discover", Icon::Compass, crate::t!("rail.discover"))
                .on_click(move |_, _, cx| {
                    e.update(cx, |_, cx| {
                        crate::ui::discovery::open(crate::ui::discovery::Tab::Servers);
                        cx.notify();
                    })
                })
        });
    slots.extend([None; TRAILING_SLOTS]);
    let (top_bar, bottom_bar) = unread_bars(&scroll, &slots, cx);
    crate::ui::a11y::named(div().id("servers-nav"), gpui::Role::Navigation, || crate::t!("a11y.servers_sidebar"))
        .w(z(m::server_bar_w()))
        .flex_none()
        .h_full()
        .relative()
        .bg(c(Palette::BG_TERTIARY))
        .group(crate::ui::chat::scrollbar::THIN_FADE_GROUP)
        .child(col)
        .children(crate::ui::chat::scrollbar::thin_fade_scrollbar_div(&scroll))
        .children(top_bar)
        .children(bottom_bar)
}


fn track_hover(el: gpui::Stateful<gpui::Div>, key: u64, entity: &Entity<PhoenixApp>) -> gpui::Stateful<gpui::Div> {
    let e = entity.clone();
    el.on_hover(move |over, _, cx| {
        let changed = HOVERED.with(|h| {
            let next = if *over { Some(key) } else if h.get() == Some(key) { None } else { h.get() };
            let changed = next != h.get();
            h.set(next);
            changed
        });
        if changed {
            e.update(cx, |a, cx| {
                if *over {
                    crate::history_ui::hover_guild(a, Id(key), cx);
                }
                cx.notify()
            });
        }
    })
}


fn collect_guild_tooltip(app: &PhoenixApp, g: &Guild) -> GuildTooltipState {
    let prefs = app.backend.notify_prefs();
    let guild_muted = prefs.as_ref().is_some_and(|p| p.is_guild_muted(Some(g.id.0)));
    let Some(chans) = app.guild_channels.get(&g.id) else {
        return GuildTooltipState { muted: guild_muted, ..Default::default() };
    };
    let connected = app.vc.voice_channel.is_some_and(|v| chans.contains(&v));
    let flags = crate::ui::voice_panel::flags;
    let me = app.me.id;
    let self_stream = connected && (crate::ui::go_live::live(app) || flags(me).stream);
    let mut participants = Vec::new();
    for ch in chans.iter().filter_map(|c| app.channels.get(c)) {
        if ch.voice_users.is_empty() {
            continue;
        }
        let eligible = ch.kind != crate::model::ChannelKind::Stage && g.afk_channel != Some(ch.id);
        let channel_muted = prefs.as_ref().is_some_and(|p| p.is_channel_muted(Some(g.id.0), ch.id.0));
        for &u in &ch.voice_users {
            let hidden_user = app.nav.is_blocked(u) || app.nav.is_ignored(u);
            let streaming = flags(u).stream || (u == me && self_stream);
            participants.push(TooltipParticipant { user: u, eligible, channel_muted, hidden_user, streaming });
        }
    }
    let live = crate::guild_live::get(g.id.0);
    let mut activity_users = Vec::new();
    for a in live.activities.values() {
        for &u in &a.users {
            if !hidden(app, u) {
                activity_users.push(Id(u));
            }
        }
    }
    guild_tooltip_state(guild_muted, &participants, &activity_users)
}

fn activity_row(app: &PhoenixApp, icon_name: &'static str, users: &[Id]) -> Option<gpui::Div> {
    if users.is_empty() {
        return None;
    }
    let (shown, more) = tooltip_avatar_slice(users.len());
    let tok = |i| c(crate::theme::tok(i));
    use crate::theme::generated::idx;
    Some(
        div()
            .mt(z(8.))
            .flex()
            .items_center()
            .child(svg().path(crate::icons::path(icon_name)).size(z(20.)).mr(z(8.)).flex_none().text_color(tok(idx::INTERACTIVE_TEXT_DEFAULT)))
            .children(users.iter().take(shown).enumerate().map(|(k, u)| {
                let last = k + 1 == shown && more == 0;
                div().flex_none().size(z(24.)).when(!last, |d| d.mr(z(-6.))).child(crate::ui::avatar(app.users.get(u), 24.))
            }))
            .when(more > 0, |d| {
                d.child(
                    div()
                        .flex_none()
                        .h(z(24.))
                        .min_w(z(24.))
                        .px(z(8.))
                        .rounded(z(12.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .bg(tok(idx::BACKGROUND_BASE_LOWEST))
                        .text_color(tok(idx::TEXT_DEFAULT))
                        .text_size(z(12.))
                        .line_height(z(12.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(format!("+{more}")),
                )
            }),
    )
}

fn voice_row(app: &PhoenixApp, users: &[Id]) -> Option<gpui::Div> {
    activity_row(app, "speaker", users)
}

fn guild_tooltip_extra(app: &PhoenixApp, g: &Guild) -> Option<gpui::Div> {
    let state = collect_guild_tooltip(app, g);
    if state.is_empty() {
        return None;
    }
    let after_rows = !state.voice.is_empty() || !state.stream.is_empty();
    Some(
        div()
            .flex()
            .flex_col()
            .children(activity_row(app, "speaker", &state.voice))
            .children(activity_row(app, "voice/screen", &state.stream))
            .children(activity_row(app, "apps", &state.activity))
            .when(state.muted, |d| {
                d.child(
                    div()
                        .when(after_rows, |d| d.mt(z(8.)))
                        .text_size(z(12.))
                        .line_height(z(16.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(c(tok(idx::TEXT_MUTED)))
                        .child(crate::t!("rail.muted")),
                )
            }),
    )
}

fn guild_tooltip_name(app: &PhoenixApp, g: &Guild) -> AnyElement {
    let mut features = app.backend.guild_features(g.id);
    if g.discoverable {
        features.push("DISCOVERABLE".into());
    }
    let kind = crate::ui::guild_badge::kind(&features);
    let badge = match kind {
        crate::ui::guild_badge::Kind::Staff => None,
        _ => crate::ui::guild_badge::element(kind, crate::ui::guild_badge::premium(g.boosts, g.boost_tier), 18.),
    };
    div()
        .flex()
        .items_start()
        .children(badge.map(|b| div().flex_none().mt(z(2.)).mr(z(8.)).child(b)))
        .child(div().min_w_0().line_clamp(2).text_ellipsis().child(g.name.clone()))
        .into_any_element()
}


pub fn guild_media(app: &PhoenixApp, g: &Guild) -> MediaState {
    let Some(chans) = app.guild_channels.get(&g.id) else { return MediaState::default() };
    let flags = crate::ui::voice_panel::flags;
    if let Some(v) = app.vc.voice_channel.filter(|v| chans.contains(v)) {
        let users = app.channels.get(&v).map(|c| c.voice_users.as_slice()).unwrap_or_default();
        let me = app.me.id;
        let here = Here {
            channel_has_video: users.iter().any(|u| flags(*u).video),
            self_stream: crate::ui::go_live::live(app) || flags(me).stream,
        };
        let stage = app.channels.get(&v).is_some_and(|c| c.kind == crate::model::ChannelKind::Stage);
        let live = crate::guild_live::get(g.id.0);
        return media_state(Some(here), false, &[])
            .with_live(&live, false, Some((v.0, stage)), |_| true)
            .with_activities(&live, false, |u| hidden(app, u), |_| true);
    }
    let live = crate::guild_live::get(g.id.0);
    let quiet = live.stages.is_empty() && live.events.is_empty() && live.activities.is_empty();
    if quiet && chans.iter().filter_map(|c| app.channels.get(c)).all(|ch| ch.voice_users.is_empty()) {
        return MediaState::default();
    }
    let prefs = app.backend.notify_prefs();
    let guild_muted = prefs.as_ref().is_some_and(|p| p.is_guild_muted(Some(g.id.0)));
    let mut presences = Vec::new();
    for ch in chans.iter().filter_map(|c| app.channels.get(c)) {
        if ch.voice_users.is_empty() {
            continue;
        }
        let eligible = ch.kind != crate::model::ChannelKind::Stage && g.afk_channel != Some(ch.id);
        let channel_muted = prefs.as_ref().is_some_and(|p| p.is_channel_muted(Some(g.id.0), ch.id.0));
        for &u in &ch.voice_users {
            let hidden_user = app.nav.is_blocked(u) || app.nav.is_ignored(u);
            presences.push(Presence { eligible, channel_muted, hidden_user, flags: flags(u) });
        }
    }
    let visible = |c: u64| chans.contains(&crate::model::Id(c));
    media_state(None, guild_muted, &presences)
        .with_live(&live, guild_muted, None, visible)
        .with_activities(&live, guild_muted, |u| hidden(app, u), |c| activity_channel(app, crate::model::Id(c)))
}

fn hidden(app: &PhoenixApp, u: u64) -> bool {
    app.nav.is_blocked(crate::model::Id(u)) || app.nav.is_ignored(crate::model::Id(u))
}

const USE_EMBEDDED_ACTIVITIES: u64 = 1 << 39;

fn activity_channel(app: &PhoenixApp, id: crate::model::Id) -> bool {
    use crate::model::ChannelKind;
    let Some(ch) = app.channels.get(&id) else { return false };
    let top_level = ch.parent.and_then(|p| app.channels.get(&p)).is_none_or(|p| p.kind == ChannelKind::Category);
    let vocal = matches!(ch.kind, ChannelKind::Voice | ChannelKind::Stage);
    let launchable = top_level
        && matches!(ch.kind, ChannelKind::Text | ChannelKind::Voice)
        && app.backend.channel_permissions(id).is_none_or(|p| p & USE_EMBEDDED_ACTIVITIES != 0);
    vocal || launchable || !top_level
}

pub fn folder_media(app: &PhoenixApp, guilds: &[&Guild]) -> MediaState {
    guilds
        .iter()
        .map(|g| guild_media(app, g))
        .find(|s| s.connected)
        .map(|s| MediaState { audio: !s.video, live_stage: false, active_event: false, activity: false, ..s })
        .unwrap_or_default()
}


fn row(id: impl Into<ElementId>, key: u64, entity: &Entity<PhoenixApp>) -> gpui::Stateful<gpui::Div> {
    let row = track_hover(
        div().id(id).w_full().h(z(ICON)).flex_none().flex().justify_center().relative().cursor_pointer(),
        key,
        entity,
    );
    crate::ui::focus_ring::ring_inset(row, crate::ui::states::key(("rail-row", key)), ICON_RADIUS, (m::SERVER_BAR_W - ICON) / 2., 0.)
}

pub fn dm_media(app: &PhoenixApp, id: Id) -> MediaState {
    let here = app.vc.voice_channel == Some(id);
    let tracked = here || app.sel.channel == Some(id);
    let users: Vec<crate::model::VoiceFlags> =
        app.parity.call_users.get(&id).into_iter().flatten().map(|u| crate::ui::voice_panel::flags(*u)).collect();
    dm_media_state(here, tracked, here && crate::ui::go_live::live(app), &users)
}

fn unread_dm_items(app: &PhoenixApp, entity: &Entity<PhoenixApp>) -> Vec<AnyElement> {
    let call_dm = app.vc.voice_channel.filter(|v| app.channels.get(v).is_some_and(|c| c.guild.is_none()));
    let requests = |d: Id| app.nav.message_requests.contains(&d) || app.nav.spam_requests.contains(&d);
    let prefs = app.backend.notify_prefs();
    let favorite = |d: Id| prefs.as_ref().is_some_and(|p| p.is_messages_favorite(d.0));
    rail_dm_ids(&app.dms, |d| app.channels.get(&d).map(|c| c.mentions), requests, favorite, call_dm)
        .into_iter()
        .filter_map(|d| app.channels.get(&d))
        .map(|ch| {
            let id = ch.id;
            let key = id.0;
            let hover = hovered(key);
            let u = ch.voice_users.first().and_then(|u| app.users.get(u));
            let name = u.map(|u| u.display_name.clone()).unwrap_or_else(|| ch.name.clone());
            let e = entity.clone();
            crate::ui::a11y::named(row(("rail-dm", id.0), key, entity).tag(move || format!("guildsnav___{}", id.0)), gpui::Role::TreeItem, || {
                crate::ui::a11y::channel(crate::ui::a11y::Kind::Dm, &name, &crate::ui::a11y::ChannelInfo { mentions: ch.mentions, unread: ch.unread, ..Default::default() })
            })
                .on_click(move |_, _, cx| {
                    e.update(cx, |a, cx| {
                        a.select_guild(None, cx);
                        a.select_channel(id, cx);
                    })
                })
                .child(pill(key, app.sel.guild.is_none() && app.sel.channel == Some(id), hover, ch.mentions > 0))
                .child(masked(ICON, false, crate::ui::avatar(u, ICON), voice_badge(dm_media(app, id)), count(ch.mentions)))
                .when(hover, |d| d.child(right_tooltip(name, ICON)))
                .into_any_element()
        })
        .collect()
}

fn on_home_click(a: &mut PhoenixApp, cx: &mut Context<PhoenixApp>) {
    let now = Instant::now();
    let (next, fire) = discodo_click(DISCODO.get(), now);
    DISCODO.set(next);
    if fire {
        let on = !a.prefs.local.flag(DISCODO_KEY, false);
        a.prefs.local.ui.insert(DISCODO_KEY.into(), u64::from(on));
        a.prefs.local.save();
        crate::sounds::play(if on { "discodo" } else { "user_leave" }, 1.);
        DISCODO_SHOWN.set(Some(now));
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(DISCODO_LABEL).await;
            let _ = this.update(cx, |_, cx| cx.notify());
        })
        .detach();
    }
    a.select_guild(None, cx);
}

fn home_label(app: &PhoenixApp) -> SharedString {
    match DISCODO_SHOWN.get() {
        Some(t) if t.elapsed() < DISCODO_LABEL => {
            if app.prefs.local.flag(DISCODO_KEY, false) { crate::t!("home.discodo_on") } else { crate::t!("home.discodo_off") }
        }
        _ => crate::t!("dm.title"),
    }
}

fn home(app: &PhoenixApp, entity: &Entity<PhoenixApp>) -> AnyElement {
    let selected = app.sel.guild.is_none() && !app.side.favorites_view && crate::ui::discovery::current().is_none();
    let hover = hovered(HOME_KEY);
    let pending = app.nav.pending_requests() + app.nav.message_requests.len() as u32;
    let e = entity.clone();
    crate::ui::a11y::named(row("home", HOME_KEY, entity).tag(|| "guildsnav___home".into()), gpui::Role::TreeItem, || crate::t!("a11y.direct_messages"))
        .when(crate::ui::a11y::on(), |d| d.aria_selected(selected))
        .on_click(move |_, _, cx| e.update(cx, on_home_click))
        .child(pill(HOME_KEY, selected, hover, false))
        .child(masked(
            ICON,
            false,
            div()
                .size(z(ICON))
                .flex()
                .items_center()
                .justify_center()
                .rounded(z(ICON_RADIUS))
                .relative()
                .child(crate::ui::states::fade_to(
                    crate::ui::states::key(("rail-tile", HOME_KEY)),
                    selected || hover,
                    c(Palette::GUILD_ICON_BG),
                    c(Palette::BLURPLE),
                    150,
                    crate::ui::states::EASE_OUT,
                    ICON_RADIUS,
                ))
                .child(crate::ui::states::eased_fade(crate::ui::states::key(("rail-tile", HOME_KEY)), 150, crate::ui::states::EASE_OUT, svg().path(crate::icons::path("discord-logo")).size(z(24.)).flex_none(), |s, t| s.text_color(crate::ui::states::mix(c(Palette::TEXT_NORMAL), gpui::white(), t)))),
            None,
            count(pending),
        ))
        .when(hover, |d| d.child(right_tooltip(home_label(app), ICON)))
        .into_any_element()
}


fn favorites(app: &PhoenixApp, entity: &Entity<PhoenixApp>) -> Option<AnyElement> {
    if !crate::ui::favorites::enabled(app) {
        return None;
    }
    let selected = app.side.favorites_view;
    let hover = hovered(FAVORITES_KEY);
    let (unread, mentions) = crate::ui::favorites::badge(app);
    let e = entity.clone();
    Some(
        row("favorites", FAVORITES_KEY, entity)
            .on_click(move |_, _, cx| e.update(cx, crate::ui::favorites::open))
            .on_mouse_down(gpui::MouseButton::Right, |ev, w, _| crate::ui::nav_menus::open(crate::ui::nav_menus::Target::Favorites, ev.position, w))
            .child(pill(FAVORITES_KEY, selected, hover, unread))
            .child(masked(
                ICON,
                false,
                div()
                    .size(z(ICON))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(z(ICON_RADIUS))
                    .relative()
                    .child(crate::ui::states::fade_to(
                        crate::ui::states::key(("rail-tile", FAVORITES_KEY)),
                        selected || hover,
                        c(Palette::GUILD_ICON_BG),
                        c(Palette::BLURPLE),
                        150,
                        crate::ui::states::EASE_OUT,
                        ICON_RADIUS,
                    ))
                    .child(crate::ui::states::eased_fade(crate::ui::states::key(("rail-tile", FAVORITES_KEY)), 150, crate::ui::states::EASE_OUT, svg().path(crate::icons::path("star")).size(z(20.)).flex_none(), |s, t| s.text_color(crate::ui::states::mix(c(Palette::TEXT_NORMAL), gpui::white(), t)))),
                None,
                count(mentions),
            ))
            .when(hover, |d| d.child(right_tooltip_with(crate::t!("fav.title"), voice_row(app, &crate::ui::favorites::voice_users(app)), ICON)))
            .into_any_element(),
    )
}


impl PhoenixApp {
    pub fn drop_on_rail(&mut self, src: RailNode, at: Option<RailDrop>, cx: &mut Context<Self>) {
        cx.notify();
        let Some(at) = at else { return };
        let all: Vec<Id> = self.guilds.iter().map(|g| g.id).collect();
        let mut entries = rail_dnd::normalize(&self.nav.folders, &all);
        let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64);
        let id = rail_dnd::fresh_folder_id(&entries, seed);
        if !rail_dnd::apply_drop(&mut entries, src, at, id) {
            return;
        }
        let prev = std::mem::replace(&mut self.nav.folders, entries);
        let folders = crate::ui::inbox::folder_tree(self);
        self.action(crate::actions::ActionRequest::SaveFolders(folders), cx, move |a, r, cx| {
            if let Err(e) = r {
                a.nav.folders = prev;
                a.parity_toast(crate::t!("inbox.order_failed", e = e.0).to_string(), cx);
                cx.notify();
            }
        });
    }
}


fn drop_target(el: gpui::Stateful<gpui::Div>, node: RailNode, folder: Option<u64>, last: bool, entity: &Entity<PhoenixApp>) -> gpui::Stateful<gpui::Div> {
    let drop_e = entity.clone();
    el.on_drag_move::<DraggedGuild>(move |ev, window, cx| {
        let inside = ev.bounds.contains(&ev.event.position);
        let next = if inside {
            let y = f32::from(ev.event.position.y - ev.bounds.origin.y);
            rail_dnd::zone(ev.drag(cx).node, node, folder, last, y, f32::from(ev.bounds.size.height))
        } else if rail_dnd::over().is_some_and(|d| d.target() == node || (last && matches!(d, RailDrop::FolderEnd(f) if Some(f) == folder))) {
            None
        } else {
            return;
        };
        if rail_dnd::set_over(next) {
            window.refresh();
        }
    })
    .on_drop(move |d: &DraggedGuild, _, cx| {
        let at = rail_dnd::take_over();
        rail_dnd::set_dragging(None);
        drop_e.update(cx, |a, cx| a.drop_on_rail(d.node, at, cx))
    })
    .children(drop_marks(node, folder, last, ICON))
}

fn guild(app: &PhoenixApp, entity: &Entity<PhoenixApp>, g: &Guild, folder: Option<u64>, last: bool) -> AnyElement {
    let id = g.id;
    let selected = app.sel.guild == Some(id) && !app.side.favorites_view;
    let hover = hovered(id.0);
    let has_icon = matches!(g.icon, ImageRef::Url(_));
    let active = selected || hover;
    let e = entity.clone();
    let drag = DraggedGuild { node: RailNode::Guild(id), icon: g.icon.clone(), acronym: g.acronym.clone(), folder: None };
    let icon_box = div()
        .size(z(ICON))
        .flex()
        .items_center()
        .justify_center()
        .overflow_hidden()
        .rounded(z(ICON_RADIUS))
        .when(!has_icon, |d| d.bg(c(if active { Palette::BLURPLE } else { Palette::GUILD_ICON_BG })))
        .text_color(if active && !has_icon { gpui::white() } else { c(Palette::TEXT_NORMAL) })
        .child(guild_inner(g, ICON, [ICON_RADIUS; 4]));
    drop_target(row(("guild", id.0), id.0, entity).tag(move || format!("guildsnav___{}", id.0)), RailNode::Guild(id), folder, last, entity)
        .map(|d| crate::ui::a11y::named(d, gpui::Role::TreeItem, || crate::ui::a11y::guild(&g.name, g.mentions, g.unread, guild_media(app, g))))
        .when(crate::ui::a11y::on(), |d| d.aria_selected(selected).aria_level(if folder.is_some() { 2 } else { 1 }))
        .on_click(move |_, _, cx| e.update(cx, |app, cx| app.select_guild(Some(id), cx)))
        .on_mouse_down(gpui::MouseButton::Right, move |ev, w, _| {
            crate::ui::nav_menus::open(crate::ui::nav_menus::Target::Guild(id), ev.position, w)
        })
        .on_drag(drag, |d: &DraggedGuild, _, _, cx: &mut App| start_drag(d, cx))
        .map(|d| {
            if rail_dnd::dragging() == Some(RailNode::Guild(id)) {
                return d.child(drag_placeholder(false));
            }
            d.child(pill(id.0, selected, hover, g.unread))
                .child(masked(ICON, false, icon_box, voice_badge(guild_media(app, g)), count(g.mentions)))
                .when(hover, |d| d.child(right_tooltip_el(guild_tooltip_name(app, g), guild_tooltip_extra(app, g), ICON)))
        })
        .into_any_element()
}

#[allow(clippy::too_many_arguments)]
fn folder(
    app: &PhoenixApp,
    entity: &Entity<PhoenixApp>,
    id: u64,
    name: SharedString,
    color: u32,
    guilds: &[&Guild],
    open: bool,
) -> AnyElement {
    let key = id | (1 << 63);
    let hover = hovered(key);
    let unread = guilds.iter().any(|g| g.unread);
    let mentions: u32 = guilds.iter().map(|g| g.mentions).sum();
    let has_selected = !app.side.favorites_view && guilds.iter().any(|g| Some(g.id) == app.sel.guild);
    let e = entity.clone();
    let head_inner: AnyElement = if open {
        div()
            .size(z(FOLDER))
            .p(z(FOLDER_PAD))
            .child(
                div()
                    .size(z(ICON))
                    .rounded(z(ICON_RADIUS))
                    .flex()
                    .items_center()
                    .justify_center()
                    .relative()
                    .child(crate::ui::states::fade_to(
                        crate::ui::states::key(("rail-folder-icon", id)),
                        hover,
                        gpui::transparent_black(),
                        c(crate::theme::tok(crate::theme::generated::idx::BACKGROUND_MOD_SUBTLE)),
                        150,
                        crate::ui::states::EASE_OUT,
                        ICON_RADIUS,
                    ))
                    .child(
                        div()
                            .w(z(15.))
                            .h(z(15.))
                            .relative()
                            .child(div().absolute().top_0().left_0().w(z(7.5)).h(z(4.)).rounded_tl(z(2.25)).rounded_tr(z(1.5)).bg(c(color)))
                            .child(div().absolute().top(z(2.25)).left_0().w(z(15.)).h(z(12.75)).rounded(z(2.25)).bg(c(color))),
                    ),
            )
            .into_any_element()
    } else {
        let inner = FOLDER - PREVIEW_PAD * 2.;
        let cell = (inner - PREVIEW_GAP) / 2.;
        let mut grid = div().size(z(inner)).flex().flex_wrap().gap(z(PREVIEW_GAP));
        for (i, g) in guilds.iter().take(4).enumerate() {
            let r = preview_radii(i);
            grid = grid.child(
                corners(div().size(z(cell)), r)
                    .overflow_hidden()
                    .when(!matches!(g.icon, ImageRef::Url(_)), |d| d.bg(c(Palette::BG_PRIMARY)))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_color(c(Palette::TEXT_NORMAL))
                    .child(guild_inner(g, cell, r)),
            );
        }
        div()
            .size(z(FOLDER))
            .rounded(z(FOLDER_RADIUS))
            .p(z(PREVIEW_PAD))
            .bg(c(color).opacity(0.4))
            .child(grid)
            .into_any_element()
    };
    let drag = DraggedGuild { node: RailNode::Folder(id), icon: ImageRef::Default(0), acronym: SharedString::default(), folder: Some(color) };
    let header = drop_target(row(("folder", id), key, entity).tag(move || format!("guildsnav___folder-{id}")), RailNode::Folder(id), None, false, entity)
        .on_drag(drag, |d: &DraggedGuild, _, _, cx: &mut App| start_drag(d, cx))
        .map(|d| crate::ui::a11y::named(d, gpui::Role::TreeItem, || crate::ui::a11y::folder(&name, mentions)))
        .when(crate::ui::a11y::on(), |d| d.aria_expanded(open).aria_level(1))
        .h(z(FOLDER))
        .on_click(move |_, _, cx| e.update(cx, |a, cx| a.toggle_folder(id, cx)))
        .on_mouse_down(gpui::MouseButton::Right, move |ev, w, _| {
            crate::ui::nav_menus::open(crate::ui::nav_menus::Target::Folder(id), ev.position, w)
        })
        .map(|d| {
            if rail_dnd::dragging() == Some(RailNode::Folder(id)) {
                return d.child(drag_placeholder(true));
            }
            d.child(pill(key, !open && has_selected, hover, !open && unread))
                .child(masked(
                    FOLDER,
                    true,
                    head_inner,
                    if open { None } else { voice_badge(folder_media(app, guilds)) },
                    count(mentions).filter(|_| !open),
                ))
                .when(hover, |d| d.child(right_tooltip(name.clone(), FOLDER)))
        });
    if !open {
        return header.into_any_element();
    }
    let mut body =
        div().w_full().mt(z(gap() - FOLDER_PAD)).flex().flex_col().gap(z(gap())).pb(z(FOLDER_PAD));
    let n = guilds.len();
    for (i, g) in guilds.iter().enumerate() {
        body = body.child(guild(app, entity, g, Some(id), i + 1 == n));
    }
    div()
        .w_full()
        .relative()
        .child(
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .left(z((m::server_bar_w() - FOLDER) / 2.))
                .w(z(FOLDER))
                .rounded(z(FOLDER_RADIUS))
                .border_1()
                .border_color(c(Palette::BORDER_MUTED))
                .bg(c(color).opacity(0.15)),
        )
        .child(div().flex().flex_col().child(header).child(body))
        .into_any_element()
}


fn action(entity: &Entity<PhoenixApp>, id: &'static str, i: Icon, label: SharedString) -> gpui::Stateful<gpui::Div> {
    let key = if id == "add-server" { ADD_KEY } else { DISCOVER_KEY };
    let hover = hovered(key);
    let selected = key == DISCOVER_KEY && crate::ui::discovery::current().is_some();
    crate::ui::a11y::named(row(id, key, entity).tag(move || format!("guildsnav___{}", if id == "add-server" { "create-join-button" } else { "guild-discover-button" })), gpui::Role::Button, || label.clone())
        .child(pill(key, selected, hover, false))
        .child(
            div()
                .size(z(ICON))
                .rounded(z(ICON_RADIUS))
                .relative()
                .child(crate::ui::states::fade_to(
                    crate::ui::states::key(("rail-tile", key)),
                    hover || selected,
                    c(Palette::GUILD_ICON_BG),
                    c(Palette::BLURPLE),
                    150,
                    crate::ui::states::EASE_OUT,
                    ICON_RADIUS,
                ))
                .flex()
                .items_center()
                .justify_center()
                .child(crate::ui::states::eased_fade(crate::ui::states::key(("rail-tile", key)), 150, crate::ui::states::EASE_OUT, icon(i, 20. * crate::theme::zoom(), c(Palette::TEXT_NORMAL)), |s, t| s.text_color(crate::ui::states::mix(c(Palette::TEXT_NORMAL), gpui::white(), t)))),
        )
        .when(hover, |d| d.child(right_tooltip(label, ICON)))
}
