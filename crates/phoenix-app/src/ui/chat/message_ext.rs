pub(crate) use phoenix_chat_ui::text_runs::{slice_runs, words};
use gpui::{
    AnyElement, App, Div, Entity, IntoElement, MouseDownEvent, ParentElement,
    SharedString, Styled, Window, div, prelude::*,
};
use crate::automation::Tag as _;
use gpui_component::{Sizable as _, input::Input};

use super::state::EmojiTarget;
use crate::{
    app::PhoenixApp,
    assets::Icon,
    model::{Message, ThreadRef},
    theme::{Palette, c, generated::idx, z},
    ui,
};

use super::tk;

pub use phoenix_chat_ui::rich_emoji::{RichEmojiHost, link_icon, new_divider, runs_fg_at};
pub use phoenix_chat_ui::toolbar::{CROSSPOSTED, ToolbarButton, ToolbarCaps, toolbar_layout};

impl RichEmojiHost for PhoenixApp {
    fn hovered_pill(msg: crate::model::Id, bi: usize) -> Option<usize> {
        super::mention::hovered_pill(msg, bi)
    }

    fn hover_pill(msg: crate::model::Id, bi: usize, start: usize, part: u64, hovered: bool, window: &mut Window) {
        super::mention::hover_pill(msg, bi, start, part, hovered, window)
    }

    fn pill_runs(runs: &[gpui::TextRun], r: &std::ops::Range<usize>, role: bool) -> Vec<gpui::TextRun> {
        super::mention::pill_runs(runs, r, role)
    }
}

pub fn rich_with_emoji_scaled(entity: &Entity<PhoenixApp>, msg: crate::model::Id, bi: usize, t: &crate::richtext::RichText, k: f32) -> AnyElement {
    phoenix_chat_ui::rich_emoji::rich_with_emoji_scaled(entity, msg, bi, t, k)
}

