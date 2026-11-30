use std::sync::atomic::{AtomicBool, AtomicU8, Ordering::Relaxed};

use gpui::{App, Global};
use gpui_base::{ReduceMotionPreference, set_reduce_motion_preference};

use crate::app::PhoenixApp;

static SPOILERS_ALWAYS: AtomicBool = AtomicBool::new(false);
static HOUR_CYCLE: AtomicU8 = AtomicU8::new(0);
static GIF_AUTOPLAY: AtomicBool = AtomicBool::new(true);
static UNDERLINE_LINKS: AtomicBool = AtomicBool::new(false);
static REDUCED_MOTION: AtomicBool = AtomicBool::new(false);
static INLINE_ATTACHMENTS: AtomicBool = AtomicBool::new(true);
static ALT_TEXT: AtomicBool = AtomicBool::new(false);
static STICKER_MODE: AtomicU8 = AtomicU8::new(0);
static OS_REDUCED_MOTION: AtomicBool = AtomicBool::new(false);
static SWITCH_ICONS: AtomicBool = AtomicBool::new(false);
static HARM_FILTERS: [AtomicU8; 3] = [AtomicU8::new(0), AtomicU8::new(0), AtomicU8::new(0)];
static HARM_CONTEXT: AtomicU8 = AtomicU8::new(0);

pub const HARM_EXPLICIT: u8 = 1;
pub const HARM_GORE: u8 = 2;

struct AppliedMotion(ReduceMotionPreference);

impl Global for AppliedMotion {}

pub fn sync(app: &PhoenixApp, cx: &mut App) {
    let p = &app.prefs;
    let motion = if p.local.flag("motion-sync", true) {
        ReduceMotionPreference::System
    } else if p.local.reduced_motion {
        ReduceMotionPreference::Reduce
    } else {
        ReduceMotionPreference::Allow
    };
    let previous = cx.try_global::<AppliedMotion>().map(|state| state.0);
    if previous.is_none() {
        OS_REDUCED_MOTION.store(cx.reduce_motion(), Relaxed);
    }
    if previous != Some(motion) {
        if previous.is_some() || motion != ReduceMotionPreference::System {
            set_reduce_motion_preference(motion, cx);
        }
        cx.set_global(AppliedMotion(motion));
    }
    if motion == ReduceMotionPreference::System {
        OS_REDUCED_MOTION.store(cx.reduce_motion(), Relaxed);
    }
    let always = match p.synced.pick("spoilers") {
        1 => true,
        2 => {
            use crate::actions::{ADMINISTRATOR, MANAGE_MESSAGES, has};
            has(app, app.selected_guild, MANAGE_MESSAGES) || has(app, app.selected_guild, ADMINISTRATOR)
        }
        _ => false,
    };
    let a = SPOILERS_ALWAYS.swap(always, Relaxed);
    let h = HOUR_CYCLE.swap(p.synced.pick("time-format") as u8, Relaxed);
    let u = UNDERLINE_LINKS.swap(p.local.flag("underline", false), Relaxed);
    if a != spoilers_always() || h != HOUR_CYCLE.load(Relaxed) || u != underline_links() {
        crate::theme::bump_style_generation();
    }
    GIF_AUTOPLAY.store(p.synced.flag("gifs"), Relaxed);
    REDUCED_MOTION.store(cx.reduce_motion(), Relaxed);
    SWITCH_ICONS.store(p.local.flag("indicators", false), Relaxed);
    if crate::fonts::set_name_styles(p.local.flag("name-styles", true)) {
        crate::theme::bump_style_generation();
    }
    STICKER_MODE.store(p.synced.pick("stickers") as u8, Relaxed);
    INLINE_ATTACHMENTS.store(p.synced.flag("media-uploads"), Relaxed);
    ALT_TEXT.store(p.synced.flag("alt-text"), Relaxed);
    phoenix_voice::udp::set_qos(p.local.flag("vo-qos", false));
    crate::ui::profile_theme::set_sync_with_app(p.local.flag("theme-profiles", false));
    for (i, (x, g)) in [("cf-servers", "cfv-servers"), ("cf-friends", "cfv-friends"), ("cf-others", "cfv-others")].into_iter().enumerate() {
        HARM_FILTERS[i].store(harm_mask(p.synced.pick(x), p.synced.pick(g)), Relaxed);
    }
}

