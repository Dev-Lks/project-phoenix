use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

use gpui::{
    AnyElement, Context, FontWeight, IntoElement, ParentElement, SharedString, Styled, div, prelude::*, svg,
};
use serde_json::{Value, json};

use crate::{
    app::PhoenixApp,
    model::Id,
    theme::{Palette, c, ca, generated::{global, idx}, tok, z},
    ui::controls::{BtnKind, button},
    ui::home::data::{NavReply, NavRequest},
};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OnboardingOption {
    pub id: String,
    pub title: String,
    pub description: String,
    pub emoji: String,
    pub channel_ids: Vec<String>,
    pub role_ids: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OnboardingPrompt {
    pub id: String,
    pub title: String,
    pub single_select: bool,
    pub required: bool,
    pub dropdown: bool,
    pub options: Vec<OnboardingOption>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OnboardingConnection {
    pub provider: bool,
    pub application_id: String,
    pub provider_id: String,
    pub description: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OnboardingData {
    pub guild_id: String,
    pub enabled: bool,
    pub default_channel_ids: Vec<String>,
    pub prompts: Vec<OnboardingPrompt>,
    pub connections: Vec<OnboardingConnection>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MemberVerification {
    pub version: String,
    pub description: String,
    pub rules: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VerificationGate {
    None,
    Email,
    Wait5Min,
    Wait10Min,
    Phone,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActiveScreen {
    Onboarding(Id),
    Rules(Id),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Step {
    #[default]
    Cover,
    Connections,
    Prompt(usize),
    Rules,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NextLabel {
    Skip,
    Next,
    Finish,
}

pub const COVER_DELAY: std::time::Duration = std::time::Duration::from_secs(3);
const DROPDOWN_REOPEN_GUARD: std::time::Duration = std::time::Duration::from_millis(250);
const DROPDOWN_MAX_H: f32 = 320.;

pub fn first_step(prompts: usize, connections: bool) -> Option<Step> {
    if connections {
        return Some(Step::Connections);
    }
    (prompts > 0).then_some(Step::Prompt(0))
}

pub fn next_step(step: Step, prompts: usize, has_rules: bool, connections: bool) -> Option<Step> {
    match step {
        Step::Cover => first_step(prompts, connections),
        Step::Connections if prompts > 0 => Some(Step::Prompt(0)),
        Step::Connections if has_rules => Some(Step::Rules),
        Step::Prompt(i) if i + 1 < prompts => Some(Step::Prompt(i + 1)),
        Step::Prompt(_) if has_rules => Some(Step::Rules),
        _ => None,
    }
}

pub fn prev_step(step: Step, prompts: usize, connections: bool) -> Option<Step> {
    match step {
        Step::Prompt(0) if connections => Some(Step::Connections),
        Step::Prompt(i) if i > 0 => Some(Step::Prompt(i - 1)),
        Step::Rules if prompts > 0 => Some(Step::Prompt(prompts - 1)),
        Step::Rules if connections => Some(Step::Connections),
        _ => None,
    }
}

pub fn parse_connections(v: &Value) -> Vec<OnboardingConnection> {
    let s = |c: &Value, k: &str| c.get(k).and_then(Value::as_str).unwrap_or_default().to_owned();
    ["connections", "additional_connections"]
        .iter()
        .filter_map(|k| v.get(*k).and_then(Value::as_array))
        .flatten()
        .filter_map(|c| {
            let provider = match c.get("connection_type").and_then(Value::as_u64) {
                Some(0) => false,
                Some(1) => true,
                _ => return None,
            };
            Some(OnboardingConnection { provider, application_id: s(c, "application_id"), provider_id: s(c, "provider_id"), description: s(c, "description") })
        })
        .collect()
}

pub fn connection_description(c: &OnboardingConnection) -> SharedString {
    if !c.description.is_empty() {
        return c.description.clone().into();
    }
    match (c.provider, c.provider_id.as_str()) {
        (true, "twitch") => crate::t!("join_flow.conn_twitch"),
        (true, "youtube") => crate::t!("join_flow.conn_youtube"),
        _ => SharedString::default(),
    }
}

pub fn provider_connected(c: &OnboardingConnection, accounts: &[crate::ui::settings::connections::LinkedAccount]) -> bool {
    c.provider && !c.provider_id.is_empty() && accounts.iter().any(|a| a.kind == c.provider_id)
}

pub fn connections_label(any_connected: bool, last: bool) -> NextLabel {
    if last {
        NextLabel::Finish
    } else if any_connected {
        NextLabel::Next
    } else {
        NextLabel::Skip
    }
}

pub fn next_label(last: bool, none_selected: bool) -> NextLabel {
    if last {
        NextLabel::Finish
    } else if none_selected {
        NextLabel::Skip
    } else {
        NextLabel::Next
    }
}

pub fn toggle_option(set: &mut HashSet<String>, option: &str, single: bool) {
    if set.remove(option) {
        return;
    }
    if single {
        set.clear();
    }
    set.insert(option.to_string());
}

pub fn rules_read(offset: f32, max: f32, last_row: f32) -> bool {
    max <= 0. || -offset + last_row >= max
}

#[derive(Default)]
struct JoinFlowState {
    lurking: HashSet<Id>,
    lurking_pending: HashSet<Id>,
    nsfw_accepted_channels: HashSet<Id>,
    nsfw_accepted_guilds: HashSet<Id>,
    verification_levels: HashMap<Id, u8>,
    active_screen: Option<ActiveScreen>,
    onboarding: HashMap<Id, OnboardingData>,
    step: Step,
    cover_shown: Option<std::time::Instant>,
    onboarding_selected: HashMap<String, HashSet<String>>,
    verification: HashMap<Id, MemberVerification>,
    rules_read: bool,
    error: Option<SharedString>,
    busy: bool,
    preview: bool,
    member_counts: HashMap<Id, HashMap<String, u64>>,
    count_shown: Option<(String, std::time::Instant)>,
    dropdown_open: bool,
    dropdown_closed: Option<std::time::Instant>,
    applications: HashMap<String, (String, Option<String>)>,
}

thread_local! {
    static STATE: RefCell<JoinFlowState> = RefCell::new(JoinFlowState::default());
}

pub fn mark_lurking(guild: Id) {
    STATE.with(|s| {
        s.borrow_mut().lurking.insert(guild);
    });
}

pub fn clear_lurking(guild: Id) {
    STATE.with(|s| {
        let mut state = s.borrow_mut();
        state.lurking.remove(&guild);
        state.lurking_pending.remove(&guild);
    });
}

pub fn is_lurking(guild: Id) -> bool {
    STATE.with(|s| s.borrow().lurking.contains(&guild))
}

pub fn set_verification_level(guild: Id, level: u8) {
    STATE.with(|s| {
        s.borrow_mut().verification_levels.insert(guild, level);
    });
}

pub fn verification_gate(level: u8) -> VerificationGate {
    match level {
        1 => VerificationGate::Email,
        2 => VerificationGate::Wait5Min,
        3 => VerificationGate::Wait10Min,
        4 => VerificationGate::Phone,
        _ => VerificationGate::None,
    }
}

pub fn is_nsfw_accepted(channel: Id, guild: Option<Id>) -> bool {
    STATE.with(|s| {
        let st = s.borrow();
        st.nsfw_accepted_channels.contains(&channel)
            || guild.is_some_and(|g| st.nsfw_accepted_guilds.contains(&g))
    })
}

pub fn accept_nsfw_channel(channel: Id) {
    STATE.with(|s| {
        s.borrow_mut().nsfw_accepted_channels.insert(channel);
    });
}

pub fn accept_nsfw_guild(guild: Id) {
    STATE.with(|s| {
        s.borrow_mut().nsfw_accepted_guilds.insert(guild);
    });
}

pub fn parse_onboarding(v: &Value) -> OnboardingData {
    let guild_id = v.get("guild_id").and_then(Value::as_str).unwrap_or_default().to_owned();
    let enabled = v.get("enabled").and_then(Value::as_bool).unwrap_or(false);
    let default_channel_ids = v
        .get("default_channel_ids")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_str).map(str::to_owned).collect())
        .unwrap_or_default();
    let prompts = v
        .get("prompts")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .map(|p| OnboardingPrompt {
                    id: p.get("id").and_then(Value::as_str).unwrap_or_default().to_owned(),
                    title: p.get("title").and_then(Value::as_str).unwrap_or_default().to_owned(),
                    single_select: p.get("single_select").and_then(Value::as_bool).unwrap_or(false),
                    required: p.get("required").and_then(Value::as_bool).unwrap_or(false),
                    dropdown: p.get("type").and_then(Value::as_u64) == Some(1),
                    options: p
                        .get("options")
                        .and_then(Value::as_array)
                        .map(|opts| {
                            opts.iter()
                                .map(|o| OnboardingOption {
                                    id: o.get("id").and_then(Value::as_str).unwrap_or_default().to_owned(),
                                    title: o.get("title").and_then(Value::as_str).unwrap_or_default().to_owned(),
                                    description: o
                                        .get("description")
                                        .and_then(Value::as_str)
                                        .unwrap_or_default()
                                        .to_owned(),
                                    emoji: o.get("emoji").map(emoji_token).unwrap_or_default(),
                                    channel_ids: o
                                        .get("channel_ids")
                                        .and_then(Value::as_array)
                                        .map(|a| a.iter().filter_map(Value::as_str).map(str::to_owned).collect())
                                        .unwrap_or_default(),
                                    role_ids: o
                                        .get("role_ids")
                                        .and_then(Value::as_array)
                                        .map(|a| a.iter().filter_map(Value::as_str).map(str::to_owned).collect())
                                        .unwrap_or_default(),
                                })
                                .collect()
                        })
                        .unwrap_or_default(),
                })
                .collect()
        })
        .unwrap_or_default();
    OnboardingData { guild_id, enabled, default_channel_ids, prompts, connections: parse_connections(v) }
}

pub fn emoji_token(e: &Value) -> String {
    let name = e.get("name").and_then(Value::as_str).unwrap_or_default();
    match e.get("id").and_then(Value::as_str).filter(|i| !i.is_empty()) {
        Some(id) => {
            let a = if e.get("animated").and_then(Value::as_bool).unwrap_or(false) { "a" } else { "" };
            format!("<{a}:{}:{id}>", if name.is_empty() { "_" } else { name })
        }
        None => name.to_owned(),
    }
}

pub fn option_member_count(role_ids: &[String], counts: &HashMap<String, u64>) -> u64 {
    if role_ids.is_empty() {
        return 0;
    }
    let mut max = 0;
    for r in role_ids {
        match counts.get(r) {
            Some(n) => max = max.max(*n),
            None => return 0,
        }
    }
    max
}

pub fn parse_role_member_counts(v: &Value) -> HashMap<String, u64> {
    v.as_object()
        .map(|o| o.iter().filter_map(|(k, n)| Some((k.clone(), n.as_u64()?))).collect())
        .unwrap_or_default()
}

pub const HL_START: char = '\u{1}';
pub const HL_END: char = '\u{2}';

fn hl(s: &str) -> String {
    format!("{HL_START}{s}{HL_END}")
}

fn list_text(prefix: &str, items: &[String], extra_kind: &str) -> String {
    let n = items.len();
    let k = |suffix: &str| format!("join_flow.help_{prefix}_{suffix}");
    match n {
        0 => String::new(),
        1 => crate::i18n::t(&k("1"), &[("a", &hl(&items[0]))]).to_string(),
        2 => crate::i18n::t(&k("2"), &[("a", &hl(&items[0])), ("b", &hl(&items[1]))]).to_string(),
        _ => {
            let extra = n - 2;
            let form = if extra == 1 { "one" } else { "other" };
            let extra = crate::i18n::t(&format!("join_flow.help_extra_{extra_kind}_{form}"), &[("n", &extra.to_string())]).to_string();
            crate::i18n::t(&k("n"), &[("a", &hl(&items[0])), ("b", &hl(&items[1])), ("extra", &extra)]).to_string()
        }
    }
}

pub fn help_text(single: bool, roles: &[String], channels: &[String]) -> String {
    let roles: Vec<String> = roles.iter().map(|r| format!("@{r}")).collect();
    if channels.is_empty() && !roles.is_empty() {
        return list_text("roles", &roles, "role");
    }
    if !channels.is_empty() {
        let main = list_text("channels", channels, "channel");
        let extra = list_text("also_roles", &roles, "role");
        return if extra.is_empty() { main } else { format!("{main} {extra}") };
    }
    if single { String::new() } else { crate::t!("join_flow.help_choose_all").to_string() }
}

pub fn help_segments(s: &str) -> Vec<(String, bool)> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut on = false;
    for ch in s.chars() {
        if ch == HL_START || ch == HL_END {
            if !cur.is_empty() {
                out.push((std::mem::take(&mut cur), on));
            }
            on = ch == HL_START;
        } else {
            cur.push(ch);
        }
    }
    if !cur.is_empty() {
        out.push((cur, on));
    }
    out
}

pub fn onboarding_response_body(option_ids: &[String], prompt_ids: &[String], now_secs: u64) -> Value {
    let mut responses_seen = serde_json::Map::new();
    for id in option_ids {
        responses_seen.insert(id.clone(), json!(now_secs));
    }
    let mut prompts_seen = serde_json::Map::new();
    for id in prompt_ids {
        prompts_seen.insert(id.clone(), json!(now_secs));
    }
    json!({
        "onboarding_responses": option_ids,
        "onboarding_prompts_seen": prompts_seen,
        "onboarding_responses_seen": responses_seen,
    })
}

pub fn parse_member_verification(v: &Value) -> MemberVerification {
    let version = v.get("version").and_then(Value::as_str).unwrap_or_default().to_owned();
    let description = v.get("description").and_then(Value::as_str).unwrap_or_default().to_owned();
    let rules = v
        .get("form_fields")
        .and_then(Value::as_array)
        .and_then(|fields| {
            fields.iter().find(|f| f.get("field_type").and_then(Value::as_str) == Some("TERMS"))
        })
        .and_then(|terms| terms.get("values").and_then(Value::as_array))
        .map(|arr| arr.iter().filter_map(Value::as_str).map(str::to_owned).collect())
        .unwrap_or_default();
    MemberVerification { version, description, rules }
}

pub fn member_verification_submit_body(version: &str, rules: &[String]) -> Value {
    json!({
        "version": version,
        "form_fields": [
            {
                "field_type": "TERMS",
                "label": "Read and agree to the server rules",
                "required": true,
                "values": rules,
                "response": true,
            }
        ]
    })
}

pub fn open_onboarding_preview(guild: Id, data: OnboardingData, cx: &mut Context<PhoenixApp>) {
    STATE.with(|s| {
        let mut st = s.borrow_mut();
        st.active_screen = Some(ActiveScreen::Onboarding(guild));
        st.step = Step::Cover;
        st.cover_shown = None;
        st.rules_read = false;
        st.onboarding_selected.clear();
        st.error = None;
        st.busy = false;
        st.preview = true;
        st.count_shown = None;
        st.dropdown_open = false;
        st.onboarding.insert(guild, data);
    });
    cx.notify();
}

pub fn preview_jump(step: Step, rules: Option<(Id, MemberVerification)>) {
    STATE.with(|s| {
        let mut st = s.borrow_mut();
        st.step = step;
        if let Some((g, v)) = rules {
            st.verification.insert(g, v);
        }
    });
}

pub fn preview_select(prompt: &str, option: &str, counts: Option<(Id, HashMap<String, u64>)>, dropdown_open: bool) {
    STATE.with(|s| {
        let mut st = s.borrow_mut();
        st.onboarding_selected.entry(prompt.to_owned()).or_default().insert(option.to_owned());
        st.count_shown = Some((option.to_owned(), std::time::Instant::now()));
        st.dropdown_open = dropdown_open;
        if let Some((g, c)) = counts {
            st.member_counts.insert(g, c);
        }
    });
}

pub fn is_preview() -> bool {
    STATE.with(|s| s.borrow().preview)
}

pub fn open_onboarding(app: &mut PhoenixApp, guild: Id, cx: &mut Context<PhoenixApp>) {
    STATE.with(|s| {
        let mut st = s.borrow_mut();
        st.active_screen = Some(ActiveScreen::Onboarding(guild));
        st.step = Step::Cover;
        st.cover_shown = None;
        st.rules_read = false;
        st.onboarding_selected.clear();
        st.error = None;
        st.preview = false;
        st.count_shown = None;
        st.dropdown_open = false;
    });
    fetch_verification(app, guild, cx);
    app.nav_request(NavRequest::FetchRoleMemberCounts(guild), cx, move |_, res, cx| {
        if let Ok(NavReply::Json(v)) = res {
            STATE.with(|s| s.borrow_mut().member_counts.insert(guild, parse_role_member_counts(&v)));
            cx.notify();
        }
    });
    crate::ui::settings::connections::fetch(app, cx);
    app.nav_request(NavRequest::FetchOnboarding(guild), cx, move |a, res, cx| {
        STATE.with(|s| {
            let mut st = s.borrow_mut();
            match res {
                Ok(NavReply::Json(v)) => {
                    st.onboarding.insert(guild, parse_onboarding(&v));
                }
                Ok(_) => {}
                Err(e) => st.error = Some(e.0.into()),
            }
        });
        fetch_applications(a, guild, cx);
        cx.notify();
    });
    cx.notify();
}

pub fn open_rules(app: &mut PhoenixApp, guild: Id, cx: &mut Context<PhoenixApp>) {
    STATE.with(|s| {
        let mut st = s.borrow_mut();
        st.active_screen = Some(ActiveScreen::Rules(guild));
        st.step = Step::Rules;
        st.rules_read = false;
        st.error = None;
    });
    fetch_verification(app, guild, cx);
    cx.notify();
}

fn fetch_verification(app: &mut PhoenixApp, guild: Id, cx: &mut Context<PhoenixApp>) {
    app.nav_request(NavRequest::FetchMemberVerification(guild), cx, move |_, res, cx| {
        STATE.with(|s| {
            let mut st = s.borrow_mut();
            match res {
                Ok(NavReply::Json(v)) => {
                    st.verification.insert(guild, parse_member_verification(&v));
                }
                Ok(_) => {}
                Err(e) if st.step == Step::Rules => st.error = Some(e.0.into()),
                Err(_) => {}
            }
        });
        cx.notify();
    });
}

pub fn close_screen(cx: &mut Context<PhoenixApp>) {
    STATE.with(|s| {
        let mut st = s.borrow_mut();
        st.active_screen = None;
        st.busy = false;
        st.error = None;
        st.preview = false;
    });
    cx.notify();
}

pub fn finish_lurking(app: &mut PhoenixApp, guild: Id, join: bool, cx: &mut Context<PhoenixApp>) {
    if !is_lurking(guild) || !STATE.with(|s| s.borrow_mut().lurking_pending.insert(guild)) {
        return;
    }
    let request = if join { NavRequest::JoinGuild(guild) } else { NavRequest::LeaveGuild { guild, lurking: true } };
    app.nav_request(request, cx, move |app, result, cx| {
        STATE.with(|s| s.borrow_mut().lurking_pending.remove(&guild));
        match result {
            Ok(_) => {
                if !join && app.guilds.iter().any(|g| g.id == guild) {
                    app.handle_event(crate::backend::AppEvent::GuildDelete(guild), cx);
                } else {
                    clear_lurking(guild);
                }
            }
            Err(error) if is_lurking(guild) => {
                app.parity_toast(crate::t!("join_flow.preview_action_failed", error = error.0), cx);
            }
            Err(_) => {}
        }
    });
    cx.notify();
}

pub fn lurker_banner(app: &PhoenixApp, cx: &mut Context<PhoenixApp>) -> Option<AnyElement> {
    if crate::ui::discovery::current().is_some() {
        return None;
    }
    let gid = app.selected_guild?;
    if !is_lurking(gid) {
        return None;
    }
    let name = app.guilds.iter().find(|g| g.id == gid).map(|g| g.name.clone()).unwrap_or_default();
    let pending = STATE.with(|s| s.borrow().lurking_pending.contains(&gid));
    let button = |id: &'static str| {
        div().id(id).flex_none().px(z(10.)).py(z(3.)).rounded(z(6.))
            .border_1().border_color(gpui::white()).text_size(z(13.)).font_weight(FontWeight::SEMIBOLD)
            .when(pending, |d| d.opacity(0.6))
            .when(!pending, |d| d.cursor_pointer().hover(|s| s.bg(ca(0xFFFFFF26))))
    };
    Some(
        div()
            .id("lurker-preview-banner")
            .absolute()
            .top_0()
            .left(z(crate::theme::m::server_bar_w()))
            .right_0()
            .h(z(crate::streamer::NOTICE_H))
            .rounded_tl(z(8.))
            .px(z(10.))
            .bg(c(Palette::BLURPLE))
            .text_color(gpui::white())
            .flex()
            .items_center()
            .gap(z(12.))
            .child(button("lurker-back-btn")
                .on_click(cx.listener(move |app, _, _, cx| finish_lurking(app, gid, false, cx)))
                .child(crate::t!("join_flow.preview_back")))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_center()
                    .text_size(z(14.))
                    .font_weight(FontWeight::MEDIUM)
                    .child(crate::t!("join_flow.preview_banner")),
            )
            .child(
                button("lurker-join-btn")
                    .on_click(cx.listener(move |app, _, _, cx| finish_lurking(app, gid, true, cx)))
                    .child(crate::t!("join_flow.preview_join", name = name)),
            )
            .into_any_element(),
    )
}

pub fn verification_banner(app: &PhoenixApp, _cx: &mut Context<PhoenixApp>) -> Option<AnyElement> {
    let gid = app.selected_guild?;
    let level = STATE.with(|s| s.borrow().verification_levels.get(&gid).copied().unwrap_or(0));
    let gate = verification_gate(level);
    if gate == VerificationGate::None {
        return None;
    }
    let msg = match gate {
        VerificationGate::Email => crate::t!("join_flow.verify_email"),
        VerificationGate::Wait5Min => crate::t!("join_flow.verify_5m"),
        VerificationGate::Wait10Min => crate::t!("join_flow.verify_10m"),
        VerificationGate::Phone => crate::t!("join_flow.verify_phone"),
        VerificationGate::None => return None,
    };
    Some(
        div()
            .id("verification-level-banner")
            .flex_none()
            .px(z(16.))
            .py(z(8.))
            .bg(c(Palette::BG_SECONDARY))
            .border_b_1()
            .border_color(ca(0xFFFFFF14))
            .flex()
            .items_center()
            .gap(z(8.))
            .child(svg().path(crate::icons::path("warning")).size(z(16.)).text_color(c(Palette::YELLOW)))
            .child(div().text_size(z(13.)).text_color(c(Palette::TEXT_NORMAL)).child(msg))
            .into_any_element(),
    )
}

pub fn nsfw_gate(app: &PhoenixApp, cx: &mut Context<PhoenixApp>) -> Option<AnyElement> {
    let ch_id = app.selected_channel?;
    let is_nsfw = app.nav.extras.get(&ch_id).is_some_and(|e| e.nsfw);
    if !is_nsfw || is_nsfw_accepted(ch_id, app.selected_guild) {
        return None;
    }
    Some(
        div()
            .id("nsfw-age-gate")
            .absolute()
            .inset_0()
            .bg(c(Palette::BG_PRIMARY))
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .p(z(24.))
            .child(
                div()
                    .w(z(420.))
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(z(12.))
                    .child(
                        div()
                            .size(z(56.))
                            .rounded_full()
                            .bg(ca(0xDA373C26))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(svg().path(crate::icons::path("warning")).size(z(28.)).text_color(c(Palette::RED))),
                    )
                    .child(
                        div()
                            .text_size(z(22.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(c(Palette::TEXT_HEADER))
                            .text_center()
                            .child(crate::t!("join_flow.nsfw_title")),
                    )
                    .child(
                        div()
                            .text_size(z(14.))
                            .text_color(c(Palette::TEXT_MUTED))
                            .text_center()
                            .child(crate::t!("join_flow.nsfw_desc")),
                    )
                    .child(
                        div()
                            .mt(z(8.))
                            .flex()
                            .items_center()
                            .gap(z(12.))
                            .child(
                                div()
                                    .id("nsfw-nope")
                                    .h(z(38.))
                                    .px(z(20.))
                                    .rounded(z(4.))
                                    .bg(c(Palette::BG_SECONDARY))
                                    .text_color(c(Palette::TEXT_HEADER))
                                    .text_size(z(14.))
                                    .font_weight(FontWeight::MEDIUM)
                                    .flex()
                                    .items_center()
                                    .cursor_pointer()
                                    .hover(|s| s.bg(c(Palette::BG_MOD_HOVER)))
                                    .on_click(cx.listener(|a, _, _, cx| {
                                        a.chat.create_thread = None;
                                        a.selected_channel = None;
                                        cx.notify();
                                    }))
                                    .child(crate::t!("join_flow.nsfw_nope")),
                            )
                            .child(
                                div()
                                    .id("nsfw-continue")
                                    .h(z(38.))
                                    .px(z(20.))
                                    .rounded(z(4.))
                                    .bg(c(Palette::RED))
                                    .text_color(gpui::white())
                                    .text_size(z(14.))
                                    .font_weight(FontWeight::MEDIUM)
                                    .flex()
                                    .items_center()
                                    .cursor_pointer()
                                    .hover(|s| s.opacity(0.88))
                                    .on_click(cx.listener(move |_, _, _, cx| {
                                        accept_nsfw_channel(ch_id);
                                        cx.notify();
                                    }))
                                    .child(crate::t!("join_flow.nsfw_continue")),
                            ),
                    ),
            )
            .into_any_element(),
    )
}

pub fn render_screen(app: &PhoenixApp, cx: &mut Context<PhoenixApp>) -> Option<AnyElement> {
    let active = STATE.with(|s| s.borrow().active_screen)?;
    match active {
        ActiveScreen::Onboarding(guild) => Some(render_onboarding(app, guild, cx)),
        ActiveScreen::Rules(guild) => Some(render_rules(app, guild, cx)),
    }
}

thread_local! {
    static RULES_SCROLL: gpui::ScrollHandle = gpui::ScrollHandle::new();
}

fn txt(t: impl Into<SharedString>, size: f32, line: f32, weight: FontWeight, color: usize) -> gpui::Div {
    div().text_size(z(size)).line_height(z(line)).font_weight(weight).text_color(c(tok(color))).child(t.into())
}

fn nav_button(id: &'static str, label: SharedString, kind: BtnKind, icon: Option<(&'static str, bool)>, disabled: bool) -> gpui::Stateful<gpui::Div> {
    let fg = if matches!(kind, BtnKind::Primary) { idx::CONTROL_PRIMARY_TEXT_DEFAULT } else { idx::CONTROL_SECONDARY_TEXT_DEFAULT };
    let b = button(id, SharedString::default(), kind).gap(z(8.));
    let ic = |name: &'static str| gpui::svg().path(crate::icons::path(name)).flex_none().size(z(20.)).text_color(c(tok(fg)));
    let b = match icon {
        Some((name, true)) => b.child(ic(name)).child(label),
        Some((name, false)) => b.child(label).child(ic(name)),
        None => b.child(label),
    };
    b.when(disabled, |d| d.opacity(0.5).cursor_not_allowed())
}

fn panel(id: &'static str, scroller: gpui::Stateful<gpui::Div>, nav: gpui::Div, overlay: bool) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .w(z(800.))
        .max_w(gpui::relative(0.9))
        .h(z(640.))
        .max_h(gpui::relative(0.9))
        .rounded(z(12.))
        .bg(c(tok(idx::MODAL_BACKGROUND)))
        .flex()
        .flex_col()
        .relative()
        .on_click(|_, _, cx| cx.stop_propagation())
        .child(scroller.flex_1().min_h_0().px(z(100.)).pt(z(80.)).pb(z(40.)))
        .when(overlay, |d| {
            d.child(
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .bottom(z(78.))
                    .h(z(80.))
                    .bg(gpui::linear_gradient(
                        0.,
                        gpui::linear_color_stop(c(tok(idx::MODAL_BACKGROUND)), 0.),
                        gpui::linear_color_stop(c(tok(idx::MODAL_BACKGROUND)).opacity(0.), 1.),
                    )),
            )
        })
        .child(nav.flex_none().flex().flex_wrap().items_center().justify_between().gap(z(12.)).p(z(20.)).rounded_b(z(12.)).bg(c(tok(idx::BACKGROUND_BASE_LOWER))))
}

pub fn splash_url(guild: Id, splash: &str, width: f32, scale: f32) -> SharedString {
    let size = ((width * scale).max(1.) as u32).next_power_of_two().clamp(16, 4096);
    format!("https://cdn.discordapp.com/splashes/{}/{splash}.jpg?size={size}", guild.0).into()
}

fn splash_of(app: &PhoenixApp, guild: Id) -> Option<SharedString> {
    let hash = app.guilds.iter().find(|g| g.id == guild)?.splash.clone()?;
    Some(splash_url(guild, &hash, 1920., 1.5))
}

fn page(id: &'static str, splash: Option<SharedString>, content: impl IntoElement, footer: Option<SharedString>) -> AnyElement {
    let shade = c(tok(idx::PRIMARY_800));
    div()
        .id(id)
        .absolute()
        .inset_0()
        .overflow_hidden()
        .when(splash.is_none(), |d| d.bg(c(tok(idx::BG_ANIMATED_GRADIENT_BACKGROUND_NOT_BLACK))).rounded(z(16.)))
        .when_some(splash, |d, url| {
            d.child(gpui::img(url).absolute().top_0().left_0().size_full().object_fit(gpui::ObjectFit::Cover)).child(
                div().absolute().top_0().left_0().size_full().bg(gpui::linear_gradient(
                    180.,
                    gpui::linear_color_stop(shade.opacity(0.5), 0.),
                    gpui::linear_color_stop(shade, 1.),
                )),
            )
        })
        .flex()
        .items_center()
        .justify_center()
        .on_click(|_, _, cx| cx.stop_propagation())
        .child(content)
        .when_some(footer, |d, f| {
            d.child(
                div()
                    .absolute()
                    .bottom(z(16.))
                    .left_0()
                    .right_0()
                    .flex()
                    .justify_center()
                    .child(txt(f, 14., 18., FontWeight::MEDIUM, idx::TEXT_DEFAULT).text_center()),
            )
        })
        .into_any_element()
}

fn cover(app: &PhoenixApp, guild: Id) -> gpui::Div {
    let g = app.guilds.iter().find(|g| g.id == guild);
    let name = g.map(|g| g.name.to_string()).unwrap_or_default();
    let icon = match g.map(|g| &g.icon) {
        Some(crate::model::ImageRef::Url(u)) => gpui::img(gpui::ImageSource::from(u.clone())).size(z(135.)).rounded(z(42.)).into_any_element(),
        _ => div()
            .size(z(135.))
            .rounded(z(42.))
            .bg(c(tok(idx::BACKGROUND_BASE_LOWER)))
            .flex()
            .items_center()
            .justify_center()
            .text_size(z(40.))
            .text_color(c(tok(idx::TEXT_STRONG)))
            .child(crate::model::acronym(&name))
            .into_any_element(),
    };
    div()
        .h(z(640.))
        .px(z(24.))
        .flex()
        .items_center()
        .justify_center()
        .child(
            div()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(z(12.))
                .child(icon)
                .child(
                    div()
                        .max_w(z(500.))
                        .p(z(24.))
                        .flex()
                        .flex_col()
                        .items_center()
                        .text_center()
                        .child(txt(crate::t!("join_flow.welcome", name = name), 20., 24., FontWeight::NORMAL, idx::TEXT_OVERLAY_LIGHT).mb(z(16.)))
                        .child(txt(crate::t!("join_flow.customize"), 32., 40., FontWeight::MEDIUM, idx::TEXT_OVERLAY_LIGHT)),
                ),
        )
}

pub const MEMBER_COUNT_FOR: std::time::Duration = std::time::Duration::from_secs(3);

fn shown_count(opt: &OnboardingOption, selected: bool, counts: Option<&HashMap<String, u64>>, shown: Option<&(String, std::time::Instant)>) -> u64 {
    match (counts, shown) {
        (Some(c), Some((id, at))) if selected && *id == opt.id && at.elapsed() < MEMBER_COUNT_FOR => option_member_count(&opt.role_ids, c),
        _ => 0,
    }
}

fn member_bubble(n: u64) -> gpui::Div {
    div()
        .absolute()
        .top(z(-10.))
        .right(z(20.))
        .h(z(20.))
        .px(z(8.))
        .rounded(z(10.))
        .bg(c(tok(idx::BRAND_500)))
        .flex()
        .items_center()
        .justify_center()
        .whitespace_nowrap()
        .child(txt(format!("+{n}"), 12., 16., FontWeight::NORMAL, idx::TEXT_OVERLAY_LIGHT))
}

fn option_card(idx_: usize, opt: &OnboardingOption, selected: bool, pid: String, single: bool, count: u64, cx: &mut Context<PhoenixApp>) -> AnyElement {
    let oid = opt.id.clone();
    let emoji = opt.emoji.clone();
    div()
        .id(("onb-opt", idx_))
        .relative()
        .flex()
        .items_center()
        .rounded(z(12.))
        .border_1()
        .when(!selected, |d| {
            d.bg(c(tok(idx::BACKGROUND_MOD_MUTED)))
                .border_color(c(tok(idx::BORDER_SUBTLE)))
                .hover(|s| s.bg(c(tok(idx::BACKGROUND_MOD_SUBTLE))).border_color(c(tok(idx::BORDER_MUTED))))
                .active(|s| s.bg(c(tok(idx::BACKGROUND_MOD_NORMAL))))
        })
        .when(selected, |d| {
            d.bg(c(tok(idx::OPACITY_BLURPLE_8)))
                .border_color(c(tok(idx::BACKGROUND_BRAND)))
                .active(|s| s.bg(c(tok(idx::OPACITY_BLURPLE_12))))
        })
        .cursor_pointer()
        .on_click(cx.listener(move |_, _, _, cx| {
            pick_option(&pid, &oid, single, cx);
        }))
        .child(
            div()
                .flex_grow(1.)
                .flex()
                .items_center()
                .px(z(16.))
                .py(z(12.))
                .when(!emoji.is_empty(), |d| d.child(div().flex_none().mr(z(12.)).child(crate::media::emoji::emoji_element(&emoji, f32::from(z(22.))))))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(z(4.))
                        .child(txt(opt.title.clone(), 16., 20., FontWeight::MEDIUM, idx::TEXT_STRONG))
                        .when(!opt.description.is_empty(), |d| d.child(txt(opt.description.clone(), 12., 16., FontWeight::NORMAL, idx::TEXT_DEFAULT))),
                ),
        )
        .when(selected, |d| {
            d.child(
                div()
                    .absolute()
                    .top(z(-10.))
                    .right(z(-10.))
                    .size(z(20.))
                    .rounded_full()
                    .bg(c(tok(idx::BRAND_500)))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(gpui::svg().path(crate::icons::path("check")).size(z(10.)).text_color(gpui::white())),
            )
        })
        .when(count > 0, |d| d.child(member_bubble(count)))
        .into_any_element()
}

fn pick_option(pid: &str, oid: &str, single: bool, cx: &mut Context<PhoenixApp>) {
    let now_selected = STATE.with(|s| {
        let mut st = s.borrow_mut();
        let set = st.onboarding_selected.entry(pid.to_owned()).or_default();
        toggle_option(set, oid, single);
        let on = set.contains(oid);
        st.count_shown = on.then(|| (oid.to_owned(), std::time::Instant::now()));
        on
    });
    if now_selected {
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(MEMBER_COUNT_FOR).await;
            let _ = this.update(cx, |_, cx| cx.notify());
        })
        .detach();
    }
    cx.notify();
}

