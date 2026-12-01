use crate::theme::z;
use crate::automation::Tag as _;
use gpui::{AnyElement, App, Context, Entity, FontWeight, ParentElement, SharedString, Styled, Window, div, prelude::*, px};
use gpui_component::input::{InputEvent, InputState};
use chrono::{Datelike, NaiveDate};
use phoenix_api::rest::search::{FilterKey, PendingFilter, complete_filter, parse_search_with, pending_filter};

use crate::ui::search_query::{self as sq, Answer, AnswerLead};

use crate::{
    app::PhoenixApp,
    model::{ChannelKind, Id},
    theme::{generated::idx, m as layout},
    ui::avatar,
};
pub use phoenix_backend::types::search::{SearchRequest, SortOrder, SearchPage};
pub use phoenix_backend::rest::search::{PAGE};
pub use phoenix_search_ui::parts::{INDEX_RETRIES, MIN_SEARCH_DATE, group_digits, indexing_text, pager_with, results_width, strip_in};
use phoenix_search_ui::parts::*;
pub use phoenix_search_ui::results::{
    Search, SearchHistory, SearchState, close, close_dm_menu, close_sort_menu, grouped_results, is_focused, is_open, live_bar, rerun, results_panel, results_shown, run, set_query,
};
use phoenix_ui_kit::tokens::{named, tk};


pub(super) fn chat_width(window: &Window) -> gpui::Pixels {
    let navigation = z(crate::theme::m::SERVER_BAR_W + crate::ui::sidebar_resize::width());
    (window.viewport_size().width - navigation).max(px(0.))
}






pub fn cross_dm(app: &PhoenixApp) -> bool {
    crate::ui::settings::synced_map::get_pick(&app.prefs.synced.proto, "dm-search") == 1
}

pub fn in_dm(app: &PhoenixApp) -> bool {
    app.sel.guild.is_none() && app.sel.channel.is_some()
}

fn dm_peer(app: &PhoenixApp, ch: Id) -> Option<&crate::model::User> {
    let c = app.channels.get(&ch)?;
    if c.guild.is_some() || crate::ui::dm_profile_panel::is_group_dm(app, ch) {
        return None;
    }
    c.voice_users.first().and_then(|u| app.users.get(u))
}

pub fn dm_tag(app: &PhoenixApp, ch: Id) -> SharedString {
    dm_peer(app, ch).map(|u| u.name.clone()).or_else(|| app.channels.get(&ch).map(|c| c.name.clone())).unwrap_or_default()
}

pub(crate) fn dm_label(app: &PhoenixApp, ch: Id) -> SharedString {
    dm_peer(app, ch).map(|u| u.display_name.clone()).or_else(|| app.channels.get(&ch).map(|c| c.name.clone())).unwrap_or_default()
}




