# phoenix-text

Text pipeline: Discord markdown parsing, rich text layout, emoji tables and sequences, fonts, and search highlighting.

## Contents

`markdown/`, `richtext/`, `emoji*.rs` (data, tables, sequences), `fonts/`, `search_highlight.rs`, `plaintext.rs` (previewable languages, line limits and sanitizing of text attachments), `runs.rs` (text run slicing), `simple_embed.rs` (whether a lone GIF or image link hides behind its embed).

## Dependencies

- Uses: `phoenix-api`, `phoenix-base`, `phoenix-i18n`, `phoenix-model`, `phoenix-theme`.
- Used by: `phoenix-app`, `phoenix-backend`, `phoenix-chat-ui`, `phoenix-media`, `phoenix-modals-ui`, `phoenix-pickers-ui`, `phoenix-profile-ui`, `phoenix-ui-kit`.

## Testing

Has unit tests next to the code. Builds and tests go through the integrator (`phoenix-submit`), not a local cargo run. The crate's own tests are `cargo test -p phoenix-text`.

## Owner zone

Text / chat. Architecture overview: [docs/ARCHITECTURE.md](../../docs/ARCHITECTURE.md).