fn help_line(text: &str) -> gpui::Div {
    let mut d = div()
        .max_w(z(300.))
        .ml(z(12.))
        .flex()
        .flex_wrap()
        .justify_end()
        .text_size(z(12.))
        .line_height(z(16.))
        .text_color(c(tok(idx::TEXT_MUTED)));
    let mut words = Vec::new();
    for (seg, on) in help_segments(text) {
        for w in seg.split_inclusive(' ') {
            words.push((w.to_owned(), on));
        }
    }
    for (w, on) in words {
        let w = w.replace(' ', "\u{a0}");
        d = d.child(div().when(on, |d| d.text_color(c(tok(idx::INTERACTIVE_TEXT_ACTIVE)))).child(w));
    }
    d
}

fn dropdown(prompt: &OnboardingPrompt, chosen: &HashSet<String>, open: bool, cx: &mut Context<PhoenixApp>) -> gpui::Div {
    let picked: Vec<&OnboardingOption> = prompt.options.iter().filter(|o| chosen.contains(&o.id)).collect();
    let mut field = div()
        .id("onb-dropdown")
        .min_h(z(40.))
        .pl(z(12.))
        .py(z(4.))
        .flex()
        .items_center()
        .rounded(z(8.))
        .border_1()
        .border_color(c(tok(if open { idx::INPUT_BORDER_ACTIVE } else { idx::INPUT_BORDER_DEFAULT })))
        .hover(|s| s.border_color(c(tok(idx::INPUT_BORDER_HOVER))))
        .bg(c(tok(idx::INPUT_BACKGROUND_DEFAULT)))
        .cursor_pointer()
        .on_click(cx.listener(|_, _, _, cx| {
            STATE.with(|s| {
                let mut st = s.borrow_mut();
                let just_closed = st.dropdown_closed.take().is_some_and(|t| t.elapsed() < DROPDOWN_REOPEN_GUARD);
                st.dropdown_open = !st.dropdown_open && !just_closed;
            });
            cx.notify();
        }));
    let mut pills = div().flex_1().min_w_0().flex().flex_wrap().gap(z(4.));
    if picked.is_empty() {
        pills = pills.child(txt(crate::t!("obe.select"), 16., 20., FontWeight::NORMAL, idx::TEXT_MUTED));
    }
    for o in &picked {
        pills = pills.child(
            div()
                .flex()
                .items_center()
                .gap(z(4.))
                .h(z(24.))
                .px(z(8.))
                .rounded(z(4.))
                .bg(c(tok(idx::BACKGROUND_MOD_NORMAL)))
                .when(!o.emoji.is_empty(), |d| d.child(crate::media::emoji::emoji_element(&o.emoji, f32::from(z(16.)))))
                .child(txt(o.title.clone(), 14., 18., FontWeight::MEDIUM, idx::TEXT_STRONG)),
        );
    }
    field = field.child(pills).child(
        div().w(z(36.)).flex().items_center().justify_center().pr(z(4.)).child(
            gpui::svg().path("icons/chevron.svg").size(z(20.)).text_color(c(tok(idx::TEXT_STRONG))).when(open, |s| s.with_transformation(gpui::Transformation::rotate(gpui::radians(std::f32::consts::PI)))),
        ),
    );
    let mut list = div()
        .id("onb-dd-list")
        .occlude()
        .max_h(z(DROPDOWN_MAX_H))
        .overflow_y_scroll()
        .p(z(4.))
        .flex()
        .flex_col()
        .rounded(z(8.))
        .border_1()
        .border_color(c(tok(idx::BORDER_SUBTLE)))
        .bg(c(tok(idx::BACKGROUND_SURFACE_HIGHER)))
        .shadow(vec![gpui::BoxShadow { color: gpui::hsla(0., 0., 0., 0.16), offset: gpui::point(z(0.), z(2.)), blur_radius: z(8.), spread_radius: z(0.), inset: false }])
        .on_mouse_down_out(cx.listener(|_, _, _, cx| {
            STATE.with(|s| {
                let mut st = s.borrow_mut();
                if st.dropdown_open {
                    st.dropdown_open = false;
                    st.dropdown_closed = Some(std::time::Instant::now());
                }
            });
            cx.notify();
        }));
    for (n, o) in prompt.options.iter().enumerate() {
        let on = chosen.contains(&o.id);
        let (pid, oid, single) = (prompt.id.clone(), o.id.clone(), prompt.single_select);
        list = list.child(
            div()
                .id(("onb-dd-opt", n))
                .flex()
                .items_center()
                .gap(z(8.))
                .min_h(z(40.))
                .px(z(8.))
                .rounded(z(4.))
                .cursor_pointer()
                .hover(|s| s.bg(c(tok(idx::BACKGROUND_MOD_SUBTLE))))
                .on_click(cx.listener(move |_, _, _, cx| pick_option(&pid, &oid, single, cx)))
                .when(!o.emoji.is_empty(), |d| d.child(crate::media::emoji::emoji_element(&o.emoji, f32::from(z(20.)))))
                .child(txt(o.title.clone(), 16., 20., FontWeight::MEDIUM, idx::TEXT_STRONG).flex_1())
                .child(crate::ui::community::checkbox(on)),
        );
    }
    div().mb(z(24.)).relative().child(field).when(open, |d| d.child(gpui::deferred(div().absolute().top(gpui::relative(1.)).left_0().w_full().pt(z(4.)).child(list)).with_priority(30)))
}

