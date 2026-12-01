# Architecture

Discord Phoenix is a Cargo workspace. Every crate lives under `crates/` and `phoenix-app` is the only binary. This page covers the crate graph, what each crate does, how UI code reaches app state through host traits, and how a gateway event becomes pixels. The state of the split is in [REFACTOR_PLAN.md](REFACTOR_PLAN.md), the component rules in [COMPONENTS.md](COMPONENTS.md).

Run `scripts/docs/check_crate_docs.sh` to list crates missing a README or an entry here. To refresh the graph, read `cargo metadata --no-deps --format-version 1` and keep normal dependencies only.

## Crate graph

Computed from `cargo metadata --no-deps` (normal dependencies only). A crate sits one layer above its highest dependency, so it only depends on lower layers.

| Layer | Crates |
|---|---|
| 0 | [`phoenix-api`](../crates/phoenix-api), [`phoenix-voice`](../crates/phoenix-voice) |
| 1 | [`phoenix-base`](../crates/phoenix-base) |
| 2 | [`phoenix-i18n`](../crates/phoenix-i18n) |
| 3 | [`phoenix-model`](../crates/phoenix-model), [`phoenix-theme`](../crates/phoenix-theme) |
| 4 | [`phoenix-text`](../crates/phoenix-text) |
| 5 | [`phoenix-backend`](../crates/phoenix-backend), [`phoenix-media`](../crates/phoenix-media) |
| 6 | [`phoenix-discord`](../crates/phoenix-discord), [`phoenix-host`](../crates/phoenix-host), [`phoenix-ui-kit`](../crates/phoenix-ui-kit), [`phoenix-voice-session`](../crates/phoenix-voice-session) |
| 7 | [`phoenix-actions`](../crates/phoenix-actions), [`phoenix-desktop`](../crates/phoenix-desktop), [`phoenix-inbox-ui`](../crates/phoenix-inbox-ui), [`phoenix-mock`](../crates/phoenix-mock), [`phoenix-search-ui`](../crates/phoenix-search-ui), [`phoenix-shell-ui`](../crates/phoenix-shell-ui) |
| 8 | [`phoenix-members-ui`](../crates/phoenix-members-ui), [`phoenix-settings-ui`](../crates/phoenix-settings-ui) |
| 9 | [`phoenix-modals-ui`](../crates/phoenix-modals-ui), [`phoenix-voice-ui`](../crates/phoenix-voice-ui) |
| 10 | [`phoenix-home-ui`](../crates/phoenix-home-ui), [`phoenix-login-ui`](../crates/phoenix-login-ui), [`phoenix-moderation-ui`](../crates/phoenix-moderation-ui), [`phoenix-pickers-ui`](../crates/phoenix-pickers-ui), [`phoenix-shop-ui`](../crates/phoenix-shop-ui) |
| 11 | [`phoenix-chat-ui`](../crates/phoenix-chat-ui), [`phoenix-server-pages-ui`](../crates/phoenix-server-pages-ui) |
| 12 | [`phoenix-forum-ui`](../crates/phoenix-forum-ui), [`phoenix-nav-ui`](../crates/phoenix-nav-ui), [`phoenix-profile-ui`](../crates/phoenix-profile-ui), [`phoenix-spell`](../crates/phoenix-spell) |
| 13 | [`phoenix-app`](../crates/phoenix-app) |
| 14 | [`phoenix-shots`](../crates/phoenix-shots) (examples only, through dev-dependencies) |

```mermaid
graph BT
  phoenix_backend --> phoenix_api
  phoenix_backend --> phoenix_base
  phoenix_backend --> phoenix_i18n
  phoenix_backend --> phoenix_model
  phoenix_backend --> phoenix_text
  phoenix_backend --> phoenix_theme
  phoenix_backend --> phoenix_voice
  phoenix_base --> phoenix_api
  phoenix_chat_ui --> phoenix_api
  phoenix_chat_ui --> phoenix_backend
  phoenix_chat_ui --> phoenix_base
  phoenix_chat_ui --> phoenix_home_ui
  phoenix_chat_ui --> phoenix_host
  phoenix_chat_ui --> phoenix_i18n
  phoenix_chat_ui --> phoenix_media
  phoenix_chat_ui --> phoenix_model
  phoenix_chat_ui --> phoenix_pickers_ui
  phoenix_chat_ui --> phoenix_text
  phoenix_chat_ui --> phoenix_theme
  phoenix_chat_ui --> phoenix_ui_kit
  phoenix_chat_ui --> phoenix_voice
  phoenix_chat_ui --> phoenix_voice_ui
  phoenix_desktop --> phoenix_api
  phoenix_desktop --> phoenix_backend
  phoenix_desktop --> phoenix_base
  phoenix_desktop --> phoenix_i18n
  phoenix_desktop --> phoenix_model
  phoenix_desktop --> phoenix_text
  phoenix_desktop --> phoenix_theme
  phoenix_desktop --> phoenix_voice
  phoenix_desktop --> phoenix_voice_session
  phoenix_discord --> phoenix_api
  phoenix_discord --> phoenix_backend
  phoenix_discord --> phoenix_base
  phoenix_discord --> phoenix_i18n
  phoenix_discord --> phoenix_media
  phoenix_discord --> phoenix_model
  phoenix_discord --> phoenix_theme
  phoenix_discord --> phoenix_voice
  phoenix_forum_ui --> phoenix_api
  phoenix_forum_ui --> phoenix_backend
  phoenix_forum_ui --> phoenix_base
  phoenix_forum_ui --> phoenix_chat_ui
  phoenix_forum_ui --> phoenix_host
  phoenix_forum_ui --> phoenix_actions
  phoenix_forum_ui --> phoenix_i18n
  phoenix_forum_ui --> phoenix_media
  phoenix_forum_ui --> phoenix_modals_ui
  phoenix_forum_ui --> phoenix_model
  phoenix_forum_ui --> phoenix_shell_ui
  phoenix_forum_ui --> phoenix_text
  phoenix_forum_ui --> phoenix_theme
  phoenix_forum_ui --> phoenix_ui_kit
  phoenix_home_ui --> phoenix_api
  phoenix_home_ui --> phoenix_backend
  phoenix_home_ui --> phoenix_base
  phoenix_home_ui --> phoenix_host
  phoenix_home_ui --> phoenix_i18n
  phoenix_home_ui --> phoenix_modals_ui
  phoenix_home_ui --> phoenix_model
  phoenix_home_ui --> phoenix_shell_ui
  phoenix_home_ui --> phoenix_text
  phoenix_home_ui --> phoenix_theme
  phoenix_home_ui --> phoenix_ui_kit
  phoenix_actions --> phoenix_host
  phoenix_host --> phoenix_backend
  phoenix_host --> phoenix_model
  phoenix_i18n --> phoenix_base
  phoenix_inbox_ui --> phoenix_backend
  phoenix_inbox_ui --> phoenix_host
  phoenix_inbox_ui --> phoenix_i18n
  phoenix_inbox_ui --> phoenix_model
  phoenix_inbox_ui --> phoenix_theme
  phoenix_inbox_ui --> phoenix_ui_kit
  phoenix_login_ui --> phoenix_backend
  phoenix_login_ui --> phoenix_host
  phoenix_login_ui --> phoenix_i18n
  phoenix_login_ui --> phoenix_modals_ui
  phoenix_login_ui --> phoenix_model
  phoenix_login_ui --> phoenix_theme
  phoenix_login_ui --> phoenix_ui_kit
  phoenix_media --> phoenix_api
  phoenix_media --> phoenix_base
  phoenix_media --> phoenix_model
  phoenix_media --> phoenix_text
  phoenix_media --> phoenix_voice
  phoenix_members_ui --> phoenix_backend
  phoenix_members_ui --> phoenix_host
  phoenix_members_ui --> phoenix_i18n
  phoenix_members_ui --> phoenix_media
  phoenix_members_ui --> phoenix_model
  phoenix_members_ui --> phoenix_shell_ui
  phoenix_members_ui --> phoenix_text
  phoenix_members_ui --> phoenix_theme
  phoenix_members_ui --> phoenix_ui_kit
  phoenix_mock --> phoenix_api
  phoenix_mock --> phoenix_backend
  phoenix_mock --> phoenix_discord
  phoenix_mock --> phoenix_i18n
  phoenix_mock --> phoenix_media
  phoenix_mock --> phoenix_model
  phoenix_mock --> phoenix_voice
  phoenix_modals_ui --> phoenix_api
  phoenix_modals_ui --> phoenix_backend
  phoenix_modals_ui --> phoenix_base
  phoenix_modals_ui --> phoenix_host
  phoenix_modals_ui --> phoenix_i18n
  phoenix_modals_ui --> phoenix_media
  phoenix_modals_ui --> phoenix_members_ui
  phoenix_modals_ui --> phoenix_model
  phoenix_modals_ui --> phoenix_settings_ui
  phoenix_modals_ui --> phoenix_text
  phoenix_modals_ui --> phoenix_theme
  phoenix_modals_ui --> phoenix_ui_kit
  phoenix_model --> phoenix_base
  phoenix_model --> phoenix_i18n
  phoenix_moderation_ui --> phoenix_backend
  phoenix_moderation_ui --> phoenix_base
  phoenix_moderation_ui --> phoenix_i18n
  phoenix_moderation_ui --> phoenix_media
  phoenix_moderation_ui --> phoenix_modals_ui
  phoenix_moderation_ui --> phoenix_model
  phoenix_moderation_ui --> phoenix_search_ui
  phoenix_moderation_ui --> phoenix_settings_ui
  phoenix_moderation_ui --> phoenix_theme
  phoenix_moderation_ui --> phoenix_ui_kit
  phoenix_nav_ui --> phoenix_api
  phoenix_nav_ui --> phoenix_backend
  phoenix_nav_ui --> phoenix_base
  phoenix_nav_ui --> phoenix_chat_ui
  phoenix_nav_ui --> phoenix_home_ui
  phoenix_nav_ui --> phoenix_host
  phoenix_nav_ui --> phoenix_i18n
  phoenix_nav_ui --> phoenix_media
  phoenix_nav_ui --> phoenix_model
  phoenix_nav_ui --> phoenix_text
  phoenix_nav_ui --> phoenix_theme
  phoenix_nav_ui --> phoenix_ui_kit
  phoenix_pickers_ui --> phoenix_api
  phoenix_pickers_ui --> phoenix_backend
  phoenix_pickers_ui --> phoenix_base
  phoenix_pickers_ui --> phoenix_host
  phoenix_pickers_ui --> phoenix_i18n
  phoenix_pickers_ui --> phoenix_media
  phoenix_pickers_ui --> phoenix_modals_ui
  phoenix_pickers_ui --> phoenix_model
  phoenix_pickers_ui --> phoenix_text
  phoenix_pickers_ui --> phoenix_theme
  phoenix_pickers_ui --> phoenix_ui_kit
  phoenix_profile_ui --> phoenix_backend
  phoenix_profile_ui --> phoenix_base
  phoenix_profile_ui --> phoenix_chat_ui
  phoenix_profile_ui --> phoenix_host
  phoenix_profile_ui --> phoenix_i18n
  phoenix_profile_ui --> phoenix_media
  phoenix_profile_ui --> phoenix_model
  phoenix_profile_ui --> phoenix_server_pages_ui
  phoenix_profile_ui --> phoenix_settings_ui
  phoenix_profile_ui --> phoenix_text
  phoenix_profile_ui --> phoenix_theme
  phoenix_profile_ui --> phoenix_ui_kit
  phoenix_search_ui --> phoenix_api
  phoenix_search_ui --> phoenix_backend
  phoenix_search_ui --> phoenix_host
  phoenix_search_ui --> phoenix_i18n
  phoenix_search_ui --> phoenix_media
  phoenix_search_ui --> phoenix_model
  phoenix_search_ui --> phoenix_text
  phoenix_search_ui --> phoenix_theme
  phoenix_search_ui --> phoenix_ui_kit
  phoenix_server_pages_ui --> phoenix_api
  phoenix_server_pages_ui --> phoenix_backend
  phoenix_server_pages_ui --> phoenix_home_ui
  phoenix_server_pages_ui --> phoenix_i18n
  phoenix_server_pages_ui --> phoenix_media
  phoenix_server_pages_ui --> phoenix_modals_ui
  phoenix_server_pages_ui --> phoenix_model
  phoenix_server_pages_ui --> phoenix_text
  phoenix_server_pages_ui --> phoenix_theme
  phoenix_server_pages_ui --> phoenix_ui_kit
  phoenix_server_pages_ui --> phoenix_voice
  phoenix_settings_ui --> phoenix_backend
  phoenix_settings_ui --> phoenix_host
  phoenix_settings_ui --> phoenix_i18n
  phoenix_settings_ui --> phoenix_model
  phoenix_settings_ui --> phoenix_shell_ui
  phoenix_settings_ui --> phoenix_text
  phoenix_settings_ui --> phoenix_theme
  phoenix_settings_ui --> phoenix_ui_kit
  phoenix_settings_ui --> phoenix_voice
  phoenix_settings_ui --> phoenix_voice_session
  phoenix_shell_ui --> phoenix_base
  phoenix_shell_ui --> phoenix_host
  phoenix_shell_ui --> phoenix_i18n
  phoenix_shell_ui --> phoenix_media
  phoenix_shell_ui --> phoenix_theme
  phoenix_shell_ui --> phoenix_ui_kit
  phoenix_shop_ui --> phoenix_api
  phoenix_shop_ui --> phoenix_backend
  phoenix_shop_ui --> phoenix_base
  phoenix_shop_ui --> phoenix_host
  phoenix_shop_ui --> phoenix_i18n
  phoenix_shop_ui --> phoenix_media
  phoenix_shop_ui --> phoenix_modals_ui
  phoenix_shop_ui --> phoenix_model
  phoenix_shop_ui --> phoenix_text
  phoenix_shop_ui --> phoenix_theme
  phoenix_shop_ui --> phoenix_ui_kit
  phoenix_spell --> phoenix_base
  phoenix_spell --> phoenix_chat_ui
  phoenix_spell --> phoenix_i18n
  phoenix_spell --> phoenix_text
  phoenix_text --> phoenix_api
  phoenix_text --> phoenix_base
  phoenix_text --> phoenix_i18n
  phoenix_text --> phoenix_model
  phoenix_text --> phoenix_theme
  phoenix_theme --> phoenix_base
  phoenix_theme --> phoenix_i18n
  phoenix_ui_kit --> phoenix_base
  phoenix_ui_kit --> phoenix_i18n
  phoenix_ui_kit --> phoenix_media
  phoenix_ui_kit --> phoenix_model
  phoenix_ui_kit --> phoenix_text
  phoenix_ui_kit --> phoenix_theme
  phoenix_voice_session --> phoenix_api
  phoenix_voice_session --> phoenix_backend
  phoenix_voice_session --> phoenix_base
  phoenix_voice_session --> phoenix_model
  phoenix_voice_session --> phoenix_voice
  phoenix_voice_ui --> phoenix_api
  phoenix_voice_ui --> phoenix_backend
  phoenix_voice_ui --> phoenix_base
  phoenix_voice_ui --> phoenix_host
  phoenix_voice_ui --> phoenix_i18n
  phoenix_voice_ui --> phoenix_media
  phoenix_voice_ui --> phoenix_model
  phoenix_voice_ui --> phoenix_search_ui
  phoenix_voice_ui --> phoenix_settings_ui
  phoenix_voice_ui --> phoenix_text
  phoenix_voice_ui --> phoenix_theme
  phoenix_voice_ui --> phoenix_ui_kit
  phoenix_voice_ui --> phoenix_voice
  phoenix_voice_ui --> phoenix_voice_session
  phoenix_app --> everything["every other crate"]
```

