use std::time::Duration;

use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, Window, div, prelude::*};

use crate::app::PhoenixApp;
use crate::model::{ChannelKind, Id};
use crate::theme::{DEFAULT_AVATAR, c, generated::idx, tok, z};

pub use phoenix_voice_ui::call::*;
pub use phoenix_voice_ui::call_controls::*;
pub use phoenix_voice_session::prefs::{participant_muted, participant_slider, set_participant_slider, set_stream_slider, stream_audio, stream_slider, toggle_participant_mute, toggle_stream_mute};
use phoenix_voice_ui::call_bar::bottom_controls;
use phoenix_voice_ui::call_room::{AvatarState, chat_column, split_handle, stream_menu, top_bar};
pub use phoenix_voice_ui::call_header::{premium_quality, quality_label};
use phoenix_voice_ui::call_layers::{LayerBox, focused_layer, grid_layer};
use phoenix_voice_ui::call_tile::{StreamTile, TileBody, TileBox, TileHead, UserTile};

pub(crate) fn schedule_video_refresh(window: &Window, cx: &gpui::App) {
    thread_local! {
        static PENDING: std::cell::RefCell<std::collections::HashSet<gpui::WindowId>> = Default::default();
    }

    let id = window.window_handle().window_id();
    if PENDING.with(|pending| pending.borrow_mut().insert(id)) {
        window.spawn(cx, async move |cx| {
            cx.background_executor().timer(Duration::from_millis(12)).await;
            PENDING.with(|pending| pending.borrow_mut().remove(&id));
            let _ = cx.update(|window, _| window.refresh());
        }).detach();
    }
}

thread_local! {
    static DRAWN: std::cell::RefCell<Vec<(Id, bool, f32, f32)>> = const { std::cell::RefCell::new(Vec::new()) };
}

fn report_video_view(app: &PhoenixApp, voice_users: &[Id], focus: Option<&Tile>, scale: f32) {
    let drawn = DRAWN.with(|d| std::mem::take(&mut *d.borrow_mut()));
    let mut view = phoenix_voice::sink_wants::CallView { incoming_video: true, ..Default::default() };
    view.others = voice_users.iter().filter(|u| **u != app.me.id).count();
    view.selected = focus.filter(|t| !t.stream && t.activity.is_none() && t.user != app.me.id).map(|t| t.user.0);
    {
        let prefs = crate::voice::prefs::prefs().lock();
        view.local_mutes = voice_users.iter().filter(|u| **u != app.me.id && prefs.user(**u).muted).map(|u| u.0).collect();
    }
    for (user, stream, w, h) in drawn {
        let (pw, ph) = device_pixels(w, h, scale);
        if stream {
            if user != app.me.id
                && let Some(key) = stream_key(app, user)
            {
                crate::voice::call::set_stream_view(&key, pw, ph);
            }
        } else if user != app.me.id {
            let px = pw as u64 * ph as u64;
            let e = view.pixels.entry(user.0).or_insert(0);
            *e = (*e).max(px);
        }
    }
    crate::voice::call::set_call_view(view);
}

pub fn members<'a>(app: &'a PhoenixApp, ch: &'a crate::model::Channel) -> &'a [Id] {
    if ch.guild.is_none() { app.parity.call_users.get(&ch.id).map_or(&[][..], Vec::as_slice) } else { &ch.voice_users }
}

pub fn private_split(app: &PhoenixApp) -> bool {
    active(app) && app.vc.voice_channel.and_then(|c| app.channels.get(&c)).is_some_and(|c| c.guild.is_none())
}

pub fn active(app: &PhoenixApp) -> bool {
    let Some(ch) = app.sel.channel.filter(|c| app.vc.voice_channel == Some(*c)) else { return false };
    match app.channels.get(&ch) {
        Some(c) if c.guild.is_some() => matches!(c.kind, ChannelKind::Voice | ChannelKind::Stage),
        Some(_) => shown() == Some(ch),
        None => false,
    }
}

