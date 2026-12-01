use std::collections::HashMap;

use phoenix_model::{Channel, Guild, Id, Member, Message, Presence, Role, User};
use phoenix_text::richtext::RenderedMessage;

#[derive(Default)]
pub struct ChannelMessages {
    pub msgs: Vec<Message>,
    pub rendered: Vec<RenderedMessage>,
    pub loading: bool,
    pub loaded_once: bool,
    pub reached_start: bool,
    pub detached: bool,
    pub last_used: u64,
}

impl ChannelMessages {
    pub fn index_of(&self, id: Id) -> Option<usize> {
        match self.msgs.binary_search_by_key(&id.0, |m| m.id.0) {
            Ok(i) if self.msgs[i].id == id => Some(i),
            _ => self.msgs.iter().rposition(|m| m.id == id),
        }
    }
}

pub struct Store {
    pub me: User,
    pub users: HashMap<Id, User>,
    pub guilds: Vec<Guild>,
    pub channels: HashMap<Id, Channel>,
    pub guild_channels: HashMap<Id, Vec<Id>>,
    pub dms: Vec<Id>,
    pub roles: HashMap<Id, Vec<Role>>,
    pub members: HashMap<Id, Vec<Member>>,
    pub presences: HashMap<Id, Presence>,
    pub messages: HashMap<Id, ChannelMessages>,
}

impl Store {
    pub fn new(me: User) -> Self {
        Self {
            me,
            users: HashMap::new(),
            guilds: Vec::new(),
            channels: HashMap::new(),
            guild_channels: HashMap::new(),
            dms: Vec::new(),
            roles: HashMap::new(),
            members: HashMap::new(),
            presences: HashMap::new(),
            messages: HashMap::new(),
        }
    }
}
