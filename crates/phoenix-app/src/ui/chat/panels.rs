use std::rc::Rc;

use gpui::{
    AnyElement, Context, Div, Entity, FontWeight, IntoElement, ParentElement, SharedString, Styled, Window,
    div, prelude::*,
};
pub use phoenix_chat_ui::menu_targets::{arm_menu_media, set_menu_item, set_menu_link, set_menu_media};
pub use phoenix_chat_ui::panels::*;
use phoenix_chat_ui::thread_panel::{ForumPostBar, PostStarter, ThreadFrame, ThreadHost, forum_post_bar as forum_post_bar_view, thread_frame};

use super::state::EmojiTarget;
use crate::{
    app::{PhoenixApp, format_time_full, format_time_short},
    model::Message,
    theme::z,
    ui::{avatar, context_menu},
};

pub fn overlays(app: &PhoenixApp, _window: &mut Window, cx: &mut Context<PhoenixApp>) -> Vec<AnyElement> {
    let mut out = Vec::new();
    if let Some(m) = app.chat.menu {
        out.push(phoenix_chat_ui::message_menu::message_menu(app, m, cx));
    }
    if let Some((ch, id)) = app.chat.confirm_delete {
        out.push(delete_modal(app, ch, id, cx));
    }
    if let Some((ch, m)) = &app.chat.confirm_pin {
        out.push(pin_modal(app, *ch, m, cx));
    }
    out
}

pub fn unicode_fav_key(glyph: &str) -> Option<SharedString> {
    let base: String = glyph.chars().filter(|c| !('\u{1F3FB}'..='\u{1F3FF}').contains(c)).collect();
    let ix = crate::ui::pickers::emoji::index_of(&base).or_else(|| crate::ui::pickers::emoji::index_of(base.trim_end_matches('\u{FE0F}')))?;
    Some(crate::ui::pickers::emoji::shortcode(ix).into())
}

fn favorite_item(e: &Entity<PhoenixApp>, t: &MenuItemTarget, cx: &gpui::App) -> Option<context_menu::MenuItem> {
    let f = cx.try_global::<crate::ui::pickers::Pickers>().and_then(|p| p.frecency.as_ref())?;
    let (on, label_on, label_off, req) = if t.sticker {
        let on = f.favorite_stickers.contains(&t.id);
        (on, "msg.sticker_unfavorite", "msg.sticker_favorite", crate::actions::ActionRequest::FavoriteSticker { id: t.id, on: !on })
    } else {
        let key: SharedString = t.fav.clone().or_else(|| (t.id != 0).then(|| t.id.to_string().into()))?;
        let on = f.favorite_emojis.contains(&key);
        (on, "msg.emoji_unfavorite", "msg.emoji_favorite", crate::actions::ActionRequest::FavoriteEmoji { key: key.to_string(), on: !on })
    };
    let ee = e.clone();
    let label = if on { crate::t!(label_on) } else { crate::t!(label_off) };
    let icon = crate::icons::path(if on { "star-outline" } else { "star" });
    Some(context_menu::MenuItem::action(label, Some(icon), move |_, _, cx| {
        let req = req.clone();
        ee.update(cx, |a, cx| {
            a.chat.menu = None;
            a.set_favorite_expression(req, cx)
        })
    }))
}

