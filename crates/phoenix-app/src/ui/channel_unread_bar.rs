use std::{
    cell::RefCell,
    time::{Duration, Instant},
};

use gpui::{Context, FontWeight, IntoElement, ParentElement, PresentTransitionExt, Styled, div, point, prelude::*, px};

use crate::app::{PhoenixApp, SidebarRow};
use crate::theme::{c, generated::idx, tok, z};

#[derive(Clone, Copy, PartialEq, Debug)]
enum Mode {
    Unread,
    Mentions(u32),
    Voice(u32),
}

type Bar = Option<(usize, Mode)>;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Place {
    Above,
    Visible,
    Below,
}

#[derive(Clone, Copy, Debug)]
struct Item {
    ix: usize,
    place: Place,
    unread: bool,
    mentions: u32,
}

const SPRING: gpui::SpringConfig = gpui::SpringConfig::new(300., 30., 1.);
const TRAVEL: f32 = 1.8;
const SLIDE_H: f32 = 26. + 4. + 8.;
const GONE_AFTER: Duration = Duration::from_millis(1000);
const JUMP_PAD: f32 = 8.;

#[derive(Default)]
struct Slot {
    shown: Bar,
    toggled: Option<Instant>,
    from: f32,
    animate: bool,
}

impl Slot {
    fn target(&self) -> f32 {
        if self.shown.is_some() { 0. } else { 1. }
    }

    fn hidden_at(&self, now: Instant) -> f32 {
        let Some(at) = self.toggled.filter(|_| self.animate) else {
            return self.target();
        };
        let t = now.saturating_duration_since(at).as_secs_f32();
        self.from + (self.target() - self.from) * gpui::spring_progress(SPRING, t)
    }

    fn update(&mut self, want: Bar, now: Instant, animate: bool) {
        if want.is_some() != self.shown.is_some() {
            self.from = self.hidden_at(now);
            self.toggled = Some(now);
            self.animate = animate;
        }
        self.shown = want;
    }

    fn gone(&self, now: Instant) -> bool {
        self.shown.is_none()
            && self
                .toggled
                .is_none_or(|at| !self.animate || now.saturating_duration_since(at) >= GONE_AFTER)
    }
}

thread_local! {
    static SLOTS: RefCell<(Option<crate::model::Id>, Slot, Slot)> = RefCell::new((None, Slot::default(), Slot::default()));
}

fn counts_as_unread(unread: bool, muted: bool, unreads_all: bool) -> bool {
    unread && !muted && unreads_all
}

fn counted_mentions(mentions: u32, muted: bool, hide_muted: bool) -> u32 {
    if muted && hide_muted { 0 } else { mentions }
}

fn bars(app: &PhoenixApp) -> Option<(Bar, Bar)> {
    let g = app
        .selected_guild
        .and_then(|g| app.guilds.iter().find(|x| x.id == g))?;
    if !g.community {
        return Some((None, None));
    }
    let list = &app.sidebar_list;
    let laid_out = list.item_is_above_viewport(0).is_some();
    if !laid_out {
        return None;
    }
    let hide_muted = app.nav.hide_muted.contains(&g.id);
    let mut items = Vec::new();
    let (mut voice_seen, mut voice_users, mut voice_ix) = (false, 0u32, None);
    for (r, row) in app.sidebar_rows.iter().enumerate() {
        let id = match *row {
            SidebarRow::Channel(id) | SidebarRow::Thread(id) => id,
            _ => continue,
        };
        let Some(ch) = app.channels.get(&id) else {
            continue;
        };
        let ix = r + 1;
        let vocal = matches!(
            ch.kind,
            crate::model::ChannelKind::Voice | crate::model::ChannelKind::Stage
        );
        let place = match (list.item_is_above_viewport(ix), list.bounds_for_item(ix)) {
            (Some(true), _) => Place::Above,
            (_, Some(b)) => {
                let vp = list.viewport_bounds();
                place_of(
                    f32::from(b.top()),
                    f32::from(b.bottom()),
                    f32::from(vp.top()),
                    f32::from(vp.bottom()),
                )
            }
            _ => Place::Below,
        };
        if vocal {
            voice_seen |= place == Place::Visible;
            if !ch.muted && !ch.voice_users.is_empty() {
                voice_users += ch.voice_users.len() as u32;
                voice_ix.get_or_insert(ix);
            }
            continue;
        }
        let unread = counts_as_unread(ch.unread, ch.muted, app.backend.unreads_all(id));
        let mentions = counted_mentions(ch.mentions, ch.muted, hide_muted);
        if unread || mentions > 0 {
            items.push(Item {
                ix,
                place,
                unread,
                mentions,
            });
        }
    }
    let voice = voice_ix.filter(|_| !voice_seen).map(|ix| (ix, voice_users));
    let out = pick(&items, voice);
    tracing::debug!(target: "phoenix::unread_bar", top = ?out.0, bottom = ?out.1);
    Some(out)
}

