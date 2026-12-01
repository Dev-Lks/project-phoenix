use std::collections::HashSet;

use gpui::{
    AnyElement, App, Entity, FontWeight, IntoElement, ParentElement, SharedString, StyledText, Window,
    div, prelude::*, px,
};
use gpui_component::input::{Input, InputState, Textarea, TextareaState};

use phoenix_api::models as api;
pub use phoenix_chat_ui::message_components::*;
pub use phoenix_ui_kit::message_controls::*;
use phoenix_backend::types::poll::apply_own_vote;
pub use phoenix_chat_ui::poll_view::render_poll;
pub use phoenix_chat_ui::components_view::{CompCtx, ComponentsHost, render, render_static};

use crate::{
    app::PhoenixApp,
    commands::{
        ParityRequest,
        state::{ModalSpec, ModalView},
        store::{self, PollView},
    },
    markdown::MentionResolver,
    model::Id,
    richtext::{self, RBlock},
    theme::{Palette, c, fz, z},
};

struct Names<'a>(&'a PhoenixApp);

impl MentionResolver for Names<'_> {
    fn user(&self, id: u64) -> Option<String> {
        self.0.users.get(&Id(id)).map(|u| u.display_name.to_string())
    }
    fn channel(&self, id: u64) -> Option<String> {
        self.0.channels.get(&Id(id)).map(|c| c.name.to_string())
    }
    fn mention_channel(&self, id: u64) -> Option<crate::markdown::MentionChannel> {
        self.0.resolver().mention_channel(id)
    }
    fn role(&self, id: u64) -> Option<String> {
        self.0.roles.values().flatten().find(|r| r.id == Id(id)).map(|r| r.name.to_string())
    }
}

pub fn markdown(app: &PhoenixApp, text: &str) -> AnyElement {
    markdown_sized(app, text, false, None, None)
}

pub fn markdown_in(app: &PhoenixApp, text: &str, entity: &Entity<PhoenixApp>, msg: Id) -> AnyElement {
    markdown_sized(app, text, false, Some((entity, msg)), None)
}

pub fn markdown_highlighted(
    app: &PhoenixApp,
    text: &str,
    entity: &Entity<PhoenixApp>,
    msg: Id,
    hl: &crate::search_highlight::Highlighter,
) -> AnyElement {
    markdown_sized(app, text, false, Some((entity, msg)), Some(hl))
}

pub fn markdown_md(app: &PhoenixApp, text: &str) -> AnyElement {
    markdown_lines(app, text, false, None, None, Some(20.))
}

pub fn markdown_body_sm(app: &PhoenixApp, text: &str) -> AnyElement {
    markdown_lines(app, text, true, None, None, Some(18.))
}

fn markdown_sized(
    app: &PhoenixApp,
    text: &str,
    reduced: bool,
    ctx: Option<(&Entity<PhoenixApp>, Id)>,
    hl: Option<&crate::search_highlight::Highlighter>,
) -> AnyElement {
    markdown_lines(app, text, reduced, ctx, hl, None)
}

