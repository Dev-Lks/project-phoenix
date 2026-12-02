# phoenix-discord

The real Discord implementation of `Backend`: drives phoenix-api and phoenix-voice, keeps the message store and caches, converts gateway events into `AppEvent`s and executes UI actions and commands.

## Contents

`lib.rs` (`DiscordBackend`, `impl Backend`), `convert/`, `message_store.rs`, `msg_cache.rs`, `store.rs`, `subscriptions.rs`, `actions_exec.rs`, `commands_exec.rs`, `presence_parse.rs` (activities, badges, profiles, member list rows and ranges, with their tests), `inbox.rs`, `pins.rs`, `profile_*.rs`, `snapshot.rs`. Also `account.rs` (login, MFA, captcha, account sync), `nav.rs` (guild folders, channel visibility, nav snapshot), `history.rs` (message pages and warm-up of recent channels), `people.rs` and `self_presence.rs` (custom status, idle and AFK), `expressions.rs` (usable emojis and stickers), `forum_unreads.rs`, `thread_members.rs`, `member_list_id.rs`, `squad.rs`, `profile_edit.rs`, `profile_games.rs`, `profile_widgets.rs`, `collectibles_shop.rs`, `dave_key.rs` (DAVE key store in the keyring), `qos_store.rs`, `preupload.rs` (attachments uploaded before send), `http.rs` (CDN HTTP client with host allowlist), `network.rs` (online state watcher).

## Dependencies

- Uses: `phoenix-api`, `phoenix-backend`, `phoenix-base`, `phoenix-home-ui`, `phoenix-i18n`, `phoenix-inbox-ui`, `phoenix-media`, `phoenix-model`, `phoenix-settings-ui`, `phoenix-theme`, `phoenix-ui-kit`, `phoenix-voice`.
- Used by: `phoenix-app`, `phoenix-mock`.

## Testing

Has unit tests next to the code. Builds and tests go through the integrator (`phoenix-submit`), not a local cargo run. The crate's own tests are `cargo test -p phoenix-discord`.

## Owner zone

Backend. Architecture overview: [docs/ARCHITECTURE.md](../../docs/ARCHITECTURE.md).
