# phoenix-home-ui

Home views: friends, DM home, shop, quests, Nitro, discovery. It holds the navigation state and saved navigation prefs, the whole friends page (header, tabs, list, rows, empty states, Add Friend panel, Active Now column), the message requests page, the channel topic popout, the Nitro page, the discovery page (generic over `DiscoveryHost`), the app launcher views and the Add a Server modal. phoenix-app keeps the glue (`ui/home/home_host.rs`, prefs file path, `PhoenixApp` navigation methods).

## Contents

- `state.rs`: `NavState`, tabs, overlays. Also `app_launcher_view.rs` (app launcher details).
- `host.rs`: `HomeHost` (Nitro page) and `FriendsHost` (friends page, message requests, topic popout), and `DiscoveryHost` (discovery page), all on top of `AppHost`, implemented by `PhoenixApp` in `ui/home/home_host.rs`. `FriendsHost::show_overlay` is provided by default on `UiSlices`.
- `prefs.rs`: `NavPrefs`, the parse/serialize format of `navigation.txt`.
- `topic.rs`: channel topic popout, generic over `H: FriendsHost`.
- `friends/`: `model` (filters, ordering, Active Now cards), `parts` (leaf widgets), `active_now` (the Active Now column), `view` (header, list, rows, Add Friend panel), all generic over `H: FriendsHost`, unit tests.
- `invite.rs`: invite flows and overlays (preview and join by code, invite link dialog with friend search and direct sends, leave server confirm, stub modal, the shared invite modal frame and preview card), generic over `H: InviteHost` (a `FriendsHost` extension, implemented in `phoenix-app/src/ui/invite.rs`). `AddServerHost` now extends `InviteHost`.
- `requests/`: `model`, `invite`, `view` (message requests page and `answer_message_request`).
- `add_server.rs`: the Add a Server modal (templates, intent, customize, join by invite) and `submit_create_guild`, generic over `H: AddServerHost` (a `FriendsHost` extension declared in that file, implemented in `phoenix-app/src/ui/add_server.rs`), unit tests.
- `nitro/`, `requests/`, `add_friend.rs`, `app_launcher*.rs`.
- `discovery.rs` (parsing and layout math), `discovery_view.rs` (stateless pieces), `discovery_page.rs` (server and app directory pages).

- `nav.rs`: overlay resets, folder toggles, saved navigation prefs and DM ordering on `NavState`.

## Dependencies

- Uses: `phoenix-api`, `phoenix-backend`, `phoenix-base`, `phoenix-host`, `phoenix-i18n`, `phoenix-model`, `phoenix-modals-ui`, `phoenix-shell-ui`, `phoenix-text`, `phoenix-theme`, `phoenix-ui-kit`.
- Used by: `phoenix-app`, `phoenix-discord`.

## Testing

Unit tests live next to the code (`friends/tests.rs`, `prefs.rs`, `requests/view.rs`). Run `cargo test -p phoenix-home-ui`.

## Owner zone

Home. Architecture overview: [docs/ARCHITECTURE.md](../../docs/ARCHITECTURE.md).

`slices.rs`: `UiSlices: Slices` adds `nav` and `composer` (types from this crate and gpui-component), so nav-ui, chat-ui and home-ui read them without per-field host methods.