fn markdown_lines(
    app: &PhoenixApp,
    text: &str,
    reduced: bool,
    ctx: Option<(&Entity<PhoenixApp>, Id)>,
    hl: Option<&crate::search_highlight::Highlighter>,
    line: Option<f32>,
) -> AnyElement {
    let k = if reduced { 0.875 } else { 1. };
    let (parsed, mut blocks, _, _, _) = richtext::build(text, &Names(app), app.me.id, &|_| true);
    if let Some(hl) = hl {
        richtext::apply_highlights(&parsed, &mut blocks, hl);
    }
    let mut col = div()
        .flex()
        .flex_col()
        .min_w_0()
        .text_size(fz(16. * k))
        .line_height(fz(line.unwrap_or(22. * k)))
        .text_color(c(Palette::TEXT_NORMAL));
    let n = blocks.len();
    for (bi, b) in blocks.into_iter().enumerate() {
        col = col.child(match b {
            RBlock::Code { code, .. } => div()
                .my(z(4.))
                .p(z(8.))
                .rounded(z(4.))
                .bg(c(Palette::CODE_BG))
                .border_1()
                .border_color(c(Palette::CODE_BORDER))
                .font_family(crate::theme::FONT_MONO())
                .text_size(fz(14.))
                .child(code)
                .into_any_element(),
            RBlock::Quote(t) => div()
                .flex()
                .gap(z(8.))
                .child(div().w(z(4.)).rounded(z(4.)).bg(c(Palette::INTERACTIVE_MUTED)))
                .child(div().flex_1().min_w_0().child(text_el(ctx, bi, t, k)))
                .into_any_element(),
            RBlock::Heading(l, t) => {
                let size = heading_px(l);
                div()
                    .when(bi > 0, |d| d.mt(z(16.)))
                    .when(bi + 1 < n, |d| d.mb(z(8.)))
                    .text_size(fz(size))
                    .line_height(gpui::relative(1.375))
                    .child(text_el(ctx, bi, t, size / 16.))
                    .into_any_element()
            }
            RBlock::Subtext(t) => {
                let size = if reduced { 12. } else { 14. };
                div()
                    .text_size(fz(size))
                    .line_height(fz(size * 1.375))
                    .text_color(crate::theme::c(crate::theme::tok(crate::theme::generated::idx::TEXT_SUBTLE)))
                    .child(text_el(ctx, bi, t, size / 16.))
                    .into_any_element()
            }
            RBlock::ListItem { ordered, depth, text } => div()
                .flex()
                .pl(z(16. * (depth as f32 + 1.)))
                .gap(z(4.))
                .child(match ordered {
                    Some(n) => format!("{n}."),
                    None => "•".into(),
                })
                .child(div().flex_1().min_w_0().child(text_el(ctx, bi, text, k)))
                .into_any_element(),
            RBlock::Text(t) => text_el(ctx, bi, t, k),
        });
    }
    col.into_any_element()
}

fn text_el(ctx: Option<(&Entity<PhoenixApp>, Id)>, bi: usize, t: richtext::RichText, k: f32) -> AnyElement {
    match ctx {
        Some((e, msg)) if !t.emoji.is_empty() || t.has_mention() => crate::ui::chat::message_ext::rich_with_emoji_scaled(e, msg, bi, &t, k),
        None if !t.emoji.is_empty() => crate::ui::emoji_text::rich_static(&t, 16. * k, 22. * k),
        _ => div().child(StyledText::new(t.text).with_runs(t.runs)).into_any_element(),
    }
}

impl ComponentsHost for PhoenixApp {
    fn with_components(msg: Id, f: &mut phoenix_chat_ui::components_view::ComponentsFn<'_>) -> Option<AnyElement> {
        let parts = store::get(msg)?;
        f(parts.app, parts.flags, &parts.components)
    }

    fn component_guild(&self, channel: Id) -> Option<Id> {
        self.channels.get(&channel).and_then(|c| c.guild)
    }

    fn component_markdown(&self, text: &str, reduced: bool, entity: &Entity<Self>, msg: Id) -> AnyElement {
        markdown_sized(self, text, reduced, Some((entity, msg)), None)
    }

    fn component_pending(&self, msg: Id, custom_id: &str) -> bool {
        self.parity.pending.contains(&(msg, custom_id.to_string()))
    }

    fn select_open(&self, key: &(Id, String)) -> bool {
        self.parity.open_select.as_ref() == Some(key)
    }

    fn select_values(&self, key: &(Id, String)) -> Option<Vec<String>> {
        self.parity.select_values.get(key).cloned()
    }

    fn select_auto_options(&self, kind: api::SelectKind, guild: Option<Id>) -> Vec<api::SelectOption> {
            let app = self;
        use api::SelectKind as K;
        let opt = |label: String, value: u64| api::SelectOption { label, value: value.to_string(), ..Default::default() };
        let mut out = Vec::new();
        if matches!(kind, K::User | K::Mentionable) {
            let members: Vec<Id> = match guild {
                Some(g) => app.members.get(&g).map(|m| m.iter().map(|m| m.user).collect()).unwrap_or_default(),
                None => app.users.keys().copied().collect(),
            };
            out.extend(members.iter().filter_map(|u| app.users.get(u)).map(|u| opt(u.display_name.to_string(), u.id.0)));
        }
        if matches!(kind, K::Role | K::Mentionable)
            && let Some(g) = guild
        {
            out.extend(app.roles.get(&g).into_iter().flatten().map(|r| opt(format!("@{}", r.name), r.id.0)));
        }
        if kind == K::Channel
            && let Some(g) = guild
        {
            out.extend(
                app.guild_channels
                    .get(&g)
                    .into_iter()
                    .flatten()
                    .filter_map(|c| app.channels.get(c))
                    .filter(|c| c.kind != phoenix_model::ChannelKind::Category)
                    .map(|c| opt(format!("#{}", c.name), c.id.0)),
            );
        }
        out.truncate(25);
        out
    }

