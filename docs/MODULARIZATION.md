# Splitting phoenix-app into crates

Status: study and plan only (2026-11-30). No code has moved yet.

## 1. Measurements

Snapshot of `origin/main` at 14ee28a1.

| Crate | Lines of Rust |
|---|---|
| phoenix-app | 246 590 |
| phoenix-api | 19 053 |
| phoenix-voice | 14 386 |

phoenix-app is one library plus one bin and about 20 examples. Any edit, even a single
string in a settings page, recompiles 246k lines: about 30 s for an incremental `check`,
1 min 45 s for the integrator's clippy pass, and 6 min 21 s for the test build of the last
batch (`logs/batch-153535.log`).

### Size by module

| Module | Lines | Notes |
|---|---|---|
| `ui` | 168 628 | chat 30.7k (`ui/chat` + `chat.rs`), modals 27.0k, settings 15.2k, server_pages 11.7k, pickers 5.9k, home 4.3k, then ~60 files of 0.7k to 2.9k |
| `theme` | 26 427 | including `theme/generated.rs` 24 571 (2 402 generated color constants) |
| `discord_backend` | 8 892 | gateway/REST glue |
| `voice` | 3 819 | |
| `media` | 3 343 | |
| `fonts` | 3 022 | |
| `commands` | 2 805 | |
| `notifications` | 2 397 | |
| `markdown` | 2 360 | |
| `actions` | 2 274 | |
| `app` | 2 123 | defines `PhoenixApp` (`app.rs:87`) |
| `icons` | 1 937 | |
| `shortcuts` | 1 644 | |
| `mock` (+ showcase, stage, demo_media) | 2 231 | |
| `i18n` | 1 260 | |
| everything else | < 1 000 each | sounds, richtext, tray, spell, updater, presence, auth, backend, … |

### Dependency graph (`crate::…` paths, measured with a script over `src/`)

All 46 top-level modules form **one strongly connected component**. There is no leaf
today except `perf`, `idle`, `guild_live` and `search_highlight` (all < 400 lines).

The cycle is almost entirely made of *back-edges from low-level modules into `ui`*. They
are few and concentrated:

| Low-level module | What it pulls from `ui` (or above) |
|---|---|
| `theme` | `ui::settings::{Prefs, AppTheme, effective_theme, client_source}`, `ui::profile_theme::lookup` |
| `i18n` | `ui::settings::effects::hour24`, `icons::cache` (Discord cache reader) |
| `model` | `ui::settings::effects::{scan_pending, harm_obscured}` |
| `markdown` | `ui::settings::effects::hour24`, `media::emoji::parse_custom`, `crate::t` |
| `richtext` | `ui::settings::effects::{underline_links, spoilers_always}`, `theme`, `fonts`, `media::emoji` |
| `media` | `ui::settings::effects::{gif_autoplay, sticker_*, reduced_motion, spoilers_always}`, `ui::states::blur_all` |
| `fonts` | `ui::settings::AppTheme`, `theme::{z, active, high_contrast}`, `model::User` |
| `icons` | `ui::voice_effects::unescape_js` |
| `paths` | `icons::discord_caches` |

`ui::settings::effects` (228 lines, 13 statics/atomics, 17 distinct items used outside
`ui`) is the single biggest knot: it is a global "effective preferences" store that
everything reads. Moving it, plus `AppTheme`/`Prefs` data types, down to a base crate
breaks most of the cycle.

### Dependence on `PhoenixApp` / global state

`PhoenixApp` is the root `Entity`. There are 37 `impl PhoenixApp` blocks spread over the
UI (16 in `ui::modals`, 6 in `ui::chat`, 7 in `actions`, others in home, inbox, forum,
stage, profile, sidebar, server_bar, components, nav_menus). Mentions of the type:
`ui::modals` 440, `ui::chat` 431, `ui::settings` 218, `ui::server_pages` 207,
`ui::pickers` 115, `ui::search` 76, `ui::call_view` 73.

