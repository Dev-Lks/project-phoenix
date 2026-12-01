use phoenix_backend::perms::{ADMINISTRATOR, MANAGE_CHANNELS, MANAGE_ROLES};
use phoenix_model::{Id, VoiceFlags};

pub use phoenix_backend::stage::{MENTION_EVERYONE, REQUEST_TO_SPEAK, Rts, STAGE_MODERATOR, rts};

pub const SIDEBAR_W: f32 = 320.;

pub const TOPIC_MAX: usize = 120;

pub const NOTIFY_MEMBER_LIMIT: u32 = 50_000;

pub fn has_all(perms: u64, bits: u64) -> bool {
    perms & ADMINISTRATOR != 0 || perms & bits == bits
}

pub fn can_manage_requests(perms: u64) -> bool {
    perms & ADMINISTRATOR != 0 || perms & (MANAGE_CHANNELS | MANAGE_ROLES) != 0
}

pub fn everyone_can_request(everyone: u64) -> bool {
    everyone & REQUEST_TO_SPEAK == REQUEST_TO_SPEAK
}

pub fn toggled_overwrite(allow: u64, deny: u64, perm: u64, on: bool) -> (u64, u64) {
    if on { (allow | perm, deny & !perm) } else { (allow & !perm, deny | perm) }
}

pub fn notify_by_default(member_count: Option<u32>) -> bool {
    member_count.is_some_and(|n| n <= NOTIFY_MEMBER_LIMIT)
}

pub fn request_order(users: &[(Id, VoiceFlags)]) -> Vec<Id> {
    let mut v: Vec<(i64, u64)> = users
        .iter()
        .filter(|(_, f)| matches!(rts(*f), Rts::Requested | Rts::Awaiting))
        .map(|(u, f)| (f.hand.unwrap_or_default(), u.0))
        .collect();
    v.sort();
    v.into_iter().map(|(_, u)| Id(u)).collect()
}
