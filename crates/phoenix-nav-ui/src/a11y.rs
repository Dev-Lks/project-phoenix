use gpui::SharedString;

use crate::rail::MediaState;

fn plural(one: &'static str, other: &'static str, n: u32) -> &'static str {
    if n == 1 { one } else { other }
}

pub fn guild(name: &str, mentions: u32, unread: bool, media: MediaState) -> SharedString {
    let mut label = if mentions > 0 {
        phoenix_i18n::t!(plural("a11y.guild_mentions_one", "a11y.guild_mentions_other", mentions), n = mentions, name = name).to_string()
    } else if unread {
        phoenix_i18n::t!("a11y.guild_unread", name = name).to_string()
    } else {
        name.to_string()
    };
    let flags = [
        (media.active_event, "a11y.media_event"),
        (media.live_stage, "a11y.media_stage"),
        (media.screenshare, "a11y.media_screenshare"),
        (media.video, "a11y.media_video"),
        (media.audio, "a11y.media_voice"),
        (media.activity, "a11y.media_activity"),
    ];
    let parts: Vec<String> = flags.iter().filter(|(on, _)| *on).map(|(_, k)| phoenix_i18n::t!(*k).to_string()).collect();
    if !parts.is_empty() {
        label.push_str(", ");
        label.push_str(&parts.join(" "));
    }
    label.into()
}

pub fn folder(name: &str, mentions: u32) -> SharedString {
    let label = match mentions {
        0 => phoenix_i18n::t!("a11y.folder", name = name),
        1 => phoenix_i18n::t!("a11y.folder_mentions_one", name = name, n = mentions),
        _ => phoenix_i18n::t!("a11y.folder_mentions_other", name = name, n = mentions),
    };
    label.trim().to_string().into()
}

pub fn category(name: &str) -> SharedString {
    phoenix_i18n::t!("a11y.category", name = name)
}