fn finish(a: &mut PhoenixApp, guild: Id, cx: &mut Context<PhoenixApp>) {
    if is_preview() {
        close_screen(cx);
        return;
    }
    let (options, prompts, rules) = STATE.with(|s| {
        let mut st = s.borrow_mut();
        st.busy = true;
        let opts: Vec<String> = st.onboarding_selected.values().flatten().cloned().collect();
        let prm: Vec<String> = st.onboarding.get(&guild).map(|o| o.prompts.iter().map(|p| p.id.clone()).collect()).unwrap_or_default();
        let rules = (st.step == Step::Rules).then(|| st.verification.get(&guild).cloned()).flatten();
        (opts, prm, rules)
    });
    let done = move |res: Result<NavReply, crate::backend::BackendError>, cx: &mut Context<PhoenixApp>| match res {
        Ok(_) => close_screen(cx),
        Err(e) => {
            STATE.with(|s| {
                let mut st = s.borrow_mut();
                st.busy = false;
                st.error = Some(e.0.into());
            });
            cx.notify();
        }
    };
    let onboarding = matches!(STATE.with(|s| s.borrow().active_screen), Some(ActiveScreen::Onboarding(_)));
    match rules {
        Some(v) => a.nav_request(NavRequest::SubmitMemberVerification { guild, version: v.version, rules: v.rules }, cx, move |a, res, cx| {
            if onboarding {
                a.nav_request(NavRequest::SubmitOnboarding { guild, options, prompts }, cx, move |_, res, cx| done(res, cx));
            } else {
                done(res, cx);
            }
        }),
        None => a.nav_request(NavRequest::SubmitOnboarding { guild, options, prompts }, cx, move |_, res, cx| done(res, cx)),
    }
}

