use gpui::{Context, SharedString};
use phoenix_api::rest::favorites::{CATEGORY, Favorites, Known, Move, Row, snowflake_at};
use phoenix_backend::{backend::Backend, state::{lists::SidebarRow, side::SideState}, types::synced::SettingsPatch};
use phoenix_home_ui::host::FriendsHost;
use phoenix_i18n::t;
use phoenix_model::{ChannelKind, Id};
use phoenix_modals_ui::{form::{Field, Form, FormHost}, forward::ForwardHost};

use crate::{
    favorites::{ThreadSettings, apply_thread_prefs, thread_prefs, wire_type},
    favorites_view::FavoriteChannelsHost,
    nav_access::NavAccess,
};

pub trait FavoritesHost: FavoriteChannelsHost + FormHost + ForwardHost + FriendsHost + NavAccess {
    fn side_mut(&mut self) -> &mut SideState;
    fn seed_favorite_category(&mut self, id: Id, name: SharedString);
    fn rebuild_sidebar(&mut self);
    fn open_channel_chat(&mut self, channel: Id, cx: &mut Context<Self>);
    fn show_empty_favorites(&mut self);
    fn open_favorite_threads(settings: ThreadSettings);
}

pub fn data<H: FavoritesHost>(app: &H) -> &Favorites {
    &app.synced().favorites
}

pub fn enabled<H: FavoritesHost>(app: &H) -> bool {
    data(app).guild_enabled()
}

pub fn is_favorite<H: FavoritesHost>(app: &H, channel: Id) -> bool {
    data(app).is_favorite(channel.0)
}

pub fn nickname<H: FavoritesHost>(app: &H, channel: Id) -> Option<SharedString> {
    if !app.side().favorites_view {
        return None;
    }
    app.channel(channel)?.guild?;
    data(app).nickname(channel.0).map(|n| SharedString::from(n.to_owned()))
}

fn channel_type<H: FavoritesHost>(app: &H, id: Id) -> Option<u32> {
    if let Some(ch) = app.channel(id) {
        return Some(wire_type(ch, app.is_group_dm(id)));
    }
    app.nav_ref().find_thread(id).map(|_| 11)
}

fn known<H: FavoritesHost>(app: &H, id: u64) -> Known {
    match channel_type(app, Id(id)) {
        Some(t) => Known::Visible { channel_type: t },
        None => Known::Missing,
    }
}

fn now_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

fn nitro<H: FavoritesHost>(app: &H) -> bool {
    app.backend().premium_tier2()
}

pub fn voice_users<H: FavoritesHost>(app: &H) -> Vec<Id> {
    let mut out = Vec::new();
    for id in data(app).favorite_channels.keys() {
        if let Some(ch) = app.channel(Id(*id)).filter(|c| c.kind == ChannelKind::Voice) {
            for u in &ch.voice_users {
                if !out.contains(u) {
                    out.push(*u);
                }
            }
        }
    }
    out
}

pub fn badge<H: FavoritesHost>(app: &H) -> (bool, u32) {
    let mut unread = false;
    let mut mentions = 0;
    for id in data(app).favorite_channels.keys() {
        if let Some(ch) = app.channel(Id(*id)) {
            unread |= ch.unread && !ch.muted;
            mentions += ch.mentions;
        }
    }
    (unread && !data(app).muted, mentions)
}

pub fn rows<H: FavoritesHost>(app: &mut H) -> Vec<SidebarRow> {
    let fav = data(app).clone();
    for (id, name) in fav.categories() {
        let cid = Id(id);
        app.seed_favorite_category(cid, SharedString::from(name.to_owned()));
        let side = app.side_mut();
        if fav.get(id).is_some_and(|f| f.collapsed) && !side.favorites_seeded.contains(&cid) {
            side.collapsed.insert(cid);
        }
        side.favorites_seeded.insert(cid);
    }
    let order = fav.rows(|id| channel_type(app, Id(id)));
    let mut out = Vec::with_capacity(order.len());
    let mut collapsed = false;
    for r in order {
        match r {
            Row::Category(id) => {
                collapsed = app.side().collapsed.contains(&Id(id));
                out.push(SidebarRow::Category(Id(id)));
            }
            Row::Channel(id) => {
                let id = Id(id);
                let ch = app.channel(id);
                let selected = app.selection().channel == Some(id);
                let keep = !collapsed || selected || ch.is_some_and(|c| (c.unread && !c.muted) || !c.voice_users.is_empty());
                if keep {
                    out.push(SidebarRow::Channel(id));
                }
            }
        }
    }
    out
}

pub fn open<H: FavoritesHost>(app: &mut H, cx: &mut Context<H>) {
    app.side_mut().favorites_view = true;
    let fav = data(app).clone();
    let first = fav.rows(|id| channel_type(app, Id(id))).into_iter().find_map(|r| match r {
        Row::Channel(id) => app.channel(Id(id)).filter(|c| !matches!(c.kind, ChannelKind::Voice | ChannelKind::Stage)).map(|c| c.id),
        Row::Category(_) => None,
    });
    let target = app.side().favorites_last.filter(|c| fav.is_favorite(c.0)).or(first);
    app.rebuild_sidebar();
    match target {
        Some(t) => app.open_channel_chat(t, cx),
        None => app.show_empty_favorites(),
    }
    cx.notify();
}

pub fn on_channel_opened<H: FavoritesHost>(app: &mut H, channel: Id) {
    if !app.side().favorites_view {
        return;
    }
    let parent = app.nav_ref().thread_parent(channel);
    if is_favorite(app, channel) || parent.is_some_and(|p| is_favorite(app, p)) {
        app.side_mut().favorites_last = Some(channel);
    } else {
        app.side_mut().favorites_view = false;
    }
}

