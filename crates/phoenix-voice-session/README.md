# phoenix-voice-session

A call as the app sees it: joins phoenix-voice to the backend, runs the audio/video pipelines and screen share, and stores voice preferences.

## Contents

`call.rs`, `stream.rs`, `hooks.rs`, `prefs.rs`. Also `priority.rs`, `ptt.rs`, `roster.rs`, `soundboard.rs` (sound playback state).

## Dependencies

- Uses: `phoenix-api`, `phoenix-backend`, `phoenix-base`, `phoenix-model`, `phoenix-voice`.
- Used by: `phoenix-app`.

## Testing

Has unit tests next to the code. Builds and tests go through the integrator (`phoenix-submit`), not a local cargo run. The crate's own tests are `cargo test -p phoenix-voice-session`.

## Owner zone

Voice. Architecture overview: [docs/ARCHITECTURE.md](../../docs/ARCHITECTURE.md).
