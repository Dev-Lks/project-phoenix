# phoenix-nav-ui

Navigation pieces: guild rail and channel list drag and drop, guild badges.

## Contents

`rail_dnd.rs`, `channel_dnd.rs`, `guild_badge.rs`.

`switcher.rs`: quick switcher (Ctrl+K) query model: prefix modes, result rows, arrow stepping, accent folding and the match scores of the client.

`switcher_rank.rs`: quick switcher ranking (channels, guilds, users, group DMs, empty-query sections) over the `SwitcherSource` data trait, implemented by `PhoenixApp`.

`switcher_view.rs`: the quick switcher overlay (results, rows, pro tip) generic over `SwitcherHost` (hover, activate, close).

## Dependencies

- Uses: `phoenix-backend`, `phoenix-model`, `phoenix-theme`.
- Used by: `phoenix-app`.

## Testing

Has unit tests next to the code. Builds and tests go through the integrator (`phoenix-submit`), not a local cargo run. The crate's own tests are `cargo test -p phoenix-nav-ui`.

## Owner zone

Navigation. Architecture overview: [docs/ARCHITECTURE.md](../../docs/ARCHITECTURE.md).
