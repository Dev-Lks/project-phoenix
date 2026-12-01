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
| generic function over `H: ZoneHost` | glue at the feature root only: reads the store, builds props, routes events to the host | `&H`, `&mut Context<H>` | host calls (`navigate`, `toast`, `backend()`) |

Rules:
- Props are plain owned data (`SharedString`, `Id`, small structs, `Arc` for big lists). Never a
  reference into the app state, never `&PhoenixApp`.
- Events are an enum per component, named after what happened (`Toggled(bool)`, `Saved`,
  `Closed`), not after what the parent should do.
- Only the feature root touches `AppHost` (see the AppHost contract in ARCHITECTURE.md). Leaves get
  props and emit events, so they can move into `phoenix-ui-kit` without change.
- Theme and i18n are read directly (`phoenix_theme`, `phoenix_i18n::t!`), they are not props.

## Host traits per zone

The feature root is generic over a trait that belongs to its zone, not over `AppHost` directly. The zone trait extends `AppHost` (or another zone trait) and lists only what that zone needs from the app. It lives in the zone crate, phoenix-app implements it, and `AppHost` itself does not grow. A simplified version of the navigation traits:

```rust
pub trait RailHost: AppHost {
    fn rail_folders(&self) -> &[GuildFolder];
    fn toggle_folder(&mut self, id: Id, cx: &mut Context<Self>);
}

pub trait SidebarHost: RailHost {
    fn boost_goal(&self, guild: Id) -> Option<BoostGoal>;
}

pub fn render_sidebar<H: SidebarHost>(host: &H, cx: &mut Context<H>) -> impl IntoElement {
    let folders = host.rail_folders().len();
    div().child(format!("{folders}"))
}
```

```rust
impl phoenix_nav_ui::sidebar_view::SidebarHost for PhoenixApp {
    fn boost_goal(&self, guild: Id) -> Option<BoostGoal> {
        self.boost_goals.get(&guild).cloned()
    }
}
```

Rules:
- One trait per zone, named after it (`RailHost`, `BotHost`, `SysHost`, `PollHost`). A sub-area that needs more gets a sub-trait (`SidebarHost: RailHost`, `MenuHost: SysHost`) instead of widening the parent.
- Methods are narrow: one read or one action each. Return owned data or a borrow of plain data, never `&PhoenixApp` fields of app-only types.
- Prefer a default method when the body can be written from other trait methods.
- The impl sits next to the zone glue in phoenix-app (`ui/sidebar.rs` for `SidebarHost`, `ui/server_pages/mod.rs` for the server pages `Host`). `src/host.rs` only holds `impl AppHost`.
- When two zones need the same method, move it down to the lowest common trait, and to `AppHost` only if most zones use it.

The traits that exist today are listed per crate in [ARCHITECTURE.md](ARCHITECTURE.md#crates).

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
3. Write `mount<H: ZoneHost>` that builds props and routes events. Add the missing methods to
   the zone trait, not to `AppHost`.
4. Move the files into the feature crate, `pub use` them back in phoenix-app.
