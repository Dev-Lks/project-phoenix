pub use phoenix_text::emoji_data;
pub use phoenix_text::emoji_table as emoji;
mod gif;
pub use gif::{GifState, is_picked_gif, pin_favorite_tile};
pub mod grid {
    pub use phoenix_pickers_ui::grid::*;
}
pub use phoenix_pickers_ui::prefs;
pub mod soundboard;
pub(crate) mod sticker {
    pub use phoenix_pickers_ui::parts::sticker_graphic;
    pub use phoenix_pickers_ui::sticker_view::load_packs;
}
pub mod types;

use std::time::Duration;

use gpui::{AnyElement, App, Context, Entity, Keystroke, ListState, Subscription, Window, prelude::*, px};
use gpui_component::input::{InputEvent, InputState};

use crate::{app::PhoenixApp, ui};

pub use grid::{Grid, PickItem};
pub use prefs::Prefs;

pub use phoenix_modals_ui::host::Field;
pub use phoenix_pickers_ui::state::{EmojiTarget, OpenPicker, Pickers, StickerState, Tab};
pub use phoenix_pickers_ui::frame::{PICKER_H, PICKER_H_NO_TABS, PICKER_W, cacheable, detach, embed_anchor_probe, is_open, open_tab, status_anchor_probe, status_picker_origin, switch_tab};
use phoenix_pickers_ui::frame::{picker_key, pick_selected, query, render_picker};


pub fn install(composer: &Entity<gpui_component::input::TextareaState>, window: &mut Window, cx: &mut Context<PhoenixApp>) -> Vec<Subscription> {
    let weak = cx.entity().downgrade();
    cx.set_global(GifState::default());
    cx.set_global(Pickers {
        app: weak.clone().into(),
        open: None,
        prefs: Prefs::load(),
        stickers: StickerState::default(),
        soundboard: soundboard::SoundboardState::default(),
        frecency: None,
        frecency_loading: false,
        top_emojis: Default::default(),
        top_loading: Default::default(),
    });
    let keys = cx.intercept_keystrokes(move |ev, window, cx| {
        let Some(app) = weak.upgrade() else { return };
        app.update(cx, |app, cx| {
            let routed = route_key(app, &ev.keystroke, window, cx);
            ROUTED.set(routed);
            if routed {
                cx.stop_propagation();
            }
        });
    });
    let ac = cx.subscribe_in(composer, window, |app, _, ev: &InputEvent, window, cx| {
        if let InputEvent::Change = ev {
            ui::autocomplete::refresh(app, window, cx);
        }
    });
    vec![keys, ac]
}

