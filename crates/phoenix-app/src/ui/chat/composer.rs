pub use phoenix_chat_ui::composer::*;
use gpui::{Context, IntoElement, SharedString, Window, prelude::*};

use super::state::{EmojiTarget, Tray};
use crate::{
    app::PhoenixApp,
    assets::Icon,
    theme::{c, generated::idx},
    ui::icon_button,
};

fn reply_bar(app: &PhoenixApp, cx: &mut Context<PhoenixApp>) -> Option<impl IntoElement + use<>> {
    let rid = app.composing.replying_to?;
    let e = app.messages.get(&app.sel.channel?)?;
    let m = e.msgs.iter().find(|m| m.id == rid)?;
    let name = app.users.get(&m.author).map(|u| u.display_name.clone()).unwrap_or_else(|| crate::t!("common.unknown"));
    let own = m.author == app.me.id;
    let cancel = icon_button("cancel-reply", Icon::Close, super::tk(idx::INTERACTIVE_TEXT_DEFAULT), 16.);
    Some(phoenix_chat_ui::composer_bars::reply_bar(
        name,
        own,
        app.chat.reply_mention,
        cancel,
        |a: &mut PhoenixApp, cx| {
            a.chat.reply_mention = !a.chat.reply_mention;
            cx.notify();
        },
        |a: &mut PhoenixApp, cx| {
            a.composing.replying_to = None;
            cx.notify();
        },
        cx,
    ))
}

pub(super) fn upload_tray_for(app: &PhoenixApp, cx: &mut Context<PhoenixApp>) -> Option<gpui::AnyElement> {
    upload_tray(app, Tray::Chat, cx).map(IntoElement::into_any_element)
}

pub(super) fn thread_upload_tray(app: &PhoenixApp, cx: &mut Context<PhoenixApp>) -> Option<gpui::AnyElement> {
    upload_tray(app, Tray::Thread, cx).map(IntoElement::into_any_element)
}

fn upload_tray(app: &PhoenixApp, which: Tray, cx: &mut Context<PhoenixApp>) -> Option<impl IntoElement + use<>> {
    app.start_upload_previews(cx);
    let hero_ch = if which == Tray::Chat { super::announce::channel(app) } else { None };
    let files = app.tray(which);
    if files.iter().all(|f| super::announce::is_hero(hero_ch, f)) {
        return None;
    }
    let events = phoenix_chat_ui::composer_bars::TrayEvents {
        spoiler: |a: &mut PhoenixApp, which, ix, cx| a.toggle_upload_spoiler(which, ix, cx),
        edit: open_upload_edit,
        remove: |a: &mut PhoenixApp, which, ix, cx| a.remove_upload(which, ix, cx),
    };
    Some(phoenix_chat_ui::composer_bars::upload_tray(which, files.iter().enumerate().filter(|(_, f)| !super::announce::is_hero(hero_ch, f)), events, cx))
}

fn can_attach(app: &PhoenixApp) -> bool {
    phoenix_chat_ui::composer_input::can_attach(app)
}

fn attach_click(a: &mut PhoenixApp, ev: &gpui::ClickEvent, cx: &mut Context<PhoenixApp>) {
    if ev.click_count() >= 2 {
        a.chat.attach_menu = false;
        if can_attach(a) {
            a.prompt_attach(cx);
        }
    } else {
        a.chat.attach_menu = !a.chat.attach_menu;
    }
    cx.notify();
}