fn lobby_channel(app: &PhoenixApp) -> Option<Id> {
    let ch = app.sel.channel?;
    if app.vc.voice_channel == Some(ch) {
        return None;
    }
    app.channels.get(&ch).filter(|c| c.guild.is_some() && c.kind == ChannelKind::Voice).map(|_| ch)
}

const CREATE_INSTANT_INVITE: u64 = 1;
const CONNECT: u64 = 1 << 20;

fn lobby_can_connect(app: &PhoenixApp, ch: Id) -> bool {
    app.backend.channel_permissions(ch).is_none_or(|p| p & CONNECT != 0)
}

pub fn channel_full(app: &PhoenixApp, ch_id: Id) -> bool {
    let Some(ch) = app.channels.get(&ch_id) else { return false };
    let Some(limit) = app.backend.channel_user_limit(ch_id) else { return false };
    let mover = app.backend.channel_permissions(ch_id).is_some_and(|p| p & crate::actions::MOVE_MEMBERS != 0 && p & CONNECT != 0);
    ch.voice_users.len() >= limit as usize && !mover
}

fn lobby_join(a: &mut PhoenixApp, ch_id: Id, cx: &mut Context<PhoenixApp>) {
    if !channel_full(a, ch_id) {
        a.enter_voice_channel(ch_id, cx);
        return;
    }
    crate::actions::open_modal(
        crate::ui::modals::Modal::Form(crate::ui::modals::Form {
            title: crate::t!("call.channel_full"),
            subtitle: Some(crate::t!("call.channel_full_body")),
            fields: Vec::new(),
            choices: Vec::new(),
            choice: None,
            check: None,
            submit: crate::t!("common.okay"),
            danger: false,
            preview: None,
            width: 440.,
            on_submit: std::rc::Rc::new(|_, _, _, _| {}),
        }),
        None,
    );
    cx.notify();
}

fn solo_tile_allowed(app: &PhoenixApp, ch_id: Id) -> bool {
    let Some(ch) = app.channels.get(&ch_id) else { return false };
    let Some(guild) = ch.guild.and_then(|g| app.guilds.iter().find(|x| x.id == g)) else { return false };
    let limit_ok = app.backend.channel_user_limit(ch_id).is_none_or(|n| n != 1);
    let can_invite = app.backend.channel_permissions(ch_id).is_none_or(|p| p & CREATE_INSTANT_INVITE != 0);
    guild.afk_channel != Some(ch_id) && ch.kind != ChannelKind::Stage && limit_ok && can_invite
}

fn lobby_tile(app: &PhoenixApp, user: Id, zoom: f32, cx: &mut Context<PhoenixApp>) -> AnyElement {
    phoenix_voice_ui::call_room::lobby_tile(user, tile_background(app, user, cx), crate::ui::voice_panel::speaking_deco_avatar(app.users.get(&user), 48. * zoom, false))
}

fn render_lobby(app: &PhoenixApp, ch_id: Id, window: &mut Window, cx: &mut Context<PhoenixApp>) -> Option<AnyElement> {
    let ch = app.channels.get(&ch_id)?;
    let zoom = crate::theme::zoom();
    let name = crate::ui::dm_profile_panel::channel_name(app, ch);
    let names: Vec<String> = members(app, ch).iter().map(|&u| crate::ui::sidebar::voice_user_name(app, u).to_string()).collect();
    let tiles = members(app, ch).iter().take(5).map(|&u| lobby_tile(app, u, zoom, cx)).collect();
    let chat = chat_open(ch_id).then(|| crate::ui::chat::render(app, window, cx, true).into_any_element());
    let lobby = phoenix_voice_ui::call_room::Lobby {
        ch: ch_id,
        icon: header_icon(app, ch_id, false),
        header_name: crate::ui::emoji_text::label(name.clone(), 16.).into_any_element(),
        title: crate::ui::emoji_text::label(name, 28.).into_any_element(),
        names,
        tiles,
        can_connect: lobby_can_connect(app, ch_id),
        chat,
    };
    Some(phoenix_voice_ui::call_room::lobby(lobby, lobby_join, cx))
}

