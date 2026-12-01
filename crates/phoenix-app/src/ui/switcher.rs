use std::collections::HashMap;

use gpui::{
    AnyElement, Context, FontWeight, IntoElement, ParentElement, SharedString, Styled, Subscription, Window,
    div, prelude::*, px,
};
use gpui_component::input::{Input, InputEvent, InputState};

use crate::{
    app::PhoenixApp,
    model::Id,
    theme::{c, generated::idx, tok},
    ui::{avatar, icon, sidebar::channel_icon},
};

pub use phoenix_nav_ui::switcher::*;

pub struct Switcher {
    pub input: gpui::Entity<InputState>,
    pub results: Vec<Row>,
    pub selected: usize,
    pub _sub: Subscription,
}

pub fn visit(app: &mut PhoenixApp, id: Id) {
    let h = &mut app.nav.switcher_history;
    h.retain(|x| *x != id);
    h.insert(0, id);
    h.truncate(HISTORY);
}

pub use phoenix_nav_ui::switcher_rank::{Boost, SwitcherSource, compute_with};

impl SwitcherSource for PhoenixApp {
    fn me(&self) -> Id {
        self.me.id
    }
    fn users(&self) -> &HashMap<Id, crate::model::User> {
        &self.users
    }
    fn guilds(&self) -> &[crate::model::Guild] {
        &self.guilds
    }
    fn channels(&self) -> &HashMap<Id, crate::model::Channel> {
        &self.channels
    }
    fn guild_channels(&self) -> &HashMap<Id, Vec<Id>> {
        &self.guild_channels
    }
    fn dms(&self) -> &[Id] {
        &self.dms
    }
    fn members(&self) -> &HashMap<Id, Vec<crate::model::Member>> {
        &self.members
    }
    fn nav(&self) -> &crate::ui::home::data::NavState {
        &self.nav
    }
    fn sel_guild(&self) -> Option<Id> {
        self.sel.guild
    }
    fn sel_channel(&self) -> Option<Id> {
        self.sel.channel
    }
    fn recent_authors(&self, channel: Id) -> Box<dyn Iterator<Item = Id> + '_> {
        Box::new(self.messages.get(&channel).into_iter().flat_map(|m| m.msgs.iter().rev().map(|m| m.author)))
    }
}

pub fn places(cx: &gpui::App) -> HashMap<u64, i64> {
    cx.try_global::<crate::ui::pickers::Pickers>().and_then(|p| p.frecency.as_ref()).map(|f| f.places.clone()).unwrap_or_default()
}

pub fn compute(app: &PhoenixApp, places: HashMap<u64, i64>, raw: &str) -> Vec<Row> {
    compute_with(app, &Boost::new(app, places), raw)
}


pub fn open(app: &mut PhoenixApp, window: &mut Window, cx: &mut Context<PhoenixApp>) {
    if app.screen != crate::app::Screen::Main {
        return;
    }
    crate::ui::pickers::load_frecency(app, cx);
    let input = cx.new(|cx| InputState::new(window, cx).placeholder(crate::t!("switcher.placeholder")));
    let sub = cx.subscribe_in(&input, window, |app, _, ev: &InputEvent, window, cx| match ev {
        InputEvent::Change => update(app, cx),
        InputEvent::PressEnter { .. } => {
            if let Some(t) = app.switcher.as_ref().and_then(|s| s.results.get(s.selected).and_then(Row::target)) {
                activate(app, t, window, cx);
            }
        }
        _ => {}
    });
    input.update(cx, |s, cx| s.focus(window, cx));
    app.switcher = Some(Switcher { input, results: Vec::new(), selected: 0, _sub: sub });
    update(app, cx);
}

pub fn update(app: &mut PhoenixApp, cx: &mut Context<PhoenixApp>) {
    let Some(sw) = &app.switcher else { return };
    let q = sw.input.read(cx).value().to_string();
    let res = compute(app, places(cx), &q);
    if let Some(sw) = &mut app.switcher {
        sw.selected = step(&res, None, true);
        sw.results = res;
    }
    cx.notify();
}

pub fn activate(app: &mut PhoenixApp, t: Target, window: &mut Window, cx: &mut Context<PhoenixApp>) {
    app.close_switcher(window, cx);
    match t {
        Target::Channel(id) | Target::Dm(id) => app.select_channel(id, cx),
        Target::Guild(id) => app.select_guild(Some(id), cx),
        Target::User(user) => app.open_dm_with(user, cx),
    }
}

