use std::cell::RefCell;

use phoenix_model::{Id, Message};

thread_local! {
    static LIST: RefCell<Vec<Message>> = const { RefCell::new(Vec::new()) };
}

pub fn list() -> Vec<Message> {
    LIST.with(|l| l.borrow().clone())
}

pub fn set(m: Vec<Message>) {
    LIST.with(|l| *l.borrow_mut() = m);
}

pub fn forget(msg: Id) {
    LIST.with(|l| l.borrow_mut().retain(|m| m.id != msg));
}
