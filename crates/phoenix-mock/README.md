# phoenix-mock

Offline demo backend and demo data (the "Phoenix Démo" account): a `Backend` that answers from local fixtures, used for screenshots, tests and the shared MCP instance.

## Contents

`server_mock.rs`, `actions_mock.rs`, `admin_mock.rs`, `demo_media.rs`, `showcase.rs`, `stage.rs`.
- `demo_account`: the demo account switch data: its id, the `PHX_DEV` gate, the account switcher targets and the generation gated event sink that stops a parked backend from feeding events.

## Dependencies

- Uses: `phoenix-api`, `phoenix-backend`, `phoenix-chat-ui`, `phoenix-discord`, `phoenix-i18n`, `phoenix-inbox-ui`, `phoenix-media`, `phoenix-model`, `phoenix-settings-ui`, `phoenix-voice`.
- Used by: `phoenix-app`.

## Testing

Has unit tests next to the code. Builds and tests go through the integrator (`phoenix-submit`), not a local cargo run. The crate's own tests are `cargo test -p phoenix-mock`.

## Owner zone

Demo / QA. Architecture overview: [docs/ARCHITECTURE.md](../../docs/ARCHITECTURE.md).
