# phoenix-nav-ui

Navigation pieces: guild rail and channel list drag and drop, guild badges.

## Contents

`rail_dnd.rs`, `channel_dnd.rs`, `guild_badge.rs`. Also `rail_host.rs` and `rail_view.rs` (server rail and `RailHost`), `server_header.rs`, `header_menu.rs`, `channel_row.rs` and `sidebar_rows.rs` (channel, category and thread rows), `dm_list.rs` (DM list top and quest rows), `sidebar_resize.rs`, `user_panel.rs`.

`favorites_view.rs`: the favorites empty page and the thread settings modal behind `FavoriteChannelsHost: AppHost`. The app implements it in `ui/favorites.rs`, which re-exports `empty_page` and `render_thread_settings`.

`favorites_ops.rs`: the favorites store operations (rows, badge, open, add, remove, move, categories, thread settings) behind `FavoritesHost`, built on `FavoriteChannelsHost`, `FormHost`, `ForwardHost`, `FriendsHost` and `NavAccess`. The app implements it in `ui/favorites.rs` and re-exports the functions.

`sidebar_view.rs`: channel sidebar pieces behind the `SidebarHost: RailHost` trait (favorites header, server top links with the boost goal, channel drag and drop with the permission sync prompt, user area panels). The trait also extends `QuestHost` (phoenix-shop-ui): the favorites flag, favorites guild and quest bar are default methods. The app implements the rest in `ui/sidebar.rs`; the count `badge` comes from `phoenix_ui_kit::count_badge` and is re-exported by `channel_list.rs`.

`sidebar_list.rs`: the whole channel sidebar behind `SidebarListHost: SidebarHost`. `build_rows` turns the selected guild, the DM list or the favorites into `SidebarRow`s (collapsed and muted categories, threads, voice users sorted with streamers first, stage audience, View As filtering, pins) and keeps the scroll anchor. `render` draws the list with its header, unread bars, guild menu and resize handle. `voice_user_name`, `voice_sort_key` and `thread_unread` are shared helpers. The app implements the trait in `ui/sidebar.rs` and re-exports these functions; `self_audio_controls` and `channel_row_parts` stay in the app.

`switcher.rs`: quick switcher (Ctrl+K) query model: prefix modes, result rows, arrow stepping, accent folding and the match scores of the client.

`switcher_rank.rs`: quick switcher ranking (channels, guilds, users, group DMs, empty-query sections) over the `SwitcherSource` data trait, implemented by `PhoenixApp`.

`switcher_view.rs`: the quick switcher overlay (results, rows, pro tip) generic over `SwitcherHost` (hover, activate, close).

`src/channel_row_parts.rs` builds the data of one sidebar channel row (`channel_row_parts`, `is_rules_channel`) behind `ChannelRowHost: SidebarListHost + RichTextHost`; the server tag comes from `phoenix_members_ui::parts` and the voice status from `phoenix_chat_ui::rich_text_view`, and phoenix-app only supplies avatars, names, the system tag and the a11y label in `ui/sidebar.rs`.

## Dependencies

- Uses: `phoenix-backend`, `phoenix-model`, `phoenix-theme`.
- Used by: `phoenix-app`.

## Testing

Has unit tests next to the code. Builds and tests go through the integrator (`phoenix-submit`), not a local cargo run. The crate's own tests are `cargo test -p phoenix-nav-ui`.

## Owner zone

Navigation. Architecture overview: [docs/ARCHITECTURE.md](../../docs/ARCHITECTURE.md).
- `rail_model`: rail entries, folders, media and tooltip state computed from `RailSource`.