fn go(step: Option<Step>, a: &mut PhoenixApp, guild: Id, cx: &mut Context<PhoenixApp>) {
    match step {
        Some(s) => {
            STATE.with(|st| {
                let mut st = st.borrow_mut();
                st.step = s;
                st.rules_read = false;
            });
            cx.notify();
        }
        None => finish(a, guild, cx),
    }
}

fn fetch_applications(app: &mut PhoenixApp, guild: Id, cx: &mut Context<PhoenixApp>) {
    let ids: Vec<Id> = STATE.with(|s| {
        let st = s.borrow();
        st.onboarding
            .get(&guild)
            .map(|d| d.connections.iter().filter(|c| !c.provider && !st.applications.contains_key(&c.application_id)).filter_map(|c| c.application_id.parse().ok().map(Id)).collect())
            .unwrap_or_default()
    });
    if ids.is_empty() {
        return;
    }
    app.nav_request(NavRequest::FetchApplications(ids), cx, |_, res, cx| {
        if let Ok(NavReply::Json(v)) = res {
            STATE.with(|s| {
                let mut st = s.borrow_mut();
                for a in v.as_array().into_iter().flatten() {
                    let id = a.get("id").and_then(Value::as_str).unwrap_or_default().to_owned();
                    let name = a.get("name").and_then(Value::as_str).unwrap_or_default().to_owned();
                    let icon = a.get("icon").and_then(Value::as_str).map(str::to_owned);
                    st.applications.insert(id, (name, icon));
                }
            });
            cx.notify();
        }
    });
}

