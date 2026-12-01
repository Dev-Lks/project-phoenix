use std::cell::RefCell;
use std::collections::HashMap;

use gpui::{AnyElement, Context, Entity, FontWeight, IntoElement, ParentElement, SharedString, Styled, Subscription, Window, div, prelude::*};
use gpui_component::input::{InputEvent, InputState, Textarea, TextareaState};
use serde_json::{Value, json};

use crate::{
    app::PhoenixApp,
    model::{Id, ImageRef},
    theme::{c, generated::{global, idx}, tok, z},
    ui::controls::{BtnKind, button},
    ui::home::data::{NavReply, NavRequest},
};

pub const TEXT_MAX: usize = 150;
pub const PARAGRAPH_MAX: usize = 1000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Terms,
    Text,
    Paragraph,
    Choice,
}

impl Kind {
    pub fn of(f: &Value) -> Option<Self> {
        match f.get("field_type").and_then(Value::as_str)? {
            "TERMS" => Some(Self::Terms),
            "TEXT_INPUT" => Some(Self::Text),
            "PARAGRAPH" => Some(Self::Paragraph),
            "MULTIPLE_CHOICE" => Some(Self::Choice),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Answer {
    Text(String),
    Choice(usize),
    Agree(bool),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Form {
    pub version: String,
    pub description: String,
    pub fields: Vec<Value>,
}

pub fn parse_form(v: &Value) -> Form {
    Form {
        version: v.get("version").and_then(Value::as_str).unwrap_or_default().to_owned(),
        description: v.get("description").and_then(Value::as_str).unwrap_or_default().to_owned(),
        fields: v.get("form_fields").and_then(Value::as_array).map(|a| a.iter().filter(|f| Kind::of(f).is_some()).cloned().collect()).unwrap_or_default(),
    }
}

pub fn has_manual_fields(fields: &[Value]) -> bool {
    fields.iter().any(|f| Kind::of(f) != Some(Kind::Terms))
}

pub fn field_valid(f: &Value, a: Option<&Answer>) -> bool {
    let required = f.get("required").and_then(Value::as_bool).unwrap_or(false) || Kind::of(f) == Some(Kind::Terms);
    if !required {
        return true;
    }
    match (Kind::of(f), a) {
        (Some(Kind::Terms), Some(Answer::Agree(on))) => *on,
        (Some(Kind::Text | Kind::Paragraph), Some(Answer::Text(t))) => !t.trim().is_empty(),
        (Some(Kind::Choice), Some(Answer::Choice(i))) => f.get("choices").and_then(Value::as_array).is_some_and(|c| *i < c.len()),
        _ => false,
    }
}

pub fn invalid(fields: &[Value], answers: &HashMap<usize, Answer>) -> (bool, bool) {
    let mut any = false;
    let mut terms = false;
    for (i, f) in fields.iter().enumerate() {
        if !field_valid(f, answers.get(&i)) {
            any = true;
            terms |= Kind::of(f) == Some(Kind::Terms);
        }
    }
    (any, terms)
}

pub fn submit_body(form: &Form, answers: &HashMap<usize, Answer>) -> Value {
    let fields: Vec<Value> = form
        .fields
        .iter()
        .enumerate()
        .map(|(i, f)| {
            let mut f = f.clone();
            let response = match answers.get(&i) {
                Some(Answer::Text(t)) => json!(t),
                Some(Answer::Choice(k)) => json!(k),
                Some(Answer::Agree(on)) => json!(on),
                None => Value::Null,
            };
            if let Some(o) = f.as_object_mut() {
                o.insert("response".into(), response);
            }
            f
        })
        .collect();
    json!({ "version": form.version, "form_fields": fields })
}

struct Open {
    guild: Id,
    form: Form,
    preview: bool,
    answers: HashMap<usize, Answer>,
    inputs: HashMap<usize, Entity<InputState>>,
    areas: HashMap<usize, Entity<TextareaState>>,
    subs: Vec<Subscription>,
    focused: bool,
    busy: bool,
    error: Option<SharedString>,
}

thread_local! {
    static OPEN: RefCell<Option<Open>> = const { RefCell::new(None) };
}

pub fn open(guild: Id, form: Form, preview: bool, cx: &mut Context<PhoenixApp>) {
    OPEN.with(|o| {
        *o.borrow_mut() = Some(Open { guild, form, preview, answers: HashMap::new(), inputs: HashMap::new(), areas: HashMap::new(), subs: Vec::new(), focused: false, busy: false, error: None });
    });
    cx.notify();
}

pub fn open_for_guild(app: &mut PhoenixApp, guild: Id, cx: &mut Context<PhoenixApp>) {
    app.nav_request(NavRequest::FetchMemberVerification(guild), cx, move |_, res, cx| {
        if let Ok(NavReply::Json(v)) = res {
            open(guild, parse_form(&v), false, cx);
        }
    });
}

pub fn is_open() -> bool {
    OPEN.with(|o| o.borrow().is_some())
}

pub fn close(cx: &mut gpui::App) {
    OPEN.with(|o| o.borrow_mut().take());
    cx.refresh_windows();
}

pub fn preview_answer(i: usize, a: Answer) {
    OPEN.with(|o| {
        if let Some(o) = o.borrow_mut().as_mut() {
            o.answers.insert(i, a);
        }
    });
}

fn set_answer(i: usize, a: Answer) {
    preview_answer(i, a);
}

fn prepare(window: &mut Window, cx: &mut Context<PhoenixApp>) {
    let want: Vec<(usize, Kind)> = OPEN.with(|o| {
        let o = o.borrow();
        let Some(o) = o.as_ref() else { return Vec::new() };
        o.form
            .fields
            .iter()
            .enumerate()
            .filter_map(|(i, f)| match Kind::of(f) {
                Some(k @ Kind::Text) if !o.inputs.contains_key(&i) => Some((i, k)),
                Some(k @ Kind::Paragraph) if !o.areas.contains_key(&i) => Some((i, k)),
                _ => None,
            })
            .collect()
    });
    for (i, k) in want {
        let ph = crate::t!("gs.access.pv_answer_ph");
        if k == Kind::Text {
            let e = cx.new(|cx| InputState::new(window, cx).placeholder(ph));
            let sub = cx.subscribe_in(&e, window, move |_, st, ev: &InputEvent, w, cx| {
                if let InputEvent::Change = ev {
                    let v = st.read(cx).value().to_string();
                    let cut: String = v.replace(['\n', '\r'], " ").chars().take(TEXT_MAX).collect();
                    if cut != v {
                        st.update(cx, |s, cx| s.set_value(cut.clone(), w, cx));
                    }
                    set_answer(i, Answer::Text(cut));
                    cx.notify();
                }
            });
            OPEN.with(|o| {
                if let Some(o) = o.borrow_mut().as_mut() {
                    o.subs.push(sub);
                    o.inputs.insert(i, e);
                }
            });
        } else {
            let e = cx.new(|cx| TextareaState::new(window, cx).auto_grow(3, 50).placeholder(ph));
            let sub = cx.subscribe_in(&e, window, move |_, st, ev: &InputEvent, w, cx| {
                if let InputEvent::Change = ev {
                    let v = st.read(cx).value().to_string();
                    let cut: String = v.chars().take(PARAGRAPH_MAX).collect();
                    if cut != v {
                        st.update(cx, |s, cx| s.set_value(cut.clone(), w, cx));
                    }
                    set_answer(i, Answer::Text(cut));
                    cx.notify();
                }
            });
            OPEN.with(|o| {
                if let Some(o) = o.borrow_mut().as_mut() {
                    o.subs.push(sub);
                    o.areas.insert(i, e);
                }
            });
        }
    }
    let first = OPEN.with(|o| {
        let mut o = o.borrow_mut();
        let o = o.as_mut()?;
        if o.focused || o.preview {
            return None;
        }
        o.focused = true;
        match o.form.fields.first().and_then(Kind::of) {
            Some(Kind::Text) => o.inputs.get(&0).cloned().map(Field::Input),
            Some(Kind::Paragraph) => o.areas.get(&0).cloned().map(Field::Area),
            _ => None,
        }
    });
    match first {
        Some(Field::Input(e)) => e.update(cx, |st, cx| st.focus(window, cx)),
        Some(Field::Area(e)) => e.update(cx, |st, cx| st.focus(window, cx)),
        None => {}
    }
}

enum Field {
    Input(Entity<InputState>),
    Area(Entity<TextareaState>),
}

fn text(t: impl Into<SharedString>, size: f32, line: f32, weight: FontWeight, color: usize) -> gpui::Div {
    div().text_size(z(size)).line_height(z(line)).font_weight(weight).text_color(c(tok(color))).child(t.into())
}

fn field_title(t: SharedString) -> gpui::Div {
    div().mb(z(12.)).overflow_hidden().child(text(t, 16., 20., FontWeight::NORMAL, idx::TEXT_STRONG))
}

fn input_frame(min_h: f32) -> gpui::Div {
    div()
        .relative()
        .min_h(z(min_h))
        .px(z(12.))
        .py(z(10.))
        .rounded(z(8.))
        .border_1()
        .border_color(c(tok(idx::INPUT_BORDER_DEFAULT)))
        .bg(c(tok(idx::INPUT_BACKGROUND_DEFAULT)))
        .text_size(z(16.))
        .line_height(z(20.))
}

fn render_field(app: &PhoenixApp, i: usize, f: &Value, answers: &HashMap<usize, Answer>, inputs: &HashMap<usize, Entity<InputState>>, areas: &HashMap<usize, Entity<TextareaState>>, cx: &mut Context<PhoenixApp>) -> AnyElement {
    let label: SharedString = f.get("label").and_then(Value::as_str).unwrap_or_default().to_owned().into();
    let strings = |k: &str| f.get(k).and_then(Value::as_array).map(|a| a.iter().filter_map(|v| v.as_str().map(str::to_owned)).collect::<Vec<_>>()).unwrap_or_default();
    let body: AnyElement = match Kind::of(f) {
        Some(Kind::Terms) => {
            let agree = matches!(answers.get(&i), Some(Answer::Agree(true)));
            let values = strings("values");
            let n = values.len();
            let rows = div().rounded(z(8.)).py(z(10.)).px(z(17.)).bg(c(tok(idx::BACKGROUND_MOD_SUBTLE))).flex().flex_col().children(values.into_iter().enumerate().map(|(k, v)| {
                div()
                    .flex()
                    .items_start()
                    .px(z(4.))
                    .pt(z(if k == 0 { 8. } else { 16. }))
                    .pb(z(if k + 1 == n { 8. } else { 16. }))
                    .when(k + 1 < n, |d| d.border_b_1().border_color(c(tok(idx::BORDER_SUBTLE))))
                    .child(text(format!("{}.", k + 1), 16., 20., FontWeight::NORMAL, idx::TEXT_MUTED).flex_none())
                    .child(div().flex_1().min_w_0().pl(z(12.)).child(crate::ui::components::markdown_md(app, &v)))
            }));
            let check = div()
                .id(("app-form-agree", i))
                .mt(z(16.))
                .flex()
                .items_center()
                .gap(z(8.))
                .cursor_pointer()
                .on_click(cx.listener(move |_, _, _, cx| {
                    set_answer(i, Answer::Agree(!agree));
                    cx.notify();
                }))
                .child(
                    div()
                        .size(z(24.))
                        .flex_none()
                        .rounded(z(6.))
                        .border_1()
                        .border_color(c(tok(if agree { idx::CONTROL_BRAND_FOREGROUND_NEW } else { idx::INTERACTIVE_TEXT_DEFAULT })))
                        .when(agree, |d| d.bg(c(tok(idx::CONTROL_BRAND_FOREGROUND_NEW))).flex().items_center().justify_center().child(gpui::svg().path(crate::icons::path("check")).size(z(16.)).text_color(gpui::white()))),
                )
                .child(text(crate::t!("gs.access.pv_agree"), 16., 20., FontWeight::NORMAL, idx::TEXT_DEFAULT));
            return div().mt(z(40.)).p(z(1.)).child(field_title(crate::t!("gs.access.pv_rules"))).child(rows).child(check).into_any_element();
        }
        Some(Kind::Paragraph) => match areas.get(&i) {
            Some(e) => {
                let left = PARAGRAPH_MAX.saturating_sub(e.read(cx).value().to_string().chars().count());
                input_frame(88.)
                    .child(Textarea::new(e).appearance(false).bordered(false))
                    .child(div().absolute().right(z(10.)).bottom(z(6.)).child(text(left.to_string(), 12., 16., FontWeight::NORMAL, idx::TEXT_MUTED)))
                    .into_any_element()
            }
            None => input_frame(88.).child(text(crate::t!("gs.access.pv_answer_ph"), 16., 20., FontWeight::NORMAL, idx::INPUT_PLACEHOLDER_TEXT_DEFAULT)).into_any_element(),
        },
        Some(Kind::Choice) => {
            let picked = match answers.get(&i) {
                Some(Answer::Choice(k)) => *k,
                _ => usize::MAX,
            };
            let e = cx.entity();
            crate::ui::modals::settings_form::radio_group(
                "app-form-choice",
                strings("choices").into_iter().map(|o| (SharedString::from(o), None)).collect(),
                picked,
                std::rc::Rc::new(move |k, _, cx| {
                    set_answer(i, Answer::Choice(k));
                    e.update(cx, |_, cx| cx.notify());
                }),
            )
        }
        _ => match inputs.get(&i) {
            Some(e) => crate::ui::modals::input_box(e).into_any_element(),
            None => input_frame(40.).child(text(crate::t!("gs.access.pv_answer_ph"), 16., 20., FontWeight::NORMAL, idx::INPUT_PLACEHOLDER_TEXT_DEFAULT)).into_any_element(),
        },
    };
    div().mt(z(40.)).p(z(1.)).child(field_title(label)).child(body).into_any_element()
}

fn guild_card(app: &PhoenixApp, guild: Id) -> (AnyElement, gpui::Background) {
    let lower = c(tok(idx::BACKGROUND_BASE_LOWER));
    let lowest = c(tok(idx::BACKGROUND_BASE_LOWEST));
    let g = app.store.guilds.iter().find(|g| g.id == guild);
    let icon = g.and_then(|g| match &g.icon {
        ImageRef::Url(u) => Some(u.clone()),
        ImageRef::Default(_) => None,
    });
    let members = g.and_then(|g| g.member_count).map(u64::from);
    let card = crate::ui::discovery::StaticCard {
        guild: crate::ui::discovery::DiscoverableGuild {
            id: guild.0,
            name: g.map(|g| g.name.clone()).unwrap_or_default(),
            description: SharedString::default(),
            icon: icon.clone(),
            banner: None,
            online: 0,
            members: members.unwrap_or(0),
            verified: false,
            partnered: false,
        },
        online: None,
        members,
        local_splash: None,
    };
    let palette = icon.as_ref().and_then(|u| crate::ui::avatar_color::icon_palette(u.as_ref()));
    let (from, to) = crate::ui::modals::server_settings::access::icon_gradient(palette.as_deref(), lower, lowest);
    (
        crate::ui::discovery::static_card(&card, 280., crate::ui::discovery::STATIC_CARD_H).into_any_element(),
        gpui::linear_gradient(315., gpui::linear_color_stop(from, 0.), gpui::linear_color_stop(to, 1.)),
    )
}

fn submit(a: &mut PhoenixApp, cx: &mut Context<PhoenixApp>) {
    let Some((guild, body, preview)) = OPEN.with(|o| {
        let mut o = o.borrow_mut();
        let o = o.as_mut()?;
        o.busy = !o.preview;
        o.error = None;
        Some((o.guild, submit_body(&o.form, &o.answers), o.preview))
    }) else {
        return;
    };
    if preview {
        close(cx);
        return;
    }
    a.nav_request(NavRequest::SubmitApplication { guild, body }, cx, |_, res, cx| match res {
        Ok(_) => close(cx),
        Err(e) => {
            OPEN.with(|o| {
                if let Some(o) = o.borrow_mut().as_mut() {
                    o.busy = false;
                    o.error = Some(e.0.into());
                }
            });
            cx.notify();
        }
    });
}

pub fn render(app: &PhoenixApp, window: &mut Window, cx: &mut Context<PhoenixApp>) -> Option<AnyElement> {
    if !is_open() {
        return None;
    }
    prepare(window, cx);
    let (guild, form, answers, inputs, areas, busy, error) = OPEN.with(|o| {
        let o = o.borrow();
        let o = o.as_ref()?;
        Some((o.guild, o.form.clone(), o.answers.clone(), o.inputs.clone(), o.areas.clone(), o.busy, o.error.clone()))
    })?;
    let zoom = crate::theme::zoom();
    let vw = f32::from(window.viewport_size().width) / zoom;
    let vh = f32::from(window.viewport_size().height) / zoom;
    let manual = has_manual_fields(&form.fields);
    let (bad, bad_terms) = invalid(&form.fields, &answers);
    let disabled = bad || busy;
    let name = app.store.guilds.iter().find(|g| g.id == guild).map(|g| g.name.clone()).unwrap_or_default();
    let mut content = div()
        .w_full()
        .max_w(z(640.))
        .mb(z(20.))
        .flex()
        .flex_col()
        .child(text(if manual { crate::t!("gs.access.pv_title", guildName = name) } else { crate::t!("gs.access.pv_title_rules") }, 32., 40., FontWeight::MEDIUM, idx::TEXT_STRONG).my(z(8.)))
        .child(text(if manual { crate::t!("gs.access.pv_desc") } else { crate::t!("gs.access.pv_desc_rules") }, 14., 18., FontWeight::NORMAL, idx::TEXT_DEFAULT));
    for (i, f) in form.fields.iter().enumerate() {
        content = content.child(render_field(app, i, f, &answers, &inputs, &areas, cx));
    }
    let tip = (disabled && bad && manual).then(|| if bad_terms { crate::t!("gs.access.pv_need_rules") } else { crate::t!("gs.access.pv_need_answers") });
    let submit_btn = div()
        .id("app-form-submit-wrap")
        .flex_none()
        .ml(z(12.))
        .when_some(tip, |d, t| d.tooltip(crate::ui::tooltip::tip(t)))
        .child(button("app-form-submit", crate::t!("gs.access.pv_submit"), BtnKind::Primary).when(disabled, |b| b.opacity(0.5).cursor_not_allowed()).on_click(cx.listener(move |a, _, _, cx| {
            if !disabled {
                submit(a, cx);
            }
        })));
    let footer = div()
        .w_full()
        .flex_none()
        .flex()
        .flex_row_reverse()
        .items_center()
        .justify_between()
        .gap(z(16.))
        .py(z(8.))
        .child(submit_btn)
        .when_some(error.clone(), |d, e| d.child(text(e, 12., 16., FontWeight::NORMAL, idx::TEXT_FEEDBACK_CRITICAL)))
        .when(error.is_none() && manual, |d| {
            d.child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(z(4.))
                    .child(text(crate::t!("gs.access.pv_footer1"), 12., 16., FontWeight::NORMAL, idx::TEXT_DEFAULT))
                    .child(text(crate::t!("gs.access.pv_footer2"), 12., 16., FontWeight::NORMAL, idx::TEXT_DEFAULT)),
            )
        });
    if let Some(crate::model::Guild { icon: ImageRef::Url(u), .. }) = app.store.guilds.iter().find(|g| g.id == guild) {
        crate::ui::avatar_color::ensure_palette(u.as_ref(), cx);
    }
    let (card, gradient) = guild_card(app, guild);
    let close_action: crate::ui::modal::Action = std::rc::Rc::new(|_, cx| close(cx));
    let close2 = close_action.clone();
    let body = div()
        .relative()
        .w(z(crate::ui::modals::server_settings::access::modal_width(vw)))
        .min_h(z(400.))
        .max_h(z(vh * 0.95))
        .flex()
        .rounded(z(global::RADIUS_MD))
        .border_1()
        .border_color(c(tok(idx::BORDER_SUBTLE)))
        .bg(c(tok(idx::BACKGROUND_SURFACE_HIGH)))
        .shadow(crate::ui::inbox::shadow_high())
        .child(
            div()
                .relative()
                .flex_none()
                .w(gpui::relative(0.33))
                .min_w(z(400.))
                .my(z(8.))
                .mx(z(16.))
                .p(z(12.))
                .rounded(z(8.))
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .child(div().absolute().top_0().left_0().size_full().rounded(z(8.)).opacity(0.33).bg(gradient))
                .child(card),
        )
        .child(
            div().flex_1().min_w_0().flex().flex_col().items_center().child(
                div()
                    .w_full()
                    .max_w(z(720.))
                    .flex_1()
                    .min_h_0()
                    .pt(z(60.))
                    .px(z(24.))
                    .pb(z(36.))
                    .flex()
                    .flex_col()
                    .items_center()
                    .child(div().id("app-form-scroll").w_full().flex_1().min_h_0().overflow_y_scroll().flex().flex_col().items_center().child(content))
                    .child(footer),
            ),
        )
        .child(
            div()
                .id("app-form-close")
                .absolute()
                .top(z(32.))
                .right(z(32.))
                .size(z(24.))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .on_click(move |_, w, cx| close2(w, cx))
                .child(gpui::svg().path(crate::icons::path("close")).size(z(24.)).text_color(c(tok(idx::INTERACTIVE_TEXT_DEFAULT)))),
        );
    Some(crate::ui::modal::frame("app-form-backdrop", close_action, body))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn form() -> Form {
        parse_form(&json!({
            "version": "2026-11-30T10:00:00+00:00",
            "description": "Tell us about you",
            "form_fields": [
                {"field_type": "TERMS", "label": "Read and agree to the server rules", "values": ["Be kind"], "required": true},
                {"field_type": "TEXT_INPUT", "label": "Where did you find us?", "required": true},
                {"field_type": "PARAGRAPH", "label": "Why do you want to join?", "required": false},
                {"field_type": "MULTIPLE_CHOICE", "label": "Pick one", "choices": ["A", "B"], "required": true},
                {"field_type": "VERIFICATION", "label": "ignored"}
            ]
        }))
    }

    #[test]
    fn parses_the_form_and_validates_like_the_client() {
        let f = form();
        assert_eq!(f.fields.len(), 4);
        assert!(has_manual_fields(&f.fields));
        assert!(!has_manual_fields(&f.fields[..1]));
        let mut a = HashMap::new();
        assert_eq!(invalid(&f.fields, &a), (true, true));
        a.insert(0, Answer::Agree(true));
        assert_eq!(invalid(&f.fields, &a), (true, false));
        a.insert(1, Answer::Text("   ".into()));
        a.insert(3, Answer::Choice(1));
        assert_eq!(invalid(&f.fields, &a), (true, false));
        a.insert(1, Answer::Text("A friend".into()));
        assert_eq!(invalid(&f.fields, &a), (false, false));
        a.insert(3, Answer::Choice(5));
        assert!(invalid(&f.fields, &a).0);
    }

    #[test]
    fn submit_body_carries_every_response() {
        let f = form();
        let a: HashMap<usize, Answer> = [(0, Answer::Agree(true)), (1, Answer::Text("A friend".into())), (3, Answer::Choice(1))].into_iter().collect();
        let b = submit_body(&f, &a);
        assert_eq!(b["version"], json!("2026-11-30T10:00:00+00:00"));
        assert_eq!(b["form_fields"][0]["response"], json!(true));
        assert_eq!(b["form_fields"][1]["response"], json!("A friend"));
        assert_eq!(b["form_fields"][2]["response"], Value::Null);
        assert_eq!(b["form_fields"][3]["response"], json!(1));
        assert_eq!(b["form_fields"][3]["choices"], json!(["A", "B"]));
    }
}
