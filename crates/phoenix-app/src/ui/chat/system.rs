use gpui::{AnyElement, Entity, FontWeight, IntoElement, ParentElement, SharedString, Styled, div, prelude::*};

pub use phoenix_chat_ui::system::*;
use phoenix_chat_ui::system_view::{LinkTarget, SysHost, automod_line, generic_line, icon_el, nitro_notification, with_divider};
use super::icons::ChatIcon;
use crate::{
    app::PhoenixApp,
    model::{Message, MessageKind},
    richtext::RenderedMessage,
    theme::{Palette, c, z},
};

fn user_name(app: &PhoenixApp, uid: crate::model::Id) -> String {
    app.member_nick(uid).or_else(|| app.users.get(&uid).map(|u| u.display_name.clone())).unwrap_or_else(|| crate::t!("sys.someone")).to_string()
}

pub fn ctx_of<'a>(app: &'a PhoenixApp, msg: &'a Message) -> SysCtx<'a> {
    let guild = app.channel_guild(msg.channel);
    let data = msg.sys.as_deref();
    let type_id = effective_type(msg);
    let stream = (type_id == 13)
        .then(|| data.and_then(|d| d.ref_guild.and(d.ref_channel)))
        .flatten()
        .and_then(|ch| app.channels.get(&ch))
        .map(|ch| StreamRef {
            channel: ch.name.to_string(),
            activity: app
                .people
                .activities
                .get(&msg.author)
                .and_then(|v| v.iter().find(|a| matches!(a.kind, crate::presence::ActivityKind::Playing)))
                .map(|a| a.name.to_string()),
            ended_ms: msg.call.as_ref().and_then(|c| c.duration_ms),
        });
    let other = match type_id {
        58..=62 => data.and_then(|d| d.mention).map(|u| user_name(app, u)),
        67 => app
            .channels
            .get(&msg.channel)
            .filter(|c| c.guild.is_none() && c.voice_users.len() == 1)
            .and_then(|c| c.voice_users.first().copied())
            .map(|u| user_name(app, u)),
        _ => None,
    };
    SysCtx {
        type_id,
        content: msg.content.as_ref(),
        group_dm: guild.is_none() && crate::ui::dm_profile_panel::is_group_dm(app, msg.channel),
        forum_post: guild.is_some() && app.thread_state(msg.channel).forum_post,
        guild_name: guild.and_then(|g| app.guilds.iter().find(|x| x.id == g)).map(|g| g.name.as_ref()),
        data,
        stream,
        mine: msg.author == app.me.id,
        other,
        time: if type_id == 36 { alert_time(&msg.content) } else { String::new() },
        names: if type_id == 65 {
            msg.call.as_ref().map(|c| c.participants.iter().filter(|u| **u != msg.author).map(|u| user_name(app, *u)).collect()).unwrap_or_default()
        } else {
            Vec::new()
        },
        call_ms: if type_id == 65 { msg.call.as_ref().and_then(|c| c.duration_ms) } else { None },
    }
}

pub fn hidden(app: &PhoenixApp, msg: &Message) -> bool {
    msg.kind == MessageKind::OtherSystem
        && !matches!(msg.type_id, 24 | 48)
        && (msg.content.is_empty() || !FALLBACK_TYPES.contains(&msg.type_id))
        && generic_in(crate::i18n::locale(), &ctx_of(app, msg)).is_none()
}