`phoenix-app` depends on every other crate, so its edges are left out of the diagram.

## Crates

Line counts are lines of Rust under `src/`, measured on 2026-12-01.

### `phoenix-api`

Talks to Discord as a user account: REST client with per-route rate limiting and backoff, the main gateway (zlib/zstd transport, events, commands), the wire models and an in-memory cache. Knows nothing about GPUI. About 18,665 lines. Main modules: `rest/`, `models/`, `gateway/`, `cache.rs`, `props.rs`, `build_info.rs`, `remote_auth.rs`, `captcha.rs`.

Depends on: no Phoenix crate. Used by: `phoenix-app`, `phoenix-backend`, `phoenix-base`, `phoenix-chat-ui`, `phoenix-desktop`, `phoenix-discord`, `phoenix-forum-ui`, `phoenix-home-ui`, `phoenix-media`, `phoenix-mock`, `phoenix-modals-ui`, `phoenix-nav-ui`, `phoenix-pickers-ui`, `phoenix-search-ui`, `phoenix-server-pages-ui`, `phoenix-shop-ui`, `phoenix-text`, `phoenix-voice-session`, `phoenix-voice-ui`. [README](../crates/phoenix-api/README.md)

### `phoenix-voice`

Voice and video transport: voice gateway v8, UDP and RTP, transport encryption, codec negotiation, DAVE end-to-end encryption, screen capture and the push-to-talk hotkey. No UI and no app types. About 14,020 lines. Main modules: `audio/`, `media/`, `dave/`, `connection.rs`, `rtp/`, `gateway/`, `video_rx.rs`, `sink_wants.rs`.

Depends on: no Phoenix crate. Used by: `phoenix-app`, `phoenix-backend`, `phoenix-chat-ui`, `phoenix-desktop`, `phoenix-discord`, `phoenix-media`, `phoenix-mock`, `phoenix-server-pages-ui`, `phoenix-settings-ui`, `phoenix-voice-session`, `phoenix-voice-ui`. [README](../crates/phoenix-voice/README.md)

### `phoenix-base`

Low-level services shared by every other crate: data paths, logging, perf probes, memory and idle tracking, and the effective preferences (`prefs`) read across the UI. About 1,111 lines. Main modules: `logging.rs`, `idle.rs`, `discord_cache.rs`, `prefs.rs`, `perf.rs`, `memory.rs`, `paths.rs`.

Depends on: `phoenix-api`. Used by: `phoenix-app`, `phoenix-backend`, `phoenix-chat-ui`, `phoenix-desktop`, `phoenix-discord`, `phoenix-forum-ui`, `phoenix-home-ui`, `phoenix-i18n`, `phoenix-media`, `phoenix-modals-ui`, `phoenix-model`, `phoenix-moderation-ui`, `phoenix-nav-ui`, `phoenix-pickers-ui`, `phoenix-profile-ui`, `phoenix-settings-ui`, `phoenix-shell-ui`, `phoenix-shop-ui`, `phoenix-spell`, `phoenix-text`, `phoenix-theme`, `phoenix-ui-kit`, `phoenix-voice-session`, `phoenix-voice-ui`. [README](../crates/phoenix-base/README.md)

### `phoenix-i18n`

Translations and formatting: the `t!()` macro, message catalogs, language list, remote catalog refresh and date/number formatting. About 1,300 lines. Main modules: `messages.rs`, `languages.rs`, `intl.rs`, `remote.rs`, `stamps.rs` (message timestamps).
Translations and formatting: the `t!()` macro, message catalogs, language list, remote catalog refresh and date/number formatting. About 1,363 lines. Main modules: `remote.rs`, `intl.rs`, `messages.rs`, `languages.rs`.

