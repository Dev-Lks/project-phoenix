use std::cell::RefCell;

use gpui::{AnyElement, Context, Div, Entity, FontWeight, IntoElement, ParentElement, SharedString, Styled, Subscription, Window, div, img, prelude::*};
use gpui_component::input::{Input, InputState};
use serde_json::{Value, json};

use crate::{
    app::PhoenixApp,
    theme::{c, generated::idx, tok, z},
    ui::{
        profile_board::Board,
        profile_games::{Game, Kind},
    },
};

pub const SUGGESTED: usize = 6;

#[derive(Clone, Debug, PartialEq)]
pub struct GameDraft {
    pub kind: &'static str,
    pub title: &'static str,
    pub games: Vec<Game>,
    pub dismissed: bool,
}

impl GameDraft {
    pub fn new(kind: &'static str, title: &'static str) -> Self {
        Self { kind, title, games: Vec::new(), dismissed: false }
    }

    pub fn cap(&self) -> usize {
        kind_of(self.kind).map_or(1, Kind::cap)
    }
}

pub fn kind_of(s: &str) -> Option<Kind> {
    Some(match s {
        "favorite_games" => Kind::Favorite,
        "current_games" => Kind::Current,
        "want_to_play_games" => Kind::WantToPlay,
        "played_games" => Kind::Played,
        _ => return None,
    })
}

pub fn kind_str(k: Kind) -> &'static str {
    match k {
        Kind::Favorite => "favorite_games",
        Kind::Current => "current_games",
        Kind::WantToPlay => "want_to_play_games",
        Kind::Played => "played_games",
    }
}

struct Picker {
    slot: usize,
    input: Entity<InputState>,
    _sub: Subscription,
}

thread_local! {
    static SUGGEST: RefCell<Option<Vec<Game>>> = const { RefCell::new(None) };
    static PICKER: RefCell<Option<Picker>> = const { RefCell::new(None) };
}

pub fn reset() {
    PICKER.with_borrow_mut(|p| *p = None);
}

pub fn close_picker() -> bool {
    PICKER.with_borrow_mut(|p| p.take().is_some())
}

pub fn suggestion_ids(recent: &[u64]) -> Vec<u64> {
    let mut out: Vec<u64> = Vec::new();
    for id in recent {
        if *id != 0 && !out.contains(id) {
            out.push(*id);
        }
    }
    out
}

pub fn load_suggestions(app: &PhoenixApp, ids: Vec<u64>, cx: &mut Context<PhoenixApp>) {
    if SUGGEST.with_borrow(Option::is_some) || ids.is_empty() {
        return;
    }
    SUGGEST.with_borrow_mut(|s| *s = Some(Vec::new()));
    let fut = app.backend.games(ids.clone());
    cx.spawn(async move |this, cx| {
        let Ok(mut games) = fut.await else { return };
        games.sort_by_key(|g| ids.iter().position(|i| *i == g.id).unwrap_or(usize::MAX));
        SUGGEST.with_borrow_mut(|s| *s = Some(games));
        let _ = this.update(cx, |_, cx| cx.notify());
    })
    .detach();
}

fn suggestions() -> Vec<Game> {
    SUGGEST.with_borrow(|s| s.clone().unwrap_or_default())
}

pub fn matches(games: &[Game], query: &str, taken: &[u64]) -> Vec<Game> {
    let q = query.trim().to_lowercase();
    games.iter().filter(|g| !taken.contains(&g.id) && (q.is_empty() || g.name.to_lowercase().contains(&q))).cloned().collect()
}

pub fn add_game(d: &mut GameDraft, g: Game) {
    if d.games.len() < d.cap() && !d.games.iter().any(|x| x.id == g.id) {
        d.games.push(g);
    }
}

pub fn body(drafts: &[GameDraft], board: &Board) -> Value {
    let mut out: Vec<Value> = drafts
        .iter()
        .filter(|d| !d.games.is_empty())
        .map(|d| json!({ "data": { "type": d.kind, "games": d.games.iter().map(|g| json!({ "game_id": g.id.to_string() })).collect::<Vec<_>>() } }))
        .collect();
    out.extend(crate::ui::profile_board::ordered(
        board,
        |w| json!({ "data": { "type": "application", "application_id": w.app_id.to_string() } }),
        |w| Some(json!({ "data": { "type": kind_str(w.kind), "games": w.games.iter().map(|g| json!({ "game_id": g.id.to_string() })).collect::<Vec<_>>() } })),
    ));
    Value::Array(out)
}

fn with_draft(a: &mut PhoenixApp, slot: usize, f: impl FnOnce(&mut GameDraft)) {
    if let Some(d) = a.settings.as_mut().and_then(|s| s.profile.as_mut()).and_then(|e| e.game_drafts.get_mut(slot)) {
        f(d);
    }
}

