# phoenix-settings-ui

User settings pages built on `AppHost`: devices, sessions, billing, boosts, subscriptions, games, platforms, profile activity, rewards, plus the settings state and shared widgets.

## Contents

`state.rs` (`SettingsState`, `Prefs`), `widgets.rs`, `dropdown.rs`, `editor.rs`, `voice_video.rs` (noise suppression modes, camera list, video backgrounds), `voice_page.rs` (the Voice and Video page behind the `VoicePageHost` trait: device selects, volume sliders, mic test, sensitivity, push-to-talk, input profile, camera preview, backgrounds, stream attenuation; the app keeps the block table, the entrance sound and the camera picker), one file per page. `billing_view.rs` renders the billing page (`Billing::<H>::PAGE`); `appearance.rs` holds the client theme resolution (`client_source`, `client_preset`, `effective_theme`), the theme banner, the limited theme with its countdown, the Nitro color themes and the Nitro app icon picker. `keybinds_view.rs` renders the custom keybinds editor behind the `KeybindsHost` trait (recording, push-to-talk labels, the portal notices and the voice channel picker); `system_view.rs` holds the hardware acceleration banner, the language picker, the connection tiles, the accessibility preview and `slider_row`. `gift.rs` renders the gift inventory blocks (Nitro gift promo, code redeem, gift badges, purchased gifts) and the subscriptions page (cards, payment section, squad card, credits). `nested.rs` renders the nested account pages (devices, account standing, two-factor setup with security keys, Family Center) behind the `NestedHost` trait, and keeps the account standing fetch. `view.rs` renders the settings frame behind the `SettingsViewHost` trait (sidebar with search and sub-sections, footer, content header, logout, hardware acceleration and changelog modals, sliders, theme cards, the devices page); the app keeps the page dispatch. `my_account.rs` renders the My Account page behind the `MyAccountHost` trait (info, security, standing, Family Center and removal rows); the app maps `AccountEdit` to its account edit flows and runs the removal checks. `pages.rs` holds the block tables of the remaining pages (data, appearance, accessibility, system and keybinds, language, activity, connections, developer, profiles, games, Nitro, boost, gifts, billing, voice sounds) as `Pages::<H>` constants behind the `PagesHost` trait; the app supplies the clips and overlay tables, connections, authorized apps and the update modal. `platforms.rs` maps connection tiles to their connect flow (`platform_kind`, `authorize_path`). `connections.rs` holds the linked accounts list, its fetch and the connect flow; `authorized_apps.rs` the authorized apps page with its deauthorize confirm; `account_view.rs` the My Account rows (masked values, reveal button, account standing, team ownership check). `blocks::save` applies a synced settings patch and rolls it back on error. Also `nitro.rs` (Nitro page), `privacy_notifications.rs`, `profile_activity.rs`, `widget_add.rs` (add widget modal), `slider.rs` (slider and meter bar), `emoticons.rs`, `art.rs` (illustrations and icons).
- `voice_sounds`: soundboard volume, entrance sound pickers and camera select of the Voice & Video page, generic over `VoicePageHost`.

## Dependencies

- Uses: `phoenix-backend`, `phoenix-base`, `phoenix-host`, `phoenix-i18n`, `phoenix-media`, `phoenix-model`, `phoenix-shell-ui`, `phoenix-theme`, `phoenix-ui-kit`, `phoenix-voice`, `phoenix-voice-session`.
- Used by: `phoenix-app`, `phoenix-discord`, `phoenix-mock`, `phoenix-modals-ui`.

## Testing

Has unit tests next to the code. Builds and tests go through the integrator (`phoenix-submit`), not a local cargo run. The crate's own tests are `cargo test -p phoenix-settings-ui`.

## Owner zone

Settings. Architecture overview: [docs/ARCHITECTURE.md](../../docs/ARCHITECTURE.md).
