use gpui::{Entity, SharedString, Subscription};
use gpui_component::input::InputState;
use phoenix_model::{Id, Message};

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

pub struct SchedEdit {
    pub id: Id,
    pub flags: u64,
    pub input: Entity<InputState>,
    _sub: Subscription,
}

impl SchedEdit {
    pub fn new(id: Id, flags: u64, input: Entity<InputState>, sub: Subscription) -> Self {
        Self { id, flags, input, _sub: sub }
    }
}

pub struct UnreadCard {
    pub entry: crate::inbox_unreads::Entry,
    pub msgs: Vec<Message>,
    pub more: bool,
    pub loaded: bool,
    pub error: Option<SharedString>,
    pub collapsed: bool,
}

pub struct InboxState {
    pub open: bool,
    pub tab: InboxTab,
    pub mentions: Vec<Message>,
    pub saved: Vec<Message>,
    pub scheduled: Vec<Message>,
    pub sched_edit: Option<SchedEdit>,
    pub loading: bool,
    pub reached_end: bool,
    pub filter_menu: bool,
    pub this_server: bool,
    pub everyone: bool,
    pub roles: bool,
    pub unreads: Vec<UnreadCard>,
    pub unreads_loading: bool,
    pub unreads_gen: u64,
}

impl Default for InboxState {
    fn default() -> Self {
        Self {
            open: false,
            tab: InboxTab::default(),
            mentions: Vec::new(),
            saved: Vec::new(),
            scheduled: Vec::new(),
            sched_edit: None,
            loading: false,
            reached_end: false,
            filter_menu: false,
            this_server: false,
            everyone: true,
            roles: true,
            unreads: Vec::new(),
            unreads_loading: false,
            unreads_gen: 0,
        }
    }
}
