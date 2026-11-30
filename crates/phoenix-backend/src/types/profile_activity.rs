use gpui::SharedString;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RecentGame {
    pub app_id: u64,
    pub name: SharedString,
    pub icon: Option<SharedString>,
    pub ended_at: i64,
    pub created: i64,
    pub first_time: bool,
    pub streak_days: Option<u64>,
}
