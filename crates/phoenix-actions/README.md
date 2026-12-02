# phoenix-actions

Protected HTTP actions (thread edits, membership, notification settings, admin calls) written once against the `ActionHost` trait.

## Contents

`host.rs` (`ActionHost: AppHost`: `action`, `send_action`, `admin`, `admin_toast`, `thread_state` and every thread write: archive, lock, pin, tags, join, leave, notify, mute), `thread.rs` (request bodies that follow the client, `Place` locations), `reminders.rs` (reminder list of the inbox tab), `message.rs` (reminders), `user.rs` (ignore list, member roles, voice moderation), `channel.rs` (channel and category moves), `admin.rs` (privacy lists, lockdown), `guard.rs` (tests of the protected writes guard).

Every request goes through `Backend::action`, so the guard in `phoenix-backend::guard` still refuses writes unless the user turned them on. The guard tests check that writes stay off by default, that agents can never moderate, and that no example in `crates/phoenix-shots/examples` enables them.

phoenix-app implements `ActionHost` in `crates/phoenix-app/src/host.rs` (chat menu, guild channel list, `channel_mut`, `member_roles_mut`) and re-exports these modules from `actions::*`. `ForumHost` extends `ActionHost`.

## Dependencies

- Uses: `phoenix-api`, `phoenix-backend`, `phoenix-host`, `phoenix-i18n`, `phoenix-model` (tests: `phoenix-discord`).
- Used by: `phoenix-app`, `phoenix-forum-ui`.

## Testing

`cargo test -p phoenix-actions`.

## Owner zone

Actions. Architecture overview: [docs/ARCHITECTURE.md](../../docs/ARCHITECTURE.md).