pub fn build_request(app: &PhoenixApp, text: &str) -> Result<SearchRequest, String> {
    let p = parse_search_with(text, &sq::keys());
    let all_dms = in_dm(app) && cross_dm(app);
    let mut req = SearchRequest {
        guild: app.sel.guild,
        channel: if app.sel.guild.is_none() && !all_dms { app.sel.channel } else { None },
        all_dms,
        content: (!p.content.trim().is_empty()).then(|| p.content.trim().to_owned()),
        has: p.has.iter().map(|h| h.as_str().to_owned()).collect(),
        pinned: p.pinned,
        author_types: p.author_types.clone(),
        attachment_extensions: p.file_types.clone(),
        attachment_filenames: p.file_names.clone(),
        link_hostnames: p.link_from.clone(),
        report_indexing: true,
        ..Default::default()
    };
    if req.guild.is_none() && req.channel.is_none() && !req.all_dms {
        return Err(crate::t!("search.need_scope").into());
    }
    let find_user = |name: &str| -> Result<Id, String> {
        let n = name.to_lowercase();
        let mut best: Option<(u8, Id)> = None;
        for u in app.users.values() {
            for cand in [u.name.to_lowercase(), u.display_name.to_lowercase()] {
                let s = if cand == n { 0 } else if cand.starts_with(&n) { 1 } else { continue };
                if best.is_none_or(|(b, _)| s < b) {
                    best = Some((s, u.id));
                }
            }
        }
        best.map(|(_, id)| id).ok_or_else(|| crate::t!("search.no_user", name = name).to_string())
    };
    for f in &p.from {
        req.authors.push(find_user(f)?);
    }
    for f in &p.mentions {
        req.mentions.push(find_user(f)?);
    }
    for name in &p.in_channels {
        let n = name.to_lowercase();
        if req.all_dms {
            let ch = app
                .dms
                .iter()
                .copied()
                .find(|d| dm_tag(app, *d).to_lowercase() == n || dm_label(app, *d).to_lowercase() == n)
                .ok_or_else(|| crate::t!("search.no_channel", name = name).to_string())?;
            req.channels.push(ch);
            continue;
        }
        let ch = app
            .guild_channels
            .get(&req.guild.unwrap_or_default())
            .into_iter()
            .flatten()
            .filter_map(|id| app.channels.get(id))
            .find(|c| c.kind != ChannelKind::Category && c.name.to_lowercase() == n)
            .ok_or_else(|| crate::t!("search.no_channel", name = name).to_string())?;
        req.channels.push(ch.id);
    }
    let words = sq::DateWords::current();
    let today = chrono::Local::now().date_naive();
    let range = |d: &str| sq::date_range(d, today, &words).ok_or_else(|| crate::t!("search.bad_date", d = d).to_string());
    if let Some(d) = &p.before {
        req.max_id = Some(Id(sq::local_snowflake(range(d)?.0)));
    }
    if let Some(d) = &p.after {
        req.min_id = Some(Id(sq::local_snowflake(range(d)?.1)));
    }
    if let Some(d) = &p.during {
        let (a, b) = range(d)?;
        req.min_id = Some(Id(sq::local_snowflake(a)));
        req.max_id = Some(Id(sq::local_snowflake(b)));
    }
    let empty = req.content.is_none()
        && req.authors.is_empty()
        && req.mentions.is_empty()
        && req.channels.is_empty()
        && req.has.is_empty()
        && req.min_id.is_none()
        && req.max_id.is_none()
        && req.pinned.is_none()
        && req.author_types.is_empty()
        && req.attachment_extensions.is_empty()
        && req.attachment_filenames.is_empty()
        && req.link_hostnames.is_empty();
    if empty {
        return Err(String::new());
    }
    Ok(req)
}




pub fn open(_app: &mut PhoenixApp, window: &mut Window, cx: &mut Context<PhoenixApp>) {
    if let Some(s) = cx.try_global::<Search>().and_then(|s| s.0.as_ref()) {
        let input = s.input.clone();
        if let Some(s) = cx.global_mut::<Search>().0.as_mut() {
            s.idle = false;
        }
        input.update(cx, |s, cx| s.focus(window, cx));
        cx.notify();
        return;
    }
    let input = cx.new(|cx| InputState::new(window, cx).placeholder(crate::t!("search.placeholder")));
    let sub = cx.subscribe_in(&input, window, |app, _, ev: &InputEvent, _, cx| {
        if let InputEvent::PressEnter { .. } = ev {
            submit(app, cx);
        }
    });
    input.update(cx, |s, cx| s.focus(window, cx));
    cx.set_global(Search(Some(SearchState {
        input,
        request: None,
        page: None,
        loading: false,
        error: None,
        sort_menu: false,
        dm_menu: false,
        seq: 0,
        idle: false,
        ac: (String::new(), None),
        cal: None,
        attempts: 0,
        _sub: sub,
    })));
    cx.notify();
}

pub(crate) fn on_context_change(app: &PhoenixApp, cx: &mut App) {
    let Some(req) = cx.try_global::<Search>().and_then(|s| s.0.as_ref()).and_then(|s| s.request.as_ref()) else { return };
    let same = if req.all_dms {
        in_dm(app)
    } else if req.guild.is_some() {
        req.guild == app.sel.guild
    } else {
        app.sel.guild.is_none() && req.channel == app.sel.channel
    };
    if !same {
        cx.global_mut::<Search>().0 = None;
        cx.refresh_windows();
    }
}


fn set_idle(app: &mut PhoenixApp, window: &mut Window, cx: &mut Context<PhoenixApp>) {
    let empty = cx.try_global::<Search>().and_then(|s| s.0.as_ref()).is_none_or(|s| s.input.read(cx).value().trim().is_empty());
    if empty {
        close(app, window, cx);
        return;
    }
    if let Some(s) = cx.global_mut::<Search>().0.as_mut() {
        s.idle = true;
    }
    app.focus_chat_composer(window, cx);
    cx.notify();
}

