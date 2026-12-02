# phoenix-backend

The contract between the UI and Discord: the `Backend` trait and `AppEvent` enum, state slices kept by the app, pure reducers, and the shared data types used as component props.

## Contents

`backend.rs` (`Backend`, `AppEvent`, `EventSink`), `state/` (compose, side, lists, selection, voice and view slices, plus `channel_target` (trap channel check and the channel a server opens on) and the `Slices` trait that UI crates read them through instead of one host method per field: sel, vc, view, my_id, sidebar_lists, me, user, guilds, guild, channel, compose, side, synced, local_prefs; `AppHost` takes it as a supertrait), `reducers/` (channel order and moves, pins, unread, parse, members: role styles, member lookups, role hierarchy; guild_admin: new channel kinds, incident lockdown; events: gateway event reducers for typing, presence, unread, users, guilds and DMs), `types/` (settings, sessions, billing, profile editor, voice, polls…), `perms.rs`, `reminders.rs`, `slash.rs`, `builtin_commands.rs` (built-in slash commands: list, option readers, text rewrites; the permission context is built by the app), `guard.rs`, `sidebar_rules.rs` (hide muted channels: which category headers stay, moved from phoenix-discord and re-exported there). Also `rest/` (REST flows shared by the UI: add friend, add server, discovery, guild tag and template, join flow, messages, nameplate, quests, search, shop), `hooks.rs` (gateway and voice hooks), `gateway_parity.rs`, `file_types.rs` (MIME and accepted upload types), `mobile_status.rs`, `role_gradient.rs` (gradient role colors), `saved_reminders.rs` (due times of saved message reminders), `stage.rs` (stage permissions and request to speak), `voice_flags.rs`, `voice_start_time.rs` (voice channel start time and status).

## Dependencies

- Uses: `phoenix-api`, `phoenix-base`, `phoenix-i18n`, `phoenix-model`, `phoenix-text`, `phoenix-theme`, `phoenix-voice`.
- Used by: `phoenix-app`, `phoenix-chat-ui`, `phoenix-discord`, `phoenix-home-ui`, `phoenix-host`, `phoenix-inbox-ui`, `phoenix-login-ui`, `phoenix-mock`, `phoenix-modals-ui`, `phoenix-nav-ui`, `phoenix-pickers-ui`, `phoenix-profile-ui`, `phoenix-settings-ui`, `phoenix-voice-session`, `phoenix-voice-ui`.

## Testing

Has unit tests next to the code. Builds and tests go through the integrator (`phoenix-submit`), not a local cargo run. The crate's own tests are `cargo test -p phoenix-backend`.

## Owner zone

Backend. Architecture overview: [docs/ARCHITECTURE.md](../../docs/ARCHITECTURE.md).
