use std::{
    cell::RefCell,
    collections::HashMap,
    panic::Location,
    sync::OnceLock,
    time::{Duration, Instant},
};

static ENABLED: OnceLock<bool> = OnceLock::new();

pub(crate) fn enabled() -> bool {
    *ENABLED.get_or_init(|| std::env::var_os("PHX_FRAME_TRACE").is_some())
}

#[derive(Default)]
struct State {
    since: Option<Instant>,
    last_frame: Option<Instant>,
    frames: u32,
    causes: HashMap<&'static Location<'static>, u32>,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State::default());
}

pub(crate) fn cause(location: &'static Location<'static>) {
    if !enabled() {
        return;
    }
    STATE.with(|s| *s.borrow_mut().causes.entry(location).or_default() += 1);
}

pub(crate) fn frame() {
    if !enabled() {
        return;
    }
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        let now = Instant::now();
        if let Some(last) = s.last_frame
            && now.duration_since(last) >= Duration::from_secs(2)
        {
            eprintln!("[frame-trace] idle {:.1}s", now.duration_since(last).as_secs_f32());
        }
        s.last_frame = Some(now);
        s.frames += 1;
        let since = *s.since.get_or_insert(now);
        if now.duration_since(since) < Duration::from_secs(1) {
            return;
        }
        let mut causes: Vec<_> = s.causes.drain().collect();
        causes.sort_by(|a, b| b.1.cmp(&a.1));
        let list = causes
            .iter()
            .take(12)
            .map(|(l, n)| format!("{}:{}={n}", l.file(), l.line()))
            .collect::<Vec<_>>()
            .join(" ");
        eprintln!(
            "[frame-trace] {} frames in {:.2}s | {list}",
            s.frames,
            now.duration_since(since).as_secs_f32()
        );
        s.frames = 0;
        s.since = Some(now);
    });
}