struct Tile {
    user: Id,
    stream: bool,
    invite: bool,
    activity: Option<u64>,
}

pub fn render(app: &PhoenixApp, window: &mut Window, cx: &mut Context<PhoenixApp>) -> Option<AnyElement> {
    if !active(app) {
        return lobby_channel(app).and_then(|ch| render_lobby(app, ch, window, cx));
    }
    if private_split(app) {
        return None;
    }
    let ch_id = app.vc.voice_channel?;
    let ch = app.channels.get(&ch_id)?;
    if crate::ui::call_popout::is_open() {
        return Some(popped_out(cx).flex_1().min_w_0().h_full().into_any_element());
    }
    let zoom = crate::theme::zoom();

    let stage = ch.kind == ChannelKind::Stage;
    if stage {
        crate::ui::stage::ensure_search(window, cx);
    }
    let mut tiles = call_tiles(app, ch_id, &crate::ui::stage::tile_users(app, ch));
    if stage {
        tiles.retain(|t| !t.invite);
    }

    let vp = window.viewport_size();
    let side = (if chat_open(ch_id) { CHAT_W } else { 0. }) + (if crate::ui::stage::sidebar_open(ch_id) { crate::ui::stage::SIDEBAR_W } else { 0. });
    let gw = (f32::from(vp.width) / zoom - crate::theme::m::SERVER_BAR_W - crate::ui::sidebar_resize::width() - side).max(100.);
    let gh = (f32::from(vp.height) / zoom - 32. - if crate::theme::frame_borders() { 1. } else { 0. }).max(60.);
    let focus = match focus() {
        Focus::Grid => None,
        Focus::Tile(u, s) => tiles.iter().position(|t| t.user == u && t.stream == s),
        Focus::Auto => tiles.iter().position(|t| t.stream),
    };
    let (fade, fading) = overlay_opacity();
    if fading || crate::ui::voice_effects::has_effects() {
        window.request_animation_frame();
    } else if crate::voice::call::camera_active() || crate::voice::call::remote_video_active() {
        schedule_video_refresh(window, cx);
    }

    DRAWN.with(|d| d.borrow_mut().clear());
    let focused = focus.filter(|_| tiles.len() > 1);
    let selected = focused.and_then(|i| tiles.get(i)).map(|t| (t.user, t.stream));
    let stage_layer = |el: AnyElement| div().absolute().top_0().left_0().w(z(gw)).h(z(gh)).child(el).into_any_element();
    let tiles_el = if stage && crate::ui::stage::show_start(app, ch) {
        stage_layer(crate::ui::stage::start_screen(app, ch_id, cx).unwrap_or_else(|| div().into_any_element()))
    } else if stage && tiles.is_empty() {
        stage_layer(crate::ui::stage::empty_state())
    } else if let Some(fi) = focused {
        focused_layer(app, &tiles, fi, focus_aspect(app, &tiles[fi]), LayerBox { w: gw, h: gh, fade }, &render_tile, cx)
    } else {
        grid_layer(app, &tiles, LayerBox { w: gw, h: gh, fade }, &render_tile, cx)
    };
    report_video_view(app, members(app, ch), focused.and_then(|i| tiles.get(i)), zoom * window.scale_factor());

    let toasts = crate::ui::call_toasts::render(app, ch_id, window, cx);
    let call = div()
        .id("call-view")
        .flex_1()
        .min_w_0()
        .overflow_hidden()
        .h_full()
        .flex()
        .flex_col()
        .bg(t(idx::BLACK))
        .when(crate::theme::frame_borders(), |d| d.border_t_1().border_color(t(idx::APP_FRAME_BORDER)))
        .on_mouse_move(cx.listener(|_, _, _, cx| woke(cx)))
        .child(tiles_el)
        .child(
            div()
                .flex_none()
                .flex()
                .flex_col()
                .relative()
                .top(z(-CONTROLS_SLIDE * (1. - fade)))
                .opacity(fade)
                .pt(z(8.))
                .child(top_bar(app, crate::ui::dm_profile_panel::channel_name(app, ch), selected, cx))
                .children(header_status(app, ch_id, cx))
                .child(div().h(z(8.))),
        )
        .child(div().flex_1().min_h_0())
        .child(div().flex_none().flex().flex_col().relative().top(z(CONTROLS_SLIDE * (1. - fade))).opacity(fade).child(match crate::ui::stage::bottom(app, ch_id, cx) {
            Some(b) => b,
            None => bottom_controls(app, collapse(gw), window.is_fullscreen(), selected, cx).into_any_element(),
        }))
        .relative()
        .children(toasts);

    let root = div()
        .flex_1()
        .min_w_0()
        .size_full()
        .overflow_hidden()
        .flex()
        .flex_row()
        .bg(c(tok(idx::BACKGROUND_BASE_LOWEST)))
        .child(call)
        .children(crate::ui::stage::sidebar(app, ch_id, cx))
        .children(crate::ui::stage::leave_menu(ch_id, cx))
        .children(stream_menu(app, cx))
        .children(crate::ui::call_menus::render(app, ch_id, cx));
    Some(if chat_open(ch_id) {
        root.child(chat_column(crate::ui::chat::render(app, window, cx, true).into_any_element()).w(z(CHAT_W)).flex_none().min_w_0().h_full())
        .into_any_element()
    } else {
        root.into_any_element()
    })
}