fn open_picker(slot: usize, window: &mut Window, cx: &mut Context<PhoenixApp>) {
    let input = cx.new(|cx| InputState::new(window, cx).placeholder(crate::t!("pe.game_search")));
    let sub = cx.observe(&input, |_, _, cx| cx.notify());
    input.update(cx, |i, cx| i.focus(window, cx));
    PICKER.with_borrow_mut(|p| *p = Some(Picker { slot, input, _sub: sub }));
    cx.notify();
}

fn cover(g: &Game, w: f32, h: f32, radius: f32) -> Div {
    let url = g.cover.clone().or_else(|| g.icon.clone());
    div()
        .w(z(w))
        .h(z(h))
        .flex_none()
        .rounded(z(radius))
        .overflow_hidden()
        .children(url.map(|u| img(u).size_full().object_fit(gpui::ObjectFit::Cover)))
}

fn picker_popout(slot: usize, taken: &[u64], cx: &mut Context<PhoenixApp>) -> Option<AnyElement> {
    let (pslot, input) = PICKER.with_borrow(|p| p.as_ref().map(|p| (p.slot, p.input.clone())))?;
    if pslot != slot {
        return None;
    }
    let query = input.read(cx).value().to_string();
    let hits = matches(&suggestions(), &query, taken);
    let rows: Vec<AnyElement> = if hits.is_empty() {
        vec![div().px(z(12.)).py(z(8.)).text_size(z(16.)).line_height(z(24.)).text_color(c(tok(idx::TEXT_MUTED))).child(crate::t!("pe.game_none")).into_any_element()]
    } else {
        hits.into_iter()
            .enumerate()
            .map(|(i, g)| {
                let name = g.name.clone();
                div()
                    .id(("pe-game-row", i))
                    .h(z(40.))
                    .flex_none()
                    .flex()
                    .items_center()
                    .px(z(12.))
                    .rounded(z(4.))
                    .text_size(z(16.))
                    .line_height(z(24.))
                    .text_color(c(tok(idx::TEXT_DEFAULT)))
                    .cursor_pointer()
                    .hover(|s| s.bg(c(tok(idx::BACKGROUND_MOD_SUBTLE))).text_color(c(tok(idx::TEXT_STRONG))))
                    .active(|s| s.bg(c(tok(idx::BACKGROUND_MOD_NORMAL))))
                    .on_click(cx.listener(move |a, _, _, cx| {
                        let g = g.clone();
                        with_draft(a, slot, |d| add_game(d, g));
                        close_picker();
                        cx.notify();
                    }))
                    .child(div().truncate().child(name))
                    .into_any_element()
            })
            .collect()
    };
    let pop = div()
        .id("pe-game-picker")
        .occlude()
        .w(z(400.))
        .max_h(z(353.))
        .p(z(8.))
        .flex()
        .flex_col()
        .gap(z(4.))
        .rounded(z(8.))
        .bg(c(tok(idx::BACKGROUND_SURFACE_HIGHEST)))
        .border_1()
        .border_color(c(tok(idx::BORDER_SUBTLE)))
        .shadow(crate::ui::inbox::popout_shadow())
        .on_mouse_down_out(cx.listener(|_, _, _, cx| {
            close_picker();
            cx.notify();
        }))
        .child(
            div()
                .h(z(38.))
                .flex_none()
                .px(z(10.))
                .flex()
                .items_center()
                .rounded(z(8.))
                .bg(c(tok(idx::INPUT_BACKGROUND_DEFAULT)))
                .border_1()
                .border_color(c(tok(idx::INPUT_BORDER_ACTIVE)))
                .child(Input::new(&input).appearance(false).bordered(false).px_0().text_size(z(16.))),
        )
        .child(div().id("pe-game-list").flex().flex_col().min_h_0().overflow_y_scroll().children(rows));
    Some(crate::media::lru::deferred(gpui::anchored().snap_to_window().child(crate::ui::popout_motion::popout("pe-game-picker-motion", crate::ui::popout_motion::Kind::Scale, crate::ui::popout_motion::Side::Right, pop))).with_priority(2).into_any_element())
}

pub struct Colors {
    pub strong: gpui::Hsla,
    pub muted: gpui::Hsla,
    pub card: gpui::Hsla,
}

