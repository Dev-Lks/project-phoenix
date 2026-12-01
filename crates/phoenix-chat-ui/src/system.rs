use gpui::SharedString;
use phoenix_model::{Message, MessageKind};

use crate::icons::ChatIcon;

pub fn join_text(id: u64) -> (SharedString, SharedString) {
    let n = (id >> 22) as usize % 6;
    (phoenix_i18n::t(&format!("sys.join{n}.before"), &[]), phoenix_i18n::t(&format!("sys.join{n}.after"), &[]))
}

pub const ASSET_JOIN: &str = "https://discord.com/assets/8b9de960da063cb9.svg";
pub const ASSET_LEAVE: &str = "https://discord.com/assets/53e42368b1409f1a.svg";
pub const ASSET_CALL: &str = "https://discord.com/assets/61ccab047dad737a.svg";
pub const ASSET_CALL_MISSED: &str = "https://discord.com/assets/6f076a64de25de4b.svg";

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SysIcon {
    Asset(&'static str),
    Glyph(ChatIcon, u32),
    Named(&'static str, f32, Option<usize>),
    Live,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Humanized {
    Seconds,
    Minute,
    Minutes(i64),
    Hour,
    Hours(i64),
    Day,
    Days(i64),
    Month,
    Months(i64),
    Year,
    Years(i64),
}

pub fn humanize(ms: i64) -> Humanized {
    let ms = ms.abs() as f64;
    let days_f = ms / 86_400_000.;
    let months_f = days_f * 4800. / 146_097.;
    let (s, m, h, d, mo, y) = (
        (ms / 1000.).round() as i64,
        (ms / 60_000.).round() as i64,
        (ms / 3_600_000.).round() as i64,
        days_f.round() as i64,
        months_f.round() as i64,
        (months_f / 12.).round() as i64,
    );
    if s <= 44 {
        Humanized::Seconds
    } else if m <= 1 {
        Humanized::Minute
    } else if m < 45 {
        Humanized::Minutes(m)
    } else if h <= 1 {
        Humanized::Hour
    } else if h < 22 {
        Humanized::Hours(h)
    } else if d <= 1 {
        Humanized::Day
    } else if d < 26 {
        Humanized::Days(d)
    } else if mo <= 1 {
        Humanized::Month
    } else if mo < 11 {
        Humanized::Months(mo)
    } else if y <= 1 {
        Humanized::Year
    } else {
        Humanized::Years(y)
    }
}

pub fn humanize_text(ms: i64) -> SharedString {
    humanize_in(phoenix_i18n::locale(), ms)
}

pub fn humanize_in(code: &str, ms: i64) -> SharedString {
    let (key, n) = match humanize(ms) {
        Humanized::Seconds => ("sys.dur.s", None),
        Humanized::Minute => ("sys.dur.m", None),
        Humanized::Minutes(n) => ("sys.dur.mm", Some(n)),
        Humanized::Hour => ("sys.dur.h", None),
        Humanized::Hours(n) => ("sys.dur.hh", Some(n)),
        Humanized::Day => ("sys.dur.d", None),
        Humanized::Days(n) => ("sys.dur.dd", Some(n)),
        Humanized::Month => ("sys.dur.mo", None),
        Humanized::Months(n) => ("sys.dur.mos", Some(n)),
        Humanized::Year => ("sys.dur.y", None),
        Humanized::Years(n) => ("sys.dur.yy", Some(n)),
    };
    match n {
        Some(n) => phoenix_i18n::t_in(code, key, &[("n", &n.to_string())]),
        None => phoenix_i18n::t_in(code, key, &[]),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CallState {
    Missed,
    Started,
    Joinable,
}

pub fn call_state(call: Option<&phoenix_model::CallInfo>, active: bool, me: phoenix_model::Id, in_this_call: bool) -> CallState {
    if !active && call.is_some_and(|c| !c.participants.contains(&me)) {
        CallState::Missed
    } else if active && !in_this_call {
        CallState::Joinable
    } else {
        CallState::Started
    }
}

pub const ASSET_DISCOVERY_OUT: &str = "https://discord.com/assets/49dd33256719a93e.svg";
pub const ASSET_DISCOVERY_BACK: &str = "https://discord.com/assets/5c56b22c17556059.svg";

pub const FALLBACK_TYPES: [u8; 3] = [35, 50, 64];

pub const AUTOMOD_TYPES: [u8; 4] = [36, 37, 38, 39];

pub const AUTOMOD_AVATAR: &str = "https://discord.com/assets/32336875baac6ac1.png";

pub const INTEGRATIONS_ARTICLE: &str = "15104189280151";

#[derive(Clone, Debug, PartialEq)]
pub enum Seg {
    Text(String),
    Author,
    Strong(String),
    Name(String),
    Link(usize, String),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SysLink {
    EditGroup,
    Guild,
    GuildSettings,
    Followed,
    JoinStream,
    HelpCenter,
    Learn,
    Inert,
}

#[derive(Clone, Debug, Default)]
pub struct SysCtx<'a> {
    pub type_id: u8,
    pub content: &'a str,
    pub group_dm: bool,
    pub forum_post: bool,
    pub guild_name: Option<&'a str>,
    pub data: Option<&'a phoenix_model::SysData>,
    pub stream: Option<StreamRef>,
    pub mine: bool,
    pub other: Option<String>,
    pub time: String,
    pub names: Vec<String>,
    pub call_ms: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct StreamRef {
    pub channel: String,
    pub activity: Option<String>,
    pub ended_ms: Option<i64>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Generic {
    pub icon: SysIcon,
    pub segs: Vec<Seg>,
    pub links: &'static [SysLink],
    pub strong_text: bool,
}

pub fn parse_template(tpl: &str, vars: &[(&str, String)]) -> Vec<Seg> {
    let fill = |s: &str| {
        let mut o = String::new();
        let mut rest = s;
        while let Some(i) = rest.find('{') {
            o.push_str(&rest[..i]);
            let tail = &rest[i..];
            match tail.find('}').and_then(|j| vars.iter().find(|(k, _)| **k == tail[1..j]).map(|(_, v)| (j, v))) {
                Some((j, v)) => {
                    o.push_str(v);
                    rest = &tail[j + 1..];
                }
                None => {
                    o.push('{');
                    rest = &tail[1..];
                }
            }
        }
        o.push_str(rest);
        o
    };
    let mut out = Vec::new();
    let mut rest = tpl;
    let mut links = 0;
    while !rest.is_empty() {
        let next = ["{u}", "**", "<", "["].iter().filter_map(|m| rest.find(m).map(|i| (i, *m))).min_by_key(|(i, _)| *i);
        let Some((i, m)) = next else {
            out.push(Seg::Text(fill(rest)));
            break;
        };
        if i > 0 {
            out.push(Seg::Text(fill(&rest[..i])));
        }
        rest = &rest[i + m.len()..];
        let close = match m {
            "{u}" => {
                out.push(Seg::Author);
                continue;
            }
            "**" => "**",
            "<" => ">",
            _ => "]",
        };
        let end = rest.find(close).unwrap_or(rest.len());
        let inner = fill(&rest[..end]);
        out.push(match m {
            "**" => Seg::Strong(inner),
            "<" => Seg::Name(inner),
            _ => {
                links += 1;
                Seg::Link(links - 1, inner)
            }
        });
        rest = rest.get(end + close.len()..).unwrap_or("");
    }
    out.retain(|s| !matches!(s, Seg::Text(t) if t.is_empty()));
    out
}

pub fn boost_count(content: &str) -> u32 {
    match content.trim().parse::<f64>() {
        Ok(n) if n.is_finite() && n >= 1. => n as u32,
        _ => 1,
    }
}

pub fn effective_type(msg: &Message) -> u8 {
    match msg.kind {
        MessageKind::Boost(t) => 8 + t.min(3),
        MessageKind::ChannelNameChange => 4,
        MessageKind::StageStart => 27,
        MessageKind::StageEnd => 28,
        MessageKind::StageSpeaker => 29,
        MessageKind::StageTopic => 31,
        _ => msg.type_id,
    }
}

pub fn generic_in(code: &str, ctx: &SysCtx) -> Option<Generic> {
    use phoenix_theme::generated::idx;
    use SysLink::*;
    let tr = |k: &str| phoenix_i18n::t_in(code, k, &[]).to_string();
    let pen = SysIcon::Named("chat/edit", 12., None);
    let stage = |tint: Option<usize>| SysIcon::Named("stage", 24., tint);
    let warn = SysIcon::Named("settings/circle-error", 16., Some(idx::TEXT_FEEDBACK_WARNING));
    let guild = ctx.guild_name.unwrap_or("this server").to_string();
    let n = boost_count(ctx.content);
    let mut vars: Vec<(&str, String)> = vec![("c", ctx.content.to_string()), ("g", guild), ("n", n.to_string())];
    let (icon, key, links, strong_text): (SysIcon, &str, &'static [SysLink], bool) = match ctx.type_id {
        4 if ctx.group_dm && ctx.content.is_empty() => (pen, "sys.rename_group_clear", &[EditGroup], false),
        4 if ctx.group_dm => (pen, "sys.rename_group", &[EditGroup], false),
        4 if ctx.forum_post => (pen, "sys.rename_post", &[], false),
        4 => (pen, "sys.rename", &[], false),
        5 => (pen, "sys.group_icon", &[EditGroup], false),
        8..=11 => {
            let gem = SysIcon::Named("chat/boost", 16., Some(idx::GUILD_BOOSTING_PINK));
            let tier = ctx.type_id - 8;
            if tier == 0 || ctx.guild_name.is_none() {
                (gem, if n > 1 { "sys.boost_n" } else { "sys.boost" }, &[], false)
            } else {
                vars.push(("t", tr(&format!("sys.boost_tier{tier}"))));
                (gem, if n > 1 { "sys.boost_tier_n" } else { "sys.boost_tier" }, &[], false)
            }
        }
        12 => (SysIcon::Asset(ASSET_JOIN), "sys.follow_add", &[Followed], false),
        14 => (SysIcon::Asset(ASSET_DISCOVERY_OUT), "sys.discovery_out", &[Guild, GuildSettings], false),
        15 => (SysIcon::Asset(ASSET_DISCOVERY_BACK), "sys.discovery_back", &[], false),
        16 => (warn, "sys.discovery_warn1", &[Guild], false),
        17 => (warn, "sys.discovery_warn3", &[Guild], false),
        27 => (stage(Some(idx::GREEN_360)), "sys.stage_start", &[], true),
        28 => (stage(None), "sys.stage_end", &[], true),
        29 => (SysIcon::Named("sys/mic-arrow-right", 24., None), "sys.stage_speaker", &[], true),
        30 => (SysIcon::Named("sys/hand-request-speak", 24., None), "sys.stage_hand", &[], true),
        31 => (stage(None), "sys.stage_topic", &[], true),
        13 => {
            let st = ctx.stream.as_ref()?;
            vars.push(("ch", st.channel.clone()));
            match st.ended_ms {
                Some(ms) => {
                    vars.push(("d", humanize_in(code, ms).to_string()));
                    (SysIcon::Named("voice/screen-x", 20., None), "sys.stream_ended", &[], false)
                }
                None => {
                    vars.push(("act", st.activity.clone().unwrap_or_else(|| "unknown".into())));
                    (SysIcon::Live, "sys.stream_live", &[JoinStream], false)
                }
            }
        }
        25 => {
            let d = ctx.data?;
            vars.push(("t", d.tier_name.as_deref().unwrap_or_default().to_string()));
            vars.push(("m", d.months.to_string()));
            let key = match (d.months > 0, d.renewal) {
                (true, true) if d.months == 1 => "sys.role_sub_renew_months1",
                (true, true) => "sys.role_sub_renew_months",
                (true, false) if d.months == 1 => "sys.role_sub_months1",
                (true, false) => "sys.role_sub_months",
                (false, true) => "sys.role_sub_renew",
                (false, false) => "sys.role_sub",
            };
            (SysIcon::Asset(ASSET_JOIN), key, &[Inert], false)
        }
        32 => match ctx.data.and_then(|d| d.app_name.as_deref()) {
            Some(a) => {
                vars.push(("a", a.to_string()));
                (SysIcon::Named("sys/ticket", 24., None), "sys.app_premium", &[], false)
            }
            None => (SysIcon::Named("sys/ticket", 24., None), "sys.app_premium_deleted", &[], false),
        },
        33 | 34 => {
            let added = ctx.type_id == 33;
            let icon = SysIcon::Asset(if added { ASSET_JOIN } else { ASSET_LEAVE });
            match ctx.data.and_then(|d| d.app_name.as_deref()) {
                Some(a) => {
                    vars.push(("a", a.to_string()));
                    (icon, if added { "sys.app_added" } else { "sys.app_removed" }, &[Inert, HelpCenter], false)
                }
                None => (icon, if added { "sys.app_added_deleted" } else { "sys.app_removed_deleted" }, &[HelpCenter], false),
            }
        }
        36 => {
            vars.push(("time", ctx.time.clone()));
            (SysIcon::Asset(AUTOMOD_AVATAR), "sys.alert_on", &[], false)
        }
        37 => (SysIcon::Asset(AUTOMOD_AVATAR), "sys.alert_off", &[], false),
        38 => (SysIcon::Asset(AUTOMOD_AVATAR), "sys.alert_raid", &[], false),
        39 => (SysIcon::Asset(AUTOMOD_AVATAR), "sys.alert_resolved", &[], false),
        44 => {
            vars.push(("p", ctx.data.and_then(|d| d.product.as_deref())?.to_string()));
            (SysIcon::Asset(ASSET_JOIN), "sys.purchase", &[Inert], false)
        }
        52 => (SysIcon::Asset(ASSET_JOIN), "sys.join_request_approved", &[], false),
        53 => (SysIcon::Asset(ASSET_LEAVE), "sys.join_request_rejected", &[], false),
        54 => (SysIcon::Asset(ASSET_LEAVE), "sys.join_request_withdrawn", &[], false),
        58..=62 => {
            let (icon, key) = match ctx.type_id {
                58 => ("chat/trash", "sys.report_deleted"),
                59 => ("mod/clock-warning", "sys.report_timeout"),
                60 => ("mod/user-minus", "sys.report_kick"),
                61 => ("mod/hammer", "sys.report_ban"),
                _ => ("check-small", "sys.report_closed"),
            };
            vars.push(("o", ctx.other.clone().unwrap_or_default()));
            (SysIcon::Named(icon, 20., None), key, &[], false)
        }
        49 => {
            vars.push(("a", ctx.data.and_then(|d| d.app_name.as_deref())?.to_string()));
            (SysIcon::Named("refresh", 18., Some(idx::STATUS_POSITIVE)), "sys.lobby_linked", &[Learn], false)
        }
        51 => {
            vars.push(("a", ctx.data.and_then(|d| d.app_name.as_deref())?.to_string()));
            (SysIcon::Named("game-controller", 18., None), "sys.in_game_nux", &[Learn], false)
        }
        65 => {
            let icon = SysIcon::Named("speaker", 24., Some(idx::STATUS_POSITIVE));
            match ctx.call_ms {
                None => (icon, "sys.vs_started", &[Inert], false),
                Some(ms) => {
                    vars.push(("d", humanize_in(code, ms).to_string()));
                    let n = ctx.names.len();
                    for (k, v) in ["a", "b"].into_iter().zip(ctx.names.iter()) {
                        vars.push((k, v.clone()));
                    }
                    vars.push(("o", n.saturating_sub(1).to_string()));
                    let key = match n {
                        0 => "sys.vs_1",
                        1 => "sys.vs_2",
                        2 => "sys.vs_3",
                        _ => "sys.vs_n",
                    };
                    (icon, key, &[], false)
                }
            }
        }
        67 => {
            vars.push(("o", ctx.other.clone()?));
            vars.push(("note", ctx.content.to_string()));
            let key = match (ctx.mine, ctx.content.is_empty()) {
                (true, false) => "sys.friend_accepted_by_me_note",
                (false, false) => "sys.friend_accepted_note",
                (true, true) => "sys.friend_accepted_by_me",
                (false, true) => "sys.friend_accepted",
            };
            (SysIcon::Named("user-check", 18., Some(idx::STATUS_POSITIVE)), key, &[], false)
        }
        _ => return None,
    };
    Some(Generic { icon, segs: parse_template(&tr(key), &vars), links, strong_text })
}

pub fn split_words(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut cur = String::new();
    let mut in_space = false;
    for ch in text.chars() {
        let breaking = ch.is_whitespace() && ch != '\u{a0}';
        if breaking {
            in_space = true;
        } else if in_space {
            out.push(std::mem::take(&mut cur));
            in_space = false;
        }
        cur.push(ch);
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

pub fn split_punct(w: String) -> Vec<String> {
    let core = w.trim_end();
    let space = &w[core.len()..];
    let word = core.trim_end_matches(|ch: char| ch.is_ascii_punctuation() || matches!(ch, '،' | '؛' | '؟' | '…'));
    let punct = &core[word.len()..];
    [word, punct, space].into_iter().filter(|p| !p.is_empty()).map(str::to_owned).collect()
}


pub fn format_alert(code: &str, t: chrono::NaiveDateTime) -> String {
    if code.starts_with("en") { t.format("%m/%d/%Y, %-I:%M %p").to_string() } else { t.format("%d/%m/%Y %H:%M").to_string() }
}

pub fn alert_time(content: &str) -> String {
    chrono::DateTime::parse_from_rfc3339(content.trim())
        .ok()
        .map(|d| format_alert(phoenix_i18n::locale(), d.with_timezone(&chrono::Local).naive_local()))
        .unwrap_or_default()
}

pub fn is_system(kind: MessageKind) -> bool {
    !matches!(kind, MessageKind::Default | MessageKind::Reply)
}

pub const SUPPRESS_JOIN_NOTIFICATION_REPLIES: u64 = 1 << 3;

pub const WAVE_STICKERS: [(u64, bool); 6] = [
    (749054660769218631, false),
    (751606379340365864, false),
    (754108890559283200, false),
    (781291131828699156, true),
    (816087792291282944, false),
    (819128604311027752, false),
];

pub fn wave_sticker(me: u64, msg: u64) -> (u64, bool) {
    WAVE_STICKERS[((me >> 22) + (msg >> 22)) as usize % WAVE_STICKERS.len()]
}

pub fn poll_field<'a>(msg: &'a Message, name: &str) -> Option<&'a str> {
    msg.embeds.first()?.fields.iter().find(|f| f.name.as_ref() == name).map(|f| f.value.as_ref())
}

pub fn truncate_question(q: &str) -> String {
    if q.chars().count() > 50 { q.chars().take(49).collect::<String>() + "\u{2026}" } else { q.to_string() }
}
