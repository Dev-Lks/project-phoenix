# phoenix-menus-ui

Context menus and member list pieces that do not need `PhoenixApp`.

## Contents

- `host.rs`: `MenusHost`, the menu-only host trait (extends `AppHost`): image copy and save, file download, friend removal and block confirmations, mention insertion, role settings, group DM cleanup, changelog.
- `builders.rs`, `simple.rs`: menus generic over `H: MenusHost` (image, friend row, channel and role mentions, image viewer, settings "more", DM "more", attachment links, profile role).
- `nav.rs`: mute durations, permission bits and CDN links used by the server and channel menus.
- `items.rs`, `links.rs`, `textarea.rs`, `announce.rs`: menu item helpers, link parsing, textarea menu layout, announcement options.
- `extra.rs`: profile overflow, mod view roles, soundboard sound, boost goal and wishlist menus, generic over `MenusHost`.
- `extra_view.rs`: textarea and spellcheck menu, search result menu, quest menus and security key menu, generic over `ExtraMenusHost: MenusHost`.
- `extra_state.rs`: open state and `Target` of the extra menus, anchored placement, relationship and security key confirmations, image copy and save-as downloads (default methods of `MenusHost` and `ExtraMenusHost`).
- `nav_view.rs`: nav menu target and open state, bell toggles, mute and notification level items, forum post and server flag checks, generic over `NavMenusHost`.
- `nav_build.rs`: full nav context menus (channel, DM, category, server, folder, bells, voice header) and the server dropdown, generic over `NavBuildHost` (on top of `NavMenusHost`, `MenusHost`, `UiSlices` and `FavoritesHost`). The favorites menus and the rail "Move to" submenu are default methods; the host only supplies the folder tree and the move.
- Tags, activity summaries, group titles and row dimming live in `phoenix-members-ui`.

## Dependencies

- Uses: `phoenix-backend`, `phoenix-host`, `phoenix-i18n`, `phoenix-media`, `phoenix-model`, `phoenix-theme`, `phoenix-ui-kit`.
- Used by: `phoenix-app` (`ui/extra_menus.rs`, `ui/nav_menus.rs` keep the `PhoenixApp` glue and re-export these items).

## Testing

`cargo test -p phoenix-menus-ui`. Builds go through the integrator (`phoenix-submit`).

## Owner zone

Menus. Architecture overview: [docs/ARCHITECTURE.md](../../docs/ARCHITECTURE.md).
- `user_menu`: the user context menu, generic over `UserMenuHost: MenusHost`.
