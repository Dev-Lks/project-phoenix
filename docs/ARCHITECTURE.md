# Architecture

Discord Phoenix is a Cargo workspace. Every crate lives under `crates/`; `phoenix-app` is the only binary. This page covers the crate graph, what each crate does, how UI code reaches app state, and how a gateway event becomes pixels. How the split is progressing is in [MODULARIZATION.md](MODULARIZATION.md) and [REFACTOR_PLAN.md](REFACTOR_PLAN.md).

Crate list and edges are read from each `crates/*/Cargo.toml` (normal dependencies only). Run `scripts/docs/check_crate_docs.sh` to find crates missing a README or an entry here.

## Crate graph

Layers go from bottom (no Phoenix dependency) to top. A crate only depends on crates in lower layers.

| Layer | Crates |
|---|---|
| 0 | [`phoenix-api`](../crates/phoenix-api), [`phoenix-voice`](../crates/phoenix-voice) |
| 1 | [`phoenix-base`](../crates/phoenix-base) |
| 2 | [`phoenix-i18n`](../crates/phoenix-i18n) |
| 3 | [`phoenix-model`](../crates/phoenix-model), [`phoenix-theme`](../crates/phoenix-theme) |
| 4 | [`phoenix-text`](../crates/phoenix-text) |
| 5 | [`phoenix-backend`](../crates/phoenix-backend), [`phoenix-media`](../crates/phoenix-media) |
| 6 | [`phoenix-home-ui`](../crates/phoenix-home-ui), [`phoenix-host`](../crates/phoenix-host), [`phoenix-inbox-ui`](../crates/phoenix-inbox-ui), [`phoenix-login-ui`](../crates/phoenix-login-ui), [`phoenix-members-ui`](../crates/phoenix-members-ui), [`phoenix-nav-ui`](../crates/phoenix-nav-ui), [`phoenix-ui-kit`](../crates/phoenix-ui-kit), [`phoenix-voice-session`](../crates/phoenix-voice-session) |
| 7 | [`phoenix-profile-ui`](../crates/phoenix-profile-ui), [`phoenix-search-ui`](../crates/phoenix-search-ui), [`phoenix-settings-ui`](../crates/phoenix-settings-ui), [`phoenix-voice-ui`](../crates/phoenix-voice-ui) |
| 8 | [`phoenix-chat-ui`](../crates/phoenix-chat-ui), [`phoenix-discord`](../crates/phoenix-discord), [`phoenix-modals-ui`](../crates/phoenix-modals-ui) |
| 9 | [`phoenix-mock`](../crates/phoenix-mock), [`phoenix-pickers-ui`](../crates/phoenix-pickers-ui) |
| 10 | [`phoenix-app`](../crates/phoenix-app) |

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
  phoenix_chat_ui --> phoenix_host
  phoenix_chat_ui --> phoenix_i18n
  phoenix_chat_ui --> phoenix_media
  phoenix_chat_ui --> phoenix_model
  phoenix_chat_ui --> phoenix_text
  phoenix_chat_ui --> phoenix_theme
  phoenix_chat_ui --> phoenix_ui_kit
  phoenix_chat_ui --> phoenix_voice
  phoenix_chat_ui --> phoenix_voice_ui
  phoenix_discord --> phoenix_api
  phoenix_discord --> phoenix_backend
  phoenix_discord --> phoenix_base
  phoenix_discord --> phoenix_home_ui
  phoenix_discord --> phoenix_i18n
  phoenix_discord --> phoenix_inbox_ui
  phoenix_discord --> phoenix_media
  phoenix_discord --> phoenix_model
  phoenix_discord --> phoenix_settings_ui
  phoenix_discord --> phoenix_theme
  phoenix_discord --> phoenix_ui_kit
  phoenix_discord --> phoenix_voice
  phoenix_home_ui --> phoenix_backend
  phoenix_home_ui --> phoenix_i18n
  phoenix_home_ui --> phoenix_model
  phoenix_host --> phoenix_backend
  phoenix_host --> phoenix_model
  phoenix_i18n --> phoenix_base
  phoenix_inbox_ui --> phoenix_backend
  phoenix_inbox_ui --> phoenix_model
  phoenix_login_ui --> phoenix_backend
  phoenix_login_ui --> phoenix_i18n
  phoenix_media --> phoenix_api
  phoenix_media --> phoenix_base
  phoenix_media --> phoenix_model
  phoenix_media --> phoenix_text
  phoenix_media --> phoenix_voice
  phoenix_mock --> phoenix_api
  phoenix_mock --> phoenix_backend
  phoenix_mock --> phoenix_chat_ui
  phoenix_mock --> phoenix_discord
  phoenix_mock --> phoenix_i18n
  phoenix_mock --> phoenix_inbox_ui
  phoenix_mock --> phoenix_media
  phoenix_mock --> phoenix_model
  phoenix_mock --> phoenix_settings_ui
  phoenix_mock --> phoenix_voice
  phoenix_modals_ui --> phoenix_api
  phoenix_modals_ui --> phoenix_backend
  phoenix_modals_ui --> phoenix_host
  phoenix_modals_ui --> phoenix_i18n
  phoenix_modals_ui --> phoenix_media
  phoenix_modals_ui --> phoenix_model
  phoenix_modals_ui --> phoenix_settings_ui
  phoenix_modals_ui --> phoenix_text
  phoenix_modals_ui --> phoenix_theme
  phoenix_modals_ui --> phoenix_ui_kit
  phoenix_model --> phoenix_base
  phoenix_model --> phoenix_i18n
  phoenix_nav_ui --> phoenix_backend
  phoenix_nav_ui --> phoenix_model
  phoenix_nav_ui --> phoenix_theme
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
  phoenix_profile_ui --> phoenix_host
  phoenix_profile_ui --> phoenix_i18n
  phoenix_profile_ui --> phoenix_media
  phoenix_profile_ui --> phoenix_model
  phoenix_profile_ui --> phoenix_text
  phoenix_profile_ui --> phoenix_theme
  phoenix_profile_ui --> phoenix_ui_kit
  phoenix_search_ui --> phoenix_api
  phoenix_search_ui --> phoenix_host
  phoenix_search_ui --> phoenix_i18n
  phoenix_search_ui --> phoenix_model
  phoenix_search_ui --> phoenix_theme
  phoenix_search_ui --> phoenix_ui_kit
  phoenix_settings_ui --> phoenix_backend
  phoenix_settings_ui --> phoenix_host
  phoenix_settings_ui --> phoenix_i18n
  phoenix_settings_ui --> phoenix_model
  phoenix_settings_ui --> phoenix_theme
  phoenix_settings_ui --> phoenix_ui_kit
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
  phoenix_voice_ui --> phoenix_backend
  phoenix_voice_ui --> phoenix_base
  phoenix_voice_ui --> phoenix_host
  phoenix_voice_ui --> phoenix_i18n
  phoenix_voice_ui --> phoenix_model
  phoenix_app --> everything["every other crate"]