fn attach_menu(app: &PhoenixApp, cx: &mut Context<PhoenixApp>) -> Option<gpui::AnyElement> {
    use crate::ui::context_menu::MenuItem;
    use phoenix_chat_ui::composer_input::{AttachMenu, can_poll, can_start_thread};
    if !app.chat.attach_menu {
        return None;
    }
    let ch = app.sel.channel?;
    let menu = AttachMenu::new(
        ch,
        |a: &mut PhoenixApp| a.chat.attach_menu = false,
        |a: &mut PhoenixApp, cx| {
            if can_attach(a) {
                a.prompt_attach(cx);
            }
        },
        cx,
    );
    let attach_ok = can_attach(app);
    let mut items = Vec::new();
    if attach_ok {
        items.push(menu.item(crate::t!("attach.upload"), "attach/file-up", |a, _, _, cx| a.prompt_attach(cx)));
    }
    if attach_ok && !app.composer.read(cx).value().trim().is_empty() {
        items.push(menu.item(crate::t!("attach.text_file"), "attach/file-up", |a, _, w, cx| a.upload_text_as_file(w, cx)));
    }
    if can_start_thread(app, ch) {
        items.push(menu.item(crate::t!("attach.thread"), "attach/thread-plus", |a, ch, w, cx| a.open_create_thread(ch, w, cx)));
    }
    if can_poll(app, ch) {
        items.push(menu.item(crate::t!("attach.poll"), "attach/poll", |_, ch, w, _cx| {
            crate::actions::open_modal(crate::ui::modals::Modal::CreatePoll(crate::ui::modals::poll_create::State::new(ch)), Some(w));
        }));
    }
    items.push(menu.item(crate::t!("attach.apps"), "apps", |a, _, w, cx| {
        a.composer.update(cx, |s, cx| {
            if s.value().is_empty() {
                super::rich_input::set_value_at_end(s, "/".into(), w, cx);
            }
            s.focus(w, cx);
        });
    }));
    if let Some(me) = menu.entity.upgrade() {
        items.push(MenuItem::submenu_with_icon(crate::t!("attach.schedule"), "inbox/schedule", super::scheduled::menu_items(&me, ch)));
    }
    items.push(menu.item(crate::t!("attach.voice"), "mic", |a, _, _, cx| super::voice_message::start(a, cx)));
    menu.render(items)
}

pub fn render(app: &PhoenixApp, window: &mut Window, cx: &mut Context<PhoenixApp>) -> gpui::AnyElement {
    if let Some(notice) = system_dm_notice(app) {
        return notice;
    }
    if let Some(notice) = blocked_dm_notice(app, cx) {
        return notice;
    }
    if let Some(ch) = super::announce::active(app, cx) {
        return super::announce::render(app, ch, window, cx);
    }
    render_text_area(app, window, cx).into_any_element()
}

pub(crate) fn channel_read_only(app: &PhoenixApp) -> bool {
    app.sel.guild.is_some_and(crate::ui::join_flow::is_lurking)
        || app.sel.channel.and_then(|c| app.nav.extras.get(&c)).is_some_and(|extra| extra.send_blocked)
}

pub(super) fn placeholder(app: &PhoenixApp) -> SharedString {
    match app.sel.channel.and_then(|c| app.channels.get(&c)) {
        Some(c) if c.guild.is_none() && crate::ui::dm_profile_panel::is_group_dm(app, c.id) => crate::t!("chat.placeholder_thread", name = c.name),
        Some(c) if c.guild.is_none() => crate::t!("chat.placeholder_dm", name = crate::ui::dm_profile_panel::channel_name(app, c)),
        Some(c) if matches!(c.kind, crate::model::ChannelKind::Voice | crate::model::ChannelKind::Stage) => {
            crate::t!("chat.placeholder_voice", name = c.name)
        }
        Some(c) if app.nav.thread_parent(c.id).is_some() => crate::t!("chat.placeholder_thread_quoted", name = c.name),
        Some(c) => crate::t!("chat.placeholder_channel", name = c.name),
        None => "".into(),
    }
}


const SYSTEM_DM_IMAGE: &str = "https://discord.com/assets/f13bb5d4ef6ec865.svg";
const SYSTEM_DM_ARTICLE: &str = "360036118732";