pub fn on_key(app: &mut PhoenixApp, key: &str, window: &mut Window, cx: &mut Context<PhoenixApp>) -> bool {
    if key == "escape" && crate::ui::search_filters::is_open(cx) {
        if !crate::ui::search_filters::close_popover(cx) {
            crate::ui::search_filters::close(cx);
        }
        return true;
    }
    if key == "escape" && (close_sort_menu(cx) | close_dm_menu(cx)) {
        return true;
    }
    if matches!(key, "up" | "down" | "enter") && !results_shown(cx) {
        let Some(text) = cx.try_global::<Search>().and_then(|s| s.0.as_ref()).map(|s| s.input.read(cx).value().to_string()) else { return false };
        let shape = popout_layout(app, &text, cx);
        let rows = shape.rows();
        if !rows.is_empty() {
            let first = shape.first_selected();
            let Some(s) = cx.global_mut::<Search>().0.as_mut() else { return false };
            if s.ac.0 != text {
                s.ac = (text, first);
            }
            let n = rows.len();
            let cur = s.ac.1.map(|c| c.min(n - 1));
            match key {
                "up" => s.ac.1 = Some(cur.map_or(n - 1, |c| (c + n - 1) % n)),
                "down" => s.ac.1 = Some(cur.map_or(0, |c| (c + 1) % n)),
                _ => {
                    let Some(c) = cur else { return false };
                    activate(app, rows[c].clone(), window, cx);
                    return true;
                }
            }
            cx.notify();
            return true;
        }
    }
    if key == "escape" {
        let input = cx.try_global::<Search>().and_then(|s| s.0.as_ref()).map(|s| s.input.clone());
        if let Some(input) = input.filter(|i| !i.read(cx).value().is_empty() && !results_shown(cx)) {
            input.update(cx, |s, cx| s.set_value("", window, cx));
            cx.notify();
            return true;
        }
        close(app, window, cx);
        return true;
    }
    false
}

fn pick_answer(app: &mut PhoenixApp, value: &str, window: &mut Window, cx: &mut Context<PhoenixApp>) {
    let Some(input) = cx.try_global::<Search>().and_then(|s| s.0.as_ref()).map(|s| s.input.clone()) else { return };
    let text = input.read(cx).value().to_string();
    let Some(p) = pending_filter(&text, &sq::keys()) else { return };
    let next = complete_filter(&text, &p, value);
    input.update(cx, |s, cx| s.set_value(next, window, cx));
    submit(app, cx);
}

fn submit(app: &mut PhoenixApp, cx: &mut Context<PhoenixApp>) {
    let Some(s) = cx.global::<Search>().0.as_ref() else { return };
    let text = s.input.read(cx).value().to_string();
    match build_request(app, &text) {
        Ok(req) => {
            let t = text.trim().to_owned();
            let h = &mut cx.default_global::<SearchHistory>().0;
            h.retain(|x| *x != t);
            h.insert(0, t);
            h.truncate(5);
            run(app, req, cx)
        }
        Err(e) => {
            if let Some(s) = cx.global_mut::<Search>().0.as_mut() {
                s.error = (!e.is_empty()).then(|| e.into());
                s.page = None;
                s.request = None;
            }
            cx.notify();
        }
    }
}







pub fn append_and_submit(app: &mut PhoenixApp, tokens: &str, window: &mut Window, cx: &mut Context<PhoenixApp>) {
    let Some(input) = cx.global::<Search>().0.as_ref().map(|s| s.input.clone()) else { return };
    if !tokens.is_empty() {
        input.update(cx, |s, cx| {
            let v = s.value().trim_end().to_string();
            let sep = if v.is_empty() { "" } else { " " };
            s.set_value(format!("{v}{sep}{tokens}"), window, cx);
        });
    }
    submit(app, cx);
}

fn add_filter(key: FilterKey, window: &mut Window, cx: &mut Context<PhoenixApp>) {
    let Some(s) = cx.global::<Search>().0.as_ref() else { return };
    let input = s.input.clone();
    let prefix = sq::token(key);
    input.update(cx, |s, cx| {
        let v = s.value().to_string();
        let sep = if v.is_empty() || v.ends_with(' ') { "" } else { " " };
        s.set_value(format!("{v}{sep}{prefix}"), window, cx);
        s.focus(window, cx);
    });
}

const FILTERS: [(FilterKey, &str, &str, &str); 4] = [
    (FilterKey::From, "search/user", "search.f_from", "search.v_user"),
    (FilterKey::In, "hash", "search.f_in", "search.v_channel"),
    (FilterKey::Has, "search/attachment", "search.f_has", "search.v_has"),
    (FilterKey::Mentions, "search/at", "search.f_mentions", "search.v_user"),
];





