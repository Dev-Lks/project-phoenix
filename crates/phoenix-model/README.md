# phoenix-model

App-side data types for messages, guilds, channels and users (the shapes the UI renders, not the wire models), plus message grouping and member indexes.

## Contents

`lib.rs` (core types, `Id`), `grouping.rs`, `member_index.rs`, `guild_live.rs`, `thread_recent.rs`, `saved_accounts.rs`. Also `deco.rs` (avatar decoration URL).

## Dependencies

- Uses: `phoenix-base`, `phoenix-i18n`.
- Used by: `phoenix-app`, `phoenix-backend`, `phoenix-chat-ui`, `phoenix-discord`, `phoenix-home-ui`, `phoenix-host`, `phoenix-inbox-ui`, `phoenix-media`, `phoenix-mock`, `phoenix-modals-ui`, `phoenix-nav-ui`, `phoenix-pickers-ui`, `phoenix-profile-ui`, `phoenix-search-ui`, `phoenix-settings-ui`, `phoenix-text`, `phoenix-ui-kit`, `phoenix-voice-session`, `phoenix-voice-ui`.

## Testing

Has unit tests next to the code. Builds and tests go through the integrator (`phoenix-submit`), not a local cargo run. The crate's own tests are `cargo test -p phoenix-model`.

## Owner zone

Core. Architecture overview: [docs/ARCHITECTURE.md](../../docs/ARCHITECTURE.md).
