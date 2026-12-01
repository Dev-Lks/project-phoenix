use gpui::SharedString;
use phoenix_model::Id;
use serde_json::Value;

pub const WIDTH: f32 = 480.;
pub const AREA_W: f32 = WIDTH - 8. - 16.;
pub const SLIDE_GAP: f32 = 12.;
pub const HISTORY_PAGE: u32 = 25;
pub const SPRING_TENSION: f32 = 170.;
pub const SPRING_FRICTION: f32 = 26.;
pub const SPRING_PRECISION: f32 = 0.001;
pub const SPRING_MAX_SECS: f32 = 1.5;
pub const MEDIA_EXTENSIONS: [&str; 12] = ["png", "jpg", "webp", "mov", "mp4", "qt", "gif", "mp3", "wav", "flac", "ogg", "opus"];

pub const ADMINISTRATOR: u32 = 3;
pub const KICK_MEMBERS: u32 = 1;
pub const BAN_MEMBERS: u32 = 2;
pub const MODERATE_MEMBERS: u32 = 40;
pub const MANAGE_ROLES: u32 = 28;

pub const MOD_PERMISSIONS: [u32; 16] = [3, 1, 2, 5, 4, 28, 13, 30, 43, 33, 44, 40, 17, 51, 34, 29];
pub const ELEVATED_PERMISSIONS: [u32; 9] = [1, 2, 3, 4, 5, 28, 13, 34, 40];