fn place_of(top: f32, bottom: f32, view_top: f32, view_bottom: f32) -> Place {
    if top < view_top {
        Place::Above
    } else if bottom > view_bottom {
        Place::Below
    } else {
        Place::Visible
    }
}

fn side(items: &[&Item], no_mention_seen: bool, no_unread_seen: bool, voice: Option<(usize, u32)>) -> Bar {
    let mentions: u32 = items.iter().map(|i| i.mentions).sum();
    if no_mention_seen && mentions > 0 {
        return items
            .iter()
            .find(|i| i.mentions > 0)
            .map(|i| (i.ix, Mode::Mentions(mentions)));
    }
    if let Some((ix, n)) = voice {
        return Some((ix, Mode::Voice(n)));
    }
    if no_unread_seen {
        return items
            .iter()
            .find(|i| i.unread)
            .map(|i| (i.ix, Mode::Unread));
    }
    None
}

fn pick(items: &[Item], voice: Option<(usize, u32)>) -> (Bar, Bar) {
    let no_unread_seen = !items.iter().any(|i| i.place == Place::Visible && i.unread);
    let no_mention_seen = !items
        .iter()
        .any(|i| i.place == Place::Visible && i.mentions > 0);
    let walk = no_unread_seen || no_mention_seen;
    let above: Vec<&Item> = items
        .iter()
        .rev()
        .filter(|i| i.place == Place::Above)
        .collect();
    let below: Vec<&Item> = items.iter().filter(|i| i.place == Place::Below).collect();
    let top = if walk { side(&above, no_mention_seen, no_unread_seen, None) } else { None };
    let bottom = if walk { side(&below, no_mention_seen, no_unread_seen, voice) } else { voice.map(|(ix, n)| (ix, Mode::Voice(n))) };
    let is_mention = |b: Bar| matches!(b, Some((_, Mode::Mentions(_))));
    let show_top = top.is_some() && (bottom.is_none() || (!is_mention(bottom) && is_mention(top)));
    let show_bottom = bottom.is_some() && (is_mention(bottom) || !show_top);
    (top.filter(|_| show_top), bottom.filter(|_| show_bottom))
}

pub fn render(app: &PhoenixApp, cx: &Context<PhoenixApp>) -> Vec<gpui::AnyElement> {
    let now = Instant::now();
    let animate =
        crate::media::emoji::window_focused() && !crate::ui::settings::effects::reduced_motion();
    let want = bars(app);
    let guild = app.selected_guild;
    let (top, bottom) = SLOTS.with_borrow_mut(|(g, top, bottom)| {
        if *g != guild {
            *g = guild;
            *top = Slot::default();
            *bottom = Slot::default();
        }
        if let Some((t, b)) = want {
            top.update(t, now, animate);
            bottom.update(b, now, animate);
        }
        let el = |s: &Slot, is_top: bool| {
            (!s.gone(now)).then(|| {
                (
                    s.shown,
                    s.toggled.filter(|_| s.animate),
                    s.from,
                    s.target(),
                    is_top,
                )
            })
        };
        (el(top, true), el(bottom, false))
    });
    let view = cx.entity_id();
    [top, bottom]
        .into_iter()
        .flatten()
        .map(|(shown, toggled, from, target, is_top)| {
            bar_el(app, shown, toggled, from, target, is_top, view)
        })
        .collect()
}