Modules that never name `PhoenixApp` (so movable without any trait work): `theme`,
`i18n`, `paths`, `icons`, `fonts`, `markdown`, `richtext`, `media`, `model`, `perf`,
`memory`, `search_highlight`, `grouping`, `member_index`, `saved_accounts`,
`thread_recent`, `idle`, `guild_live`, `logging`, `hwaccel`, `diagnostics`, `splash`,
`backend`, `discord_backend`, `mock*`.

Inherent `impl PhoenixApp` blocks cannot live in another crate (Rust orphan rules). UI
crates that need the app must therefore either take a trait object/generic
(`trait AppHost`), or receive plain data plus callbacks (`Box<dyn Fn(&mut Window, &mut App)>`),
which is the GPUI-idiomatic way for `RenderOnce` components.

## 2. Target crates

Dependency direction is strictly top-down. Everything is reexported from phoenix-app with
`pub use` so `crate::theme::…` paths keep working during the whole migration.

```
phoenix-base      paths, perf, memory, idle, logging, prefs (effects + AppTheme + Prefs data), APP_ID
   |
phoenix-i18n      i18n, t!(), date/clock formatting, Discord cache reader (icons::cache split out)
phoenix-theme     theme (+ generated.rs), fonts, icons
phoenix-model     model, grouping, member_index, thread_recent, guild_live, saved_accounts
   |
phoenix-text      markdown, richtext, search_highlight, spell, emoji parsing (from media)
phoenix-media     media (minus emoji), sounds, demo_media
   |
phoenix-ui-kit    ui::components, hover_icon, context_menu, burst, states, tooltip/popover helpers
   |
phoenix-chat-ui / phoenix-settings-ui / phoenix-voice-ui   (step 6+, behind trait AppHost)
   |
phoenix-app       PhoenixApp, actions, commands, backend, discord_backend, mock, tray, shortcuts, main
```

| Crate | Content | Interface / how cycles break | Lines out of phoenix-app | Risk |
|---|---|---|---|---|
| phoenix-base | paths, perf, memory, idle, logging, `prefs` (today `ui::settings::effects` + the plain `AppTheme`/`Prefs` types) | `ui::settings` keeps the page and writes into `phoenix_base::prefs`; `icons::discord_caches` moves to base so `paths` no longer needs `icons` | ~1.2k | low |
| phoenix-i18n | i18n, `t` | needs `hour24` from base prefs and the cache reader from base | ~1.6k | low (translation `.yml` stay where they are, path via `CARGO_MANIFEST_DIR` change) |
| phoenix-theme | theme incl. generated.rs, fonts, icons, assets | `theme::effective` gets `Prefs` from base; `profile_theme::lookup` becomes a function pointer registered at startup (`theme::set_profile_lookup`), or the lookup data moves down; `fonts` stops naming `model::User` (takes the needed fields) | ~31k (24.5k generated) | low to medium |
| phoenix-model | model and small data modules | `scan_pending`/`harm_obscured` come from base prefs; `markdown::is_single_link` moves into model or text depends on model only | ~1.2k | low |
| phoenix-text | markdown, richtext, spell, search_highlight, emoji parsing | depends on base, i18n, theme, model; `ui::states`-style flags go to base prefs | ~4.2k | medium (richtext is used by every view; pure move though) |
| phoenix-media | media, sounds | `ui::states::blur_all` moves to base; `sounds` stops reaching `notifications`/`voice` (pass settings in) | ~4.3k | medium |
| phoenix-ui-kit | generic GPUI components used by several pages | only `RenderOnce` components taking data + callbacks; no `PhoenixApp` | ~6–8k | medium |
| phoenix-chat-ui, settings-ui, voice-ui | `ui/chat`, `ui/settings`, `call_view`/`voice_panel`/`stage` | `trait AppHost` implemented by `PhoenixApp` in phoenix-app, or views become their own `Entity` holding only what they need, with events emitted up (`EventEmitter`) | 30k / 15k / 6k | high (37 `impl PhoenixApp` blocks to rewrite, many agents touch these files) |

