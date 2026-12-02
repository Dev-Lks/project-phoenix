# phoenix-host

The `AppHost` and `SharedHost` traits and the `Nav` enum. UI crates are written against these traits instead of `PhoenixApp`; phoenix-app implements them in `src/host.rs` and `src/host/shared.rs`. Methods that only read the selection or voice slice are provided by default through the `selection()` and `voice_slice()` accessors.

## Contents

- `lib.rs`: `AppHost`, `Nav`.
- `shared.rs`: `SharedHost: AppHost`, the methods several zone traits need (user cache, roles, placeholders, select guild/channel, invite, profile, friends, threads, reactions...). Zone traits inherit it instead of redeclaring them; phoenix-app implements it once in `src/host/shared.rs`.

## Dependencies

- Uses: `gpui-component`, `phoenix-backend`, `phoenix-model`.
- Used by: `phoenix-app`, `phoenix-chat-ui`, `phoenix-modals-ui`, `phoenix-pickers-ui`, `phoenix-profile-ui`, `phoenix-search-ui`, `phoenix-settings-ui`, `phoenix-voice-ui`.

## Testing

No tests yet. Builds and tests go through the integrator (`phoenix-submit`), not a local cargo run. The crate's own tests are `cargo test -p phoenix-host`.

## Owner zone

Architecture. Architecture overview: [docs/ARCHITECTURE.md](../../docs/ARCHITECTURE.md).
