pub use phoenix_chat_ui::autocomplete::{COMPOSER_MIN_H, Kind, max_height, token_at, with_stickers};
pub use phoenix_chat_ui::autocomplete_state::{Active, Autocomplete, Item, MAX, dismiss, edit_box_probe, game_items, games_arrived, insertion, render, render_for_edit};
use gpui::{App, Context, Entity, Focusable, SharedString, Window};
use gpui_component::input::TextareaState;

use crate::{
    app::PhoenixApp,
    model::{ChannelKind, Id},
    ui::pickers::{
        Pickers,
        emoji::{self, name_score},
        grid::PickItem,
        types::{GuildEmoji, StickerData},
    },
};

fn custom_emojis(app: &PhoenixApp) -> Vec<GuildEmoji> {
    let mut guilds: Vec<Id> = app.guilds.iter().map(|g| g.id).collect();
    if let Some(sel) = app.sel.guild {
        guilds.sort_by_key(|g| *g != sel);
    }
    guilds.into_iter().flat_map(|g| app.backend.guild_emojis(g)).collect()
}

pub fn suggestions(app: &PhoenixApp, kind: Kind, q: &str) -> Vec<Item> {
    let q = q.to_lowercase();
    match kind {
        Kind::Emoji => {
            let mut custom: Vec<(u8, GuildEmoji)> = custom_emojis(app)
                .into_iter()
                .filter_map(|e| name_score(&e.name.to_lowercase(), &q).map(|s| (s, e)))
                .collect();
            custom.sort_by_key(|(s, _)| *s);
            let mut out: Vec<Item> = custom.into_iter().take(MAX).map(|(_, e)| Item::Emoji(PickItem::Custom(e))).collect();
            out.extend(emoji::search(&q, MAX).into_iter().map(|i| Item::Emoji(PickItem::Unicode(i))));
            out.truncate(MAX);
            out
        }
        Kind::Mention => {
            let mut scored: Vec<(u8, SharedString, Item)> = Vec::new();
            let mut seen = std::collections::HashSet::new();
            let mut consider = |id: Id, scored: &mut Vec<(u8, SharedString, Item)>| {
                if !seen.insert(id) {
                    return;
                }
                let Some(u) = app.users.get(&id) else { return };
                let s = [u.display_name.to_lowercase(), u.name.to_lowercase()]
                    .iter()
                    .filter_map(|n| if q.is_empty() { Some(4) } else { name_score(n, &q) })
                    .min();
                if let Some(s) = s {
                    scored.push((s, u.display_name.clone(), Item::User(id)));
                }
            };
            if let Some(g) = app.sel.guild {
                for m in app.members.get(&g).into_iter().flatten() {
                    consider(m.user, &mut scored);
                }
                if let Some(msgs) = app.sel.channel.and_then(|c| app.messages.get(&c)) {
                    for m in msgs.msgs.iter().rev().take(200) {
                        consider(m.author, &mut scored);
                    }
                }
                for r in app.roles.get(&g).into_iter().flatten() {
                    if r.name == "@everyone" {
                        continue;
                    }
                    if let Some(s) = if q.is_empty() { Some(5) } else { name_score(&r.name.to_lowercase(), &q) } {
                        scored.push((s, r.name.clone(), Item::Role { id: r.id, name: r.name.clone(), color: r.color }));
                    }
                }
                for e in ["everyone", "here"] {
                    if e.starts_with(&q) {
                        scored.push((if q.is_empty() { 6 } else { 1 }, e.into(), Item::Everyone(e)));
                    }
                }
                if crate::ui::game_mention::enabled(app) && "game".starts_with(&q) {
                    scored.push((if q.is_empty() { 6 } else { 1 }, "game".into(), Item::GameEntry));
                }
            } else if let Some(msgs) = app.sel.channel.and_then(|c| app.messages.get(&c)) {
                for m in msgs.msgs.iter().rev().take(200) {
                    consider(m.author, &mut scored);
                }
                consider(app.me.id, &mut scored);
            }
            scored.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
            scored.into_iter().take(MAX).map(|(_, _, i)| i).collect()
        }
        Kind::Channel => {
            let Some(g) = app.sel.guild else { return Vec::new() };
            let mut scored: Vec<(u8, i32, Item)> = app
                .guild_channels
                .get(&g)
                .into_iter()
                .flatten()
                .filter_map(|id| app.channels.get(id))
                .filter(|ch| ch.kind != ChannelKind::Category)
                .filter_map(|ch| {
                    let s = if q.is_empty() { Some(4) } else { name_score(&ch.name.to_lowercase(), &q) }?;
                    Some((s, ch.position, Item::Channel(ch.id)))
                })
                .collect();
            scored.sort_by_key(|(s, p, _)| (*s, *p));
            scored.into_iter().take(MAX).map(|(_, _, i)| i).collect()
        }
        Kind::Game => crate::ui::game_mention::closest(&q).map(|(_, r)| r).unwrap_or_default().into_iter().map(Item::Game).collect(),
    }
}

