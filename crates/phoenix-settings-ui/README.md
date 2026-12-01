# phoenix-settings-ui

User settings pages built on `AppHost`: devices, sessions, billing, boosts, subscriptions, games, platforms, profile activity, rewards, plus the settings state and shared widgets.

## Contents

`state.rs` (`SettingsState`, `Prefs`), `widgets.rs`, `dropdown.rs`, `editor.rs`, `voice_video.rs` (noise suppression modes, camera list, video backgrounds), one file per page. `billing_view.rs` renders the billing page (`Billing::<H>::PAGE`); `appearance.rs` holds the client theme resolution (`client_source`, `client_preset`, `effective_theme`), the theme banner, the limited theme with its countdown, the Nitro color themes and the Nitro app icon picker.

## Dependencies

- Uses: `phoenix-backend`, `phoenix-host`, `phoenix-i18n`, `phoenix-model`, `phoenix-theme`, `phoenix-ui-kit`, `phoenix-voice`, `phoenix-voice-session`.
- Used by: `phoenix-app`, `phoenix-discord`, `phoenix-mock`, `phoenix-modals-ui`.

## Testing

Has unit tests next to the code. Builds and tests go through the integrator (`phoenix-submit`), not a local cargo run. The crate's own tests are `cargo test -p phoenix-settings-ui`.

## Owner zone

Settings. Architecture overview: [docs/ARCHITECTURE.md](../../docs/ARCHITECTURE.md).