pub fn toolbar(app: &PhoenixApp, entity: &Entity<PhoenixApp>, msg: &Message, shift: bool) -> gpui::AnyElement {
    use phoenix_chat_ui::toolbar::{ToolbarEvent as Ev, ToolbarProps};
    let (ch, id) = (msg.channel, msg.id);
    let own = msg.author == app.me.id;
    let local = super::pending::is_local(msg);
    let channel = app.channels.get(&ch);
    let guild = channel.and_then(|c| c.guild);
    let caps = if local {
        ToolbarCaps::default()
    } else {
        let manage = crate::actions::has(app, guild, crate::actions::MANAGE_MESSAGES);
        let announcement = channel.is_some_and(|c| c.kind == crate::model::ChannelKind::Announcement);
        let rules = super::panels::type_rules(super::panels::wire_type(msg));
        let voice = msg.flags & phoenix_voice::audio::voice_message::FLAG_IS_VOICE_MESSAGE != 0;
        ToolbarCaps {
            expanded: shift,
            dev: app.prefs.synced.developer_mode,
            own,
            can_edit: app.can_edit(msg),
            can_pin: rules.pin && (guild.is_none() || crate::actions::has(app, guild, crate::actions::MANAGE_MESSAGES | (1 << 51))),
            can_start_thread: rules.thread && guild.is_some() && msg.thread.is_none(),
            can_view_thread: msg.thread.is_some(),
            can_delete: rules.delete && (own || manage),
            can_publish: announcement && (own || manage) && guild.is_some_and(|g| app.backend.guild_features(g).iter().any(|f| f == "NEWS")),
            can_configure_join: guild.is_some() && rules.configure && crate::actions::has(app, guild, crate::actions::MANAGE_GUILD),
            can_reply: rules.reply,
            can_forward: rules.forward && !voice,
        }
    };
    let quick = if !local && toolbar_layout(caps).contains(&ToolbarButton::Quick) {
        app.chat.quick_reactions_for(guild, app.backend.has_premium(), 3).into_iter().map(|q| (q.emoji, q.id)).collect()
    } else {
        Vec::new()
    };
    let props = ToolbarProps {
        msg: id,
        menu_open: app.chat.menu.is_some_and(|m| m.msg == id),
        local,
        failed: msg.send_state == crate::model::SendState::Failed,
        caps,
        quick,
        bookmarked: app.parity.inbox.saved.iter().any(|m| m.id == id),
        pinned: msg.pinned,
        crossposted: msg.flags & CROSSPOSTED != 0,
    };
    let e = entity.clone();
    let thread = msg.thread.clone();
    phoenix_chat_ui::toolbar::toolbar(props, move |ev, w, cx| {
        let thread = thread.clone();
        e.update(cx, |a, cx| match ev {
            Ev::Retry => a.retry_send(ch, id, cx),
            Ev::Discard => a.discard_local(ch, id, cx),
            Ev::React(emoji, eid) => a.react_with(ch, id, emoji, eid, cx),
            Ev::CopyLink => a.copy_message_link(ch, id, cx),
            Ev::Configure => {
                if let Some(g) = guild {
                    a.open_server_settings(g, crate::ui::modals::server_settings::section_index("menu.gs.engagement"), cx);
                }
            }
            Ev::MarkUnread => a.mark_unread_from(ch, id, cx),
            Ev::Bookmark(true) => a.unsave(ch, id, cx),
            Ev::Bookmark(false) => a.save_message(ch, id, cx),
            Ev::Pin { skip_confirm } => a.request_pin(ch, id, skip_confirm, cx),
            Ev::Thread => a.open_create_thread_from(ch, id, w, cx),
            Ev::Reply => a.start_reply(id, w, cx),
            Ev::AddReaction => a.open_emoji_picker(EmojiTarget::Reaction { channel: ch, msg: id }, cx),
            Ev::Edit => a.start_edit(id, w, cx),
            Ev::Forward => a.open_forward(ch, id, cx),
            Ev::ViewThread => {
                if let Some(t) = thread {
                    a.open_thread(t, w, cx);
                }
            }
            Ev::Publish => a.blocked_write(crate::actions::guard::GuardedWrite::crosspost(ch.0, id.0), cx),
            Ev::Delete { skip_confirm } => a.request_delete(ch, id, skip_confirm, cx),
            Ev::More(pos) => a.open_message_menu(ch, id, pos, cx),
        })
    })
}

pub fn on_right_click(entity: &Entity<PhoenixApp>, msg: &Message) -> impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static {
    let e = entity.clone();
    let (ch, id) = (msg.channel, msg.id);
    move |ev, _, cx| {
        cx.stop_propagation();
        let pos = ev.position;
        e.update(cx, |a, cx| a.open_message_menu(ch, id, pos, cx));
    }
}

pub fn reactions(app: &PhoenixApp, entity: &Entity<PhoenixApp>, msg: &Message, after_accessory: bool) -> AnyElement {
    let (ch, id) = (msg.channel, msg.id);
    let mut row = div().tag(move || format!("message-reactions-{}", id.0)).pt(z(if after_accessory { 8. } else { 4. })).pb(z(10.)).mb(z(-8.)).flex().flex_wrap().gap(z(4.)).items_center();
    for (ix, r) in msg.reactions.iter().enumerate() {
        if r.burst_count > 0 {
            row = row.child(burst_pill(app, entity, msg, ix, r));
        }
        if r.count > 0 {
            row = row.child(normal_pill(app, entity, msg, ix, r));
        }
    }
    let e = entity.clone();
    row.child(phoenix_chat_ui::reactions::AddReaction::new(move |_, cx| {
        e.update(cx, |a, cx| a.open_emoji_picker(EmojiTarget::Reaction { channel: ch, msg: id }, cx))
    }))
    .into_any_element()
}

