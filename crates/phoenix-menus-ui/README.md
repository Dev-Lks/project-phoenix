# phoenix-menus-ui

Context menus and member list pieces that do not need `PhoenixApp`.

## Contents

- `host.rs`: `MenusHost`, the menu-only host trait (extends `AppHost`): image copy and save, file download, friend removal and block confirmations, mention insertion, role settings, group DM cleanup, changelog.
- `builders.rs`, `simple.rs`: menus generic over `H: MenusHost` (image, friend row, channel and role mentions, image viewer, settings "more", DM "more", attachment links, profile role).
- `nav.rs`: mute durations, permission bits and CDN links used by the server and channel menus.
- `items.rs`, `links.rs`, `textarea.rs`, `announce.rs`: menu item helpers, link parsing, textarea menu layout, announcement options.
- `member_list.rs`, `member_tags.rs`, `activity.rs`: member list rows, tags and activity summaries.

## Dependencies

- Uses: `phoenix-backend`, `phoenix-host`, `phoenix-i18n`, `phoenix-media`, `phoenix-model`, `phoenix-theme`, `phoenix-ui-kit`.
- Used by: `phoenix-app` (`ui/extra_menus.rs`, `ui/nav_menus.rs` and `ui/members.rs` keep the `PhoenixApp` glue and re-export these items).

## Testing

`cargo test -p phoenix-menus-ui`. Builds go through the integrator (`phoenix-submit`).

## Owner zone

Menus. Architecture overview: [docs/ARCHITECTURE.md](../../docs/ARCHITECTURE.md).
