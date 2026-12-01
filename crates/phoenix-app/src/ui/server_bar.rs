use std::time::Instant;

use gpui::{Context, SharedString};
use phoenix_nav_ui::rail_host::RailEntry;

use crate::{
    app::PhoenixApp,
    model::{Guild, Id},
    ui::rail_dnd::{self, RailDrop, RailNode},
};

pub use phoenix_nav_ui::rail::*;
pub use phoenix_nav_ui::rail_view::render;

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

pub(crate) fn collect_guild_tooltip(app: &PhoenixApp, g: &Guild) -> GuildTooltipState {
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


pub fn dm_media(app: &PhoenixApp, id: Id) -> MediaState {
    let here = app.vc.voice_channel == Some(id);
    let tracked = here || app.sel.channel == Some(id);
    let users: Vec<crate::model::VoiceFlags> =
        app.parity.call_users.get(&id).into_iter().flatten().map(|u| crate::ui::voice_panel::flags(*u)).collect();
    dm_media_state(here, tracked, here && crate::ui::go_live::live(app), &users)
}

pub(crate) fn on_home_click(a: &mut PhoenixApp, cx: &mut Context<PhoenixApp>) {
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

pub(crate) fn home_label(app: &PhoenixApp) -> SharedString {
    match DISCODO_SHOWN.get() {
        Some(t) if t.elapsed() < DISCODO_LABEL => {
            if app.prefs.local.flag(DISCODO_KEY, false) { crate::t!("home.discodo_on") } else { crate::t!("home.discodo_off") }
        }
        _ => crate::t!("dm.title"),
    }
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


thread_local! {
    static RAIL: std::cell::RefCell<Option<(u64, Vec<RailEntry>)>> = const { std::cell::RefCell::new(None) };
}

fn rail_fingerprint(app: &PhoenixApp) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    for g in &app.guilds {
        g.id.hash(&mut h);
        g.name.as_ref().hash(&mut h);
    }
    for f in &app.nav.folders {
        f.id.hash(&mut h);
        f.name.as_ref().map(|n| n.as_ref()).hash(&mut h);
        f.color.hash(&mut h);
        f.guilds.hash(&mut h);
        f.id.is_some_and(|id| app.nav.expanded_folders.contains(&id)).hash(&mut h);
    }
    h.finish()
}

pub(crate) fn rail_entries(app: &PhoenixApp) -> Vec<RailEntry> {
    let key = rail_fingerprint(app);
    if let Some(hit) = RAIL.with_borrow(|c| c.as_ref().filter(|(k, _)| *k == key).map(|(_, v)| v.clone())) {
        return hit;
    }
    let out = build_rail_entries(app);
    RAIL.with_borrow_mut(|c| *c = Some((key, out.clone())));
    out
}

fn build_rail_entries(app: &PhoenixApp) -> Vec<RailEntry> {
    rail(app)
        .into_iter()
        .map(|item| match item {
            RailItem::Guild(g) => RailEntry::Guild(g.id),
            RailItem::Folder { id, name, color, guilds, open } => RailEntry::Folder { id, name, color, guilds: guilds.iter().map(|g| g.id).collect(), open },
        })
        .collect()
}

pub(crate) fn unread_dm_ids(app: &PhoenixApp) -> Vec<Id> {
    let call_dm = app.vc.voice_channel.filter(|v| app.channels.get(v).is_some_and(|c| c.guild.is_none()));
    let requests = |d: Id| app.nav.message_requests.contains(&d) || app.nav.spam_requests.contains(&d);
    let prefs = app.backend.notify_prefs();
    let favorite = |d: Id| prefs.as_ref().is_some_and(|p| p.is_messages_favorite(d.0));
    rail_dm_ids(&app.dms, |d| app.channels.get(&d).map(|c| c.mentions), requests, favorite, call_dm)
}