Depends on: `phoenix-base`. Used by: `phoenix-app`, `phoenix-backend`, `phoenix-chat-ui`, `phoenix-desktop`, `phoenix-discord`, `phoenix-forum-ui`, `phoenix-home-ui`, `phoenix-inbox-ui`, `phoenix-login-ui`, `phoenix-members-ui`, `phoenix-mock`, `phoenix-modals-ui`, `phoenix-model`, `phoenix-moderation-ui`, `phoenix-nav-ui`, `phoenix-pickers-ui`, `phoenix-profile-ui`, `phoenix-search-ui`, `phoenix-server-pages-ui`, `phoenix-settings-ui`, `phoenix-shell-ui`, `phoenix-shop-ui`, `phoenix-spell`, `phoenix-text`, `phoenix-theme`, `phoenix-ui-kit`, `phoenix-voice-ui`. [README](../crates/phoenix-i18n/README.md)

### `phoenix-model`

App-side data types for messages, guilds, channels and users (the shapes the UI renders, not the wire models), plus message grouping and member indexes. About 1,200 lines. Main modules: `guild_live.rs`, `grouping.rs`, `saved_accounts.rs`, `member_index.rs`, `thread_recent.rs`, `deco.rs`.

Depends on: `phoenix-base`, `phoenix-i18n`. Used by: `phoenix-app`, `phoenix-backend`, `phoenix-chat-ui`, `phoenix-desktop`, `phoenix-discord`, `phoenix-forum-ui`, `phoenix-home-ui`, `phoenix-host`, `phoenix-inbox-ui`, `phoenix-login-ui`, `phoenix-media`, `phoenix-members-ui`, `phoenix-mock`, `phoenix-modals-ui`, `phoenix-moderation-ui`, `phoenix-nav-ui`, `phoenix-pickers-ui`, `phoenix-profile-ui`, `phoenix-search-ui`, `phoenix-server-pages-ui`, `phoenix-settings-ui`, `phoenix-shop-ui`, `phoenix-text`, `phoenix-ui-kit`, `phoenix-voice-session`, `phoenix-voice-ui`. [README](../crates/phoenix-model/README.md)

### `phoenix-theme`

Colour tokens and theme state: generated tokens from the official client CSS, client theme mixing, profile themes, the icon set and theme hot reload. About 28,534 lines. Main modules: `generated.rs`, `icons/`, `client_mix.rs`, `client_theme.rs`, `profile_theme.rs`, `hot.rs`.

Depends on: `phoenix-base`, `phoenix-i18n`. Used by: `phoenix-app`, `phoenix-backend`, `phoenix-chat-ui`, `phoenix-desktop`, `phoenix-discord`, `phoenix-forum-ui`, `phoenix-home-ui`, `phoenix-inbox-ui`, `phoenix-login-ui`, `phoenix-members-ui`, `phoenix-modals-ui`, `phoenix-moderation-ui`, `phoenix-nav-ui`, `phoenix-pickers-ui`, `phoenix-profile-ui`, `phoenix-search-ui`, `phoenix-server-pages-ui`, `phoenix-settings-ui`, `phoenix-shell-ui`, `phoenix-shop-ui`, `phoenix-text`, `phoenix-ui-kit`, `phoenix-voice-ui`. [README](../crates/phoenix-theme/README.md)

### `phoenix-text`

Text pipeline: Discord markdown parsing, rich text layout, emoji tables and sequences, fonts, and search highlighting. About 9,486 lines. Main modules: `fonts/`, `emoji_data.rs`, `markdown.rs`, `markdown/`, `richtext.rs`, `plaintext.rs`, `search_highlight.rs`, `emoji_seqs.rs`, `runs.rs`, `simple_embed.rs`.

Depends on: `phoenix-api`, `phoenix-base`, `phoenix-i18n`, `phoenix-model`, `phoenix-theme`. Used by: `phoenix-app`, `phoenix-backend`, `phoenix-chat-ui`, `phoenix-desktop`, `phoenix-forum-ui`, `phoenix-home-ui`, `phoenix-media`, `phoenix-members-ui`, `phoenix-modals-ui`, `phoenix-nav-ui`, `phoenix-pickers-ui`, `phoenix-profile-ui`, `phoenix-search-ui`, `phoenix-server-pages-ui`, `phoenix-settings-ui`, `phoenix-shop-ui`, `phoenix-spell`, `phoenix-ui-kit`, `phoenix-voice-ui`. [README](../crates/phoenix-text/README.md)

### `phoenix-backend`

The contract between the UI and Discord: the `Backend` trait and `AppEvent` enum, state slices kept by the app, pure reducers, and the shared data types used as component props. About 8,127 lines. Main modules: `types/`, `backend.rs`, `rest/`, `slash.rs`, `builtin_commands.rs`, `reducers/`, `guard.rs`, `voice_start_time.rs`, `role_gradient.rs`.

Depends on: `phoenix-api`, `phoenix-base`, `phoenix-i18n`, `phoenix-model`, `phoenix-text`, `phoenix-theme`, `phoenix-voice`. Used by: `phoenix-app`, `phoenix-chat-ui`, `phoenix-desktop`, `phoenix-discord`, `phoenix-forum-ui`, `phoenix-home-ui`, `phoenix-host`, `phoenix-inbox-ui`, `phoenix-login-ui`, `phoenix-members-ui`, `phoenix-mock`, `phoenix-modals-ui`, `phoenix-moderation-ui`, `phoenix-nav-ui`, `phoenix-pickers-ui`, `phoenix-profile-ui`, `phoenix-search-ui`, `phoenix-server-pages-ui`, `phoenix-settings-ui`, `phoenix-shop-ui`, `phoenix-voice-session`, `phoenix-voice-ui`. [README](../crates/phoenix-backend/README.md)

### `phoenix-media`

Loading and caching media: images, animated GIF and Lottie stickers, emoji images, video and audio files, frame timing and an LRU cache. Also the yt-dlp bridge for embeds. About 2,911 lines. Main modules: `lottie.rs`, `video_file.rs`, `lru.rs`, `cache.rs`, `audio_file.rs`, `frame_delay.rs`, `emoji.rs`, `ytdlp.rs`.

Depends on: `phoenix-api`, `phoenix-base`, `phoenix-model`, `phoenix-text`, `phoenix-voice`. Used by: `phoenix-app`, `phoenix-chat-ui`, `phoenix-discord`, `phoenix-forum-ui`, `phoenix-members-ui`, `phoenix-mock`, `phoenix-modals-ui`, `phoenix-moderation-ui`, `phoenix-nav-ui`, `phoenix-pickers-ui`, `phoenix-profile-ui`, `phoenix-search-ui`, `phoenix-server-pages-ui`, `phoenix-settings-ui`, `phoenix-shell-ui`, `phoenix-shop-ui`, `phoenix-ui-kit`, `phoenix-voice-ui`. [README](../crates/phoenix-media/README.md)

### `phoenix-discord`

The real Discord implementation of `Backend`: drives phoenix-api and phoenix-voice, keeps the message store and caches, converts gateway events into `AppEvent`s and executes UI actions and commands. About 10,694 lines. Main modules: `convert.rs`, `nav.rs`, `account.rs`, `convert/`, `self_presence.rs`, `snapshot.rs`, `commands_exec.rs`, `presence_parse.rs`.

Depends on: `phoenix-api`, `phoenix-backend`, `phoenix-base`, `phoenix-i18n`, `phoenix-media`, `phoenix-model`, `phoenix-theme`, `phoenix-voice`. Used by: `phoenix-app`, `phoenix-mock`. [README](../crates/phoenix-discord/README.md)

### `phoenix-host`

The `AppHost` trait and the `Nav` enum. UI crates are written against this trait instead of `PhoenixApp`; phoenix-app implements it in `src/host.rs`. Zone traits extend it from their own crates. About 164 lines. Main modules: `lib.rs` only. Host traits: `AppHost`.

Depends on: `phoenix-backend`, `phoenix-model`. Used by: `phoenix-app`, `phoenix-chat-ui`, `phoenix-forum-ui`, `phoenix-home-ui`, `phoenix-inbox-ui`, `phoenix-login-ui`, `phoenix-members-ui`, `phoenix-modals-ui`, `phoenix-nav-ui`, `phoenix-pickers-ui`, `phoenix-profile-ui`, `phoenix-search-ui`, `phoenix-settings-ui`, `phoenix-shell-ui`, `phoenix-shop-ui`, `phoenix-voice-ui`. [README](../crates/phoenix-host/README.md)

### `phoenix-actions`

Protected HTTP actions behind `ActionHost: AppHost`: the action and admin request helpers, every thread write (archive, lock, pin, tags, join, leave, notify, mute), the client request bodies, the reminder list and the protected writes guard tests. About 330 lines. Main modules: `host.rs`, `thread.rs`, `reminders.rs`, `guard.rs`. Host traits: `ActionHost`.

Depends on: `phoenix-api`, `phoenix-backend`, `phoenix-host`, `phoenix-model`. Used by: `phoenix-app`, `phoenix-forum-ui`. [README](../crates/phoenix-actions/README.md)

### `phoenix-ui-kit`

Reusable GPUI primitives with no app dependency: avatars, controls, context menus, tooltips, modal frame, scrollbars, focus rings, hover helpers, popout motion, shadows, squircles, backdrop, code copy button, role dot, emoji labels, nameplates, message component controls (checkbox, radio, poll checks, pill button). About 7,747 lines. Main modules: `context_menu.rs`, `hover_icon.rs`, `controls.rs`, `scrollbar.rs`, `tooltip.rs`, `nameplate.rs`, `squircle.rs`, `bidi.rs`.

