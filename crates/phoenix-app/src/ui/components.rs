use std::collections::HashSet;

use gpui::{AnyElement, App, Entity, FontWeight, Window};

use phoenix_api::models as api;
pub use phoenix_chat_ui::message_components::*;
pub use phoenix_ui_kit::message_controls::*;
use phoenix_backend::types::poll::apply_own_vote;
pub use phoenix_chat_ui::poll_view::render_poll;
pub use phoenix_chat_ui::rich_text_view::{markdown, markdown_body_sm, markdown_highlighted, markdown_in, markdown_md};
pub use phoenix_chat_ui::components_view::{CompCtx, ComponentsHost, render, render_static};
pub use phoenix_chat_ui::interaction_modal::{Field, ModalView, build_modal, collect_fields, modal_el};

use crate::{
    app::PhoenixApp,
    commands::{
        ParityRequest,
        store::{self, PollView},
    },
    markdown::MentionResolver,
    model::Id,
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

impl phoenix_chat_ui::rich_text_view::RichTextHost for PhoenixApp {
    fn mention_resolver(&self) -> impl MentionResolver + '_ {
        self.resolver()
    }
    fn names(&self) -> impl MentionResolver + '_ {
        Names(self)
    }
    fn me_id(&self) -> Id {
        self.me.id
    }
    fn status_revealed(&self, channel: Id, spoiler: usize) -> bool {
        self.view.revealed.contains(&(channel, spoiler))
    }
    fn reveal_status(&mut self, channel: Id, spoiler: usize, cx: &mut gpui::Context<Self>) {
        self.view.revealed.insert((channel, spoiler));
        cx.notify();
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
        phoenix_chat_ui::rich_text_view::markdown_sized(self, text, reduced, Some((entity, msg)), None)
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

    fn interaction_modal(&self) -> Option<&ModalView> {
        self.parity.modal.as_ref()
    }

    fn close_interaction_modal(&mut self) {
        self.parity.modal = None;
    }

    fn submit_interaction_modal(&mut self, cx: &mut gpui::Context<Self>) {
        self.submit_modal(cx);
    }
}

impl PhoenixApp {
    fn submit_modal(&mut self, cx: &mut gpui::Context<Self>) {
        let Some(m) = self.parity.modal.as_mut() else { return };
        let Some(fields) = collect_fields(m, cx) else {
            cx.notify();
            return;
        };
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
