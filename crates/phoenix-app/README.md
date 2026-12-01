# phoenix-app

The desktop application and the only binary: `PhoenixApp`, the window, `AppHost` implementation, event handling and render root, plus every UI module not yet moved to a feature crate (see docs/REFACTOR_PLAN.md).

## Contents

`app.rs` (`PhoenixApp`, `handle_event`), `app/render.rs`, `host.rs` (`impl AppHost`), `ui/` (remaining views), `actions/`, `commands/`, `automation.rs` (`impl AutomationHost`, tools in `phoenix-automation`), `voice/`, `notifications/`, `tray/`, `deeplink/`, `updater.rs`, `tools/` (render examples are in `phoenix-shots`).

## Dependencies

- Uses: `phoenix-api`, `phoenix-backend`, `phoenix-base`, `phoenix-chat-ui`, `phoenix-discord`, `phoenix-home-ui`, `phoenix-host`, `phoenix-i18n`, `phoenix-inbox-ui`, `phoenix-login-ui`, `phoenix-media`, `phoenix-mock`, `phoenix-modals-ui`, `phoenix-model`, `phoenix-nav-ui`, `phoenix-pickers-ui`, `phoenix-profile-ui`, `phoenix-search-ui`, `phoenix-settings-ui`, `phoenix-text`, `phoenix-theme`, `phoenix-ui-kit`, `phoenix-voice`, `phoenix-voice-session`, `phoenix-voice-ui`.
- Used by: nothing yet (top of the graph).

## Testing

Has unit tests next to the code and integration tests in `tests/`. Builds and tests go through the integrator (`phoenix-submit`), not a local cargo run. The crate's own tests are `cargo test -p phoenix-app`.

## Owner zone

Integrator / shell. Architecture overview: [docs/ARCHITECTURE.md](../../docs/ARCHITECTURE.md).