### Estimated gain

Baseline rule of thumb, measured on this machine: rustc front-end + codegen for
phoenix-app scales roughly linearly with lines (246k ≈ 30 s incremental check,
1 min 45 s clippy, 6 min test build).

| After step | Lines left in phoenix-app | Edit in a moved leaf (theme, i18n, text) | Edit in UI (most edits today) |
|---|---|---|---|
| today | 246k | full 246k | full 246k |
| steps 1–4 (leaves) | ~205k | leaf crate (2–30k) **plus** phoenix-app | ~−15 % (205k) |
| step 5 (ui-kit) | ~198k | same | ~−20 % |
| step 6+ (chat, settings, voice UI) | ~145k | same | chat edit: 31k + app shell 145k with no test rebuild of chat; settings edit: 15k + 145k |

Honest reading of these numbers:

- Leaf extraction alone does **not** make a UI edit fast: the bottom crate is small and the
  top crate is still huge. It mainly helps edits to theme/i18n/markdown (no work at all
  when unchanged, and `generated.rs` stops being re-type-checked) and it lets cargo run the
  leaf crates in parallel with phoenix-api/phoenix-voice.
- The real 3–5× win only comes when `ui/chat`, `ui/modals` and `ui/settings` stop being in
  the same crate as `PhoenixApp`. That needs the `AppHost` interface work, which is a
  refactor, not a move. It should wait for the "modularisation" phase of the roadmap
  (after 1:1 parity, see docs/OPTIMIZATION.md and the agreed phase order).
- Tests benefit more than check: each crate's `cargo test --lib` only rebuilds when it or
  its deps change, so a settings edit would no longer rebuild the markdown or theme tests.

## 3. Migration order (least conflicts)

Each step is a **pure mechanical move** with no behaviour change:
`git mv` the files into `crates/<new>/src`, add the crate to `[dependencies]`, and leave in
phoenix-app a one-line `pub use phoenix_theme as theme;` (or `pub mod theme { pub use phoenix_theme::*; }`)
so every `crate::theme::…` path still resolves. Only items that cross the new boundary
change visibility (`pub(crate)` → `pub`).

Every step needs a short freeze (no other branch touching the moved files), announced in
the playbook, one submission, then everyone rebases. Git follows renames, so branches that
edited a moved file usually rebase cleanly if the file content was not changed in the move.

| Step | Content | Prep in place first (can merge during normal work) | Freeze |
|---|---|---|---|
| 0 | Prep only, no move: create `src/prefs.rs` at crate root, move `ui::settings::effects` statics there, keep `pub use crate::prefs as effects` in `ui::settings`; move `icons::discord_caches`/`icons::cache` to `src/discord_cache.rs`; move `ui::states::blur_all` and `ui::voice_effects::unescape_js` to the modules that use them | — | none (small diffs in rarely-edited files) |
| 1 | phoenix-base (paths, perf, memory, idle, logging, prefs, discord_cache, APP_ID) | step 0 merged | ~15 min |
| 2 | phoenix-i18n | `t` macro becomes `phoenix_i18n::t`, reexported at crate root | ~15 min, en.yml/fr.yml untouched |
| 3 | phoenix-theme (theme, generated.rs, fonts, icons, assets) | `AppTheme`/`Prefs` data types already in base; `profile_theme::lookup` hook | ~30 min (theme is edited often by the visual agents) |
| 4 | phoenix-model, then phoenix-text, then phoenix-media | `fonts`/`media` stop naming `model::User` and `notifications` | ~30 min each |
| 5 | phoenix-ui-kit | inventory which components take `&PhoenixApp`; convert to data + callbacks first, file by file | 1 h |
| 6 | chat-ui, settings-ui, voice-ui | `trait AppHost` + one view at a time becomes its own `Entity` | refactor phase, after parity |

Rule for every agent during the migration: if a file is listed in the next step, do not
edit it during that step's freeze; edits in phoenix-app files that only use the moved
items through their old path need no change at all.

## 4. Other build-time levers

