use std::collections::HashMap;

use phoenix_model::{Id, Message, ThreadRef};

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

pub fn merge_live_tail<T>(page: &mut Vec<T>, live: Vec<T>, id: impl Fn(&T) -> Id) {
    let newest = page.iter().map(|m| id(m).0).max().unwrap_or(0);
    page.extend(live.into_iter().filter(|m| id(m).0 > newest));
}

pub fn attach_thread(msgs: &mut [Message], msg: Id, thread: ThreadRef) -> Option<usize> {
    let ix = msgs.iter().position(|m| m.id == msg)?;
    if msgs[ix].thread.is_none() {
        msgs[ix].thread = Some(thread);
    }
    Some(ix)
}

#[cfg(test)]
mod live_tail_tests {
    use super::*;

    #[test]
    fn keeps_messages_sent_after_the_page_was_requested() {
        let mut page = Vec::<u64>::new();
        merge_live_tail(&mut page, vec![7], |m| Id(*m));
        assert_eq!(page, vec![7]);
    }

    #[test]
    fn drops_live_messages_already_in_the_page() {
        let mut page = vec![3, 5];
        merge_live_tail(&mut page, vec![5, 9], |m| Id(*m));
        assert_eq!(page, vec![3, 5, 9]);
    }

    #[test]
    fn attaches_new_thread_under_its_source_message() {
        let mut msgs = vec![Message { id: Id(1), ..Default::default() }, Message { id: Id(2), ..Default::default() }];
        let ix = attach_thread(&mut msgs, Id(2), ThreadRef { id: Id(2), name: "Plan".into(), message_count: 0 });
        assert_eq!(ix, Some(1));
        assert_eq!(msgs[1].thread.as_ref().map(|t| t.id), Some(Id(2)));
        assert!(msgs[0].thread.is_none());
        assert_eq!(attach_thread(&mut msgs, Id(9), ThreadRef { id: Id(9), name: "x".into(), message_count: 0 }), None);
    }
}