pub fn render(app: &PhoenixApp, window: &mut Window, cx: &mut Context<PhoenixApp>) -> Option<AnyElement> {
    let s = cx.try_global::<Search>()?.0.as_ref()?;
    let input = s.input.clone();
    let loading = s.loading;
    let error = s.error.clone();
    let page = s.page.clone();
    let req = s.request.clone();
    let sort_menu = s.sort_menu;
    if s.idle && (page.is_none() || req.is_none()) && !gpui::Focusable::focus_handle(input.read(cx), cx).is_focused(window) {
        return None;
    }
    if (page.is_none() || req.is_none())
        && let Some(modal) = crate::ui::search_filters::render(app, window, cx)
    {
        return Some(modal);
    }
    let (Some(page), Some(req)) = (page, req) else {
        return Some(options_popout(app, input, error, loading, cx));
    };
    Some(results_panel(app, input, page, req, error, loading, sort_menu, std::rc::Rc::new(set_cross_dm), window, cx))
}








pub(crate) fn adopt_threads(app: &mut PhoenixApp, page: &SearchPage, cx: &mut Context<PhoenixApp>) {
    for t in &page.threads {
        app.channels.entry(t.id).or_insert_with(|| t.clone());
    }
    let mut missing: Vec<Id> = page.messages.iter().map(|m| m.channel).filter(|c| !app.channels.contains_key(c) && app.nav.find_thread(*c).is_none()).collect();
    missing.sort_unstable();
    missing.dedup();
    missing.truncate(5);
    for id in missing {
        app.parity_request(crate::commands::ParityRequest::FetchThread { id }, cx, move |a, r, cx| {
            if let Ok(crate::commands::ParityReply::Thread(ch)) = r {
                a.channels.entry(id).or_insert(ch);
                cx.notify();
            }
        });
    }
}









pub fn set_cross_dm(app: &mut PhoenixApp, on: bool, window: &mut Window, cx: &mut Context<PhoenixApp>) {
    close_dm_menu(cx);
    if cross_dm(app) == on {
        return;
    }
    crate::ui::settings::save(app, crate::ui::settings::SettingsPatch::Proto("dm-search", u64::from(on)), cx);
    let Some(input) = cx.global::<Search>().0.as_ref().map(|s| s.input.clone()) else { return };
    if !on {
        input.update(cx, |s, cx| {
            let v = strip_in(&s.value());
            s.set_value(v, window, cx);
        });
    }
    submit(app, cx);
}







fn history_pills(app: &PhoenixApp, q: &str) -> gpui::Div {
    let mut row = div().flex().items_center().text_size(z(14.)).line_height(z(18.)).font_weight(FontWeight::SEMIBOLD).text_color(tk(idx::TEXT_STRONG)).whitespace_nowrap().overflow_hidden();
    let pill = || div().py(z(3.)).bg(tk(idx::BACKGROUND_MOD_STRONG));
    for seg in history_segments(q) {
        row = match seg {
            HistorySeg::Text(t) => row.child(div().mr(z(8.)).child(t)),
            HistorySeg::Filter { key, value } => {
                let label: SharedString = sq::token(key).into();
                let user = matches!(key, FilterKey::From | FilterKey::Mentions)
                    .then(|| {
                        let n = value.to_lowercase();
                        app.users.values().find(|u| u.name.to_lowercase() == n || u.display_name.to_lowercase() == n)
                    })
                    .flatten();
                let mut answer = pill().pl(z(2.)).pr(z(6.)).mr(z(8.)).rounded_r(z(4.)).flex().items_center().gap(z(4.));
                if let Some(u) = user {
                    answer = answer.child(crate::ui::avatar(Some(u), 16.));
                }
                row.child(pill().pl(z(6.)).pr(z(2.)).rounded_l(z(4.)).child(label)).child(answer.child(value))
            }
        };
    }
    row
}



fn answer_lead(app: &PhoenixApp, lead: &AnswerLead) -> Option<AnyElement> {
    let user = |id: Id| if id == app.me.id { Some(&app.me) } else { app.users.get(&id) };
    Some(match lead {
        AnswerLead::User(id) => avatar(user(*id), 20.),
        AnswerLead::Dm(ch) => avatar(dm_peer(app, *ch), 20.),
        AnswerLead::Channel(kind) => {
            gpui::svg().path(crate::ui::sidebar::channel_icon(*kind).path()).flex_none().size(z(20.)).text_color(tk(idx::TEXT_MUTED)).into_any_element()
        }
        AnswerLead::Glyph(g) => named(g, 20., tk(idx::TEXT_MUTED)).into_any_element(),
        AnswerLead::None => return None,
    })
}

