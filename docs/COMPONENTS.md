# Component pattern for UI crates

Every UI piece is a component, like a React or Vue component: plain data in (props), events
out, and a narrow context. No component names `PhoenixApp`. Feature crates (chat, settings,
voice, modals, home, profile) are made of components; `phoenix-ui-kit` holds the primitives
(buttons, switches, inputs, tooltips, menus, modal frame).

## The three shapes

| Shape | Use when | Inputs | Outputs |
|---|---|---|---|
| `RenderOnce` struct | stateless piece, rebuilt every frame (row, card, toggle) | props struct, built by the parent | callbacks `Box<dyn Fn(&E, &mut Window, &mut App)>` |
| `Entity<T>` + `Render` | owns state across frames (page, editor, list with scroll) | props at `new`, `set_props` on change | `EventEmitter<Event>`, parent `cx.subscribe` |
| generic function over `H: AppHost` | glue at the feature root only: reads the store, builds props, routes events to the host | `&H`, `&mut Context<H>` | host calls (`navigate`, `toast`, `backend()`) |

Rules:
- Props are plain owned data (`SharedString`, `Id`, small structs, `Arc` for big lists). Never a
  reference into the app state, never `&PhoenixApp`.
- Events are an enum per component, named after what happened (`Toggled(bool)`, `Saved`,
  `Closed`), not after what the parent should do.
- Only the feature root touches `AppHost` (see docs/MODULARIZATION.md section 6). Leaves get
  props and emit events, so they can move into `phoenix-ui-kit` without change.
- Theme and i18n are read directly (`phoenix_theme`, `phoenix_i18n::t!`), they are not props.

## Template

```rust
use gpui::{prelude::*, App, ClickEvent, Context, ElementId, EventEmitter, SharedString, Window, div};
use phoenix_host::{AppHost, Nav};

#[derive(IntoElement)]
pub struct SettingRow {
    pub id: ElementId,
    pub label: SharedString,
    pub on: bool,
    on_toggle: Box<dyn Fn(bool, &mut Window, &mut App)>,
}

impl SettingRow {
    pub fn new(id: impl Into<ElementId>, label: SharedString, on: bool) -> Self {
        Self { id: id.into(), label, on, on_toggle: Box::new(|_, _, _| {}) }
    }

    pub fn on_toggle(mut self, f: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_toggle = Box::new(f);
        self
    }
}

impl RenderOnce for SettingRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let on = self.on;
        let f = self.on_toggle;
        div().id(self.id).child(self.label).on_click(move |_: &ClickEvent, w, cx| f(!on, w, cx))
    }
}

pub struct PrivacyProps {
    pub allow_dms: bool,
}

pub enum PrivacyEvent {
    AllowDms(bool),
    OpenProfile,
}

pub struct PrivacyPage {
    props: PrivacyProps,
}

impl EventEmitter<PrivacyEvent> for PrivacyPage {}

impl PrivacyPage {
    pub fn new(props: PrivacyProps) -> Self {
        Self { props }
    }

    pub fn set_props(&mut self, props: PrivacyProps, cx: &mut Context<Self>) {
        self.props = props;
        cx.notify();
    }
}

impl Render for PrivacyPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let page = cx.entity().downgrade();
        div().child(
            SettingRow::new("allow-dms", phoenix_i18n::t!("settings.allow_dms"), self.props.allow_dms).on_toggle(
                move |v, _, cx| {
                    page.update(cx, |_, cx| cx.emit(PrivacyEvent::AllowDms(v))).ok();
                },
            ),
        )
    }
}

pub fn mount<H: AppHost>(cx: &mut Context<H>, allow_dms: bool) -> gpui::Entity<PrivacyPage> {
    let page = cx.new(|_| PrivacyPage::new(PrivacyProps { allow_dms }));
    cx.subscribe(&page, |host: &mut H, _, ev: &PrivacyEvent, cx| match ev {
        PrivacyEvent::AllowDms(v) => host.toast(format!("{v}").into(), cx),
        PrivacyEvent::OpenProfile => host.navigate(Nav::ProfileSettings, cx),
    })
    .detach();
    page
}
```

The host keeps the returned `Entity` (one field), renders it as a child, and calls
`set_props` when the store changes. Nothing below `mount` knows the app type.

## Migrating an existing page

1. Collect what the page reads from `PhoenixApp` into a props struct; collect what it writes into
   an event enum.
2. Turn the page into an `Entity` with `set_props`; leaves become `RenderOnce` with callbacks.
3. Write `mount<H: AppHost>` that builds props and routes events. Add an `AppHost` method only
   when a need is not covered.
4. Move the files into the feature crate, `pub use` them back in phoenix-app.