pub fn preview_applications(apps: Vec<(String, String, Option<String>)>) {
    STATE.with(|s| {
        let mut st = s.borrow_mut();
        for (id, name, icon) in apps {
            st.applications.insert(id, (name, icon));
        }
    });
}

fn connection_card(n: usize, conn: &OnboardingConnection, apps: &HashMap<String, (String, Option<String>)>, connected: bool, cx: &mut Context<PhoenixApp>) -> gpui::Div {
    let (name, icon): (SharedString, AnyElement) = if conn.provider {
        let label = crate::ui::settings::connections::platform_label(&conn.provider_id);
        let name = if label == "Connection" { crate::t!("join_flow.conn_unknown_provider") } else { SharedString::from(label) };
        let icon = match crate::ui::settings::art::connection_icon(&conn.provider_id) {
            Some((url, _)) => gpui::img(SharedString::from(url)).size(z(40.)).object_fit(gpui::ObjectFit::Contain).into_any_element(),
            None => gpui::svg().path(crate::icons::path("chat/link")).size(z(40.)).text_color(c(tok(idx::TEXT_DEFAULT))).into_any_element(),
        };
        (name, icon)
    } else {
        let app = apps.get(&conn.application_id);
        let name = app.map(|a| a.0.clone()).filter(|n| !n.is_empty()).map(SharedString::from).unwrap_or_else(|| crate::t!("join_flow.conn_unknown_app"));
        let icon = match app.and_then(|a| a.1.clone()) {
            Some(h) => gpui::img(SharedString::from(format!("https://cdn.discordapp.com/app-icons/{}/{h}.webp?size=80", conn.application_id))).size(z(40.)).object_fit(gpui::ObjectFit::Cover).into_any_element(),
            None => div().size(z(40.)).bg(c(tok(idx::BACKGROUND_MOD_NORMAL))).into_any_element(),
        };
        (name, icon)
    };
    let desc = connection_description(conn);
    let right: AnyElement = if connected {
        div()
            .flex()
            .items_center()
            .gap(z(8.))
            .child(txt(crate::t!("join_flow.conn_connected"), 16., 20., FontWeight::MEDIUM, idx::TEXT_FEEDBACK_POSITIVE))
            .child(svg().path(crate::icons::path("circle-check")).size(z(20.)).text_color(c(tok(idx::STATUS_POSITIVE))))
            .into_any_element()
    } else {
        let (provider, kind, app_id) = (conn.provider, conn.provider_id.clone(), conn.application_id.clone());
        crate::ui::modals::server_settings::kit::btn_sm(("onb-conn-connect", n), crate::t!("join_flow.conn_connect"), BtnKind::Primary)
            .on_click(cx.listener(move |a, _, _, cx| {
                if provider {
                    crate::ui::settings::connections::connect(a, &kind, cx);
                } else if !app_id.is_empty() {
                    cx.open_url(&format!("https://discord.com/oauth2/authorize?client_id={app_id}"));
                }
            }))
            .into_any_element()
    };
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap(z(12.))
        .p(z(16.))
        .rounded(z(global::RADIUS_MD))
        .border_1()
        .border_color(c(tok(idx::BORDER_SUBTLE)))
        .bg(c(tok(idx::BACKGROUND_SURFACE_HIGHEST)))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .items_center()
                .gap(z(12.))
                .child(div().flex_none().size(z(40.)).rounded(z(global::RADIUS_SM)).overflow_hidden().flex().items_center().justify_center().child(icon))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .justify_center()
                        .gap(z(4.))
                        .child(txt(name, 16., 20., FontWeight::MEDIUM, idx::TEXT_STRONG))
                        .when(!desc.is_empty(), |d| d.child(txt(desc, 14., 18., FontWeight::MEDIUM, idx::TEXT_MUTED))),
                ),
        )
        .child(right)
}

