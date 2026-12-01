use crate::theme::{generated::idx, tok, z};
use crate::automation::Tag as _;
use gpui::{
    AnyElement, Context, Div, IntoElement, ParentElement, Pixels, Point, SharedString, Styled,
    Window, div, prelude::*, px,
};
use gpui_component::input::{InputEvent, InputState};

pub use phoenix_profile_ui::parts::*;
pub use phoenix_profile_ui::roles::role_dot;
use phoenix_profile_ui::roles::{RolesHost as _, roles_block};
pub(crate) use phoenix_profile_ui::sections::{member_since_row, wishlist_panel};
use phoenix_profile_ui::card::{self, CardHost};
pub use phoenix_profile_ui::header::*;
use phoenix_profile_ui::sections::{SectionsHost, connections_section, mutual_row};

use crate::{
    app::PhoenixApp,
    model::Id,
    presence::{Popout, Profile, format_date, status_label},
    theme::c,
    ui::status_picker,
};

impl PhoenixApp {
    pub fn open_profile(
        &mut self,
        user: Id,
        guild: Option<Id>,
        at: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        crate::ui::profile_toolbar::reset();
        phoenix_profile_ui::role_picker::close();
        if self.people.popout.as_ref().is_some_and(|p| p.user == user) {
            self.people.popout = None;
            cx.notify();
            return;
        }
        let note = cx.new(|cx| InputState::new(window, cx).placeholder(crate::t!("profile.note_placeholder")));
        let sub = cx.subscribe_in(&note, window, move |this, input, ev: &InputEvent, _, cx| {
            if matches!(ev, InputEvent::Blur | InputEvent::PressEnter { .. }) {
                let text = input.read(cx).value().to_string();
                crate::ui::profile_note::save_note(this, user, text, cx);
            }
        });
        self.people.status_picker = false;
        let anchor = row_anchor(user).filter(|b| b.contains(&at));
        self.people.popout = Some(Popout { user, guild, at, anchor, note: note.clone(), _sub: sub });
        let backend = self.backend.clone();
        cx.spawn_in(window, async move |this, cx| {
            let mut got = None;
            for attempt in 0..PROFILE_ATTEMPTS {
                match backend.user_profile(user, profile_attempt_guild(guild, attempt)).await {
                    Ok(p) => {
                        got = Some(p);
                        break;
                    }
                    Err(e) => {
                        tracing::warn!("profile {} attempt {}: {}", user.0, attempt + 1, e.0);
                        cx.background_executor().timer(std::time::Duration::from_millis(700 * (attempt as u64 + 1))).await;
                    }
                }
            }
            let _ = this.update_in(cx, |a, window, cx| {
                let p = match got {
                    Some(p) => p,
                    None if a.people.profiles.contains_key(&user) => return,
                    None => Profile { user, ..Default::default() },
                };
                note.update(cx, |n, cx| n.set_value(p.note.to_string(), window, cx));
                a.people.profiles.insert(user, p);
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub fn open_profile_modal(&mut self, user: Id, cx: &mut Context<Self>) {
        self.open_profile_modal_at(user, TAB_BOARD, cx);
    }

    pub fn open_profile_modal_at(&mut self, user: Id, tab: u8, cx: &mut Context<Self>) {
        crate::ui::profile_toolbar::reset();
        self.people.popout = None;
        if user == self.me.id {
            self.people.close_overlays();
            let tab = match tab {
                TAB_BOARD => 0,
                TAB_WISHLIST => 2,
                _ => 1,
            };
            crate::ui::settings::profile_editor::open_modal(self, self.sel.guild, tab, cx);
            return;
        }
        set_modal_tab(tab);
        crate::ui::profile_bot::set_tab(if tab == TAB_SERVERS { crate::ui::profile_bot::TAB_SERVERS } else { crate::ui::profile_bot::TAB_BIO });
        self.people.modal = Some(user);
        crate::ui::dm_profile_panel::ensure_profile(self, user, cx);
        cx.notify();
    }

    pub fn message_user(&mut self, user: Id, cx: &mut Context<Self>) {
        self.people.close_overlays();
        let fut = self.backend.open_dm(user);
        cx.spawn(async move |this, cx| {
            let Ok(ch) = fut.await else { return };
            let _ = this.update(cx, |a, cx| a.select_channel(ch, cx));
        })
        .detach();
        cx.notify();
    }
}

pub fn overlays(app: &PhoenixApp, window: &mut Window, cx: &mut Context<PhoenixApp>) -> Vec<AnyElement> {
    let mut out: Vec<AnyElement> = crate::ui::user_menu::render(app, cx).into_iter().collect();
    let widget_menu = crate::ui::profile_board::menu();
    let stream_menu = crate::ui::voice_row::stream_menu(cx.entity());
    out.extend(crate::ui::nav_menus::render(app, cx));
    out.extend(crate::ui::thread_menu::render(app, cx));
    out.extend(crate::ui::extra_menus::render(app, cx));
    if !app.people.any_overlay() {
        return out;
    }
    let dim = app.people.modal.is_some();
    out.push(
        div()
            .id("people-backdrop")
            .absolute()
            .inset_0()
            .when(dim, |d| d.bg(c(tok(idx::BACKGROUND_SCRIM))))
            .on_mouse_down(
                gpui::MouseButton::Left,
                cx.listener(|a, _, _, cx| {
                    a.people.close_overlays();
                    cx.notify();
                }),
            )
            .into_any_element(),
    );
    let vp = window.viewport_size();
    if let Some(p) = &app.people.popout {
        let (x, y) = popout_origin(p.at, p.anchor);
        out.push(
            gpui::anchored()
                .position(gpui::point(x, y))
                .snap_to_window_with_margin(px(POPOUT_EDGE))
                .child(crate::ui::popout_motion::popout(
                    gpui::ElementId::NamedInteger("profile-popout-pt".into(), p.user.0),
                    crate::ui::popout_motion::Kind::Translate,
                    crate::ui::popout_motion::side_of(f32::from(p.at.x), f32::from(x)),
                    div()
                        .id("profile-popout")
                        .tag(|| "user-popout".into())
                        .w(px(POPOUT_W + if app.people.profiles.get(&p.user).is_some_and(|x| x.theme.is_some()) { 4. } else { 0. }))
                        .max_h(vp.height - px(20.))
                        .flex()
                        .flex_col()
                        .occlude()
                        .child(popout_card(app, p.user, p.guild, Some(&p.note), cx)),
                ))
                .into_any_element(),
        );
    }
    if let Some(u) = app.people.modal.filter(|u| app.users.get(u).is_some_and(|u| u.bot)) {
        let w = px(crate::ui::profile_bot::W).min(vp.width);
        let h = px(crate::ui::profile_bot::height(f32::from(vp.height)));
        out.push(crate::ui::popout_motion::modal_card(
            "profile-modal",
            div()
                .id("profile-modal")
                .absolute()
                .left(((vp.width - w) / 2.).max(px(0.)))
                .top(((vp.height - h) / 2.).max(px(0.)))
                .w(w)
                .h(h)
                .occlude()
                .child(crate::ui::profile_bot::card(app, u, app.sel.guild, vp, cx)),
        ));
    } else if let Some(u) = app.people.modal {
        crate::ui::dm_profile_panel::ensure_profile(app, u, cx);
        let b = modal_box(f32::from(vp.width), f32::from(vp.height), false);
        let (w, h) = (px(b.w), px(b.h));
        out.push(crate::ui::popout_motion::modal_card(
            "profile-modal",
            div()
                .id("profile-modal")
                .absolute()
                .left(((vp.width - w) / 2.).max(px(0.)))
                .top(((vp.height - h) / 2.).max(px(0.)))
                .w(w)
                .h(h)
                .occlude()
                .child(modal_card(app, u, app.sel.guild, vp, cx)),
        ));
    }
    if app.people.status_picker {
        out.push(status_picker::render(app, window, cx));
    }
    out.extend(widget_menu);
    out.extend(stream_menu);
    out
}

fn note_section(p: &Profile, uid: Id, cx: &mut Context<PhoenixApp>) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(z(8.))
        .child(section_heading(crate::t!("profile.note_title")))
        .child(crate::ui::profile_note::modal_note(p.note.clone(), uid, crate::ui::profile_note::NoteLook::Modal, cx))
}

pub(crate) fn roles_section(app: &PhoenixApp, guild: Option<Id>, uid: Id, cx: &mut Context<PhoenixApp>) -> Option<Div> {
    let roles = info(app, uid, guild).roles;
    (guild.is_some() && !roles.is_empty()).then(|| {
        div()
            .flex()
            .flex_col()
            .gap(z(4.))
            .child(section_heading(if roles.len() == 1 { crate::t!("profile.role") } else { crate::t!("profile.roles") }))
            .child(roles_block(app, guild, uid, roles, true, cx))
    })
}

pub(crate) fn banner_buttons(app: &PhoenixApp, uid: Id, guild: Option<Id>, end: f32, cx: &mut Context<PhoenixApp>) -> Div {
    let friend_btn = crate::ui::profile_toolbar::relationship_button(app, uid, cx);
    let more = (uid != app.me.id).then(|| {
        banner_button(("profile-more", uid.0), "chat/more").tooltip(crate::ui::tooltip::tip(crate::t!("profile.more"))).on_click(cx.listener(
            move |_, ev: &gpui::ClickEvent, w, cx| {
                crate::ui::extra_menus::open(crate::ui::extra_menus::Target::ProfileOverflow { user: uid, guild }, ev.position(), w);
                cx.notify();
            },
        ))
    });
    let mod_view = (uid != app.me.id && mod_view_allowed(app, guild)).then(|| {
        banner_button(("profile-mod-view", uid.0), "moderation")
            .tooltip(crate::ui::tooltip::tip(crate::t!("profile.open_mod_view")))
            .on_click(cx.listener(move |a, _, _, cx| {
                if let Some(g) = guild {
                    a.open_mod_view(g, uid, cx);
                }
            }))
    });
    div().absolute().right(z(end)).top(z(8.)).flex().gap(z(8.)).children(mod_view).children(friend_btn).children(more)
}

fn popout_card(
    app: &PhoenixApp,
    uid: Id,
    guild: Option<Id>,
    note: Option<&gpui::Entity<InputState>>,
    cx: &mut Context<PhoenixApp>,
) -> Div {
    let theme = app.people.profiles.get(&uid).and_then(|p| p.theme);
    crate::ui::profile_theme::scoped(theme, || popout_card_inner(app, uid, guild, note, cx))
}

fn popout_card_inner(
    app: &PhoenixApp,
    uid: Id,
    guild: Option<Id>,
    _note: Option<&gpui::Entity<InputState>>,
    cx: &mut Context<PhoenixApp>,
) -> Div {
    ensure_avatar_colour(app, uid, cx);
    let i = info(app, uid, guild);
    let bot = i.user.as_deref().is_some_and(|u| u.bot);
    let theme = i.prof.and_then(|p| p.theme);
    let bg = theme.map(|t| crate::ui::profile_theme::composite(t, t.0)).unwrap_or(tok(idx::BACKGROUND_SURFACE_HIGH));
    let e = cx.entity();
    let header = div()
        .relative()
        .flex_none()
        .min_h(z(105. + 35.))
        .child(banner::<PhoenixApp>(&i, 105., if theme.is_some() { 6. } else { 8. }))
        .child(
            div()
                .id(("profile-avatar", uid.0))
                .absolute()
                .left(z(10.))
                .top(z(55.))
                .cursor_pointer()
                .on_click(card::open_profile_click(e.clone(), uid))
                .child(avatar_block::<PhoenixApp>(&i, 80., 6., bg)),
        )
        .children(
            crate::ui::profile_toolbar::status(app, uid, guild, crate::ui::profile_toolbar::Layout::Popout, theme.is_some(), i.custom.clone(), cx)
                .map(|s| div().absolute().left(z(105.)).top(z(98.)).child(s)),
        );

    let mut body = div()
        .id(("profile-body", uid.0))
        .flex()
        .flex_col()
        .gap(z(12.))
        .pt(z(4.))
        .pl(z(16.))
        .pr(z(16.))
        .pb(z(8.))
        .min_h_0()
        .overflow_y_scroll()
        .track_scroll(&crate::ui::chat::scrollbar::handle("profile-popout-body"))
        .child(
            div()
                .id(("profile-name", uid.0))
                .cursor_pointer()
                .on_click(card::open_profile_click(e.clone(), uid))
                .child(name_block_clickable::<PhoenixApp>(
                    &i,
                    false,
                    (uid != app.me.id && !app.prefs.local.streamer_hides_info()).then(|| crate::ui::profile_note::note_button(uid, i.prof.map(|p| p.note.clone()), cx)),
                    true,
                    Some(cx.entity()),
                )),
        );
    if uid == app.me.id {
        body = body.child(card::muted_note(status_label(i.presence)));
    }
    if crate::ui::profile_note::shown(crate::ui::profile_note::Surface::Popout, uid == app.me.id, crate::ui::profile_note::editing(uid).is_some(), app.prefs.local.streamer_hides_info()) {
        body = body.children(crate::ui::profile_note::note_section(i.prof.map(|p| p.note.clone()), uid, cx));
    }
    match i.prof {
        None => {
            body = body.child(card::muted_note(crate::t!("profile.loading")));
        }
        Some(p) => {
            if uid != app.me.id {
                body = body.children(mutuals_row(p, uid, app, &cx.entity()));
            }
            if !p.bio.is_empty() {
                body = body.child(bio_block::<PhoenixApp>(p.bio.clone(), true, Some((uid, e.clone()))));
            }
        }
    }
    let board = crate::ui::profile_board::get(app, uid, cx);
    if uid != app.me.id
        && let Some(row) = crate::ui::profile_board::new_wishlist_row(board.new_wishlist_items())
    {
        let e_wish = e.clone();
        body = body.child(row.on_click(move |_, _, cx| e_wish.update(cx, |a, cx| a.open_profile_modal_at(uid, TAB_WISHLIST, cx))));
    }
    if board.widgets.is_empty()
        && let Some(crumb) = crate::ui::profile_games::breadcrumb(&board.games, theme.is_some())
    {
        let e_crumb = e.clone();
        body = body.child(crumb.on_click(move |_, _, cx| e_crumb.update(cx, |a, cx| a.open_profile_modal(uid, cx))));
    }
    if let Some(w) = board.widgets.first() {
        let col = crate::ui::settings::profile_widgets::WidgetColors {
            strong: c(tok(idx::TEXT_STRONG)),
            muted: c(tok(idx::TEXT_MUTED)),
            card: c(tok(idx::USER_PROFILE_OVERLAY_BACKGROUND)),
            more: false,
        };
        body = body.child(crate::ui::settings::profile_widgets::render_compact(w, &col));
    }
    let offline = matches!(i.presence, crate::model::Presence::Offline);
    let voice_here = guild.is_none_or(|g| app.channels.values().any(|c| c.guild == Some(g) && c.voice_users.contains(&uid)));
    let mut cards: Vec<AnyElement> = Vec::new();
    if !offline {
        let live = voice_here.then(|| crate::ui::voice_row::stream_activity_card(app, uid, cx.entity(), cx)).flatten();
        let streaming = live.is_some();
        cards.extend(live);
        let acts = crate::ui::dm_profile_panel::live_activities(i.acts);
        let voice_activity = acts.iter().any(|a| a.is_embedded());
        for (n, a) in acts.into_iter().enumerate() {
            cards.extend(crate::ui::dm_profile_panel::activity_card(app, a, n, bot, uid, false, cx));
        }
        if voice_here && !streaming && !voice_activity {
            cards.extend(crate::ui::voice_row::voice_activity_card(app, uid, cx.entity()));
        }
    }
    if let Some(s) = crate::ui::dm_profile_panel::stack(cards, uid, cx.entity()) {
        body = body.child(div().pb(z(8.)).child(s));
    }
    if guild.is_some_and(|g| !i.roles.is_empty() || app.can_manage_roles(g)) {
        body = body.child(roles_block(app, guild, uid, i.roles.clone(), false, cx));
    }

    let footer = if uid == app.me.id { Some(card::popout_footer_column(crate::ui::profile_toolbar::edit_profile_button(uid, guild, cx))) } else { None };
    let footer = footer.or_else(|| crate::ui::profile_toolbar::can_dm(app, uid, guild).then(|| card::popout_message_bar(uid, i.display.clone(), e.clone())));

    let (fx_sku, frame_sku) = i.prof.map(|p| (p.effect_sku, p.frame_sku)).unwrap_or_default();
    let effect = fx_sku.and_then(|s| crate::ui::profile_fx::product(app, s, cx)).and_then(|c| crate::ui::profile_fx::effect(app, &c, 300., cx));
    let frame = frame_sku.and_then(|s| crate::ui::profile_fx::product(app, s, cx)).and_then(|c| c.frame);
    let body = crate::ui::chat::scrollbar::host(crate::ui::chat::scrollbar::Bar::ThinFade).min_h_0().child(body).children(crate::ui::chat::scrollbar::bar_for("profile-popout-body", crate::ui::chat::scrollbar::Bar::ThinFade));
    let inner = div().flex().flex_col().gap(z(8.)).pb(z(4.)).min_h_0().child(header).child(body).children(footer);
    let card = card::popout_shell(theme, bg, inner, effect)
        .children((uid != app.me.id).then(|| banner_buttons(app, uid, guild, 12., cx)))
        .children(crate::ui::profile_toolbar::scrim(uid, crate::ui::profile_toolbar::Layout::Popout))
        .children(crate::ui::profile_toolbar::toast(uid, 105.));
    let frame_w = if theme.is_some() { 304. } else { 300. };
    match frame {
        None => card,
        Some(f) => card::popout_framed(card, crate::ui::profile_fx::frame(&f, frame_w, false, cx), crate::ui::profile_fx::frame(&f, frame_w, true, cx)),
    }
}

thread_local! {
    static RECENT: std::cell::RefCell<std::collections::HashMap<Id, Vec<crate::ui::settings::profile_activity::RecentGame>>> = Default::default();
    static RECENT_REQUESTS: std::cell::RefCell<std::collections::HashSet<Id>> = Default::default();
}

fn recent_games(app: &PhoenixApp, uid: Id, cx: &mut Context<PhoenixApp>) -> Vec<crate::ui::settings::profile_activity::RecentGame> {
    if let Some(r) = RECENT.with(|m| m.borrow().get(&uid).cloned()) {
        return r;
    }
    if RECENT_REQUESTS.with(|r| r.borrow_mut().insert(uid)) {
        let fut = app.backend.recent_activity(uid);
        cx.spawn(async move |this, cx| {
            let games = fut.await.unwrap_or_default();
            RECENT.with(|m| m.borrow_mut().insert(uid, games));
            let _ = this.update(cx, |_, cx| cx.notify());
        })
        .detach();
    }
    Vec::new()
}

fn panel_is_empty_activity(i: &Info, offline: bool, app: &PhoenixApp, uid: Id) -> bool {
    (offline || i.acts.is_empty()) && crate::ui::profile_voice::voice_channel_of(app, uid).is_none()
}

pub use phoenix_profile_ui::card::{TAB_BOARD, TAB_FRIENDS, TAB_SERVERS, TAB_WISHLIST, set_modal_tab};

fn modal_card(app: &PhoenixApp, uid: Id, guild: Option<Id>, vp: gpui::Size<Pixels>, cx: &mut Context<PhoenixApp>) -> Div {
    let theme = app.people.profiles.get(&uid).and_then(|p| p.theme);
    crate::ui::profile_theme::scoped(theme, || modal_card_inner(app, uid, guild, vp, cx))
}

fn modal_card_inner(app: &PhoenixApp, uid: Id, guild: Option<Id>, vp: gpui::Size<Pixels>, cx: &mut Context<PhoenixApp>) -> Div {
    let vw = vp.width;
    let i = info(app, uid, guild);
    let e = cx.entity();
    let theme = i.prof.and_then(|p| p.theme);
    let card_bg = theme.map(|t| crate::ui::profile_theme::composite(t, t.0)).unwrap_or(tok(idx::BACKGROUND_SURFACE_HIGH));
    let mb = modal_box(f32::from(vw), f32::from(vp.height), false);
    let pw = modal_profile_w(f32::from(vw), false);
    let pad = if f32::from(vw) >= 1025. { 48. } else { 32. };
    let system_bar = mb.system_bar;
    use card::BANNER;

    let e2 = e.clone();
    let icon_btn = card::icon_button;
    let rel = app.nav.relationship(uid).map(|r| r.kind).unwrap_or(crate::ui::home::data::RelationshipKind::None);
    let bot = app.users.get(&uid).is_some_and(|u| u.bot);
    let me = uid == app.me.id;
    let shop_look = (!me && rel != crate::ui::home::data::RelationshipKind::Blocked && crate::ui::shop_look::button_experiment(app, cx)).then(|| {
        crate::ui::shop_look::prefetch(app, uid, cx);
        crate::ui::shop_look::state(&crate::ui::shop_look::skus(app, uid))
    });
    let shop_look = shop_look.filter(|l| crate::ui::shop_look::button_shown(true, l)).map(|_| {
        let es = e.clone();
        icon_btn(("profile-modal-shop-look", uid.0), "shop-sparkle").tooltip(crate::ui::tooltip::tip(crate::t!("shop_look.title"))).on_click(move |ev, w, cx| {
            crate::ui::extra_menus::open(crate::ui::extra_menus::Target::ShopLook(uid), ev.position(), w);
            es.update(cx, |_, cx| cx.notify());
        })
    });
    let actions = modal_actions(me, rel);
    let buttons = (actions != ModalActions::Hidden).then(|| {
        use crate::ui::home::data::RelationshipKind as R;
        let send = |primary: bool| {
            let e2 = e2.clone();
            let fg = if primary { idx::CONTROL_PRIMARY_TEXT_DEFAULT } else { idx::CONTROL_SECONDARY_TEXT_DEFAULT };
            mana_button(("profile-modal-message", uid.0), "", primary, false)
                .when(me, |d| d.opacity(0.5).cursor_default())
                .when(!me, |d| d.on_click(move |_, _, cx| e2.update(cx, |a, cx| a.message_user(uid, cx))))
                .child(card::icon_label("chat", fg, crate::t!("pe.send_message")))
        };
        let e_more = e.clone();
        let more = icon_btn(("profile-modal-more", uid.0), "chat/more").tooltip(crate::ui::tooltip::tip(crate::t!("profile.more"))).on_click(
            move |ev, w, cx| {
                crate::ui::extra_menus::open(crate::ui::extra_menus::Target::ProfileOverflow { user: uid, guild }, ev.position(), w);
                e_more.update(cx, |_, cx| cx.notify());
            },
        );
        let row = div().flex().items_center().gap(z(8.));
        if me {
            return row.child(send(true)).child(icon_btn(("profile-modal-shop", uid.0), "shop").tooltip(crate::ui::tooltip::tip(crate::t!("ptb.shop")))).child(more);
        }
        if bot || rel == R::Incoming {
            return row.child(send(true)).children(shop_look).child(more);
        }
        if matches!(rel, R::Friend | R::Outgoing) {
            let (id, icon, tip) = if rel == R::Friend { ("profile-modal-friend", "user-check", "ptb.friend") } else { ("profile-modal-pending", "user-clock", "ptb.outgoing") };
            let friend = icon_btn((id, uid.0), icon).tooltip(crate::ui::tooltip::tip(crate::t!(tip)));
            let friend = if rel == R::Friend {
                friend.on_click(move |ev, w, _| crate::ui::extra_menus::open(crate::ui::extra_menus::Target::FriendActions(uid), ev.position(), w))
            } else {
                friend.opacity(0.5).cursor_default()
            };
            return row.child(send(true)).child(friend).children(shop_look).child(more);
        }
        let e_add = e.clone();
        let add = mana_button(("profile-modal-add-friend", uid.0), "", true, false)
            .on_click(move |_, _, cx| {
                e_add.update(cx, |a, cx| {
                    a.nav_request(crate::ui::home::data::NavRequest::Relationship { user: uid, action: crate::ui::home::data::RelAction::Accept }, cx, |_, _, _| {})
                })
            })
            .child(card::icon_label("invite", idx::CONTROL_PRIMARY_TEXT_DEFAULT, crate::t!("ptb.add_friend")));
        let e3 = e2.clone();
        let msg_icon = icon_btn(("profile-modal-message-icon", uid.0), "chat")
            .tooltip(crate::ui::tooltip::tip(crate::t!("ptb.message")))
            .on_click(move |_, _, cx| e3.update(cx, |a, cx| a.message_user(uid, cx)));
        row.child(add).child(msg_icon).children(shop_look).child(more)
    });

    let mut pbody = card::modal_body()
        .child(name_block_clickable::<PhoenixApp>(&i, true, None, false, Some(cx.entity())))
        .children(buttons);
    match i.prof {
        None => {
            pbody = pbody.child(card::muted_note(crate::t!("profile.loading")));
        }
        Some(p) => {
            if !p.bio.is_empty() {
                pbody = pbody.child(bio_block::<PhoenixApp>(p.bio.clone(), false, None));
            }
            let since = member_since_row(app, p, guild);
            pbody = pbody.child(card::heading_group(section_heading(crate::t!("profile.member_since")), since));
            if let Some(t) = app.nav.relationship(uid).filter(|r| r.kind == crate::ui::home::data::RelationshipKind::Friend).and_then(|r| r.since) {
                pbody = pbody.child(card::heading_group(section_heading(crate::t!("profile.friends_since")), card::date_text(format_date(t))));
            }
        }
    }
    pbody = pbody.children(roles_section(app, guild, uid, cx));
    if let Some(p) = i.prof {
        pbody = pbody.children(connections_section::<PhoenixApp>(&p.connections));
        if crate::ui::profile_note::shown(crate::ui::profile_note::Surface::FullProfile, me, false, app.prefs.local.streamer_hides_info()) {
            pbody = pbody.child(note_section(p, uid, cx));
        }
    }

    let profile = card::modal_profile_shell(pw, theme, card_bg)
        .child(banner::<PhoenixApp>(&i, BANNER, 16.))
        .child(card::modal_avatar_slot(avatar_block::<PhoenixApp>(&i, card::AV, card::RING, card_bg)))
        .children(
            crate::ui::profile_toolbar::status(app, uid, guild, crate::ui::profile_toolbar::Layout::Modal, theme.is_some(), i.custom.clone(), cx)
                .map(card::modal_status_slot),
        )
        .children(crate::ui::profile_toolbar::toast(uid, BANNER))
        .child(card::modal_banner_spacer())
        .child(pbody);
    let effect = i
        .prof
        .and_then(|p| p.effect_sku)
        .and_then(|s| crate::ui::profile_fx::product(app, s, cx))
        .and_then(|c| crate::ui::profile_fx::effect(app, &c, pw, cx));
    let profile = card::modal_with_effect(profile, effect, pw);

    let mutual_f = i.prof.map(|p| p.mutual_friends_count).unwrap_or(0);
    let shared_servers = i.prof.map(|p| mutual_guilds_in_rail_order(p, app)).unwrap_or_default();
    let mutual_s = shared_servers.len();
    let board = crate::ui::profile_board::get(app, uid, cx);
    let has_board = !board.is_empty();
    let sel = card::modal_tab();
    let has_wishlist = me || !board.wishlist.is_empty();
    let new_wish = if me { 0 } else { board.new_wishlist_items() };
    let sel = match sel {
        TAB_BOARD if !has_board => 0,
        TAB_WISHLIST if !has_wishlist => 0,
        TAB_FRIENDS | TAB_SERVERS if me => 0,
        s => s,
    };
    let first = if has_board { TAB_BOARD } else { 0 };
    let tab = |n: u8, t: SharedString| card::tab_button(n, t, sel, first, (n == TAB_WISHLIST && new_wish > 0).then(crate::ui::profile_board::new_content_dot));
    let mut panel = card::tab_panel();
    let empty = card::empty_text;
    let mutual_status = |cx: &mut Context<PhoenixApp>| {
        if matches!(app.people.profile_requests.borrow().get(&uid), Some(crate::presence::ProfileRequestState::Failed(_))) {
            div().flex().flex_col().items_center().gap(z(8.))
                .child(empty(crate::t!("profile.mutual_load_failed")))
                .child(crate::ui::controls::button_sm("retry-mutuals", crate::t!("common.retry"), crate::ui::controls::BtnKind::Secondary)
                    .on_click(cx.listener(move |a, _, _, cx| crate::ui::dm_profile_panel::retry_profile(a, uid, cx))))
                .into_any_element()
        } else {
            empty(crate::t!("profile.loading")).into_any_element()
        }
    };
    match sel {
        TAB_BOARD => {
            panel = panel.gap(z(12.));
            let wcol = crate::ui::settings::profile_widgets::WidgetColors {
                strong: c(tok(idx::TEXT_STRONG)),
                muted: c(tok(idx::TEXT_MUTED)),
                card: c(tok(idx::USER_PROFILE_OVERLAY_BACKGROUND)),
                more: true,
            };
            let gcol = crate::ui::profile_board::Colors {
                strong: c(tok(idx::TEXT_STRONG)),
                card: c(tok(idx::USER_PROFILE_OVERLAY_BACKGROUND)),
                cover: c(tok(idx::BACKGROUND_MOD_SUBTLE)),
            };
            panel = panel.children(crate::ui::profile_board::ordered(&board, |w| crate::ui::settings::profile_widgets::render(w, &wcol), |w| crate::ui::profile_board::card(w, &gcol)));
        }
        TAB_WISHLIST => {
            crate::ui::profile_board::ack_wishlist(app, uid, cx);
            panel = panel.child(wishlist_panel(app, uid, &board.wishlist, cx));
        }
        TAB_FRIENDS => {
            panel = panel.gap(z(12.));
            let friends = i.prof.map(|p| p.mutual_friends.as_slice()).unwrap_or_default();
            if i.prof.is_none() {
                panel = panel.child(mutual_status(cx));
            } else if friends.is_empty() {
                panel = panel.child(empty(if mutual_f == 0 {
                    crate::t!("profile.no_mutual_friends")
                } else {
                    crate::t!("profile.mutual_list_unavailable")
                }));
            }
            for u in friends {
                let fid = u.id;
                let e3 = e.clone();
                let icon = crate::ui::avatar_with_status(Some(u), 40., app.presence_of(u.id), c(tok(idx::BACKGROUND_BASE_LOWER))).into_any_element();
                panel = panel.child(
                    mutual_row::<PhoenixApp>(
                        ("mutual-friend", u.id.0),
                        icon,
                        u.display_name.clone(),
                        u.tag.as_ref().map(|t| crate::ui::members::server_tag(t).ml(z(4.)).into_any_element()),
                        info(app, fid, None).custom,
                    )
                    .on_click(move |ev, window, cx| {
                        let at = ev.position();
                        e3.update(cx, |a, cx| {
                            a.people.modal = None;
                            a.open_profile(fid, None, at, window, cx);
                        })
                    }),
                );
            }
        }
        TAB_SERVERS => {
            panel = panel.gap(z(12.));
            if i.prof.is_none() {
                panel = panel.child(mutual_status(cx));
            } else if shared_servers.is_empty() {
                panel = panel.child(empty(crate::t!("profile.no_mutual_servers")));
            }
            for g in shared_servers {
                let gid = g.id;
                let e3 = e.clone();
                let icon = crate::ui::invite::guild_icon(Some(&g.icon), &g.name, 40.);
                panel = panel.child(mutual_row::<PhoenixApp>(("mutual-guild", gid.0), icon, g.name.clone(), None, None).on_click(move |_, _, cx| {
                    e3.update(cx, |a, cx| {
                        a.people.close_overlays();
                        a.select_guild(Some(gid), cx);
                    })
                }));
            }
        }
        _ => {
            panel = panel.gap(z(24.));
            let offline = matches!(i.presence, crate::model::Presence::Offline);
            let mut cards: Vec<AnyElement> = if offline { Vec::new() } else { i.acts.iter().filter_map(|a| activity_block(a, true, bot)).collect() };
            if !offline {
                match crate::ui::voice_row::stream_activity_card(app, uid, e.clone(), cx) {
                    Some(card) => cards.push(card),
                    None => cards.extend(crate::ui::profile_voice::card(app, uid, crate::ui::profile_voice::Colors::modal(theme.is_some()), e.clone())),
                }
            }
            let recent = recent_games(app, uid, cx);
            if !cards.is_empty() {
                panel = panel.child(card::activity_section(cards));
            }
            if !recent.is_empty() {
                let col = crate::ui::settings::profile_activity::Colors {
                    strong: c(tok(idx::TEXT_STRONG)),
                    muted: c(tok(idx::TEXT_DEFAULT)),
                    card: c(tok(idx::USER_PROFILE_OVERLAY_BACKGROUND)),
                    link: c(tok(idx::TEXT_LINK)),
                };
                panel = panel.child(crate::ui::settings::profile_activity::render(&recent, me, &col));
            } else if panel_is_empty_activity(&i, offline, app, uid) {
                panel = panel.child(empty(crate::t!("profile.idle_activity", name = i.display)));
            }
        }
    }
    let tabs: Vec<AnyElement> = [
        has_board.then(|| tab(TAB_BOARD, crate::t!("pe.tab.board"))),
        Some(tab(0, crate::t!("profile.activity"))),
        has_wishlist.then(|| tab(TAB_WISHLIST, crate::t!("pe.tab.wishlist"))),
        (!me).then(|| tab(TAB_FRIENDS, if i.prof.is_some() { mutual_tab_label(mutual_f, "profile.tab_no_mutual_friends", "profile.mutual_friends") } else { crate::t!("profile.shared_friends") })),
        (!me).then(|| tab(TAB_SERVERS, if i.prof.is_some() { mutual_tab_label(mutual_s, "profile.tab_no_mutual_servers", "profile.mutual_servers") } else { crate::t!("profile.shared_servers") })),
    ]
    .into_iter()
    .flatten()
    .map(IntoElement::into_any_element)
    .collect();
    let right = card::tabs_column(card::tab_bar(tabs), card::tab_scroller(sel, panel));

    let backdrop = i.prof.and_then(|p| p.banner.clone()).and_then(|b| crate::ui::profile_bg::get(&b, mb.w, cx));
    let close = card::close_button(system_bar, e.clone());

    card::modal_frame(&mb, pad, theme, backdrop)
        .child({
            let frame = i
                .prof
                .and_then(|p| p.frame_sku)
                .and_then(|s| crate::ui::profile_fx::product(app, s, cx))
                .and_then(|c| c.frame);
            match frame {
                None => profile,
                Some(f) => card::modal_framed(profile, crate::ui::profile_fx::frame(&f, pw, false, cx), crate::ui::profile_fx::frame(&f, pw, true, cx)),
            }
        })
        .child(right)
        .child(close)
}

impl CardHost for PhoenixApp {
    fn open_profile_modal(&mut self, user: Id, cx: &mut Context<Self>) {
        PhoenixApp::open_profile_modal(self, user, cx)
    }
    fn message_user(&mut self, user: Id, cx: &mut Context<Self>) {
        PhoenixApp::message_user(self, user, cx)
    }
    fn close_profile_overlays(&mut self, cx: &mut Context<Self>) {
        self.people.close_overlays();
        cx.notify();
    }
}

impl SectionsHost for PhoenixApp {
    fn connection_icon(kind: &str) -> Option<(String, bool)> {
        crate::ui::settings::art::connection_icon(kind)
    }

    fn platform_label(kind: &str) -> &'static str {
        crate::ui::settings::connections::platform_label(kind)
    }

    fn emoji_label(text: SharedString, font_px: f32) -> AnyElement {
        crate::ui::emoji_text::label(text, font_px)
    }

    fn wishlist_add_open() -> bool {
        crate::ui::extra_menus::opened() == Some(crate::ui::extra_menus::Target::WishlistAdd)
    }

    fn open_wishlist_menu(add: bool, pos: Point<Pixels>, window: &mut Window) {
        use crate::ui::extra_menus::{Target, open};
        open(if add { Target::WishlistAdd } else { Target::WishlistMore(None) }, pos, window)
    }

    fn open_shop(&mut self, cx: &mut Context<Self>) {
        self.open_home_view(crate::ui::home::data::HomeView::Shop, cx)
    }
}

impl HeaderHost for PhoenixApp {
    fn member_roles(&self, guild: Id, user: Id) -> Option<&[Id]> {
        self.members.get(&guild).and_then(|ms| ms.iter().find(|m| m.user == user)).map(|m| m.roles.as_slice())
    }

    fn guild_roles(&self, guild: Id) -> Option<&[crate::model::Role]> {
        self.roles.get(&guild).map(Vec::as_slice)
    }

    fn list_nick(&self, guild: Id, user: Id) -> Option<SharedString> {
        self.people.lists.get(&guild).and_then(|rows| {
            rows.iter().find_map(|r| match r {
                crate::presence::ListEntry::Member(m, n) if m.user == user => n.clone(),
                _ => None,
            })
        })
    }

    fn guild_order(&self) -> Vec<Id> {
        crate::ui::server_bar::flat_guild_order(self)
    }

    fn cached_user(&self, id: Id) -> Option<&crate::model::User> {
        self.users.get(&id)
    }

    fn deco_ambient() -> bool {
        crate::ui::avatar_deco::ambient()
    }

    fn name_text(text: SharedString, user: Option<&crate::model::User>, size: f32) -> AnyElement {
        crate::fonts::name_text(text, user, size)
    }

    fn open_image_menu(url: SharedString, pos: Point<Pixels>, window: &mut Window) {
        crate::ui::extra_menus::open(crate::ui::extra_menus::Target::Image(url), pos, window)
    }

    fn open_tag_popout(&mut self, guild: Id, tag: SharedString, badge: Option<SharedString>, pos: Point<Pixels>, window: &mut Window, cx: &mut Context<Self>) {
        PhoenixApp::open_tag_popout(self, guild, tag, badge, pos, window, cx)
    }
}