fn apply_favorite(req: &crate::actions::ActionRequest, undo: bool, cx: &mut gpui::App) {
    if !cx.has_global::<crate::ui::pickers::Pickers>() {
        return;
    }
    let Some(f) = cx.global_mut::<crate::ui::pickers::Pickers>().frecency.as_mut() else { return };
    match req {
        crate::actions::ActionRequest::FavoriteEmoji { key, on } => {
            let key: SharedString = key.clone().into();
            f.favorite_emojis.retain(|k| *k != key);
            if *on != undo {
                f.favorite_emojis.push(key);
            }
        }
        crate::actions::ActionRequest::FavoriteSticker { id, on } => {
            f.favorite_stickers.retain(|k| k != id);
            if *on != undo {
                f.favorite_stickers.push(*id);
            }
        }
        crate::actions::ActionRequest::FavoriteSound { id, on } => {
            f.favorite_sounds.retain(|k| k != id);
            if *on != undo {
                f.favorite_sounds.push(*id);
            }
        }
        crate::actions::ActionRequest::FavoriteGif { url, add } => {
            let key = phoenix_api::rest::frecency::favorite_gif_key(url);
            let gone: Vec<crate::ui::pickers::types::GifItem> = f.favorite_gifs.iter().filter(|g| &*g.url == url.as_str() || &*g.url == key.as_str()).cloned().collect();
            f.favorite_gifs.retain(|g| &*g.url != url.as_str() && &*g.url != key.as_str());
            match (add, undo) {
                (Some(g), false) => f.favorite_gifs.insert(0, crate::ui::pickers::types::GifItem { url: key.into(), preview: g.src.clone().into(), width: g.width, height: g.height }),
                (None, true) => {
                    if let Some(prev) = REMOVED_GIF.with(|r| r.borrow_mut().take()) {
                        f.favorite_gifs.insert(0, prev);
                    }
                }
                (None, false) => REMOVED_GIF.with(|r| *r.borrow_mut() = gone.into_iter().next()),
                (Some(_), true) => {}
            }
        }
        _ => {}
    }
}

impl PhoenixApp {
    pub(crate) fn set_favorite_expression(&mut self, req: crate::actions::ActionRequest, cx: &mut Context<Self>) {
        apply_favorite(&req, false, cx);
        let back = req.clone();
        self.action(req, cx, move |a, r, cx| {
            if let Err(e) = r {
                apply_favorite(&back, true, cx);
                crate::ui::pickers::soundboard::refresh(a, cx);
                a.parity_toast(e.0, cx);
            }
            cx.notify();
        });
        cx.notify();
    }
}

thread_local! {
    static REMOVED_GIF: std::cell::RefCell<Option<crate::ui::pickers::types::GifItem>> = const { std::cell::RefCell::new(None) };
}

impl phoenix_chat_ui::message_menu::MenuHost for PhoenixApp {
    fn menu_message(&self, channel: crate::model::Id, msg: crate::model::Id) -> Option<&Message> {
        self.messages.get(&channel).and_then(|x| x.msgs.iter().find(|x| x.id == msg))
    }

    fn menu_is_local(msg: &Message) -> bool {
        super::pending::is_local(msg)
    }

    fn menu_can_edit(&self, msg: &Message) -> bool {
        self.can_edit(msg)
    }

    fn menu_quick_reactions(&self, guild: Option<crate::model::Id>) -> Vec<phoenix_chat_ui::state::QuickReaction> {
        self.chat.quick_reactions_for(guild, self.backend.has_premium(), 4)
    }

    fn menu_reaction_items(&self, ch: crate::model::Id, id: crate::model::Id, cx: &mut Context<Self>) -> Vec<context_menu::MenuItem> {
        use context_menu::MenuItem;
        let e = cx.entity();
        crate::ui::pickers::grid::build(self, "", true, cx)
            .items
            .into_iter()
            .take(12)
            .map(|it| {
                use crate::ui::pickers::grid::PickItem;
                let (token, eid): (gpui::SharedString, _) = match &it {
                    PickItem::Unicode(ix) => (crate::ui::pickers::emoji::glyph(*ix).into(), None),
                    PickItem::Custom(em) => (em.token().into(), Some(em.id)),
                };
                let label: gpui::SharedString = format!(":{}:", it.name()).into();
                let icon: gpui::SharedString = format!("{}{token}", context_menu::EMOJI_ICON).into();
                let ee = e.clone();
                MenuItem::action(label, Some(icon), move |_, _, cx| {
                    let token = token.clone();
                    ee.update(cx, |a, cx| {
                        a.chat.menu = None;
                        a.react_with(ch, id, token, eid, cx)
                    })
                })
            })
            .collect()
    }