Depends on: `phoenix-base`, `phoenix-i18n`, `phoenix-media`, `phoenix-model`, `phoenix-text`, `phoenix-theme`. Used by: `phoenix-app`, `phoenix-chat-ui`, `phoenix-forum-ui`, `phoenix-home-ui`, `phoenix-inbox-ui`, `phoenix-login-ui`, `phoenix-members-ui`, `phoenix-modals-ui`, `phoenix-moderation-ui`, `phoenix-nav-ui`, `phoenix-pickers-ui`, `phoenix-profile-ui`, `phoenix-search-ui`, `phoenix-server-pages-ui`, `phoenix-settings-ui`, `phoenix-shell-ui`, `phoenix-shop-ui`, `phoenix-voice-ui`. [README](../crates/phoenix-ui-kit/README.md)

### `phoenix-voice-session`

A call as the app sees it: joins phoenix-voice to the backend, runs the audio/video pipelines and screen share, and stores voice preferences. About 2,884 lines. Main modules: `call.rs`, `prefs.rs`, `soundboard.rs`, `hooks.rs`, `roster.rs`, `ptt.rs`, `stream.rs`, `priority.rs`.

Depends on: `phoenix-api`, `phoenix-backend`, `phoenix-base`, `phoenix-model`, `phoenix-voice`. Used by: `phoenix-app`, `phoenix-desktop`, `phoenix-settings-ui`, `phoenix-voice-ui`. [README](../crates/phoenix-voice-session/README.md)

### `phoenix-desktop`

Desktop platform glue behind the `DesktopHost` trait: notification rules and toasts, sounds and voice cues, text to speech, the shortcut table, actions, key bindings and help card, deep links, autostart, window activation, the tray and the updater. About 6,426 lines. Main modules: `notify/`, `updater.rs`, `tray.rs`, `sounds/`, `shortcuts.rs`, `keymap.rs`, `keybinds.rs`, `message_keys.rs`, `sound_assets.rs`, `deeplink/`, `tts.rs`. Host traits: `DesktopHost`, `KeybindHost`.

Depends on: `phoenix-api`, `phoenix-backend`, `phoenix-base`, `phoenix-i18n`, `phoenix-model`, `phoenix-text`, `phoenix-theme`, `phoenix-voice`, `phoenix-voice-session`. Used by: `phoenix-app`. [README](../crates/phoenix-desktop/README.md)

### `phoenix-inbox-ui`

Inbox: the unreads tab logic, inbox state and the small row parts shared by its tabs. About 416 lines. Main modules: `parts.rs`, `state.rs`, `inbox_unreads.rs`.

Depends on: `phoenix-backend`, `phoenix-host`, `phoenix-i18n`, `phoenix-model`, `phoenix-theme`, `phoenix-ui-kit`. Used by: `phoenix-app`. [README](../crates/phoenix-inbox-ui/README.md)

### `phoenix-mock`

Offline demo backend and demo data (the "Phoenix Démo" account): a `Backend` that answers from local fixtures, used for screenshots, tests and the shared MCP instance. About 2,812 lines. Main modules: `showcase.rs`, `demo_media.rs`, `stage.rs`, `server_mock.rs`, `actions_mock.rs`, `admin_mock.rs`.

Depends on: `phoenix-api`, `phoenix-backend`, `phoenix-discord`, `phoenix-i18n`, `phoenix-media`, `phoenix-model`, `phoenix-voice`. Used by: `phoenix-app`. [README](../crates/phoenix-mock/README.md)

### `phoenix-search-ui`

Navigation pieces: guild rail and channel list drag and drop, guild badges. Quick switcher query model (`switcher.rs`) and ranking (`switcher_rank.rs`, trait `SwitcherSource`). Main modules: `rail_dnd.rs`, `channel_dnd.rs`, `guild_badge.rs`, `sidebar_view.rs` (SidebarHost), `sidebar_list.rs` (SidebarListHost: row building and the sidebar render).
Message search: query parsing, filters and the result list. About 1,842 lines. Main modules: `filters.rs`, `parts.rs`, `query.rs`.

Depends on: `phoenix-api`, `phoenix-backend`, `phoenix-host`, `phoenix-i18n`, `phoenix-media`, `phoenix-model`, `phoenix-text`, `phoenix-theme`, `phoenix-ui-kit`. Used by: `phoenix-app`, `phoenix-moderation-ui`, `phoenix-voice-ui`. [README](../crates/phoenix-search-ui/README.md)

### `phoenix-shell-ui`

Main window shell: title bar pieces, window chrome and resize handles, screen shake, and the main window layout (title, rail, sidebar, notice, user panels, pane) behind the `ShellHost: AppHost` trait, the boot screen behind `BootHost`, and the shortcuts easter eggs behind `EasterHost`. About 1,520 lines. Main modules: `boot.rs`, `easter.rs`, `title_bar.rs`, `widgets.rs`, `window_chrome.rs`, `main_window.rs`, `shake.rs`, `frame.rs`, `layout.rs`. Host traits: `BootHost`, `EasterHost`, `FrameHost`, `ShellHost`.

Depends on: `phoenix-base`, `phoenix-desktop`, `phoenix-host`, `phoenix-i18n`, `phoenix-media`, `phoenix-theme`, `phoenix-ui-kit`, `phoenix-voice`. Used by: `phoenix-app`, `phoenix-forum-ui`, `phoenix-home-ui`, `phoenix-members-ui`, `phoenix-settings-ui`. [README](../crates/phoenix-shell-ui/README.md)

### `phoenix-members-ui`

The member list: the list view behind `MembersHost`, plus time labels, server tag, bot tag, mobile avatar and activity sub-text. About 992 lines. Main modules: `view.rs`, `parts.rs`, `local.rs`, `host.rs`. Host traits: `MembersHost`.

Depends on: `phoenix-backend`, `phoenix-host`, `phoenix-i18n`, `phoenix-media`, `phoenix-model`, `phoenix-shell-ui`, `phoenix-text`, `phoenix-theme`, `phoenix-ui-kit`. Used by: `phoenix-app`, `phoenix-modals-ui`. [README](../crates/phoenix-members-ui/README.md)

### `phoenix-settings-ui`

User settings pages built on `AppHost`: devices, sessions, billing, boosts, subscriptions, games, platforms, profile activity, rewards, connections, authorized apps, My Account rows, plus the settings state and shared widgets. About 6,660 lines. Main modules: `blocks.rs`, `nitro.rs`, `appearance.rs`, `rewards.rs`, `boost.rs`, `keybinds_view.rs`, `billing_view.rs`, `widget_add.rs`, `voice_page.rs`, `gift.rs`, `nested.rs`, `connections.rs`, `authorized_apps.rs`, `account_view.rs`. Host traits: `KeybindsHost`, `NestedHost`, `SettingsHost`, `VoicePageHost`.

Depends on: `phoenix-backend`, `phoenix-base`, `phoenix-host`, `phoenix-i18n`, `phoenix-media`, `phoenix-model`, `phoenix-shell-ui`, `phoenix-text`, `phoenix-theme`, `phoenix-ui-kit`, `phoenix-voice`, `phoenix-voice-session`. Used by: `phoenix-app`, `phoenix-modals-ui`, `phoenix-moderation-ui`, `phoenix-profile-ui`, `phoenix-voice-ui`. [README](../crates/phoenix-settings-ui/README.md)

### `phoenix-menus-ui`

Context menus generic over `H: MenusHost` (extends `AppHost`). About 850 lines. Main modules: `host.rs`, `builders.rs`, `extra.rs`, `simple.rs`, `nav.rs`, `items.rs`, `links.rs`, `announce.rs`, `textarea.rs`. Host traits: `MenusHost`.

Depends on: `phoenix-api`, `phoenix-backend`, `phoenix-host`, `phoenix-i18n`, `phoenix-media`, `phoenix-model`, `phoenix-shop-ui`, `phoenix-forum-ui`, `phoenix-modals-ui`, `phoenix-spell`, `gpui-component`, `phoenix-theme`, `phoenix-ui-kit`. Used by: `phoenix-app`. [README](../crates/phoenix-menus-ui/README.md)

### `phoenix-server-pages-ui`

Server settings pages (safety, automod, integrations, onboarding, tags, boost, analytics, templates), plus the full screen boost layer (`BoostHost`) and the guild template modal (`TemplateHost`), the Server Guide, Channels & Roles page and server tag popout (`GuideHost`), generic over `Host: ModalsHost`.

Depends on: `phoenix-api`, `phoenix-backend`, `phoenix-chat-ui`, `phoenix-home-ui`, `phoenix-i18n`, `phoenix-media`, `phoenix-model`, `phoenix-modals-ui`, `phoenix-nav-ui`, `phoenix-text`, `phoenix-theme`, `phoenix-ui-kit`, `phoenix-voice`. Used by: `phoenix-app`. Zone: Server pages. [README](../crates/phoenix-server-pages-ui/README.md)

### `phoenix-modals-ui`

