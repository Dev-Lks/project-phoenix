# Translating Discord Phoenix

Phoenix translations are managed on Crowdin. You don't need to touch git or Rust to translate: everything happens in the Crowdin web editor, and the maintainer brings the results back into the repository.

## What gets translated

- Source file: `crates/phoenix-app/locales/en.yml` (English, US).
- Translations: `crates/phoenix-app/locales/<code>.yml`, where `<code>` is the two-letter language code (`fr.yml`, `ar.yml`, ...).
- `locales/discord.yml` is not text. It maps Phoenix keys to the string ids of the official client, and is not on Crowdin.

For the languages the official Discord client ships, most interface strings come from Discord's own translations at runtime, and the project file only covers what Phoenix adds. Languages Discord doesn't ship, such as Arabic, rely on the project file alone (see [I18N_ARABIC.md](I18N_ARABIC.md)). A key that isn't translated falls back to English.

The files are flat YAML, one string per line:

```yaml
time.today_at: "Today at {time}"
```

## How to translate on Crowdin

1. Open the Phoenix project on Crowdin (link in the README) and sign in.
2. Pick your language. If it isn't listed, open an issue asking for it.
3. Translate strings in the editor. Approved translations from other contributors are shown, and you can vote on them.

Rules:

- Keep every placeholder in braces exactly as it is: `{time}`, `{n}`, `{username}`. Don't translate the name inside the braces. Crowdin highlights them, and a test fails if one is missing or renamed.
- Keep `\n` (line break) where the English has it.
- Use the terms of the official Discord client in your language when it exists. For Arabic, follow the glossary in [i18n/ar_glossary.md](i18n/ar_glossary.md).
- Keep strings short: they have to fit the same space as the English text.
- Machine translation without review is not accepted.

## How translations come back to the repository

The repository has a `Crowdin` GitHub Actions workflow (`.github/workflows/crowdin.yml`). It only runs when the maintainer starts it by hand (Actions > Crowdin > Run workflow); it never runs on push or on a schedule. Each run can:

- upload the current `en.yml` so new English strings appear on Crowdin;
- download the translations and open (or update) a pull request from the `crowdin/translations` branch, titled "Update translations from Crowdin".

That pull request goes through CI and review like any other. The locale tests check that every key exists in `en.yml` and that placeholders match. Strings nobody has translated yet are left out of the exported file, so they fall back to English.

## Notes for the maintainer

- First sync: run the workflow once with "Upload the translations already in the repo" checked, so `fr.yml` and `ar.yml` are imported as existing translations. Leave it unchecked afterwards, otherwise repository edits overwrite work done on Crowdin.
- After a Crowdin round trip, Crowdin rewrites the translation files from the `en.yml` layout. Comments in `ar.yml` (such as the `# review` markers) are not kept: track strings that need a review with Crowdin's own approval step instead.
- Translations edited directly in the repository should be avoided once a language is on Crowdin.