    fn menu_app_items(&self, ch: crate::model::Id, id: crate::model::Id, cx: &mut Context<Self>) -> Vec<context_menu::MenuItem> {
        if self.sel.channel != Some(ch) {
            return Vec::new();
        }
        super::slash::ensure_loaded(self, cx);
        let e = cx.entity();
        super::slash::message_commands(self, cx)
            .into_iter()
            .map(|c| {
                let ee = e.clone();
                let icon = super::slash::app_icon(&c, 20.);
                let label: SharedString = c.name.clone().into();
                let run: context_menu::Handler = Rc::new(move |_, _, cx| {
                    let c = c.clone();
                    ee.update(cx, |a, cx| {
                        a.chat.menu = None;
                        super::slash::run_message_command(a, c, ch, id, cx)
                    })
                });
                context_menu::MenuItem::leading(label, icon, None, Some(run))
            })
            .collect()
    }

    fn menu_interaction_item(&self, id: crate::model::Id, e: &Entity<Self>) -> Option<context_menu::MenuItem> {
        use context_menu::MenuItem;
        let info = crate::commands::store::interaction_info(id)?;
        let installed = crate::t!("msg.interaction_installed", app = info.app_name.clone());
        let profile = |u: crate::model::Id| -> context_menu::Handler {
            let ee = e.clone();
            Rc::new(move |_, _, cx| ee.update(cx, |a, cx| a.open_profile_modal(u, cx)))
        };
        let mut sub = Vec::new();
        if let Some(g) = info.guild_owner.and_then(|g| self.guilds.iter().find(|x| x.id == g)) {
            let icon = crate::ui::invite::guild_icon(Some(&g.icon), &g.name, 18.);
            sub.push(MenuItem::leading(g.name.clone(), icon, Some(installed), None));
        } else if let Some(u) = info.user_owner.and_then(|u| self.users.get(&u)) {
            sub.push(MenuItem::leading(u.name.clone(), crate::ui::avatar(Some(u), 18.), Some(installed), Some(profile(u.id))));
        }
        if let Some(u) = info.user.as_ref() {
            let known = self.users.get(&u.id).unwrap_or(u);
            sub.push(MenuItem::leading(known.name.clone(), crate::ui::avatar(Some(known), 18.), Some(crate::t!("msg.interaction_triggered")), Some(profile(u.id))));
        }
        Some(MenuItem::submenu_with_icon(crate::t!("msg.view_interaction_info"), "info", sub))
    }

    fn menu_tail_items(&self, id: crate::model::Id, voice_file: Option<SharedString>, cx: &mut Context<Self>) -> Vec<context_menu::MenuItem> {
        let e = cx.entity();
        let target = phoenix_chat_ui::menu_targets::armed_item();
        let favorite = target.as_ref().and_then(|t| favorite_item(&e, t, cx));
        let voice = voice_file.map(|url| {
            let ee = e.clone();
            context_menu::MenuItem::action(crate::t!("msg.save_voice_file"), Some(crate::icons::path("download")), move |_, _, cx| {
                let u = url.clone();
                ee.update(cx, |a, cx| {
                    a.chat.menu = None;
                    a.save_image(u, cx)
                })
            })
        });
        phoenix_chat_ui::menu_targets::tail_items(phoenix_chat_ui::menu_targets::TailItems {
            developer_mode: self.prefs.synced.developer_mode,
            msg: id,
            target,
            favorite,
            voice,
            media: |url| crate::ui::extra_menus::image_items(&e, url),
            link: |url| crate::ui::extra_menus::native_link_items(&e, url),
        })
    }

    fn menu_close(&mut self) {
        self.chat.menu = None;
    }

    fn menu_retry_send(&mut self, ch: crate::model::Id, id: crate::model::Id, cx: &mut Context<Self>) {
        self.retry_send(ch, id, cx)
    }