Measured from `Cargo.toml`, `Cargo.lock`, `phoenix-integrate` and the integrator logs. No
extra build was needed for these.

| Lever | Finding | Estimated gain | Effort / risk |
|---|---|---|---|
| **Integrator pipeline** | `phoenix-integrate` compiles phoenix-app **four times** per batch: `clippy --all-targets`, `clippy --features hot-reload --lib` (a feature change invalidates the whole crate), `test --lib`, then `build --bins` + examples. Drop or move the hot-reload clippy pass to release time only | −1 full check per batch, ~1 min 45 s | trivial, low |
| Test profile | `cargo test` builds phoenix-app a second time with `cfg(test)` (6 min 21 s in the last batch, the largest step). With `[profile.test] debug = 0` and `opt-level = 0`, and later by moving tests next to the small crates, this drops sharply | −20 to −30 % of the test step | low |
| `debug = "line-tables-only"` in dev → `debug = 0` for the integrator only (`CARGO_PROFILE_DEV_DEBUG=0` in phoenix-integrate) | Less DWARF to emit and link for a 246k-line crate | −10 to −15 % of build/test steps, plus smaller target dir (/home is at 94 %) | trivial; keep line tables for local runs |
| codegen-units | dev default is 256 with incremental. Only matters for the final codegen of one huge crate; does not help type-checking, which dominates `check`/`clippy` | ~0 for clippy, small for build; not worth changing now | — |
| Linker | `phoenix-cc-mold` exists; make sure the integrator uses mold for bins, examples and the test binary (20 examples are linked each batch) | −5 to −15 s per linked binary | low |
| Duplicate deps (`Cargo.lock`) | 1 088 packages; on Linux the relevant duplicates are `zbus` 4.4 / 5.19 / 6.5 (+ zvariant, zbus_macros), `rand` ×3, `getrandom` ×3, `hashbrown` ×3, `itertools` ×3, `zune-jpeg` ×2, `x25519-dalek` ×2. The `windows*` duplicates are not built on Linux | only affects clean builds (deps are cached and `opt-level = 2` is already set for them), ~1–2 min of a clean build for the zbus stack | aligning zbus means bumping keyring/notify or our own zbus to the one gpui uses |
| Features | `symphonia` enables 9 codecs, `keyring` enables both Linux and other-OS backends (`windows-native`, `apple-native` are ignored on Linux, fine). `tokio` features look minimal. `image` already trimmed | clean build only, small | low |
| build.rs | phoenix-app's `build.rs` reruns on every commit (`rerun-if-changed` on `.git/HEAD`, `logs/HEAD`, `packed-refs`) and sets `PHOENIX_COMMIT` through `rustc-env`, so every new commit invalidates phoenix-app. Today that costs nothing extra (the crate changes anyway). After the split it must stay in the top crate only, never in a leaf, or every commit would rebuild the leaves too | 0 today, protects the split gains | keep build.rs in phoenix-app |
| Proc-macros | 785 `#[derive]` in phoenix-app, mostly `Clone/Debug/PartialEq`, a few `IntoElement`; no own proc-macro crate. Not a bottleneck | — | — |
| `generated.rs` | 24.5k lines of constants re-type-checked on every phoenix-app change | gone from every UI edit once in phoenix-theme (step 3) | covered by step 3 |

`cargo build --timings` was not run: the integrator logs already give the per-step times
and the per-crate split is not informative while one crate holds 87 % of the code.
It becomes useful right after step 3.

## 5. Proposed step 1

Ship step 0 now as an ordinary small branch, then step 1:

1. Move `ui/settings/effects.rs` to `src/prefs.rs` (content unchanged) and add
   `pub use crate::prefs as effects;` in `ui/settings/mod.rs`. Move `discord_caches` and
   the cache reader from `icons` to `src/discord_cache.rs`, reexported from `icons`.
   One submission, no freeze, nobody's call sites change.