    fn mosaic_grid(items: &[&crate::model::Attachment], max_w: f32, cx: &App) -> gpui::Div {
        crate::ui::chat::mosaic::grid(items, max_w, cx)
    }

    fn chat_attachment(a: &crate::model::Attachment, cx: &App) -> AnyElement {
        crate::ui::chat::attachment(a, cx)
    }

    fn send_component(&mut self, k: &CompCtx<Self>, custom_id: String, kind: u8, values: Option<Vec<String>>, cx: &mut gpui::Context<Self>) {
        self.parity.pending.insert((k.message, custom_id.clone()));
        self.parity.last_target = Some((k.guild, k.channel));
        let key = (k.message, custom_id.clone());
        let req = ParityRequest::Component {
            guild: k.guild,
            channel: k.channel,
            message: k.message,
            app: k.app,
            flags: k.flags,
            custom_id,
            kind,
            values,
        };
        let (ch, msg) = (k.channel, k.message);
        self.refresh_message(ch, msg);
        self.parity_request(req, cx, move |a, res, cx| {
            a.parity.pending.remove(&key);
            a.refresh_message(ch, msg);
            if let Err(e) = res {
                a.parity_toast(crate::t!("interaction.failed", e = e.0).to_string(), cx);
            }
        });
    }

    fn toggle_select(&mut self, k: &CompCtx<Self>, key: (Id, String), kind: u8, max: u32, cx: &mut gpui::Context<Self>) {
        let was_open = self.parity.open_select.as_ref() == Some(&key);
        self.parity.open_select = if was_open { None } else { Some(key.clone()) };
        if was_open
            && max > 1
            && let Some(v) = self.parity.select_values.get(&key).cloned()
        {
            self.send_component(k, key.1.clone(), kind, Some(v), cx);
        }
        self.refresh_message(k.channel, k.message);
        cx.notify();
    }

    fn pick_option(&mut self, k: &CompCtx<Self>, key: (Id, String), kind: u8, value: String, max: u32, cx: &mut gpui::Context<Self>) {
        if max <= 1 {
            self.parity.select_values.insert(key.clone(), vec![value.clone()]);
            self.parity.open_select = None;
            self.send_component(k, key.1, kind, Some(vec![value]), cx);
        } else {
            let v = self.parity.select_values.entry(key).or_default();
            if let Some(p) = v.iter().position(|x| *x == value) {
                v.remove(p);
            } else if (v.len() as u32) < max {
                v.push(value);
            }
        }
        self.refresh_message(k.channel, k.message);
        cx.notify();
    }

    fn poll_of(msg: Id) -> Option<PollView> {
        store::get(msg)?.poll.clone()
    }

    fn poll_results_shown(&self, msg: Id) -> bool {
        self.parity.poll_show_results.contains(&msg)
    }

    fn poll_choice(&self, msg: Id) -> HashSet<u32> {
        self.parity.poll_choice.get(&msg).cloned().unwrap_or_default()
    }

    fn poll_markdown(&self, src: &str, base: gpui::Hsla, weight: FontWeight, font_px: f32, custom: bool) -> AnyElement {
        crate::ui::emoji_text::inline_markdown(self, src, base, weight, font_px, custom)
    }

    fn poll_show_results(&mut self, channel: Id, msg: Id, on: bool, cx: &mut gpui::Context<Self>) {
        if on {
            self.parity.poll_show_results.insert(msg);
        } else {
            self.parity.poll_show_results.remove(&msg);
        }
        self.refresh_message(channel, msg);
        cx.notify();
    }