    fn menu_discard_local(&mut self, ch: crate::model::Id, id: crate::model::Id, cx: &mut Context<Self>) {
        self.discard_local(ch, id, cx)
    }

    fn menu_react(&mut self, ch: crate::model::Id, id: crate::model::Id, emoji: SharedString, emoji_id: Option<crate::model::Id>, cx: &mut Context<Self>) {
        self.react_with(ch, id, emoji, emoji_id, cx)
    }

    fn menu_reaction_picker(&mut self, ch: crate::model::Id, id: crate::model::Id, cx: &mut Context<Self>) {
        self.open_emoji_picker(EmojiTarget::Reaction { channel: ch, msg: id }, cx)
    }

    fn menu_view_reactions(&mut self, ch: crate::model::Id, id: crate::model::Id, cx: &mut Context<Self>) {
        self.open_reactions(ch, id, 0, cx)
    }

    fn menu_reply(&mut self, id: crate::model::Id, window: &mut Window, cx: &mut Context<Self>) {
        self.start_reply(id, window, cx)
    }

    fn menu_create_thread(&mut self, ch: crate::model::Id, id: crate::model::Id, window: &mut Window, cx: &mut Context<Self>) {
        self.open_create_thread_from(ch, id, window, cx)
    }

    fn menu_pin(&mut self, ch: crate::model::Id, id: crate::model::Id, skip_confirm: bool, cx: &mut Context<Self>) {
        self.request_pin(ch, id, skip_confirm, cx)
    }

    fn menu_bookmark(&mut self, ch: crate::model::Id, id: crate::model::Id, cx: &mut Context<Self>) {
        self.save_message(ch, id, cx)
    }

    fn menu_custom_reminder(&mut self, ch: crate::model::Id, id: crate::model::Id, cx: &mut Context<Self>) {
        self.open_custom_reminder(ch, id, cx)
    }

    fn menu_mark_unread(&mut self, ch: crate::model::Id, id: crate::model::Id, cx: &mut Context<Self>) {
        self.mark_unread_from(ch, id, cx)
    }

    fn menu_configure(&mut self, guild: crate::model::Id, cx: &mut Context<Self>) {
        self.open_server_settings(guild, crate::ui::modals::server_settings::section_index("menu.gs.engagement"), cx)
    }

    fn menu_speaking(ch: crate::model::Id, id: crate::model::Id) -> bool {
        crate::tts::speaking(ch, id)
    }

    fn menu_toggle_speak(&mut self, ch: crate::model::Id, id: crate::model::Id, cx: &mut Context<Self>) {
        crate::tts::toggle_message(self, ch, id, cx)
    }

    fn menu_remove_reactions(&mut self, ch: crate::model::Id, id: crate::model::Id, emoji: Option<crate::model::Reaction>, cx: &mut Context<Self>) {
        self.remove_reactions(ch, id, emoji, cx)
    }

    fn menu_delete(&mut self, ch: crate::model::Id, id: crate::model::Id, skip_confirm: bool, cx: &mut Context<Self>) {
        self.request_delete(ch, id, skip_confirm, cx)
    }
}

fn message_card(app: &PhoenixApp, m: &Message, cx: &mut Context<PhoenixApp>) -> gpui::Div {
    let e = cx.entity();
    let u = app.users.get(&m.author);
    let author_name: SharedString = m
        .author_nick
        .clone()
        .or_else(|| app.member_nick(m.author))
        .or_else(|| u.map(|u| u.display_name.clone()))
        .unwrap_or_else(|| crate::t!("common.unknown"));
    let (role_color, role_gradient) = app.author_role_style(m.author);
    let name = crate::fonts::styled_name(
        div().text_size(z(16.)).font_weight(FontWeight::MEDIUM).text_color(crate::theme::role_color(role_color)),
        u,
        false,
    )
    .child(crate::fonts::role_name_text(author_name, u, 16., app.sel.guild.is_some(), role_gradient, false));
    let body = if m.content.is_empty() && !m.attachments.is_empty() {
        crate::t!("msg.attachments", n = m.attachments.len()).into_any_element()
    } else {
        crate::ui::components::markdown_in(app, &m.content, &e, m.id).into_any_element()
    };
    phoenix_chat_ui::confirm::card(phoenix_chat_ui::confirm::MessageCardProps {
        avatar: avatar(u, 40.).into_any_element(),
        name: name.into_any_element(),
        time: format_time_full(m.timestamp),
        body,
    })
}

