use std::any::Any;
use std::cell::Cell;

pub type Visit = fn(&mut dyn FnMut(&mut dyn Any) -> bool);

thread_local! {
    static VISIT: Cell<Option<Visit>> = const { Cell::new(None) };
}

pub fn install(v: Visit) {
    VISIT.with(|c| c.set(Some(v)));
}

pub fn with<S: 'static, R>(f: impl FnOnce(&mut S) -> R) -> Option<R> {
    let visit = VISIT.with(Cell::get)?;
    let mut f = Some(f);
    let mut out = None;
    visit(&mut |a| match a.downcast_mut::<S>() {
        Some(s) => {
            if let Some(f) = f.take() {
                out = Some(f(s));
            }
            true
        }
        None => false,
    });
    out
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    thread_local! {
        static STATE: RefCell<(u8, String)> = RefCell::new((1, "a".into()));
    }

    fn visit(f: &mut dyn FnMut(&mut dyn std::any::Any) -> bool) {
        STATE.with(|s| {
            let mut s = s.borrow_mut();
            if !f(&mut s.0) {
                f(&mut s.1);
            }
        });
    }

    #[test]
    fn finds_the_state_by_type() {
        assert_eq!(super::with::<u8, _>(|n| *n), None);
        super::install(visit);
        assert_eq!(super::with::<String, _>(|s| s.clone()), Some("a".into()));
        super::with::<u8, _>(|n| *n += 1);
        assert_eq!(super::with::<u8, _>(|n| *n), Some(2));
        assert_eq!(super::with::<u32, _>(|n| *n), None);
    }
}
