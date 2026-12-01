#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum InboxTab {
    Mentions,
    #[default]
    Unreads,
    Saved,
    Reminders,
    Scheduled,
}