pub(super) fn normal_pill(app: &PhoenixApp, entity: &Entity<PhoenixApp>, msg: &Message, ix: usize, r: &crate::model::Reaction) -> AnyElement {
    let (ch, id) = (msg.channel, msg.id);
    let fade_key = super::burst_tip::pill_key(ch, id, r, false);
    let (e, e_hover) = (entity.clone(), entity.clone());
    let (rc, rh) = (r.clone(), r.clone());
    phoenix_chat_ui::reactions::ReactionPill::new(ix, r.clone(), fade_key, crate::ui::a11y::reaction(&r.emoji, r.count, r.me), super::burst_tip::probe(fade_key))
        .tip(super::burst_tip::layer(app, entity, msg, r, false))
        .on_hover(move |on, _, cx| super::burst_tip::on_pill_hover(&e_hover, ch, id, &rh, false, on, cx))
        .on_click(move |window, cx| {
            super::burst_tip::dismiss(fade_key);
            window.refresh();
            e.update(cx, |a, cx| a.toggle_reaction(ch, id, &rc, cx));
        })
        .into_any_element()
}

pub(super) fn burst_pill(app: &PhoenixApp, entity: &Entity<PhoenixApp>, msg: &Message, ix: usize, r: &crate::model::Reaction) -> AnyElement {
    use crate::ui::burst;
    use crate::ui::chat::burst_tip;
    let (ch, id) = (msg.channel, msg.id);
    let fade_key = burst_tip::pill_key(ch, id, r, true);
    let accent = burst::palette(&r.burst_colors, !crate::theme::is_light()).map(|p| p.accent);
    let (e_hover, e_click) = (entity.clone(), entity.clone());
    let (rh, rc) = (r.clone(), r.clone());
    let props = phoenix_chat_ui::reactions::BurstPillProps {
        channel: ch,
        msg: id,
        ix,
        reaction: r.clone(),
        fade_key,
        label: crate::ui::a11y::super_reaction(&r.emoji, r.burst_count, r.me_burst),
        probe: burst_tip::probe(fade_key),
        tip: burst_tip::layer(app, entity, msg, r, true),
    };
    phoenix_chat_ui::reactions::burst_pill(
        props,
        move |on, changed, _, cx| {
            if changed {
                burst_tip::on_pill_hover(&e_hover, ch, id, &rh, true, on, cx);
            }
            if on && let Some(accent) = accent {
                let rh = rh.clone();
                e_hover.update(cx, |_, cx| burst::play(burst::Play { channel: ch, msg: id, token: &rh.emoji, emoji_id: rh.emoji_id, accent, kind: burst::Kind::Hover }, cx));
            }
        },
        move |window, cx| {
            burst_tip::dismiss(fade_key);
            window.refresh();
            e_click.update(cx, |a, cx| a.toggle_burst_reaction(ch, id, &rc, cx));
        },
    )
}

