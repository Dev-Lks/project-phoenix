# phoenix-discord

The real Discord implementation of `Backend`: drives phoenix-api and phoenix-voice, keeps the message store and caches, converts gateway events into `AppEvent`s and executes UI actions and commands.

## Contents

`lib.rs` (`DiscordBackend`, `impl Backend`), `convert/`, `message_store.rs`, `msg_cache.rs`, `store.rs`, `subscriptions.rs`, `actions_exec.rs`, `commands_exec.rs`, `presence_parse.rs` (activities, badges, profiles, member list rows and ranges, with their tests), `inbox.rs`, `pins.rs`, `profile_*.rs`, `snapshot.rs`.

## Dependencies

- Uses: `phoenix-api`, `phoenix-backend`, `phoenix-base`, `phoenix-home-ui`, `phoenix-i18n`, `phoenix-inbox-ui`, `phoenix-media`, `phoenix-model`, `phoenix-settings-ui`, `phoenix-theme`, `phoenix-ui-kit`, `phoenix-voice`.
- Used by: `phoenix-app`, `phoenix-mock`.

## Testing

Has unit tests next to the code. Builds and tests go through the integrator (`phoenix-submit`), not a local cargo run. The crate's own tests are `cargo test -p phoenix-discord`.

## Owner zone

Backend. Architecture overview: [docs/ARCHITECTURE.md](../../docs/ARCHITECTURE.md).
