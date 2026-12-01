# phoenix-inbox-ui

Inbox: unreads, mentions and "for you". For now it holds the unreads tab logic.

## Contents

`inbox_unreads.rs`, `parts.rs`, and `state.rs` (inbox tab, moderation dialog `ModDialog`/`ModKind`, group DM picker `GroupDmPicker`).

## Dependencies

- Uses: `phoenix-backend`, `phoenix-model`.
- Used by: `phoenix-app`, `phoenix-discord`, `phoenix-mock`.

## Testing

Has unit tests next to the code. Builds and tests go through the integrator (`phoenix-submit`), not a local cargo run. The crate's own tests are `cargo test -p phoenix-inbox-ui`.

## Owner zone

Inbox. Architecture overview: [docs/ARCHITECTURE.md](../../docs/ARCHITECTURE.md).
