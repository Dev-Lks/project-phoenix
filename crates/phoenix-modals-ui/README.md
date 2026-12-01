# phoenix-modals-ui

Modals and the server settings sections: channel settings and permissions, create channel, member, nickname, privacy, webhooks, gift Nitro, stream feedback, the create event wizard (`EventHost`), the report flow (state, leaf widgets, previews and the full modal behind `ReportHost`), the group DM / folder modals and rail moves (`GdmHost`), the account edit flows, the app install / OAuth authorize modal (`AppInstallHost`), the server notification settings (`NotifyHost`), the poll creation modal (`PollHost`), the update modal (`UpdateHost`), the small windows (accept invite `AcceptInviteHost`, leaving link `LeaveLinkHost`, custom status `CustomStatusHost`, voice channel status `VoiceStatusHost`, active threads `ActiveThreadsHost`, spam and pending friend requests `FriendRequestsHost`, super reactions upsell `BurstUpsellHost`, forward `ForwardHost`, reactions list `ReactionsHost`, group DM cleanup `GdmCleanupHost`, follow announcement channel `FollowHost`), the generic text form behind `FormHost`, and the shared settings form/layout.

## Contents

`server_settings/`, `channel_settings.rs`, `channel_perms*.rs`, `create_channel.rs`, `create_event.rs`, `report.rs`, `report_view.rs`, `update.rs`, `guild_notify.rs`, `poll_create.rs`, `settings_form.rs`, `settings_layout.rs`, `save_batch.rs`, `webhooks.rs`, `host.rs`.
Modals and the server settings sections: channel settings and permissions, create channel, member, nickname, privacy, webhooks, gift Nitro, stream feedback, the create event wizard (`EventHost`), the report flow (state, leaf widgets, previews and the full modal behind `ReportHost`), the server notification settings (`NotifyHost`), the poll creation modal (`PollHost`), and the shared settings form/layout.

## Contents

`server_settings/`, `channel_settings.rs`, `channel_perms*.rs`, `create_channel.rs`, `create_event.rs`, `report.rs`, `report_view.rs`, `update.rs`, `guild_notify.rs`, `poll_create.rs`, `settings_form.rs`, `settings_layout.rs`, `save_batch.rs`, `webhooks.rs`, `host.rs`.
Modals and the server settings sections: channel settings and permissions, create channel, member, nickname, privacy, webhooks, gift Nitro, stream feedback, the create event wizard (`EventHost`), the report flow (state, leaf widgets, previews and the full modal behind `ReportHost`), the group DM / folder modals and rail moves (`GdmHost`), the account edit flows (password, username, email, phone, confirmations), the app install / OAuth authorize modal (`AppInstallHost`), and the shared settings form/layout.

## Contents

`server_settings/`, `channel_settings.rs`, `channel_perms*.rs`, `create_channel.rs`, `create_event.rs`, `report.rs`, `report_view.rs`, `update.rs`, `gdm.rs`, `account_edit.rs`, `app_install.rs`, `settings_form.rs`, `settings_layout.rs`, `save_batch.rs`, `webhooks.rs`, `host.rs`.
`server_settings/`, `channel_settings.rs`, `channel_perms*.rs`, `create_channel.rs`, `create_event.rs`, `report.rs`, `report_view.rs`, `gdm.rs`, `account_edit.rs`, `app_install.rs`, `settings_form.rs`, `settings_layout.rs`, `save_batch.rs`, `webhooks.rs`, `host.rs`.
`server_settings/`, `channel_settings.rs`, `channel_perms*.rs`, `create_channel.rs`, `create_event.rs`, `report.rs`, `report_view.rs`, `update.rs`, `gdm.rs`, `account_edit.rs`, `app_install.rs`, `guild_notify.rs`, `poll_create.rs`, `accept_invite.rs`, `leave_link.rs`, `custom_status.rs`, `voice_status.rs`, `active_threads.rs`, `friend_requests.rs`, `burst_upsell.rs`, `forward.rs`, `reactions.rs`, `gdm_cleanup.rs`, `follow.rs`, `form.rs`, `settings_form.rs`, `settings_layout.rs`, `save_batch.rs`, `webhooks.rs`, `host.rs`. Each window keeps its own host trait in its file; the app only implements them and keeps the code that touches its `Modal` enum.

## Dependencies

- Uses: `phoenix-api`, `phoenix-backend`, `phoenix-base`, `phoenix-host`, `phoenix-i18n`, `phoenix-media`, `phoenix-members-ui`, `phoenix-model`, `phoenix-settings-ui`, `phoenix-desktop`, `phoenix-text`, `phoenix-theme`, `phoenix-ui-kit`.
- Used by: `phoenix-app`, `phoenix-pickers-ui`.

## Testing

Has unit tests next to the code. Builds and tests go through the integrator (`phoenix-submit`), not a local cargo run. The crate's own tests are `cargo test -p phoenix-modals-ui`.

## Owner zone

Modals. Architecture overview: [docs/ARCHITECTURE.md](../../docs/ARCHITECTURE.md).