pub fn render_private(app: &PhoenixApp, header: gpui::Div, window: &mut Window, cx: &mut Context<PhoenixApp>) -> Option<AnyElement> {
    if !private_split(app) {
        return None;
    }
    let ch_id = app.vc.voice_channel?;
    let ch = app.channels.get(&ch_id)?;
    let zoom = crate::theme::zoom();
    let vp = window.viewport_size();
    let column_h = f32::from(vp.height) / zoom - 32.;
    let w = (f32::from(vp.width) / zoom - crate::theme::m::SERVER_BAR_W - crate::ui::sidebar_resize::width() - 16.).max(100.);
    let popped = crate::ui::call_popout::is_open();
    let tiles = call_tiles(app, ch_id, members(app, ch));
    let video = tiles.iter().any(|tile| tile.stream || crate::ui::voice_panel::flags(tile.user).video);
    let max = (column_h - SPLIT_CHAT_RESERVE).max(SPLIT_MIN_H);
    let h = if popped { SPLIT_POPPED_H } else { split_height(stored_split_height(), column_h, video) };
    let (fade, fading) = overlay_opacity();
    if video && fading {
        window.request_animation_frame();
    } else if video && (crate::voice::call::camera_active() || crate::voice::call::remote_video_active()) {
        schedule_video_refresh(window, cx);
    }
    let header = header.bg(gpui::transparent_black()).border_color(gpui::transparent_black());
    let body: AnyElement = if popped {
        popped_out(cx).flex_1().min_h_0().w_full().into_any_element()
    } else if video {
        let avail = (h - (m_header() + 8.) - (49. + 19. + 12.)).max(40.);
        let (_cols, tw) = grid(tiles.len(), w, avail, 8.);
        let th = tw * 9. / 16.;
        div()
            .flex_1()
            .min_h_0()
            .px(z(8.))
            .flex()
            .flex_wrap()
            .content_center()
            .justify_center()
            .gap(z(8.))
            .children(tiles.iter().map(|tile| render_tile(app, tile, tw, th, tw, fade, cx)))
            .into_any_element()
    } else {
        let users: Vec<Id> = members(app, ch).to_vec();
        let size = voice_avatar_size(users.len(), w);
        div()
            .flex_1()
            .min_h_0()
            .w_full()
            .pb(z(24.))
            .flex()
            .items_center()
            .justify_center()
            .children(users.into_iter().map(|u| voice_avatar(app, u, size)))
            .into_any_element()
    };
    let container = div()
        .id("dm-call-container")
        .size_full()
        .flex()
        .flex_col()
        .overflow_hidden()
        .when(video, |d| d.bg(t(idx::BLACK)))
        .when(crate::theme::frame_borders(), |d| d.border_t_1().border_color(t(idx::APP_FRAME_BORDER)))
        .on_mouse_move(cx.listener(|_, _, _, cx| woke(cx)))
        .child(header)
        .child(body)
        .when(!popped, |d| d.child(bottom_controls(app, collapse(w + 16.), window.is_fullscreen(), None, cx)));
    Some(
        div()
            .id("dm-call")
            .relative()
            .w_full()
            .flex_none()
            .h(z(h))
            .bg(c(tok(if video { idx::BACKGROUND_BASE_LOWEST } else { idx::BACKGROUND_SURFACE_HIGH })))
            .child(container)
            .children(stream_menu(app, cx))
            .children(crate::ui::call_menus::render(app, ch_id, cx))
            .when(!popped, |d| d.child(split_handle(max, cx)))
            .into_any_element(),
    )
}

