use gpui::{
    AnyElement, Entity, FontWeight, IntoElement, ParentElement, SharedString, Styled, div,
    prelude::*,
};

use super::system::{Seg, parse_template, split_words};
use super::tk;
use crate::{
    app::PhoenixApp,
    model::{Id, Message},
    richtext::RenderedMessage,
    theme::{Palette, c, generated::idx, z},
};

pub use phoenix_chat_ui::automod::*;

fn name_header(header_text: Vec<AnyElement>, time: SharedString) -> gpui::Div {
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .min_h(z(22.))
        .child(
            div()
                .mr(z(4.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(tk(idx::TEXT_BRAND))
                .child(crate::t!("sys.automod")),
        )
        .child(
            super::bot_tag_label(true, crate::t!("sys.official"))
                .ml_0()
                .mr(z(4.))
                .mt_0(),
        )
        .children(header_text)
        .child(
            div()
                .ml(z(4.))
                .text_size(z(12.))
                .line_height(z(22.))
                .text_color(c(Palette::TEXT_MUTED))
                .child(time),
        )
}

fn channel_chip(
    app: &PhoenixApp,
    entity: &Entity<PhoenixApp>,
    msg: &Message,
    ch: Option<Id>,
) -> AnyElement {
    let src = ch.map_or_else(|| "<#0>".to_string(), |id| format!("<#{}>", id.0));
    let parsed = crate::markdown::parse(&src, &app.resolver_with_sounds(&[], msg.channel));
    let blocks = crate::richtext::render_blocks(&parsed, &|_| false, tk(idx::TEXT_DEFAULT));
    match blocks.first().and_then(|b| b.text()) {
        Some(t) => super::rich(entity, msg.id, CHANNEL_BLOCK, t, None),
        None => div().into_any_element(),
    }
}

fn username(
    app: &PhoenixApp,
    entity: &Entity<PhoenixApp>,
    msg: &Message,
    uid: Id,
    key: &'static str,
) -> AnyElement {
    let user = app.users.get(&uid);
    let (name_color, gradient) = app.author_role_style(uid);
    let name_color = name_color.map(c).unwrap_or_else(|| c(Palette::TEXT_HEADER));
    let name: SharedString = msg
        .author_nick
        .clone()
        .filter(|_| uid == msg.author)
        .or_else(|| app.member_nick(uid))
        .or_else(|| user.map(|u| u.display_name.clone()))
        .unwrap_or_else(|| crate::t!("sys.someone"));
    crate::fonts::styled_name(
        div()
            .font_weight(FontWeight::MEDIUM)
            .text_color(name_color)
            .cursor_pointer()
            .hover(|s| s.underline()),
        user,
        false,
    )
    .id((key, msg.id.0))
    .on_click(super::message_ext::open_user(entity, uid, msg.channel))
    .child(crate::fonts::role_name_text(
        name,
        user,
        16.,
        app.sel.guild.is_some(),
        gradient,
        false,
    ))
    .into_any_element()
}

fn header_text(
    app: &PhoenixApp,
    entity: &Entity<PhoenixApp>,
    msg: &Message,
    d: &Data,
) -> Vec<AnyElement> {
    let ch = d
        .get("channel_id")
        .and_then(|v| v.parse::<u64>().ok())
        .map(Id);
    let iu = interaction_user(d).filter(|u| app.users.contains_key(u));
    let h = header(d, iu.is_some());
    let (key, with_channel) = match h {
        Header::Plain(k) => (k, false),
        Header::Channel(k) | Header::AppMessage(k) => (k, true),
        Header::AppModal(k) => (k, false),
    };
    let strong = |w: String| {
        div()
            .text_color(tk(idx::TEXT_STRONG))
            .child(w)
            .into_any_element()
    };
    let bold = |w: String| {
        div()
            .text_color(tk(idx::TEXT_STRONG))
            .font_weight(FontWeight::SEMIBOLD)
            .child(w)
            .into_any_element()
    };
    let app_name = d.get("application_name").unwrap_or_default().to_string();
    let mut out = Vec::new();
    for seg in parse_template(
        &crate::i18n::t(key, &[]),
        &[("ch", String::new()), ("app", app_name)],
    ) {
        match seg {
            Seg::Link(..) if with_channel => out.push(channel_chip(app, entity, msg, ch)),
            Seg::Name(n) if n == "owner" => {
                out.push(username(app, entity, msg, msg.author, "automod-owner"))
            }
            Seg::Name(n) if n == "iu" => {
                if let Some(u) = iu {
                    out.push(username(app, entity, msg, u, "automod-iu"));
                }
            }
            Seg::Strong(t) => out.extend(split_words(&t).into_iter().map(bold)),
            Seg::Text(t) | Seg::Name(t) | Seg::Link(_, t) => {
                out.extend(split_words(&t).into_iter().map(strong))
            }
            Seg::Author => {}
        }
    }
    out
}

fn flagged_message(
    app: &PhoenixApp,
    entity: &Entity<PhoenixApp>,
    msg: &Message,
    d: &Data,
    footer_row: Vec<Foot>,
    reason: Option<String>,
) -> AnyElement {
    let user = app.users.get(&msg.author);
    let author = username(app, entity, msg, msg.author, "automod-author");
    let revealed = |i: usize| app.view.revealed.contains(&(msg.id, i));
    let segments = highlight(&d.content, d.get("keyword_matched_content"));
    let rich = crate::richtext::highlighted_inline(
        &segments,
        &app.resolver_with_sounds(&[], msg.channel),
        &revealed,
        tk(idx::TEXT_DEFAULT),
        tk(idx::YELLOW_300).opacity(0.3),
    );
    let content =
        (!rich.text.is_empty()).then(|| super::rich(entity, msg.id, CONTENT_BLOCK, &rich, None));
    let row: Vec<AnyElement> = footer_row
        .into_iter()
        .map(|f| match f {
            Foot::Text(t) => small(t, idx::TEXT_MUTED).min_w_0().into_any_element(),
            Foot::Dot => dot().mx(z(8.)).mt(z(6.)).into_any_element(),
        })
        .collect();
    let avatar_px = f32::from(z(40.));
    div()
        .mt(z(4.))
        .p(z(12.))
        .rounded_t(z(8.))
        .bg(tk(idx::BACKGROUND_BASE_LOWER))
        .child(
            div()
                .relative()
                .ml(z(-4.))
                .pl(z(76.))
                .pr(z(48.))
                .py(z(2.))
                .min_h(z(44.))
                .child(
                    div()
                        .absolute()
                        .left(z(16.))
                        .top(z(2.))
                        .size(z(40.))
                        .child(crate::ui::avatar(user, avatar_px)),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .h(z(22.))
                        .line_height(z(22.))
                        .child(author)
                        .when_some(user.and_then(|u| u.tag.clone()), |d, tg| {
                            d.child(crate::ui::tag_popout::clickable(
                                super::server_tag_chip(&tg, false),
                                ("automod-tag", msg.id.0),
                                user.and_then(|u| u.tag_guild),
                                &tg,
                                entity.clone(),
                            ))
                        }),
                )
                .child(div().text_color(tk(idx::TEXT_DEFAULT)).children(content))
                .when(!row.is_empty(), |el| {
                    el.child(div().flex().items_start().mt(z(2.)).children(row))
                })
                .children(reason.map(|r| {
                    div()
                        .mt(z(4.))
                        .px(z(8.))
                        .pt(z(4.))
                        .pb(z(6.))
                        .rounded(z(4.))
                        .line_height(z(20.))
                        .bg(tk(idx::BACKGROUND_MOD_NORMAL))
                        .child(small(r, idx::TEXT_DEFAULT))
                })),
        )
        .into_any_element()
}

fn message_card(
    app: &PhoenixApp,
    entity: &Entity<PhoenixApp>,
    msg: &Message,
    r: &RenderedMessage,
    d: &Data,
) -> AnyElement {
    let code = crate::i18n::locale();
    let guild = app.channel_guild(msg.channel);
    let manage = crate::actions::has(app, guild, crate::actions::MANAGE_MESSAGES)
        || crate::actions::has(app, guild, crate::actions::ADMINISTRATOR);
    let b = buttons(d, manage);
    let embed_ch = d.get("channel_id").and_then(|v| v.parse::<u64>().ok());
    let mid = msg.id.0;
    let channel = msg.channel;
    let mut actions: Vec<AnyElement> = vec![
        shield_action(
            ("am-actions", mid),
            super::message_ext::open_user(entity, msg.author, msg.channel),
            false,
        )
        .into_any_element(),
    ];
    if b.jump {
        let e = entity.clone();
        actions.push(dot().into_any_element());
        actions.push(
            footer_action(
                text_button(("am-jump", mid), crate::t!("sys.am_jump"), false).on_click(
                    move |_, _, cx| {
                        if let Some(ch) = embed_ch {
                            e.update(cx, |a, cx| a.jump_to_message(Id(ch), Id(mid), cx));
                        }
                    },
                ),
            )
            .into_any_element(),
        );
    }
    let gid = guild.map_or(0, |g| g.0);
    let e = entity.clone();
    actions.push(dot().into_any_element());
    actions.push(
        footer_action(
            text_button(("am-report", mid), crate::t!("sys.am_report"), false).on_click(
                move |_, _, cx| {
                    e.update(cx, |a, cx| {
                        a.blocked_write(
                            crate::actions::guard::GuardedWrite::automod_alert_action(
                                gid,
                                channel.0,
                                mid,
                                ACTION_SUBMIT_FEEDBACK,
                            ),
                            cx,
                        )
                    });
                },
            ),
        )
        .into_any_element(),
    );
    if b.delete {
        let e = entity.clone();
        actions.push(dot().into_any_element());
        actions.push(
            footer_action(
                text_button(("am-delete", mid), crate::t!("sys.am_delete"), false).on_click(
                    move |_, _, cx| {
                        e.update(cx, |a, cx| {
                            a.blocked_write(
                                crate::actions::guard::GuardedWrite::automod_alert_action(
                                    gid,
                                    channel.0,
                                    mid,
                                    ACTION_DELETE_USER_MESSAGE,
                                ),
                                cx,
                            )
                        });
                    },
                ),
            )
            .into_any_element(),
        );
    }
    let icons: Vec<AnyElement> = alert_actions(d)
        .unwrap_or_default()
        .iter()
        .filter_map(action_icon)
        .collect();
    let foot = footer(code, d);
    let reason = d.get("decision_reason").map(str::to_string);
    let group: SharedString = format!("automod-{mid}").into();
    frame(
        msg,
        r,
        group,
        vec![
            name_header(header_text(app, entity, msg, d), r.time_full.clone()).into_any_element(),
            flagged_message(app, entity, msg, d, foot, reason),
            div()
                .rounded_b(z(8.))
                .bg(tk(idx::BACKGROUND_BASE_LOWEST))
                .line_height(z(20.))
                .pt(z(2.))
                .px(z(18.))
                .pb(z(4.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .ml(z(-8.))
                        .children(actions)
                        .when(!icons.is_empty(), |el| {
                            el.child(div().ml_auto().flex().items_center().children(icons))
                        }),
                )
                .into_any_element(),
        ],
    )
}

fn ago(ts: chrono::DateTime<chrono::FixedOffset>) -> String {
    crate::ui::settings::sessions::from_now(
        chrono::Utc::now().signed_duration_since(ts).num_seconds(),
    )
}

fn notification_card(
    app: &PhoenixApp,
    entity: &Entity<PhoenixApp>,
    msg: &Message,
    r: &RenderedMessage,
    d: &Data,
) -> AnyElement {
    let code = crate::i18n::locale();
    let mid = msg.id.0;
    let guild = app.channel_guild(msg.channel);
    let kind = notice(d);
    let body = match kind {
        Notice::Raid => {
            let rc = raid_card(code, d);
            let mut sub: Vec<AnyElement> = rc
                .subheader
                .iter()
                .map(|s| small(s.clone(), idx::TEXT_DEFAULT).into_any_element())
                .collect();
            if let Some(t) = rc.began {
                sub.push(dot().into_any_element());
                sub.push(small(ago(t), idx::TEXT_DEFAULT).into_any_element());
            }
            let content = rc.began.map(|t| {
                let dt = super::system::format_alert(
                    code,
                    t.with_timezone(&chrono::Local).naive_local(),
                );
                muted_body(crate::i18n::t("sys.am_began", &[("dt", &dt)]))
            });
            let show = crate::actions::has(app, guild, crate::actions::MANAGE_GUILD)
                || crate::actions::has(app, guild, crate::actions::ADMINISTRATOR);
            let footer = show.then(|| {
                let e = entity.clone();
                div()
                    .flex()
                    .items_center()
                    .child(shield_action(
                        ("am-raid-actions", mid),
                        super::message_ext::open_user(entity, msg.author, msg.channel),
                        true,
                    ))
                    .child(dot())
                    .child(footer_action(
                        text_button(("am-resolve", mid), crate::t!(rc.resolve), true).on_click(
                            move |_, _, cx| {
                                e.update(cx, |a, cx| a.parity_toast(crate::t!("acct.blocked"), cx));
                            },
                        ),
                    ))
                    .into_any_element()
            });
            let (icon, title) = if rc.dm {
                ("settings/circle-error", "sys.am_dm_raid")
            } else {
                ("mod/chat-warning", "sys.am_join_raid")
            };
            card(
                card_header(icon, idx::TEXT_FEEDBACK_CRITICAL, crate::t!(title)),
                Some(
                    div()
                        .flex()
                        .items_center()
                        .gap(z(4.))
                        .children(sub)
                        .into_any_element(),
                ),
                content,
                footer,
            )
        }
        Notice::MentionRaid => {
            let sub = d
                .get("raid_datetime")
                .and_then(|v| chrono::DateTime::parse_from_rfc3339(v.trim()).ok())
                .map(|t| small(ago(t), idx::TEXT_DEFAULT).into_any_element());
            let gid = guild.map_or(0, |g| g.0);
            let (e1, e2) = (entity.clone(), entity.clone());
            let footer = div()
                .flex()
                .items_center()
                .child(footer_action(
                    text_button(
                        ("am-unrestrict", mid),
                        crate::t!("sys.am_remove_restrictions"),
                        true,
                    )
                    .on_click(move |_, _, cx| {
                        e1.update(cx, |a, cx| {
                            a.blocked_write(
                                crate::actions::guard::GuardedWrite::automod_clear_mention_raid(
                                    gid,
                                ),
                                cx,
                            )
                        });
                    }),
                ))
                .child(dot())
                .child(footer_action(
                    text_button(("am-configure", mid), crate::t!("sys.am_configure"), true)
                        .on_click(move |_, _, cx| {
                            if let Some(g) = guild {
                                let section = crate::ui::modals::server_settings::section_index(
                                    "menu.gs.safety",
                                );
                                e2.update(cx, |a, cx| a.open_server_settings(g, section, cx));
                            }
                        }),
                ))
                .into_any_element();
            card(
                card_header(
                    "settings/circle-error",
                    idx::TEXT_FEEDBACK_CRITICAL,
                    crate::t!("sys.am_mention_raid"),
                ),
                sub,
                Some(muted_body(crate::t!("sys.am_mention_body"))),
                Some(footer),
            )
        }
        Notice::AlertsEnabled => {
            let by = d
                .get("action_by_user_id")
                .and_then(|v| v.parse::<u64>().ok())
                .map(Id)
                .and_then(|u| app.users.get(&u).map(|x| (u, x)));
            let mut sub: Vec<AnyElement> = Vec::new();
            if let Some((uid, user)) = by {
                let color = app
                    .author_role_style(uid)
                    .0
                    .map(c)
                    .unwrap_or_else(|| tk(idx::TEXT_DEFAULT));
                sub.push(
                    div()
                        .flex()
                        .items_center()
                        .gap(z(4.))
                        .child(small(crate::t!("sys.am_enabled_by"), idx::TEXT_DEFAULT))
                        .child(
                            div()
                                .id(("am-enabled-by", mid))
                                .flex()
                                .items_center()
                                .cursor_pointer()
                                .on_click(super::message_ext::open_user(entity, uid, msg.channel))
                                .child(
                                    div()
                                        .size(z(16.))
                                        .child(crate::ui::avatar(Some(user), f32::from(z(16.)))),
                                )
                                .child(
                                    div()
                                        .text_size(z(12.))
                                        .line_height(z(16.))
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(color)
                                        .child(format!(" @{}", user.name)),
                                ),
                        )
                        .into_any_element(),
                );
            }
            sub.push(dot().into_any_element());
            sub.push(
                small(
                    crate::ui::settings::sessions::from_now(
                        chrono::Utc::now().timestamp() - msg.timestamp,
                    ),
                    idx::TEXT_DEFAULT,
                )
                .into_any_element(),
            );
            card(
                card_header(
                    "settings-info",
                    idx::TEXT_FEEDBACK_POSITIVE,
                    crate::t!("sys.am_alerts_on"),
                ),
                Some(
                    div()
                        .flex()
                        .items_center()
                        .gap(z(4.))
                        .children(sub)
                        .into_any_element(),
                ),
                Some(muted_body(crate::t!("sys.am_alerts_body"))),
                None,
            )
        }
        Notice::InteractionBlocked => card(
            card_header(
                "settings/circle-error",
                idx::TEXT_DEFAULT,
                crate::t!("sys.am_app_blocked"),
            ),
            None,
            Some(muted_body(crate::t!("sys.am_app_body"))),
            None,
        ),
        Notice::Unsupported => card(
            card_header(
                "settings/circle-error",
                idx::TEXT_DEFAULT,
                crate::t!("sys.am_unsupported"),
            ),
            None,
            Some(muted_body(crate::t!("sys.am_unsupported_body"))),
            None,
        ),
    };
    let alert = matches!(kind, Notice::Raid);
    let extra: Vec<AnyElement> = if alert {
        split_words(&crate::t!("sys.am_safety_alert"))
            .into_iter()
            .map(|w| {
                div()
                    .text_color(tk(idx::TEXT_STRONG))
                    .child(w)
                    .into_any_element()
            })
            .collect()
    } else {
        Vec::new()
    };
    let group: SharedString = format!("automod-{mid}").into();
    frame(
        msg,
        r,
        group,
        vec![
            name_header(extra, r.time_full.clone()).into_any_element(),
            body,
        ],
    )
}

pub fn render(
    app: &PhoenixApp,
    entity: &Entity<PhoenixApp>,
    msg: &Message,
    r: &RenderedMessage,
) -> AnyElement {
    let d = data(msg).unwrap_or_default();
    if d.notification {
        notification_card(app, entity, msg, r, &d)
    } else {
        message_card(app, entity, msg, r, &d)
    }
}
