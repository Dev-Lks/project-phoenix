# Hotfix 0.1.0-beta.3.2: Arabic

Branch `hotfix/beta3-arabic`, based on tag `v0.1.0-beta.3.1`. It adds the Arabic
locale with right-to-left layout. Nothing else from main is included.

## What changes

- New `ar` locale (`crates/phoenix-app/locales/ar.yml`), picked from the Discord
  language setting or `PHOENIX_LOCALE=ar`.
- Right-to-left layout for Arabic: mirrored labels and alignment, bidi handling
  for mixed Arabic and Latin text (`ui/bidi.rs`), Arabic digits spacing in counters,
  parentheses fixed in profile headings.
- Strings translated in the channel list, chat, settings, profile, widgets, boosts
  and mod view.
- Arabic strings for features that exist only on main were dropped from this
  branch, and the French search placeholder that was missing was added.

## Verification

- `cargo test -p phoenix-app --lib -- i18n bidi`: 28 passed.
- Offscreen demo renders in Arabic, English and French for the channel list, chat,
  settings and profile. English and French show no regression.

## Release

Tag `v0.1.0-beta.3.2` on this branch. The tag push runs the Release workflow.
