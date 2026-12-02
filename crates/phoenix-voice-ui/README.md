# phoenix-voice-ui

Voice and call UI components: call view layout, call toasts, activities, Go Live, voice effects and the voice panel pieces (icons, layout box, speaking rings, connection and privacy popout bodies).

## Contents

`call.rs`, `layout.rs`, `call_toasts.rs`, `activity.rs`, `go_live.rs`, `go_live_modal.rs`, `effects.rs`, `panel.rs`, `panel_view.rs`, `panel_ui.rs`. Also `call_tile.rs`, `call_layers.rs`, `call_bar.rs` and `call_controls.rs` (call tiles, layout layers and bottom controls).

`go_live_modal.rs` renders the Go Live source picker and its quality menu generically over `H: GoLiveHost` (modal state access and the Nitro upsell), implemented by `PhoenixApp` in `ui/modals/go_live.rs`.

`call_menus_view.rs` renders the call tray menus (More and Manage streams: grid, camera, toasts, region, stream quality), generic over `H: CallMenusHost: ModalsHost` (call region, invite, settings page, stream feedback), implemented in `ui/call_menus.rs`. `activity_view.rs` draws the activity tiles and the playing badge of call tiles, with the application info cache, generic over `H: ActivityHost`. `game_overlay.rs` is the Windows game overlay window (voice members, clip messages), generic over `H: OverlayHost`.

`device_suggest.rs` tracks audio devices plugged in during a call and renders the switch device modal, generic over `H: DeviceSuggestHost` (local prefs, modal state), implemented by `PhoenixApp` in `ui/device_suggest.rs`.

`call_header.rs` holds the call header pieces (stream title, viewers, low FPS warning, LIVE and quality pill), the lobby background and subtitle, and the solo invite tile.

`panel_ui.rs` holds the voice connection panel, the voice user rows, the audio and camera menus, the noise popout, the connection popout and their overlays, generic over `H: VoicePanelHost`. The trait lives in `panel_host.rs`; `phoenix-app` implements it in `ui/voice_panel.rs` and keeps only glue (target size experiment, media failure modal, speaking avatars).

`voice_row.rs` holds the sidebar voice row pieces (hidden names, collapsed avatars, Stage audience, options button, stream preview cache and hover card, profile stream card) over `H: VoiceRowHost`. `pip.rs` is the picture-in-picture math and saved state; `pip_view.rs` renders the floating call card over `H: PipHost: VoiceRowHost`. Both traits are implemented by `PhoenixApp` in `ui/voice_row.rs` and `ui/pip.rs`.

`call_room.rs` holds the voice lobby, the call top bar, the stream context menu (volume and attenuation sliders from `phoenix-settings-ui`), the private call avatars, the split resize handle and the popped-out placeholder. The app implements `CallRoomHost` (voice controls, locked channels) on top of `StageHost`. `call_access.rs` holds the call visibility and permission checks (active call, private split, lobby channel, full channel, solo tile) on `VoicePanelHost`; `CallRoomHost` uses them as default methods.

`call_screen.rs` renders the whole call screen: the guild call view with its grid or focused tiles, stage layers, overlays and chat column, and the split private call view. It builds the tile list, the stream and user tile bodies and the tile backgrounds, and reports drawn video sizes to the voice session. Everything app specific (lobby, chat, toasts, call menus, activities, header status, profile themes, avatar colors, voice effects) comes through `CallRoomHost`, which now also requires `VoicePanelHost`.

`call_popout.rs` is the detached call window: its handle, the tile grid with live video, the mic, deafen, hang up and fullscreen controls. It is generic over `H: CallPopoutHost: CallRoomHost + PipHost`, which only adds the cached avatar color; `PhoenixApp` implements it in `ui/call_popout.rs`.

`speaking.rs` draws the speaking avatar (first frame while silent, animated layer while speaking) and its decoration variant. `panel_host.rs` also keeps the target size experiment cache behind the default `VoicePanelHost::enlarge_targets`.

`clips.rs` is the game clips recorder: the rolling H.264 buffer of the captured window (Windows only), saving the last 30, 60 or 120 seconds to an MP4, and the sidebar activity row. `start`, `save`, `stop` and `activity` are generic over `H: ClipsHost` (access to the `Clips` state), implemented by `PhoenixApp` in `clips.rs`.

`stage.rs` holds the Stage permission math. `stage_view.rs` renders the Stage channel (audience sidebar, start screen, header pieces, bottom tray, leave menu) generically over `H: StageHost`, a trait defined there and implemented by `PhoenixApp` in `ui/stage.rs`.

`call_toasts_view.rs` renders the chat toasts of a call (one line previews, stickers, reply placeholders and their trailing icons) over `H: ToastHost`, implemented by `PhoenixApp` in `ui/call_toasts.rs`.

## Dependencies

- Uses: `phoenix-backend`, `phoenix-base`, `phoenix-host`, `phoenix-i18n`, `phoenix-model`, `phoenix-search-ui` (fuzzy match), `phoenix-theme`, `phoenix-ui-kit`, `phoenix-voice`, `phoenix-voice-session` (stream quality and viewers), `gpui-component` (audience search input, tooltips), `phoenix-settings-ui` (sliders, noise modes), `phoenix-text`, `phoenix-api`, `phoenix-media` (deferred overlay).
- Also `futures` (clip completion channels) and `chrono` (clip file names).
- Used by: `phoenix-app`, `phoenix-chat-ui`.

## Testing

Has unit tests next to the code. Builds and tests go through the integrator (`phoenix-submit`), not a local cargo run. The crate's own tests are `cargo test -p phoenix-voice-ui`.

## Owner zone

Voice UI. Architecture overview: [docs/ARCHITECTURE.md](../../docs/ARCHITECTURE.md).
- `game_media.rs`: the Clips and Game Overlay settings pages (`GameMedia::<H>::CLIPS`, `OVERLAY`), generic over `GameMediaHost`.