fn m_header() -> f32 {
    crate::theme::m::HEADER_H + 1.
}

fn voice_avatar(app: &PhoenixApp, user: Id, size: f32) -> AnyElement {
    let me = user == app.me.id;
    let mut f = crate::ui::voice_panel::flags(user);
    if me {
        f.self_mute = app.vc.mic_muted;
        f.self_deaf = app.vc.deafened;
    }
    let local_muted = !me && crate::voice::prefs::prefs().lock().user(user).muted;
    let can_ring = !(f.self_mute || f.server_mute) && !(f.self_deaf || f.server_deaf) && !local_muted;
    let sb = crate::voice::soundboard::is_user_playing(user);
    let active = can_ring && (app.voice.is_speaking(user) || sb);
    let avatar = crate::ui::voice_panel::speaking_avatar(app.users.get(&user), size * crate::theme::zoom(), None, crate::ui::voice_panel::speaking_plays(active));
    let state = AvatarState { flags: f, local_muted, ring_alpha: crate::ui::voice_panel::speaking_alpha(active), soundboard: sb };
    phoenix_voice_ui::call_room::voice_avatar(user, size, state, avatar)
}

fn popped_out(cx: &mut Context<PhoenixApp>) -> gpui::Stateful<gpui::Div> {
    phoenix_voice_ui::call_room::popped_out(crate::ui::call_popout::close, cx)
}

fn call_tiles(app: &PhoenixApp, ch_id: Id, users: &[Id]) -> Vec<Tile> {
    let mut tiles = Vec::new();
    let hide_no_video = crate::ui::call_menus::no_video_hidden(ch_id);
    let mut keyed = Vec::new();
    for &u in users {
        let f = crate::ui::voice_panel::flags(u);
        let name = crate::ui::sidebar::voice_user_name(app, u);
        if f.stream {
            keyed.push((sort_key(true, f.video, true, &name, u), Tile { user: u, stream: true, invite: false, activity: None }));
        }
        if !hide_no_video || f.video {
            keyed.push((sort_key(false, f.video, f.stream, &name, u), Tile { user: u, stream: false, invite: false, activity: None }));
        }
    }
    for (app_id, _) in crate::ui::call_activity::channel_activities(app, ch_id) {
        keyed.push((format!("\u{1}{app_id}"), Tile { user: Id(app_id), stream: false, invite: false, activity: Some(app_id) }));
    }
    keyed.sort_by(|a, b| a.0.cmp(&b.0));
    tiles.extend(keyed.into_iter().map(|(_, t)| t));
    let solo = match users {
        [only] if !tiles.iter().any(|t| t.stream) => Some(*only),
        _ => None,
    };
    if let Some(user) = solo.filter(|_| solo_tile_allowed(app, ch_id)) {
        tiles.push(Tile { user, stream: false, invite: true, activity: None });
    }
    tiles
}

fn woke(cx: &mut Context<PhoenixApp>) {
    let was_idle = idle();
    if was_idle {
        wake();
    }
    let stale = last_move().is_none_or(|t| t.elapsed() >= Duration::from_millis(250));
    touch();
    if stale {
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(IDLE_TIMEOUT + Duration::from_millis(20)).await;
            let _ = this.update(cx, |_, cx| cx.notify());
        })
        .detach();
    }
    if was_idle {
        cx.notify();
    }
}

