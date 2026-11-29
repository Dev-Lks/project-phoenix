use std::cell::{Cell, RefCell};

use gpui::{AnyElement, AppContext, Context, Entity, EntityId, IntoElement, Render, StyleRefinement, Styled, Subscription, WeakEntity, Window, div};

use crate::app::PhoenixApp;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Rail,
}

pub struct Region {
    app: WeakEntity<PhoenixApp>,
    kind: Kind,
    _watch: Subscription,
}

pub struct Regions {
    rail: Entity<Region>,
}

thread_local! {
    static CURRENT: Cell<Option<EntityId>> = const { Cell::new(None) };
    static USED: RefCell<Vec<EntityId>> = const { RefCell::new(Vec::new()) };
    static RENDERED: RefCell<Vec<EntityId>> = const { RefCell::new(Vec::new()) };
}

fn region(app: &Entity<PhoenixApp>, kind: Kind, cx: &mut Context<PhoenixApp>) -> Entity<Region> {
    let weak = app.downgrade();
    let app = app.clone();
    cx.new(move |cx| Region { app: weak, kind, _watch: cx.observe(&app, |_, _, cx| cx.notify()) })
}

impl Regions {
    pub fn new(cx: &mut Context<PhoenixApp>) -> Self {
        let app = cx.entity();
        Self { rail: region(&app, Kind::Rail, cx) }
    }

    pub fn rail(&self, style: StyleRefinement) -> AnyElement {
        place(&self.rail, style)
    }
}

fn place(view: &Entity<Region>, style: StyleRefinement) -> AnyElement {
    let id = view.entity_id();
    USED.with_borrow_mut(|u| u.push(id));
    view.clone().cached(style).into_any_element()
}

pub fn begin_frame() -> bool {
    let full = USED.with_borrow(|u| RENDERED.with_borrow(|r| u.iter().all(|id| r.contains(id))));
    USED.with_borrow_mut(|u| u.clear());
    RENDERED.with_borrow_mut(|r| r.clear());
    full
}

pub fn current() -> Option<EntityId> {
    CURRENT.get()
}

pub fn rail_style() -> StyleRefinement {
    StyleRefinement::default().w(crate::theme::z(crate::theme::m::server_bar_w())).flex_none().h_full()
}

impl Render for Region {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let id = cx.entity_id();
        RENDERED.with_borrow_mut(|r| r.push(id));
        let Some(app) = self.app.upgrade() else { return div().into_any_element() };
        let prev = CURRENT.replace(Some(id));
        let kind = self.kind;
        let el = app.update(cx, |app, cx| match kind {
            Kind::Rail => crate::ui::server_bar::render(app, cx).into_any_element(),
        });
        CURRENT.set(prev);
        el
    }
}