fn render_connections(app: &PhoenixApp, guild: Id, d: &OnboardingData, last: bool, next: Option<Step>, busy: bool, cx: &mut Context<PhoenixApp>) -> AnyElement {
    let apps = STATE.with(|s| s.borrow().applications.clone());
    let accounts = crate::ui::settings::connections::get().unwrap_or_default();
    let mut any = false;
    let mut list = div().flex().flex_col().gap(z(8.));
    for (n, conn) in d.connections.iter().enumerate() {
        let on = provider_connected(conn, &accounts);
        any |= on;
        list = list.child(connection_card(n, conn, &apps, on, cx));
    }
    let label = match connections_label(any, last) {
        NextLabel::Finish => SharedString::from(format!("{} \u{1F389}", crate::t!("join_flow.finish"))),
        NextLabel::Skip => crate::t!("join_flow.skip"),
        NextLabel::Next => crate::t!("join_flow.next"),
    };
    let kind = if any { BtnKind::Primary } else { BtnKind::Secondary };
    let next_btn = nav_button("onb-conn-next", label, kind, (!last).then_some(("nav/forward", false)), busy).on_click(cx.listener(move |a, _, _, cx| {
        if !busy {
            go(next, a, guild, cx);
        }
    }));
    let body = div()
        .id("onb-connections")
        .w(z(800.))
        .max_w(gpui::relative(0.9))
        .h(z(640.))
        .max_h(gpui::relative(0.9))
        .rounded(z(global::RADIUS_MD))
        .bg(c(tok(idx::MODAL_BACKGROUND)))
        .flex()
        .flex_col()
        .relative()
        .on_click(|_, _, cx| cx.stop_propagation())
        .child(
            div()
                .flex_1()
                .min_h_0()
                .flex()
                .flex_col()
                .overflow_hidden()
                .pt(z(80.))
                .px(z(100.))
                .pb(z(40.))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(z(8.))
                        .mb(z(24.))
                        .child(txt(crate::t!("join_flow.conn_title"), 24., 32., FontWeight::SEMIBOLD, idx::TEXT_STRONG).mb(z(8.)))
                        .child(txt(crate::t!("join_flow.conn_desc"), 16., 20., FontWeight::NORMAL, idx::TEXT_MUTED)),
                )
                .child(div().id("onb-conn-list").flex_1().min_h_0().overflow_y_scroll().pr(z(8.)).child(list)),
        )
        .child(
            div()
                .flex_none()
                .flex()
                .items_center()
                .justify_between()
                .p(z(20.))
                .rounded_b(z(global::RADIUS_MD))
                .bg(c(tok(idx::BACKGROUND_BASE_LOWER)))
                .child(div())
                .child(div().flex().gap(z(12.)).child(next_btn)),
        );
    page("onboarding-page", splash_of(app, guild), body, None)
}