fn header_status(app: &PhoenixApp, channel: Id, cx: &mut Context<PhoenixApp>) -> Option<gpui::Div> {
    let status = crate::voice::start_time::status(channel.0)?;
    Some(
        div().flex_none().pl(z(24. + 28.)).pr(z(24.)).flex().child(
            div()
                .min_w_0()
                .max_w(gpui::relative(0.75))
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .text_size(z(12.))
                .line_height(z(16.))
                .text_color(t(idx::CHANNEL_ICON))
                .child(crate::ui::emoji_text::voice_status(app, &cx.entity(), channel, &status, 12.)),
        ),
    )
}

fn focus_aspect(app: &PhoenixApp, ft: &Tile) -> f32 {
    if ft.stream {
        let frame = if ft.user == app.me.id { crate::voice::call::own_stream_frame() } else { crate::voice::call::stream_frame(ft.user.0) };
        frame.filter(|f| f.width > 0 && f.height > 0).map_or(16. / 9., |f| f.width as f32 / f.height as f32)
    } else {
        16. / 9.
    }
}

fn tile_background(app: &PhoenixApp, user: Id, cx: &mut Context<PhoenixApp>) -> gpui::Background {
    crate::ui::dm_profile_panel::ensure_profile(app, user, cx);
    let theme = app.people.profiles.get(&user).and_then(|p| p.theme);
    let dominant = match app.users.get(&user).map(|u| &u.avatar) {
        Some(crate::model::ImageRef::Url(url)) => {
            crate::ui::avatar_color::ensure(url, cx);
            crate::ui::avatar_color::get(url).map(c)
        }
        Some(crate::model::ImageRef::Default(ix)) => Some(c(DEFAULT_AVATAR[*ix as usize % DEFAULT_AVATAR.len()])),
        None => None,
    };
    match tile_fill(theme, dominant) {
        TileFill::Theme(a, b) => {
            let (top, bottom) = crate::ui::profile_theme::video_tile_stops((a, b));
            gpui::linear_gradient(180., gpui::linear_color_stop(c(top), 0.), gpui::linear_color_stop(c(bottom), 1.))
        }
        TileFill::Avatar(d) => d.into(),
        TileFill::Loading => t(idx::PRIMARY_800).into(),
    }
}

pub use phoenix_voice_ui::video::{VideoImage, demo_still, release_video_images, set_demo_still};

pub fn camera_image() -> Option<VideoImage> {
    mirrored_image(crate::voice::call::camera_preview())
}

pub fn mirrored_image(frame: Option<phoenix_voice::media::VideoFrame>) -> Option<VideoImage> {
    phoenix_voice_ui::video::mirrored_image(frame)
}

pub fn remote_aspect(user: Id) -> Option<f32> {
    phoenix_voice_ui::video::remote_aspect(crate::voice::call::remote_frame(user.0), crate::voice::call::remote_rotation(user.0))
}

pub fn frame_sink(stream: bool, user: u64) -> phoenix_voice::media::ffmpeg::FrameSink {
    phoenix_voice_ui::video::frame_sink(stream, user, crate::voice::call::remote_rotation)
}

pub fn remote_image(user: Id) -> Option<VideoImage> {
    phoenix_voice_ui::video::remote_image(user, crate::voice::call::remote_frame(user.0), crate::voice::call::remote_rotation(user.0))
}

pub fn stream_image(owner: Id, own: bool) -> Option<VideoImage> {
    let f = if own { crate::voice::call::own_stream_frame() } else { crate::voice::call::stream_frame(owner.0) };
    phoenix_voice_ui::video::stream_image(owner, own, f)
}

pub fn stream_key_in(app: &PhoenixApp, owner: Id) -> Option<String> {
    let (id, ch) = app.channels.iter().find(|(_, c)| members(app, c).contains(&owner))?;
    Some(crate::voice::stream::key(ch.guild.map(|g| g.0), id.0, owner.0))
}