Modals and the server settings sections: channel settings and permissions, create channel, member, nickname, privacy, webhooks, gift Nitro, stream feedback, create event, the report flow, group DM and folder modals, account edit flows, the app install modal, and the shared settings form/layout. About 22,296 lines. Main modules: `server_settings/`, `create_event.rs`, `channel_settings.rs`, `app_install.rs`, `account_edit.rs`, `channel_perms.rs`, `channel_overview.rs`, `gdm.rs`. Host traits: `AppInstallHost`, `ReportHost`, `UpdateHost`, `EventHost`, `GdmHost`, `ModalsHost`, `NotifyHost`, `PollHost`.
Modals and the server settings sections: channel settings and permissions, create channel, member, nickname, privacy, webhooks, gift Nitro, stream feedback, create event, the report flow, group DM and folder modals, account edit flows, the app install modal, and the shared settings form/layout. About 22,296 lines. Main modules: `server_settings/`, `create_event.rs`, `channel_settings.rs`, `app_install.rs`, `account_edit.rs`, `channel_perms.rs`, `channel_overview.rs`, `gdm.rs`. Host traits: `AppInstallHost`, `ReportHost`, `EventHost`, `GdmHost`, `ModalsHost`, `NotifyHost`, `PollHost`.
Modals and the server settings sections: channel settings and permissions, create channel, member, nickname, privacy, webhooks, gift Nitro, stream feedback, create event, the report flow, group DM and folder modals, account edit flows, the app install modal, the small windows (accept invite, leaving link, custom status, voice status, active threads, friend requests, burst upsell, forward, reactions, group DM cleanup, follow announcement channel), the generic text form, and the shared settings form/layout. About 25,000 lines. Main modules: `server_settings/`, `create_event.rs`, `channel_settings.rs`, `app_install.rs`, `account_edit.rs`, `channel_perms.rs`, `channel_overview.rs`, `gdm.rs`. Host traits: `AppInstallHost`, `ReportHost`, `UpdateHost`, `EventHost`, `GdmHost`, `ModalsHost`, `NotifyHost`, `PollHost`, `AcceptInviteHost`, `ActiveThreadsHost`, `BurstUpsellHost`, `CustomStatusHost`, `FriendRequestsHost`, `LeaveLinkHost`, `VoiceStatusHost`, `ForwardHost`, `ReactionsHost`, `GdmCleanupHost`, `FollowHost`, `FormHost`.
Modals and the server settings sections: channel settings and permissions, create channel, member, nickname, privacy, webhooks, gift Nitro, stream feedback, create event, the report flow, group DM and folder modals, account edit flows, the app install modal, the small windows (accept invite, leaving link, custom status, voice status, active threads, friend requests, burst upsell, forward, reactions, group DM cleanup, follow announcement channel), the generic text form (opened from any crate through `FormHost::open_form`), the open modal slot (`ModalView`, `ViewHost`), and the shared settings form/layout. About 25,000 lines. Main modules: `server_settings/`, `create_event.rs`, `channel_settings.rs`, `app_install.rs`, `account_edit.rs`, `channel_perms.rs`, `channel_overview.rs`, `gdm.rs`. Host traits: `AppInstallHost`, `ReportHost`, `UpdateHost`, `EventHost`, `GdmHost`, `ModalsHost`, `NotifyHost`, `PollHost`, `AcceptInviteHost`, `ActiveThreadsHost`, `BurstUpsellHost`, `CustomStatusHost`, `FriendRequestsHost`, `LeaveLinkHost`, `VoiceStatusHost`, `ForwardHost`, `ReactionsHost`, `GdmCleanupHost`, `FollowHost`, `FormHost`.

Depends on: `phoenix-api`, `phoenix-backend`, `phoenix-base`, `phoenix-host`, `phoenix-i18n`, `phoenix-media`, `phoenix-members-ui`, `phoenix-model`, `phoenix-settings-ui`, `phoenix-text`, `phoenix-theme`, `phoenix-ui-kit`. Used by: `phoenix-app`, `phoenix-forum-ui`, `phoenix-home-ui`, `phoenix-login-ui`, `phoenix-moderation-ui`, `phoenix-nav-ui`, `phoenix-pickers-ui`, `phoenix-server-pages-ui`, `phoenix-shop-ui`. [README](../crates/phoenix-modals-ui/README.md)

### `phoenix-voice-ui`

Voice and call UI components: call view layout, call toasts, activities, Go Live, voice effects and voice panel pieces. About 8,288 lines. Main modules: `panel_ui.rs`, `stage_view.rs`, `voice_row.rs`, `pip_view.rs`, `go_live_modal.rs`, `call_tile.rs`, `call.rs`, `pip.rs`. Host traits: `GoLiveHost`, `PipHost`, `StageHost`, `ToastHost`, `VoicePanelHost`, `VoiceRowHost`.
Voice and call UI components: call view layout, call toasts, activities, Go Live, game clips, voice effects and voice panel pieces. About 8,288 lines. Main modules: `panel_ui.rs`, `stage_view.rs`, `voice_row.rs`, `pip_view.rs`, `go_live_modal.rs`, `call_tile.rs`, `call.rs`, `pip.rs`. Host traits: `ClipsHost`, `GoLiveHost`, `PipHost`, `StageHost`, `VoicePanelHost`, `VoiceRowHost`.
Profile popouts, panels and editor pieces: bio, notes, games, cards, roles, sections, toolbar, voice card, profile backgrounds, effects, the profile editor and the account popout menus (`StatusHost`). About 6200 lines. Main modules: `card.rs`, `sections.rs`, `roles.rs`, `editor.rs`, `editor_view.rs`, `parts.rs`.

Depends on: `phoenix-api`, `phoenix-backend`, `phoenix-base`, `phoenix-host`, `phoenix-i18n`, `phoenix-media`, `phoenix-model`, `phoenix-search-ui`, `phoenix-settings-ui`, `phoenix-text`, `phoenix-theme`, `phoenix-ui-kit`, `phoenix-voice`, `phoenix-voice-session`. Used by: `phoenix-app`, `phoenix-chat-ui`. [README](../crates/phoenix-voice-ui/README.md)

### `phoenix-home-ui`

Home views (friends, DM home, shop, quests, Nitro, discovery): navigation state and prefs, the friends page and Active Now column, message requests and the topic popout (`FriendsHost`), the Nitro page (`HomeHost`), discovery and app launcher views, the Add a Server modal (`AddServerHost`), the invite dialogs and leave server overlay (`InviteHost`). About 5,448 lines. Main modules: `friends/`, `add_server.rs`, `discovery.rs`, `nitro/`, `requests/`, `app_launcher.rs`, `state.rs`, `discovery_view.rs`. Host traits: `AddServerHost`, `FriendsHost`, `HomeHost`, `InviteHost`.

Depends on: `phoenix-api`, `phoenix-backend`, `phoenix-base`, `phoenix-host`, `phoenix-i18n`, `phoenix-modals-ui`, `phoenix-model`, `phoenix-shell-ui`, `phoenix-text`, `phoenix-theme`, `phoenix-ui-kit`. Used by: `phoenix-app`, `phoenix-chat-ui`, `phoenix-nav-ui`, `phoenix-server-pages-ui`. [README](../crates/phoenix-home-ui/README.md)

### `phoenix-login-ui`

Login, MFA, phone gate, suspended account and appeal screens, the saved accounts list and the add account flow, generic over `LoginHost`. About 2,179 lines. Main modules: `login.rs`, `appeal.rs`, `gate.rs`, `mfa.rs`, `state.rs`, `accounts.rs`, `add_account.rs`, `host.rs`. Host traits: `LoginHost`.

Depends on: `phoenix-backend`, `phoenix-host`, `phoenix-i18n`, `phoenix-modals-ui`, `phoenix-model`, `phoenix-theme`, `phoenix-ui-kit`. Used by: `phoenix-app`. [README](../crates/phoenix-login-ui/README.md)

### `phoenix-moderation-ui`

Moderation views: join flow models and screens (generic over `JoinHost`), member applications, NSFW gate and verification banners, and the whole mod view side panel (generic over `ModViewHost`). About 3,434 lines. Main modules: `view.rs`, `flow.rs`, `join.rs`, `mod_view.rs`, `gates.rs`, `application.rs`. Host traits: `JoinHost`, `ModViewHost`.
Voice and call UI components: call view layout, call toasts, activities, Go Live and its source picker modal, voice effects and voice panel pieces. Main modules: `call.rs`, `layout.rs`, `call_toasts.rs`, `activity.rs`, `go_live.rs`, `go_live_modal.rs`, `effects.rs`, `panel.rs`, `panel_view.rs`, `call_room.rs`.
Voice and call UI components: call view layout, call toasts, activities, Go Live and its source picker modal, voice effects and voice panel pieces. Main modules: `call.rs`, `layout.rs`, `call_toasts.rs`, `activity.rs`, `go_live.rs`, `go_live_modal.rs`, `effects.rs`, `panel.rs`, `panel_view.rs`, `call_room.rs`, `call_screen.rs`.

Depends on: `phoenix-backend`, `phoenix-base`, `phoenix-i18n`, `phoenix-media`, `phoenix-modals-ui`, `phoenix-model`, `phoenix-search-ui`, `phoenix-settings-ui`, `phoenix-theme`, `phoenix-ui-kit`. Used by: `phoenix-app`. [README](../crates/phoenix-moderation-ui/README.md)

### `phoenix-pickers-ui`

Emoji, GIF, sticker and soundboard pickers: grid, items, GIF search, picker preferences and the soundboard popout behind `PickersHost`. About 2,602 lines. Main modules: `grid.rs`, `soundboard_view.rs`, `gif.rs`, `prefs.rs`, `state.rs`, `parts.rs`, `sound.rs`, `host.rs`. Host traits: `PickersHost`.

