use std::cell::RefCell;
use std::collections::HashSet;

use phoenix_model::Id;

thread_local! {
    static NET: RefCell<HashSet<Id>> = RefCell::default();
}

pub fn is_net(user: Id) -> bool {
    NET.with(|n| n.borrow().contains(&user))
}

pub fn forget(user: Id) {
    NET.with(|n| n.borrow_mut().remove(&user));
}

pub fn remove(user: Id) -> bool {
    NET.with(|n| n.borrow_mut().remove(&user))
}

pub fn insert(user: Id) {
    NET.with(|n| n.borrow_mut().insert(user));
}

pub fn all() -> Vec<Id> {
    NET.with(|n| n.borrow().iter().copied().collect())
}

pub fn drain() -> Vec<Id> {
    NET.with(|n| n.borrow_mut().drain().collect())
}