    fn tick_poll_answer(&mut self, msg: Id, answer: u32, multi: bool, cx: &mut gpui::Context<Self>) {
        let set = self.parity.poll_choice.entry(msg).or_default();
        if multi {
            if !set.remove(&answer) {
                set.insert(answer);
            }
        } else {
            *set = HashSet::from([answer]);
        }
        if let Some(ch) = self.sel.channel {
            self.refresh_message(ch, msg);
        }
        cx.notify();
    }

    fn vote_poll(&mut self, channel: Id, msg: Id, answers: Vec<u32>, cx: &mut gpui::Context<Self>) {
        let before = store::get(msg).and_then(|p| p.poll.clone());
        store::update_poll(msg, |p| apply_own_vote(p, &answers));
        self.parity.poll_choice.remove(&msg);
        self.refresh_message(channel, msg);
        self.parity_request(ParityRequest::VotePoll { channel, message: msg, answers }, cx, move |a, res, cx| {
            if let Err(e) = res {
                if let Some(old) = before {
                    store::update_poll(msg, |p| *p = old);
                }
                a.refresh_message(channel, msg);
                a.parity_toast(crate::t!("poll.vote_failed", e = e.0).to_string(), cx);
            }
        });
        cx.notify();
    }
}

pub enum Field {
    Line(Entity<InputState>),
    Area(Entity<TextareaState>),
}

impl Field {
    pub fn value(&self, cx: &App) -> String {
        match self {
            Field::Line(i) => i.read(cx).value().to_string(),
            Field::Area(i) => i.read(cx).value().to_string(),
        }
    }
}

fn build_modal(spec: ModalSpec, window: &mut Window, cx: &mut gpui::Context<PhoenixApp>) -> ModalView {
    let inputs = spec
        .inputs
        .iter()
        .map(|f| {
            let ph = f.placeholder.clone().unwrap_or_default();
            let val = f.value.clone().unwrap_or_default();
            if f.style == 2 {
                Field::Area(cx.new(|cx| TextareaState::new(window, cx).auto_grow(3, 8).placeholder(ph).default_value(val)))
            } else {
                Field::Line(cx.new(|cx| InputState::new(window, cx).placeholder(ph).default_value(val)))
            }
        })
        .collect::<Vec<_>>();
    if let Some(Field::Line(i)) = inputs.first() {
        i.update(cx, |s, cx| s.focus(window, cx));
    }
    ModalView { spec, inputs, sending: false, error: None }
}

impl PhoenixApp {
    fn submit_modal(&mut self, cx: &mut gpui::Context<Self>) {
        let Some(m) = self.parity.modal.as_mut() else { return };
        let mut fields = Vec::new();
        for (spec, f) in m.spec.inputs.iter().zip(&m.inputs) {
            let v = f.value(cx);
            if spec.required && v.trim().is_empty() {
                m.error = Some(crate::t!("form.required", label = spec.label));
                cx.notify();
                return;
            }
            if let Some(min) = spec.min
                && !v.is_empty()
                && (v.chars().count() as u32) < min
            {
                m.error = Some(crate::t!("form.min_chars", label = spec.label, min = min));
                cx.notify();
                return;
            }
            fields.push((spec.custom_id.clone(), v));
        }
        let target = m.spec.channel.map(|c| (m.spec.guild, c)).or(self.parity.last_target);
        let Some((guild, channel)) = target else {
            m.error = Some(crate::t!("form.no_channel"));
            cx.notify();
            return;
        };
        let guild = guild.or_else(|| self.channels.get(&channel).and_then(|c| c.guild));
        m.sending = true;
        m.error = None;
        let req = ParityRequest::ModalSubmit {
            guild,
            channel,
            app: m.spec.app,
            modal: m.spec.id,
            custom_id: m.spec.custom_id.clone(),
            fields,
        };
        self.parity_request(req, cx, |a, res, _| match res {
            Ok(_) => a.parity.modal = None,
            Err(e) => {
                if let Some(m) = a.parity.modal.as_mut() {
                    m.sending = false;
                    m.error = Some(e.0.into());
                }
            }
        });
        cx.notify();
    }
}