2. Create `crates/phoenix-base` with `paths`, `perf`, `memory`, `idle`, `logging`,
   `prefs`, `discord_cache` and `APP_ID`; in `lib.rs` replace each `pub mod x;` by
   `pub use phoenix_base::x;`. 15-minute freeze on those 7 files.
3. In the same window, apply the two pipeline levers that need no code change:
   drop the hot-reload clippy pass from per-batch integration, and set
   `CARGO_PROFILE_DEV_DEBUG=0` / `CARGO_PROFILE_TEST_DEBUG=0` in phoenix-integrate.
   Expected: about −2 to −3 min per batch, before any real split.

## 6. AppHost contract (step 6)

UI crates (`phoenix-settings-ui`, `phoenix-chat-ui`, `phoenix-voice-ui`, modals) never name
`PhoenixApp`. They depend on `crates/phoenix-host` and write their views as functions generic
over `H: AppHost`, taking `&H` / `&mut H` and `&mut Context<H>`. `cx.listener`, `cx.notify`,
`cx.spawn` and `Entity<H>::update` work unchanged on `Context<H>`. phoenix-app implements the
trait in `crates/phoenix-app/src/host.rs`, the only place that maps it onto `PhoenixApp` fields.

| Need | Through | Notes |
|---|---|---|
| Backend actions | `host.backend()` → `&Arc<H::Backend>` | `H::Backend = dyn Backend` today. A UI crate can call backend methods once the `Backend` trait moves to a lower crate (`phoenix-backend-api`, next step); until then it bounds `H::Backend` on the trait it needs |
| Store reads | `me`, `user`, `guilds`, `guild`, `channel`, `presence_of`, `selected_guild`, `selected_channel`, `profile`/`profile_mut` (fetched user profiles) | read-only; add a method here rather than exposing a field |
| Chat reads | `chat()`/`chat_mut()` (`type Chat`), `member_user`, `member_nick`, `author_role_style`, `author_role_dot`, `synced()`, `local_prefs()` | borrows only; `member_user` returns `Cow` so a guild member override costs a clone only when it exists |
| Navigation | `navigate(Nav, cx)`, `open_profile_modal_at(user, tab, cx)` | `Home`, `Guild`, `Channel`, `DirectMessage`, `Profile`, `ProfileSettings`; new targets are new `Nav` variants |
| Feedback | `toast(msg, cx)` | same toast as `parity_toast` |
| Actions | `action_toast(req, ok, cx)`, `close_modal`, `start_edit`, `delete_message`, `copy_message_text`/`_link`, `open_forward`, `open_thread_form`, `remind_message`, `report_message` | thin glue in `host.rs` over the existing `PhoenixApp` methods |
| Channel and user actions | `toggle_channel_pin`, `move_channel`, `move_category`, `open_server_settings`, `open_server_profile`, `open_voice_chat`, `open_call_ui`, `toggle_ignore`, `report_user` | pure reducers (channel order, pins, unread) in `phoenix_backend::reducers` |
| Settings and parity writes | `save_settings(patch, cx)`, `parity_toast_request(req, ok, cx)` | event, onboarding and folder parsing in `phoenix_backend::reducers::parse` |
| State slices | `compose()`/`compose_mut()` → `ComposeState` (reply, edit, typing); `side()`/`side_mut()` → `SideState` (collapsed categories, favorites view); list rows and scroll states in `app.lists` (`ListsSlice`); navigation in `app.nav` (`phoenix_home_ui::state::NavState`); view flags in `app.view` (`ViewSlice`); login form in `app.login` (`auth::LoginForm`); selection in `app.sel` (`Selection`: guild, channel, last_channel); voice fields in `app.vc` (`VoiceSlice`), read through `voice_channel()` | slices live in `phoenix_backend::state`; PhoenixApp keeps one field per slice |
| Modals and settings | `open_modal(H::Modal, window, cx)`, `modal_open()`, `close_modal`, `open_settings` | `H::Modal` is `ui::modals::Modal` until the enum moves to phoenix-modals-ui; `H::Settings` = `phoenix_settings_ui::state::SettingsState`, `H::Prefs` = `phoenix_settings_ui::state::Prefs` |
| Permissions | `has_permission(guild, bit)` (default method) | bits and `has_perm` in `phoenix_backend::perms`; reminder times in `phoenix_backend::reminders` |
| Page state | `prefs`/`prefs_mut`, `settings`/`settings_mut` (associated types) | the types move into the UI crate together with the page, phoenix-app keeps only the field |
| Theme, effective prefs | `phoenix_theme`, `phoenix_base::prefs` directly | globals, no trait needed |
| i18n | `phoenix_i18n::t!` directly | no trait needed |

