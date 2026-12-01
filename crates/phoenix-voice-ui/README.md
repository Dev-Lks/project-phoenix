# phoenix-voice-ui

Voice and call UI components: call view layout, call toasts, activities, Go Live, voice effects and the voice panel pieces (icons, layout box, speaking rings, connection and privacy popout bodies).

## Contents

`call.rs`, `layout.rs`, `call_toasts.rs`, `activity.rs`, `go_live.rs`, `effects.rs`, `panel.rs`, `panel_view.rs`, `panel_ui.rs`.

`panel_ui.rs` holds the voice connection panel, the voice user rows, the audio and camera menus, the noise popout, the connection popout and their overlays, generic over `H: VoicePanelHost`. The trait lives in `panel_host.rs`; `phoenix-app` implements it in `ui/voice_panel.rs` and keeps only glue (target size experiment, media failure modal, speaking avatars).

`stage.rs` holds the Stage permission math. `stage_view.rs` renders the Stage channel (audience sidebar, start screen, header pieces, bottom tray, leave menu) generically over `H: StageHost`, a trait defined there and implemented by `PhoenixApp` in `ui/stage.rs`.

## Dependencies

- Uses: `phoenix-backend`, `phoenix-base`, `phoenix-host`, `phoenix-i18n`, `phoenix-model`, `phoenix-search-ui` (fuzzy match), `phoenix-settings-ui` (sliders, noise modes), `phoenix-text`, `phoenix-theme`, `phoenix-ui-kit`, `phoenix-voice`, `phoenix-voice-session`, `gpui-component` (audience search input, tooltips).
- Used by: `phoenix-app`, `phoenix-chat-ui`.

## Testing

Has unit tests next to the code. Builds and tests go through the integrator (`phoenix-submit`), not a local cargo run. The crate's own tests are `cargo test -p phoenix-voice-ui`.

## Owner zone

Voice UI. Architecture overview: [docs/ARCHITECTURE.md](../../docs/ARCHITECTURE.md).
