# phoenix-api

Talks to Discord as a user account: REST client with per-route rate limiting and backoff, the main gateway (zlib/zstd transport, events, commands), the wire models and an in-memory cache. Knows nothing about GPUI.

## Contents

`rest/` (one file per API area: auth, messages, guilds, members, search, uploads, settings…), `gateway/` (connection, `events.rs`, compression), `models/` (channel, guild, member, message, role, user, snowflake, permissions), `cache.rs`, `remote_auth.rs` (QR login), `captcha.rs`, `props.rs` (client properties). Also `build_info.rs` (client build number and Chrome version read from the local Discord install), `error.rs` (`Error`, API error body), `offline.rs` (offline mode refusal), `paths.rs` (data and config dirs, sandbox detection), `trap.rs` (endpoints the client never calls, refused with a note).

## Dependencies

- Uses: no other Phoenix crate.
- Used by: `phoenix-app`, `phoenix-backend`, `phoenix-base`, `phoenix-chat-ui`, `phoenix-discord`, `phoenix-media`, `phoenix-mock`, `phoenix-modals-ui`, `phoenix-search-ui`, `phoenix-text`, `phoenix-voice-session`.

## Testing

Has unit tests next to the code and integration tests in `tests/`. Builds and tests go through the integrator (`phoenix-submit`), not a local cargo run. The crate's own tests are `cargo test -p phoenix-api`.

## Owner zone

API / gateway. Architecture overview: [docs/ARCHITECTURE.md](../../docs/ARCHITECTURE.md).
