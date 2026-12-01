use crate::ui::tooltip::Tipped as _;
use std::cell::Cell;
use std::time::Duration;

use gpui::{AnyElement, Context, FontWeight, IntoElement, ParentElement, SharedString, Styled, Window, div, prelude::*};

use crate::app::PhoenixApp;
use crate::host::AppHost as _;
use crate::model::{ChannelKind, Id};
use crate::theme::{DEFAULT_AVATAR, c, generated::idx, tok, z};
use crate::ui::avatar;

pub use phoenix_voice_ui::call::*;
pub use phoenix_voice_ui::call_controls::*;
use phoenix_voice_ui::call_bar::bottom_controls;
use phoenix_voice_ui::call_layers::{LayerBox, focused_layer, grid_layer};
use phoenix_voice_ui::call_tile::{STREAM_MENU, StreamTile, TileBody, TileBox, TileHead, UserTile};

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
    static SPLIT_DRAG: Cell<bool> = const { Cell::new(false) };
    static SPLIT_TOP: Cell<f32> = const { Cell::new(0.) };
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

thread_local! {
    static LOBBY_BG: std::cell::RefCell<Option<std::sync::Arc<gpui::RenderImage>>> = const { std::cell::RefCell::new(None) };
}

fn lobby_bg() -> std::sync::Arc<gpui::RenderImage> {
    if let Some(img) = LOBBY_BG.with(|c| c.borrow().clone()) {
        return img;
    }
    let (w, h) = (320u32, 180u32);
    let mut out = image::RgbaImage::new(w, h);
    for (x, y, px) in out.enumerate_pixels_mut() {
        let [r, g, b] = lobby_bg_rgb((x as f32 + 0.5) / w as f32, (y as f32 + 0.5) / h as f32);
        *px = image::Rgba([b, g, r, 255]);
    }
    let arc = std::sync::Arc::new(gpui::RenderImage::new(vec![image::Frame::new(out)]));
    LOBBY_BG.with(|c| *c.borrow_mut() = Some(arc.clone()));
    arc
}

fn lobby_subtitle(names: &[String]) -> SharedString {
    match names {
        [] => crate::t!("call.lobby_empty"),
        [a] => crate::t!("call.lobby_one", a = a.as_str()),
        [a, b] => crate::t!("call.lobby_two", a = a.as_str(), b = b.as_str()),
        [a, b, rest @ ..] if rest.len() == 1 => crate::t!("call.lobby_many_one", a = a.as_str(), b = b.as_str(), n = 1),
        [a, b, rest @ ..] => crate::t!("call.lobby_many", a = a.as_str(), b = b.as_str(), n = rest.len()),
    }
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
    div()
        .id(SharedString::from(format!("lobby-tile-{}", user.0)))
        .w(z(160.))
        .h(z(90.))
        .flex_none()
        .rounded(z(8.))
        .overflow_hidden()
        .bg(tile_background(app, user, cx))
        .flex()
        .items_center()
        .justify_center()
        .child(crate::ui::voice_panel::speaking_deco_avatar(app.users.get(&user), 48. * zoom, false))
        .into_any_element()
}

