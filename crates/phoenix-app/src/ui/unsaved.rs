use std::{
    cell::RefCell,
    time::{Duration, Instant},
};

use gpui::{
    AnimationExt, AnyElement, Hsla, IntoElement, ParentElement, Rgba, SharedString, Styled, div,
};

use crate::theme::{c, generated::idx, tok, z};

pub const EMPHASIS: Duration = Duration::from_millis(1000);
pub const COLOR_FADE: Duration = Duration::from_millis(200);
pub const SHAKE: Duration = Duration::from_millis(300);
pub const SHAKE_INTENSITY: f32 = 1.4;
pub const SLIDE: Duration = Duration::from_millis(200);

#[derive(Default)]
struct Guard {
    present: bool,
    seen: bool,
    shown: Option<Instant>,
    hidden: Option<Instant>,
    emphasis: Option<Instant>,
    serial: usize,
    message: Option<SharedString>,
}

thread_local! {
    static GUARD: RefCell<Guard> = RefCell::new(Guard::default());
}

fn with<R>(f: impl FnOnce(&mut Guard) -> R) -> R {
    GUARD.with(|g| f(&mut g.borrow_mut()))
}

pub fn mark(message: SharedString) {
    with(|g| {
        if !g.present && !g.seen {
            g.shown = Some(Instant::now());
            g.hidden = None;
            g.serial += 1;
        }
        g.seen = true;
        g.message = Some(message);
    })
}

pub fn end() {
    with(|g| {
        let on = std::mem::take(&mut g.seen);
        if !on && g.present {
            g.hidden = Some(Instant::now());
            g.emphasis = None;
            g.serial += 1;
        }
        g.present = on;
    })
}

pub fn clear() {
    with(|g| {
        *g = Guard {
            serial: g.serial + 1,
            ..Guard::default()
        }
    })
}

pub fn block() -> bool {
    with(|g| {
        if g.present {
            g.emphasis = Some(Instant::now());
            g.serial += 1;
        }
        g.present
    })
}

#[cfg(test)]
fn emphasized_at(now: Instant) -> bool {
    with(|g| g.present && g.emphasis.is_some_and(|t| now.duration_since(t) < EMPHASIS))
}

fn reduced() -> bool {
    crate::ui::settings::effects::reduced_motion()
}

pub fn shake_offset(frame: u32, intensity: f32) -> (f32, f32) {
    if frame.is_multiple_of(2) {
        return (0., 0.);
    }
    let dir = if (frame / 2).is_multiple_of(2) { 1. } else { -1. };
    let h = frame.wrapping_mul(2_654_435_761).rotate_left(13) as f32 / u32::MAX as f32;
    (dir * intensity, (h * 2. - 1.) * intensity)
}

pub fn emphasis_mix(elapsed: Duration) -> f32 {
    let fade = COLOR_FADE.as_secs_f32();
    let e = elapsed.as_secs_f32();
    let total = EMPHASIS.as_secs_f32();
    if e >= total + fade {
        0.
    } else if e >= total {
        1. - (e - total) / fade
    } else {
        (e / fade).min(1.)
    }
}

fn lerp(a: Hsla, b: Hsla, t: f32) -> Hsla {
    let (a, b): (Rgba, Rgba) = (a.into(), b.into());
    Rgba {
        r: a.r + (b.r - a.r) * t,
        g: a.g + (b.g - a.g) * t,
        b: a.b + (b.b - a.b) * t,
        a: a.a + (b.a - a.a) * t,
    }
    .into()
}

pub struct Palette {
    pub bg: Hsla,
    pub border: Hsla,
    pub text: Hsla,
}

pub fn palette(t: f32, critical_text: bool) -> Palette {
    let text = c(tok(if critical_text {
        idx::TEXT_FEEDBACK_CRITICAL
    } else {
        idx::WHITE
    }));
    Palette {
        bg: lerp(
            c(tok(idx::BACKGROUND_SURFACE_HIGHEST)),
            c(tok(idx::NOTICE_BACKGROUND_CRITICAL)),
            t,
        ),
        border: lerp(
            c(tok(idx::BORDER_SUBTLE)),
            c(tok(idx::BORDER_FEEDBACK_CRITICAL)),
            t,
        ),
        text: lerp(text, c(tok(idx::NOTICE_TEXT_CRITICAL)), t),
    }
}