```

`phoenix-app` depends on every crate, so its edges are left out of the diagram.

## Crates

### `phoenix-api`

Talks to Discord as a user account: REST client with per-route rate limiting and backoff, the main gateway (zlib/zstd transport, events, commands), the wire models and an in-memory cache. Knows nothing about GPUI. About 18,600 lines. Main modules: `rest/` (one file per API area: auth, messages, guilds, members, search, uploads, settings…), `gateway/` (connection, `events.rs`, compression), `models/` (channel, guild, member, message, role, user, snowflake, permissions), `cache.rs`, `remote_auth.rs` (QR login), `captcha.rs`, `props.rs` (client properties).

Depends on: no Phoenix crate. Used by: `phoenix-app`, `phoenix-backend`, `phoenix-base`, `phoenix-chat-ui`, `phoenix-discord`, `phoenix-media`, `phoenix-mock`, `phoenix-modals-ui`, `phoenix-search-ui`, `phoenix-text`, `phoenix-voice-session`. Zone: API / gateway. [README](../crates/phoenix-api/README.md)

### `phoenix-voice`

Voice and video transport: voice gateway v8, UDP and RTP, transport encryption, codec negotiation, DAVE end-to-end encryption, screen capture and the push-to-talk hotkey. No UI and no app types. About 14,000 lines. Main modules: `gateway/`, `udp.rs`, `rtp/`, `crypto.rs`, `dave/`, `codec.rs`, `audio/`, `media/`, `screencast.rs`, `session.rs`, `hotkey.rs` / `win_hotkey.rs`.

Depends on: no Phoenix crate. Used by: `phoenix-app`, `phoenix-backend`, `phoenix-chat-ui`, `phoenix-discord`, `phoenix-media`, `phoenix-mock`, `phoenix-voice-session`. Zone: Voice. [README](../crates/phoenix-voice/README.md)

### `phoenix-base`

Low-level services shared by every other crate: data paths, logging, perf probes, memory and idle tracking, and the effective preferences (`prefs`) read across the UI. About 1,100 lines. Main modules: `paths.rs`, `logging.rs`, `perf.rs`, `memory.rs`, `idle.rs`, `prefs.rs`, `discord_cache.rs` (finds the local Discord install and cache).

Depends on: `phoenix-api`. Used by: `phoenix-app`, `phoenix-backend`, `phoenix-chat-ui`, `phoenix-discord`, `phoenix-i18n`, `phoenix-media`, `phoenix-modals-ui`, `phoenix-model`, `phoenix-pickers-ui`, `phoenix-profile-ui`, `phoenix-text`, `phoenix-theme`, `phoenix-ui-kit`, `phoenix-voice-session`, `phoenix-voice-ui`. Zone: Core. [README](../crates/phoenix-base/README.md)

### `phoenix-i18n`

Translations and formatting: the `t!()` macro, message catalogs, language list, remote catalog refresh and date/number formatting. About 1,300 lines. Main modules: `messages.rs`, `languages.rs`, `intl.rs`, `remote.rs`.

Depends on: `phoenix-base`. Used by: `phoenix-app`, `phoenix-backend`, `phoenix-chat-ui`, `phoenix-discord`, `phoenix-home-ui`, `phoenix-login-ui`, `phoenix-mock`, `phoenix-modals-ui`, `phoenix-model`, `phoenix-pickers-ui`, `phoenix-profile-ui`, `phoenix-search-ui`, `phoenix-settings-ui`, `phoenix-text`, `phoenix-theme`, `phoenix-ui-kit`, `phoenix-voice-ui`. Zone: i18n. [README](../crates/phoenix-i18n/README.md)

### `phoenix-model`

App-side data types for messages, guilds, channels and users (the shapes the UI renders, not the wire models), plus message grouping and member indexes. About 1,100 lines. Main modules: `lib.rs` (core types, `Id`), `grouping.rs`, `member_index.rs`, `guild_live.rs`, `thread_recent.rs`, `saved_accounts.rs`.

Depends on: `phoenix-base`, `phoenix-i18n`. Used by: `phoenix-app`, `phoenix-backend`, `phoenix-chat-ui`, `phoenix-discord`, `phoenix-home-ui`, `phoenix-host`, `phoenix-inbox-ui`, `phoenix-media`, `phoenix-mock`, `phoenix-modals-ui`, `phoenix-nav-ui`, `phoenix-pickers-ui`, `phoenix-profile-ui`, `phoenix-search-ui`, `phoenix-settings-ui`, `phoenix-text`, `phoenix-ui-kit`, `phoenix-voice-session`, `phoenix-voice-ui`. Zone: Core. [README](../crates/phoenix-model/README.md)

### `phoenix-theme`

Colour tokens and theme state: generated tokens from the official client CSS, client theme mixing, profile themes, the icon set and theme hot reload. About 28,500 lines. Main modules: `generated.rs` (token table), `client_theme.rs`, `client_mix.rs`, `profile_theme.rs`, `icons/`, `hot.rs`, `space` (spacing constants).

Depends on: `phoenix-base`, `phoenix-i18n`. Used by: `phoenix-app`, `phoenix-backend`, `phoenix-chat-ui`, `phoenix-discord`, `phoenix-modals-ui`, `phoenix-nav-ui`, `phoenix-pickers-ui`, `phoenix-profile-ui`, `phoenix-search-ui`, `phoenix-settings-ui`, `phoenix-text`, `phoenix-ui-kit`. Zone: Visual. [README](../crates/phoenix-theme/README.md)

### `phoenix-text`

Text pipeline: Discord markdown parsing, rich text layout, emoji tables and sequences, fonts, and search highlighting. About 8,900 lines. Main modules: `markdown/`, `richtext/`, `emoji*.rs` (data, tables, sequences), `fonts/`, `search_highlight.rs`, `plaintext.rs`.

Depends on: `phoenix-api`, `phoenix-base`, `phoenix-i18n`, `phoenix-model`, `phoenix-theme`. Used by: `phoenix-app`, `phoenix-backend`, `phoenix-chat-ui`, `phoenix-media`, `phoenix-modals-ui`, `phoenix-pickers-ui`, `phoenix-profile-ui`, `phoenix-ui-kit`. Zone: Text / chat. [README](../crates/phoenix-text/README.md)

### `phoenix-backend`

The contract between the UI and Discord: the `Backend` trait and `AppEvent` enum, state slices kept by the app, pure reducers, and the shared data types used as component props. About 7,000 lines. Main modules: `backend.rs` (`Backend`, `AppEvent`, `EventSink`), `state/` (compose, side, lists, selection, voice slices), `reducers/` (channel order, pins, unread, parse), `types/` (settings, sessions, billing, profile editor, voice…), `perms.rs`, `reminders.rs`, `slash.rs`, `guard.rs`.

Depends on: `phoenix-api`, `phoenix-base`, `phoenix-i18n`, `phoenix-model`, `phoenix-text`, `phoenix-theme`, `phoenix-voice`. Used by: `phoenix-app`, `phoenix-chat-ui`, `phoenix-discord`, `phoenix-home-ui`, `phoenix-host`, `phoenix-inbox-ui`, `phoenix-login-ui`, `phoenix-mock`, `phoenix-modals-ui`, `phoenix-nav-ui`, `phoenix-pickers-ui`, `phoenix-profile-ui`, `phoenix-settings-ui`, `phoenix-voice-session`, `phoenix-voice-ui`. Zone: Backend. [README](../crates/phoenix-backend/README.md)

### `phoenix-media`

Loading and caching media: images, animated GIF and Lottie stickers, emoji images, video and audio files, frame timing and an LRU cache. Also the yt-dlp bridge for embeds. About 2,900 lines. Main modules: `cache.rs`, `lru.rs`, `emoji.rs`, `lottie.rs`, `frame_delay.rs`, `video_file.rs`, `audio_file.rs`, `ytdlp.rs`.

Depends on: `phoenix-api`, `phoenix-base`, `phoenix-model`, `phoenix-text`, `phoenix-voice`. Used by: `phoenix-app`, `phoenix-chat-ui`, `phoenix-discord`, `phoenix-mock`, `phoenix-modals-ui`, `phoenix-pickers-ui`, `phoenix-profile-ui`, `phoenix-ui-kit`. Zone: Media. [README](../crates/phoenix-media/README.md)

### `phoenix-home-ui`

Home views (friends, DM home, shop, quests, Nitro, discovery): navigation state and prefs, the friends page and Active Now column, message requests and the topic popout (`FriendsHost`), the Nitro page (`HomeHost`), discovery and app launcher views. About 4700 lines. Main modules: `state.rs`, `host.rs`, `prefs.rs`, `topic.rs`, `friends/`, `requests/`, `nitro/`.

Depends on: `phoenix-api`, `phoenix-backend`, `phoenix-base`, `phoenix-host`, `phoenix-i18n`, `phoenix-model`, `phoenix-modals-ui`, `phoenix-shell-ui`, `phoenix-text`, `phoenix-theme`, `phoenix-ui-kit`. Used by: `phoenix-app`, `phoenix-chat-ui`, `phoenix-discord`. Zone: Home. [README](../crates/phoenix-home-ui/README.md)

### `phoenix-shop-ui`

The collectibles shop: storefront data and pricing, the shop page generic over `ShopHost: AppHost`, and the Quests page, quest bar and quest modals generic over `QuestHost: ShopHost`. Catalog, collection, product and checkout views are still rendered in phoenix-app. About 4,800 lines. Main modules: `page.rs`, `quests.rs`, `quest_bar.rs`, `quest_modals.rs`, `host.rs`, `model.rs`, `catalog.rs`, `collection.rs`, `buy.rs`, `pdp.rs`, `look.rs`, `quest.rs`.

Depends on: `phoenix-api`, `phoenix-backend`, `phoenix-base`, `phoenix-host`, `phoenix-i18n`, `phoenix-media`, `phoenix-modals-ui`, `phoenix-model`, `phoenix-text`, `phoenix-theme`, `phoenix-ui-kit`. Used by: `phoenix-app`. Zone: Shop. [README](../crates/phoenix-shop-ui/README.md)

### `phoenix-host`

The `AppHost` trait and `Nav` enum. UI crates are written against this trait instead of `PhoenixApp`; phoenix-app implements it in `src/host.rs`. About 100 lines. Main modules: `lib.rs` only.

Depends on: `phoenix-backend`, `phoenix-model`. Used by: `phoenix-app`, `phoenix-chat-ui`, `phoenix-modals-ui`, `phoenix-pickers-ui`, `phoenix-profile-ui`, `phoenix-search-ui`, `phoenix-settings-ui`, `phoenix-voice-ui`. Zone: Architecture. [README](../crates/phoenix-host/README.md)

### `phoenix-inbox-ui`

Inbox: unreads, mentions and "for you". For now it holds the unreads tab logic. About 200 lines. Main modules: `inbox_unreads.rs`.

Depends on: `phoenix-backend`, `phoenix-model`. Used by: `phoenix-app`, `phoenix-discord`, `phoenix-mock`. Zone: Inbox. [README](../crates/phoenix-inbox-ui/README.md)

### `phoenix-login-ui`

Login, MFA, suspension and appeal screens. For now it holds the login texts; the screens are still in phoenix-app. About 0 lines. Main modules: `text.rs`.

Depends on: `phoenix-backend`, `phoenix-i18n`. Used by: `phoenix-app`. Zone: Login. [README](../crates/phoenix-login-ui/README.md)

### `phoenix-forum-ui`

Forums, media channels, threads, pins and scheduled events, generic over `ForumHost`. Main modules: `events.rs`, `forum_kit.rs`, `cards.rs`, `thread_menu.rs`, `thread_resize.rs`.

Depends on: `phoenix-backend`, `phoenix-host`, `phoenix-model`, `phoenix-text`, `phoenix-theme`, `phoenix-ui-kit`. Used by: `phoenix-app`. Zone: Forums and threads. [README](../crates/phoenix-forum-ui/README.md)

### `phoenix-members-ui`

Member list building blocks: time labels, server tag, bot tag, mobile avatar, activity sub-text and its counter rules. Main modules: `parts.rs`, `host.rs` (`MembersHost`).

Depends on: `phoenix-backend`, `phoenix-i18n`, `phoenix-media`, `phoenix-model`, `phoenix-theme`, `phoenix-ui-kit`. Used by: `phoenix-app`, `phoenix-modals-ui`. Zone: Members. [README](../crates/phoenix-members-ui/README.md)
Depends on: `phoenix-backend`, `phoenix-host`, `phoenix-i18n`, `phoenix-media`, `phoenix-model`, `phoenix-shell-ui`, `phoenix-text`, `phoenix-theme`, `phoenix-ui-kit`. Used by: `phoenix-app`. Zone: Members. [README](../crates/phoenix-members-ui/README.md)

### `phoenix-nav-ui`

Navigation pieces: guild rail and channel list drag and drop, guild badges. Quick switcher query model (`switcher.rs`) and ranking (`switcher_rank.rs`, trait `SwitcherSource`). About 600 lines. Main modules: `rail_dnd.rs`, `channel_dnd.rs`, `guild_badge.rs`.
Navigation pieces: guild rail and channel list drag and drop, guild badges. Quick switcher query model (`switcher.rs`). About 600 lines. Main modules: `rail_dnd.rs`, `channel_dnd.rs`, `guild_badge.rs`, `sidebar_view.rs` (SidebarHost).

Depends on: `phoenix-backend`, `phoenix-model`, `phoenix-theme`. Used by: `phoenix-app`. Zone: Navigation. [README](../crates/phoenix-nav-ui/README.md)

### `phoenix-ui-kit`

Reusable GPUI primitives with no app dependency: avatars, controls, context menus, tooltips, modal frame, scrollbars, focus rings, hover helpers, popout motion, shadows, squircles, backdrop, code copy button, role dot, emoji labels, nameplates, message component controls (checkbox, radio, poll checks, pill button). About 6,400 lines. Main modules: `controls.rs`, `context_menu.rs`, `tooltip.rs`, `modal.rs`, `scrollbar.rs`, `avatar.rs`, `guild_icon.rs`, `focus_ring.rs`, `popout_motion.rs`, `a11y.rs`, `bidi.rs`, `unsaved.rs`, `backdrop.rs`, `code_copy.rs`, `role_dot.rs`, `emoji_text.rs`, `nameplate.rs`, `message_controls.rs`.

Depends on: `phoenix-base`, `phoenix-i18n`, `phoenix-media`, `phoenix-model`, `phoenix-text`, `phoenix-theme`. Used by: `phoenix-app`, `phoenix-chat-ui`, `phoenix-discord`, `phoenix-modals-ui`, `phoenix-pickers-ui`, `phoenix-profile-ui`, `phoenix-search-ui`, `phoenix-settings-ui`. Zone: Visual / components. [README](../crates/phoenix-ui-kit/README.md)

### `phoenix-voice-session`

A call as the app sees it: joins phoenix-voice to the backend, runs the audio/video pipelines and screen share, and stores voice preferences. About 2,600 lines. Main modules: `call.rs`, `stream.rs`, `hooks.rs`, `prefs.rs`.

Depends on: `phoenix-api`, `phoenix-backend`, `phoenix-base`, `phoenix-model`, `phoenix-voice`. Used by: `phoenix-app`, `phoenix-voice-ui`. Zone: Voice. [README](../crates/phoenix-voice-session/README.md)

### `phoenix-server-pages-ui`

Server settings pages (safety, automod, integrations, onboarding, tags, boost, analytics, templates), plus the full screen boost layer (`BoostHost`) and the guild template modal (`TemplateHost`), generic over `Host: ModalsHost`.

Depends on: `phoenix-api`, `phoenix-backend`, `phoenix-home-ui`, `phoenix-i18n`, `phoenix-media`, `phoenix-model`, `phoenix-modals-ui`, `phoenix-text`, `phoenix-theme`, `phoenix-ui-kit`, `phoenix-voice`. Used by: `phoenix-app`. Zone: Server pages. [README](../crates/phoenix-server-pages-ui/README.md)

### `phoenix-server-pages-ui`

Server settings pages (safety, automod, integrations, onboarding, tags, boost, analytics, templates), plus the full screen boost layer (`BoostHost`) and the guild template modal (`TemplateHost`), the Server Guide, Channels & Roles page and server tag popout (`GuideHost`), generic over `Host: ModalsHost`.

Depends on: `phoenix-api`, `phoenix-backend`, `phoenix-chat-ui`, `phoenix-home-ui`, `phoenix-i18n`, `phoenix-media`, `phoenix-model`, `phoenix-modals-ui`, `phoenix-nav-ui`, `phoenix-text`, `phoenix-theme`, `phoenix-ui-kit`, `phoenix-voice`. Used by: `phoenix-app`. Zone: Server pages. [README](../crates/phoenix-server-pages-ui/README.md)

### `phoenix-shell-ui`

Main window shell: title bar pieces, window chrome and resize handles, screen shake, and the main window layout (title, rail, sidebar, notice, user panels, pane) behind the `ShellHost: AppHost` trait, and the boot screen behind `BootHost`.

Depends on: `phoenix-host`, `phoenix-i18n`, `phoenix-media`, `phoenix-theme`, `phoenix-ui-kit`. Used by: `phoenix-app`, `phoenix-home-ui`. Zone: Integrator / shell. [README](../crates/phoenix-shell-ui/README.md)
Depends on: `phoenix-host`, `phoenix-i18n`, `phoenix-media`, `phoenix-theme`, `phoenix-ui-kit`. Used by: `phoenix-app`, `phoenix-settings-ui`. Zone: Integrator / shell. [README](../crates/phoenix-shell-ui/README.md)
Depends on: `phoenix-base`, `phoenix-host`, `phoenix-i18n`, `phoenix-media`, `phoenix-theme`, `phoenix-ui-kit`. Used by: `phoenix-app`. Zone: Integrator / shell. [README](../crates/phoenix-shell-ui/README.md)

### `phoenix-profile-ui`

Profile popouts, panels and editor pieces: bio, notes, games, cards, roles, sections, toolbar, voice card, profile backgrounds, effects, the profile editor and the account popout menus (`StatusHost`). About 6200 lines. Main modules: `card.rs`, `sections.rs`, `roles.rs`, `editor.rs`, `editor_view.rs`, `parts.rs`.

Depends on: `phoenix-backend`, `phoenix-base`, `phoenix-chat-ui`, `phoenix-host`, `phoenix-i18n`, `phoenix-media`, `phoenix-model`, `phoenix-server-pages-ui`, `phoenix-text`, `phoenix-theme`, `phoenix-ui-kit`. Used by: `phoenix-app`. Zone: Profile. [README](../crates/phoenix-profile-ui/README.md)

### `phoenix-search-ui`

Message search: query parsing, filters and the result list. About 1,300 lines. Main modules: `query.rs`, `filters.rs`.

Depends on: `phoenix-api`, `phoenix-host`, `phoenix-i18n`, `phoenix-model`, `phoenix-theme`, `phoenix-ui-kit`. Used by: `phoenix-app`. Zone: Search. [README](../crates/phoenix-search-ui/README.md)

### `phoenix-settings-ui`

User settings pages built on `AppHost`: devices, sessions, billing, boosts, subscriptions, games, platforms, profile activity, rewards, plus the settings state and shared widgets. About 2,200 lines. Main modules: `state.rs` (`SettingsState`, `Prefs`), `widgets.rs`, `dropdown.rs`, `editor.rs`, one file per page, including `billing_view.rs` (billing page) and `appearance.rs` (limited theme countdown, app icons).
User settings pages built on `AppHost`: devices, sessions, billing, boosts, subscriptions, games, platforms, profile activity, rewards, plus the settings state and shared widgets. About 2,200 lines. Main modules: `state.rs` (`SettingsState`, `Prefs`), `widgets.rs`, `dropdown.rs`, `editor.rs`, `voice_video.rs`, one file per page.
User settings pages built on `AppHost`: devices, sessions, billing, boosts, subscriptions, games, platforms, profile activity, rewards, plus the settings state and shared widgets. About 2,200 lines. Main modules: `state.rs` (`SettingsState`, `Prefs`), `widgets.rs`, `dropdown.rs`, `editor.rs`, one file per page, including `billing_view.rs` (billing page) and `appearance.rs` (client theme resolution, Nitro and limited themes, app icons).
User settings pages built on `AppHost`: devices, sessions, billing, boosts, subscriptions, games, platforms, profile activity, rewards, plus the settings state and shared widgets. About 2,200 lines. Main modules: `state.rs` (`SettingsState`, `Prefs`), `widgets.rs`, `dropdown.rs`, `editor.rs`, `voice_video.rs`, one file per page, including `billing_view.rs` (billing page) and `appearance.rs` (client theme resolution, Nitro and limited themes, app icons).

Depends on: `phoenix-backend`, `phoenix-host`, `phoenix-i18n`, `phoenix-model`, `phoenix-shell-ui`, `phoenix-theme`, `phoenix-ui-kit`, `phoenix-voice`, `phoenix-voice-session`. Used by: `phoenix-app`, `phoenix-discord`, `phoenix-mock`, `phoenix-modals-ui`. Zone: Settings. [README](../crates/phoenix-settings-ui/README.md)

### `phoenix-voice-ui`

Voice and call UI components: call view layout, call toasts, activities, Go Live and its source picker modal, voice effects and voice panel pieces. Main modules: `call.rs`, `layout.rs`, `call_toasts.rs`, `activity.rs`, `go_live.rs`, `go_live_modal.rs`, `effects.rs`, `panel.rs`, `panel_view.rs`.

Depends on: `phoenix-backend`, `phoenix-base`, `phoenix-host`, `phoenix-i18n`, `phoenix-model`, `phoenix-search-ui`, `phoenix-theme`, `phoenix-ui-kit`, `phoenix-voice`, `phoenix-voice-session`. Used by: `phoenix-app`, `phoenix-chat-ui`. Zone: Voice UI. [README](../crates/phoenix-voice-ui/README.md)
Voice and call UI components: call view layout, call toasts, activities, Go Live, voice effects and voice panel pieces. Main modules: `call.rs`, `layout.rs`, `call_toasts.rs`, `activity.rs`, `go_live.rs`, `effects.rs`, `panel.rs`, `panel_view.rs`, `panel_host.rs`, `panel_ui.rs`.

Depends on: `phoenix-backend`, `phoenix-base`, `phoenix-host`, `phoenix-i18n`, `phoenix-model`, `phoenix-search-ui`, `phoenix-settings-ui`, `phoenix-text`, `phoenix-theme`, `phoenix-ui-kit`, `phoenix-voice`, `phoenix-voice-session`. Used by: `phoenix-app`, `phoenix-chat-ui`. Zone: Voice UI. Voice panel widgets sit behind `VoicePanelHost`. [README](../crates/phoenix-voice-ui/README.md)
Depends on: `phoenix-api`, `phoenix-backend`, `phoenix-base`, `phoenix-host`, `phoenix-i18n`, `phoenix-media`, `phoenix-model`, `phoenix-search-ui`, `phoenix-theme`, `phoenix-ui-kit`, `phoenix-voice`. Used by: `phoenix-app`, `phoenix-chat-ui`. Zone: Voice UI. [README](../crates/phoenix-voice-ui/README.md)

### `phoenix-chat-ui`

Chat view components: message rows, reactions and burst reactions, replies, forwards, spoilers, files and upload previews, video player, voice messages with recording, upload and the unsent modal (`VoiceMsgHost`), emoji and sticker popouts (`PopoutHost`), composer pieces, skeletons and the chat state. About 10,400 lines. Main modules: `row.rs`, `reactions.rs`, `burst.rs`, `reply.rs`, `forward.rs`, `files.rs`, `upload_preview.rs`, `video_player.rs`, `voice_message.rs`, `composer.rs`, `toolbar.rs`, `selection.rs`, `state.rs`, `plaintext.rs`, `invite_kit.rs`, `thread_panel.rs`, `drop_zone.rs`, `menu_targets.rs`.
Chat view components: message rows, reactions and burst reactions, replies, forwards, spoilers, files and upload previews, video player, voice messages with recording, upload and the unsent modal (`VoiceMsgHost`), emoji and sticker popouts (`PopoutHost`), composer pieces, skeletons and the chat state. About 10,400 lines. Main modules: `embed.rs` (attachments and embeds behind the `ChatHost` trait in `host.rs`), `row.rs`, `reactions.rs`, `burst.rs`, `reply.rs`, `forward.rs`, `files.rs`, `upload_preview.rs`, `video_player.rs`, `voice_message.rs`, `composer.rs`, `toolbar.rs`, `selection.rs`, `state.rs`.
Chat view components: message rows, reactions and burst reactions, replies, forwards, spoilers, files and upload previews, video player, voice messages with recording, upload and the unsent modal (`VoiceMsgHost`), emoji and sticker popouts (`PopoutHost`), composer pieces, skeletons and the chat state. About 10,400 lines. Main modules: `row.rs`, `reactions.rs`, `burst.rs`, `reply.rs`, `forward.rs`, `files.rs`, `upload_preview.rs`, `video_player.rs`, `voice_message.rs`, `composer.rs`, `toolbar.rs`, `selection.rs`, `state.rs`, `plaintext.rs`, `invite_kit.rs`, `invite_embed.rs` (`InviteHost`), `poll_view.rs` (polls behind `ComponentsHost`).

Depends on: `phoenix-api`, `phoenix-backend`, `phoenix-base`, `phoenix-home-ui`, `phoenix-host`, `phoenix-i18n`, `phoenix-media`, `phoenix-model`, `phoenix-pickers-ui`, `phoenix-text`, `phoenix-theme`, `phoenix-ui-kit`, `phoenix-voice`, `phoenix-voice-ui`. Used by: `phoenix-app`, `phoenix-mock`. Zone: Chat. [README](../crates/phoenix-chat-ui/README.md)

### `phoenix-discord`

The real Discord implementation of `Backend`: drives phoenix-api and phoenix-voice, keeps the message store and caches, converts gateway events into `AppEvent`s and executes UI actions and commands. About 10,700 lines. Main modules: `lib.rs` (`DiscordBackend`, `impl Backend`), `convert/`, `message_store.rs`, `msg_cache.rs`, `store.rs`, `subscriptions.rs`, `actions_exec.rs`, `commands_exec.rs`, `presence_parse.rs`, `inbox.rs`, `pins.rs`, `profile_*.rs`, `snapshot.rs`.

Depends on: `phoenix-api`, `phoenix-backend`, `phoenix-base`, `phoenix-home-ui`, `phoenix-i18n`, `phoenix-inbox-ui`, `phoenix-media`, `phoenix-model`, `phoenix-settings-ui`, `phoenix-theme`, `phoenix-ui-kit`, `phoenix-voice`. Used by: `phoenix-app`, `phoenix-mock`. Zone: Backend. [README](../crates/phoenix-discord/README.md)

### `phoenix-modals-ui`

Modals and the server settings sections: channel settings and permissions, create channel, member, nickname, privacy, webhooks, gift Nitro, stream feedback, create event, the report flow, server notification settings, poll creation, and the shared settings form/layout. About 17,700 lines. Main modules: `server_settings/`, `channel_settings.rs`, `channel_perms*.rs`, `create_channel.rs`, `create_event.rs`, `report.rs`, `guild_notify.rs`, `poll_create.rs`, `settings_form.rs`, `settings_layout.rs`, `save_batch.rs`, `webhooks.rs`, `host.rs`.
Modals and the server settings sections: channel settings and permissions, create channel, member, nickname, privacy, webhooks, gift Nitro, stream feedback, create event, the report flow, group DM and folder modals, account edit flows, the app install modal, and the shared settings form/layout. About 16,800 lines. Main modules: `server_settings/`, `channel_settings.rs`, `channel_perms*.rs`, `create_channel.rs`, `create_event.rs`, `report.rs`, `gdm.rs`, `account_edit.rs`, `app_install.rs`, `settings_form.rs`, `settings_layout.rs`, `save_batch.rs`, `webhooks.rs`, `host.rs`.

Depends on: `phoenix-api`, `phoenix-backend`, `phoenix-base`, `phoenix-host`, `phoenix-i18n`, `phoenix-media`, `phoenix-members-ui`, `phoenix-model`, `phoenix-settings-ui`, `phoenix-text`, `phoenix-theme`, `phoenix-ui-kit`. Used by: `phoenix-app`, `phoenix-home-ui`, `phoenix-pickers-ui`. Zone: Modals. [README](../crates/phoenix-modals-ui/README.md)

### `phoenix-mock`

Offline demo backend and demo data (the "Phoenix Démo" account): a `Backend` that answers from local fixtures, used for screenshots, tests and the shared MCP instance. About 2,800 lines. Main modules: `server_mock.rs`, `actions_mock.rs`, `admin_mock.rs`, `demo_media.rs`, `showcase.rs`, `stage.rs`.

Depends on: `phoenix-api`, `phoenix-backend`, `phoenix-chat-ui`, `phoenix-discord`, `phoenix-i18n`, `phoenix-inbox-ui`, `phoenix-media`, `phoenix-model`, `phoenix-settings-ui`, `phoenix-voice`. Used by: `phoenix-app`. Zone: Demo / QA. [README](../crates/phoenix-mock/README.md)

### `phoenix-pickers-ui`

Emoji, GIF, sticker and soundboard pickers: grid, items, GIF search, picker preferences and the soundboard popout behind `PickersHost`. About 2,800 lines. Main modules: `grid.rs`, `item.rs`, `gif.rs`, `parts.rs`, `prefs.rs`, `state.rs`, `sound.rs`, `soundboard_view.rs`, `host.rs`.

Depends on: `phoenix-backend`, `phoenix-base`, `phoenix-host`, `phoenix-i18n`, `phoenix-media`, `phoenix-modals-ui`, `phoenix-model`, `phoenix-text`, `phoenix-theme`, `phoenix-ui-kit`. Used by: `phoenix-app`, `phoenix-chat-ui`. Zone: Pickers. [README](../crates/phoenix-pickers-ui/README.md)
Depends on: `phoenix-api`, `phoenix-backend`, `phoenix-base`, `phoenix-host`, `phoenix-i18n`, `phoenix-media`, `phoenix-modals-ui`, `phoenix-model`, `phoenix-text`, `phoenix-theme`, `phoenix-ui-kit`. Used by: `phoenix-app`. Zone: Pickers. [README](../crates/phoenix-pickers-ui/README.md)

### `phoenix-desktop`

Desktop platform glue behind the `DesktopHost` trait: notification rules and toasts, sounds and voice cues, text to speech, the shortcut table and help card, deep links, autostart, window activation, the tray and the updater. Main modules: `host.rs`, `notify/`, `sounds/`, `tts.rs`, `shortcuts.rs`, `deeplink/`, `tray.rs`, `updater.rs`, `local_update.rs`, `autostart.rs`, `activation.rs`, `sound_assets.rs`.

Depends on: `phoenix-api`, `phoenix-backend`, `phoenix-base`, `phoenix-i18n`, `phoenix-model`, `phoenix-text`, `phoenix-theme`, `phoenix-voice`, `phoenix-voice-session`. Used by: `phoenix-app`. Host trait: `DesktopHost`. Zone: Desktop. [README](../crates/phoenix-desktop/README.md)

### `phoenix-spell`

Composer spell checking: Hunspell dictionary discovery, the shared engine with its cache and suggestions, learned words, and the ranges of a draft that get checked. About 770 lines. Main modules: `lib.rs`, `dicts.rs`, `words.rs`.

Depends on: `phoenix-base`, `phoenix-chat-ui`, `phoenix-i18n`, `phoenix-text`. Used by: `phoenix-app`. Zone: Desktop. [README](../crates/phoenix-spell/README.md)
### `phoenix-moderation-ui`

Moderation views: join flow models and screens (generic over `JoinHost`), member applications, NSFW gate and verification banners, and the whole mod view side panel (generic over `ModViewHost`). Main modules: `join.rs`, `flow.rs`, `application.rs`, `gates.rs`, `mod_view.rs`, `view.rs`.

Depends on: `phoenix-backend`, `phoenix-base`, `phoenix-i18n`, `phoenix-media`, `phoenix-modals-ui`, `phoenix-model`, `phoenix-search-ui`, `phoenix-settings-ui`, `phoenix-theme`, `phoenix-ui-kit`. Used by: `phoenix-app`. Zone: Moderation. [README](../crates/phoenix-moderation-ui/README.md)

### `phoenix-app`

The desktop application and the only binary: `PhoenixApp`, the window, `AppHost` implementation, event handling and render root, plus every UI module not yet moved to a feature crate (see docs/MODULARIZATION.md). About 145,600 lines. Main modules: `app.rs` (`PhoenixApp`, `handle_event`), `app/render.rs`, `host.rs` (`impl AppHost`), `ui/` (remaining views), `actions/`, `commands/`, `automation/` (MCP server), `voice/`, `notifications/`, `tray/`, `deeplink/`, `updater.rs`, `examples/`, `tools/`.

Depends on: `phoenix-api`, `phoenix-backend`, `phoenix-base`, `phoenix-chat-ui`, `phoenix-discord`, `phoenix-home-ui`, `phoenix-host`, `phoenix-i18n`, `phoenix-inbox-ui`, `phoenix-login-ui`, `phoenix-media`, `phoenix-members-ui`, `phoenix-mock`, `phoenix-modals-ui`, `phoenix-model`, `phoenix-nav-ui`, `phoenix-pickers-ui`, `phoenix-profile-ui`, `phoenix-search-ui`, `phoenix-settings-ui`, `phoenix-text`, `phoenix-theme`, `phoenix-ui-kit`, `phoenix-voice`, `phoenix-voice-session`, `phoenix-voice-ui`. Used by: nothing (top of the graph). Zone: Integrator / shell. [README](../crates/phoenix-app/README.md)

## Component pattern

UI code is split into components with props in and events out. Stateless pieces are `RenderOnce` structs, stateful ones are `Entity<T>` with an event enum, and only the root of a feature is a function generic over `H: AppHost`. No component names `PhoenixApp`. Primitives go to `phoenix-ui-kit`, feature components to their feature crate. Rules and a template are in [COMPONENTS.md](COMPONENTS.md).

## AppHost

`phoenix-host` defines `trait AppHost`, the narrow interface a UI crate gets instead of `PhoenixApp`. phoenix-app implements it in `crates/phoenix-app/src/host.rs`, the only file that maps the trait onto `PhoenixApp` fields. Its methods fall into a few groups:

- store reads: `me`, `user`, `guilds`, `guild`, `channel`, `presence_of`, `selected_guild`, `selected_channel`, `profile`;
- chat reads: `chat()` (associated type `Chat`), `member_user`, `member_nick`, `author_role_style`, `synced()`, `local_prefs()`;
- navigation and feedback: `navigate(Nav, cx)`, `toast`, `action_toast`, `open_modal` / `close_modal`, `open_settings`;
- message, channel and user actions: `start_edit`, `delete_message`, `open_forward`, `move_channel`, `toggle_ignore`, `report_user` and so on, each a thin wrapper over an existing `PhoenixApp` method;
- writes: `save_settings(SettingsPatch)`, `parity_toast_request`;
- backend access: `backend()` returns the `Arc<dyn Backend>`.

The trait only grows, one method per need, and has no escape hatch to `&mut PhoenixApp`. The full table is in [MODULARIZATION.md, section 6](MODULARIZATION.md#6-apphost-contract-step-6).

### Slices

`PhoenixApp` keeps its state in slices, one field per slice. The slice types live in `phoenix_backend::state` (or in the owning UI crate), so UI crates can use them without depending on phoenix-app:

| Field | Type | Holds | Reached through |
|---|---|---|---|
| `composing` | `ComposeState` | reply target, edit, typing | `compose()` / `compose_mut()` |
| `side` | `SideState` | collapsed categories, favorites view | `side()` / `side_mut()` |
| `lists` | `ListsSlice` | list rows and scroll states | phoenix-app only for now |
| `nav` | `NavState` (`ui::home::data`, moving to `phoenix_home_ui::state`) | current page and history | `navigate` |
| `sel` | `Selection` | guild, channel, last channel per guild | `selected_guild()` / `selected_channel()` |
| `vc` | `VoiceSlice` | voice channel and call UI state | `voice_channel()`, `voice()` |
| `login` | `auth::LoginForm` | login form inputs | phoenix-app only |
| `settings`, `prefs` | `SettingsState`, `Prefs` (`ui::settings`, moving to `phoenix_settings_ui::state`) | open settings page and its drafts | `settings()`, `prefs()` |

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