thread_local! {
    static ROUTED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

pub(crate) fn take_routed() -> bool {
    ROUTED.replace(false)
}

fn route_key(app: &mut PhoenixApp, ks: &Keystroke, window: &mut Window, cx: &mut Context<PhoenixApp>) -> bool {
    let m = &ks.modifiers;
    let plain = !m.control && !m.alt && !m.platform;
    if m.control && !m.shift && ks.key == "f" && app.screen == crate::app::Screen::Main {
        ui::search::open(app, window, cx);
        return true;
    }
    if is_open(cx) {
        return plain && picker_key(app, &ks.key, m.shift, window, cx);
    }
    if app.switcher.is_some() {
        return plain && ui::switcher::on_key(app, &ks.key, window, cx);
    }
    if ui::search::is_focused(window, cx) {
        return plain && ui::search::on_key(app, &ks.key, window, cx);
    }
    plain && ui::autocomplete::on_key(app, &ks.key, m.shift, window, cx)
}

pub fn open_emoji_picker(app: &mut PhoenixApp, target: EmojiTarget, window: &mut Window, cx: &mut Context<PhoenixApp>) {
    open(app, Tab::Emoji, target, window, cx);
}

pub fn toggle(app: &mut PhoenixApp, tab: Tab, target: EmojiTarget, window: &mut Window, cx: &mut Context<PhoenixApp>) {
    match open_tab(cx) {
        Some((t, tg)) if t == tab && tg == target => close(app, window, cx),
        Some((_, tg)) if tg == target => switch_tab(app, tab, window, cx),
        _ => open(app, tab, target, window, cx),
    }
}

pub fn open(app: &mut PhoenixApp, tab: Tab, target: EmojiTarget, window: &mut Window, cx: &mut Context<PhoenixApp>) {
    if app.screen != crate::app::Screen::Main {
        return;
    }
    ui::autocomplete::dismiss(cx);
    let tab = if matches!(target, EmojiTarget::Composer) { tab } else { Tab::Emoji };
    let input = cx.new(|cx| InputState::new(window, cx).placeholder(placeholder(tab, matches!(target, EmojiTarget::Reaction { .. }), false)));
    let sub = cx.subscribe_in(&input, window, |app, _, ev: &InputEvent, window, cx| match ev {
        InputEvent::Change => on_query(app, cx),
        InputEvent::PressEnter { shift, .. } => pick_selected(app, *shift, window, cx),
        _ => {}
    });
    input.update(cx, |s, cx| s.focus(window, cx));
    let anchor = (!matches!(target, EmojiTarget::Composer)).then(|| window.mouse_position());
    let grid = grid::build(app, "", matches!(target, EmojiTarget::Reaction { .. }), cx);
    let list = ListState::new(grid.rows.len(), gpui::ListAlignment::Top, px(400.));
    grid::reset_burst_education();
    cx.global_mut::<Pickers>().open = Some(OpenPicker {
        tab,
        target,
        input,
        grid,
        list,
        selected: 0,
        hovered: None,
        tone_open: false,
        burst: false,
        anchor,
        _sub: sub,
    });
    ensure_tab_data(app, tab, cx);
    cx.notify();
}

pub(crate) use phoenix_pickers_ui::state::placeholder;

pub fn close(app: &mut PhoenixApp, window: &mut Window, cx: &mut Context<PhoenixApp>) {
    app.chat.emoji_target = None;
    grid::reset_burst_education();
    if let Some(op) = cx.global_mut::<Pickers>().open.take() {
        let prefs = &mut cx.global_mut::<Pickers>().prefs;
        prefs.newly_commit();
        if let (Some(g), Some(n)) = (op.grid.current_guild, op.grid.newly_newest) {
            prefs.newly_mark_pending(g.0, n.0, chrono::Utc::now().timestamp_millis());
        }
        match (op.target, app.chat.edit.as_ref().map(|e| e.input.clone())) {
            (EmojiTarget::Status | EmojiTarget::Field(_) | EmojiTarget::PollAnswer(_) | EmojiTarget::GuideTask | EmojiTarget::GuideAnswer | EmojiTarget::ExprUpload, _) => {}
            (EmojiTarget::ForumPost(f), _) => crate::ui::forum::focus_compose_body(app, f, window, cx),
            (EmojiTarget::ProfileReact, _) => crate::ui::profile_toolbar::reset(),
            (EmojiTarget::RoleIcon, _) => crate::ui::modals::server_settings::roles::icon_picker_closed(),
            (EmojiTarget::Edit, Some(edit)) => edit.update(cx, |s, cx| s.focus(window, cx)),
            _ => app.composer.update(cx, |s, cx| s.focus(window, cx)),
        }
        cx.notify();
    }
}

fn on_query(app: &mut PhoenixApp, cx: &mut Context<PhoenixApp>) {
    let Some((tab, target)) = open_tab(cx) else { return };
    let q = query(cx);
    match tab {
        Tab::Emoji => {
            let grid = grid::build(app, &q, matches!(target, EmojiTarget::Reaction { .. }), cx);
            if let Some(op) = cx.global_mut::<Pickers>().open.as_mut() {
                op.list.reset(grid.rows.len());
                op.grid = grid;
                op.selected = 0;
                op.hovered = None;
            }
        }
        Tab::Gif => gif::search_debounced(app, q, cx),
        Tab::Sticker => {}
    }
    cx.notify();
}

pub fn reload_frecency(app: &mut PhoenixApp, cx: &mut Context<PhoenixApp>) {
    if !cx.has_global::<Pickers>() {
        return;
    }
    let p = cx.global_mut::<Pickers>();
    if p.frecency.is_none() || p.frecency_loading {
        return;
    }
    p.frecency_loading = true;
    let fut = app.backend.expression_frecency();
    cx.spawn(async move |this, cx| {
        let res = fut.await;
        let _ = this.update(cx, |_, cx| {
            let label = crate::t!("picker.favorites").to_string();
            let p = cx.global_mut::<Pickers>();
            p.frecency_loading = false;
            if let Ok(f) = res {
                let favs = f.favorite_gifs.clone();
                p.frecency = Some(f);
                let g = cx.global_mut::<GifState>();
                if g.shown.as_deref() == Some(label.as_str()) {
                    g.results = favs;
                }
            }
            cx.notify();
        });
    })
    .detach();
}

pub fn load_frecency(app: &mut PhoenixApp, cx: &mut Context<PhoenixApp>) {
    let p = cx.global_mut::<Pickers>();
    if p.frecency.is_some() || p.frecency_loading {
        return;
    }
    p.frecency_loading = true;
    let fut = app.backend.expression_frecency();
    cx.spawn(async move |this, cx| {
        let res = fut.await;
        let _ = this.update(cx, |app, cx| {
            let p = cx.global_mut::<Pickers>();
            p.frecency_loading = false;
            let Ok(f) = res else { return };
            let tone = p.prefs.tone;
            app.chat.quick_reactions = Some(quick_reactions(app, &f, tone)).filter(|q| !q.is_empty());
            cx.global_mut::<Pickers>().frecency = Some(f);
            if matches!(open_tab(cx), Some((Tab::Emoji, _))) {
                on_query(app, cx);
            }
            cx.notify();
        });
    })
    .detach();
}

pub fn quick_reactions(app: &PhoenixApp, f: &types::Frecency, tone: u8) -> Vec<crate::ui::chat::state::QuickReaction> {
    let customs: Vec<types::GuildEmoji> = app.guilds.iter().flat_map(|g| app.backend.guild_emojis(g.id)).collect();
    let mut out: Vec<crate::ui::chat::state::QuickReaction> = Vec::new();
    for key in f.favorite_emojis.iter().chain(f.reactions.iter()) {
        let q = match key.parse::<u64>() {
            Ok(id) => match customs.iter().find(|e| e.id.0 == id && e.available) {
                Some(e) => crate::ui::chat::state::QuickReaction { emoji: e.token().into(), id: Some(e.id), guild: Some(e.guild) },
                None => continue,
            },
            Err(_) => match emoji::by_shortcode(key).or_else(|| emoji::index_of(key)) {
                Some(ix) => crate::ui::chat::state::QuickReaction { emoji: emoji::toned(ix, tone).into(), id: None, guild: None },
                None => continue,
            },
        };
        if !out.contains(&q) {
            out.push(q);
        }
        if out.len() >= 12 {
            break;
        }
    }
    out
}

const TOP_EMOJIS_TTL: Duration = Duration::from_secs(24 * 3600);

pub fn load_top_emojis(app: &mut PhoenixApp, cx: &mut Context<PhoenixApp>) {
    let Some(g) = app.sel.guild else { return };
    let p = cx.global_mut::<Pickers>();
    if p.top_loading.contains(&g) || p.top_emojis.get(&g).is_some_and(|(at, _)| at.elapsed() < TOP_EMOJIS_TTL) {
        return;
    }
    p.top_loading.insert(g);
    let fut = app.backend.nav(crate::ui::home::data::NavRequest::TopEmojis(g));
    cx.spawn(async move |this, cx| {
        let res = fut.await;
        let _ = this.update(cx, |app, cx| {
            let p = cx.global_mut::<Pickers>();
            p.top_loading.remove(&g);
            if let Ok(crate::ui::home::data::NavReply::Ids(ids)) = res {
                p.top_emojis.insert(g, (std::time::Instant::now(), ids));
                if matches!(open_tab(cx), Some((Tab::Emoji, _))) && query(cx).is_empty() {
                    on_query(app, cx);
                }
            }
            cx.notify();
        });
    })
    .detach();
}

fn ensure_tab_data(app: &mut PhoenixApp, tab: Tab, cx: &mut Context<PhoenixApp>) {
    load_frecency(app, cx);
    load_top_emojis(app, cx);
    match tab {
        Tab::Gif => gif::load_home(app, cx),
        Tab::Sticker => sticker::load_packs(app, cx),
        Tab::Emoji => {}
    }
}

pub fn pick(app: &mut PhoenixApp, item: PickItem, keep_open: bool, window: &mut Window, cx: &mut Context<PhoenixApp>) {
    let Some((_, target)) = open_tab(cx) else { return };
    let tone = cx.global::<Pickers>().prefs.tone;
    cx.global_mut::<Pickers>().prefs.record(&item);
    match target {
        EmojiTarget::Composer => {
            let text = match &item {
                PickItem::Unicode(ix) => emoji::toned(*ix, tone),
                PickItem::Custom(e) => e.token(),
            };
            let area = app.composer.clone();
            crate::ui::chat::rich_input::insert_at_cursor(app, &area, text, window, cx);
            if !keep_open {
                close(app, window, cx);
            }
        }
        EmojiTarget::Edit => {
            let text = match &item {
                PickItem::Unicode(ix) => emoji::toned(*ix, tone),
                PickItem::Custom(e) => e.token(),
            };
            if let Some(edit) = app.chat.edit.as_ref().map(|e| e.input.clone()) {
                crate::ui::chat::rich_input::insert_at_cursor(app, &edit, text, window, cx);
            }
            if !keep_open {
                close(app, window, cx);
            }
        }
        EmojiTarget::Status => {
            let e = match &item {
                PickItem::Unicode(ix) => crate::ui::modals::custom_status::StatusEmoji { id: None, name: emoji::toned(*ix, tone).into(), animated: false },
                PickItem::Custom(e) => crate::ui::modals::custom_status::StatusEmoji { id: Some(e.id), name: e.name.clone(), animated: e.animated },
            };
            crate::ui::modals::custom_status::pick_emoji(e);
            if !keep_open {
                close(app, window, cx);
            }
        }
        EmojiTarget::Field(f) => {
            let (text, custom) = match &item {
                PickItem::Unicode(ix) => (emoji::toned(*ix, tone), None),
                PickItem::Custom(e) => (e.token(), Some((e.id, e.name.to_string(), e.animated))),
            };
            crate::ui::modals::channel_settings::pick_field_emoji(f, text, custom, window, cx);
            close(app, window, cx);
        }
        EmojiTarget::PollAnswer(i) => {
            let e = match &item {
                PickItem::Unicode(ix) => crate::ui::modals::poll_create::AnswerEmoji { id: None, name: emoji::toned(*ix, tone).into(), animated: false },
                PickItem::Custom(e) => crate::ui::modals::poll_create::AnswerEmoji { id: Some(e.id), name: e.name.clone(), animated: e.animated },
            };
            crate::ui::modals::poll_create::pick_emoji(i, e);
            close(app, window, cx);
        }
        EmojiTarget::ProfileReact => {
            let text = match &item {
                PickItem::Unicode(ix) => emoji::toned(*ix, tone),
                PickItem::Custom(e) => e.token(),
            };
            app.profile_react(text, cx);
            close(app, window, cx);
        }
        EmojiTarget::ForumPost(f) => {
            let text = match &item {
                PickItem::Unicode(ix) => emoji::toned(*ix, tone),
                PickItem::Custom(e) => e.token(),
            };
            crate::ui::forum::insert_compose_body(app, f, text, window, cx);
            if !keep_open {
                close(app, window, cx);
            }
        }
        EmojiTarget::ExprUpload => {
            let tag = match &item {
                PickItem::Unicode(ix) => crate::ui::server_pages::expr_upload::Tag::Unicode(emoji::toned(*ix, tone)),
                PickItem::Custom(e) => crate::ui::server_pages::expr_upload::Tag::Custom { id: e.id.0, name: e.name.to_string(), animated: e.animated },
            };
            crate::ui::server_pages::expr_upload::pick_emoji(tag);
            close(app, window, cx);
        }
        EmojiTarget::RoleIcon => {
            let pick = match &item {
                PickItem::Unicode(ix) => crate::ui::modals::server_settings::roles::IconPick::Unicode(emoji::toned(*ix, tone)),
                PickItem::Custom(e) => crate::ui::modals::server_settings::roles::IconPick::Custom(e.id.0),
            };
            close(app, window, cx);
            crate::ui::modals::server_settings::roles::pick_icon_emoji(pick, cx);
        }
        EmojiTarget::GuideTask | EmojiTarget::GuideAnswer => {
            let val = match &item {
                PickItem::Unicode(ix) => serde_json::json!({ "name": emoji::toned(*ix, tone) }),
                PickItem::Custom(e) => serde_json::json!({ "id": e.id.0.to_string(), "name": e.name.to_string(), "animated": e.animated }),
            };
            crate::ui::server_pages::guide_editors::pick_emoji(val);
            close(app, window, cx);
        }
        EmojiTarget::Reaction { channel, message } => {
            let (emoji, id) = match &item {
                PickItem::Unicode(ix) => (emoji::toned(*ix, tone), None),
                PickItem::Custom(e) => (e.token(), Some(e.id)),
            };
            app.chat.emoji_target = Some(crate::ui::chat::state::EmojiTarget::Reaction { channel, msg: message });
            app.emoji_picked(emoji.into(), id, window, cx);
            if !keep_open {
                close(app, window, cx);
            } else {
                app.chat.emoji_target = Some(crate::ui::chat::state::EmojiTarget::Reaction { channel, msg: message });
            }
        }
    }
    cx.notify();
}

pub(crate) fn with_app(cx: &mut App, window: &mut Window, f: impl FnOnce(&mut PhoenixApp, &mut Window, &mut Context<PhoenixApp>)) {
    phoenix_pickers_ui::host::with_host(cx, window, f);
}

pub(crate) fn notify_picker(app: &PhoenixApp, cx: &mut Context<PhoenixApp>) {
    if !(open_tab(cx).is_some_and(|(_, t)| cacheable(t)) && crate::ui::region::notify_picker(app, cx)) {
        cx.notify();
    }
}

pub fn cached_picker(app: &PhoenixApp, window: &mut Window, cx: &mut Context<PhoenixApp>) -> Option<AnyElement> {
    let (_, t) = open_tab(cx)?;
    if !cacheable(t) {
        return None;
    }
    let el = render_picker(app, window, cx)?;
    Some(if matches!(t, EmojiTarget::Composer) {
        crate::ui::popout_motion::popout("expression-picker-pt", crate::ui::popout_motion::Kind::Translate, crate::ui::popout_motion::Side::Top, el)
    } else {
        el
    })
}

pub fn render_overlays(app: &PhoenixApp, window: &mut Window, cx: &mut Context<PhoenixApp>) -> Vec<AnyElement> {
    let mut out = Vec::new();
    if let Some(t) = app.chat.emoji_target
        && !is_open(cx)
    {
        let target = match t {
            crate::ui::chat::state::EmojiTarget::Composer => EmojiTarget::Composer,
            crate::ui::chat::state::EmojiTarget::Edit => EmojiTarget::Edit,
            crate::ui::chat::state::EmojiTarget::Reaction { channel, msg } => EmojiTarget::Reaction { channel, message: msg },
        };
        cx.defer_in(window, move |app, window, cx| open(app, Tab::Emoji, target, window, cx));
    }
    if let Some(el) = ui::search::render(app, window, cx) {
        out.push(el);
    }
    if let Some((_, t)) = open_tab(cx)
        && cacheable(t)
        && let Some(regions) = app.regions.as_ref()
    {
        out.push(regions.picker());
    } else if let Some((_, t)) = open_tab(cx)
        && t != EmojiTarget::Status
        && let Some(el) = render_picker(app, window, cx)
    {
        let el = if matches!(t, EmojiTarget::Composer) {
            crate::ui::popout_motion::popout("expression-picker-pt", crate::ui::popout_motion::Kind::Translate, crate::ui::popout_motion::Side::Top, el)
        } else {
            el
        };
        out.push(if matches!(t, EmojiTarget::Field(_) | EmojiTarget::PollAnswer(_) | EmojiTarget::GuideTask | EmojiTarget::GuideAnswer | EmojiTarget::ExprUpload | EmojiTarget::ProfileReact | EmojiTarget::RoleIcon | EmojiTarget::ForumPost(_)) { crate::media::lru::deferred(el).with_priority(50).into_any_element() } else { el });
    }
    if let Some(el) = soundboard::render(app, window, cx) {
        out.push(el);
    }
    out
}

pub fn render_status_picker(app: &PhoenixApp, window: &mut Window, cx: &mut Context<PhoenixApp>) -> Option<AnyElement> {
    if open_tab(cx)?.1 != EmojiTarget::Status {
        return None;
    }
    render_picker(app, window, cx)
}

pub(crate) use phoenix_pickers_ui::parts::{search_box, svg_asset};

impl phoenix_pickers_ui::host::PickerHost for PhoenixApp {
    fn picker_close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        close(self, window, cx);
    }

    fn picker_pick(&mut self, item: PickItem, keep_open: bool, window: &mut Window, cx: &mut Context<Self>) {
        pick(self, item, keep_open, window, cx);
    }

    fn picker_notify(&self, cx: &mut Context<Self>) {
        notify_picker(self, cx);
    }

    fn picker_tab_data(&mut self, tab: Tab, cx: &mut Context<Self>) {
        ensure_tab_data(self, tab, cx);
    }

    fn picker_side_width(&self) -> f32 {
        if !self.view.show_members {
            0.
        } else if crate::ui::dm_profile_panel::peer(self).is_some() {
            320.
        } else if self.sel.guild.is_some() || self.sel.channel.is_some_and(|c| crate::ui::dm_profile_panel::is_group_dm(self, c)) {
            crate::theme::m::member_list_w()
        } else {
            0.
        }
    }

    fn picker_gif_body(&self, cx: &mut Context<Self>) -> AnyElement {
        gif::render_body(self, cx)
    }

    fn picker_mark_burst_education(&mut self) {
        self.prefs.local.ui.insert(grid::BURST_EDU_KEY.into(), 1);
        self.prefs.local.save();
    }
}