fn system_dm_notice(app: &PhoenixApp) -> Option<gpui::AnyElement> {
    let user = crate::ui::dm_profile_panel::peer(app)?;
    if !app.users.get(&user).is_some_and(crate::model::User::is_system) {
        return None;
    }
    let learn = crate::ui::controls::button_sm("system-dm-learn", crate::t!("chat.system_dm_learn"), crate::ui::controls::BtnKind::Secondary).on_click(|_, _, cx| {
        cx.open_url(&format!("https://support.discord.com/hc/{}/articles/{SYSTEM_DM_ARTICLE}", crate::i18n::locale().to_lowercase()))
    });
    Some(phoenix_chat_ui::composer_bars::dm_notice(Some(SYSTEM_DM_IMAGE), crate::t!("chat.system_dm_notice"), learn))
}

fn blocked_dm_notice(app: &PhoenixApp, cx: &mut Context<PhoenixApp>) -> Option<gpui::AnyElement> {
    use crate::ui::home::data::{NavRequest, RelAction, RelationshipKind};
    let user = crate::ui::dm_profile_panel::peer(app)?;
    if app.nav.relationship(user)?.kind != RelationshipKind::Blocked {
        return None;
    }
    let unblock = crate::ui::controls::button_sm("dm-unblock", crate::t!("friends.unblock"), crate::ui::controls::BtnKind::Secondary)
        .on_click(cx.listener(move |a: &mut PhoenixApp, _: &gpui::ClickEvent, _, cx| {
            a.nav.relationships.retain(|x| x.user != user);
            a.nav_request(NavRequest::Relationship { user, action: RelAction::Remove }, cx, |_, _, _| {});
            cx.notify();
        }));
    Some(phoenix_chat_ui::composer_bars::dm_notice(None, crate::t!("chat.blocked_dm"), unblock))
}

