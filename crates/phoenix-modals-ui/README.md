# phoenix-modals-ui

Modals and the server settings sections: channel settings and permissions, create channel, member, nickname, privacy, webhooks, gift Nitro, stream feedback, the create event wizard (`EventHost`), the report flow (state, leaf widgets, previews and the full modal behind `ReportHost`), the server notification settings (`NotifyHost`), the poll creation modal (`PollHost`), the update modal (`UpdateHost`), and the shared settings form/layout.

## Contents

`server_settings/`, `channel_settings.rs`, `channel_perms*.rs`, `create_channel.rs`, `create_event.rs`, `report.rs`, `report_view.rs`, `update.rs`, `guild_notify.rs`, `poll_create.rs`, `settings_form.rs`, `settings_layout.rs`, `save_batch.rs`, `webhooks.rs`, `host.rs`.
Modals and the server settings sections: channel settings and permissions, create channel, member, nickname, privacy, webhooks, gift Nitro, stream feedback, the create event wizard (`EventHost`), the report flow (state, leaf widgets, previews and the full modal behind `ReportHost`), the server notification settings (`NotifyHost`), the poll creation modal (`PollHost`), and the shared settings form/layout.

## Contents

`server_settings/`, `channel_settings.rs`, `channel_perms*.rs`, `create_channel.rs`, `create_event.rs`, `report.rs`, `report_view.rs`, `update.rs`, `guild_notify.rs`, `poll_create.rs`, `settings_form.rs`, `settings_layout.rs`, `save_batch.rs`, `webhooks.rs`, `host.rs`.
Modals and the server settings sections: channel settings and permissions, create channel, member, nickname, privacy, webhooks, gift Nitro, stream feedback, the create event wizard (`EventHost`), the report flow (state, leaf widgets, previews and the full modal behind `ReportHost`), the group DM / folder modals and rail moves (`GdmHost`), the account edit flows (password, username, email, phone, confirmations), the app install / OAuth authorize modal (`AppInstallHost`), and the shared settings form/layout.

## Contents

`server_settings/`, `channel_settings.rs`, `channel_perms*.rs`, `create_channel.rs`, `create_event.rs`, `report.rs`, `report_view.rs`, `update.rs`, `gdm.rs`, `account_edit.rs`, `app_install.rs`, `settings_form.rs`, `settings_layout.rs`, `save_batch.rs`, `webhooks.rs`, `host.rs`.
`server_settings/`, `channel_settings.rs`, `channel_perms*.rs`, `create_channel.rs`, `create_event.rs`, `report.rs`, `report_view.rs`, `gdm.rs`, `account_edit.rs`, `app_install.rs`, `settings_form.rs`, `settings_layout.rs`, `save_batch.rs`, `webhooks.rs`, `host.rs`.

## Dependencies

- Uses: `phoenix-api`, `phoenix-backend`, `phoenix-base`, `phoenix-host`, `phoenix-i18n`, `phoenix-media`, `phoenix-members-ui`, `phoenix-model`, `phoenix-settings-ui`, `phoenix-text`, `phoenix-theme`, `phoenix-ui-kit`.
- Used by: `phoenix-app`, `phoenix-pickers-ui`.

## Testing

Has unit tests next to the code. Builds and tests go through the integrator (`phoenix-submit`), not a local cargo run. The crate's own tests are `cargo test -p phoenix-modals-ui`.

## Owner zone

Modals. Architecture overview: [docs/ARCHITECTURE.md](../../docs/ARCHITECTURE.md).