pub fn stream_key(app: &PhoenixApp, owner: Id) -> Option<String> {
    let ch = app.vc.voice_channel?;
    let guild = app.channels.get(&ch).and_then(|c| c.guild);
    Some(crate::voice::stream::key(guild.map(|g| g.0), ch.0, owner.0))
}

fn render_tile(app: &PhoenixApp, tile: &Tile, w: f32, h: f32, rule_w: f32, fade: f32, cx: &mut Context<PhoenixApp>) -> AnyElement {
    if tile.invite {
        return solo_tile(w, h, cx);
    }
    if let Some(app_id) = tile.activity {
        return crate::ui::call_activity::tile(app, app_id, w, h, cx);
    }
    let me = tile.user == app.me.id;
    DRAWN.with(|d| d.borrow_mut().push((tile.user, tile.stream, w, h)));
    let head = TileHead { user: tile.user, stream: tile.stream, me, name: crate::ui::sidebar::voice_user_name(app, tile.user), guild: app.sel.guild };
    let body = if tile.stream { TileBody::Stream(stream_tile(app, tile.user, me, cx)) } else { TileBody::User(user_tile(app, tile.user, me, (w, h, rule_w), cx)) };
    phoenix_voice_ui::call_tile::tile(head, body, TileBox { w, h, rule_w, fade }, cx)
}

fn stream_tile(app: &PhoenixApp, owner: Id, me: bool, cx: &mut Context<PhoenixApp>) -> StreamTile {
    let skey = stream_key(app, owner);
    let watching = skey.as_ref().is_some_and(|k| app.voice.watching.contains(k));
    let video = (if me || watching { stream_image(owner, me) } else { None }).or_else(|| demo_still(owner));
    let preview = match (&video, &skey) {
        (None, Some(k)) => {
            crate::ui::voice_row::fetch_preview(app, k.clone(), cx);
            crate::ui::voice_row::preview_url(k)
        }
        _ => None,
    };
    let still: Option<gpui::ImageSource> = video.map(Into::into).or_else(|| preview.map(Into::into));
    let aspect = still
        .as_ref()
        .and_then(|_| if me { crate::voice::call::own_stream_frame() } else { crate::voice::call::stream_frame(owner.0) })
        .filter(|f| f.height > 0)
        .map(|f| f.width as f32 / f.height as f32);
    StreamTile { key: skey, watching, still, aspect, muted: !me && stream_audio(owner).muted }
}

fn user_tile(app: &PhoenixApp, user: Id, me: bool, (w, h, rule_w): (f32, f32, f32), cx: &mut Context<PhoenixApp>) -> UserTile {
    let mut f = crate::ui::voice_panel::flags(user);
    if me {
        f.self_mute = app.vc.mic_muted;
        f.self_deaf = app.vc.deafened;
    }
    let speaking = app.voice.is_speaking(user);
    let sb = crate::voice::soundboard::is_user_playing(user);
    let local_muted = !me && crate::voice::prefs::prefs().lock().user(user).muted;
    let show_video = f.video && !crate::voice::prefs::prefs().lock().user(user).video_disabled;
    let background = tile_background(app, user, cx);
    let video = show_video.then(|| if me { camera_image().filter(|_| !crate::ui::call_menus::self_video_hidden()) } else { remote_image(user).or_else(|| demo_still(user)) }).flatten();
    let aspect = video.as_ref().and_then(|_| if me { None } else { remote_aspect(user) });
    let loading = video.is_none() && show_video && !me && crate::voice::call::in_call();
    let look = crate::ui::call_layout::tile_look(rule_w);
    let avatar = (video.is_none() && !loading).then(|| crate::ui::voice_panel::speaking_deco_avatar(app.users.get(&user), look.avatar * crate::theme::zoom(), crate::ui::voice_panel::speaking_plays(speaking)));
    let effect = crate::ui::voice_effects::overlay(user, w, h);
    let badge = if look.show_name { crate::ui::call_activity::badge(app, user, rule_w, cx) } else { None };
    UserTile {
        state_icon: voice_status_icon(f, local_muted),
        ring_alpha: crate::ui::voice_panel::speaking_alpha(speaking || sb),
        soundboard: sb,
        background,
        video,
        aspect,
        loading,
        avatar,
        effect,
        badge,
    }
}