Shared data types (sessions, connections, billing, collectibles, profile editor drafts, synced maps…) live in `phoenix_backend::types` since 234a7ddb7: component props use them directly, AppHost does not wrap them. The `Backend` trait itself is still in phoenix-app, so `H::Backend` stays opaque to UI crates until it moves.

Rules: the trait only grows (add a default method when possible), one method per need, no
`&mut PhoenixApp` escape hatch. A UI crate that needs another UI module (`ui::controls`,
`ui::modal`, `ui::tooltip`, `ui::unsaved`) waits until that module is in `phoenix-ui-kit` or in
its own crate. Extraction of `ui/settings` is blocked on that: it reaches 30+ other `ui::*`
modules, `voice`, `keybinds`, `updater` and `actions::guard`, plus `Backend` (28 calls).

## Results

Integrator step times (`Finished` lines of `~/.local/share/phoenix-queue/logs/batch-*.log`, same machine, `phoenix-nice`, 4 jobs).

| Batch | Crates split | clippy | test build |
|---|---|---|---|
| 16:00 to 17:40 (8 batches) | none | 1 min 16 to 2 min 06, median 1 min 26 | 1 min 44 to 2 min 57, median 1 min 56 |
| batch-183336 (step 1 merged) | phoenix-base | 1 min 02 (+ hot-reload pass 1 min 47) | 1 min 05 to 1 min 24 |

| batch-184712 / 185555 (steps 2, 3 in flight) | phoenix-base | 1 min 12 to 1 min 32 | 48 s to 1 min 18 |
| batch-190412 (first batch after step 3) | base, i18n, theme | 2 min 42 | 2 min 21 |
| 7 batches 19:49 to 20:38 (step 4a merged 19:30) | base, i18n, theme, model | 1 min 00 to 1 min 27, median 1 min 07 | 1 min 19 to 2 min 09, median 1 min 49 (one batch 3 min 30 with extra examples) |

The first batch after step 3 also rebuilt the three new crates and the test binaries from scratch, so it is not representative; later batches will show the steady-state cost. Expected gain until step 6 stays modest (about -15 % on UI edits, see "Estimated gain"); theme, icons and translation edits no longer re-type-check `generated.rs` with phoenix-app.
Deviation from the plan: `fonts` stays in phoenix-app until step 4 because it still names `model::User`; `theme::sync`, `presence_color` and `FONT_UI`/`FONT_MONO` stay in a thin `theme.rs` in phoenix-app over `pub use phoenix_theme::*`.

So far: clippy about -20 % (median 1 min 26 to 1 min 07), test build about -6 %, as estimated for leaf extraction. Step 4b moves markdown, richtext, search_highlight, emoji parsing and fonts into phoenix-text; the name-text helpers that need `ui::emoji_text` stay in a thin `fonts.rs` in phoenix-app.

## Feature UI crates (01/12)

`phoenix-home-ui` holds the home area (friends, DM home, shop, quests, nitro, discovery), extracted one file at a time; phoenix-app keeps `pub use` re-exports so call sites do not change. First file: `add_friend` (request body, error mapping, form reducer).