fn answer_label(a: &Answer) -> AnyElement {
    let base = || div().text_size(z(14.)).line_height(z(18.));
    match (&a.lead, &a.sub) {
        (AnswerLead::User(_), Some(sub)) => div()
            .flex()
            .gap(z(3.))
            .min_w_0()
            .child(base().font_weight(FontWeight::SEMIBOLD).text_color(tk(idx::TEXT_DEFAULT)).child(a.label.clone()))
            .child(base().font_weight(FontWeight::MEDIUM).text_color(tk(idx::TEXT_SUBTLE)).child(sub.clone()))
            .into_any_element(),
        (AnswerLead::Channel(_) | AnswerLead::Dm(_), _) => base().font_weight(FontWeight::SEMIBOLD).text_color(tk(idx::TEXT_STRONG)).child(a.label.clone()).into_any_element(),
        _ => base().font_weight(FontWeight::MEDIUM).text_color(tk(idx::TEXT_STRONG)).child(a.label.clone()).into_any_element(),
    }
}

fn answers_body(app: &PhoenixApp, key: FilterKey, list: &[Answer], selected: usize, cx: &mut Context<PhoenixApp>) -> gpui::Div {
    let title = sq::group_title(key);
    let header = if title.is_empty() { div().h(z(8.)) } else { group_header(title) };
    let mut group = div().flex().flex_col().gap(z(4.)).child(header);
    for (i, a) in list.iter().enumerate() {
        let value = a.value.clone();
        group = group.child(
            option_row(("search-answer", i))
                .when(i == selected, |d| d.bg(tk(idx::INTERACTIVE_BACKGROUND_HOVER)))
                .on_click(cx.listener(move |a, _, w, cx| pick_answer(a, &value, w, cx)))
                .children(answer_lead(app, &a.lead).map(|l| div().flex_none().mr(z(8.)).child(l)))
                .child(answer_label(a)),
        );
    }
    group
}

#[derive(Clone, Debug, PartialEq)]
enum Row {
    Answer(String),
    SearchFor,
    Filter(FilterKey),
    MoreFilters(bool),
    Cross(FilterKey, Answer),
    FindIn(String, SharedString),
    History(String),
}

enum Item {
    Row(Row),
    Group { title: SharedString, clear: bool, rows: Vec<Row> },
}

enum Layout {
    Answers(FilterKey, Vec<Answer>),
    Calendar(PendingFilter),
    Hidden,
    Items(Vec<Item>),
}

impl Layout {
    fn rows(&self) -> Vec<Row> {
        match self {
            Self::Answers(_, list) => list.iter().map(|a| Row::Answer(a.value.clone())).collect(),
            Self::Items(items) => items
                .iter()
                .flat_map(|i| match i {
                    Item::Row(r) => vec![r.clone()],
                    Item::Group { rows, .. } => rows.clone(),
                })
                .collect(),
            Self::Calendar(_) | Self::Hidden => Vec::new(),
        }
    }

    fn first_selected(&self) -> Option<usize> {
        matches!(self, Self::Answers(..)).then_some(0)
    }
}

fn filter_rows(skip_in: bool) -> Vec<Row> {
    FILTERS.iter().filter(|(k, ..)| !(skip_in && *k == FilterKey::In)).map(|(k, ..)| Row::Filter(*k)).chain([Row::MoreFilters(true)]).collect()
}

fn popout_layout(app: &PhoenixApp, raw: &str, cx: &App) -> Layout {
    let keys = sq::keys();
    if let Some(p) = pending_filter(raw, &keys) {
        if p.key.is_date() {
            return Layout::Calendar(p);
        }
        let list = sq::answers(app, p.key, &p.partial);
        return if list.is_empty() { Layout::Hidden } else { Layout::Answers(p.key, list) };
    }
    let dm = in_dm(app);
    let all_dms = dm && cross_dm(app);
    let skip_in = dm && !all_dms;
    let filters = || Item::Group { title: crate::t!("search.filters"), clear: false, rows: filter_rows(skip_in) };
    let mut items = Vec::new();
    if raw.trim().is_empty() {
        if all_dms && let Some(cur) = app.sel.channel {
            let tag = dm_tag(app, cur);
            items.push(Item::Row(Row::FindIn(format!("{}{}", sq::token(FilterKey::In), quote(&tag)), tag)));
        }
        items.push(filters());
        let history = cx.try_global::<SearchHistory>().map(|h| h.0.clone()).unwrap_or_default();
        if !history.is_empty() {
            items.push(Item::Group { title: crate::t!("search.history"), clear: true, rows: history.into_iter().map(Row::History).collect() });
        }
        return Layout::Items(items);
    }
    items.push(Item::Row(Row::SearchFor));
    let cross = sq::free_word(raw, &keys).map(|(_, w)| sq::cross_answers(app, &w, skip_in)).unwrap_or_default();
    if cross.is_empty() {
        items.push(filters());
    } else {
        items.push(Item::Row(Row::MoreFilters(false)));
        for (k, list) in cross {
            items.push(Item::Group { title: sq::group_title(k), clear: false, rows: list.into_iter().map(|a| Row::Cross(k, a)).collect() });
        }
    }
    Layout::Items(items)
}

