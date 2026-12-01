# phoenix-nav-ui

Navigation pieces: guild rail and channel list drag and drop, guild badges.

## Contents

`rail_dnd.rs`, `channel_dnd.rs`, `guild_badge.rs`.

`sidebar_view.rs`: channel sidebar pieces behind the `SidebarHost: RailHost` trait (favorites header, server top links with the boost goal, channel drag and drop with the permission sync prompt, user area panels). The app implements `SidebarHost` in `ui/sidebar.rs`; the count `badge` lives in `channel_list.rs` only.

`switcher.rs`: quick switcher (Ctrl+K) query model: prefix modes, result rows, arrow stepping, accent folding and the match scores of the client.

## Dependencies

- Uses: `phoenix-backend`, `phoenix-model`, `phoenix-theme`.
- Used by: `phoenix-app`.

## Testing

Has unit tests next to the code. Builds and tests go through the integrator (`phoenix-submit`), not a local cargo run. The crate's own tests are `cargo test -p phoenix-nav-ui`.

## Owner zone

Navigation. Architecture overview: [docs/ARCHITECTURE.md](../../docs/ARCHITECTURE.md).