fn render_text_area(app: &PhoenixApp, window: &mut Window, cx: &mut Context<PhoenixApp>) -> impl IntoElement {
    use phoenix_chat_ui::composer_input::{self as ci, Frame, Input};
    let placeholder = placeholder(app);
    let placeholder_empty = app.composer.read(cx).value().is_empty();
    let (remaining, show_count) = char_count(app.backend.premium_tier2(), app.composer.read(cx).value().chars().count() as i64);
    let reply = reply_bar(app, cx);
    let sched = if reply.is_none() { super::scheduled::bar(app, cx) } else { None };
    let has_banner = reply.is_some() || sched.is_some();
    let tray = upload_tray(app, Tray::Chat, cx);
    let blocked = channel_read_only(app);
    let show_send_button = should_show_send_button(app.prefs.local.flag("send-btn", false), blocked);
    let can_send = !placeholder_empty || !app.chat.uploads.is_empty();
    let placeholder = if blocked { crate::t!("chat.no_permission") } else { placeholder };
    let vbar = super::voice_message::bar(app, window, cx);
    let voice_on = vbar.is_some();
    let mut above: Vec<gpui::AnyElement> = attach_menu(app, cx).into_iter().collect();
    above.extend(super::slash::render(app, cx).map(IntoElement::into_any_element));
    let mut banners: Vec<gpui::AnyElement> = crate::ui::autocomplete::render(app, window, cx).into_iter().map(IntoElement::into_any_element).collect();
    banners.extend(reply.map(IntoElement::into_any_element));
    banners.extend(sched.map(IntoElement::into_any_element));
    banners.extend(tray.map(IntoElement::into_any_element));
    let attach = (!voice_on).then(|| {
        ci::attach_button(crate::ui::states::composer_button("attach", Icon::Plus).on_click(cx.listener(|a, ev, _, cx| attach_click(a, ev, cx))), blocked)
    });
    let mut buttons = vec![
        crate::ui::states::composer_button_ext("gift", Icon::Gift, 20., false)
            .on_click(cx.listener(|a, _, _, cx| {
                let recipient = crate::ui::dm_profile_panel::peer(a);
                a.open_gift_nitro(recipient, cx);
            }))
            .into_any_element(),
    ];
    if full_buttons() {
        buttons.push(crate::ui::states::composer_button("gif", Icon::Gif).on_click(cx.listener(|a, _, w, cx| crate::ui::pickers::toggle(a, crate::ui::pickers::Tab::Gif, crate::ui::pickers::EmojiTarget::Composer, w, cx))).into_any_element());
        buttons.push(crate::ui::states::composer_button("sticker", Icon::Sticker).on_click(cx.listener(|a, _, w, cx| crate::ui::pickers::toggle(a, crate::ui::pickers::Tab::Sticker, crate::ui::pickers::EmojiTarget::Composer, w, cx))).into_any_element());
    }
    buttons.push({
        let emoji_open = matches!(crate::ui::pickers::open_tab(cx), Some((crate::ui::pickers::Tab::Emoji, crate::ui::pickers::EmojiTarget::Composer)));
        crate::ui::states::composer_button_full("emoji", Icon::Emoji, 18., true, emoji_open)
            .when(emoji_open, |d| d.bg(c(crate::theme::tok(idx::INTERACTIVE_BACKGROUND_SELECTED))))
            .on_click(cx.listener(|a, _, _, cx| a.open_emoji_picker(EmojiTarget::Composer, cx)))
            .into_any_element()
    });
    buttons.push(ci::apps_button(super::app_launcher::anchor_probe(), |a: &mut PhoenixApp, w, cx| super::app_launcher::toggle(a, w, cx), cx).into_any_element());
    let send = show_send_button.then(|| phoenix_chat_ui::composer_bars::send_button(can_send, |a: &mut PhoenixApp, w, cx| a.submit_composer(w, cx), cx).into_any_element());
    let input = ci::input(
        Input {
            area: app.composer.clone(),
            label: placeholder,
            blocked,
            empty: placeholder_empty,
            on_context: crate::ui::extra_menus::open_textarea,
            on_paste: |a: &mut PhoenixApp, item, cx| a.paste_clipboard(item, cx),
        },
        cx,
    );
    ci::frame(
        Frame {
            focused: crate::ui::focus_ring::tab_focused(&gpui::Focusable::focus_handle(app.composer.read(cx), cx), window),
            above,
            typing: typing(app, window).into_any_element(),
            banners,
            has_banner,
            counter: show_count.then_some(remaining),
            on_key: |a: &mut PhoenixApp, key, w, cx| super::slash::on_key(a, key, w, cx),
            voice_bar: vbar.map(IntoElement::into_any_element),
            attach,
            input,
            actions: ci::actions::<PhoenixApp>(blocked, buttons, send),
        },
        cx,
    )
}

fn open_upload_edit(app: &mut PhoenixApp, which: Tray, ix: usize, cx: &mut Context<PhoenixApp>) {
    use crate::ui::modals::{Field, Form, Modal};
    let Some(f) = app.tray(which).get(ix) else { return };
    let media = matches!(f.kind, super::upload_preview::Kind::Image | super::upload_preview::Kind::Gif | super::upload_preview::Kind::Video);
    let still = matches!(f.kind, super::upload_preview::Kind::Image | super::upload_preview::Kind::Gif);
    let preview = f.thumb.clone().zip(f.source).filter(|_| still).map(|(im, (w, h))| (gpui::ImageSource::from(im), w, h));
    let mut fields = vec![Field::new(crate::t!("upload.filename"), "".into(), f.name.to_string())];
    if media {
        fields.push(Field::new(crate::t!("upload.description"), crate::t!("upload.description_ph"), f.description.clone()).rows(3).max_len(1024));
    }
    crate::actions::open_modal(
        Modal::Form(Form {
            title: crate::t!("upload.modify"),
            subtitle: None,
            fields,
            choices: Vec::new(),
            choice: None,
            check: Some((crate::t!("upload.mark_spoiler"), f.spoiler)),
            submit: crate::t!("upload.save"),
            danger: false,
            preview,
            width: 480.,
            on_submit: std::rc::Rc::new(move |a: &mut PhoenixApp, v: Vec<String>, _, cx: &mut Context<PhoenixApp>| {
                let mut v = v.into_iter();
                let name = v.next().unwrap_or_default();
                let description = if media { v.next().unwrap_or_default() } else { String::new() };
                let spoiler = v.next().is_some_and(|s| s == "1") || name.trim().starts_with("SPOILER_");
                let toggle = if let Some(u) = a.tray_mut(which).and_then(|t| t.get_mut(ix)) {
                    if !name.trim().is_empty() {
                        u.name = name.trim().to_string().into();
                    }
                    u.description = description.trim().to_string();
                    u.spoiler != spoiler
                } else {
                    false
                };
                if toggle {
                    a.toggle_upload_spoiler(which, ix, cx);
                }
                cx.notify();
            }),
        }),
        None,
    );
    cx.notify();
}

