#[cfg(unix)]
pub mod tools;
#[cfg(unix)]
pub mod transport;

use std::sync::Mutex;
use std::time::Instant;

pub use phoenix_api::rest::guard::AUTOMATION_ENV;

pub fn enabled() -> bool {
    phoenix_api::rest::guard::automation_session()
}

thread_local! {
    static TEXTS: std::cell::RefCell<std::collections::HashMap<String, String>> = std::cell::RefCell::new(std::collections::HashMap::new());
}

pub use phoenix_ui_kit::tag::{Tag, tags};

pub fn note_text(id: &str, text: &str) {
    TEXTS.with(|t| t.borrow_mut().insert(id.to_owned(), text.to_owned()));
}

pub fn text_of(id: &str) -> Option<String> {
    TEXTS.with(|t| t.borrow().get(id).cloned())
}

const FRAMES_KEPT: usize = 120;

static FRAMES: Mutex<Vec<Instant>> = Mutex::new(Vec::new());

pub fn frame() {
    if !enabled() {
        return;
    }
    phoenix_ui_kit::tag::clear();
    TEXTS.with(|t| t.borrow_mut().clear());
    let mut f = FRAMES.lock().unwrap_or_else(|e| e.into_inner());
    if f.len() >= FRAMES_KEPT {
        f.remove(0);
    }
    f.push(Instant::now());
}

pub fn frame_stats() -> (Option<f64>, Option<f64>) {
    let f = FRAMES.lock().unwrap_or_else(|e| e.into_inner());
    let recent: Vec<&Instant> = f.iter().filter(|t| t.elapsed().as_secs_f64() < 2.).collect();
    let (Some(first), Some(last)) = (recent.first(), recent.last()) else { return (None, None) };
    let span = last.duration_since(**first).as_secs_f64();
    if recent.len() < 2 || span <= 0. {
        return (None, None);
    }
    let gaps = (recent.len() - 1) as f64;
    (Some(gaps / span), Some(span * 1000. / gaps))
}

#[cfg(unix)]
pub fn serve_window(win: gpui::AnyWindowHandle, cx: &mut gpui::App) {
    let Some(app) = crate::shortcuts::main_app() else {
        tracing::warn!("automation: no main window to drive");
        return;
    };
    let server = match transport::start(&format!("phoenix-{}", std::process::id())) {
        Ok(s) => s,
        Err(e) => {
            tracing::warn!("automation server not started: {e}");
            return;
        }
    };
    let ctx = tools::Ctx { win, app, offline: false };
    cx.spawn(async move |cx| {
        let tick = std::time::Duration::from_millis(25);
        loop {
            let Some(req) = server.try_next() else {
                cx.background_executor().timer(tick).await;
                continue;
            };
            let plan = cx.update(|cx| tools::plan(&ctx, &req.tool, &req.args, cx));
            match plan {
                Ok(tools::Outcome::Done(v)) => req.reply(Ok(v)),
                Ok(tools::Outcome::Steps(steps, v)) => {
                    for step in steps {
                        cx.update(|cx| tools::apply(&ctx, step, cx));
                        cx.background_executor().timer(std::time::Duration::from_millis(16)).await;
                    }
                    cx.background_executor().timer(std::time::Duration::from_millis(120)).await;
                    req.reply(Ok(v));
                }
                Ok(tools::Outcome::Screenshot(_)) => {
                    req.reply(Err("screenshots need the offscreen host (example automation_host), the on-screen window cannot be read back".into()))
                }
                Err(e) => req.reply(Err(e)),
            }
        }
    })
    .detach();
}

#[cfg(not(unix))]
pub fn serve_window(_: gpui::AnyWindowHandle, _: &mut gpui::App) {
    tracing::warn!("automation is only available on Unix for now");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn automation_stays_off_without_the_variable() {
        if std::env::var_os(AUTOMATION_ENV).is_none() {
            assert!(!enabled());
            frame();
            assert_eq!(frame_stats(), (None, None));
        }
    }
}
