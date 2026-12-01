use gpui::{AnyElement, Div, Entity, SharedString, div, prelude::*};

use phoenix_backend::types::presence::{Activity, ActivityKind};
use phoenix_host::AppHost;
use phoenix_model::{Channel, Id};
use phoenix_theme::{c, generated::idx, profile_theme, tok, z};

pub const ACTIVITY_TAB: u8 = 0;
pub const PROVISIONAL_ARTICLE: &str = "29667419799063";
const PEEK: f32 = 8.;
const LIFT: f32 = 2.;

pub trait DmPanelHost: AppHost {
    fn group_dm(&self, channel: Id) -> bool;
    fn friend_nick(&self, user: Id) -> Option<SharedString>;
}

pub fn is_group_dm<H: DmPanelHost>(app: &H, channel: Id) -> bool {
    app.group_dm(channel)
}

pub fn friend_nickname<H: DmPanelHost>(app: &H, ch: &Channel) -> Option<SharedString> {
    if ch.guild.is_some() || app.group_dm(ch.id) {
        return None;
    }
    let peer = ch.voice_users.first()?;
    app.friend_nick(*peer).filter(|n| !n.is_empty())
}

pub fn channel_name<H: DmPanelHost>(app: &H, ch: &Channel) -> SharedString {
    friend_nickname(app, ch).unwrap_or_else(|| ch.name.clone())
}

pub fn peer<H: DmPanelHost>(app: &H) -> Option<Id> {
    let ch = app.selected_channel().and_then(|c| app.channel(c))?;
    if ch.guild.is_some() || ch.voice_users.len() != 1 || app.group_dm(ch.id) {
        return None;
    }
    ch.voice_users.first().copied()
}

pub fn provisional_article_url() -> String {
    format!("https://support.discord.com/hc/{}/articles/{PROVISIONAL_ARTICLE}", phoenix_i18n::locale().to_lowercase())
}

pub fn wrapped_lines(bio: &str, room: f32, width: impl Fn(&str) -> f32) -> usize {
    let space = width(" ");
    bio.lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let (mut rows, mut used) = (1, 0.);
            for w in l.split_whitespace() {
                let ww = width(w);
                let add = if used > 0. { space + ww } else { ww };
                if used > 0. && used + add > room {
                    rows += 1;
                    used = ww;
                } else {
                    used += add;
                }
            }
            rows
        })
        .sum()
}

pub fn hides_profile(blocked: bool, ignored: bool, revealed: bool) -> bool {
    (blocked || ignored) && !revealed
}

pub fn timer_text(secs: i64) -> String {
    let secs = secs.max(0);
    let (h, m, s) = (secs / 3600, secs / 60 % 60, secs % 60);
    if h > 0 { format!("{h}:{m:02}:{s:02}") } else { format!("{m}:{s:02}") }
}

pub fn timer_icon(a: &Activity) -> &'static str {
    if a.is_embedded() {
        return "apps";
    }
    match a.kind {
        ActivityKind::Listening => "music",
        ActivityKind::Watching => "tv",
        _ => "game-controller",
    }
}

pub fn live_activities(acts: &[Activity]) -> Vec<&Activity> {
    let mut out: Vec<&Activity> = Vec::new();
    for a in acts.iter().filter(|a| a.kind != ActivityKind::Custom) {
        let dup = out.iter().any(|b| {
            (a.application_id.is_some() && a.application_id == b.application_id) || (!a.name.is_empty() && a.name == b.name)
        });
        if !dup {
            out.push(a);
        }
    }
    out
}

pub fn overlay_card(id: impl Into<gpui::ElementId>) -> gpui::Stateful<Div> {
    div()
        .id(id)
        .relative()
        .flex()
        .flex_col()
        .flex_none()
        .rounded(z(8.))
        .overflow_hidden()
        .bg(c(tok(idx::USER_PROFILE_OVERLAY_BACKGROUND)))
        .when(profile_theme::is_light(), |d| d.border_1().border_color(c(tok(idx::BORDER_MUTED))))
}

pub fn stack<H: AppHost>(cards: Vec<AnyElement>, uid: Id, e: Entity<H>) -> Option<Div> {
    let many = cards.len() > 1;
    let first = cards.into_iter().next()?;
    let group = "dm-panel-activity-stack";
    let back = many.then(|| {
        let e = e.clone();
        div()
            .id(("dm-panel-activity-more", uid.0))
            .group("dm-panel-activity-more")
            .absolute()
            .left_0()
            .right_0()
            .bottom(z(-PEEK))
            .h(z(PEEK))
            .px(z(8.))
            .overflow_hidden()
            .cursor_pointer()
            .group_hover(group, |s| s.h(z(PEEK + 2. * LIFT)).bottom(z(-PEEK - LIFT)))
            .on_click(move |_, _, cx| e.update(cx, |a, cx| a.open_profile_modal_at(uid, ACTIVITY_TAB, cx)))
            .child(
                div()
                    .absolute()
                    .left(z(8.))
                    .right(z(8.))
                    .bottom_0()
                    .h(z(2. * (PEEK + 2. * LIFT)))
                    .rounded(z(8.))
                    .bg(c(tok(idx::USER_PROFILE_OVERLAY_BACKGROUND)))
                    .when(profile_theme::is_light(), |d| d.border_1().border_color(c(tok(idx::BORDER_MUTED))))
                    .group_hover("dm-panel-activity-more", |s| s.bg(c(tok(idx::USER_PROFILE_OVERLAY_BACKGROUND_HOVER)))),
            )
    });
    Some(
        div().relative().when(many, |d| d.pb(z(PEEK))).child(
            div()
                .group(group)
                .relative()
                .children(back)
                .child(
                    div()
                        .relative()
                        .when(many, |d| d.rounded(z(8.)).shadow(crate::toolbar::shadow_low()).group_hover(group, |s| s.top(z(-LIFT))))
                        .child(first),
                ),
        ),
    )
}

