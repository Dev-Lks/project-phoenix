use std::collections::HashMap;

use phoenix_model::Id;

use crate::history::ChannelMessages;

const MAX_CACHED_CHANNELS: usize = 32;
pub const MAX_BG_CHANNEL_MSGS: usize = 200;
const FULL_HISTORY_CHANNELS: usize = 8;

pub fn trim(messages: &mut HashMap<Id, ChannelMessages>, current: Id) {
    if messages.len() > MAX_CACHED_CHANNELS {
        let evict = messages
            .iter()
            .filter(|(k, e)| **k != current && !e.loading)
            .min_by_key(|(_, e)| e.last_used)
            .map(|(k, _)| *k);
        if let Some(old) = evict {
            messages.remove(&old);
        }
    }
    trim_old_histories(messages, current);
}

fn trim_old_histories(messages: &mut HashMap<Id, ChannelMessages>, current: Id) {
    let mut recent: Vec<u64> = messages.iter().filter(|(k, _)| **k != current).map(|(_, e)| e.last_used).collect();
    if recent.len() <= FULL_HISTORY_CHANNELS {
        return;
    }
    recent.sort_unstable_by_key(|u| std::cmp::Reverse(*u));
    let cutoff = recent[FULL_HISTORY_CHANNELS - 1];
    for (k, e) in messages.iter_mut() {
        if *k == current || e.last_used >= cutoff || e.loading || e.detached || e.msgs.len() <= MAX_BG_CHANNEL_MSGS {
            continue;
        }
        let drop_n = e.msgs.len() - MAX_BG_CHANNEL_MSGS;
        e.msgs.drain(..drop_n);
        e.rendered.drain(..drop_n.min(e.rendered.len()));
        e.msgs.shrink_to_fit();
        e.rendered.shrink_to_fit();
        e.reached_start = false;
    }
}