pub fn on_key(app: &mut PhoenixApp, key: &str, _window: &mut Window, cx: &mut Context<PhoenixApp>) -> bool {
    let Some(sw) = app.switcher.as_mut() else { return false };
    match key {
        "up" | "down" => {
            if sw.results.iter().any(|r| matches!(r, Row::Hit(_))) {
                sw.selected = step(&sw.results, Some(sw.selected), key == "down");
                cx.notify();
            }
            true
        }
        "tab" => true,
        _ => false,
    }
}

const W: f32 = 679.;

fn tk(i: usize) -> gpui::Hsla {
    c(tok(i))
}

type Line = (AnyElement, SharedString, Option<SharedString>, Option<SharedString>, Option<SharedString>);

pub fn render(app: &PhoenixApp, sw: &Switcher, cx: &mut Context<PhoenixApp>) -> impl IntoElement {
    let fg = tk(idx::INTERACTIVE_TEXT_DEFAULT);
    let mut rows = div().id("switcher-results").mt(px(16.)).h(px(236.)).pr(px(16.)).overflow_y_scroll().track_scroll(&crate::ui::chat::scrollbar::handle("switcher-results")).flex().flex_col();
    if sw.results.is_empty() {
        rows = rows.child(
            div()
                .size_full()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .text_size(px(16.))
                .line_height(px(20.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(tk(idx::TEXT_MUTED))
                .child(crate::t!("switcher.cant_find"))
                .child(div().text_color(tk(idx::TEXT_LINK)).child(crate::t!("switcher.learn_more_qs"))),
        );
    }
    for (i, row) in sw.results.iter().enumerate() {
        let t = match row {
            Row::Header(text) => {
                rows = rows.child(
                    div()
                        .h(px(34.))
                        .flex_none()
                        .px(px(10.))
                        .pt(px(4.))
                        .text_size(px(14.))
                        .line_height(px(30.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(fg)
                        .child(text.clone()),
                );
                continue;
            }
            Row::Hit(t) => *t,
        };
        let unread = match t {
            Target::Channel(id) | Target::Dm(id) => app.channels.get(&id).is_some_and(|c| c.unread),
            Target::Guild(id) => app.guilds.iter().any(|g| g.id == id && g.unread),
            Target::User(_) => false,
        };
        let (lead, name, user, note, misc): Line = match t {
            Target::Channel(id) => {
                let Some(ch) = app.channels.get(&id) else { continue };
                let guild = ch.guild.and_then(|g| app.guilds.iter().find(|x| x.id == g)).map(|g| g.name.clone());
                let note = ch.parent.and_then(|p| app.channels.get(&p)).map(|p| p.name.clone());
                let lead = div().w(px(20.)).h(px(16.)).flex().justify_center().child(icon(channel_icon(ch.kind), 16., fg)).into_any_element();
                (lead, ch.name.clone(), None, note, guild)
            }
            Target::Dm(id) => {
                let Some(ch) = app.channels.get(&id) else { continue };
                let user = app.users.values().find(|u| u.display_name == ch.name || u.name == ch.name);
                (avatar(user, 20.), ch.name.clone(), user.map(|u| u.name.clone()), None, None)
            }
            Target::User(id) => {
                let u = app.users.get(&id);
                (avatar(u, 20.), u.map(|u| u.display_name.clone()).unwrap_or_default(), u.map(|u| u.name.clone()), None, None)
            }
            Target::Guild(id) => {
                let Some(g) = app.guilds.iter().find(|g| g.id == id) else { continue };
                let lead = match &g.icon {
                    crate::model::ImageRef::Url(u) => gpui::img(u.clone()).size(px(20.)).rounded(px(3.)).into_any_element(),
                    _ => div()
                        .size(px(20.))
                        .rounded(px(3.))
                        .bg(tk(idx::BACKGROUND_BASE_LOW))
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_size(px(8.))
                        .child(g.acronym.clone())
                        .into_any_element(),
                };
                (lead, g.name.clone(), None, Some(crate::t!("switcher.guild")), None)
            }
        };
        let selected = i == sw.selected;
        rows = rows.child(
            div()
                .id(("sw", i))
                .h(px(34.))
                .flex_none()
                .px(px(10.))
                .rounded(px(3.))
                .flex()
                .items_center()
                .cursor_pointer()
                .text_size(px(16.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(if unread { tk(idx::TEXT_STRONG) } else { fg })
                .when(selected, |d| d.bg(tk(idx::INTERACTIVE_BACKGROUND_SELECTED)))
                .on_mouse_move(cx.listener(move |a, _, _, cx| {
                    if let Some(sw) = a.switcher.as_mut()
                        && sw.selected != i
                    {
                        sw.selected = i;
                        cx.notify();
                    }
                }))
                .on_click(cx.listener(move |a, _, w, cx| activate(a, t, w, cx)))
                .child(div().flex_none().mr(px(5.)).child(lead))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .items_center()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .child(div().mr(px(4.)).flex_shrink(1.).min_w_0().overflow_hidden().text_ellipsis().child(name))
                        .children(user.map(|u| div().flex_none().font_weight(FontWeight::NORMAL).opacity(0.6).child(u)))
                        .children(note.map(|n| {
                            div()
                                .flex_shrink(1.)
                                .min_w_0()
                                .mt(px(1.))
                                .overflow_hidden()
                                .text_ellipsis()
                                .text_size(px(10.))
                                .line_height(px(14.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(tk(idx::TEXT_MUTED))
                                .child(n)
                        })),
                )
                .children(misc.map(|m| {
                    div()
                        .ml(px(4.))
                        .flex_none()
                        .max_w(px(140.))
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .text_size(px(14.))
                        .line_height(px(18.))
                        .opacity(0.6)
                        .child(m)
                })),
        );
    }
    let sym = |s: &'static str| {
        div()
            .mx(px(1.))
            .p(px(2.))
            .rounded(px(4.))
            .bg(tk(idx::BACKGROUND_BASE_LOWEST))
            .font_family(crate::theme::FONT_MONO())
            .child(s)
    };
    let protip = div()
        .pt(px(10.))
        .border_t_1()
        .border_color(tk(idx::BORDER_SUBTLE))
        .flex()
        .items_center()
        .flex_wrap()
        .text_size(px(12.))
        .line_height(px(16.))
        .text_color(tk(idx::TEXT_DEFAULT))
        .child(
            div()
                .mr(px(3.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(tk(idx::TEXT_FEEDBACK_POSITIVE))
                .child(crate::t!("switcher.protip_label")),
        )
        .child(div().mr(px(3.)).child(crate::t!("switcher.protip")))
        .children(["@", "#", "!", "*", "$"].map(sym))
        .child(div().ml(px(3.)).mr(px(3.)).child(crate::t!("switcher.protip_after")))
        .child(div().text_color(tk(idx::TEXT_LINK)).child(crate::t!("switcher.learn_more")));
    div()
        .id("switcher-backdrop")
        .absolute()
        .inset_0()
        .bg(tk(idx::BACKGROUND_SCRIM))
        .flex()
        .justify_center()
        .items_center()
        .on_click(cx.listener(|a, _, w, cx| a.close_switcher(w, cx)))
        .child(
            div()
                .id("switcher")
                .w(px(W))
                .pt(px(12.))
                .px(px(20.))
                .rounded(px(8.))
                .bg(tk(idx::MODAL_BACKGROUND))
                .border_1()
                .border_color(tk(idx::BORDER_SUBTLE))
                .shadow_lg()
                .text_color(tk(idx::TEXT_DEFAULT))
                .flex()
                .flex_col()
                .on_click(|_, _, cx| cx.stop_propagation())
                .child(
                    div()
                        .h(px(70.))
                        .flex_none()
                        .px(px(12.))
                        .rounded(px(8.))
                        .bg(tk(idx::INPUT_BACKGROUND_DEFAULT))
                        .border_1()
                        .border_color(tk(idx::INPUT_BORDER_DEFAULT))
                        .flex()
                        .items_center()
                        .text_size(px(22.))
                        .text_color(tk(idx::TEXT_DEFAULT))
                        .child(Input::new(&sw.input).appearance(false).bordered(false).px(px(0.)).text_size(px(22.))),
                )
                .child(div().h(px(262.)).flex_none().child(crate::ui::chat::scrollbar::host(crate::ui::chat::scrollbar::Bar::Auto).mr(px(-17.)).child(rows).children(crate::ui::chat::scrollbar::bar_for("switcher-results", crate::ui::chat::scrollbar::Bar::Auto))))
                .child(protip.pb(px(1.))),
        )
}