fn delete_modal(app: &PhoenixApp, ch: crate::model::Id, id: crate::model::Id, cx: &mut Context<PhoenixApp>) -> AnyElement {
    let e = cx.entity();
    let e2 = e.clone();
    let msg = app.messages.get(&ch).and_then(|x| x.msgs.iter().find(|x| x.id == id));
    let card = msg.map(|m| message_card(app, m, cx).shadow_md().into_any_element());
    phoenix_chat_ui::confirm::delete_message(
        card,
        Rc::new(move |_, cx| e.update(cx, |a, cx| a.confirm_delete(cx))),
        Rc::new(move |_, cx| {
            e2.update(cx, |a, cx| {
                a.chat.confirm_delete = None;
                cx.notify();
            })
        }),
    )
}

fn pin_modal(app: &PhoenixApp, ch: crate::model::Id, msg: &Message, cx: &mut Context<PhoenixApp>) -> AnyElement {
    let e = cx.entity();
    let e2 = e.clone();
    let channel = app.channels.get(&ch).filter(|c| c.guild.is_some()).map(|c| c.name.clone());
    let card = message_card(app, msg, cx).shadow_md().into_any_element();
    phoenix_chat_ui::confirm::pin_message(
        msg.pinned,
        channel,
        card,
        Rc::new(move |_, cx| e.update(cx, |a, cx| a.confirm_pin(cx))),
        Rc::new(move |_, cx| {
            e2.update(cx, |a, cx| {
                a.chat.confirm_pin = None;
                cx.notify();
            })
        }),
    )
}

pub fn pins_popout(app: &PhoenixApp, cx: &mut Context<PhoenixApp>) -> Option<AnyElement> {
    crate::ui::inbox::pins_popout(app, cx)
}

thread_local! {
    static THREAD_SCROLL: gpui::ScrollHandle = gpui::ScrollHandle::new();
}

fn forum_post_bar(app: &PhoenixApp, thread: crate::model::Id, width: gpui::Pixels, scroll: &gpui::ScrollHandle, cx: &mut Context<PhoenixApp>) -> Option<AnyElement> {
    let ch = app.channels.get(&thread).or_else(|| app.nav.find_thread(thread));
    let forum = ch.and_then(|c| c.parent).or(app.sel.channel)?;
    let f = app.channels.get(&forum)?;
    if f.kind != crate::model::ChannelKind::Forum {
        return None;
    }
    let entity: Entity<PhoenixApp> = cx.entity();
    let starter = app.messages.get(&thread).and_then(|e| e.msgs.first()).filter(|m| m.id == thread);
    let max = forum_bar_max_reactions(f32::from(width) / crate::theme::zoom());
    let starter = starter.map(|m| Message { reactions: m.reactions.iter().map(|r| crate::model::Reaction { emoji: reaction_token(r).into(), ..r.clone() }).collect(), ..m.clone() });
    let starter = starter.as_ref().map(|m| {
        let has = !m.reactions.is_empty();
        let default_reaction = (!has)
            .then(|| app.backend.forum_settings(forum).and_then(|s| s.reaction))
            .flatten()
            .map(|(id, name)| crate::model::Reaction { emoji: crate::ui::forum::default_emoji_token(id, &name).into(), count: 0, me: false, emoji_id: id, ..Default::default() })
            .map(|r| crate::ui::forum::card_reaction(&r, false, thread, Some(m.id), cx).into_any_element());
        let mut pills = Vec::new();
        if has {
            for (ix, r) in m.reactions.iter().enumerate().take(max) {
                if r.burst_count > 0 {
                    pills.push(super::message_ext::burst_pill(app, &entity, m, ix, r).into_any_element());
                }
                if r.count > 0 {
                    pills.push(super::message_ext::normal_pill(app, &entity, m, ix, r).into_any_element());
                }
            }
        }
        PostStarter { channel: m.channel, msg: m.id, has_reactions: has, default_reaction, pills }
    });
    let bar = ForumPostBar {
        thread,
        link: format!("https://discord.com/channels/{}/{}", f.guild.map_or(0, |g| g.0), thread.0),
        followed: app.backend.is_thread_joined(thread),
        lurking: f.guild.is_some_and(crate::ui::join_flow::is_lurking),
        starter,
    };
    Some(forum_post_bar_view(bar, scroll, cx))
}

