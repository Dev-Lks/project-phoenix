# phoenix-voice-ui

Voice and call UI components: call view layout, call toasts, activities, Go Live, voice effects and the voice panel pieces (icons, layout box, speaking rings, connection and privacy popout bodies).

## Contents

`call.rs`, `layout.rs`, `call_toasts.rs`, `activity.rs`, `go_live.rs`, `effects.rs`, `panel.rs`, `panel_view.rs`.

`voice_row.rs` holds the sidebar voice row pieces (hidden names, collapsed avatars, Stage audience, options button, stream preview cache and hover card, profile stream card) over `H: VoiceRowHost`. `pip.rs` is the picture-in-picture math and saved state; `pip_view.rs` renders the floating call card over `H: PipHost: VoiceRowHost`. Both traits are implemented by `PhoenixApp` in `ui/voice_row.rs` and `ui/pip.rs`.

`stage.rs` holds the Stage permission math. `stage_view.rs` renders the Stage channel (audience sidebar, start screen, header pieces, bottom tray, leave menu) generically over `H: StageHost`, a trait defined there and implemented by `PhoenixApp` in `ui/stage.rs`.

## Dependencies

- Uses: `phoenix-api`, `phoenix-backend`, `phoenix-base`, `phoenix-host`, `phoenix-i18n`, `phoenix-media` (deferred overlay), `phoenix-model`, `phoenix-search-ui` (fuzzy match), `phoenix-theme`, `phoenix-ui-kit`, `phoenix-voice`, `gpui-component` (audience search input).
- Used by: `phoenix-app`, `phoenix-chat-ui`.

## Testing

Has unit tests next to the code. Builds and tests go through the integrator (`phoenix-submit`), not a local cargo run. The crate's own tests are `cargo test -p phoenix-voice-ui`.

## Owner zone

Voice UI. Architecture overview: [docs/ARCHITECTURE.md](../../docs/ARCHITECTURE.md).
