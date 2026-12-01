use std::collections::HashMap;

use gpui::SharedString;
use phoenix_backend::types::presence::{Activity, ActivityKind as K};
use phoenix_model::Id;

pub struct SubText {
    pub custom: Option<(Option<SharedString>, Option<SharedString>)>,
    pub main: Option<(SharedString, Option<&'static str>)>,
    pub count: usize,
}

pub fn activity_text(a: &Activity) -> Option<SharedString> {
    let nz = |v: &Option<SharedString>| v.clone().filter(|t| !t.is_empty());
    let name = Some(a.name.clone()).filter(|t| !t.is_empty());
    let (details, state) = (nz(&a.details), nz(&a.state));
    let mut m = if a.kind == K::Streaming {
        details.clone().or(name.clone())
    } else {
        name.clone()
    };
    match a.display_type {
        Some(0) if name.is_some() => m = name.clone(),
        Some(1) if state.is_some() => m = state.clone(),
        Some(2) if details.is_some() => m = details.clone(),
        _ => {}
    }
    if a.is_spotify()
        && let Some(st) = state
    {
        return Some(st.replace("; ", ", ").into());
    }
    m
}

pub fn activity_icon(a: &Activity) -> Option<&'static str> {
    match a.kind {
        K::Playing | K::Competing => Some("game-controller"),
        K::Listening => Some("music"),
        K::Watching | K::Streaming => Some("tv"),
        K::Custom => None,
    }
}

impl SubText {
    pub fn of(acts: &[Activity], go_live: bool) -> Option<Self> {
        let custom = acts
            .iter()
            .find(|a| a.kind == K::Custom)
            .map(|a| {
                (
                    a.emoji.clone(),
                    a.state
                        .as_ref()
                        .map(|t| SharedString::from(t.trim().to_string()))
                        .filter(|t| !t.is_empty()),
                )
            })
            .filter(|(e, t)| e.is_some() || t.is_some());
        let stream_game = acts.iter().find(|a| go_live && a.kind == K::Playing);
        let mut seen: Vec<&Activity> = Vec::new();
        for a in acts
            .iter()
            .filter(|a| a.kind != K::Custom && stream_game.is_none_or(|g| a.name != g.name))
        {
            let same = |b: &&Activity| {
                (a.application_id.is_some()
                    && b.application_id.is_some()
                    && a.application_id == b.application_id)
                    || a.name == b.name
            };
            if !seen.iter().any(same) {
                seen.push(a);
            }
        }
        let main = if go_live {
            stream_game.map(|g| (g.name.clone(), Some("tv")))
        } else {
            seen.first()
                .map(|a| (activity_text(a).unwrap_or_default(), activity_icon(a)))
        };
        let count = seen.len();
        (custom.is_some() || main.is_some()).then_some(Self {
            custom,
            main,
            count,
        })
    }
}

pub fn elapsed(start_ms: i64, now_s: i64) -> String {
    let s = (now_s - start_ms / 1000).max(0);
    match s {
        0..60 => phoenix_i18n::t!("time.now").to_string(),
        60..3600 => phoenix_i18n::t!("time.minutes_ago_short", n = s / 60).to_string(),
        3600..86_400 => phoenix_i18n::t!("time.hours_ago_short", n = s / 3600).to_string(),
        _ => phoenix_i18n::t!("time.days_ago_short", n = s / 86_400).to_string(),
    }
}

pub fn since_short(start_ms: i64, now_s: i64) -> String {
    let s = (now_s - start_ms / 1000).max(0);
    match s {
        0..60 => phoenix_i18n::t!("time.since_m", n = 1).to_string(),
        60..3600 => phoenix_i18n::t!("time.since_m", n = s / 60).to_string(),
        3600..86_400 => phoenix_i18n::t!("time.since_h", n = s / 3600).to_string(),
        86_400..2_592_000 => phoenix_i18n::t!("time.since_d", n = s / 86_400).to_string(),
        2_592_000..31_104_000 => phoenix_i18n::t!("time.since_mo", n = s / 2_592_000).to_string(),
        _ => phoenix_i18n::t!("time.since_y", n = s / 31_104_000).to_string(),
    }
}

