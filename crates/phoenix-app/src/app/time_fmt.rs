use chrono::{Local, TimeZone};
use gpui::SharedString;

pub fn format_time_full(ts: i64) -> SharedString {
    let Some(dt) = Local.timestamp_opt(ts, 0).single() else { return "".into() };
    let now = crate::mock::fixed_now().and_then(|t| Local.timestamp_opt(t, 0).single()).unwrap_or_else(Local::now);
    crate::i18n::calendar(dt, now)
}

pub(crate) fn format_time_short(ts: i64) -> SharedString {
    Local
        .timestamp_opt(ts, 0)
        .single()
        .map(|d| crate::i18n::clock(d).into())
        .unwrap_or_default()
}

pub(crate) fn format_day(ts: i64) -> SharedString {
    Local
        .timestamp_opt(ts, 0)
        .single()
        .map(|d| crate::i18n::long_date(d.date_naive()).into())
        .unwrap_or_default()
}