Chat view components: message rows, reactions and burst reactions, replies, forwards, spoilers, files and upload previews, video player, voice messages with recording, upload and the unsent modal (`VoiceMsgHost`), emoji and sticker popouts (`PopoutHost`), reaction hover cards (`BurstTipHost`), the app launcher (`LauncherHost`), attachment cards and upload progress (`AttachHost`), message text with inline emoji, mention pills and code spans (`RichEmojiHost`), composer pieces, skeletons and the chat state. About 10,400 lines. Main modules: `row.rs`, `reactions.rs`, `burst.rs`, `reply.rs`, `forward.rs`, `files.rs`, `upload_preview.rs`, `video_player.rs`, `voice_message.rs`, `composer.rs`, `toolbar.rs`, `selection.rs`, `state.rs`, `plaintext.rs`, `invite_kit.rs`, `thread_panel.rs`, `drop_zone.rs`, `menu_targets.rs`, `favorites.rs` (`FavoritesHost`, `ReactionPickerHost`).
Chat view components: message rows, reactions and burst reactions, replies, forwards, spoilers, files and upload previews, video player, voice messages with recording, upload and the unsent modal (`VoiceMsgHost`), emoji and sticker popouts (`PopoutHost`), the new server checklist (`WelcomeHost`), scheduled messages, AutoMod cards, the announcement composer state, composer pieces, skeletons and the chat state. About 10,400 lines. Main modules: `row.rs`, `reactions.rs`, `burst.rs`, `reply.rs`, `forward.rs`, `files.rs`, `upload_preview.rs`, `video_player.rs`, `voice_message.rs`, `composer.rs`, `toolbar.rs`, `selection.rs`, `state.rs`, `plaintext.rs`, `invite_kit.rs`, `thread_panel.rs`, `drop_zone.rs`, `menu_targets.rs`, `favorites.rs` (`FavoritesHost`, `ReactionPickerHost`).
Chat view components: message rows, reactions and burst reactions, replies, forwards, spoilers, files and upload previews, video player, voice messages with recording, upload and the unsent modal (`VoiceMsgHost`), emoji and sticker popouts (`PopoutHost`), the composer autocomplete state and popup (`AutocompleteHost`), composer pieces, skeletons and the chat state. About 10,400 lines. Main modules: `row.rs`, `reactions.rs`, `burst.rs`, `reply.rs`, `forward.rs`, `files.rs`, `upload_preview.rs`, `video_player.rs`, `voice_message.rs`, `composer.rs`, `toolbar.rs`, `selection.rs`, `state.rs`, `plaintext.rs`, `invite_kit.rs`, `thread_panel.rs`, `drop_zone.rs`, `menu_targets.rs`, `favorites.rs` (`FavoritesHost`, `ReactionPickerHost`).
Chat view components: message rows, reactions and burst reactions, replies, forwards, spoilers, files and upload previews, video player, voice messages with recording, upload and the unsent modal (`VoiceMsgHost`), emoji and sticker popouts (`PopoutHost`), composer pieces, skeletons and the chat state. About 10,400 lines. Main modules: `embed.rs` (attachments and embeds behind the `ChatHost` trait in `host.rs`), `row.rs`, `reactions.rs`, `burst.rs`, `reply.rs`, `forward.rs`, `files.rs`, `upload_preview.rs`, `video_player.rs`, `voice_message.rs`, `composer.rs`, `toolbar.rs`, `selection.rs`, `state.rs`.
Chat view components: message rows, reactions and burst reactions, replies, forwards, spoilers, files and upload previews, video player, voice messages with recording, upload and the unsent modal (`VoiceMsgHost`), emoji and sticker popouts (`PopoutHost`), composer pieces, skeletons and the chat state. About 10,400 lines. Main modules: `row.rs`, `reactions.rs`, `burst.rs`, `reply.rs`, `forward.rs`, `files.rs`, `upload_preview.rs`, `video_player.rs`, `voice_message.rs`, `composer.rs`, `toolbar.rs`, `selection.rs`, `state.rs`, `plaintext.rs`, `invite_kit.rs`, `invite_embed.rs` (`InviteHost`), `components_view.rs` (buttons, selects and V2 layout behind `ComponentsHost`), `poll_view.rs` (polls, same host).
Chat view components: message rows, reactions and burst reactions, replies, forwards, spoilers, files and upload previews, video player, voice messages with recording, upload and the unsent modal (`VoiceMsgHost`), emoji and sticker popouts (`PopoutHost`), composer pieces, skeletons and the chat state. About 10,400 lines. Main modules: `row.rs`, `reactions.rs`, `burst.rs`, `reply.rs`, `forward.rs`, `files.rs`, `upload_preview.rs`, `video_player.rs`, `voice_message.rs`, `composer.rs`, `toolbar.rs`, `selection.rs`, `state.rs`, `plaintext.rs`, `invite_kit.rs`, `invite_embed.rs` (`InviteHost`), `poll_view.rs` (polls behind `ComponentsHost`). `history.rs` holds the message cache entry, page resolver and preload policy behind `HistoryHost`.
Chat view components: message rows, reactions and burst reactions, replies, forwards, spoilers, files and upload previews, video player, voice messages with recording, upload and the unsent modal (`VoiceMsgHost`), emoji and sticker popouts (`PopoutHost`), composer pieces, skeletons and the chat state. About 10,400 lines. Main modules: `row.rs`, `reactions.rs`, `burst.rs`, `reply.rs`, `forward.rs`, `files.rs`, `upload_preview.rs`, `video_player.rs`, `voice_message.rs`, `composer.rs`, `toolbar.rs`, `selection.rs`, `state.rs`, `plaintext.rs`, `invite_kit.rs`, `invite_embed.rs` (`InviteHost`), `components_view.rs` (buttons, selects and V2 layout behind `ComponentsHost`), `poll_view.rs` (polls, same host), `interaction_modal.rs` (bot modal window, same host).
Depends on: `phoenix-api`, `phoenix-backend`, `phoenix-base`, `phoenix-host`, `phoenix-i18n`, `phoenix-media`, `phoenix-modals-ui`, `phoenix-model`, `phoenix-text`, `phoenix-theme`, `phoenix-ui-kit`. Used by: `phoenix-app`, `phoenix-chat-ui`. [README](../crates/phoenix-pickers-ui/README.md)

### `phoenix-shop-ui`

The collectibles shop: storefront data and pricing, the shop page, Shop all filters, collection pages, product and purchase modals generic over `ShopHost`, and the Quests page, quest bar and quest modals generic over `QuestHost: ShopHost`. About 5,900 lines. Main modules: `page.rs`, `quests.rs`, `model.rs`, `quest_bar.rs`, `quest_modals.rs`, `catalog.rs`, `collection.rs`, `buy.rs`. Host traits: `QuestHost`, `ShopHost`.

Depends on: `phoenix-api`, `phoenix-backend`, `phoenix-base`, `phoenix-host`, `phoenix-i18n`, `phoenix-media`, `phoenix-modals-ui`, `phoenix-model`, `phoenix-text`, `phoenix-theme`, `phoenix-ui-kit`. Used by: `phoenix-app`. [README](../crates/phoenix-shop-ui/README.md)

### `phoenix-chat-ui`

