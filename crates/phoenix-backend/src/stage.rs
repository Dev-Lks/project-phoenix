use phoenix_model::VoiceFlags;

use crate::perms::{MANAGE_CHANNELS, MOVE_MEMBERS, MUTE_MEMBERS};

pub const REQUEST_TO_SPEAK: u64 = 1 << 32;

pub const STAGE_MODERATOR: u64 = MANAGE_CHANNELS | MUTE_MEMBERS | MOVE_MEMBERS;

pub const MENTION_EVERYONE: u64 = 1 << 17;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rts {
    None,
    Requested,
    Awaiting,
    OnStage,
}

pub fn rts(f: VoiceFlags) -> Rts {
    match (f.suppress, f.hand.is_some()) {
        (true, true) => Rts::Requested,
        (false, true) => Rts::Awaiting,
        (false, false) => Rts::OnStage,
        (true, false) => Rts::None,
    }
}
