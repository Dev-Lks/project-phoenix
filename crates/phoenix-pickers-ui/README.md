# phoenix-pickers-ui

Emoji, GIF, sticker and soundboard pickers: grid, items, GIF search, picker preferences and the soundboard popout.

## Contents

`grid.rs`, `item.rs`, `gif.rs`, `parts.rs`, `prefs.rs`, `state.rs`, `sound.rs`, `soundboard_view.rs` (soundboard popout, call and panel buttons), `frame.rs` (picker frame, tabs, anchors, key navigation), `emoji_view.rs` (emoji grid body and burst toggle), `sticker_view.rs` (sticker body and pack loading), `deliver.rs`, `control.rs` (open, close, toggle, pick, frecency and top emoji loading, GIF body, overlays), `host.rs`.

## Host

`host::PickersHost` is what the app implements for the pickers (guild list, voice guild, sound playback, favorites, menus). Views are generic over `H: PickersHost`; `host::with_host` runs a closure on the host entity stored in the `Pickers` global. Soundboard loading and the new sounds badge live in `soundboard_view.rs`; the app keeps the impl and the voice flags (`ui/pickers/soundboard.rs`).

`host::PickerHost: AppHost + PickersHost` covers what the expression picker needs from the app: whether it may open, autocomplete dismissal, focus restore on close, delivering a picked emoji to its target, quick reactions from frecency, the pending chat target, region cache, popout motion, deferred render, the GIF favorite star, notify, side panel width and the burst education flag. Everything in `control.rs` and the views is generic over `H: PickerHost`; the app keeps only the keystroke routing, and the trait impls in `ui/pickers/mod.rs`.

## Dependencies

- Uses: `phoenix-api`, `phoenix-backend`, `phoenix-base`, `phoenix-host`, `phoenix-i18n`, `phoenix-media`, `phoenix-modals-ui`, `phoenix-model`, `phoenix-text`, `phoenix-theme`, `phoenix-ui-kit`.
- Used by: `phoenix-app`.

## Testing

Has unit tests next to the code. Builds and tests go through the integrator (`phoenix-submit`), not a local cargo run. The crate's own tests are `cargo test -p phoenix-pickers-ui`.

## Owner zone

Pickers. Architecture overview: [docs/ARCHITECTURE.md](../../docs/ARCHITECTURE.md).

`deliver.rs`: routes a picked emoji to its target (composer, edit, status, channel field, poll answer, profile reaction, forum post, expression upload, role icon, guide, reaction) behind `PickDeliverHost: PickerHost + ModalsHost`; `PickItem::text`, `unicode` and `custom` give the inserted form.