fn modal_el(app: &PhoenixApp, cx: &mut gpui::Context<PhoenixApp>) -> Option<AnyElement> {
    let m = app.parity.modal.as_ref()?;
    let close: crate::ui::modal::Action = {
        let e = cx.entity();
        std::rc::Rc::new(move |_, cx| {
            e.update(cx, |a, cx| {
                a.parity.modal = None;
                cx.notify();
            })
        })
    };
    let mut body = div().px(px(16.)).pb(px(16.)).flex().flex_col().gap(px(16.));
    for (spec, f) in m.spec.inputs.iter().zip(&m.inputs) {
        let field = match f {
            Field::Line(i) => Input::new(i).appearance(false).bordered(false).into_any_element(),
            Field::Area(i) => Textarea::new(i).appearance(false).bordered(false).into_any_element(),
        };
        body = body.child(
            div()
                .flex()
                .flex_col()
                .gap(px(8.))
                .child(
                    div()
                        .flex()
                        .gap(px(4.))
                        .text_size(px(12.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(c(Palette::TEXT_MUTED))
                        .child(SharedString::from(spec.label.to_uppercase()))
                        .when(spec.required, |d| d.child(div().text_color(c(Palette::RED)).child("*"))),
                )
                .when_some(spec.description.clone(), |d, ds| {
                    d.child(div().text_size(px(14.)).text_color(c(Palette::TEXT_MUTED)).child(ds))
                })
                .child(
                    div()
                        .min_h(px(if spec.style == 2 { 80. } else { 40. }))
                        .px(px(10.))
                        .py(px(8.))
                        .rounded(px(8.))
                        .bg(c(Palette::INPUT_BG))
                        .border_1()
                        .border_color(c(Palette::BG_TERTIARY))
                        .text_size(px(16.))
                        .child(field),
                ),
        );
    }
    if let Some(err) = &m.error {
        body = body.child(div().text_size(px(14.)).text_color(c(Palette::TEXT_CRITICAL)).child(err.clone()));
    }
    let e = cx.entity();
    let close2 = close.clone();
    let card = div()
        .w(px(440.))
        .max_h(px(720.))
        .rounded(px(8.))
        .overflow_hidden()
        .bg(c(Palette::BG_PRIMARY))
        .shadow_lg()
        .flex()
        .flex_col()
        .child(
            div()
                .p(px(16.))
                .flex()
                .flex_col()
                .gap(px(4.))
                .when_some(m.spec.app_name.clone(), |d, n| {
                    d.child(div().text_size(px(12.)).text_color(c(Palette::TEXT_MUTED)).child(n))
                })
                .child(
                    div()
                        .text_size(px(20.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(c(Palette::TEXT_HEADER))
                        .child(SharedString::from(m.spec.title.clone())),
                ),
        )
        .child(div().id("modal-body").flex_1().min_h_0().overflow_y_scroll().child(body))
        .child(
            div()
                .p(px(16.))
                .rounded_b(px(8.))
                .bg(c(Palette::BG_SECONDARY))
                .flex()
                .justify_end()
                .items_center()
                .gap(px(16.))
                .child(
                    div()
                        .id("modal-cancel")
                        .cursor_pointer()
                        .text_size(px(14.))
                        .text_color(c(Palette::TEXT_NORMAL))
                        .hover(|s| s.underline())
                        .on_click(move |_, w, cx| close2(w, cx))
                        .child(crate::t!("common.cancel")),
                )
                .child(
                    pill_button("modal-submit", if m.sending { crate::t!("form.submitting") } else { crate::t!("form.submit") }, true, !m.sending)
                        .on_click(move |_, _, cx: &mut App| e.update(cx, |a, cx| a.submit_modal(cx))),
                ),
        );
    Some(crate::ui::modal::frame("interaction-modal", close, card))
}

pub fn overlays(app: &mut PhoenixApp, window: &mut Window, cx: &mut gpui::Context<PhoenixApp>) -> Vec<AnyElement> {
    if let Some(spec) = app.parity.pending_modal.take() {
        app.parity.modal = Some(build_modal(spec, window, cx));
    }
    crate::ui::forum::prepare(app, window, cx);
    crate::ui::inbox::prepare(app, window, cx);
    let mut out = Vec::new();
    out.extend(crate::ui::inbox::popouts(app, cx));
    out.extend(crate::ui::inbox::dialogs(app, cx));
    out.extend(modal_el(app, cx));
    out.extend(app.parity.toast.clone().map(phoenix_ui_kit::toast::toast));
    out
}