pub fn render(app: &PhoenixApp, entity: &Entity<PhoenixApp>, msg: &Message, r: &RenderedMessage) -> Option<AnyElement> {
    if !is_system(msg.kind) {
        return None;
    }
    if let MessageKind::PollResult(poll) = msg.kind {
        let line = poll_result(app, entity, msg, r, poll);
        return Some(with_divider(r, line));
    }
    if msg.type_id == 24 {
        let card = super::automod::render(app, entity, msg, r);
        return Some(with_divider(r, card));
    }
    if msg.type_id == 48 {
        return Some(with_divider(r, nitro_notification(msg, r)));
    }
    if let Some(g) = generic_in(crate::i18n::locale(), &ctx_of(app, msg)) {
        let line = if AUTOMOD_TYPES.contains(&msg.type_id) { automod_line(app, entity, msg, r, g) } else { generic_line(app, entity, msg, r, g) };
        return Some(with_divider(r, line));
    }
    if msg.kind == MessageKind::OtherSystem && (msg.content.is_empty() || !FALLBACK_TYPES.contains(&msg.type_id)) {
        return Some(match r.day_divider.clone() {
            Some(label) => super::day_divider(label).into_any_element(),
            None => div().into_any_element(),
        });
    }
    let target = |t: Option<crate::model::Id>| t.filter(|t| *t != msg.author);
    let other: Option<(crate::model::Id, SharedString, SharedString)> = match msg.kind {
        MessageKind::RecipientAdd(t) | MessageKind::RecipientRemove(t) => target(t).map(|t| {
            let n = app.users.get(&t).map(|u| u.display_name.clone()).unwrap_or_else(|| crate::t!("sys.someone"));
            let tail = if matches!(msg.kind, MessageKind::RecipientAdd(_)) { "sys.recipient_add_tail" } else { "sys.recipient_kick_tail" };
            (t, n, crate::i18n::t(tail, &[]))
        }),
        _ => None,
    };
    let call = (msg.kind == MessageKind::Call).then(|| {
        let active = app.parity.call_messages.get(&msg.channel) == Some(&msg.id);
        call_state(msg.call.as_ref(), active, app.me.id, app.vc.voice_channel == Some(msg.channel))
    });
    let (icon, color, before, after): (ChatIcon, u32, SharedString, SharedString) = match msg.kind {
        MessageKind::Join => {
            let (b, a) = join_text(msg.id.0);
            (ChatIcon::Join, Palette::GREEN, b, a)
        }
        MessageKind::Pin => (ChatIcon::Join, Palette::INTERACTIVE, "".into(), crate::t!("sys.pin_lead")),
        MessageKind::ThreadCreated => (
            ChatIcon::Thread,
            Palette::INTERACTIVE,
            "".into(),
            crate::t!("sys.thread_prefix"),
        ),
        MessageKind::RecipientAdd(t) => match target(t) {
            Some(_) => (ChatIcon::Join, Palette::GREEN, "".into(), crate::t!("sys.recipient_add_named")),
            None => (ChatIcon::Join, Palette::GREEN, "".into(), crate::t!("sys.recipient_add")),
        },
        MessageKind::RecipientRemove(t) => match target(t) {
            Some(_) => (ChatIcon::Join, Palette::RED, "".into(), crate::t!("sys.recipient_kick_named")),
            None => (ChatIcon::Join, Palette::RED, "".into(), crate::t!("sys.recipient_remove")),
        },
        MessageKind::Call => {
            let dur = msg.call.as_ref().and_then(|c| c.duration_ms).map(humanize_text);
            match (call, dur) {
                (Some(CallState::Missed), Some(d)) => (ChatIcon::Join, Palette::GREEN, crate::t!("sys.call_missed_lead"), crate::t!("sys.call_missed_lasted", d = d)),
                (Some(CallState::Missed), None) => (ChatIcon::Join, Palette::GREEN, crate::t!("sys.call_missed_lead"), ".".into()),
                (_, Some(d)) => (ChatIcon::Join, Palette::GREEN, "".into(), crate::t!("sys.call_lasted", d = d)),
                (_, None) => (ChatIcon::Join, Palette::GREEN, "".into(), crate::t!("sys.call")),
            }
        }
        _ => (
            ChatIcon::More,
            Palette::INTERACTIVE,
            "".into(),
            if msg.content.is_empty() { "".into() } else { format!(": {}", msg.content).into() },
        ),
    };
    let glyph = match msg.kind {
        MessageKind::Pin => SysIcon::Named("pin", 18., None),
        MessageKind::Join | MessageKind::RecipientAdd(_) => SysIcon::Asset(ASSET_JOIN),
        MessageKind::RecipientRemove(_) => SysIcon::Asset(ASSET_LEAVE),
        MessageKind::Call if call == Some(CallState::Missed) => SysIcon::Asset(ASSET_CALL_MISSED),
        MessageKind::Call => SysIcon::Asset(ASSET_CALL),
        _ => SysIcon::Glyph(icon, color),
    };
    let joinable = call == Some(CallState::Joinable);
    let thread = if msg.kind == MessageKind::ThreadCreated {
        msg.thread.clone().or_else(|| {
            let tid = msg.sys.as_ref().and_then(|s| s.ref_channel)?;
            let ch = app.channels.get(&tid).or_else(|| app.nav.find_thread(tid));
            let name = ch.map(|c| c.name.clone()).filter(|n| !n.is_empty()).unwrap_or_else(|| msg.content.clone());
            let message_count = app.messages.get(&tid).map_or(0, |e| e.msgs.len() as u32);
            Some(crate::model::ThreadRef { id: tid, name, message_count })
        })
    } else {
        None
    };
    let line = div()
        .id(("sysmsg", msg.id.0))
        .relative()
        .pl(z(80.))
        .pr(z(48.))
        .py(z(2.))
        .mt(z(if r.group_start { 17. } else { 0. }))
        .min_h(z(22.))
        .flex()
        .flex_wrap()
        .items_center()
        .text_size(z(16.))
        .line_height(z(22.))
        .text_color(c(Palette::TEXT_MUTED))
        .child(icon_el(glyph))
        .children(flow(before))
        .child(app.sys_author(entity, msg))
        .children(flow(after))
        .when_some(thread.clone(), |d, t| {
            let (e1, e2) = (entity.clone(), entity.clone());
            let link = |id: (&'static str, u64), text: SharedString| {
                div()
                    .id(id)
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(c(crate::theme::tok(crate::theme::generated::idx::INTERACTIVE_TEXT_ACTIVE)))
                    .cursor_pointer()
                    .hover(|s| s.underline())
                    .child(text)
            };
            let t2 = t.clone();
            d.child(link(("sys-thread-name", msg.id.0), t.name.clone()).on_click(move |_, w, cx| {
                let t = t2.clone();
                e1.update(cx, |a, cx| a.open_thread_link(t, w, cx));
            }))
            .children(flow(crate::t!("sys.thread_see_all")))
            .child(link(("sys-thread-all", msg.id.0), crate::t!("sys.thread_all_link")).on_click(move |_, _, cx| {
                e2.update(cx, |a, cx| a.toggle_threads_popout(cx));
            }))
            .child(".")
        })
        .when(thread.is_none() && msg.kind == MessageKind::ThreadCreated && !msg.content.is_empty(), |d| {
            let e2 = entity.clone();
            let active = c(crate::theme::tok(crate::theme::generated::idx::INTERACTIVE_TEXT_ACTIVE));
            d.child(div().font_weight(FontWeight::MEDIUM).text_color(active).child(msg.content.clone()))
                .children(flow(crate::t!("sys.thread_see_all")))
                .child(
                    div()
                        .id(("sys-thread-all", msg.id.0))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(active)
                        .cursor_pointer()
                        .hover(|s| s.underline())
                        .child(crate::t!("sys.thread_all_link"))
                        .on_click(move |_, _, cx| {
                            e2.update(cx, |a, cx| a.toggle_threads_popout(cx));
                        }),
                )
                .child(".")
        })
        .when(msg.kind == MessageKind::Pin, |d| {
            let (e1, e2) = (entity.clone(), entity.clone());
            let (ch, pinned) = (msg.channel, msg.reply_to);
            let link = |id: (&'static str, u64), text: SharedString| {
                div()
                    .id(id)
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(c(crate::theme::tok(crate::theme::generated::idx::TEXT_STRONG)))
                    .cursor_pointer()
                    .hover(|s| s.underline())
                    .child(text)
            };
            d.child(link(("sys-pin-msg", msg.id.0), crate::t!("sys.pin_link")).on_click(move |_, _, cx| {
                if let Some(id) = pinned {
                    e1.update(cx, |a, cx| a.jump_to_message(ch, id, cx));
                }
            }))
            .children(flow(crate::t!("sys.pin_tail")))
            .child(link(("sys-pin-all", msg.id.0), crate::t!("sys.pin_all")).on_click(move |_, _, cx| {
                e2.update(cx, |a, cx| a.toggle_pins(cx));
            }))
            .child(".")
        })
        .when_some(other, |d, (uid, n, tail)| {
            d.child(
                div()
                    .id(("sys-target", msg.id.0))
                    .on_click(super::message_ext::open_user(entity, uid, msg.channel))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(c(Palette::TEXT_HEADER))
                    .cursor_pointer()
                    .hover(|s| s.underline())
                    .child(n),
            )
            .children(flow(tail))
        })
        .when(joinable, |d| {
            let e = entity.clone();
            let ch = msg.channel;
            d.child(div().ml(z(3.)).child("\u{2014}")).child(
                div()
                    .id(("sys-join-call", msg.id.0))
                    .ml(z(3.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(c(crate::theme::tok(crate::theme::generated::idx::TEXT_LINK)))
                    .cursor_pointer()
                    .hover(|s| s.underline())
                    .child(crate::t!("sys.call_join"))
                    .on_click(move |_, _, cx| {
                        e.update(cx, |a, cx| {
                            a.join_voice(Some(ch), cx);
                            crate::ui::call_view::show(ch);
                            cx.notify();
                        });
                    }),
            )
        })
        .child(
            div()
                .ml(z(6.))
                .text_size(z(12.))
                .text_color(c(Palette::TEXT_MUTED))
                .child(r.time_full.clone()),
        );
    let cta = if msg.kind == MessageKind::Join { welcome_cta(app, entity, msg) } else { None };
    let line: AnyElement = match (cta, thread) {
        (Some(b), _) => div().child(line).child(b).into_any_element(),
        (None, Some(t)) => div()
            .relative()
            .child(line)
            .child(div().pl(z(80.)).pr(z(30.)).pb(z(2.)).flex().child(super::message_ext::thread_chip(app, entity, &t, true)))
            .child(super::message_ext::thread_spine(28. + if r.group_start { 17. } else { 0. }))
            .into_any_element(),
        (None, None) => line.into_any_element(),
    };
    Some(match r.day_divider.clone() {
        Some(label) => div().child(super::day_divider(label)).child(line).into_any_element(),
        None => line,
    })
}

fn welcome_cta(app: &PhoenixApp, entity: &Entity<PhoenixApp>, msg: &Message) -> Option<AnyElement> {
    let bot = app.users.get(&msg.author).is_some_and(|u| u.bot);
    let blocked = app.nav.extras.get(&msg.channel).is_some_and(|x| x.send_blocked);
    let guild = app.channels.get(&msg.channel).and_then(|c| c.guild)?;
    let suppressed = app.guilds.iter().find(|g| g.id == guild).is_none_or(|g| g.system_channel_flags & SUPPRESS_JOIN_NOTIFICATION_REPLIES != 0);
    if bot || blocked || suppressed {
        return None;
    }
    let (sticker, apng) = wave_sticker(app.me.id.0, msg.id.0);
    let label = crate::t!("sys.wave");
    let icon = if apng {
        gpui::img(SharedString::from(format!("https://media.discordapp.net/stickers/{sticker}.png?size=40")))
    } else {
        crate::media::lottie::image(crate::media::lottie::url(sticker), 40, true)
    };
    let button = crate::ui::controls::button(("wave-cta", msg.id.0), SharedString::default(), crate::ui::controls::BtnKind::Secondary)
        .h(z(32.))
        .px(z(12.))
        .text_size(z(14.))
        .gap(z(4.))
        .child(icon.flex_none().size(z(20.)))
        .child(label);
    let (e, channel, target) = (entity.clone(), msg.channel, msg.id);
    Some(
        div()
            .flex()
            .pl(z(80.))
            .pt(z(4.))
            .mb(z(2.))
            .child(button.on_click(move |_, _, cx| {
                e.update(cx, |a, cx| crate::ui::pickers::detach(a.backend.greet(channel, Some(guild), target, crate::model::Id(sticker)), cx));
            }))
            .into_any_element(),
    )
}

fn poll_result(app: &PhoenixApp, entity: &Entity<PhoenixApp>, msg: &Message, r: &RenderedMessage, poll: Option<crate::model::Id>) -> AnyElement {
    use crate::theme::{generated::idx, tok};
    let tk = |i: usize| c(tok(i));
    let name: SharedString = msg
        .author_nick
        .clone()
        .or_else(|| app.member_nick(msg.author))
        .or_else(|| app.users.get(&msg.author).map(|u| u.display_name.clone()))
        .unwrap_or_else(|| crate::t!("sys.someone"));
    let (name_color, name_gradient) = app.author_role_style(msg.author);
    let name_color = name_color.map(c).unwrap_or_else(|| tk(idx::INTERACTIVE_TEXT_ACTIVE));
    let question = truncate_question(poll_field(msg, "poll_question_text").unwrap_or(""));
    let votes: u32 = poll_field(msg, "victor_answer_votes").and_then(|v| v.parse().ok()).unwrap_or(0);
    let total: u32 = poll_field(msg, "total_votes").and_then(|v| v.parse().ok()).unwrap_or(0);
    let victor = poll_field(msg, "victor_answer_text").map(str::to_string);
    let emoji = poll_field(msg, "victor_answer_emoji_name").map(str::to_string);
    let emoji_id = poll_field(msg, "victor_answer_emoji_id").map(str::to_string);
    let (ch, e1, e2) = (msg.channel, entity.clone(), entity.clone());
    let link = |id: (&'static str, u64), text: SharedString, color: gpui::Hsla| {
        div().id(id).font_weight(FontWeight::MEDIUM).text_color(color).cursor_pointer().hover(|s| s.underline()).child(text)
    };
    let line = div()
        .id(("sysmsg", msg.id.0))
        .relative()
        .pl(z(80.))
        .pr(z(48.))
        .py(z(2.))
        .min_h(z(22.))
        .flex()
        .flex_wrap()
        .items_center()
        .text_size(z(16.))
        .line_height(z(22.))
        .text_color(c(Palette::TEXT_MUTED))
        .child(
            div().absolute().left(z(36.)).top(z(7.)).child(gpui::svg().path(crate::icons::path("attach/poll")).size(z(16.)).text_color(tk(idx::INTERACTIVE_ICON_DEFAULT))),
        )
        .children({
            let q = link(("sys-poll-q", msg.id.0), question.into(), tk(idx::INTERACTIVE_TEXT_ACTIVE))
                .on_click(move |_, _, cx| {
                    if let Some(p) = poll {
                        e1.update(cx, |a, cx| a.jump_to_message(ch, p, cx));
                    }
                })
                .into_any_element();
            let author_user = app.users.get(&msg.author);
            let author = crate::fonts::styled_name(
                div().id(("sys-poll-author", msg.id.0)).font_weight(FontWeight::MEDIUM).text_color(name_color).cursor_pointer().hover(|s| s.underline()),
                author_user,
                false,
            )
            .on_click(super::message_ext::open_user(entity, msg.author, msg.channel))
            .child(crate::fonts::role_name_text(name, author_user, 16., app.sel.guild.is_some(), name_gradient, false))
            .into_any_element();
            let t = |k: &str| crate::i18n::t(k, &[]).into_any_element();
            if crate::i18n::locale() == "en" {
                vec![author, t("sys.poll_closed_b"), q, t("sys.poll_closed_c")]
            } else {
                vec![t("sys.poll_closed_a"), q, t("sys.poll_closed_b"), author, t("sys.poll_closed_c")]
            }
        })
        .child(div().ml(z(6.)).text_size(z(12.)).text_color(c(Palette::TEXT_MUTED)).child(r.time_full.clone()));
    let pct = if total == 0 { 0 } else { (votes as f64 * 100. / total as f64).round() as u32 };
    let emoji_el = emoji.map(|n| {
        let src: SharedString = match emoji_id {
            Some(id) => format!("https://cdn.discordapp.com/emojis/{id}.webp?size=48").into(),
            None => crate::media::emoji::twemoji_url(&n).unwrap_or_default(),
        };
        div()
            .size(z(40.))
            .flex_none()
            .rounded(z(8.))
            .bg(tk(idx::BACKGROUND_MOD_SUBTLE))
            .flex()
            .items_center()
            .justify_center()
            .child(gpui::img(src).size(z(22.)))
    });
    let has_image = emoji_el.is_some();
    let description = if victor.is_some() && votes > 0 {
        div()
            .flex()
            .flex_col()
            .gap(z(2.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(z(4.))
                    .child(
                        div()
                            .min_w_0()
                            .overflow_hidden()
                            .text_ellipsis()
                            .whitespace_nowrap()
                            .text_size(z(14.))
                            .line_height(z(18.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(tk(idx::TEXT_DEFAULT))
                            .child(victor.unwrap_or_default()),
                    )
                    .child(crate::ui::components::voted_check(16. * crate::theme::zoom(), true, true)),
            )
            .child(div().text_size(z(12.)).line_height(z(16.)).font_weight(FontWeight::MEDIUM).text_color(tk(idx::TEXT_MUTED)).child(crate::t!("sys.poll_winner", pct = pct)))
    } else {
        div().text_size(z(14.)).line_height(z(18.)).font_weight(FontWeight::SEMIBOLD).text_color(tk(idx::TEXT_DEFAULT)).child(crate::t!("sys.poll_no_winner"))
    };
    let card = div()
        .ml(z(80.))
        .mt(z(8.))
        .mb(z(2.))
        .w_full()
        .max_w(z(376. + (if has_image { 24. } else { 32. }) + 2.))
        .py(z(8.))
        .pl(z(if has_image { 8. } else { 16. }))
        .pr(z(16.))
        .rounded(z(8.))
        .bg(tk(idx::BACKGROUND_SURFACE_HIGH))
        .border_1()
        .border_color(tk(idx::BORDER_SUBTLE))
        .flex()
        .items_center()
        .gap(z(8.))
        .children(emoji_el)
        .child(div().flex_1().min_w_0().overflow_hidden().child(description))
        .child(crate::ui::controls::button_sm(("sys-poll-view", msg.id.0), crate::t!("sys.poll_view"), crate::ui::controls::BtnKind::Secondary).on_click(move |_, _, cx| {
            if let Some(p) = poll {
                e2.update(cx, |a, cx| a.jump_to_message(ch, p, cx));
            }
        }));
    let mentioned = msg.author == app.me.id;
    let (bg, hover) = if mentioned {
        (Some(idx::MESSAGE_MENTIONED_BACKGROUND_DEFAULT), idx::MESSAGE_MENTIONED_BACKGROUND_HOVER)
    } else {
        (None, idx::MESSAGE_BACKGROUND_HOVER)
    };
    div()
        .id(("sysmsg-poll", msg.id.0))
        .relative()
        .mt(z(if r.group_start { 17. } else { 0. }))
        .py(z(2.))
        .flex()
        .flex_col()
        .when_some(bg, |d, b| d.bg(tk(b)))
        .hover(move |s| s.bg(tk(hover)))
        .when(mentioned, |d| d.child(div().absolute().left_0().top_0().bottom_0().w(z(2.)).bg(tk(idx::ICON_FEEDBACK_WARNING))))
        .child(line)
        .child(div().flex().pr(z(48.)).child(card))
        .into_any_element()
}

fn flow(text: SharedString) -> Vec<SharedString> {
    super::message_ext::words(&text, 0..text.len()).into_iter().map(|r| SharedString::from(text[r].to_owned())).collect()
}

impl SysHost for PhoenixApp {
    fn sys_author(&self, entity: &Entity<PhoenixApp>, msg: &Message) -> AnyElement {
        let (name_color, name_gradient) = self.author_role_style(msg.author);
        let name_color = name_color.map(c).unwrap_or_else(|| c(Palette::TEXT_HEADER));
        let author = self.users.get(&msg.author);
        crate::fonts::styled_name(
            div().font_weight(FontWeight::MEDIUM).text_color(name_color).cursor_pointer().hover(|s| s.underline()),
            author,
            false,
        )
        .id(("sys-author", msg.id.0))
        .on_click(super::message_ext::open_user(entity, msg.author, msg.channel))
        .child(crate::fonts::role_name_text(phoenix_chat_ui::system_view::author_name(self, msg), author, 16., self.sel.guild.is_some(), name_gradient, false))
        .into_any_element()
    }

    fn sys_link(&mut self, link: SysLink, target: LinkTarget, cx: &mut gpui::Context<Self>) {
        let guild = self.channel_guild(target.channel);
        match link {
            SysLink::EditGroup => self.open_edit_group(target.channel, cx),
            SysLink::Guild => {
                if let Some(gid) = guild {
                    self.select_guild(Some(gid), cx);
                }
            }
            SysLink::GuildSettings => {
                if let Some(gid) = guild {
                    let section = crate::ui::modals::server_settings::section_index("menu.gs.access");
                    self.open_server_settings(gid, section, cx);
                }
            }
            SysLink::JoinStream => {
                if let Some(ch) = target.ref_channel {
                    let key = crate::voice::stream::key(target.ref_guild.map(|g| g.0), ch.0, target.author.0);
                    crate::ui::voice_row::watch_from_sidebar(self, key, cx);
                }
            }
            SysLink::HelpCenter | SysLink::Followed | SysLink::Learn | SysLink::Inert => {}
        }
    }

    fn sys_bot_tag(verified: bool, label: SharedString) -> gpui::Div {
        super::bot_tag_label(verified, label)
    }
}
