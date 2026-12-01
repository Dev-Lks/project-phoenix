use std::collections::{HashMap, HashSet};

use gpui::SharedString;
use phoenix_backend::types::connections::LinkedAccount;
use phoenix_model::Id;
use serde_json::Value;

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
        (true, "twitch") => phoenix_i18n::t!("join_flow.conn_twitch"),
        (true, "youtube") => phoenix_i18n::t!("join_flow.conn_youtube"),
        _ => SharedString::default(),
    }
}

pub fn provider_connected(c: &OnboardingConnection, accounts: &[LinkedAccount]) -> bool {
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

pub fn hl(s: &str) -> String {
    format!("{HL_START}{s}{HL_END}")
}

fn list_text(prefix: &str, items: &[String], extra_kind: &str) -> String {
    let n = items.len();
    let k = |suffix: &str| format!("join_flow.help_{prefix}_{suffix}");
    match n {
        0 => String::new(),
        1 => phoenix_i18n::t(&k("1"), &[("a", &hl(&items[0]))]).to_string(),
        2 => phoenix_i18n::t(&k("2"), &[("a", &hl(&items[0])), ("b", &hl(&items[1]))]).to_string(),
        _ => {
            let extra = n - 2;
            let form = if extra == 1 { "one" } else { "other" };
            let extra = phoenix_i18n::t(&format!("join_flow.help_extra_{extra_kind}_{form}"), &[("n", &extra.to_string())]).to_string();
            phoenix_i18n::t(&k("n"), &[("a", &hl(&items[0])), ("b", &hl(&items[1])), ("extra", &extra)]).to_string()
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
    if single { String::new() } else { phoenix_i18n::t!("join_flow.help_choose_all").to_string() }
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

pub fn verification_gate(level: u8) -> VerificationGate {
    match level {
        1 => VerificationGate::Email,
        2 => VerificationGate::Wait5Min,
        3 => VerificationGate::Wait10Min,
        4 => VerificationGate::Phone,
        _ => VerificationGate::None,
    }
}

pub fn splash_url(guild: Id, splash: &str, width: f32, scale: f32) -> SharedString {
    let size = ((width * scale).max(1.) as u32).next_power_of_two().clamp(16, 4096);
    format!("https://cdn.discordapp.com/splashes/{}/{splash}.jpg?size={size}", guild.0).into()
}
