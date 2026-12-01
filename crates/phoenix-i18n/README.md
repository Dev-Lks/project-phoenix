# phoenix-i18n

Translations and formatting: the `t!()` macro, message catalogs, language list, remote catalog refresh and date/number formatting.

## Contents

`messages.rs`, `languages.rs`, `intl.rs`, `remote.rs`.

## Dependencies

- Uses: `phoenix-base`.
- Used by: `phoenix-app`, `phoenix-backend`, `phoenix-chat-ui`, `phoenix-discord`, `phoenix-home-ui`, `phoenix-login-ui`, `phoenix-mock`, `phoenix-modals-ui`, `phoenix-model`, `phoenix-pickers-ui`, `phoenix-profile-ui`, `phoenix-search-ui`, `phoenix-settings-ui`, `phoenix-text`, `phoenix-theme`, `phoenix-ui-kit`, `phoenix-voice-ui`.

## Timestamps

`stamps.rs` formats message times (`format_time_full`, `format_time_short`, `format_day`) and reads `PHX_FIXED_NOW` through `fixed_now`, which the mock backend reuses.

## Testing

Has unit tests next to the code. Builds and tests go through the integrator (`phoenix-submit`), not a local cargo run. The crate's own tests are `cargo test -p phoenix-i18n`.

## Owner zone

i18n. Architecture overview: [docs/ARCHITECTURE.md](../../docs/ARCHITECTURE.md).
