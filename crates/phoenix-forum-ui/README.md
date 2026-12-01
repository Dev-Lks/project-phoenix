# phoenix-forum-ui

Forums, media channels, threads, pins and scheduled events.

## Contents

`events.rs` (scheduled events list, detail, RSVP), `forum_kit.rs` (leaf pieces of the forum view: tags, pills, mosaic, loading cards), `cards.rs` (post and grid cards, card reactions, unread state), `thread_menu.rs` (thread and post context menus), `thread_resize.rs` (sidebar resize handle), `backdrop.rs`.

Components are generic over `H: ForumHost` (`src/host.rs`, extends `AppHost`); phoenix-app implements it in `crates/phoenix-app/src/host.rs` and re-exports the modules from `ui::forum`, `ui::events`, `ui::thread_menu`.

## Dependencies

- Uses: `phoenix-api`, `phoenix-backend`, `phoenix-base`, `phoenix-host`, `phoenix-i18n`, `phoenix-media`, `phoenix-model`, `phoenix-modals-ui`, `phoenix-text`, `phoenix-theme`, `phoenix-ui-kit`.
- Used by: `phoenix-app`.

## Testing

Builds and tests go through the integrator (`phoenix-submit`). The crate's own tests are `cargo test -p phoenix-forum-ui`.

## Owner zone

Forums and threads. Architecture overview: [docs/ARCHITECTURE.md](../../docs/ARCHITECTURE.md).
