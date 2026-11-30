use phoenix_model::Id;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Messages,
    Forum,
    GuildEvents,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub channel: Id,
    pub guild: Option<Id>,
    pub kind: Kind,
    pub oldest_read: Id,
    pub newest: Id,
    pub mentions: u32,
    pub sort: u8,
}