fn sticker_matches(app: &PhoenixApp, q: &str, cx: &App) -> Vec<Item> {
    let q = q.to_lowercase();
    let premium = app.backend.has_premium();
    let mut pool: Vec<(StickerData, Option<SharedString>)> = Vec::new();
    for g in &app.guilds {
        if premium || Some(g.id) == app.sel.guild {
            pool.extend(app.backend.guild_stickers(g.id).into_iter().map(|s| (s, Some(g.name.clone()))));
        }
    }
    if let Some(packs) = cx.try_global::<Pickers>().and_then(|p| p.stickers.packs.as_ref()) {
        for pack in packs {
            pool.extend(pack.stickers.iter().cloned().map(|s| (s, Some(pack.name.clone()))));
        }
    }
    let mut by_name = Vec::new();
    let mut by_tag = Vec::new();
    for (data, source) in pool {
        if data.name.to_lowercase().contains(&q) {
            by_name.push(Item::Sticker { data, source, similar: None });
        } else if let Some(tag) = data.tags.to_lowercase().split([',', ' ']).find(|t| !t.is_empty() && t.starts_with(&q)).map(|t| SharedString::from(t.to_owned())) {
            by_tag.push(Item::Sticker { data, source, similar: Some(tag) });
        }
    }
    by_name.extend(by_tag);
    by_name
}

fn focused_edit(app: &PhoenixApp, window: &Window, cx: &App) -> Option<Entity<TextareaState>> {
    app.chat.edit.as_ref().map(|e| e.input.clone()).filter(|i| i.focus_handle(cx).is_focused(window))
}

fn target(app: &PhoenixApp, edit: bool) -> Entity<TextareaState> {
    app.chat.edit.as_ref().filter(|_| edit).map_or_else(|| app.composer.clone(), |e| e.input.clone())
}

pub fn refresh(app: &mut PhoenixApp, window: &mut Window, cx: &mut Context<PhoenixApp>) {
    if !cx.has_global::<Autocomplete>() {
        cx.set_global(Autocomplete::default());
    }
    let edit = focused_edit(app, window, cx).is_some();
    let (text, cursor) = {
        let s = target(app, edit).read(cx);
        (s.value().to_string(), s.cursor())
    };
    let game = crate::ui::game_mention::enabled(app).then(|| crate::ui::game_mention::query_at(&text, cursor)).flatten();
    let next = if let Some((query, start)) = game {
        let items = game_items(crate::ui::game_mention::results(app, &query, cx));
        Some(Active { kind: Kind::Game, query, start, end: cursor, items, selected: 0, edit })
    } else {
        None
    };
    let next = next.or_else(|| token_at(&text, cursor).and_then(|(kind, query, start)| {
        let mut items = suggestions(app, kind, &query);
        if kind == Kind::Emoji && app.prefs.synced.flag("ac-stickers") {
            items = with_stickers(items, sticker_matches(app, &query, cx));
        }
        (!items.is_empty()).then_some(Active { kind, query, start, end: cursor, items, selected: 0, edit })
    }));
    if next.as_ref().is_some_and(|a| a.kind == Kind::Emoji) && cx.has_global::<Pickers>() {
        crate::ui::pickers::sticker::load_packs(app, cx);
    }
    let had = cx.global::<Autocomplete>().active.is_some();
    if had || next.is_some() {
        cx.global_mut::<Autocomplete>().active = next;
        cx.notify();
    }
}

pub fn accept(app: &mut PhoenixApp, index: usize, window: &mut Window, cx: &mut Context<PhoenixApp>) {
    let Some(a) = cx.try_global::<Autocomplete>().and_then(|a| a.active.as_ref()) else { return };
    let Some(item) = a.items.get(index).cloned() else { return };
    let range = a.start..a.end;
    let area = target(app, a.edit);
    let tone = cx.try_global::<Pickers>().map(|p| p.prefs.tone).unwrap_or(0);
    if let (Item::Emoji(pi), true) = (&item, cx.has_global::<Pickers>()) {
        cx.global_mut::<Pickers>().prefs.record(pi);
    }
    if let (Item::Sticker { data, .. }, Some(ch)) = (&item, app.sel.channel) {
        crate::ui::pickers::detach(app.backend.send_sticker(ch, data.id), cx);
    }
    let text = match &item {
        Item::Sticker { .. } => String::new(),
        _ => format!("{} ", crate::ui::chat::rich_input::insertion(app, insertion(&item, tone))),
    };
    cx.global_mut::<Autocomplete>().active = None;
    area.update(cx, |s, cx| {
        s.set_selected_range(range, cx);
        s.replace(text, window, cx);
    });
    crate::ui::chat::rich_input::sync_area(app, &area, cx);
    cx.notify();
}

pub fn on_key(app: &mut PhoenixApp, key: &str, _shift: bool, window: &mut Window, cx: &mut Context<PhoenixApp>) -> bool {
    let Some(a) = cx.try_global::<Autocomplete>().and_then(|a| a.active.as_ref()) else { return false };
    if !target(app, a.edit).focus_handle(cx).is_focused(window) {
        return false;
    }
    let (n, sel) = (a.items.len(), a.selected);
    if n == 0 {
        return false;
    }
    match key {
        "up" | "down" => {
            let next = if key == "up" { (sel + n - 1) % n } else { (sel + 1) % n };
            if let Some(a) = cx.global_mut::<Autocomplete>().active.as_mut() {
                a.selected = next;
            }
            cx.notify();
            true
        }
        "tab" | "enter" => {
            accept(app, sel, window, cx);
            true
        }
        "escape" => {
            dismiss(cx);
            cx.notify();
            true
        }
        _ => false,
    }
}

impl phoenix_chat_ui::autocomplete_state::AutocompleteHost for PhoenixApp {
    fn editing_message(&self) -> bool {
        self.chat.edit.is_some()
    }

    fn autocomplete_channel_icon(kind: ChannelKind) -> phoenix_ui_kit::icon::Icon {
        crate::ui::sidebar::channel_icon(kind)
    }

    fn accept_autocomplete(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        accept(self, index, window, cx);
    }
}