pub fn sync_collapsed<H: FavoritesHost>(app: &mut H, id: Id, cx: &mut Context<H>) {
    let collapsed = app.side().collapsed.contains(&id);
    let mut fav = data(app).clone();
    match fav.favorite_channels.get_mut(&id.0) {
        Some(f) if f.is_category() && f.collapsed != collapsed => f.collapsed = collapsed,
        _ => return,
    }
    save(app, fav, cx);
}

fn save<H: FavoritesHost>(app: &mut H, fav: Favorites, cx: &mut Context<H>) {
    app.save_settings(SettingsPatch::Favorites(Box::new(fav)), cx);
    app.rebuild_sidebar();
}

fn added<H: FavoritesHost>(app: &mut H, fav: Favorites, res: Result<bool, usize>, cx: &mut Context<H>) {
    match res {
        Ok(true) => {
            save(app, fav, cx);
            app.parity_toast(t!("fav.added"), cx);
        }
        Ok(false) => {}
        Err(limit) => app.parity_toast(t!("fav.limit", count = limit), cx),
    }
}

pub fn add<H: FavoritesHost>(app: &mut H, channel: Id, parent: Option<u64>, cx: &mut Context<H>) {
    let mut fav = data(app).clone();
    fav.prune(|id| known(app, id));
    let ty = channel_type(app, channel);
    let res = fav.add(&[(channel.0, ty)], parent, nitro(app));
    added(app, fav, res, cx);
}

pub fn add_many<H: FavoritesHost>(app: &mut H, channels: &[Id], cx: &mut Context<H>) {
    let mut fav = data(app).clone();
    fav.prune(|id| known(app, id));
    let list: Vec<(u64, Option<u32>)> = channels.iter().map(|c| (c.0, channel_type(app, *c))).collect();
    let res = fav.add(&list, None, nitro(app));
    added(app, fav, res, cx);
}

pub fn create_category<H: FavoritesHost>(app: &mut H, name: &str, cx: &mut Context<H>) {
    if name.trim().is_empty() {
        return;
    }
    let mut fav = data(app).clone();
    fav.prune(|id| known(app, id));
    if let Some(limit) = fav.limit_reached(CATEGORY, nitro(app)) {
        app.parity_toast(t!("fav.limit", count = limit), cx);
        return;
    }
    fav.create_category(name.trim(), snowflake_at(now_ms()));
    save(app, fav, cx);
}

pub fn hide<H: FavoritesHost>(app: &mut H, cx: &mut Context<H>) {
    let mut fav = data(app).clone();
    fav.set_guild_visible(false);
    save(app, fav, cx);
    if app.side().favorites_view {
        app.select_guild(None, cx);
    }
}

pub fn open_create_category<H: FavoritesHost>(cx: &mut Context<H>) {
    let form = Form {
        title: t!("fav.create_category"),
        subtitle: None,
        fields: vec![Field::new(t!("fav.category_name"), t!("fav.category_ph"), "").max_len(100)],
        choices: Vec::new(),
        choice: None,
        check: None,
        submit: t!("fav.create_category"),
        danger: false,
        preview: None,
        width: 480.,
        on_submit: std::rc::Rc::new(|a, v, _, cx| create_category(a, v.first().map(String::as_str).unwrap_or(""), cx)),
    };
    H::open_form(form, None);
    cx.notify();
}

pub fn add_to_new_category<H: FavoritesHost>(app: &mut H, channel: Id, name: &str, cx: &mut Context<H>) {
    if name.trim().is_empty() {
        return;
    }
    let mut fav = data(app).clone();
    fav.prune(|id| known(app, id));
    let ty = channel_type(app, channel);
    let res = fav.add_to_category(&[(channel.0, ty)], name.trim(), snowflake_at(now_ms()), nitro(app));
    added(app, fav, res, cx);
}

pub fn remove<H: FavoritesHost>(app: &mut H, channel: Id, cx: &mut Context<H>) {
    let mut fav = data(app).clone();
    if !fav.remove(channel.0) {
        return;
    }
    fav.prune(|id| known(app, id));
    if app.side().favorites_view && app.selection().channel == Some(channel) {
        app.side_mut().favorites_last = None;
    }
    save(app, fav, cx);
}

pub fn move_to<H: FavoritesHost>(app: &mut H, channel: Id, parent: Option<u64>, cx: &mut Context<H>) {
    let mut fav = data(app).clone();
    if !fav.is_favorite(channel.0) {
        return;
    }
    let position = fav.next_position();
    fav.apply_moves(&[Move { id: channel.0, position: Some(position), parent: Some(parent) }]);
    save(app, fav, cx);
}

pub fn toggle<H: FavoritesHost>(app: &mut H, channel: Id, cx: &mut Context<H>) {
    if is_favorite(app, channel) {
        remove(app, channel, cx);
    } else {
        add(app, channel, None, cx);
    }
}

pub fn open_thread_settings<H: FavoritesHost>(app: &H, cx: &mut Context<H>) {
    let initial = thread_prefs(data(app));
    H::open_favorite_threads(ThreadSettings { initial, draft: initial, error: false });
    cx.notify();
}

pub fn save_thread_settings<H: FavoritesHost>(app: &mut H, cx: &mut Context<H>) {
    let mut st = None;
    H::edit_favorite_threads(|s| st = Some(s.clone()));
    let Some(st) = st else {
        return;
    };
    if !st.can_save() {
        return;
    }
    let mut fav = data(app).clone();
    if let Err(limit) = apply_thread_prefs(&mut fav, st.initial, st.draft, snowflake_at(now_ms()), nitro(app)) {
        app.parity_toast(t!("fav.limit", count = limit), cx);
        return;
    }
    save(app, fav, cx);
    app.close_modal(cx);
}