pub fn harm_mask(explicit: usize, gore: usize) -> u8 {
    (if explicit >= 1 { HARM_EXPLICIT } else { 0 }) | (if gore >= 1 { HARM_GORE } else { 0 })
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum HarmContext {
    Own,
    Guild,
    FriendDm,
    NonFriendDm,
}

pub fn set_harm_context(c: HarmContext) {
    let mask = match c {
        HarmContext::Own => 0,
        HarmContext::Guild => HARM_FILTERS[0].load(Relaxed),
        HarmContext::FriendDm => HARM_FILTERS[1].load(Relaxed),
        HarmContext::NonFriendDm => HARM_FILTERS[2].load(Relaxed),
    };
    HARM_CONTEXT.store(mask, Relaxed);
}

pub fn harm_obscured(harm: u8) -> bool {
    harm & HARM_CONTEXT.load(Relaxed) != 0
}

pub const VALID_SCAN_VERSION: i64 = 4;

pub fn unscanned_from_version(version: Option<i64>) -> u8 {
    match version {
        Some(-1) => 0,
        None => HARM_EXPLICIT | HARM_GORE,
        Some(v) if v < VALID_SCAN_VERSION => HARM_GORE,
        Some(_) => 0,
    }
}

pub fn scan_pending_in(mask: u8, harm: u8, unscanned: u8) -> bool {
    if mask == 0 || harm & mask != 0 {
        return false;
    }
    let need = if mask & HARM_GORE != 0 { HARM_GORE } else { HARM_EXPLICIT };
    unscanned & need != 0
}

pub fn scan_pending(harm: u8, unscanned: u8) -> bool {
    scan_pending_in(HARM_CONTEXT.load(Relaxed), harm, unscanned)
}

pub fn spoilers_always() -> bool {
    SPOILERS_ALWAYS.load(Relaxed)
}

pub fn hour24() -> Option<bool> {
    match HOUR_CYCLE.load(Relaxed) {
        1 => Some(false),
        2 => Some(true),
        _ => None,
    }
}

pub fn gif_autoplay() -> bool {
    GIF_AUTOPLAY.load(Relaxed)
}

pub fn effective_reduced_motion(local: &crate::ui::settings::LocalPrefs, os: bool) -> bool {
    if local.flag("motion-sync", true) { os } else { local.reduced_motion }
}

pub fn os_reduced_motion() -> bool {
    OS_REDUCED_MOTION.load(Relaxed)
}

pub fn switch_icons() -> bool {
    SWITCH_ICONS.load(Relaxed)
}

pub fn reduced_motion() -> bool {
    REDUCED_MOTION.load(Relaxed)
}

pub fn motion(ms: u64) -> std::time::Duration {
    std::time::Duration::from_millis(if REDUCED_MOTION.load(Relaxed) { 1 } else { ms })
}

pub fn sticker_mode() -> u8 {
    STICKER_MODE.load(Relaxed)
}

pub fn sticker_autoplay() -> bool {
    sticker_mode() == 0
}

pub fn sticker_hover_plays() -> bool {
    sticker_mode() == 1
}

pub fn inline_attachments() -> bool {
    INLINE_ATTACHMENTS.load(Relaxed)
}

pub fn alt_text() -> bool {
    ALT_TEXT.load(Relaxed)
}

pub fn underline_links() -> bool {
    UNDERLINE_LINKS.load(Relaxed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::settings::LocalPrefs;

    #[test]
    fn reduced_motion_follows_the_system_while_synced() {
        let mut p = LocalPrefs::default();
        assert!(effective_reduced_motion(&p, true));
        assert!(!effective_reduced_motion(&p, false));
        p.ui.insert("motion-sync".into(), 0);
        assert!(!effective_reduced_motion(&p, true));
        p.reduced_motion = true;
        assert!(effective_reduced_motion(&p, false));
    }

    #[test]
    fn content_filters_obscure_flagged_media_when_set_to_blur_or_block() {
        assert_eq!(harm_mask(0, 0), 0);
        assert_eq!(harm_mask(1, 0), HARM_EXPLICIT);
        assert_eq!(harm_mask(2, 2), HARM_EXPLICIT | HARM_GORE);
        assert_eq!(crate::model::Attachment::harm_from_flags(16), HARM_EXPLICIT);
        assert_eq!(crate::model::Attachment::harm_from_flags(64 | 8), HARM_GORE);
        assert_eq!(crate::model::Attachment::harm_from_flags(128 | 32), 0);
    }

    #[test]
    fn unscanned_media_stays_obscured_until_the_scan_lands() {
        assert_eq!(unscanned_from_version(Some(-1)), 0);
        assert_eq!(unscanned_from_version(Some(VALID_SCAN_VERSION)), 0);
        assert_eq!(unscanned_from_version(Some(2)), HARM_GORE);
        let none = unscanned_from_version(None);
        assert!(scan_pending_in(HARM_EXPLICIT, 0, none));
        assert!(!scan_pending_in(0, 0, none));
        assert!(!scan_pending_in(HARM_EXPLICIT, HARM_EXPLICIT, none));
        assert!(!scan_pending_in(HARM_EXPLICIT, 0, unscanned_from_version(Some(2))));
        assert!(scan_pending_in(HARM_EXPLICIT | HARM_GORE, 0, unscanned_from_version(Some(2))));
        assert!(!scan_pending_in(HARM_GORE, 0, unscanned_from_version(Some(5))));
    }
}
