# phoenix-inbox-ui

Inbox: unreads, mentions and "for you". It holds the inbox state, the unreads tab logic, the message cards, the pinned messages popout, the moderation dialog, the group DM picker and the thread helpers.

## Contents

- `state.rs`: `InboxState`, `InboxTab`, `UnreadCard`, the moderation dialog `ModDialog`/`ModKind` and the group DM picker `GroupDmPicker`.
- `inbox_unreads.rs`: unreads tab logic.
- `parts.rs`, `cards.rs`: buttons, sticky channel heads and message cards, generic over `AppHost`.
- `pins.rs`: pinned messages popout, generic over the `PinsHost` trait (implemented by the app in `ui/inbox.rs`).
- `host.rs`: the `InboxHost` trait (implemented by the app in `ui/inbox.rs`).
- `mod_dialog.rs`: timeout, kick and ban dialog, generic over `InboxHost`.
- `group_dm.rs`: group DM and add to DM picker, generic over `InboxHost`.
- `moderation.rs`: timeout and ban tables, reason and countdown helpers.
- `helpers.rs`: group DM picker texts, thread search, facepile pill.
- `icons.rs`: inline inbox SVG icons.
- `inbox_view.rs`: the inbox popout (tabs, mentions filter, saved, reminders, scheduled, unreads list), generic over `InboxViewHost` (implemented by the app in `ui/inbox.rs`, which still renders the unread cards).
- `threads_view.rs`: header threads popout (joined and archived threads, search, facepiles) and the thread row shared with the active threads modal, generic over `ThreadsHost` (implemented by the app in `ui/inbox.rs`), reading selection and nav through `UiSlices`.

## Dependencies

- Uses: `phoenix-actions`, `phoenix-backend`, `phoenix-chat-ui`, `phoenix-home-ui`, `phoenix-host`, `phoenix-i18n`, `phoenix-modals-ui` (dropdown), `phoenix-model`, `phoenix-server-pages-ui` (reason area value), `phoenix-shell-ui`, `phoenix-theme`, `phoenix-ui-kit`.
- Used by: `phoenix-app`, `phoenix-discord`, `phoenix-mock`.

## Testing

Has unit tests next to the code. Builds and tests go through the integrator (`phoenix-submit`), not a local cargo run. The crate's own tests are `cargo test -p phoenix-inbox-ui`.

## Owner zone

Inbox. Architecture overview: [docs/ARCHITECTURE.md](../../docs/ARCHITECTURE.md).
