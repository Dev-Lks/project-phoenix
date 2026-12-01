# phoenix-pickers-ui

Emoji, GIF, sticker and soundboard pickers: grid, items, GIF search, picker preferences and the soundboard popout.

## Contents

`grid.rs`, `item.rs`, `gif.rs`, `parts.rs`, `prefs.rs`, `state.rs`, `sound.rs`, `soundboard_view.rs` (soundboard popout, call and panel buttons), `frame.rs` (picker frame, tabs, anchors, key navigation), `emoji_view.rs` (emoji grid body and burst toggle), `sticker_view.rs` (sticker body and pack loading), `host.rs`.

## Host

`host::PickersHost` is what the app implements for the pickers (guild list, voice guild, sound playback, favorites, menus). Views are generic over `H: PickersHost`; `host::with_host` runs a closure on the host entity stored in the `Pickers` global. The app keeps the impl and the data loading (`ui/pickers/soundboard.rs`).

`host::PickerHost: AppHost` covers the expression picker frame: close, pick, notify, tab data loading, side panel width, the GIF body and the burst education flag. The frame, emoji and sticker views are generic over `H: PickerHost`; the app keeps open/close/pick routing and frecency loading in `ui/pickers/mod.rs`.

## Dependencies

- Uses: `phoenix-api`, `phoenix-backend`, `phoenix-base`, `phoenix-host`, `phoenix-i18n`, `phoenix-media`, `phoenix-modals-ui`, `phoenix-model`, `phoenix-text`, `phoenix-theme`, `phoenix-ui-kit`.
- Used by: `phoenix-app`.

## Testing

Has unit tests next to the code. Builds and tests go through the integrator (`phoenix-submit`), not a local cargo run. The crate's own tests are `cargo test -p phoenix-pickers-ui`.

## Owner zone

Pickers. Architecture overview: [docs/ARCHITECTURE.md](../../docs/ARCHITECTURE.md).
