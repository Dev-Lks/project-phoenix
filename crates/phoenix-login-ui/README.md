# phoenix-login-ui

Login, MFA, suspension and appeal screens. For now it holds the login texts; the screens are still in phoenix-app.

## Contents

`text.rs`. Also `host.rs` (`LoginHost`, `LoginAction`), `gate.rs` (phone form, notices, suspended page), `mfa.rs`, `accounts.rs` and `add_account.rs` (account switcher).
- `state::qr_matrix`: draws the remote auth QR code at level M like the client.
- `flow.rs`: QR remote auth (connect, backoff retries) and MFA steps (slides, SMS, backup countdown, code submit), generic over `LoginHost`.
- `gate_flow.rs`: phone authorization and suspended account flows (code entry, hub loading, appeal steps), generic over `LoginHost`.

## Dependencies

- Uses: `phoenix-backend`, `phoenix-i18n`.
- Used by: `phoenix-app`.

## Testing

Has unit tests next to the code. Builds and tests go through the integrator (`phoenix-submit`), not a local cargo run. The crate's own tests are `cargo test -p phoenix-login-ui`.

## Owner zone

Login. Architecture overview: [docs/ARCHITECTURE.md](../../docs/ARCHITECTURE.md).