pub fn game_request_text(name: &str, game: &str) -> (SharedString, Vec<std::ops::Range<usize>>) {
    let friend = phoenix_i18n::t!("dm_panel.game_friend");
    let body = phoenix_i18n::t!("dm_panel.game_request", name = name.to_string(), friend = friend.to_string(), app = game.to_string());
    let mut bold: Vec<_> = [name, friend.as_ref(), game].iter().filter_map(|n| phoenix_modals_ui::channel_perms::bold_range(&body, n)).collect();
    bold.sort_by_key(|r| r.start);
    bold.dedup_by(|b, a| b.start < a.end);
    (body, bold)
}

pub fn sentence_words(body: &str, bold: &[std::ops::Range<usize>]) -> Vec<(usize, String, bool, bool)> {
    let mut out = Vec::new();
    let mut start = None;
    for (ix, ch) in body.char_indices().chain(std::iter::once((body.len(), ' '))) {
        let cut = ch == ' ' || bold.iter().any(|r| r.end == ix || (r.start == ix && ix > 0));
        if cut && let Some(st) = start.take() {
            let strong = bold.iter().any(|r| r.start <= st && st < r.end);
            out.push((st, body[st..ix].to_string(), strong, ch == ' '));
        }
        if ch != ' ' && start.is_none() {
            start = Some(ix);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn game_request_bolds_the_name_the_label_and_the_game() {
        let (body, bold) = game_request_text("Wumpus", "Ferris Quest");
        assert_eq!(body.as_ref(), "Wumpus sent you a Game Friend request from Ferris Quest.");
        let parts: Vec<&str> = bold.iter().map(|r| &body[r.clone()]).collect();
        assert_eq!(parts, ["Wumpus", "Game Friend", "Ferris Quest"]);
    }

    #[test]
    fn game_request_words_keep_bold_runs_and_glue_the_full_stop() {
        let (body, bold) = game_request_text("Wumpus", "Ferris Quest");
        let words = sentence_words(&body, &bold);
        let strong: Vec<&str> = words.iter().filter(|w| w.2).map(|w| w.1.as_str()).collect();
        assert_eq!(strong, ["Wumpus", "Game", "Friend", "Ferris", "Quest"]);
        let tail: Vec<(&str, bool)> = words.iter().rev().take(2).map(|w| (w.1.as_str(), w.3)).collect();
        assert_eq!(tail, [(".", true), ("Quest", false)]);
    }

    fn act(kind: ActivityKind, name: &str, app: Option<&str>) -> Activity {
        Activity {
            kind,
            name: name.to_string().into(),
            details: None,
            state: None,
            emoji: None,
            url: None,
            display_type: None,
            image: None,
            start: None,
            application_id: app.map(|a| a.to_string().into()),
            party: None,
            platform: None,
            flags: 0,
        }
    }

    #[test]
    fn full_bio_link_needs_more_than_three_wrapped_lines() {
        let w = |s: &str| s.chars().count() as f32 * 10.;
        assert_eq!(wrapped_lines("Il y'a des hauts et des bas.", 268., w), 2);
        assert_eq!(wrapped_lines("a\nb\n\nc", 268., w), 3);
        assert_eq!(wrapped_lines("a\nb\nc\nd", 268., w), 4);
        assert_eq!(wrapped_lines(&"mot ".repeat(30), 100., w), 15);
    }

    #[test]
    fn the_timer_reads_like_the_client() {
        assert_eq!(timer_text(5), "0:05");
        assert_eq!(timer_text(754), "12:34");
        assert_eq!(timer_text(3600 + 2 * 60 + 3), "1:02:03");
        assert_eq!(timer_text(-4), "0:00");
    }

    #[test]
    fn blocked_and_ignored_profiles_stay_hidden_until_revealed() {
        assert!(hides_profile(true, false, false));
        assert!(hides_profile(false, true, false));
        assert!(!hides_profile(true, false, true));
        assert!(!hides_profile(false, false, false));
    }

    #[test]
    fn live_cards_skip_custom_status_and_duplicates() {
        let acts = vec![
            act(ActivityKind::Custom, "Custom Status", None),
            act(ActivityKind::Playing, "Game", Some("1")),
            act(ActivityKind::Playing, "Game again", Some("1")),
            act(ActivityKind::Listening, "Spotify", None),
            act(ActivityKind::Listening, "Spotify", None),
        ];
        let live = live_activities(&acts);
        assert_eq!(live.iter().map(|a| a.name.as_ref()).collect::<Vec<_>>(), ["Game", "Spotify"]);
    }
}