fn set_and_submit(app: &mut PhoenixApp, q: String, window: &mut Window, cx: &mut Context<PhoenixApp>) {
    let Some(inp) = cx.global::<Search>().0.as_ref().map(|s| s.input.clone()) else { return };
    inp.update(cx, |s, cx| s.set_value(q, window, cx));
    submit(app, cx);
}

fn activate(app: &mut PhoenixApp, row: Row, window: &mut Window, cx: &mut Context<PhoenixApp>) {
    match row {
        Row::Answer(v) => pick_answer(app, &v, window, cx),
        Row::SearchFor => submit(app, cx),
        Row::Filter(k) => add_filter(k, window, cx),
        Row::MoreFilters(_) => crate::ui::search_filters::open(app, window, cx),
        Row::Cross(k, a) => pick_cross(k, &a.value, window, cx),
        Row::FindIn(q, _) | Row::History(q) => set_and_submit(app, q, window, cx),
    }
}

fn pick_cross(key: FilterKey, value: &str, window: &mut Window, cx: &mut Context<PhoenixApp>) {
    let Some(input) = cx.try_global::<Search>().and_then(|s| s.0.as_ref()).map(|s| s.input.clone()) else { return };
    let text = input.read(cx).value().to_string();
    let Some((start, _)) = sq::free_word(&text, &sq::keys()) else { return };
    let next = sq::replace_word(&text, start, key, value);
    input.update(cx, |s, cx| {
        s.set_value(next, window, cx);
        s.focus(window, cx);
    });
    cx.notify();
}

fn pick_date(app: &mut PhoenixApp, d: NaiveDate, window: &mut Window, cx: &mut Context<PhoenixApp>) {
    let Some(input) = cx.try_global::<Search>().and_then(|s| s.0.as_ref()).map(|s| s.input.clone()) else { return };
    let text = input.read(cx).value().to_string();
    let Some(p) = pending_filter(&text, &sq::keys()) else { return };
    let next = complete_filter(&text, &p, &d.format("%Y-%m-%d").to_string());
    if let Some(s) = cx.global_mut::<Search>().0.as_mut() {
        s.cal = None;
    }
    input.update(cx, |s, cx| s.set_value(next, window, cx));
    submit(app, cx);
}


fn date_popout(p: &PendingFilter, cx: &mut Context<PhoenixApp>) -> gpui::Stateful<gpui::Div> {
    let today = chrono::Local::now().date_naive();
    let first = |d: NaiveDate| d.with_day(1).unwrap_or(d);
    let start = p.start;
    let month = cx.try_global::<Search>().and_then(|s| s.0.as_ref()).and_then(|s| s.cal).filter(|(at, _)| *at == start).map_or(first(today), |(_, m)| m);
    let (y, m, d) = MIN_SEARCH_DATE;
    let spec = crate::ui::search_filters::CalSpec { key: "popout".into(), month, selected: today, min: NaiveDate::from_ymd_opt(y, m, d), six: true, width: 356. };
    let on_month: crate::ui::search_filters::OnMonth = std::rc::Rc::new(move |to: NaiveDate, cx: &mut App| {
        if let Some(s) = cx.global_mut::<Search>().0.as_mut() {
            s.cal = Some((start, to));
        }
    });
    let on_day: crate::ui::search_filters::OnDay = std::rc::Rc::new(|d: NaiveDate, a: &mut PhoenixApp, w: &mut Window, cx: &mut Context<PhoenixApp>| pick_date(a, d, w, cx));
    crate::ui::search_filters::calendar_box(spec, on_month, on_day, cx)
}