fn render_onboarding(app: &PhoenixApp, guild: Id, cx: &mut Context<PhoenixApp>) -> AnyElement {
    let (data, step, selected, verification, err, busy, shown) = STATE.with(|s| {
        let mut st = s.borrow_mut();
        if st.step == Step::Cover && st.cover_shown.is_none() && st.onboarding.contains_key(&guild) {
            st.cover_shown = Some(std::time::Instant::now());
        }
        (st.onboarding.get(&guild).cloned(), st.step, st.onboarding_selected.clone(), st.verification.get(&guild).cloned(), st.error.clone(), st.busy, st.cover_shown)
    });
    let (member_counts, count_shown, dropdown_open) = STATE.with(|s| {
        let st = s.borrow();
        (st.member_counts.clone(), st.count_shown.clone(), st.dropdown_open)
    });
    let privacy = Some(crate::t!("join_flow.privacy"));
    let Some(d) = data else {
        return page("onboarding-page", splash_of(app, guild), cover(app, guild), privacy);
    };
    let total = d.prompts.len();
    let has_rules = verification.as_ref().is_some_and(|v| !v.rules.is_empty());
    let conns = !d.connections.is_empty();
    match step {
        Step::Cover => {
            if let Some(t) = shown {
                let wait = COVER_DELAY.saturating_sub(t.elapsed());
                if wait.is_zero() {
                    let next = next_step(Step::Cover, total, has_rules, conns);
                    let e = cx.entity();
                    cx.defer(move |cx| e.update(cx, |a, cx| go(next, a, guild, cx)));
                } else {
                    cx.spawn(async move |this, cx| {
                        cx.background_executor().timer(wait).await;
                        let _ = this.update(cx, |_, cx| cx.notify());
                    })
                    .detach();
                }
            }
            page("onboarding-page", splash_of(app, guild), cover(app, guild), privacy)
        }
        Step::Connections => {
            let next = next_step(Step::Connections, total, has_rules, conns);
            render_connections(app, guild, &d, next.is_none(), next, busy, cx)
        }
        Step::Prompt(i) if i < total => {
            let prompt = &d.prompts[i];
            let chosen = selected.get(&prompt.id).cloned().unwrap_or_default();
            let none = chosen.is_empty();
            let blocked = none && prompt.required;
            let last = i + 1 >= total && !has_rules;
            let counts = member_counts.get(&guild);
            let body = if prompt.dropdown {
                dropdown(prompt, &chosen, dropdown_open, cx)
            } else {
                let mut grid = div().grid().grid_cols(2).gap(z(12.)).mb(z(24.));
                for (n, opt) in prompt.options.iter().enumerate() {
                    let on = chosen.contains(&opt.id);
                    let count = shown_count(opt, on, counts, count_shown.as_ref());
                    grid = grid.child(option_card(n, opt, on, prompt.id.clone(), prompt.single_select, count, cx));
                }
                grid
            };
            let picked: Vec<&OnboardingOption> = prompt.options.iter().filter(|o| chosen.contains(&o.id)).collect();
            let mut role_ids: Vec<&String> = Vec::new();
            let mut chan_ids: Vec<&String> = Vec::new();
            for o in &picked {
                for r in &o.role_ids {
                    if !role_ids.contains(&r) {
                        role_ids.push(r);
                    }
                }
                for ch in &o.channel_ids {
                    if !chan_ids.contains(&ch) {
                        chan_ids.push(ch);
                    }
                }
            }
            let guild_roles = app.roles.get(&guild);
            let role_names: Vec<String> = role_ids
                .iter()
                .filter_map(|r| r.parse::<u64>().ok())
                .filter_map(|r| guild_roles?.iter().find(|x| x.id.0 == r).map(|x| x.name.to_string()))
                .collect();
            let chan_names: Vec<String> = chan_ids
                .iter()
                .filter_map(|ch| ch.parse::<u64>().ok())
                .filter_map(|ch| app.channels.get(&Id(ch)).map(|x| format!("#{}", x.name)))
                .collect();
            let help = help_text(prompt.single_select, &role_names, &chan_names);
            let scroller = div()
                .id("onb-scroller")
                .overflow_y_scroll()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .child(txt(crate::t!("join_flow.question_of", cur = i + 1, total = total), 14., 18., FontWeight::MEDIUM, idx::TEXT_MUTED))
                        .when(prompt.required, |d| {
                            d.child(div().flex_none().size(z(4.)).mx(z(8.)).rounded(z(4.)).bg(c(tok(idx::BORDER_SUBTLE))))
                                .child(txt(crate::t!("join_flow.required"), 14., 18., FontWeight::MEDIUM, idx::TEXT_BRAND))
                        }),
                )
                .child(txt(prompt.title.clone(), 24., 32., FontWeight::SEMIBOLD, idx::TEXT_STRONG).mt(z(8.)).mb(z(24.)))
                .child(body)
                .when_some(err, |d, e| d.child(txt(e, 12., 16., FontWeight::NORMAL, idx::TEXT_FEEDBACK_CRITICAL)));
            let label = match next_label(last, none) {
                NextLabel::Finish => SharedString::from(format!("{} \u{1F389}", crate::t!("join_flow.finish"))),
                NextLabel::Skip => crate::t!("join_flow.skip"),
                NextLabel::Next => crate::t!("join_flow.next"),
            };
            let kind = if none && !last { BtnKind::Secondary } else { BtnKind::Primary };
            let next_btn = nav_button("onb-next", label, kind, (!last).then_some(("nav/forward", false)), blocked || busy)
                .when(blocked, |d| d.tooltip(crate::ui::tooltip::tip(crate::t!("join_flow.required_tip"))))
                .on_click(cx.listener(move |a, _, _, cx| {
                    if blocked || busy {
                        return;
                    }
                    go(next_step(Step::Prompt(i), total, has_rules, conns), a, guild, cx);
                }));
            let nav = div()
                .child(div().flex().items_center().gap(z(16.)).when(i > 0 || conns, |d| {
                    d.child(nav_button("onb-back", crate::t!("join_flow.back"), BtnKind::Secondary, Some(("nav/back", true)), false).on_click(cx.listener(move |a, _, _, cx| go(prev_step(Step::Prompt(i), total, conns), a, guild, cx))))
                }))
                .child(div().flex().items_center().gap(z(16.)).when(!help.is_empty(), |d| d.child(help_line(&help))).child(next_btn));
            page("onboarding-page", splash_of(app, guild), panel("onb-prompt", scroller, nav, false), None)
        }
        _ => render_rules_step(verification, total, conns, err, busy, guild, splash_of(app, guild), cx),
    }
}

#[allow(clippy::too_many_arguments)]
fn render_rules_step(v: Option<MemberVerification>, prompts: usize, conns: bool, err: Option<SharedString>, busy: bool, guild: Id, splash: Option<SharedString>, cx: &mut Context<PhoenixApp>) -> AnyElement {
    let Some(v) = v else {
        return page("rules-page", splash.clone(), div().child(txt(crate::t!("join_flow.loading"), 16., 20., FontWeight::NORMAL, idx::TEXT_MUTED)), None);
    };
    let (off, max) = RULES_SCROLL.with(|h| (f32::from(h.offset().y), f32::from(h.max_offset().y)));
    let read = STATE.with(|s| {
        let mut st = s.borrow_mut();
        st.rules_read |= rules_read(off, max, 50.);
        st.rules_read
    });
    let mut rows = div().mt(z(32.)).px(z(16.)).rounded(z(12.)).bg(c(tok(idx::BACKGROUND_BASE_LOWER))).flex().flex_col();
    let n = v.rules.len();
    for (i, r) in v.rules.iter().enumerate() {
        rows = rows.child(
            div()
                .flex()
                .items_start()
                .gap(z(8.))
                .py(z(16.))
                .when(i + 1 < n, |d| d.border_b_1().border_color(c(tok(idx::BORDER_SUBTLE))))
                .child(txt(format!("{}.", i + 1), 14., 18., FontWeight::NORMAL, idx::TEXT_MUTED))
                .child(txt(r.clone(), 14., 18., FontWeight::NORMAL, idx::TEXT_DEFAULT).pl(z(8.)).min_w_0()),
        );
    }
    let scroller = div()
        .id("rules-scroller")
        .overflow_y_scroll()
        .track_scroll(&RULES_SCROLL.with(|h| h.clone()))
        .on_scroll(cx.listener(|_, _, _, cx| cx.notify()))
        .child(txt(crate::t!("join_flow.last_step"), 14., 18., FontWeight::MEDIUM, idx::TEXT_MUTED))
        .child(txt(crate::t!("join_flow.rules_read_title"), 24., 32., FontWeight::SEMIBOLD, idx::TEXT_STRONG))
        .child(rows)
        .when_some(err, |d, e| d.child(txt(e, 12., 16., FontWeight::NORMAL, idx::TEXT_FEEDBACK_CRITICAL).mt(z(8.))));
    let disabled = !read || busy;
    let nav = div()
        .child(div().flex().items_center().gap(z(16.)).when(prev_step(Step::Rules, prompts, conns).is_some(), |d| {
            d.child(nav_button("rules-back", crate::t!("join_flow.back"), BtnKind::Secondary, Some(("nav/back", true)), false).on_click(cx.listener(move |a, _, _, cx| go(prev_step(Step::Rules, prompts, conns), a, guild, cx))))
        }))
        .child(
            div()
                .flex()
                .items_center()
                .gap(z(16.))
                .child(txt(if read { crate::t!("join_flow.rules_done_hint") } else { crate::t!("join_flow.rules_read_hint") }, 12., 16., FontWeight::NORMAL, idx::TEXT_MUTED).ml(z(12.)).max_w(z(300.)).text_right())
                .child(nav_button("rules-finish", SharedString::from(format!("{} \u{1F389}", crate::t!("join_flow.finish"))), BtnKind::Primary, None, disabled).on_click(cx.listener(move |a, _, _, cx| {
                    if !disabled {
                        finish(a, guild, cx);
                    }
                }))),
        );
    page("rules-page", splash, panel("rules-prompt", scroller, nav, true), None)
}

