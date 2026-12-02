# phoenix-spell

Spell checking for the message composer.

- `lib.rs`: the shared engine (dictionary loading on the background executor, word cache, suggestions, learned words saved to `spellcheck.json`).
- `dicts.rs`: Hunspell dictionary discovery and locale resolution.
- `words.rs`: which ranges of a draft are checked (skips code, links, mentions, emoji shortcodes, slash commands).
- `tests.rs`: unit tests of the word ranges and the engine.

Depends on phoenix-base (paths), phoenix-i18n (locale), phoenix-text (markdown spans) and phoenix-chat-ui (rich input spans). Used by phoenix-app (`crate::spell` re-export, composer underline and context menu).

Test: `cargo test -p phoenix-spell`.
