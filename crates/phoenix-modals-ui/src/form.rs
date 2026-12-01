use std::rc::Rc;

use gpui::{AnyElement, Context, Entity, IntoElement, ParentElement, SharedString, Styled, div, prelude::*};
use gpui_component::input::{InputState, TextareaState};

use phoenix_host::AppHost;
use phoenix_i18n::t;
use phoenix_media::fit;
use phoenix_theme::z;
use phoenix_ui_kit::controls::{BtnKind, button, checkbox_option, radio_option};

use crate::{
    card::{area_box, card, close_action, input_box},
    fields::field_label,
};

pub trait FormHost: AppHost {
    fn with_form(f: &mut dyn FnMut(&mut Form<Self>));
    fn take_form() -> Option<Form<Self>>;
}

pub type Submit<H> = Rc<dyn Fn(&mut H, Vec<String>, Option<usize>, &mut Context<H>)>;

pub struct Field {
    pub label: SharedString,
    pub placeholder: SharedString,
    pub initial: String,
    pub input: Option<Entity<InputState>>,
    pub rows: usize,
    pub area: Option<Entity<TextareaState>>,
    pub max_len: Option<usize>,
    pub disabled: bool,
    pub required: bool,
    pub limit: Option<gpui::Subscription>,
}

impl Field {
    pub fn new(label: SharedString, placeholder: SharedString, initial: impl Into<String>) -> Self {
        Self { label, placeholder, initial: initial.into(), input: None, rows: 1, area: None, max_len: None, disabled: false, required: false, limit: None }
    }

    pub fn rows(mut self, rows: usize) -> Self {
        self.rows = rows.max(1);
        self
    }

    pub fn required(mut self) -> Self {
        self.required = true;
        self
    }

    pub fn disabled(mut self) -> Self {
        self.disabled = true;
        self
    }

    pub fn max_len(mut self, utf16_units: usize) -> Self {
        self.max_len = Some(utf16_units);
        self
    }

    pub fn value(&self, cx: &gpui::App) -> String {
        match (&self.area, &self.input) {
            (Some(a), _) => a.read(cx).value().to_string(),
            (None, Some(i)) => i.read(cx).value().to_string(),
            _ => String::new(),
        }
    }
}

pub struct Form<H> {
    pub title: SharedString,
    pub subtitle: Option<SharedString>,
    pub fields: Vec<Field>,
    pub choices: Vec<SharedString>,
    pub choice: Option<usize>,
    pub check: Option<(SharedString, bool)>,
    pub submit: SharedString,
    pub danger: bool,
    pub on_submit: Submit<H>,
    pub preview: Option<(gpui::ImageSource, u32, u32)>,
    pub width: f32,
}

fn disabled_input_box(i: &Entity<InputState>) -> gpui::Div {
    input_box(i).opacity(0.5).child(div().absolute().inset_0().cursor(gpui::CursorStyle::OperationNotAllowed).on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())).relative()
}



pub fn label(t: SharedString) -> gpui::Div {
    field_label(t, false)
}

pub fn values<H>(f: &Form<H>, cx: &gpui::App) -> Vec<String> {
    let mut v: Vec<String> = f.fields.iter().map(|fl| fl.value(cx)).collect();
    if let Some((_, on)) = &f.check {
        v.push(if *on { "1" } else { "0" }.to_string());
    }
    v
}

pub fn render<H: FormHost>(f: &Form<H>, cx: &mut Context<H>) -> AnyElement {
    let mut body = div().flex().flex_col().gap(z(16.));
    if let Some((im, iw, ih)) = &f.preview {
        let (w, h) = fit(*iw, *ih, f.width - 80., 150.);
        body = body.child(div().mt(z(8.)).ml(z(16.)).child(gpui::img(im.clone()).w(z(w)).h(z(h)).object_fit(gpui::ObjectFit::Contain)));
    }
    for (n, fl) in f.fields.iter().enumerate() {
        let mut col = div().id(("aform-field", n)).flex().flex_col().child(field_label(fl.label.clone(), fl.required));
        if let Some(a) = &fl.area {
            col = col.child(area_box(a, fl.rows));
        } else if let Some(i) = &fl.input {
            col = col.child(if fl.disabled { disabled_input_box(i) } else { input_box(i) });
        }
        body = body.child(col);
    }
    for (n, ch) in f.choices.iter().enumerate() {
        let on = f.choice == Some(n);
        body = body.child(radio_option(("aform-choice", n), ch.clone(), on).on_click(cx.listener(move |_, _, _, cx| {
            H::with_form(&mut |f| f.choice = Some(n));
            cx.notify();
        })));
    }
    if let Some((text, on)) = f.check.clone() {
        body = body.child(checkbox_option("aform-check", text, on).on_click(cx.listener(move |_, _, _, cx| {
            H::with_form(&mut |f| {
                if let Some((_, v)) = &mut f.check {
                    *v = !*v;
                }
            });
            cx.notify();
        })));
    }
    let alert = f.fields.is_empty() && f.choices.is_empty() && (f.submit == t!("common.okay") || f.submit == t!("forum.got_it"));
    let footer = div()
        .flex()
        .gap(z(8.))
        .when(!alert, |d| {
            d.child(button("aform-cancel", t!("common.cancel"), BtnKind::Secondary).on_click({
                let close = close_action(cx);
                move |_, w, cx| close(w, cx)
            }))
        })
        .child(
            button("aform-submit", f.submit.clone(), if f.danger { BtnKind::Critical } else { BtnKind::Primary }).on_click(cx.listener(|a, _, _, cx| {
                if let Some(f) = H::take_form() {
                    let vals = values(&f, cx);
                    (f.on_submit)(a, vals, f.choice, cx);
                }
                cx.notify();
            })),
        );
    card(f.width, f.title.clone(), f.subtitle.clone(), body.into_any_element(), Some(footer.into_any_element()), cx)
}