pub fn edit_box(app: &PhoenixApp, entity: &Entity<PhoenixApp>, msg: &Message, cx: &App) -> Option<Div> {
    let ed = app.chat.edit.as_ref().filter(|e| e.id == msg.id)?;
    let input = ed.input.clone();
    let len = input.read(cx).value().chars().count() as i64;
    let (remaining, show_count) = super::composer::char_count(app.backend.premium_tier2(), len);
    let emoji_open = matches!(crate::ui::pickers::open_tab(cx), Some((_, crate::ui::pickers::EmojiTarget::Edit)));
    let fz = |v: f32| z(v * crate::theme::font_scale());
    let pad_y = ((56. - 22. * crate::theme::font_scale()) / 2.).max(0.);
    let e_cancel = entity.clone();
    let e_emoji = entity.clone();
    let area = div()
        .id("edit-box")
        .mt(z(8.))
        .relative()
        .rounded(z(8.))
        .border_1()
        .border_color(tk(idx::BORDER_MUTED))
        .bg(tk(idx::CHAT_BACKGROUND_DEFAULT))
        .child(crate::ui::autocomplete::edit_box_probe())
        .on_mouse_down(gpui::MouseButton::Right, |_, _, cx| cx.stop_propagation())
        .capture_key_down(move |ev, w, cx| {
            if ev.keystroke.key == "escape" && !ev.keystroke.modifiers.shift {
                cx.stop_propagation();
                e_cancel.update(cx, |a, cx| a.cancel_edit(w, cx));
            }
        })
        .child(
            div()
                .relative()
                .min_h(z(if show_count { 88. } else { 56. }))
                .pl(z(15.))
                .flex()
                .items_start()
                .when(show_count, |d| {
                    d.child(
                        div()
                            .absolute()
                            .right(z(14.))
                            .bottom(z(10.))
                            .text_size(z(14.))
                            .line_height(z(18.))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(tk(if remaining < 0 { idx::TEXT_FEEDBACK_CRITICAL } else { idx::TEXT_DEFAULT }))
                            .child(SharedString::from(remaining.to_string())),
                    )
                })
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .pr(z(10.))
                        .py(z(pad_y))
                        .text_size(fz(16.))
                        .line_height(fz(22.))
                        .text_color(c(Palette::TEXT_NORMAL))
                        .child(
                            div().mx(z(-4.)).child(
                                gpui_component::input::Textarea::new(&input)
                                    .token(super::rich_input::render_token)
                                    .context_menu({
                                        let area = input.clone();
                                        move |_, w, _| {
                                            crate::ui::extra_menus::open_textarea(&area, w);
                                            gpui_component::native_menu::NativeMenu::new()
                                        }
                                    })
                                    .appearance(false)
                                    .bordered(false)
                                    .xsmall()
                                    .text_size(fz(16.))
                                    .line_height(fz(22.)),
                            ),
                        ),
                )
                .child(
                    div().mr(z(10.4)).h(z(56.)).flex().items_center().child(
                        crate::ui::states::composer_button_ext("edit-emoji", Icon::Emoji, 18., true)
                            .when(emoji_open, |d| d.bg(c(crate::theme::tok(idx::INTERACTIVE_BACKGROUND_SELECTED))))
                            .on_click(move |_, _, cx| e_emoji.update(cx, |a, cx| a.open_emoji_picker(EmojiTarget::Edit, cx))),
                    ),
                ),
        );
    Some(div().flex().flex_col().min_w_0().child(area).child(operations(entity, |a, w, cx| a.cancel_edit(w, cx), |a, w, cx| a.save_edit(w, cx))))
}

fn operations(
    entity: &Entity<PhoenixApp>,
    cancel: impl Fn(&mut PhoenixApp, &mut Window, &mut gpui::Context<PhoenixApp>) + 'static,
    save: impl Fn(&mut PhoenixApp, &mut Window, &mut gpui::Context<PhoenixApp>) + 'static,
) -> Div {
    let e1 = entity.clone();
    let e2 = entity.clone();
    let link = |id: &'static str, label: gpui::SharedString| {
        div()
            .id(id)
            .text_color(tk(idx::TEXT_LINK))
            .cursor_pointer()
            .hover(|s| s.underline())
            .child(label)
    };
    div()
        .py(z(7.))
        .flex()
        .text_size(z(12.))
        .line_height(z(12.))
        .font_weight(gpui::FontWeight::NORMAL)
        .text_color(tk(idx::TEXT_DEFAULT))
        .whitespace_nowrap()
        .child(crate::t!("edit.escape_to"))
        .child(link("edit-cancel", crate::t!("edit.cancel")).on_click(move |_, w, cx| e1.update(cx, |a, cx| cancel(a, w, cx))))
        .child(crate::t!("edit.enter_to"))
        .child(link("edit-save", crate::t!("edit.save")).on_click(move |_, w, cx| e2.update(cx, |a, cx| save(a, w, cx))))
}

