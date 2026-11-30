use std::{cell::RefCell, collections::HashMap, rc::Rc};

use gpui::{Context, SharedString};
use phoenix_api::rest::guild_manage::AdminCall;
use serde_json::Value;

use crate::{app::PhoenixApp, ui::modals::settings_layout::BarText};

#[derive(Default)]
struct Batch {
    left: usize,
    replies: Vec<Value>,
    error: Option<SharedString>,
}

thread_local! {
    static SAVES: RefCell<HashMap<String, Batch>> = RefCell::new(HashMap::new());
}

pub fn saving(key: &str) -> bool {
    SAVES.with(|m| m.borrow().get(key).is_some_and(|b| b.left > 0))
}

pub fn error(key: &str) -> Option<SharedString> {
    SAVES.with(|m| m.borrow().get(key).and_then(|b| b.error.clone()))
}

pub fn clear(key: &str) {
    SAVES.with(|m| {
        m.borrow_mut().remove(key);
    });
}

pub fn bar_text(key: &str) -> BarText {
    BarText {
        error: error(key),
        save_disabled: saving(key),
        ..Default::default()
    }
}

pub fn begin(key: &str, n: usize) -> bool {
    SAVES.with(|m| {
        let mut m = m.borrow_mut();
        if m.get(key).is_some_and(|b| b.left > 0) {
            return false;
        }
        m.insert(
            key.to_owned(),
            Batch {
                left: n,
                replies: vec![Value::Null; n],
                error: None,
            },
        );
        true
    })
}

pub fn reply(
    key: &str,
    index: usize,
    r: Result<Value, String>,
) -> Option<Result<Vec<Value>, SharedString>> {
    SAVES.with(|m| {
        let mut m = m.borrow_mut();
        let b = m.get_mut(key)?;
        if b.left == 0 {
            return None;
        }
        b.left -= 1;
        match r {
            Ok(v) => {
                if let Some(slot) = b.replies.get_mut(index) {
                    *slot = v;
                }
            }
            Err(e) => {
                if b.error.is_none() {
                    b.error = Some(e.into());
                }
            }
        }
        if b.left > 0 {
            return None;
        }
        match b.error.clone() {
            Some(e) => {
                b.replies.clear();
                Some(Err(e))
            }
            None => {
                let out = std::mem::take(&mut b.replies);
                m.remove(key);
                Some(Ok(out))
            }
        }
    })
}

pub type Done = Box<dyn FnOnce(&mut PhoenixApp, Vec<Value>, &mut Context<PhoenixApp>)>;

pub fn commit(
    app: &mut PhoenixApp,
    key: &str,
    calls: Vec<AdminCall>,
    done: impl FnOnce(&mut PhoenixApp, Vec<Value>, &mut Context<PhoenixApp>) + 'static,
    cx: &mut Context<PhoenixApp>,
) {
    if calls.is_empty() {
        clear(key);
        done(app, Vec::new(), cx);
        cx.notify();
        return;
    }
    if !begin(key, calls.len()) {
        return;
    }
    let done: Rc<RefCell<Option<Done>>> = Rc::new(RefCell::new(Some(Box::new(done))));
    for (i, call) in calls.into_iter().enumerate() {
        let key = key.to_owned();
        let done = done.clone();
        app.admin(call, cx, move |a, r, cx| {
            match reply(&key, i, r) {
                Some(Ok(v)) => {
                    if let Some(f) = done.borrow_mut().take() {
                        f(a, v, cx);
                    }
                }
                Some(Err(_)) => {
                    crate::ui::unsaved::block();
                }
                None => {}
            }
            cx.notify();
        });
    }
    cx.notify();
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn waits_for_every_reply_and_keeps_order() {
        let k = "t-order";
        assert!(begin(k, 2));
        assert!(saving(k));
        assert!(!begin(k, 1));
        assert_eq!(reply(k, 1, Ok(json!(2))), None);
        assert!(saving(k));
        assert_eq!(
            reply(k, 0, Ok(json!(1))),
            Some(Ok(vec![json!(1), json!(2)]))
        );
        assert!(!saving(k));
        assert_eq!(error(k), None);
    }

    #[test]
    fn failure_keeps_the_error_until_cleared() {
        let k = "t-fail";
        assert!(begin(k, 2));
        assert_eq!(reply(k, 0, Err("Missing Permissions".into())), None);
        assert_eq!(
            reply(k, 1, Ok(json!({}))),
            Some(Err("Missing Permissions".into()))
        );
        assert!(!saving(k));
        assert_eq!(bar_text(k).error.as_deref(), Some("Missing Permissions"));
        assert!(begin(k, 1));
        assert_eq!(error(k), None);
        assert_eq!(reply(k, 0, Ok(json!(1))), Some(Ok(vec![json!(1)])));
        clear(k);
        assert_eq!(reply(k, 0, Ok(json!(1))), None);
    }

    #[test]
    fn late_replies_after_the_batch_are_ignored() {
        let k = "t-late";
        assert!(begin(k, 1));
        assert!(bar_text(k).save_disabled);
        assert_eq!(reply(k, 0, Err("x".into())), Some(Err("x".into())));
        assert_eq!(reply(k, 0, Ok(json!(1))), None);
    }
}