fn forum_post_bar_absent(app: &PhoenixApp, id: crate::model::Id) -> bool {
    !app.channels
        .get(&id)
        .or_else(|| app.nav.find_thread(id))
        .and_then(|ch| ch.parent)
        .and_then(|f| app.channels.get(&f))
        .is_some_and(|f| f.kind == crate::model::ChannelKind::Forum)
}

fn thread_intro(app: &PhoenixApp, id: crate::model::Id, name: SharedString, entry: &crate::app::ChannelMessages) -> gpui::Div {
    let owner = app.nav.extras.get(&id).and_then(|x| x.owner).or_else(|| entry.msgs.first().map(|m| m.author));
    let owner_name = owner.map(|u| app.member_nick(u).or_else(|| app.users.get(&u).map(|x| x.display_name.clone())).unwrap_or_else(|| crate::t!("common.unknown")));
    phoenix_chat_ui::thread_panel::thread_intro(name, owner_name)
}

impl ThreadHost for PhoenixApp {
    fn thread_add_reaction(&mut self, channel: crate::model::Id, msg: crate::model::Id, cx: &mut Context<Self>) {
        self.open_emoji_picker(EmojiTarget::Reaction { channel, msg }, cx)
    }

    fn thread_set_followed(&mut self, thread: crate::model::Id, follow: bool, cx: &mut Context<Self>) {
        if follow {
            self.join_thread(thread, crate::actions::thread::Place::ForumToolbar, cx);
        } else {
            self.leave_thread(thread, crate::actions::thread::Place::ForumToolbar, cx);
        }
    }

    fn thread_close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.close_thread_and_focus(window, cx)
    }

    fn thread_bell(thread: crate::model::Id, at: gpui::Point<gpui::Pixels>, window: &mut Window) {
        crate::ui::nav_menus::toggle_bell(thread, at, window)
    }

    fn thread_more(thread: crate::model::Id, at: gpui::Point<gpui::Pixels>, window: &mut Window) {
        crate::ui::thread_menu::open_at(thread, crate::actions::thread::Place::Sidebar, at, window)
    }
}

