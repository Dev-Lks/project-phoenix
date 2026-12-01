use gpui::Entity;
use gpui_component::input::InputState;
use phoenix_model::Id;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum InboxTab {
    Mentions,
    #[default]
    Unreads,
    Saved,
    Reminders,
    Scheduled,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModKind {
    Timeout(u64),
    Kick,
    Ban(u32),
}

#[derive(Clone, Copy, Debug)]
pub struct ModDialog {
    pub guild: Id,
    pub user: Id,
    pub kind: ModKind,
    pub ban_reason: Option<usize>,
    pub open_select: Option<u8>,
}

pub struct GroupDmPicker {
    pub search: Option<Entity<InputState>>,
    pub picked: Vec<Id>,
    pub sending: bool,
    pub channel: Option<Id>,
    pub with: Vec<Id>,
    pub group: bool,
}
