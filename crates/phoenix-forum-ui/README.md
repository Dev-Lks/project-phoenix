# phoenix-forum-ui

Forums, media channels, threads, pins and scheduled events.

## Contents

`events.rs` (scheduled events list, detail, RSVP), `forum_kit.rs` (leaf pieces of the forum view: tags, pills, mosaic, loading cards), `cards.rs` (post and grid cards, card reactions, unread state), `thread_menu.rs` (thread and post context menus), `thread_resize.rs` (sidebar resize handle and the thread sidebar width/floating layout), `state.rs` (`ForumView`, `ForumCompose`, `ForumSort`), `view.rs` (forum page: search bar, filters, sort menu, tags popout, post composer with file uploads and tag menu, guidelines card and modal), `backdrop.rs`, `thread_create.rs` (new thread side panel and `default_thread_name`, generic over `ThreadCreateHost`, which the app implements in `ui/thread_create.rs`).

Components are generic over `H: ForumHost` (`src/host.rs`, extends `phoenix_actions::ActionHost`, which carries the thread writes); phoenix-app implements it in `crates/phoenix-app/src/host.rs` and implements `ForumViewHost` (`src/view.rs`, extends `ForumHost`: forum state, loading, posting, markdown and emoji picker hooks) in `crates/phoenix-app/src/ui/forum.rs`. `src/loader.rs` holds the forum logic (`prepare`, post loading with retries, archived pages, filters, the post composer files and submit, `open_by_id`, `is_op`, `apply_defaults`) as provided methods of `ForumViewHost`; the app only supplies state slots and selection hooks. The app re-exports the modules from `ui::forum`, `ui::events`, `ui::thread_menu`.

## Dependencies

- Uses: `gpui-component`, `phoenix-actions`, `phoenix-api`, `phoenix-backend`, `phoenix-base`, `phoenix-chat-ui`, `phoenix-host`, `phoenix-i18n`, `phoenix-media`, `phoenix-model`, `phoenix-modals-ui`, `phoenix-shell-ui`, `phoenix-text`, `phoenix-theme`, `phoenix-ui-kit`.
- Used by: `phoenix-app`.

## Testing

Builds and tests go through the integrator (`phoenix-submit`). The crate's own tests are `cargo test -p phoenix-forum-ui`.

## Owner zone

Forums and threads. Architecture overview: [docs/ARCHITECTURE.md](../../docs/ARCHITECTURE.md).
