use std::sync::atomic::{AtomicBool, Ordering};

static FORBIDDEN: AtomicBool = AtomicBool::new(false);

pub fn forbid_devices() {
    FORBIDDEN.store(true, Ordering::SeqCst);
}

pub fn devices_allowed() -> bool {
    !FORBIDDEN.load(Ordering::SeqCst)
}
