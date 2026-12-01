use std::cell::{Cell, RefCell};

use gpui::{
    AnyElement, App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, InteractiveElement, Interactivity,
    IntoElement, LayoutId, ParentElement, Pixels, Role, SharedString, Styled, Window, accesskit, div, prelude::*, px,
};

thread_local! {
    static ACTIVE: Cell<bool> = const { Cell::new(false) };
    static ANNOUNCE: RefCell<Announcements> = RefCell::default();
}

pub fn sync(window: &Window) {
    ACTIVE.with(|a| a.set(window.is_a11y_active()));
}

pub fn on() -> bool {
    ACTIVE.with(Cell::get)
}

pub fn named<E: StatefulInteractiveElement>(el: E, role: Role, label: impl FnOnce() -> SharedString) -> E {
    if on() { el.role(role).aria_label(label()) } else { el }
}

pub fn role<E: StatefulInteractiveElement>(el: E, role: Role) -> E {
    if on() { el.role(role) } else { el }
}

pub fn switch<E: StatefulInteractiveElement>(el: E, label: SharedString, on: bool) -> E {
    if self::on() { el.role(Role::Switch).aria_label(label).aria_toggled(if on { gpui::Toggled::True } else { gpui::Toggled::False }) } else { el }
}

pub fn check<E: StatefulInteractiveElement>(el: E, role: Role, label: SharedString, on: bool) -> E {
    if self::on() { el.role(role).aria_label(label).aria_toggled(if on { gpui::Toggled::True } else { gpui::Toggled::False }) } else { el }
}

pub struct Live<E> {
    inner: E,
    live: accesskit::Live,
}

pub fn live<E: Element>(inner: E, live: accesskit::Live) -> Live<E> {
    Live { inner, live }
}

impl<E: Element> IntoElement for Live<E> {
    type Element = Self;

    fn into_element(self) -> Self {
        self
    }
}

impl<E: InteractiveElement> InteractiveElement for Live<E> {
    fn interactivity(&mut self) -> &mut Interactivity {
        self.inner.interactivity()
    }
}

impl<E: Element> Element for Live<E> {
    type RequestLayoutState = E::RequestLayoutState;
    type PrepaintState = E::PrepaintState;

    fn id(&self) -> Option<ElementId> {
        self.inner.id()
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        self.inner.source_location()
    }

    fn request_layout(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        self.inner.request_layout(id, inspector, window, cx)
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        self.inner.prepaint(id, inspector, bounds, layout, window, cx)
    }

    fn paint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        layout: &mut Self::RequestLayoutState,
        prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.inner.paint(id, inspector, bounds, layout, prepaint, window, cx)
    }

    fn a11y_role(&self) -> Option<Role> {
        self.inner.a11y_role()
    }

    fn write_a11y_info(&self, node: &mut accesskit::Node) {
        self.inner.write_a11y_info(node);
        node.set_live(self.live);
    }

    fn a11y_synthetic_children(&mut self, prepaint: &mut Self::PrepaintState, builder: &mut gpui::A11ySubtreeBuilder) {
        self.inner.a11y_synthetic_children(prepaint, builder);
    }
}

#[derive(Default)]
struct Announcements {
    seq: u64,
    polite: Option<(u64, SharedString)>,
    assertive: Option<(u64, SharedString)>,
}

pub fn announce(text: impl Into<SharedString>, assertive: bool) {
    let text = text.into();
    if text.is_empty() {
        return;
    }
    ANNOUNCE.with(|a| {
        let mut a = a.borrow_mut();
        a.seq += 1;
        let entry = Some((a.seq, text));
        if assertive {
            a.assertive = entry;
        } else {
            a.polite = entry;
        }
    });
}

pub fn announced() -> (Option<SharedString>, Option<SharedString>) {
    ANNOUNCE.with(|a| {
        let a = a.borrow();
        (a.polite.as_ref().map(|p| p.1.clone()), a.assertive.as_ref().map(|p| p.1.clone()))
    })
}

fn region(id: &'static str, entry: Option<(u64, SharedString)>, how: accesskit::Live) -> AnyElement {
    let el = div().id(id).absolute().size(px(0.)).overflow_hidden().role(Role::Log);
    let el = match entry {
        Some((seq, t)) => el.child(div().id(("announcement", seq as usize)).role(Role::Label).aria_label(t)),
        None => el,
    };
    live(el, how).into_any_element()
}

pub fn announcer() -> impl IntoElement {
    let (polite, assertive) = ANNOUNCE.with(|a| {
        let a = a.borrow();
        (a.polite.clone(), a.assertive.clone())
    });
    div()
        .absolute()
        .size(px(0.))
        .child(region("a11y-assertive", assertive, accesskit::Live::Assertive))
        .child(region("a11y-polite", polite, accesskit::Live::Polite))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_announcement_gets_a_new_node_so_repeats_are_read_again() {
        announce("a", false);
        let first = ANNOUNCE.with(|a| a.borrow().polite.clone().unwrap().0);
        announce("a", false);
        let second = ANNOUNCE.with(|a| a.borrow().polite.clone().unwrap().0);
        assert_ne!(first, second);
        announce("b", true);
        announce("", true);
        assert_eq!(announced(), (Some("a".into()), Some("b".into())));
    }

    fn node_of(element: impl IntoElement) -> accesskit::Node {
        let element = element.into_element();
        let mut node = accesskit::Node::new(element.a11y_role().unwrap_or(Role::Unknown));
        element.write_a11y_info(&mut node);
        node
    }

    #[test]
    fn live_regions_reach_accesskit() {
        let node = node_of(live(div().id("x").role(Role::Log).aria_label("message deleted"), accesskit::Live::Polite));
        assert_eq!(node.role(), Role::Log);
        assert_eq!(node.live(), Some(accesskit::Live::Polite));
        assert_eq!(node.label(), Some("message deleted"));
    }
}