pub fn live_timer(start_ms: i64, now_s: i64) -> SharedString {
    let s = (now_s - start_ms / 1000).max(0);
    let (h, m, sec) = (s / 3600, s / 60 % 60, s % 60);
    if h > 0 {
        format!("{h}:{m:02}:{sec:02}")
    } else {
        format!("{m}:{sec:02}")
    }
    .into()
}

pub fn member_typing(
    typing: &HashMap<Id, Vec<(Id, std::time::Instant)>>,
    channel: Option<Id>,
    user: Id,
    offline: bool,
) -> bool {
    !offline
        && channel
            .and_then(|ch| typing.get(&ch))
            .is_some_and(|v| v.iter().any(|(who, _)| *who == user))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn member_row_shows_typing_only_for_the_open_channel_and_online_members() {
        let mut typing = HashMap::new();
        typing.insert(Id(10), vec![(Id(1), std::time::Instant::now())]);
        assert!(member_typing(&typing, Some(Id(10)), Id(1), false));
        assert!(!member_typing(&typing, Some(Id(10)), Id(1), true));
        assert!(!member_typing(&typing, Some(Id(10)), Id(2), false));
        assert!(!member_typing(&typing, Some(Id(11)), Id(1), false));
        assert!(!member_typing(&typing, None, Id(1), false));
    }

    fn act(kind: K, name: &str, app_id: Option<&str>, state: Option<&str>) -> Activity {
        Activity {
            kind,
            name: name.to_owned().into(),
            details: None,
            state: state.map(|s| s.to_owned().into()),
            emoji: None,
            url: None,
            display_type: None,
            image: None,
            start: None,
            application_id: app_id.map(|s| s.to_owned().into()),
            party: None,
            platform: None,
            flags: 0,
        }
    }

    fn total(acts: &[Activity], go_live: bool, in_voice: bool) -> usize {
        SubText::of(acts, go_live).map_or(0, |s| s.count) + usize::from(in_voice)
    }

    #[test]
    fn game_and_custom_status_has_no_counter() {
        let custom = act(
            K::Custom,
            "Custom Status",
            None,
            Some("Intensely doing nothing"),
        );
        let game = act(K::Playing, "VALORANT", Some("700136079562375258"), None);
        let s = SubText::of(&[custom.clone(), game.clone()], false).unwrap();
        assert_eq!(s.count, 1);
        assert!(s.custom.is_some());
        assert_eq!(total(&[custom.clone(), game.clone()], false, false), 1);
        assert_eq!(total(&[game, custom], false, false), 1);
    }

    #[test]
    fn same_application_or_same_name_counts_once() {
        let game = act(K::Playing, "VALORANT", Some("1"), None);
        let same_app = act(K::Playing, "VALORANT RPC", Some("1"), None);
        let same_name = act(K::Playing, "VALORANT", None, None);
        let other_case = act(K::Playing, "valorant", None, None);
        let spotify = act(K::Listening, "Spotify", None, Some("Track"));
        assert_eq!(total(&[game.clone(), same_app, same_name], false, false), 1);
        assert_eq!(total(&[game.clone(), other_case], false, false), 2);
        assert_eq!(total(&[game, spotify], false, false), 2);
    }

    #[test]
    fn missing_application_ids_do_not_merge_different_names() {
        let a = act(K::Playing, "Minecraft", None, None);
        let b = act(K::Playing, "Terraria", None, None);
        assert_eq!(total(&[a, b], false, false), 2);
    }

    #[test]
    fn voice_channel_adds_one() {
        let game = act(K::Playing, "VALORANT", Some("1"), None);
        assert_eq!(total(std::slice::from_ref(&game), false, true), 2);
        assert_eq!(total(&[], false, true), 1);
    }

    #[test]
    fn go_live_replaces_the_streamed_game() {
        let custom = act(K::Custom, "Custom Status", None, Some("hi"));
        let game = act(K::Playing, "VALORANT", Some("1"), None);
        let spotify = act(K::Listening, "Spotify", None, Some("Track"));
        let s = SubText::of(&[custom.clone(), game.clone()], true).unwrap();
        assert_eq!(s.count, 0);
        assert_eq!(s.main.map(|m| m.0.to_string()).as_deref(), Some("VALORANT"));
        assert_eq!(total(&[custom, game.clone()], true, true), 1);
        assert_eq!(total(&[game, spotify], true, true), 2);
    }
}
