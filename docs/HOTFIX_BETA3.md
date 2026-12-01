# Hotfix for 0.1.0-beta.3: network identity and anti-flag fixes

Branch `hotfix/beta3-antiban`, based on tag `v0.1.0-beta.3`. It contains only the
network-side fixes from main that make Phoenix look and behave like the official
desktop client. No UI refactor or feature work from main is included.

## Commits (cherry-picked from main, in order)

| main commit | What it changes | Why it matters for flags/bans |
|---|---|---|
| 988dfc04c | Real login field errors, captcha solved in the browser on login | Beta 3 could retry login without solving the captcha, a classic automation signal. |
| 1dd617a9d | Desktop client network identity: X-Super-Properties per app state, locale, X-Fingerprint, sec-ch-ua, cookie jar, message send pacer, captcha headers; science sender added but gated off | Headers and super properties that differ from the desktop client and unpaced message bursts are the main reason accounts were flagged for spam. |
| 971c70dc9 | Follow read state from the official client and ack like it does | Acks with a different shape or cadence than the client stand out. |
| b34964051 | Add-friend requests with the client's X-Context-Properties and captcha solving | Friend requests without context headers or with ignored captchas are flagged as spam. |
| 2ae8f5896 | Pass the REST client by reference to the captcha retry | Build fix for the previous commit. |
| d03be1440 | Negotiate zstd-stream on the gateway like the desktop client, zlib fallback | The gateway connection URL now matches the desktop client. |
| b90205c72 | One bulk read-state ack when marking servers read, refetch media before signed links expire | Replaces a burst of per-channel acks (rate-limit and spam signal) with the client's single request. Also carries a small media refetch change. |

## Not included

Everything else on main (UI work, the crate refactor, new features). Main is mid-refactor and must not be released.

## Verification

`cargo test -p phoenix-api` on this branch (see the hotfix report). The app crate was not built locally; the release workflow builds it.

## How to release (user only)

1. Bump the version on this branch to `0.1.0-beta.4` (workspace `Cargo.toml` and any version file the beta 3 bump commit `42a2a8a02` touched), commit.
2. Tag `v0.1.0-beta.4` on this branch and push the tag.
3. Run the release workflow on that tag, as for beta 3.
4. Later, merge or cherry-pick the version bump back into main so versions stay in order.