pub const FLAG_COMPLETED_ONBOARDING: u64 = 2;
pub const FLAG_BYPASSES_VERIFICATION: u64 = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Panel {
    Info,
    MessageHistory,
    Permissions,
    AuditLog,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tab {
    #[default]
    Messages,
    Links,
    Media,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MemberInfo {
    pub nick: Option<String>,
    pub joined_at: Option<i64>,
    pub roles: Vec<Id>,
    pub flags: u64,
    pub pending: Option<bool>,
    pub timeout_until: Option<i64>,
    pub unusual_dm_until: Option<i64>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct RoleInfo {
    pub id: Id,
    pub name: SharedString,
    pub color: Option<u32>,
    pub position: i32,
    pub permissions: u64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct JoinInfo {
    pub source_type: Option<u8>,
    pub invite_code: Option<String>,
    pub inviter: Option<Id>,
}

#[derive(Clone, Copy, Debug)]
pub struct Slide {
    pub from: Panel,
    pub forwards: bool,
    pub start: std::time::Instant,
}

pub fn spring(t: f32) -> f32 {
    let w0 = SPRING_TENSION.sqrt();
    let zeta = SPRING_FRICTION / (2. * SPRING_TENSION.sqrt());
    if zeta < 1. {
        let wd = w0 * (1. - zeta * zeta).sqrt();
        (-zeta * w0 * t).exp() * ((wd * t).cos() + (zeta * w0 / wd) * (wd * t).sin())
    } else {
        (-w0 * t).exp() * (1. + w0 * t)
    }
}

pub fn spring_done(t: f32) -> bool {
    let v = (spring(t + 0.001) - spring(t)) / 0.001;
    t >= SPRING_MAX_SECS || (t > 0. && spring(t).abs() < SPRING_PRECISION && v.abs() < SPRING_PRECISION * 10.)
}

pub fn slide_offsets(x: f32, forwards: bool) -> (f32, f32) {
    let d = AREA_W + SLIDE_GAP;
    if forwards { (x * d, -(1. - x) * d) } else { (-x * d, (1. - x) * d) }
}

pub fn ts(v: Option<&Value>) -> Option<i64> {
    chrono::DateTime::parse_from_rfc3339(v?.as_str()?).ok().map(|d| d.timestamp())
}

pub fn sf(v: &Value) -> Option<u64> {
    v.as_str().and_then(|s| s.parse().ok()).or_else(|| v.as_u64())
}

pub fn parse_member(v: &Value) -> MemberInfo {
    MemberInfo {
        nick: v.get("nick").and_then(Value::as_str).map(str::to_owned),
        joined_at: ts(v.get("joined_at")),
        roles: v.get("roles").and_then(Value::as_array).into_iter().flatten().filter_map(sf).map(Id).collect(),
        flags: v.get("flags").and_then(Value::as_u64).unwrap_or(0),
        pending: v.get("pending").and_then(Value::as_bool),
        timeout_until: ts(v.get("communication_disabled_until")),
        unusual_dm_until: ts(v.get("unusual_dm_activity_until")),
    }
}

pub fn parse_roles(v: &Value) -> Vec<RoleInfo> {
    v.as_array()
        .into_iter()
        .flatten()
        .filter_map(|r| {
            let color = r.get("colors").and_then(|c| c.get("primary_color")).and_then(Value::as_u64).or_else(|| r.get("color").and_then(Value::as_u64)).filter(|c| *c != 0);
            Some(RoleInfo {
                id: Id(sf(r.get("id")?)?),
                name: r.get("name").and_then(Value::as_str).unwrap_or_default().to_owned().into(),
                color: color.map(|c| c as u32),
                position: r.get("position").and_then(Value::as_i64).unwrap_or(0) as i32,
                permissions: r.get("permissions").and_then(|p| p.as_str().and_then(|s| s.parse().ok()).or_else(|| p.as_u64())).unwrap_or(0),
            })
        })
        .collect()
}

pub fn parse_supplemental(v: &Value, user: Id) -> Option<JoinInfo> {
    let e = v.as_array()?.iter().find(|e| e.get("user_id").and_then(sf) == Some(user.0))?;
    let code = e.get("source_invite_code").and_then(Value::as_str).map(str::to_owned);
    let mut kind = e.get("join_source_type").and_then(Value::as_u64).map(|k| k as u8);
    if kind.is_none_or(|k| k == 0) && code.is_some() {
        kind = Some(5);
    }
    Some(JoinInfo { source_type: kind, invite_code: code, inviter: e.get("inviter_id").and_then(sf).map(Id) })
}

pub fn has(perms: u64, bit: u32) -> bool {
    perms & (1u64 << bit) != 0
}

pub fn member_permissions(roles: &[RoleInfo], guild: Id, member_roles: &[Id], owner: bool) -> u64 {
    if owner {
        return u64::MAX;
    }
    let mut p = roles.iter().find(|r| r.id == guild).map_or(0, |r| r.permissions);
    for r in roles.iter().filter(|r| member_roles.contains(&r.id)) {
        p |= r.permissions;
    }
    if has(p, ADMINISTRATOR) { u64::MAX } else { p }
}

pub fn granted_by(roles: &[RoleInfo], guild: Id, member_roles: &[Id], user: Id, owner: bool, bit: u32) -> Option<Vec<Id>> {
    if !has(member_permissions(roles, guild, member_roles, owner), bit) {
        return None;
    }
    let grants = |r: &RoleInfo| has(r.permissions, ADMINISTRATOR) || has(r.permissions, bit);
    let mut out: Vec<Id> = member_roles.iter().filter(|id| roles.iter().any(|r| r.id == **id && grants(r))).copied().collect();
    if roles.iter().any(|r| r.id == guild && grants(r)) {
        out.push(guild);
    }
    if owner {
        out.push(user);
    }
    Some(out)
}

pub fn rules_state(features: &[String], m: &MemberInfo) -> Option<bool> {
    if !features.iter().any(|f| f == "MEMBER_VERIFICATION_GATE_ENABLED") {
        return None;
    }
    Some(m.flags & (FLAG_BYPASSES_VERIFICATION | FLAG_COMPLETED_ONBOARDING) != 0 || m.pending == Some(false))
}

pub fn highest(roles: &[RoleInfo], ids: &[Id]) -> i32 {
    roles.iter().filter(|r| ids.contains(&r.id)).map(|r| r.position).max().unwrap_or(0)
}

pub fn outranks(roles: &[RoleInfo], my_roles: &[Id], me_owner: bool, target_roles: &[Id], target_owner: bool) -> bool {
    !target_owner && (me_owner || highest(roles, my_roles) > highest(roles, target_roles))
}

pub fn countdown(secs: i64) -> String {
    let s = secs.max(0);
    let (d, h, m, s) = (s / 86_400, s / 3600 % 24, s / 60 % 60, s % 60);
    let mut parts = Vec::new();
    for (v, u) in [(d, "d"), (h, "h"), (m, "m")] {
        if v > 0 || !parts.is_empty() {
            parts.push(format!("{v}{u}"));
        }
    }
    parts.push(format!("{}s", s.max(1)));
    parts.join(" ")
}

pub fn tab_index(t: Tab) -> usize {
    match t {
        Tab::Messages => 0,
        Tab::Links => 1,
        Tab::Media => 2,
    }
}

pub fn history_pages(total: u32) -> u32 {
    total.div_ceil(HISTORY_PAGE).max(1)
}
