# phoenix-app

The desktop application and the only binary: `PhoenixApp`, the window, `AppHost` implementation, event handling and render root, plus every UI module not yet moved to a feature crate (see docs/REFACTOR_PLAN.md).

## Contents

`app.rs` (`PhoenixApp`, `handle_event`), `app/render.rs`, `host.rs` (`impl AppHost`), `ui/` (remaining views), `actions/`, `commands/`, `automation.rs` (`impl AutomationHost`, tools in `phoenix-automation`), `voice/`, `notifications/`, `tray/`, `deeplink/`, `updater.rs`, `tools/` (render examples are in `phoenix-shots`). Also `slices.rs` (`impl Slices` and `UiSlices`), `host/` (rail, forum, keybind and shared host impls), `auth/` (login gate, QR and MFA flow), `shortcuts.rs` and `shortcuts/` (key bindings, Escape and message shortcuts, help overlay), `desktop_host.rs` (`impl DesktopHost`), `clips.rs`, `streamer.rs` and `sounds.rs` (host impls and re-exports from `phoenix-voice-ui` and `phoenix-desktop`), `app_menu.rs` (macOS app menu), `assets.rs` (app icon and asset source), `fonts.rs` (name and role name text with gradients), `presence.rs` (profile popout requests), `history_ui.rs` (inline layout choice), `keybinds.rs` (keybind editing), `tts.rs` (text to speech of messages), `demo_account.rs` (offline demo account), `diagnostics.rs` (version line and diagnostics), `hwaccel.rs` (hardware acceleration pref and GPU selection at startup), `local_update.rs`.

## Dependencies

- Uses: `phoenix-api`, `phoenix-backend`, `phoenix-base`, `phoenix-chat-ui`, `phoenix-discord`, `phoenix-home-ui`, `phoenix-host`, `phoenix-i18n`, `phoenix-inbox-ui`, `phoenix-login-ui`, `phoenix-media`, `phoenix-mock`, `phoenix-modals-ui`, `phoenix-model`, `phoenix-nav-ui`, `phoenix-pickers-ui`, `phoenix-profile-ui`, `phoenix-search-ui`, `phoenix-settings-ui`, `phoenix-text`, `phoenix-theme`, `phoenix-ui-kit`, `phoenix-voice`, `phoenix-voice-session`, `phoenix-voice-ui`.
- Used by: nothing yet (top of the graph).

## Testing

Has unit tests next to the code and integration tests in `tests/`. Builds and tests go through the integrator (`phoenix-submit`), not a local cargo run. The crate's own tests are `cargo test -p phoenix-app`.

## Owner zone

Integrator / shell. Architecture overview: [docs/ARCHITECTURE.md](../../docs/ARCHITECTURE.md).
