# phoenix-host

The `AppHost` trait and `Nav` enum. UI crates are written against this trait instead of `PhoenixApp`; phoenix-app implements it in `src/host.rs`. Methods that only read the selection or voice slice are provided by default through the `selection()` and `voice_slice()` accessors.

## Contents

`lib.rs` only.

## Dependencies

- Uses: `phoenix-backend`, `phoenix-model`.
- Used by: `phoenix-app`, `phoenix-chat-ui`, `phoenix-modals-ui`, `phoenix-pickers-ui`, `phoenix-profile-ui`, `phoenix-search-ui`, `phoenix-settings-ui`, `phoenix-voice-ui`.

## Testing

No tests yet. Builds and tests go through the integrator (`phoenix-submit`), not a local cargo run. The crate's own tests are `cargo test -p phoenix-host`.

## Owner zone

Architecture. Architecture overview: [docs/ARCHITECTURE.md](../../docs/ARCHITECTURE.md).