pub type Paint = std::rc::Rc<dyn Fn(Palette) -> AnyElement>;

pub fn animate(paint: Paint, critical_text: bool) -> AnyElement {
    let (serial, shown, emphasis) = with(|g| (g.serial, g.shown, g.emphasis));
    let now = Instant::now();
    let slide = (!reduced())
        .then_some(shown)
        .flatten()
        .filter(|t| now.duration_since(*t) < SLIDE);
    let emphasis = emphasis.filter(|t| now.duration_since(*t) < EMPHASIS + COLOR_FADE);
    let reduced = reduced();
    match emphasis {
        Some(start) => {
            let span = EMPHASIS + COLOR_FADE;
            div()
                .relative()
                .with_animation(
                    ("unsaved-emphasis", serial),
                    gpui::Animation::new(span),
                    move |d, _| {
                        let el = start.elapsed();
                        let t = emphasis_mix(el);
                        let (x, y) = if reduced || el >= SHAKE {
                            (0., 0.)
                        } else {
                            shake_offset((el.as_millis() / 16) as u32, SHAKE_INTENSITY)
                        };
                        d.left(z(x))
                            .top(z(y))
                            .child(paint(palette(t, critical_text)))
                    },
                )
                .into_any_element()
        }
        None => match slide {
            Some(_) => div()
                .relative()
                .with_animation(
                    ("unsaved-enter", serial),
                    gpui::Animation::new(SLIDE).with_easing(gpui::ease_out_quint()),
                    move |d, t| {
                        d.top(z(80. * (1. - t)))
                            .opacity(t)
                            .child(paint(palette(0., critical_text)))
                    },
                )
                .into_any_element(),
            None => paint(palette(0., critical_text)),
        },
    }
}

pub fn ghost(
    paint_ghost: impl Fn(SharedString, Palette) -> AnyElement + 'static,
) -> Option<AnyElement> {
    let (serial, hidden, message) = with(|g| (g.serial, g.hidden, g.message.clone()));
    hidden.filter(|t| t.elapsed() < SLIDE)?;
    if reduced() {
        return None;
    }
    let message = message.unwrap_or_else(|| crate::t!("admin.unsaved"));
    Some(
        div()
            .relative()
            .with_animation(
                ("unsaved-leave", serial),
                gpui::Animation::new(SLIDE).with_easing(gpui::ease_in_out),
                move |d, t| {
                    d.top(z(80. * t))
                        .opacity(1. - t)
                        .child(paint_ghost(message.clone(), palette(0., false)))
                },
            )
            .into_any_element(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn block_only_when_present() {
        clear();
        assert!(!block());
        mark("x".into());
        end();
        assert!(block());
        assert!(emphasized_at(Instant::now()));
        end();
        assert!(!block());
        assert!(!emphasized_at(Instant::now()));
        clear();
    }

    #[test]
    fn emphasis_holds_one_second_then_fades() {
        assert_eq!(emphasis_mix(Duration::ZERO), 0.);
        assert_eq!(emphasis_mix(Duration::from_millis(200)), 1.);
        assert_eq!(emphasis_mix(Duration::from_millis(999)), 1.);
        assert!(emphasis_mix(Duration::from_millis(1100)) < 0.6);
        assert_eq!(emphasis_mix(Duration::from_millis(1300)), 0.);
    }

    #[test]
    fn shake_moves_on_odd_frames_within_intensity() {
        assert_eq!(shake_offset(0, 1.4), (0., 0.));
        let (x1, y1) = shake_offset(1, 1.4);
        let (x3, _) = shake_offset(3, 1.4);
        assert_eq!(x1.abs(), 1.4);
        assert_eq!(x1, -x3);
        assert!(y1.abs() <= 1.4);
    }
}
