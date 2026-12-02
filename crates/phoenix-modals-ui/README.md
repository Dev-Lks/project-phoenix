# phoenix-modals-ui

Modals and the server settings sections: channel settings and permissions, create channel, member, nickname, privacy, webhooks, gift Nitro, stream feedback, the create event wizard (`EventHost`), the report flow (state, leaf widgets, previews and the full modal behind `ReportHost`), the group DM / folder modals and rail moves (`GdmHost`), the account edit flows, the app install / OAuth authorize modal (`AppInstallHost`), the server notification settings (`NotifyHost`), the poll creation modal (`PollHost`), the update modal (`UpdateHost`), the small windows (accept invite `AcceptInviteHost`, leaving link `LeaveLinkHost`, custom status `CustomStatusHost`, voice channel status `VoiceStatusHost`, active threads `ActiveThreadsHost`, spam and pending friend requests `FriendRequestsHost`, super reactions upsell `BurstUpsellHost`, forward `ForwardHost`, reactions list `ReactionsHost`, group DM cleanup `GdmCleanupHost`, follow announcement channel `FollowHost`), the generic text form behind `FormHost` (builders `confirm`, `alert`, `edit_upload`, its own `prepare`, and `open_form` so any crate can open one), the open modal slot `view::ModalView` behind `ViewHost` (a crate opens its own window as a boxed view without a new `Modal` variant), and the shared settings form/layout.

## Contents

`server_settings/`, `channel_settings.rs`, `channel_perms*.rs`, `create_channel.rs`, `create_event.rs`, `report.rs`, `report_view.rs`, `update.rs`, `guild_notify.rs`, `poll_create.rs`, `settings_form.rs`, `settings_layout.rs`, `save_batch.rs`, `webhooks.rs`, `host.rs`, `gdm.rs`, `account_edit.rs`, `app_install.rs`, `accept_invite.rs`, `leave_link.rs`, `custom_status.rs`, `voice_status.rs`, `active_threads.rs`, `friend_requests.rs`, `burst_upsell.rs`, `forward.rs`, `reactions.rs`, `gdm_cleanup.rs`, `follow.rs`, `form.rs`, `view.rs`. Each window keeps its own host trait in its file; the app only implements them and keeps the code that touches its `Modal` enum. `view::Simple` wraps a state and a render function (optional prepare, optional state exposure to `slot`) as a `ModalView`, so a window that only opens and renders needs no `Modal` variant in the app. Also `card.rs` (shared modal card), `fields.rs` (UTF-16 field limits, labels), `file_pick.rs`, `channel_overview.rs`, `channel_perms_data.rs` (permission rows per channel type), `countries.rs`, `gift_nitro.rs`, `ignore.rs`, `report_raid.rs`, `role_links.rs` (linked role rules), `stream_feedback.rs`, `voice_pick.rs` (voice channel pick and switch).
`server_settings/`, `channel_settings.rs`, `channel_perms*.rs`, `create_channel.rs`, `create_event.rs`, `report.rs`, `report_view.rs`, `update.rs`, `guild_notify.rs`, `poll_create.rs`, `settings_form.rs`, `settings_layout.rs`, `save_batch.rs`, `webhooks.rs`, `host.rs`.

## Dependencies

- Uses: `phoenix-api`, `phoenix-backend`, `phoenix-base`, `phoenix-host`, `phoenix-i18n`, `phoenix-media`, `phoenix-members-ui`, `phoenix-model`, `phoenix-settings-ui`, `phoenix-desktop`, `phoenix-text`, `phoenix-theme`, `phoenix-ui-kit`.
- Used by: `phoenix-app`, `phoenix-pickers-ui`.

## Testing

Has unit tests next to the code. Builds and tests go through the integrator (`phoenix-submit`), not a local cargo run. The crate's own tests are `cargo test -p phoenix-modals-ui`.

## Owner zone

Modals. Architecture overview: [docs/ARCHITECTURE.md](../../docs/ARCHITECTURE.md).

`ModalsHost` extends `phoenix_actions::ActionHost`: `admin`, `admin_toast`, `developer_mode` and `guild_tag` come from there or from default methods, so the app only implements what needs its own state.
