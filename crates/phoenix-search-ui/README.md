# phoenix-search-ui

Message search: query parsing, filters, the options popout and the result list.

## Contents

`query.rs` (parsing), `filters.rs` (filters modal), `parts.rs` (shared widgets), `results.rs` (state and results panel), `popout.rs` (options popout, keyboard navigation, submit). Generic over `H: SearchHost` (`host.rs`, extends `AppHost`).

## Dependencies

- Uses: `phoenix-api`, `phoenix-host`, `phoenix-i18n`, `phoenix-model`, `phoenix-theme`, `phoenix-ui-kit`.
- Used by: `phoenix-app`.

## Testing

Has unit tests next to the code. Builds and tests go through the integrator (`phoenix-submit`), not a local cargo run. The crate's own tests are `cargo test -p phoenix-search-ui`.

## Owner zone

Search. Architecture overview: [docs/ARCHITECTURE.md](../../docs/ARCHITECTURE.md).

`scope.rs`: `cross_dm`, `in_dm` and `on_context_change`, read straight from `Slices` (selection and synced settings). `SearchHost::search_cross_dm` defaults to it.