`phoenix-profile-ui` holds the profile surfaces (popouts, DM profile panel, full profile modal, editor, board, badges, bio). Batch 1: `bio` (bio markdown, badge overflow), `fx` (profile effects and avatar frames, generic over `AppHost`, the playback clock passed as a prop), `games` (game collection breadcrumb), `note` (note editors; reads and writes the note through `AppHost::profile`/`profile_mut`). One shared `fetch_bytes` replaces the four HTTP read loops of `fx` and `profile_bg`. phoenix-app keeps `pub use` re-exports, and `ui::profile_fx::effect` stays as a two-line wrapper that passes `app.profile_fx_clock`. Batch 2: `board` (profile widget board, wishlist ack, game cards, generic over `AppHost`), `widgets` (application widget cards) and `fade_image` (left-fade hero images, now on `fetch_bytes`). Batch 3: `parts` holds the pieces of `ui/profile.rs` that need no app state (popout and modal geometry, row anchors, section titles, activity block, badges and their tooltips, role pill sizing and order, mutual guild stack, mana buttons, theme backdrop, popout shadow, modal actions); `ui/profile.rs` re-exports it with `pub use`.
`phoenix-profile-ui` holds the profile surfaces (popouts, DM profile panel, full profile modal, editor, board, badges, bio). Batch 1: `bio` (bio markdown, badge overflow), `fx` (profile effects and avatar frames, generic over `AppHost`, the playback clock passed as a prop), `games` (game collection breadcrumb), `note` (note editors; reads and writes the note through `AppHost::profile`/`profile_mut`). One shared `fetch_bytes` replaces the four HTTP read loops of `fx` and `profile_bg`. phoenix-app keeps `pub use` re-exports, and `ui::profile_fx::effect` stays as a two-line wrapper that passes `app.profile_fx_clock`.
`phoenix-login-ui` holds the login, MFA, phone gate, suspended account and appeal screens, generic over `H: LoginHost` (`crates/phoenix-login-ui/src/host.rs`, extends `AppHost`): `login()`/`login_ui()` slices, `login_action(LoginAction, window, cx)` for every button (dispatched to `auth`/`auth::gate` in `host.rs`), and `standing_card`, `scanned_avatar`, `time_ago` for parts rendered by other zones. `ui/login*.rs` are re-exports.
Friends, message requests and Nitro home data (relationship filters and order, affinities, now-playing cards, request sort and labels, tenure and perks, invite code parsing) moved to `phoenix_home_ui::{friends,requests,nitro}`; `ui/home/{friends,requests,nitro,data}.rs` re-export them.
The Nitro home page is `phoenix_home_ui::nitro::page::render<H: HomeHost>`. `HomeHost` (`phoenix_home_ui::host`) extends `AppHost` with the home-only glue: `run_nitro_cta`, `open_gift_nitro`, `ensure_wishlist`, `toggle_nitro_wish`, `nitro_wish_state`, `ensure_quests`, `quest_premium_multiplier`, `gifv`; phoenix-app implements it in `ui/home/home_host.rs`.
`phoenix-server-pages-ui` (01/12) holds the server settings pages that are not onboarding: the page store and helpers, analytics, templates, boost perks, discovery presence, safety, automod, integrations, delete, server tag and tag colors, community and the mock replies. Pages are generic over `phoenix_server_pages_ui::Host: ModalsHost`, which adds `guild_deleted`, `profile_bio`, `checkbox`, `member_nick_in`, the guild tag preview pieces, `open_boost_layer` and `onboarding_wizard`; phoenix-app implements it in `ui/server_pages/mod.rs` and re-exports the crate there. Onboarding, guide editors and expression upload stay in phoenix-app.