Chat view components: message rows, reactions and burst reactions, the message hover toolbar and inline edit box (`MessageExtHost`), replies, forwards, spoilers, files and upload previews, video player, voice messages with recording, upload and the unsent modal (`VoiceMsgHost`), emoji and sticker popouts (`PopoutHost`), the reaction emoji details card, mention and link hover state, composer pieces, skeletons and the chat state. About 19,820 lines. Main modules: `video_player.rs`, `voice_message.rs`, `burst.rs`, `invite_embed.rs`, `system.rs`, `embed.rs`, `voice_msg_view.rs`, `sticker_popout.rs`. Host traits: `BarsHost`, `ChatHost`, `ComponentsHost`, `InviteHost`, `MenuHost`, `MessageExtHost`, `PopoutHost`, `SysHost`, `ThreadHost`, `UnreadBarHost`, `VoiceMsgHost`.
Chat view components: message rows, reactions and burst reactions, the message hover toolbar and inline edit box (`MessageExtHost`), replies, forwards, spoilers, files and upload previews, video player, voice messages with recording, upload and the unsent modal (`VoiceMsgHost`), emoji and sticker popouts (`PopoutHost`), composer pieces, skeletons and the chat state. About 19,820 lines. Main modules: `video_player.rs`, `voice_message.rs`, `burst.rs`, `invite_embed.rs`, `system.rs`, `embed.rs`, `voice_msg_view.rs`, `sticker_popout.rs`. Host traits: `BarsHost`, `ChatHost`, `ComponentsHost`, `InviteHost`, `MenuHost`, `MessageExtHost`, `PopoutHost`, `SysHost`, `ThreadHost`, `UnreadBarHost`, `VoiceMsgHost`. Message list rows and measuring (`RowsHost`), optimistic sends (`PendingHost`), attachment action buttons (`MediaActionsHost`) and slash command status (`CommandHost`).
Chat view components: message rows, reactions and burst reactions, the message hover toolbar and inline edit box (`MessageExtHost`), replies, forwards, spoilers, files and upload previews, video player, voice messages with recording, upload and the unsent modal (`VoiceMsgHost`), emoji and sticker popouts (`PopoutHost`), composer pieces, skeletons, the channel and DM intro (`IntroHost`) and the chat state. About 19,820 lines. Main modules: `video_player.rs`, `voice_message.rs`, `burst.rs`, `invite_embed.rs`, `system.rs`, `embed.rs`, `voice_msg_view.rs`, `sticker_popout.rs`. Host traits: `BarsHost`, `ChatHost`, `ComponentsHost`, `IntroHost`, `InviteHost`, `MenuHost`, `MessageExtHost`, `PopoutHost`, `SysHost`, `ThreadHost`, `VoiceMsgHost`.
Chat view components: message rows, reactions and burst reactions, the message hover toolbar and inline edit box (`MessageExtHost`), replies, forwards, spoilers, files and upload previews, video player, voice messages with recording, upload and the unsent modal (`VoiceMsgHost`), emoji and sticker popouts (`PopoutHost`), composer pieces, skeletons, the channel and DM intro (`IntroHost`), the full message line and list row (`ChatViewHost`, `message_view.rs`) and the chat state. About 19,820 lines. Main modules: `video_player.rs`, `voice_message.rs`, `burst.rs`, `invite_embed.rs`, `system.rs`, `embed.rs`, `voice_msg_view.rs`, `sticker_popout.rs`. Host traits: `BarsHost`, `ChatHost`, `ChatViewHost`, `ComponentsHost`, `IntroHost`, `InviteHost`, `MenuHost`, `MessageExtHost`, `PopoutHost`, `SysHost`, `ThreadHost`, `UnreadBarHost`, `VoiceMsgHost`.
Chat view components: message rows, reactions and burst reactions, the message hover toolbar and inline edit box (`MessageExtHost`), replies, forwards, spoilers, files and upload previews, video player, voice messages with recording, upload and the unsent modal (`VoiceMsgHost`), emoji and sticker popouts (`PopoutHost`), composer pieces, skeletons and the chat state. About 19,820 lines. Main modules: `video_player.rs`, `voice_message.rs`, `burst.rs`, `invite_embed.rs`, `system.rs`, `embed.rs`, `voice_msg_view.rs`, `sticker_popout.rs`. Host traits: `BarsHost`, `ChatHost`, `ComponentsHost`, `InviteHost`, `MenuHost`, `MessageExtHost`, `PopoutHost`, `SysHost`, `MosaicHost`, `SlashHost`, `ThreadHost`, `UnreadBarHost`, `VoiceMsgHost`.
Chat view components: message rows, reactions and burst reactions, the message hover toolbar and inline edit box (`MessageExtHost`), replies, forwards, spoilers, files and upload previews, video player, voice messages with recording, upload and the unsent modal (`VoiceMsgHost`), emoji and sticker popouts (`PopoutHost`), composer pieces, skeletons, the channel and DM intro (`IntroHost`) and the chat state. About 19,820 lines. Main modules: `video_player.rs`, `voice_message.rs`, `burst.rs`, `invite_embed.rs`, `system.rs`, `embed.rs`, `voice_msg_view.rs`, `sticker_popout.rs`. Host traits: `BarsHost`, `ChatHost`, `ComponentsHost`, `IntroHost`, `InviteHost`, `MenuHost`, `MessageExtHost`, `MosaicHost`, `PopoutHost`, `SlashHost`, `SysHost`, `ThreadHost`, `VoiceMsgHost`.
Chat view components: message rows, reactions and burst reactions, the message hover toolbar and inline edit box (`MessageExtHost`), replies, forwards, spoilers, files and upload previews, video player, voice messages with recording, upload and the unsent modal (`VoiceMsgHost`), emoji and sticker popouts (`PopoutHost`), composer pieces, skeletons, the channel and DM intro (`IntroHost`), the channel header and discovery notice (`ChatHeaderHost`) and the chat state. About 20,330 lines. Main modules: `video_player.rs`, `voice_message.rs`, `burst.rs`, `invite_embed.rs`, `system.rs`, `embed.rs`, `voice_msg_view.rs`, `sticker_popout.rs`. Host traits: `BarsHost`, `ChatHeaderHost`, `ChatHost`, `ComponentsHost`, `IntroHost`, `InviteHost`, `MenuHost`, `MessageExtHost`, `PopoutHost`, `SysHost`, `ThreadHost`, `VoiceMsgHost`.
Chat view components: message rows, reactions and burst reactions, the message hover toolbar and inline edit box (`MessageExtHost`), replies, forwards, spoilers, files and upload previews, video player, voice messages with recording, upload and the unsent modal (`VoiceMsgHost`), emoji and sticker popouts (`PopoutHost`), composer pieces, skeletons, the channel and DM intro (`IntroHost`), the channel header and discovery notice (`ChatHeaderHost`) and the chat state. About 20,330 lines. Main modules: `video_player.rs`, `voice_message.rs`, `burst.rs`, `invite_embed.rs`, `system.rs`, `embed.rs`, `voice_msg_view.rs`, `sticker_popout.rs`. Host traits: `BarsHost`, `ChatHeaderHost`, `ChatHost`, `ComponentsHost`, `IntroHost`, `InviteHost`, `MenuHost`, `MessageExtHost`, `PopoutHost`, `SysHost`, `ThreadHost`, `VoiceMsgHost`, `WaveHost`.
Chat view components: message rows, reactions and burst reactions, replies, forwards, spoilers, files and upload previews, video player, voice messages with recording, upload and the unsent modal (`VoiceMsgHost`), emoji and sticker popouts (`PopoutHost`), system messages (joins, pins, calls, threads, poll results, `SysHost`), composer pieces, skeletons and the chat state. About 19,820 lines. Main modules: `video_player.rs`, `voice_message.rs`, `burst.rs`, `invite_embed.rs`, `system.rs`, `embed.rs`, `voice_msg_view.rs`, `sticker_popout.rs`. Host traits: `BarsHost`, `ChatHost`, `ComponentsHost`, `InviteHost`, `MenuHost`, `PopoutHost`, `SysHost`, `ThreadHost`, `VoiceMsgHost`.
Chat view components: message rows, reactions and burst reactions, replies, forwards, spoilers, files and upload previews, video player, voice messages with recording, upload and the unsent modal (`VoiceMsgHost`), emoji and sticker popouts (`PopoutHost`), system messages (joins, pins, calls, threads, poll results, `SysHost`), composer pieces, skeletons and the chat state. About 19,820 lines. Main modules: `video_player.rs`, `voice_message.rs`, `burst.rs`, `invite_embed.rs`, `invite_cards.rs`, `system.rs`, `embed.rs`, `voice_msg_view.rs`, `sticker_popout.rs`. Host traits: `BarsHost`, `ChatHost`, `ComponentsHost`, `InviteHost`, `MenuHost`, `PopoutHost`, `SysHost`, `ThreadHost`, `VoiceMsgHost`.

Depends on: `phoenix-api`, `phoenix-backend`, `phoenix-base`, `phoenix-home-ui`, `phoenix-host`, `phoenix-i18n`, `phoenix-media`, `phoenix-modals-ui`, `phoenix-model`, `phoenix-pickers-ui`, `phoenix-text`, `phoenix-theme`, `phoenix-ui-kit`, `phoenix-voice`, `phoenix-voice-ui`. Used by: `phoenix-app`, `phoenix-forum-ui`, `phoenix-nav-ui`, `phoenix-profile-ui`, `phoenix-spell`. [README](../crates/phoenix-chat-ui/README.md)

### `phoenix-forum-ui`

Forums, media channels, threads, pins and scheduled events, generic over `ForumHost`. About 3,950 lines. Main modules: `view.rs`, `events.rs`, `cards.rs`, `forum_kit.rs`, `thread_menu.rs`, `thread_resize.rs`, `thread_create.rs`, `state.rs`, `host.rs`. Host traits: `ForumHost`, `ForumViewHost`, `ThreadCreateHost`.

Emoji, GIF, sticker and soundboard pickers: grid, items, GIF search, picker preferences and the soundboard popout behind `PickersHost`, plus the picker frame, emoji and sticker bodies, open/close/pick control, frecency and overlays behind `PickerHost`. About 3,800 lines. Main modules: `grid.rs`, `item.rs`, `gif.rs`, `parts.rs`, `prefs.rs`, `state.rs`, `sound.rs`, `soundboard_view.rs`, `frame.rs`, `emoji_view.rs`, `sticker_view.rs`, `control.rs`, `host.rs`.
Depends on: `phoenix-actions`, `phoenix-api`, `phoenix-backend`, `phoenix-base`, `phoenix-chat-ui`, `phoenix-host`, `phoenix-i18n`, `phoenix-media`, `phoenix-modals-ui`, `phoenix-model`, `phoenix-shell-ui`, `phoenix-text`, `phoenix-theme`, `phoenix-ui-kit`. Used by: `phoenix-app`. [README](../crates/phoenix-forum-ui/README.md)

### `phoenix-nav-ui`

Navigation: the guild rail (`RailHost`), the channel sidebar and channel list (`SidebarHost`), drag and drop for both, guild badges, the favorites empty page and thread settings modal (`FavoriteChannelsHost`), and the quick switcher with its ranking (`SwitcherHost`). About 5,444 lines. Main modules: `rail.rs`, `rail_view.rs`, `switcher_rank.rs`, `sidebar_view.rs`, `channel_list.rs`, `channel_row.rs`, `channel_dnd.rs`, `rail_dnd.rs`. Host traits: `RailHost`, `SidebarHost`, `SwitcherHost`, `FavoriteChannelsHost`.

Depends on: `phoenix-api`, `phoenix-backend`, `phoenix-base`, `phoenix-chat-ui`, `phoenix-home-ui`, `phoenix-host`, `phoenix-i18n`, `phoenix-media`, `phoenix-modals-ui`, `phoenix-model`, `phoenix-text`, `phoenix-theme`, `phoenix-ui-kit`. Used by: `phoenix-app`. [README](../crates/phoenix-nav-ui/README.md)

### `phoenix-profile-ui`

Profile popouts, panels and editor pieces: bio, notes, games, cards, roles, sections, toolbar, voice card, profile backgrounds, effects and the profile editor with its game widget drafts. About 7,680 lines. Main modules: `editor_view.rs`, `game_draft.rs`, `toolbar.rs`, `app_directory.rs`, `parts.rs`, `fx.rs`, `voice.rs`, `card.rs`, `bot.rs`, `collectible_picker.rs`. Host traits: `AppProfileHost`, `BotHost`, `CardHost`, `EditorHost`, `PickerHost`, `RolesHost`, `SectionsHost`, `ToolbarHost`, `VoiceCardHost`.