fn render_lobby(app: &PhoenixApp, ch_id: Id, window: &mut Window, cx: &mut Context<PhoenixApp>) -> Option<AnyElement> {
    let ch = app.channels.get(&ch_id)?;
    let zoom = crate::theme::zoom();
    let name = crate::ui::dm_profile_panel::channel_name(app, ch);
    let names: Vec<String> = members(app, ch).iter().map(|&u| crate::ui::sidebar::voice_user_name(app, u).to_string()).collect();
    let preview: Vec<Id> = members(app, ch).iter().copied().take(5).collect();
    let can_connect = lobby_can_connect(app, ch_id);
    let tiles_el = (!preview.is_empty()).then(|| {
        let row = |slice: &[Id], cx: &mut Context<PhoenixApp>| {
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_center()
                .gap(z(8.))
                .children(slice.iter().map(|&u| lobby_tile(app, u, zoom, cx)))
        };
        let mut col = div().flex().flex_col().items_center().gap(z(8.)).mb(z(24.));
        if preview.len() <= 3 {
            col = col.child(row(&preview, cx));
        } else {
            col = col.child(row(&preview[..3], cx)).child(row(&preview[3..], cx));
        }
        col
    });

    let open = chat_open(ch_id);
    let header = div()
        .flex_none()
        .pt(z(8.))
        .pb(z(8.))
        .child(
            div()
                .h(z(33.))
                .px(z(24.))
                .flex()
                .items_center()
                .gap(z(10.))
                .child(named(header_icon(app, ch_id, false), 20., t(idx::CHANNEL_ICON)))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .text_size(z(16.))
                        .line_height(z(20.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(t(idx::TEXT_STRONG))
                        .text_ellipsis()
                        .child(crate::ui::emoji_text::label(name.clone(), 16.)),
                )
                .child(
                    div()
                        .id("lobby-chat")
                        .size(z(24.))
                        .rounded(z(8.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .tip(if open {
                            crate::t!("call.hide_chat")
                        } else {
                            crate::t!("call.show_chat")
                        })
                        .child(named(
                            "chat",
                            24.,
                            t(if open { idx::INTERACTIVE_TEXT_ACTIVE } else { idx::INTERACTIVE_TEXT_DEFAULT }),
                        ))
                        .on_click(cx.listener(move |_, _, _, cx| {
                            toggle_chat(ch_id);
                            cx.notify();
                        })),
                ),
        );

    let center = div()
        .flex_1()
        .min_h_0()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .px(z(24.))
        .children(tiles_el)
        .child(
            div()
                .my(z(8.))
                .max_w(gpui::relative(0.75))
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .text_size(z(28.))
                .line_height(z(34.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(t(idx::TEXT_STRONG))
                .child(crate::ui::emoji_text::label(name, 28.)),
        )
        .child(
            div()
                .text_size(z(14.))
                .line_height(z(20.))
                .text_color(t(idx::TEXT_DEFAULT))
                .child(lobby_subtitle(&names)),
        )
        .child(
            div()
                .id("lobby-join-voice")
                .mt(z(24.))
                .h(z(40.))
                .px(z(16.))
                .rounded(z(8.))
                .bg(t(idx::WHITE))
                .flex()
                .items_center()
                .justify_center()
                .text_size(z(16.))
                .line_height(z(20.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(gpui::rgba(0x060607ff))
                .when(!can_connect, |d| d.opacity(0.5))
                .when(can_connect, |d| {
                    d.cursor_pointer()
                        .hover(|s| s.bg(gpui::rgba(0xe3e5e8ff)))
                        .on_click(cx.listener(move |a, _, _, cx| lobby_join(a, ch_id, cx)))
                })
                .child(if can_connect { crate::t!("call.lobby_join") } else { crate::t!("call.lobby_locked") }),
        );

    let lobby = div()
        .id("voice-lobby")
        .relative()
        .flex_1()
        .min_w_0()
        .h_full()
        .overflow_hidden()
        .flex()
        .flex_col()
        .when(crate::theme::frame_borders(), |d| d.border_t_1().border_color(t(idx::APP_FRAME_BORDER)))
        .child(
            gpui::img(gpui::ImageSource::Render(lobby_bg()))
                .absolute()
                .inset_0()
                .size_full()
                .object_fit(gpui::ObjectFit::Fill),
        )
        .child(div().relative().size_full().flex().flex_col().child(header).child(center));

    let root = div()
        .relative()
        .flex_1()
        .min_w_0()
        .size_full()
        .overflow_hidden()
        .flex()
        .flex_row()
        .bg(c(tok(idx::BACKGROUND_BASE_LOWEST)))
        .child(lobby);

    Some(
        root.when(open, |d| {
            d.child(
                div()
                    .absolute()
                    .top_0()
                    .right_0()
                    .bottom_0()
                    .w(z(CHAT_W))
                    .flex()
                    .bg(c(tok(idx::BACKGROUND_BASE_LOWEST)))
                    .when(crate::theme::frame_borders(), |d| d.border_l_1().border_color(c(tok(idx::APP_FRAME_BORDER))))
                    .overflow_hidden()
                    .child(div().w(z(CHAT_W)).h_full().flex().flex_col().child(crate::ui::chat::render(app, window, cx, true))),
            )
        })
        .into_any_element(),
    )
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
        root.child(
            div()
                .w(z(CHAT_W))
                .flex_none()
                .min_w_0()
                .h_full()
                .flex()
                .bg(c(tok(idx::BACKGROUND_BASE_LOWEST)))
                .when(crate::theme::frame_borders(), |d| d.border_l_1().border_color(c(tok(idx::APP_FRAME_BORDER))))
                .overflow_hidden()
                .child(div().w(z(CHAT_W)).h_full().flex().flex_col().child(crate::ui::chat::render(app, window, cx, true))),
        )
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

fn voice_status_icon(f: crate::model::VoiceFlags, local_muted: bool) -> Option<(&'static str, bool)> {
    if f.server_deaf {
        Some(("headphones-deny", true))
    } else if f.server_mute || local_muted {
        Some(("mic-deny", true))
    } else if f.self_deaf {
        Some(("headphones-off", false))
    } else if f.self_mute {
        Some(("mic-off", false))
    } else {
        None
    }
}

fn voice_avatar(app: &PhoenixApp, user: Id, size: f32) -> AnyElement {
    let me = user == app.me.id;
    let mut f = crate::ui::voice_panel::flags(user);
    if me {
        f.self_mute = app.vc.mic_muted;
        f.self_deaf = app.vc.deafened;
    }
    let local_muted = !me && crate::voice::prefs::prefs().lock().user(user).muted;
    let muted = f.self_mute || f.server_mute;
    let deaf = f.self_deaf || f.server_deaf;
    let can_ring = !muted && !deaf && !local_muted;
    let sb = crate::voice::soundboard::is_user_playing(user);
    let active = can_ring && (app.voice.is_speaking(user) || sb);
    let ring_alpha = crate::ui::voice_panel::speaking_alpha(active);
    let ring_color = t(if sb { idx::BRAND_500 } else { idx::STATUS_SPEAKING });
    let status = voice_status_icon(f, local_muted);
    let (badge_box, badge_icon) = if size >= 72. { (24., 16.) } else { (16., 10.) };
    let cutout = c(tok(idx::BACKGROUND_SURFACE_HIGH));
    div()
        .id(SharedString::from(format!("dm-call-avatar-{}", user.0)))
        .relative()
        .mx(z(8.))
        .size(z(size))
        .flex_none()
        .rounded_full()
        .child(crate::ui::voice_panel::speaking_avatar(app.users.get(&user), size * crate::theme::zoom(), None, crate::ui::voice_panel::speaking_plays(active)))
        .when(ring_alpha > 0.001, |d| {
            d.child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded_full()
                    .opacity(ring_alpha)
                    .border(z(2.))
                    .border_color(ring_color)
                    .child(div().size_full().rounded_full().border(z(1.)).border_color(t(idx::BACKGROUND_BASE_LOWER))),
            )
        })
        .when(f.stream, |d| {
            d.child(
                div()
                    .absolute()
                    .top(z(-2.))
                    .right(z(-6.))
                    .h(z(16.))
                    .px(z(6.))
                    .rounded_full()
                    .bg(t(idx::BACKGROUND_FEEDBACK_NOTIFICATION))
                    .flex()
                    .items_center()
                    .text_size(z(10.))
                    .line_height(z(14.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(t(idx::WHITE))
                    .child(crate::t!("voice.live")),
            )
        })
        .when(f.video && !f.stream, |d| {
            d.child(
                div()
                    .absolute()
                    .top_0()
                    .right_0()
                    .size(z(badge_box))
                    .rounded_full()
                    .bg(t(idx::CONTROL_OVERLAY_SECONDARY_BACKGROUND_DEFAULT))
                    .border(z(2.))
                    .border_color(cutout)
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(glyph("icons/voice/camera.svg", badge_icon - 2., t(idx::WHITE))),
            )
        })
        .when_some(status, |d, (icon_name, _)| {
            d.child(
                div()
                    .absolute()
                    .bottom_0()
                    .right_0()
                    .size(z(badge_box))
                    .rounded_full()
                    .bg(t(idx::RED_400))
                    .border(z(2.))
                    .border_color(cutout)
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(named(icon_name, badge_icon, t(idx::WHITE))),
            )
        })
        .into_any_element()
}

fn split_handle(max: f32, cx: &mut Context<PhoenixApp>) -> impl IntoElement {
    use gpui::{Bounds, DispatchPhase, MouseButton, MouseMoveEvent, MouseUpEvent, Pixels, canvas};
    let weak = cx.entity().downgrade();
    let probe = canvas(
        |b: Bounds<Pixels>, _, _| SPLIT_TOP.with(|t| t.set(f32::from(b.origin.y))),
        move |_, _, window, _| {
            if !SPLIT_DRAG.with(Cell::get) {
                return;
            }
            let w1 = weak.clone();
            window.on_mouse_event(move |ev: &MouseMoveEvent, phase, _, cx| {
                if phase != DispatchPhase::Bubble || !SPLIT_DRAG.with(Cell::get) {
                    return;
                }
                let h = (f32::from(ev.position.y) - SPLIT_TOP.with(Cell::get)) / crate::theme::zoom();
                set_split_height(Some(h.min(max).max(SPLIT_MIN_H)), false);
                let _ = w1.update(cx, |_, cx| cx.notify());
            });
            let w2 = weak.clone();
            window.on_mouse_event(move |_: &MouseUpEvent, phase, _, cx| {
                if phase != DispatchPhase::Bubble || !SPLIT_DRAG.with(Cell::get) {
                    return;
                }
                SPLIT_DRAG.with(|d| d.set(false));
                set_split_height(current_split_height(), true);
                let _ = w2.update(cx, |_, cx| cx.notify());
            });
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full();
    div().absolute().top_0().left_0().size_full().child(probe).child(
        div()
            .id("dm-call-resize")
            .absolute()
            .left_0()
            .w_full()
            .bottom(z(-2.))
            .h(z(4.))
            .cursor_ns_resize()
            .on_mouse_down(MouseButton::Left, |_, _, cx| {
                SPLIT_DRAG.with(|d| d.set(true));
                cx.stop_propagation();
            }),
    )
}

fn popped_out(cx: &mut Context<PhoenixApp>) -> gpui::Stateful<gpui::Div> {
    div()
        .id("call-popped-out")
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(z(16.))
        .bg(t(idx::BLACK))
        .child(glyph(POPOUT, 40., t(idx::INTERACTIVE_TEXT_DEFAULT)))
        .child(
            div()
                .text_size(z(16.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(t(idx::TEXT_STRONG))
                .child(crate::t!("call.popped_out_notice")),
        )
        .child(
            div()
                .id("call-bring-back")
                .px(z(16.))
                .py(z(8.))
                .rounded(z(8.))
                .bg(t(idx::CONTROL_SECONDARY_BACKGROUND_DEFAULT))
                .hover(|s| s.bg(t(idx::CONTROL_SECONDARY_BACKGROUND_HOVER)))
                .text_size(z(14.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(t(idx::CONTROL_SECONDARY_TEXT_DEFAULT))
                .cursor_pointer()
                .child(crate::t!("call.return_main"))
                .on_click(cx.listener(|_, _, _, cx| {
                    cx.defer(crate::ui::call_popout::close);
                    cx.notify();
                })),
        )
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

pub fn stream_audio(owner: Id) -> crate::voice::prefs::StreamAudio {
    crate::voice::prefs::prefs().lock().stream(owner)
}

pub fn stream_slider(owner: Id) -> f32 {
    let s = stream_audio(owner);
    if s.muted { 0. } else { crate::voice::soundboard::perceptual(s.volume) / 200. }
}

pub fn set_stream_slider(owner: Id, frac: f32, save: bool) {
    let pct = (frac.clamp(0., 1.) * 200.).round();
    let volume = crate::voice::prefs::amplitude(pct) * 100.;
    crate::voice::prefs::update(
        move |p| {
            let s = p.streams.entry(owner.0).or_default();
            if pct > 0. {
                s.muted = false;
            }
            s.volume = volume;
        },
        save,
    );
}

pub fn toggle_stream_mute(owner: Id) {
    crate::voice::prefs::update(
        move |p| {
            let s = p.streams.entry(owner.0).or_default();
            s.muted = !s.muted;
        },
        true,
    );
}

pub fn participant_muted(user: Id, stream: bool) -> bool {
    if stream { stream_audio(user).muted } else { crate::voice::prefs::prefs().lock().user(user).muted }
}

pub fn participant_slider(user: Id, stream: bool) -> f32 {
    if stream {
        return stream_slider(user);
    }
    let u = crate::voice::prefs::prefs().lock().user(user);
    if u.muted { 0. } else { u.volume as f32 / 200. }
}

pub fn set_participant_slider(user: Id, stream: bool, frac: f32) {
    if stream {
        return set_stream_slider(user, frac, true);
    }
    let v = (frac.clamp(0., 1.) * 200.).round() as u32;
    crate::voice::prefs::update(
        move |p| {
            let u = p.users.entry(user.0).or_default();
            if v > 0 {
                u.muted = false;
            }
            u.volume = v;
        },
        true,
    );
}

pub fn toggle_participant_mute(user: Id, stream: bool) {
    if stream {
        return toggle_stream_mute(user);
    }
    crate::voice::prefs::update(
        move |p| {
            let u = p.users.entry(user.0).or_default();
            u.muted = !u.muted;
        },
        true,
    );
}

fn stream_menu(app: &PhoenixApp, cx: &mut Context<PhoenixApp>) -> Option<AnyElement> {
    use crate::ui::context_menu::{Dismiss, MenuItem};
    let (owner, pos) = STREAM_MENU.with(Cell::get)?;
    let key = stream_key(app, owner)?;
    let watching = app.voice.watching.contains(&key);
    let own = owner == app.me.id;
    let e = cx.entity();
    let dismiss: Dismiss = std::rc::Rc::new(move |_, cx| {
        STREAM_MENU.with(|m| m.set(None));
        e.update(cx, |_, cx| cx.notify());
    });
    let e = cx.entity();
    let k = key.clone();
    let watch_label = if own {
        crate::t!("call.stop_streaming")
    } else if watching {
        crate::t!("voice.stop_watching")
    } else {
        crate::t!("voice.watch_stream")
    };
    let mut items = vec![MenuItem::action(watch_label, None, move |_, _, cx| {
        let k = k.clone();
        e.update(cx, |a, cx| {
            let c = if own {
                crate::voice::VoiceControl::StopStream
            } else if watching {
                crate::voice::VoiceControl::StopWatching(k)
            } else {
                crate::voice::VoiceControl::WatchStream(k)
            };
            drop(a.backend.voice_control(c));
            cx.notify();
        });
    })];
    if watching && !own {
        let e = cx.entity();
        items.push(MenuItem::check(crate::t!("call.stream_menu_mute"), stream_audio(owner).muted, move |_, _, cx| {
            toggle_stream_mute(owner);
            e.update(cx, |_, cx| cx.notify());
        }));
        let vol = (stream_slider(owner) * 200.).round() as u32;
        items.push(MenuItem::Separator);
        items.push(MenuItem::Custom(
            div()
                .px(z(8.))
                .py(z(6.))
                .flex()
                .flex_col()
                .gap(z(8.))
                .child(div().text_size(z(14.)).font_weight(FontWeight::MEDIUM).text_color(t(idx::INTERACTIVE_TEXT_DEFAULT)).child(crate::t!("call.stream_volume")))
                .child(crate::ui::settings::voice::slider(
                    "stream-volume",
                    vol as f32 / 200.,
                    format!("{vol}%").into(),
                    None,
                    std::rc::Rc::new(move |_: &mut PhoenixApp, f: f32, done: bool, cx: &mut Context<PhoenixApp>| {
                        set_stream_slider(owner, f, done);
                        cx.notify();
                    }),
                    cx,
                ))
                .into_any_element(),
        ));
        let p = crate::voice::prefs::prefs().lock().clone();
        let e = cx.entity();
        items.push(MenuItem::Separator);
        items.push(MenuItem::Check {
            label: crate::t!("sp.vo.stream_att"),
            checked: p.attenuate_others,
            radio: false,
            subtext: Some(crate::t!("sp.vo.stream_att_d")),
            icon: None,
            danger: false,
            disabled: false,
            dot: None,
            on_click: std::rc::Rc::new(move |_, _, cx| {
                crate::voice::prefs::update(|p| p.attenuate_others = !p.attenuate_others, true);
                e.update(cx, |_, cx| cx.notify());
            }),
        });
        if p.attenuate_others {
            let force = p.attenuation;
            items.push(MenuItem::Custom(
                div()
                    .px(z(8.))
                    .py(z(6.))
                    .flex()
                    .flex_col()
                    .gap(z(8.))
                    .child(div().text_size(z(14.)).font_weight(FontWeight::MEDIUM).text_color(t(idx::INTERACTIVE_TEXT_DEFAULT)).child(crate::t!("sp.vo.stream_att_force")))
                    .child(crate::ui::settings::voice::slider(
                        "stream-attenuation",
                        force as f32 / 100.,
                        format!("{force}%").into(),
                        None,
                        std::rc::Rc::new(move |_: &mut PhoenixApp, f: f32, done: bool, cx: &mut Context<PhoenixApp>| {
                            let v = (f.clamp(0., 1.) * 100.).round() as _;
                            crate::voice::prefs::update(move |p| p.attenuation = v, done);
                            cx.notify();
                        }),
                        cx,
                    ))
                    .into_any_element(),
            ));
        }
    }
    if watching {
        items.push(MenuItem::Separator);
        items.push(MenuItem::action(crate::t!("call.fullscreen"), None, move |_, w, _| {
            set_focus(Focus::Tile(owner, true));
            w.toggle_fullscreen();
        }));
    }
    Some(crate::ui::context_menu::render(pos, items, dismiss))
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

fn header_icon(app: &PhoenixApp, ch: Id, stage: bool) -> &'static str {
    let locked = app.nav.extras.get(&ch).is_some_and(|e| e.locked);
    match (stage, locked) {
        (true, true) => "stage-lock",
        (true, false) => "stage",
        (false, true) => "voice-lock",
        (false, false) => "speaker",
    }
}

fn top_bar(app: &PhoenixApp, name: SharedString, selected: Option<(Id, bool)>, cx: &mut Context<PhoenixApp>) -> impl IntoElement {
    let chat_ch = app.vc.voice_channel.unwrap_or(Id(0));
    let open = chat_open(chat_ch);
    let streamer = selected.filter(|s| s.1).map(|s| s.0);
    let stage = app.vc.voice_channel.filter(|c| crate::ui::stage::stage_channel(app, *c).is_some());
    div()
        .h(z(33.))
        .flex_none()
        .px(z(24.))
        .flex()
        .items_center()
        .gap(z(10.))
        .children(app.vc.voice_channel.map(|ch| named(header_icon(app, ch, stage.is_some()), 20., t(idx::CHANNEL_ICON))))
        .child(
            div()
                .when(stage.is_none() && streamer.is_none(), |d| d.flex_1())
                .min_w_0()
                .text_size(z(16.))
                .line_height(z(20.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(t(idx::TEXT_STRONG))
                .text_ellipsis()
                .child(name),
        )
        .when_some(streamer.filter(|_| stage.is_none()), |d, owner| d.child(header_stream_title(app, owner)).child(div().flex_1()))
        .when_some(stage, |d, ch| {
            d.children(crate::ui::stage::header_summary(app, ch))
                .children(crate::ui::stage::header_topic(app, ch, cx))
                .child(div().flex_1())
        })
        .child(
            div()
                .flex()
                .items_center()
                .gap(z(20.))
                .children(stage.and_then(|ch| crate::ui::stage::audience_toggle(app, ch, cx)))
                .children(streamer.and_then(|o| header_viewers(app, o)))
                .children(streamer.and_then(|o| header_warning(app, o)))
                .children(streamer.map(|o| live_indicator(app, o)))
                .child(
                    div()
                        .id("call-chat")
                        .occlude()
                        .size(z(24.))
                        .rounded(z(8.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .tip(if open {
                            crate::t!("call.hide_chat")
                        } else {
                            crate::t!("call.show_chat")
                        })
                        .child(named(
                            "chat",
                            24.,
                            t(if open { idx::INTERACTIVE_TEXT_ACTIVE } else { idx::INTERACTIVE_TEXT_DEFAULT }),
                        ))
                        .on_click(cx.listener(move |_, _, _, cx| {
                            toggle_chat(chat_ch);
                            cx.notify();
                        })),
                ),
        )
}

fn header_stream_title(app: &PhoenixApp, owner: Id) -> impl IntoElement {
    let name = crate::ui::sidebar::voice_user_name(app, owner);
    div()
        .flex_none()
        .min_w_0()
        .flex()
        .flex_row()
        .items_center()
        .justify_center()
        .gap(z(10.))
        .mr(z(10.))
        .overflow_hidden()
        .child(
            div()
                .flex_none()
                .mx(z(4.))
                .size(z(4.))
                .bg(t(idx::PRIMARY_700))
                .child(div().size_full().rounded_full().bg(gpui::rgba(HEADER_DOT))),
        )
        .child(div().flex_none().child(avatar(app.users.get(&owner), 24. * crate::theme::zoom())))
        .child(
            div()
                .min_w_0()
                .text_size(z(16.))
                .line_height(z(20.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(t(idx::TEXT_STRONG))
                .text_ellipsis()
                .whitespace_nowrap()
                .child(crate::t!("call.stream_title", u = name)),
        )
}

const HEADER_DOT: u32 = 0x97979f3d;
fn header_viewers(app: &PhoenixApp, owner: Id) -> Option<AnyElement> {
    let key = stream_key(app, owner)?;
    let users: Vec<&crate::model::User> = crate::voice::call::stream_meta(&key)?.viewers.iter().filter_map(|v| app.users.get(&Id(*v))).collect();
    if users.is_empty() {
        return None;
    }
    let (shown, overflow) = visible_viewers(users.len());
    let names: Vec<String> = users.iter().map(|u| crate::ui::sidebar::voice_user_name(app, u.id).to_string()).collect();
    Some(
        div()
            .flex()
            .flex_none()
            .items_center()
            .relative()
            .tip_side(format!("{}\n{}", crate::t!("call.stream_viewers", n = users.len()), names.join("\n")), crate::ui::tooltip::Side::Bottom)
            .children(users.iter().take(shown).map(|u| div().flex_none().ml(z(-2.)).child(avatar(Some(*u), 24. * crate::theme::zoom()))))
            .children(overflow.map(|n| {
                div()
                    .flex_none()
                    .ml(z(-4.))
                    .size(z(25.))
                    .rounded(z(15.))
                    .bg(t(idx::PRIMARY_600))
                    .shadow(vec![gpui::BoxShadow {
                        color: t(idx::BLACK),
                        offset: gpui::point(z(-1.), z(0.)),
                        blur_radius: z(0.),
                        spread_radius: z(1.),
                        inset: false,
                    }])
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(z(12.))
                    .font_weight(FontWeight::BOLD)
                    .letter_spacing(z(0.5))
                    .text_color(t(idx::PRIMARY_300))
                    .child(format!("+{n}"))
            }))
            .into_any_element(),
    )
}

fn header_warning(app: &PhoenixApp, owner: Id) -> Option<AnyElement> {
    if owner == app.me.id || !crate::voice::call::stream_view_low_fps(owner.0) {
        return None;
    }
    let text = format!("{} {}", crate::t!("call.warn_view_quality"), crate::t!("call.warn_code", n = STREAM_VIEW_LOW_FPS_CODE));
    Some(div().relative().flex_none().size(z(20.)).tip_side(text, crate::ui::tooltip::Side::Bottom).child(named("warning", 20., t(idx::INTERACTIVE_TEXT_DEFAULT))).into_any_element())
}

const STREAM_VIEW_LOW_FPS_CODE: u32 = 2002;

pub fn premium_quality(q: crate::voice::call::StreamQuality) -> bool {
    q.fps > 30 || q.height.is_none_or(|h| h > 720)
}

pub fn quality_label(q: crate::voice::call::StreamQuality) -> (SharedString, SharedString) {
    let res = match q.height {
        Some(h) => crate::t!("call.quality_res", n = h),
        None => crate::t!("call.quality_source"),
    };
    (res, crate::t!("call.quality_fps", n = q.fps))
}

fn live_indicator(app: &PhoenixApp, owner: Id) -> AnyElement {
    let quality = crate::voice::call::stream_quality(owner.0, app.me.id.0);
    let reduced = owner != app.me.id && crate::voice::call::stream_view_low_fps(owner.0);
    let pill = |d: gpui::Div| d.h(z(16.)).px(z(6.)).flex().items_center().text_size(z(14.)).line_height(z(15.)).font_weight(FontWeight::SEMIBOLD).text_color(t(idx::WHITE));
    let live = pill(div()).bg(t(idx::STATUS_DANGER)).map(|d| if quality.is_some() { d.rounded_r(z(16.)) } else { d.rounded(z(16.)) }).child(crate::t!("voice.live").to_uppercase());
    div()
        .flex()
        .flex_none()
        .items_center()
        .overflow_hidden()
        .children(quality.map(|q| {
            let premium = premium_quality(q);
            let (res, fps) = quality_label(q);
            let tip = if reduced {
                crate::t!("call.quality_reduced")
            } else if premium {
                crate::t!("call.quality_nitro")
            } else {
                crate::t!("call.quality")
            };
            let fg = t(if reduced { idx::PRIMARY_300 } else { idx::WHITE });
            pill(div())
                .relative()
                .bg(t(idx::PRIMARY_500))
                .rounded_l(z(16.))
                .text_color(fg)
                .tip_side(tip, crate::ui::tooltip::Side::Bottom)
                .when(premium, |d| d.child(div().flex_none().mr(z(4.)).child(named("nitro", 14., fg))))
                .child(div().mr(z(4.)).child(res))
                .child(fps)
        }))
        .child(live)
        .into_any_element()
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

const SOLO_ART: &str = "https://discord.com/assets/664390de11a80444.svg";

fn solo_button(id: &'static str, icon: &str, label: SharedString) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .flex_none()
        .rounded(z(8.))
        .border_1()
        .border_color(t(idx::CONTROL_SECONDARY_BORDER_DEFAULT))
        .bg(t(idx::CONTROL_SECONDARY_BACKGROUND_DEFAULT))
        .hover(|s| s.bg(t(idx::CONTROL_SECONDARY_BACKGROUND_HOVER)))
        .px(z(15.))
        .py(z(7.))
        .flex()
        .items_center()
        .gap(z(4.))
        .cursor_pointer()
        .text_color(t(idx::CONTROL_SECONDARY_TEXT_DEFAULT))
        .text_size(z(16.))
        .line_height(z(20.))
        .font_weight(FontWeight::MEDIUM)
        .child(named(icon, 20., t(idx::CONTROL_SECONDARY_TEXT_DEFAULT)))
        .child(label)
}

thread_local! {
    static SOLO_VEILS: std::cell::RefCell<std::collections::HashMap<u32, std::sync::Arc<gpui::RenderImage>>> = Default::default();
}

fn solo_veil(rgb: u32) -> std::sync::Arc<gpui::RenderImage> {
    if let Some(v) = SOLO_VEILS.with(|m| m.borrow().get(&rgb).cloned()) {
        return v;
    }
    let (w, h) = (320u32, 180u32);
    let [r, g, b] = [(rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8];
    let mut out = image::RgbaImage::new(w, h);
    for (x, y, px) in out.enumerate_pixels_mut() {
        let a = solo_veil_alpha((x as f32 + 0.5) / w as f32, (y as f32 + 0.5) / h as f32);
        *px = image::Rgba([b, g, r, (a * 255.).round() as u8]);
    }
    let arc = std::sync::Arc::new(gpui::RenderImage::new(vec![image::Frame::new(out)]));
    SOLO_VEILS.with(|m| m.borrow_mut().insert(rgb, arc.clone()));
    arc
}

fn solo_tile(w: f32, h: f32, cx: &mut Context<PhoenixApp>) -> AnyElement {
    let lower = t(idx::BACKGROUND_BASE_LOWER);
    div()
        .relative()
        .w(z(w))
        .h(z(h))
        .flex_none()
        .rounded(z(8.))
        .overflow_hidden()
        .bg(lower)
        .child(div().absolute().inset_0().rounded(z(8.)).bg(gpui::linear_gradient(
            270.,
            gpui::linear_color_stop(t(idx::BACKGROUND_TILE_GRADIENT_PINK_END), 0.),
            gpui::linear_color_stop(t(idx::BACKGROUND_TILE_GRADIENT_PINK_START), 0.8),
        )))
        .child(
            gpui::img(gpui::ImageSource::Render(solo_veil(crate::theme::resolve(tok(idx::BACKGROUND_BASE_LOWER)) >> 8)))
                .absolute()
                .inset_0()
                .size_full()
                .rounded(z(8.))
                .object_fit(gpui::ObjectFit::Fill),
        )
        .child(
            div()
                .absolute()
                .inset_0()
                .p(z(16.))
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .child(gpui::img(SOLO_ART).w(z(400f32.min((w - 32.).max(0.)))).h(z(210f32.min((h - 32. - 40. - 24.).max(0.)))).mb(z(24.)))
                .child(
                    div()
                        .flex()
                        .gap(z(8.))
                        .child(solo_button("call-solo-invite", "invite", crate::t!("call.invite_voice")).on_click(cx.listener(|a, _, _, cx| a.invite_to_voice(cx))))
                        .child(solo_button("call-solo-activity", "apps", crate::t!("call.choose_activity")).on_click(cx.listener(|a, _, _, cx| a.stub(&crate::t!("call.choose_activity"), cx)))),
                ),
        )
        .into_any_element()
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

#[cfg(test)]
mod tests {
    #[test]
    fn stream_header_quality_follows_the_client() {
        use super::premium_quality;
        use crate::voice::call::StreamQuality;
        assert!(!premium_quality(StreamQuality { height: Some(720), fps: 30 }));
        assert!(premium_quality(StreamQuality { height: Some(1080), fps: 30 }));
        assert!(premium_quality(StreamQuality { height: Some(720), fps: 60 }));
        assert!(premium_quality(StreamQuality { height: None, fps: 15 }));
    }

    #[test]
    fn voice_status_icon_follows_client_priority() {
        use crate::model::VoiceFlags;
        assert_eq!(super::voice_status_icon(VoiceFlags::default(), false), None);
        assert_eq!(super::voice_status_icon(VoiceFlags { self_mute: true, ..Default::default() }, false), Some(("mic-off", false)));
        assert_eq!(super::voice_status_icon(VoiceFlags { self_deaf: true, self_mute: true, ..Default::default() }, false), Some(("headphones-off", false)));
        assert_eq!(super::voice_status_icon(VoiceFlags { server_mute: true, self_deaf: true, ..Default::default() }, false), Some(("mic-deny", true)));
        assert_eq!(super::voice_status_icon(VoiceFlags { server_deaf: true, server_mute: true, ..Default::default() }, false), Some(("headphones-deny", true)));
        assert_eq!(super::voice_status_icon(VoiceFlags::default(), true), Some(("mic-deny", true)));
    }

    #[test]
    fn lobby_subtitle_formats_participant_counts() {
        assert!(!super::lobby_subtitle(&[]).is_empty());
        assert!(super::lobby_subtitle(&["Alice".into()]).contains("Alice"));
        let two = super::lobby_subtitle(&["Alice".into(), "Bob".into()]);
        assert!(two.contains("Alice") && two.contains("Bob"));
        let four = super::lobby_subtitle(&["Alice".into(), "Bob".into(), "Carl".into(), "Dan".into()]);
        assert!(four.contains("Alice") && four.contains("Bob") && four.contains('2'));
    }
}