pub fn thread_panel(app: &PhoenixApp, width: gpui::Pixels, cx: &mut Context<PhoenixApp>) -> Option<AnyElement> {
    let t = app.chat.thread.as_ref()?;
    let entity: Entity<PhoenixApp> = cx.entity();
    let id = t.thread.id;
    let scroll = THREAD_SCROLL.with(|h| h.clone());
    let mut body = div().id("thread-msgs").flex_1().min_h_0().overflow_y_scroll().track_scroll(&scroll).flex().flex_col().pb(z(8.));
    if let Some(bar) = forum_post_bar(app, id, width, &scroll, cx) {
        body = body.child(bar);
    }
    let tname = t.thread.name.clone();
    match app.messages.get(&id) {
        Some(entry) if entry.loaded_once => {
            if entry.reached_start && forum_post_bar_absent(app, id) {
                body = body.child(thread_intro(app, id, tname, entry));
            }
            for (m, r) in entry.msgs.iter().zip(entry.rendered.iter()) {
                body = body.child(super::message(app, &entity, m, r, entry, cx));
            }
        }
        _ => {
            body = body.child(div().flex_1().flex().flex_col().justify_end().overflow_hidden().child(super::skeleton::for_channel(id.0, app.prefs.synced.compact)));
        }
    }
    let is_post = app
        .channels
        .get(&id)
        .or_else(|| app.nav.find_thread(id))
        .and_then(|ch| ch.parent)
        .or(app.sel.channel)
        .and_then(|f| app.channels.get(&f))
        .is_some_and(|f| f.kind == crate::model::ChannelKind::Forum);
    let frame = ThreadFrame {
        thread: id,
        name: t.thread.name.clone(),
        is_post,
        width,
        input: t.input.clone(),
        empty: t.input.read(cx).value().is_empty(),
        tray: super::composer::thread_upload_tray(app, cx),
        overlay: drop_overlay(app, super::file_drop::Zone::Thread, Some(id), cx),
    };
    let root = track_drop(div().id("thread-panel"), super::file_drop::Zone::Thread).group("thread-drop").relative().on_drop(cx.listener(
        move |a, paths: &gpui::ExternalPaths, window, cx| {
            let direct = super::file_drop::shift_held() || window.modifiers().shift;
            drop_ended();
            a.drop_in_thread(id, paths.paths().to_vec(), direct, window, cx)
        },
    ));
    Some(thread_frame(root, frame, body, cx))
}

impl phoenix_chat_ui::bars::BarsHost for PhoenixApp {
    fn bar_time_short(ts: i64) -> SharedString {
        format_time_short(ts)
    }

    fn bar_day(ts: i64) -> SharedString {
        crate::app::format_day(ts)
    }

    fn bar_jump_to_first_unread(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.jump_to_first_unread(window, cx)
    }

    fn bar_mark_read(&mut self, cx: &mut Context<Self>) {
        PhoenixApp::mark_channel_read(self, cx)
    }

    fn bar_jump_to_message(&mut self, channel: crate::model::Id, msg: crate::model::Id, cx: &mut Context<Self>) {
        self.jump_to_message(channel, msg, cx)
    }

    fn bar_jump_to_present(&mut self, cx: &mut Context<Self>) {
        self.jump_to_present(cx)
    }
}

pub fn new_messages_bar(app: &PhoenixApp, cx: &mut Context<PhoenixApp>) -> Option<AnyElement> {
    phoenix_chat_ui::bars::new_messages_bar(app.chat.new_messages, cx)
}

pub fn jump_bar(app: &PhoenixApp, cx: &mut Context<PhoenixApp>) -> Option<AnyElement> {
    let scrolled_up = app.chat.more_after || crate::history_detached::is_detached(app);
    phoenix_chat_ui::bars::jump_bar(scrolled_up, app.chat.reply_return.filter(|(ch, _)| Some(*ch) == app.sel.channel), cx)
}

pub fn track_drop(el: gpui::Stateful<Div>, zone: super::file_drop::Zone) -> gpui::Stateful<Div> {
    phoenix_chat_ui::drop_zone::track_drop(el, move |inside, shift| super::file_drop::drag_moved(zone, inside, shift))
}

pub fn drop_ended() {
    super::file_drop::ended();
}

pub fn drop_overlay(app: &PhoenixApp, zone: super::file_drop::Zone, channel: Option<crate::model::Id>, cx: &gpui::App) -> Option<AnyElement> {
    let title = super::file_drop::title(app, channel?, zone, cx)?;
    let group = match zone {
        super::file_drop::Zone::Chat => "chat-drop",
        super::file_drop::Zone::Thread => "thread-drop",
    };
    Some(phoenix_chat_ui::drop_zone::drop_overlay(title, group, super::file_drop::drag_start(zone), crate::ui::settings::effects::reduced_motion()))
}