Depends on: `phoenix-backend`, `phoenix-base`, `phoenix-chat-ui`, `phoenix-host`, `phoenix-i18n`, `phoenix-media`, `phoenix-model`, `phoenix-server-pages-ui`, `phoenix-settings-ui`, `phoenix-text`, `phoenix-theme`, `phoenix-ui-kit`. Used by: `phoenix-app`. [README](../crates/phoenix-profile-ui/README.md)

### `phoenix-spell`

Moderation views: join flow models and screens (generic over `JoinHost`), member applications and their modal (`ApplicationHost`), NSFW gate and verification banners, and the whole mod view side panel (generic over `ModViewHost`). Main modules: `join.rs`, `flow.rs`, `application.rs`, `application_view.rs`, `gates.rs`, `mod_view.rs`, `view.rs`.
Composer spell checking: Hunspell dictionary discovery, the shared engine with its cache and suggestions, learned words, and the ranges of a draft that get checked. About 765 lines. Main modules: `dicts.rs`, `words.rs`, `tests.rs`.

Depends on: `phoenix-base`, `phoenix-chat-ui`, `phoenix-i18n`, `phoenix-text`. Used by: `phoenix-app`. [README](../crates/phoenix-spell/README.md)

### `phoenix-app`

The desktop application and the only binary: `PhoenixApp`, the window, the `AppHost` implementation and every zone trait impl, event handling, the render root, the MCP automation server, and the UI modules not yet moved to a feature crate. About 71,104 lines. Main modules: `ui/`, `actions/`, `app/`, `host.rs`, `app.rs`, `commands/`, `automation/`, `auth/`.

Depends on: `phoenix-actions`, `phoenix-api`, `phoenix-backend`, `phoenix-base`, `phoenix-chat-ui`, `phoenix-desktop`, `phoenix-discord`, `phoenix-forum-ui`, `phoenix-home-ui`, `phoenix-host`, `phoenix-i18n`, `phoenix-inbox-ui`, `phoenix-login-ui`, `phoenix-media`, `phoenix-members-ui`, `phoenix-mock`, `phoenix-modals-ui`, `phoenix-model`, `phoenix-moderation-ui`, `phoenix-nav-ui`, `phoenix-pickers-ui`, `phoenix-profile-ui`, `phoenix-search-ui`, `phoenix-server-pages-ui`, `phoenix-settings-ui`, `phoenix-shell-ui`, `phoenix-shop-ui`, `phoenix-spell`, `phoenix-text`, `phoenix-theme`, `phoenix-ui-kit`, `phoenix-voice`, `phoenix-voice-session`, `phoenix-voice-ui`. Used by: nothing (top of the graph). [README](../crates/phoenix-app/README.md)

### `phoenix-shots`

Offscreen render, probe, benchmark and MCP automation examples (`real_shots`, `views`, `call_view`, `frames`, `screenshot`, `automation_host`, `phoenix-mcp`, ...). Moved out of `phoenix-app` so the app crate holds only the client. Build with `cargo build -p phoenix-shots --example <name>`.

Depends on (dev): `phoenix-app`, `phoenix-api`, `phoenix-voice`. Used by: nothing. [README](../crates/phoenix-shots/README.md)

## Host traits

UI crates never name `PhoenixApp`. A view is a function or component generic over a host type `H`, and the host is reached through traits:

- `phoenix_host::AppHost` is the base contract shared by every zone (store reads, navigation, toasts, modals, settings writes, `backend()`). It is kept small and only grows when several zones need the same thing.
- Each zone declares its own trait in its crate, on top of `AppHost` or of another zone trait: `RailHost` and `SidebarHost: RailHost` in phoenix-nav-ui, `ModalsHost` and `PollHost: ModalsHost` in phoenix-modals-ui, `BotHost` in phoenix-profile-ui, `SysHost` and `MenuHost: SysHost` in phoenix-chat-ui, and so on. The full list is in each crate entry above.
- phoenix-app implements every trait for `PhoenixApp`, `AppHost` in `src/host.rs` and zone traits next to the glue of that zone (`ui/sidebar.rs`, `ui/server_pages/mod.rs`, ...).

New host methods go in the zone trait, never at the end of `AppHost`. The pattern and a template are in [COMPONENTS.md](COMPONENTS.md).

### AppHost contract

| Need | Through |
|---|---|
| Store reads | `me`, `user`, `guilds`, `guild`, `channel`, `presence_of`, `selected_guild`, `selected_channel`, `profile` / `profile_mut` |
| Chat reads | `chat()` (associated type `Chat`), `member_user` (returns `Cow`), `member_nick`, `author_role_style`, `synced()`, `local_prefs()` |
| Navigation and feedback | `navigate(Nav, cx)`, `toast`, `action_toast`, `open_modal` / `close_modal`, `open_settings` |
| Actions | `start_edit`, `delete_message`, `open_forward`, `move_channel`, `toggle_ignore`, `report_user`, each a thin wrapper over a `PhoenixApp` method |
| Writes | `save_settings(SettingsPatch, cx)`, `parity_toast_request` |
| Backend | `backend()` returns the `Arc<dyn Backend>` from phoenix-backend |
| Permissions | `has_permission(guild, bit)`, a default method over `phoenix_backend::perms` |
| Page state | `prefs` / `prefs_mut`, `settings` / `settings_mut` (associated types from phoenix-settings-ui) |

Theme tokens (`phoenix-theme`), effective prefs (`phoenix_base::prefs`) and translations (`phoenix_i18n::t!`) are globals, read directly without the host. The contract has no escape hatch to `&mut PhoenixApp`.

### Slices

`PhoenixApp` keeps its state in slices, one field per slice. The slice types live in `phoenix_backend::state` or in the owning UI crate:

| Field | Type | Holds |
|---|---|---|
| `composing` | `ComposeState` | reply target, edit, typing |
| `side` | `SideState` | collapsed categories, favorites view |
| `lists` | `ListsSlice` | list rows and scroll states |
| `nav` | `phoenix_home_ui::state::NavState` | current page and history |
| `sel` | `Selection` | guild, channel, last channel per guild |
| `vc` | `VoiceSlice` | voice channel and call UI state |
| `login` | `LoginForm` | login form inputs |
| `settings`, `prefs` | `phoenix_settings_ui::state::{SettingsState, Prefs}` | open settings page and its drafts |

## Where state lives

- **Discord data** (messages, members, presences, read states) is owned by the backend: `phoenix-discord` keeps the message store and caches on top of `phoenix_api::cache`; `phoenix-mock` holds the demo data. The app keeps the copy it renders (guilds, channels, users, visible messages) in `PhoenixApp`, updated only from `AppEvent`s.
- **UI state** sits in the `PhoenixApp` slices above, plus `Entity<T>` components that own their own state (scroll, editors, pages).
- **Synced settings** (`SyncedSettings`, the protobuf user settings) come from the gateway and are written back with `save_settings(SettingsPatch)`. **Local preferences** (`LocalPrefs`, effective prefs in `phoenix_base::prefs`) are stored on disk under the paths from `phoenix_base::paths`.
- **Globals**: theme tokens (`phoenix-theme`) and translations (`phoenix-i18n`) are read directly, never passed as props.
- **Voice**: the transport state is in `phoenix-voice`, the call (pipelines, devices, prefs) in `phoenix-voice-session`, and what the UI shows in the `vc` slice.

## From gateway event to pixels

Taking a new message as the example:

1. `phoenix_api::gateway` reads a frame from the WebSocket, inflates it (zlib or zstd) and decodes a `MESSAGE_CREATE` into a wire model from `phoenix_api::models`.
2. `phoenix-discord` (`DiscordBackend`) receives the event on its gateway task, updates its message store and caches, converts the wire model into a `phoenix_model::Message` (`convert/`) and calls the `EventSink` with `AppEvent::MessageCreate`.
3. The sink, installed by `PhoenixApp::new` through `Backend::set_event_sink`, pushes the event onto an unbounded channel. That is the only hand-off between the backend threads and the UI thread.
4. A task spawned on the GPUI foreground drains the channel, batches whatever is queued, and calls `PhoenixApp::handle_event` for each event inside one `update`. `handle_event` (in `crates/phoenix-app/src/app.rs`) applies it to the app copy and slices, using the pure reducers in `phoenix_backend::reducers` where they exist (unread, pins, channel order), and notifies GPUI that the view changed.
5. GPUI re-renders `PhoenixApp` (`app/render.rs`). Feature roots read the new state through `AppHost` and build props; components such as the message row in `phoenix-chat-ui` render it with `phoenix-text` (markdown, emoji), `phoenix-media` (images, stickers) and `phoenix-theme` tokens.

The reverse path (a click to a REST call) goes from a component event to the feature root, then to an `AppHost` method or `host.backend()`, then to `phoenix-discord`, which calls `phoenix_api::rest`. The result comes back as another `AppEvent`, so the UI never updates from a REST response directly.

Perf probes (`phoenix_base::perf`) stamp each event when it enters the sink and when `handle_event` finishes, which is how the event latency in [BENCHMARKS.md](BENCHMARKS.md) and [perf.md](perf.md) is measured.

## How the split went

On 2026-11-30 the whole client was one 246,590-line crate, and every edit re-checked all of it. All 46 top-level modules formed one dependency cycle, mostly because low-level modules (theme, fonts, notifications) reached back into `ui`. The split cut those back-edges first, then moved leaves upward: base, i18n, theme, model, text and media, then the `Backend` trait and its data types into phoenix-backend, the `AppHost` contract, the ui-kit primitives, and finally one feature crate per zone. phoenix-app keeps `pub use` re-exports so call sites did not change during the moves, and no move changed a pixel or a behaviour.

Integrator clippy time went from a median of 1 min 26 s to 1 min 07 s after the first four leaf crates. Edit loop numbers are in [DEV_LOOP.md](DEV_LOOP.md).