fn jump(list: &gpui::ListState, ix: usize, view: gpui::EntityId, window: &mut gpui::Window) {
    let vp = list.viewport_bounds();
    let reduced = crate::ui::settings::effects::reduced_motion();
    let Some(node) = list.bounds_for_item(ix).filter(|_| vp.size.height > px(0.)) else {
        list.scroll_to_reveal_item(ix);
        window.refresh();
        return;
    };
    let pad = f32::from(z(JUMP_PAD));
    let (top, bottom) = (
        f32::from(node.top() - vp.top()),
        f32::from(node.bottom() - vp.top()),
    );
    let h = f32::from(vp.size.height);
    let by = if top < pad {
        top - pad
    } else if bottom > h - pad {
        bottom - h + pad
    } else {
        return;
    };
    crate::ui::chat::page_scroll::animate_by(list, f64::from(by), view, window, reduced);
}

fn bar_el(
    app: &PhoenixApp,
    shown: Bar,
    toggled: Option<Instant>,
    from: f32,
    target: f32,
    top: bool,
    view: gpui::EntityId,
) -> gpui::AnyElement {
    let list = app.sidebar_list.clone();
    let travel = if top {
        -SLIDE_H * TRAVEL
    } else {
        SLIDE_H * TRAVEL
    };
    let transition = toggled.map(|at| {
        gpui::Transition::spring(SPRING)
            .start(at)
            .translate(
                point(px(0.), z(travel * from)),
                point(px(0.), z(travel * target)),
            )
            .keep_masks()
    });
    let still = toggled.is_none().then(|| z(travel * target));
    let mention = matches!(shown, Some((_, Mode::Mentions(_))));
    let voice = matches!(shown, Some((_, Mode::Voice(_))));
    let faces: Vec<crate::model::Id> = if voice {
        app.sidebar_rows
            .iter()
            .filter_map(|r| match *r {
                SidebarRow::Channel(id) => app.channels.get(&id),
                _ => None,
            })
            .filter(|ch| {
                !ch.muted
                    && matches!(ch.kind, crate::model::ChannelKind::Voice | crate::model::ChannelKind::Stage)
            })
            .flat_map(|ch| ch.voice_users.iter().copied())
            .take(4)
            .collect()
    } else {
        Vec::new()
    };
    let label = match shown {
        Some((_, Mode::Unread)) => Some(crate::t!("channels.unread_bar")),
        Some((_, Mode::Mentions(n))) => Some(crate::t!("channels.mentions_bar", n = n)),
        Some((_, Mode::Voice(n))) => Some(crate::t!("channels.voice_bar", n = n)),
        None => None,
    };
    let pill = div()
        .id(if top {
            "channels-unread-top"
        } else {
            "channels-unread-bottom"
        })
        .relative()
        .when_some(still, |d, y| d.top(y))
        .px(z(8.))
        .py(z(4.))
        .rounded(z(20.))
        .flex()
        .items_center()
        .justify_center()
        .gap(z(4.))
        .border_1()
        .map(|d| {
            if voice {
                d.bg(c(tok(idx::NOTICE_BACKGROUND_POSITIVE)))
                    .border_color(c(tok(idx::BORDER_NORMAL)))
                    .shadow(crate::ui::inbox::shadow_medium())
            } else if mention {
                d.bg(c(tok(idx::BACKGROUND_FEEDBACK_NOTIFICATION)))
                    .border_color(c(tok(idx::BORDER_SUBTLE)))
                    .shadow(crate::ui::inbox::shadow_medium())
            } else {
                d.bg(c(tok(idx::BACKGROUND_SURFACE_HIGHEST)))
                    .border_color(c(tok(idx::BORDER_NORMAL)))
                    .shadow(vec![gpui::BoxShadow {
                        color: c(tok(idx::OPACITY_BLACK_24)),
                        offset: point(px(0.), z(12.)),
                        blur_radius: z(24.),
                        spread_radius: px(0.),
                        inset: false,
                    }])
            }
        })
        .text_size(z(12.))
        .line_height(z(16.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(c(tok(if voice {
            idx::NOTICE_TEXT_POSITIVE
        } else if mention {
            idx::TEXT_OVERLAY_LIGHT
        } else {
            idx::INTERACTIVE_TEXT_DEFAULT
        })))
        .when(label.is_none(), |d| d.w(z(80.)).h(z(16. + 8. + 2.)))
        .when(voice, |d| {
            d.child(
                gpui::svg()
                    .path(crate::icons::path("speaker"))
                    .size(z(14.))
                    .flex_none()
                    .text_color(c(tok(idx::NOTICE_TEXT_POSITIVE))),
            )
        })
        .when(matches!(shown, Some((_, Mode::Unread))), |d| {
            d.child(
                gpui::svg()
                    .path(crate::icons::path(if top {
                        "chevron-up"
                    } else {
                        "chevron"
                    }))
                    .size(z(14.))
                    .flex_none()
                    .text_color(c(tok(idx::INTERACTIVE_TEXT_DEFAULT))),
            )
        })
        .children(label.map(|l| l.to_uppercase()))
        .when(!faces.is_empty(), |d| {
            let n = faces.len();
            d.child(div().ml(z(4.)).flex().flex_none().items_center().children(faces.iter().enumerate().map(|(k, u)| {
                div().when(k + 1 < n, |d| d.mr(z(-3.))).child(crate::ui::avatar(app.users.get(u), 16.))
            })))
        })
        .when_some(shown, |d, (ix, _)| {
            d.cursor_pointer()
                .on_click(move |_, w, _| jump(&list, ix, view, w))
        });
    div()
        .absolute()
        .left_0()
        .right_0()
        .overflow_hidden()
        .flex()
        .justify_center()
        .when(top, |d| d.top_0().p(z(8.)))
        .when(!top, |d| d.bottom_0().p(z(8.)))
        .child(pill.present_transition(
            if top {
                "channels-unread-top-slide"
            } else {
                "channels-unread-bottom-slide"
            },
            transition,
        ))
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn it(ix: usize, place: Place, unread: bool, mentions: u32) -> Item {
        Item {
            ix,
            place,
            unread,
            mentions,
        }
    }

    #[test]
    fn only_mentions_and_muted_channels_do_not_count() {
        assert!(counts_as_unread(true, false, true));
        assert!(!counts_as_unread(true, false, false));
        assert!(!counts_as_unread(true, true, true));
        assert_eq!(counted_mentions(2, true, true), 0);
        assert_eq!(counted_mentions(2, true, false), 2);
    }

    #[test]
    fn one_pill_at_a_time_like_the_channel_list_store() {
        let above = it(2, Place::Above, true, 0);
        assert_eq!(pick(&[above], None), (Some((2, Mode::Unread)), None));
        assert_eq!(pick(&[above, it(5, Place::Visible, true, 0)], None), (None, None));
        assert_eq!(
            pick(&[above, it(9, Place::Below, true, 0)], None),
            (None, Some((9, Mode::Unread)))
        );
        assert_eq!(
            pick(&[above, it(5, Place::Visible, false, 1)], None),
            (Some((2, Mode::Unread)), None)
        );
    }

    #[test]
    fn pills_jump_to_the_nearest_channel() {
        let r = pick(&[it(1, Place::Above, true, 0), it(3, Place::Above, true, 0)], None);
        assert_eq!(r, (Some((3, Mode::Unread)), None));
        let r = pick(&[it(8, Place::Below, true, 0), it(12, Place::Below, true, 0)], None);
        assert_eq!(r, (None, Some((8, Mode::Unread))));
    }

    #[test]
    fn partly_hidden_rows_count_as_hidden() {
        assert_eq!(place_of(94., 128., 100., 700.), Place::Above);
        assert_eq!(place_of(100., 134., 100., 700.), Place::Visible);
        assert_eq!(place_of(680., 714., 100., 700.), Place::Below);
        assert_eq!(place_of(666., 700., 100., 700.), Place::Visible);
    }

    #[test]
    fn mentions_sum_and_win_over_unreads() {
        let r = pick(&[
            it(1, Place::Above, false, 2),
            it(2, Place::Above, true, 3),
            it(9, Place::Below, true, 0),
        ], None);
        assert_eq!(r, (Some((2, Mode::Mentions(5))), None));
        let r = pick(&[it(2, Place::Above, true, 1), it(9, Place::Below, false, 4)], None);
        assert_eq!(r, (None, Some((9, Mode::Mentions(4)))));
        let r = pick(&[
            it(4, Place::Visible, true, 0),
            it(9, Place::Below, false, 1),
        ], None);
        assert_eq!(r, (None, Some((9, Mode::Mentions(1)))));
        let r = pick(&[it(4, Place::Visible, true, 1), it(9, Place::Below, true, 1)], None);
        assert_eq!(r, (None, None));
    }

    #[test]
    fn a_visible_mention_still_lets_unread_pills_show() {
        let r = pick(&[
            it(4, Place::Visible, false, 1),
            it(9, Place::Below, true, 0),
        ], None);
        assert_eq!(r, (None, Some((9, Mode::Unread))));
    }

    #[test]
    fn pill_hides_when_its_channel_comes_back_and_returns_when_it_leaves() {
        let t0 = Instant::now();
        let mut s = Slot::default();
        s.update(Some((3, Mode::Unread)), t0, true);
        assert_eq!(s.toggled, Some(t0));
        assert_eq!(s.from, 1.);
        let t1 = t0 + Duration::from_millis(50);
        s.update(None, t1, true);
        assert!(s.from < 1. && s.from > 0.);
        assert!(!s.gone(t1));
        assert!(s.gone(t1 + GONE_AFTER));
        let t2 = t1 + GONE_AFTER;
        s.update(Some((3, Mode::Unread)), t2, true);
        assert_eq!(s.shown, Some((3, Mode::Unread)));
        assert!(!s.gone(t2));
        s.update(Some((3, Mode::Mentions(1))), t2 + GONE_AFTER, true);
        assert_eq!(s.toggled, Some(t2));
    }

    #[test]
    fn no_slide_without_focus() {
        let t0 = Instant::now();
        let mut s = Slot::default();
        s.update(Some((3, Mode::Unread)), t0, false);
        s.update(None, t0, false);
        assert!(s.gone(t0));
    }

    #[test]
    fn voice_pill_shows_below_when_the_voice_channels_are_out_of_view() {
        assert_eq!(pick(&[], Some((20, 3))), (None, Some((20, Mode::Voice(3)))));
        let seen = [it(2, Place::Visible, true, 1)];
        assert_eq!(pick(&seen, Some((20, 3))), (None, Some((20, Mode::Voice(3)))));
        let r = pick(&[it(9, Place::Below, false, 2)], Some((20, 3)));
        assert_eq!(r, (None, Some((9, Mode::Mentions(2)))));
        let r = pick(&[it(9, Place::Below, true, 0)], Some((20, 3)));
        assert_eq!(r, (None, Some((20, Mode::Voice(3)))));
        let r = pick(&[it(2, Place::Above, false, 1)], Some((20, 3)));
        assert_eq!(r, (Some((2, Mode::Mentions(1))), None));
    }
}