fn slowmode_of(app: &PhoenixApp, ch: crate::model::Id) -> u32 {
    app.nav.extras.get(&ch).filter(|x| !x.bypass_slowmode).map_or(0, |x| x.slowmode)
}

pub fn cooldown_left(app: &PhoenixApp, ch: crate::model::Id) -> u64 {
    let secs = slowmode_of(app, ch) as u64;
    LAST_SENT.with(|m| m.borrow().get(&ch).map_or(0, |t| secs.saturating_sub(t.elapsed().as_secs())))
}

pub fn send_held(app: &PhoenixApp, ch: crate::model::Id) -> bool {
    let held = cooldown_left(app, ch) > 0;
    if held {
        emphasize_cooldown();
    }
    held
}

pub fn emphasize_cooldown() {
    EMPHASIZED.with(|e| e.set(Some(std::time::Instant::now())));
    crate::ui::shake::start(200, 2.);
}

pub fn slowmode_label(app: &PhoenixApp, ch: crate::model::Id) -> Option<SharedString> {
    let x = app.nav.extras.get(&ch).filter(|x| x.slowmode > 0)?;
    let left = cooldown_left(app, ch);
    Some(if x.bypass_slowmode {
        crate::t!("chat.slowmode_immune")
    } else if left > 0 {
        crate::voice::start_time::mark_shown();
        format_cooldown(left).into()
    } else {
        crate::t!("chat.slowmode_on")
    })
}

fn cooldown(app: &PhoenixApp) -> Option<gpui::AnyElement> {
    let ch = app.sel.channel?;
    let text = slowmode_label(app, ch)?;
    let x = app.nav.extras.get(&ch)?;
    Some(phoenix_chat_ui::composer_bars::cooldown_chip(text, emphasized(), slowmode_tip(x.slowmode)))
}

pub(super) fn typing(app: &PhoenixApp, window: &Window) -> impl IntoElement + use<> {
    let names: Vec<SharedString> = app
        .sel.channel
        .and_then(|c| app.composing.typing.get(&c).map(|v| (c, v)))
        .map(|(c, v)| v.iter().filter_map(|(u, _)| app.typing_name(c, *u)).collect())
        .unwrap_or_default();
    typing_bar(names, window, app.chat.error.clone(), cooldown(app))
}

#[cfg(test)]
mod tests {
    use super::slowmode_tip;

    #[test]
    fn slowmode_tooltip_follows_the_client_strings() {
        if crate::i18n::locale() == "fr" {
            assert!(slowmode_tip(10).ends_with("toutes les 10\u{a0}secondes."));
            assert!(slowmode_tip(60).ends_with("toutes les 1\u{a0}minute "));
            assert!(slowmode_tip(1).ends_with("toutes les secondes."));
            assert!(slowmode_tip(3725).ends_with("1\u{a0}heure 2\u{a0}minutes 5\u{a0}secondes"));
        } else {
            assert_eq!(slowmode_tip(10), "Slowmode is enabled. Members can send one message every 10 seconds.");
            assert_eq!(slowmode_tip(60), "Slowmode is enabled. Members can send one message every 1 minute ");
            assert!(slowmode_tip(7200).ends_with("every 2 hours  "));
        }
    }
}
