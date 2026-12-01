# phoenix-home-ui

Home views: friends, DM home, shop, quests, Nitro, discovery. It holds the navigation state, the friends data model, the add-friend form, the Nitro page, the Active Now column and the discovery/app launcher views. The rest of the friends page (header, list, add-friend panel) and the message requests page are still in phoenix-app.

## Contents

- `state.rs`: `NavState`, tabs, overlays.
- `host.rs`: `HomeHost` (Nitro page) and `FriendsHost` (Active Now column), both on top of `AppHost`, implemented by `PhoenixApp` in `ui/home/home_host.rs`.
- `friends/`: `model` (filters, ordering, Active Now cards), `parts` (leaf widgets), `active_now` (the Active Now column, generic over `H: FriendsHost`), unit tests.
- `nitro/`, `requests/`, `add_friend.rs`, `discovery*.rs`, `app_launcher*.rs`.

## Dependencies

- Uses: `phoenix-api`, `phoenix-backend`, `phoenix-base`, `phoenix-host`, `phoenix-i18n`, `phoenix-model`, `phoenix-text`, `phoenix-theme`, `phoenix-ui-kit`.
- Used by: `phoenix-app`, `phoenix-discord`.

## Testing

Unit tests live next to the code (`friends/tests.rs`). Run `cargo test -p phoenix-home-ui`.

## Owner zone

Home. Architecture overview: [docs/ARCHITECTURE.md](../../docs/ARCHITECTURE.md).