fn cross_row(app: &PhoenixApp, key: FilterKey, a: &Answer) -> Vec<AnyElement> {
    let glyph = match key {
        FilterKey::Mentions => "search/at",
        FilterKey::In => "hash",
        _ => "search/user",
    };
    let token: SharedString = sq::token(key).into();
    let body = match &a.lead {
        AnswerLead::User(id) => {
            let user = if *id == app.me.id { Some(&app.me) } else { app.users.get(id) };
            two_line(
            div()
                .flex()
                .items_center()
                .gap(z(4.))
                .child(avatar(user, 16.))
                .child(text_14(FontWeight::SEMIBOLD, idx::TEXT_DEFAULT, a.label.clone()))
                .into_any_element(),
            div()
                .flex()
                .items_center()
                .gap(z(4.))
                .child(text_14(FontWeight::SEMIBOLD, idx::TEXT_SUBTLE, token))
                .child(text_14(FontWeight::MEDIUM, idx::TEXT_MUTED, a.sub.clone().unwrap_or_default()))
                .into_any_element(),
            )
        }
        lead => {
            let icon = match lead {
                AnswerLead::Channel(kind) => {
                    gpui::svg().path(crate::ui::sidebar::channel_icon(*kind).path()).flex_none().size(z(14.)).mr(z(4.)).text_color(tk(idx::TEXT_DEFAULT)).into_any_element()
                }
                AnswerLead::Dm(ch) => div().flex_none().mr(z(4.)).child(avatar(dm_peer(app, *ch), 16.)).into_any_element(),
                _ => div().into_any_element(),
            };
            div()
                .flex()
                .items_center()
                .gap(z(4.))
                .min_w_0()
                .child(text_14(FontWeight::MEDIUM, idx::TEXT_STRONG, token))
                .child(div().flex().items_center().min_w_0().child(icon).child(text_14(FontWeight::SEMIBOLD, idx::TEXT_STRONG, a.label.clone()).truncate()))
        }
    };
    vec![row_lead(glyph).into_any_element(), body.into_any_element()]
}

fn row_el(app: &PhoenixApp, row: &Row, ix: usize, selected: bool, query: &str, cx: &mut Context<PhoenixApp>) -> AnyElement {
    let base = option_row(("search-row", ix)).when(selected, |d| d.bg(tk(idx::INTERACTIVE_BACKGROUND_HOVER)));
    let picked = row.clone();
    let base = base.on_click(cx.listener(move |a, _, w, cx| activate(a, picked.clone(), w, cx)));
    let children: Vec<AnyElement> = match row {
        Row::Answer(_) => Vec::new(),
        Row::SearchFor => vec![
            row_lead("search").into_any_element(),
            div()
                .flex()
                .gap(z(4.))
                .child(text_14(FontWeight::MEDIUM, idx::TEXT_STRONG, crate::t!("search.search_for")))
                .child(text_14(FontWeight::SEMIBOLD, idx::TEXT_STRONG, query.to_owned()).mr(z(8.)))
                .into_any_element(),
        ],
        Row::Filter(k) => {
            let (glyph, label, value) = FILTERS.iter().find(|(f, ..)| f == k).map_or(("search", "", ""), |(_, g, l, v)| (*g, *l, *v));
            vec![
                row_lead(glyph).into_any_element(),
                two_line(
                    text_14(FontWeight::MEDIUM, idx::TEXT_STRONG, crate::t!(label)).into_any_element(),
                    div()
                        .flex()
                        .gap(z(4.))
                        .child(text_14(FontWeight::SEMIBOLD, idx::TEXT_SUBTLE, sq::token(*k)))
                        .child(text_14(FontWeight::MEDIUM, idx::TEXT_MUTED, crate::t!(value)))
                        .into_any_element(),
                )
                .into_any_element(),
            ]
        }
        Row::MoreFilters(true) => vec![
            row_lead("inbox/filter").into_any_element(),
            two_line(
                text_14(FontWeight::MEDIUM, idx::TEXT_STRONG, crate::t!("search.f_more")).into_any_element(),
                text_14(FontWeight::MEDIUM, idx::TEXT_MUTED, crate::t!("search.v_more")).into_any_element(),
            )
            .into_any_element(),
        ],
        Row::MoreFilters(false) => {
            vec![row_lead("inbox/filter").into_any_element(), text_14(FontWeight::MEDIUM, idx::TEXT_STRONG, crate::t!("search.f_add")).into_any_element()]
        }
        Row::Cross(k, a) => cross_row(app, *k, a),
        Row::FindIn(_, tag) => vec![
            row_lead("search").into_any_element(),
            text_14(FontWeight::MEDIUM, idx::TEXT_STRONG, crate::t!("search.find_in", name = tag.clone())).into_any_element(),
        ],
        Row::History(q) => vec![row_lead("search").into_any_element(), history_pills(app, q).into_any_element()],
    };
    base.children(children).into_any_element()
}