pub fn render(drafts: &[GameDraft], col: &Colors, cx: &mut Context<PhoenixApp>) -> Vec<Div> {
    let sugg = suggestions();
    drafts
        .iter()
        .enumerate()
        .map(|(slot, d)| {
            let taken: Vec<u64> = d.games.iter().map(|g| g.id).collect();
            let full = d.games.len() >= d.cap();
            let tiles = d.games.iter().enumerate().map(|(i, g)| {
                let name = g.name.clone();
                div()
                    .id(("pe-draft-game", slot * 32 + i))
                    .relative()
                    .child(cover(g, 83., 110., 4.))
                    .tooltip(move |window, cx| gpui_component::tooltip::Tooltip::new(name.clone()).build(window, cx))
            });
            let add = (!full).then(|| {
                div()
                    .relative()
                    .child(
                        div()
                            .id(("pe-draft-add", slot))
                            .w(z(83.))
                            .h(z(110.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .bg(col.card)
                            .cursor_pointer()
                            .hover(|s| s.opacity(0.8))
                            .on_click(cx.listener(move |_, _, window, cx| open_picker(slot, window, cx)))
                            .child(gpui::svg().path(crate::icons::path("plus")).size(z(24.)).text_color(col.muted)),
                    )
                    .child(div().absolute().top_0().left(z(91.)).children(picker_popout(slot, &taken, cx)))
            });
            let head = div()
                .flex()
                .gap(z(16.))
                .items_center()
                .children(tiles)
                .children(add)
                .when(d.games.is_empty(), |h| {
                    h.child(div().flex_1().min_w_0().text_size(z(14.)).line_height(z(16.)).text_color(col.strong).child(crate::t!("pe.game_hint")))
                });
            let rest: Vec<Game> = matches(&sugg, "", &taken).into_iter().take(SUGGESTED).collect();
            let show_sugg = !d.dismissed && !full && !rest.is_empty();
            div()
                .p(z(16.))
                .rounded(z(12.))
                .bg(col.card)
                .flex()
                .flex_col()
                .gap(z(12.))
                .child(div().text_size(z(14.)).line_height(z(18.)).font_weight(FontWeight::SEMIBOLD).text_color(col.strong).child(crate::t!(d.title)))
                .child(head)
                .when(show_sugg, |card| {
                    card.child(div().h(z(1.)).bg(col.muted.opacity(0.24))).child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(z(8.))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .child(div().text_size(z(12.)).line_height(z(16.)).font_weight(FontWeight::MEDIUM).text_color(col.strong).child(crate::t!("pe.game_suggested")))
                                    .child(
                                        div()
                                            .id(("pe-draft-dismiss", slot))
                                            .size(z(20.))
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .cursor_pointer()
                                            .on_click(cx.listener(move |a, _, _, cx| {
                                                with_draft(a, slot, |d| d.dismissed = true);
                                                cx.notify();
                                            }))
                                            .child(gpui::svg().path(crate::icons::path("close")).size(z(16.)).text_color(col.muted)),
                                    ),
                            )
                            .child(div().flex().gap(z(12.)).children(rest.into_iter().enumerate().map(|(i, g)| {
                                let name: SharedString = crate::t!("pe.game_add_named", game = g.name.clone());
                                let pick = g.clone();
                                div()
                                    .id(("pe-draft-sugg", slot * 32 + i))
                                    .cursor_pointer()
                                    .hover(|s| s.opacity(0.8))
                                    .tooltip(move |window, cx| gpui_component::tooltip::Tooltip::new(name.clone()).build(window, cx))
                                    .on_click(cx.listener(move |a, _, _, cx| {
                                        let g = pick.clone();
                                        with_draft(a, slot, |d| add_game(d, g));
                                        cx.notify();
                                    }))
                                    .child(cover(&g, 53., 71., 4.))
                            }))),
                    )
                })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::profile_games::GameWidget;
    use crate::ui::settings::profile_widgets::AppWidget;

    fn g(id: u64, name: &str) -> Game {
        Game { id, name: name.to_owned().into(), cover: None, icon: None }
    }

    #[test]
    fn favorite_takes_one_game_and_search_filters_taken_ones() {
        let mut d = GameDraft::new("favorite_games", "pe.widget_favorite");
        add_game(&mut d, g(1, "Homefront"));
        add_game(&mut d, g(2, "ROBLOX"));
        assert_eq!(d.games.iter().map(|g| g.id).collect::<Vec<_>>(), [1]);
        let all = [g(1, "Homefront"), g(2, "ROBLOX"), g(3, "Call of Duty: Black Ops")];
        assert_eq!(matches(&all, "call", &[]).len(), 1);
        assert_eq!(matches(&all, "", &[1]).iter().map(|g| g.id).collect::<Vec<_>>(), [2, 3]);
        assert_eq!(suggestion_ids(&[5, 0, 5, 7]), [5, 7]);
    }

    #[test]
    fn body_puts_new_widgets_first_and_keeps_the_rest_in_order() {
        let mut d = GameDraft::new("favorite_games", "pe.widget_favorite");
        let empty = GameDraft::new("played_games", "pe.widget_played");
        add_game(&mut d, g(9, "Homefront"));
        let board = Board {
            widgets: vec![AppWidget { app_id: 42, order: 1, ..Default::default() }],
            games: vec![GameWidget { kind: Kind::Played, games: vec![g(3, "R")], order: 0 }],
            ..Default::default()
        };
        let v = body(&[d, empty], &board);
        assert_eq!(
            v,
            json!([
                { "data": { "type": "favorite_games", "games": [{ "game_id": "9" }] } },
                { "data": { "type": "played_games", "games": [{ "game_id": "3" }] } },
                { "data": { "type": "application", "application_id": "42" } }
            ])
        );
        assert!(!crate::actions::guard::read_only_write(&crate::actions::guard::GuardedWrite::put_profile_widgets(v)));
    }
}
