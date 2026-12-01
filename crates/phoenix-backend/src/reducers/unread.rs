use std::collections::HashMap;

use phoenix_model::{Id, Message};

pub fn call_voice_state(calls: &mut HashMap<Id, Vec<Id>>, dm: Option<Id>, user: Id) {
    for users in calls.values_mut() {
        users.retain(|u| *u != user);
    }
    calls.retain(|_, users| !users.is_empty());
    if let Some(c) = dm {
        calls.entry(c).or_default().push(user);
    }
}

pub fn first_unread(msgs: &[Message], last: Id, me: Id) -> Option<Id> {
    msgs.iter().find(|m| m.id > last && m.author != me).map(|m| m.id)
}