`phoenix-server-pages-ui` (01/12) holds the server settings pages that are not onboarding: the page store and helpers, analytics, templates, boost perks, discovery presence, safety, automod, integrations, delete, server tag and tag colors, and community. Pages are generic over `phoenix_server_pages_ui::Host: ModalsHost`, which adds `guild_deleted`, `profile_bio`, `checkbox`, `member_nick_in`, the guild tag preview pieces, `open_boost_layer` and `onboarding_wizard`; phoenix-app implements it in `ui/server_pages/mod.rs` and re-exports the crate there. Onboarding, guide editors and expression upload stay in phoenix-app.
`phoenix-server-pages-ui` (01/12) holds the server settings pages that are not onboarding: the page store and helpers, analytics, templates, boost perks, discovery presence, safety, automod, integrations, delete, server tag and tag colors, community and the mock replies. Pages are generic over `phoenix_server_pages_ui::Host: ModalsHost`, which adds `guild_deleted`, `profile_bio`, `checkbox`, `member_nick_in`, the guild tag preview pieces, `open_boost_layer` and `onboarding_wizard`; phoenix-app implements it in `ui/server_pages/mod.rs` and re-exports the crate there. Onboarding, guide editors and expression upload stay in phoenix-app.

`phoenix-server-pages-ui` (01/12) holds the server settings pages that are not onboarding: the page store and helpers, analytics, templates, boost perks, discovery presence, safety, automod, integrations, delete, server tag and tag colors, and community. Pages are generic over `phoenix_server_pages_ui::Host: ModalsHost`, which adds `guild_deleted`, `profile_bio`, `checkbox`, `member_nick_in`, the guild tag preview pieces, `open_boost_layer` and `onboarding_wizard`; phoenix-app implements it in `ui/server_pages/mod.rs` and re-exports the crate there. Onboarding, guide editors and expression upload stay in phoenix-app.
<<<<<<< HEAD
`phoenix-forum-ui` holds forums, media channels, threads, pins and scheduled events. First file: `events` (scheduled events list, detail and RSVP), generic over `AppHost`; backend calls go through `host.backend()` (`parity`, `action`), and `join_voice`, `open_create_event`, `inline_markdown` were added to the trait for it. phoenix-app re-exports it as `ui::events`.
Second step: `thread_menu` (thread and forum post context menus, `Place`) and `thread_resize` (thread sidebar handle) moved in. Thread actions go through `phoenix_forum_ui::ForumHost`, an extension trait over `AppHost` declared in the feature crate (thread mute, notify, archive, lock, pin, tags, join/leave, mark read, open full/split, pins, search focus) and implemented in `host.rs`, so `phoenix-host` stays free of forum-only methods. `actions::thread::Place` re-exports the enum.
Third step: the leaf pieces of `ui/forum.rs` (tag pills, count badges, buttons, media mosaic and badges, card tag, footer time, grid maths, loading cards, search matching, `toggle_tag`) are props-only functions in `phoenix_forum_ui::forum_kit`, glob re-exported by `ui::forum`; `ui::backdrop` moved with them. The views that read the app (post cards, composer, guidelines, render) stay in `ui/forum.rs` for the next step.
=======
`phoenix-profile-ui` holds the profile surfaces (popouts, DM profile panel, full profile modal, editor, board, badges, bio). Batch 1: `bio` (bio markdown, badge overflow), `fx` (profile effects and avatar frames, generic over `AppHost`, the playback clock passed as a prop), `games` (game collection breadcrumb), `note` (note editors; reads and writes the note through `AppHost::profile`/`profile_mut`). One shared `fetch_bytes` replaces the four HTTP read loops of `fx` and `profile_bg`. phoenix-app keeps `pub use` re-exports, and `ui::profile_fx::effect` stays as a two-line wrapper that passes `app.profile_fx_clock`. Batch 2: `board` (profile widget board, wishlist ack, game cards, generic over `AppHost`), `widgets` (application widget cards) and `fade_image` (left-fade hero images, now on `fetch_bytes`).
`phoenix-menus-ui` holds the context menus and the member list pieces that do not need `PhoenixApp`: link and attachment helpers, textarea menu layout, announcement options, generic menu builders over `AppHost` (`act`, `copy`, `copy_toast`, `native_link_items`, `grouped`), activity summaries (`SubText`, `activity_text`, `elapsed`, `since_short`) and member tags (server tag, app tag, verified check, streaming dot, group header). `ui/extra_menus.rs` and `ui/members.rs` keep `pub use` re-exports.
>>>>>>> 77e88487e (Move pure menu and member list pieces into phoenix-menus-ui)
