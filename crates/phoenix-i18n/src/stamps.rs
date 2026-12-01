use chrono::{Local, TimeZone};
use gpui::SharedString;

pub fn fixed_now() -> Option<i64> {
    std::env::var("PHX_FIXED_NOW").ok()?.parse().ok()
}

pub fn format_time_full(ts: i64) -> SharedString {
    let Some(dt) = Local.timestamp_opt(ts, 0).single() else { return "".into() };
    let now = fixed_now().and_then(|t| Local.timestamp_opt(t, 0).single()).unwrap_or_else(Local::now);
    crate::calendar(dt, now)
}

pub fn format_time_short(ts: i64) -> SharedString {
    Local
        .timestamp_opt(ts, 0)
        .single()
        .map(|d| crate::clock(d).into())
        .unwrap_or_default()
}

pub fn format_day(ts: i64) -> SharedString {
    Local
        .timestamp_opt(ts, 0)
        .single()
        .map(|d| crate::long_date(d.date_naive()).into())
        .unwrap_or_default()
}