fn header_icon(app: &PhoenixApp, ch: Id, stage: bool) -> &'static str {
    phoenix_voice_ui::call_room::header_icon(app, ch, stage)
}

fn solo_tile(w: f32, h: f32, cx: &mut Context<PhoenixApp>) -> AnyElement {
    phoenix_voice_ui::call_header::solo_tile(w, h, |a, cx| a.stub(&crate::t!("call.choose_activity"), cx), cx)
}

impl phoenix_voice_ui::call_room::CallRoomHost for PhoenixApp {
    fn call_voice_control(&mut self, control: crate::voice::VoiceControl) {
        drop(self.backend.voice_control(control));
    }

    fn channel_locked(&self, ch: Id) -> bool {
        self.nav.extras.get(&ch).is_some_and(|e| e.locked)
    }
}

#[cfg(test)]
mod overlay_click_tests {
    use super::{participants_pill, tray_icon};
    use gpui::{Modifiers, div, point, prelude::*, px};
    use std::cell::Cell;
    use std::rc::Rc;

    #[derive(Default)]
    struct Hits {
        tile: Cell<u32>,
        tile_hover: Cell<bool>,
        pill: Cell<u32>,
        tray: Cell<u32>,
    }

    struct Scene(Rc<Hits>);

    impl gpui::Render for Scene {
        fn render(&mut self, _: &mut gpui::Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
            let (tile, hover, pill, tray) = (self.0.clone(), self.0.clone(), self.0.clone(), self.0.clone());
            div()
                .relative()
                .size(px(400.))
                .child(
                    div()
                        .id("tile")
                        .absolute()
                        .top_0()
                        .left_0()
                        .size(px(400.))
                        .on_hover(move |h, _, _| hover.tile_hover.set(*h))
                        .on_click(move |_, _, _| tile.tile.set(tile.tile.get() + 1)),
                )
                .child(
                    div().absolute().left_0().right_0().top(px(100.)).flex().justify_center().child(
                        div()
                            .debug_selector(|| "pill".into())
                            .child(participants_pill(false).on_click(move |_, _, _| pill.pill.set(pill.pill.get() + 1))),
                    ),
                )
                .child(
                    div().absolute().left(px(20.)).top(px(300.)).debug_selector(|| "tray".into()).child(
                        tray_icon("tray", super::named("members", 24., gpui::white()), "tray".into()).on_click(move |_, _, _| tray.tray.set(tray.tray.get() + 1)),
                    ),
                )
        }
    }

    #[gpui::test]
    fn clicks_on_floating_call_buttons_never_reach_the_tile_behind(cx: &mut gpui::TestAppContext) {
        let hits = Rc::new(Hits::default());
        let h = hits.clone();
        let (_, cx) = cx.add_window_view(move |_, _| Scene(h));
        cx.run_until_parked();
        let pill = cx.debug_bounds("pill").unwrap().center();
        cx.simulate_mouse_move(point(px(380.), px(20.)), None, Modifiers::none());
        assert!(hits.tile_hover.get());
        cx.simulate_mouse_move(pill, None, Modifiers::none());
        assert!(!hits.tile_hover.get());
        cx.simulate_click(pill, Modifiers::none());
        cx.simulate_click(pill, Modifiers::none());
        assert_eq!((hits.pill.get(), hits.tile.get()), (2, 0));
        let tray = cx.debug_bounds("tray").unwrap().center();
        cx.simulate_click(tray, Modifiers::none());
        assert_eq!((hits.tray.get(), hits.tile.get()), (1, 0));
        cx.simulate_click(point(px(380.), px(20.)), Modifiers::none());
        assert_eq!(hits.tile.get(), 1);
    }
}