fn render_rules(app: &PhoenixApp, guild: Id, cx: &mut Context<PhoenixApp>) -> AnyElement {
    let (v, err, busy) = STATE.with(|s| {
        let st = s.borrow();
        (st.verification.get(&guild).cloned(), st.error.clone(), st.busy)
    });
    render_rules_step(v, 0, false, err, busy, guild, splash_of(app, guild), cx)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_onboarding_connections_like_the_client() {
        let raw = json!({
            "prompts": [],
            "connections": [{"connection_type": 1, "provider_id": "twitch"}, {"connection_type": 0, "application_id": "9", "description": "Rank roles"}],
            "additional_connections": [{"connection_type": 1, "provider_id": "youtube", "description": ""}, {"connection_type": 7}]
        });
        let d = parse_onboarding(&raw);
        assert_eq!(d.connections.len(), 3);
        assert!(d.connections[0].provider && d.connections[0].provider_id == "twitch");
        assert!(!d.connections[1].provider && d.connections[1].application_id == "9");
        assert_eq!(connection_description(&d.connections[1]).to_string(), "Rank roles");
        assert!(!connection_description(&d.connections[0]).is_empty());
        assert!(!connection_description(&d.connections[2]).is_empty());
        let linked = vec![crate::ui::settings::connections::LinkedAccount { kind: "twitch".into(), ..Default::default() }];
        assert!(provider_connected(&d.connections[0], &linked));
        assert!(!provider_connected(&d.connections[1], &linked));
        assert!(!provider_connected(&d.connections[2], &linked));
        assert_eq!(connections_label(false, false), NextLabel::Skip);
        assert_eq!(connections_label(true, false), NextLabel::Next);
        assert_eq!(connections_label(false, true), NextLabel::Finish);
    }

    #[test]
    fn parses_onboarding_and_builds_response() {
        let raw = json!({
            "guild_id": "123",
            "enabled": true,
            "default_channel_ids": ["10", "20"],
            "prompts": [{
                "id": "p1",
                "title": "Pick your roles",
                "single_select": false,
                "required": true,
                "options": [{
                    "id": "o1",
                    "title": "Rust",
                    "description": "Rustaceans",
                    "channel_ids": ["30"],
                    "role_ids": ["40"]
                }]
            }]
        });
        let data = parse_onboarding(&raw);
        assert!(data.enabled);
        assert_eq!(data.prompts.len(), 1);
        assert_eq!(data.prompts[0].options[0].role_ids, vec!["40"]);

        let body = onboarding_response_body(&["o1".into()], &["p1".into()], 1700000000);
        assert_eq!(body["onboarding_responses"], json!(["o1"]));
        assert_eq!(body["onboarding_prompts_seen"]["p1"], json!(1700000000));
        assert_eq!(body["onboarding_responses_seen"]["o1"], json!(1700000000));
    }

    #[test]
    fn parses_member_verification_and_builds_submit() {
        let raw = json!({
            "version": "2026-01-01T00:00:00Z",
            "description": "Welcome!",
            "form_fields": [{
                "field_type": "TERMS",
                "values": ["Be nice", "No spam"]
            }]
        });
        let mv = parse_member_verification(&raw);
        assert_eq!(mv.version, "2026-01-01T00:00:00Z");
        assert_eq!(mv.rules, vec!["Be nice", "No spam"]);

        let body = member_verification_submit_body(&mv.version, &mv.rules);
        assert_eq!(body["version"], "2026-01-01T00:00:00Z");
        assert_eq!(body["form_fields"][0]["response"], json!(true));
        assert_eq!(body["form_fields"][0]["values"], json!(["Be nice", "No spam"]));
    }

    #[test]
    fn verification_levels_and_nsfw_and_lurker_state() {
        assert_eq!(verification_gate(0), VerificationGate::None);
        assert_eq!(verification_gate(1), VerificationGate::Email);
        assert_eq!(verification_gate(2), VerificationGate::Wait5Min);
        assert_eq!(verification_gate(3), VerificationGate::Wait10Min);
        assert_eq!(verification_gate(4), VerificationGate::Phone);

        let g = Id(999);
        let ch = Id(888);
        assert!(!is_lurking(g));
        mark_lurking(g);
        assert!(is_lurking(g));
        clear_lurking(g);
        assert!(!is_lurking(g));

        assert!(!is_nsfw_accepted(ch, Some(g)));
        accept_nsfw_channel(ch);
        assert!(is_nsfw_accepted(ch, Some(g)));
        let ch2 = Id(889);
        accept_nsfw_guild(g);
        assert!(is_nsfw_accepted(ch2, Some(g)));
    }

    #[test]
    fn option_emoji_type_and_member_counts() {
        let d = parse_onboarding(&json!({"prompts": [{"id": "1", "type": 1, "options": [
            {"id": "a", "title": "A", "emoji": {"id": "42", "name": "blob", "animated": true}, "role_ids": ["7", "8"]},
            {"id": "b", "title": "B", "emoji": {"id": null, "name": "\u{1F980}"}},
            {"id": "c", "title": "C"}]}]}));
        let p = &d.prompts[0];
        assert!(p.dropdown);
        assert_eq!(p.options[0].emoji, "<a:blob:42>");
        assert_eq!(p.options[1].emoji, "\u{1F980}");
        assert_eq!(p.options[2].emoji, "");
        let counts = parse_role_member_counts(&json!({"7": 12, "8": 40}));
        assert_eq!(option_member_count(&p.options[0].role_ids, &counts), 40);
        assert_eq!(option_member_count(&["7".into(), "9".into()], &counts), 0);
        assert_eq!(option_member_count(&[], &counts), 0);
    }

    #[test]
    fn help_text_follows_roles_then_channels() {
        assert_eq!(help_text(true, &[], &[]), "");
        assert!(!help_text(false, &[], &[]).is_empty());
        let r = help_text(false, &["Rust".into()], &[]);
        assert_eq!(help_segments(&r).iter().filter(|(_, on)| *on).map(|(t, _)| t.as_str()).collect::<Vec<_>>(), ["@Rust"]);
        let c = help_text(false, &["A".into(), "B".into(), "C".into()], &["#x".into(), "#y".into()]);
        let hl: Vec<String> = help_segments(&c).into_iter().filter(|(_, on)| *on).map(|(t, _)| t).collect();
        assert_eq!(hl, ["#x", "#y", "@A", "@B"]);
        assert_eq!(help_segments("a\u{1}b\u{2}c"), vec![("a".into(), false), ("b".into(), true), ("c".into(), false)]);
    }

    #[test]
    fn steps_follow_the_client_order() {
        assert_eq!(next_step(Step::Cover, 2, true, false), Some(Step::Prompt(0)));
        assert_eq!(next_step(Step::Cover, 0, true, false), None);
        assert_eq!(next_step(Step::Prompt(0), 2, false, false), Some(Step::Prompt(1)));
        assert_eq!(next_step(Step::Prompt(1), 2, true, false), Some(Step::Rules));
        assert_eq!(next_step(Step::Prompt(1), 2, false, false), None);
        assert_eq!(next_step(Step::Rules, 2, true, false), None);
        assert_eq!(prev_step(Step::Prompt(1), 2, false), Some(Step::Prompt(0)));
        assert_eq!(prev_step(Step::Prompt(0), 2, false), None);
        assert_eq!(prev_step(Step::Rules, 2, false), Some(Step::Prompt(1)));
        assert_eq!(prev_step(Step::Rules, 0, false), None);
        assert_eq!(next_step(Step::Cover, 2, true, true), Some(Step::Connections));
        assert_eq!(next_step(Step::Cover, 0, false, true), Some(Step::Connections));
        assert_eq!(next_step(Step::Connections, 2, true, true), Some(Step::Prompt(0)));
        assert_eq!(next_step(Step::Connections, 0, true, true), Some(Step::Rules));
        assert_eq!(next_step(Step::Connections, 0, false, true), None);
        assert_eq!(prev_step(Step::Prompt(0), 2, true), Some(Step::Connections));
        assert_eq!(prev_step(Step::Rules, 0, true), Some(Step::Connections));
        assert_eq!(prev_step(Step::Connections, 2, true), None);
    }

    #[test]
    fn next_button_label_and_selection() {
        assert_eq!(next_label(true, true), NextLabel::Finish);
        assert_eq!(next_label(false, true), NextLabel::Skip);
        assert_eq!(next_label(false, false), NextLabel::Next);
        let mut set = HashSet::new();
        toggle_option(&mut set, "a", true);
        toggle_option(&mut set, "b", true);
        assert_eq!(set.len(), 1);
        assert!(set.contains("b"));
        toggle_option(&mut set, "b", true);
        assert!(set.is_empty());
        toggle_option(&mut set, "a", false);
        toggle_option(&mut set, "b", false);
        assert_eq!(set.len(), 2);
    }

    #[test]
    fn splash_url_matches_the_client_cdn_path() {
        assert_eq!(super::splash_url(Id(7), "abc", 1920., 1.5).as_ref(), "https://cdn.discordapp.com/splashes/7/abc.jpg?size=4096");
        assert_eq!(super::splash_url(Id(7), "abc", 1000., 1.).as_ref(), "https://cdn.discordapp.com/splashes/7/abc.jpg?size=1024");
    }

    #[test]
    fn rules_count_as_read_once_the_last_row_is_visible() {
        assert!(rules_read(0., 0., 50.));
        assert!(!rules_read(0., 300., 50.));
        assert!(rules_read(-250., 300., 50.));
    }
}
