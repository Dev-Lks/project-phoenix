use gpui::SharedString;
use phoenix_backend::types::presence::{Activity, ActivityKind};
use phoenix_model::Presence;

pub fn presence_label(p: Presence) -> SharedString {
    match p {
        Presence::Online => phoenix_i18n::t!("status.online"),
        Presence::Idle => phoenix_i18n::t!("status.idle"),
        Presence::Dnd => phoenix_i18n::t!("status.dnd"),
        Presence::Offline => phoenix_i18n::t!("status.invisible"),
    }
}

pub fn status_line(presence: Presence, custom: Option<&SharedString>, activities: Option<&[Activity]>) -> SharedString {
    let act = activities.and_then(|v| v.iter().find(|a| a.kind == ActivityKind::Custom));
    match (custom, act) {
        (Some(c), Some(a)) if a.state.as_ref() == Some(c) => a.headline(),
        (Some(c), _) => c.clone(),
        (None, Some(a)) if a.state.is_none() => a.headline(),
        _ => presence_label(presence),
    }
}