pub fn edit_frame(
    input: &Entity<gpui_component::input::InputState>,
    entity: &Entity<PhoenixApp>,
    cancel: impl Fn(&mut PhoenixApp, &mut Window, &mut gpui::Context<PhoenixApp>) + Clone + 'static,
    save: impl Fn(&mut PhoenixApp, &mut Window, &mut gpui::Context<PhoenixApp>) + 'static,
) -> Div {
    let cancel2 = cancel.clone();
    div()
        .flex()
        .flex_col()
        .min_w_0()
        .child(
            div()
                .id("edit-box")
                .mt(z(8.))
                .min_h(z(56.))
                .px(z(16.))
                .rounded(z(8.))
                .border_1()
                .border_color(tk(idx::BORDER_SUBTLE))
                .bg(tk(idx::CHAT_BACKGROUND_DEFAULT))
                .flex()
                .items_center()
                .text_size(z(16.))
                .text_color(c(Palette::TEXT_NORMAL))
                .capture_key_down({
                    let e = entity.clone();
                    move |ev, w, cx| {
                        if ev.keystroke.key == "escape" {
                            cx.stop_propagation();
                            let cancel = cancel.clone();
                            e.update(cx, |a, cx| cancel(a, w, cx));
                        }
                    }
                })
                .child(div().flex_1().min_w_0().child(Input::new(input).appearance(false).bordered(false)))
                .child(ui::icon(Icon::Emoji, 22., c(Palette::INTERACTIVE))),
        )
        .child(operations(entity, cancel2, save))
}

pub fn thread_chip(app: &PhoenixApp, entity: &Entity<PhoenixApp>, t: &ThreadRef, system: bool) -> AnyElement {
    let e = entity.clone();
    let t2 = t.clone();
    let avatar = crate::thread_recent::get(t.id).and_then(|r| app.users.get(&r.author).map(|u| u.avatar.clone()));
    phoenix_chat_ui::thread_chip::thread_chip(t, system, avatar, move |w, cx| {
        let t = t2.clone();
        e.update(cx, |a, cx| a.open_thread_link(t, w, cx));
    })
}

pub fn thread_spine(top: f32) -> Div {
    let mh = crate::theme::space::md();
    let av = super::msg_avatar_size();
    div()
        .absolute()
        .left(z(mh + av / 2. - 1.))
        .top(crate::theme::fz(top))
        .bottom(z(29.))
        .w(z(super::msg_left() - mh - av / 2. - 4.))
        .border_l_2()
        .border_b_2()
        .rounded_bl(z(8.))
        .border_color(tk(idx::SPINE_DEFAULT))
}

pub fn open_author(entity: &Entity<PhoenixApp>, msg: &Message) -> impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static {
    open_user(entity, msg.author, msg.channel)
}

pub fn open_user(
    entity: &Entity<PhoenixApp>,
    user: crate::model::Id,
    ch: crate::model::Id,
) -> impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static {
    let e = entity.clone();
    move |ev, w, cx| {
        cx.stop_propagation();
        let pos = ev.position();
        let shift = ev.modifiers().shift;
        e.update(cx, |a, cx| {
            if shift {
                if a.sel.channel.is_some() {
                    crate::ui::chat::rich_input::insert_mention(a, format!("<@{}>", user.0), w, cx);
                }
                return;
            }
            let guild = a.channels.get(&ch).and_then(|c| c.guild);
            a.open_profile(user, guild, pos, w, cx)
        });
    }
}

pub fn open_author_menu(entity: &Entity<PhoenixApp>, msg: &Message) -> impl Fn(&gpui::MouseDownEvent, &mut Window, &mut App) + 'static {
    open_user_menu(entity, msg.author, msg.channel)
}

pub fn open_user_menu(
    entity: &Entity<PhoenixApp>,
    user: crate::model::Id,
    ch: crate::model::Id,
) -> impl Fn(&gpui::MouseDownEvent, &mut Window, &mut App) + 'static {
    let e = entity.clone();
    move |ev, w, cx| {
        cx.stop_propagation();
        let guild = e.read(cx).channels.get(&ch).and_then(|c| c.guild);
        crate::ui::user_menu::open(user, guild, ev.position, w);
    }
}