fn options_popout(app: &PhoenixApp, input: Entity<InputState>, error: Option<SharedString>, loading: bool, cx: &mut Context<PhoenixApp>) -> AnyElement {
    let raw = input.read(cx).value().to_string();
    let shape = popout_layout(app, &raw, cx);
    let stored = cx.try_global::<Search>().and_then(|s| s.0.as_ref()).filter(|s| s.ac.0 == raw).map(|s| s.ac.1);
    let selected = stored.unwrap_or_else(|| shape.first_selected());
    let mut body = div().flex().flex_col();
    match shape {
        Layout::Calendar(p) => {
            let cal = date_popout(&p, cx);
            return popout_frame(input, div().child(cal), false, cx);
        }
        Layout::Answers(key, list) => {
            let sel = selected.unwrap_or(0).min(list.len() - 1);
            body = body.child(answers_body(app, key, &list, sel, cx));
        }
        Layout::Hidden => {
            if error.is_none() && !loading {
                return div().absolute().top_0().left_0().right_0().bottom_0().child(live_bar(&input, true, cx)).into_any_element();
            }
        }
        Layout::Items(items) => {
            let query = raw.trim().to_owned();
            let mut n = 0;
            for item in items {
                match item {
                    Item::Row(r) => {
                        body = body.child(row_el(app, &r, n, selected == Some(n), &query, cx));
                        n += 1;
                    }
                    Item::Group { title, clear, rows } => {
                        if n > 0 {
                            body = body.child(divider());
                        }
                        let mut header = group_header(title);
                        if clear {
                            header = header.child(
                                div()
                                    .id("search-clear-history")
                                    .cursor_pointer()
                                    .child(named("chat/trash", 18., tk(idx::TEXT_SUBTLE)))
                                    .on_click(cx.listener(|_, _, _, cx| {
                                        cx.default_global::<SearchHistory>().0.clear();
                                        cx.notify();
                                    })),
                            );
                        }
                        let mut group = div().flex().flex_col().gap(z(4.)).child(header);
                        for r in rows {
                            group = group.child(row_el(app, &r, n, selected == Some(n), &query, cx));
                            n += 1;
                        }
                        body = body.child(group);
                    }
                }
            }
        }
    }
    if let Some(e) = error {
        body = body.child(div().px(z(8.)).pt(z(8.)).text_size(z(14.)).text_color(tk(idx::TEXT_FEEDBACK_CRITICAL)).child(e));
    }
    if loading {
        body = body.child(div().px(z(8.)).pt(z(8.)).text_size(z(14.)).text_color(tk(idx::TEXT_MUTED)).child(crate::t!("search.searching")));
    }
    popout_frame(input, body, true, cx)
}

fn popout_frame(input: Entity<InputState>, body: gpui::Div, pad: bool, cx: &mut Context<PhoenixApp>) -> AnyElement {
    let bar = live_bar(&input, true, cx);
    div()
        .absolute()
        .top_0()
        .left_0()
        .right_0()
        .bottom_0()
        .child(bar)
        .child(
            div()
                .id("search-popout")
                .debug_selector(|| "search-options-popout".into()).tag(|| "search-options-popout".into())
                .on_mouse_down_out(cx.listener(|a, ev: &gpui::MouseDownEvent, w, cx| {
                    let bar = gpui::Bounds::new(
                        gpui::point(w.viewport_size().width - z(8. + 244.), z(layout::TITLE_BAR_H + 8.)),
                        gpui::size(z(244.), z(32.)),
                    );
                    if !bar.contains(&ev.position) && !crate::ui::search_filters::is_open(cx) {
                        set_idle(a, w, cx);
                    }
                }))
                .absolute()
                .top(z(layout::TITLE_BAR_H + layout::HEADER_H - 3.))
                .right(z(12.))
                .w(z(356.))
                .when(pad, |d| d.px(z(8.)).py(z(12.)))
                .when(!pad, |d| d.overflow_hidden())
                .rounded(z(8.))
                .border_1()
                .border_color(tk(idx::BORDER_SUBTLE))
                .bg(tk(idx::BACKGROUND_SURFACE_HIGH))
                .shadow(crate::ui::inbox::popout_shadow())
                .occlude()
                .child(body),
        )
        .into_any_element()
}
