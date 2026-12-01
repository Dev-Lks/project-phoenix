# Refactor plan: phoenix-app into feature crates

Deadline: **2026-12-08**. State measured on 2026-12-01 evening (`.rs` lines under `src/`).
Crate roles and the host trait pattern: [ARCHITECTURE.md](ARCHITECTURE.md). Component shape: [COMPONENTS.md](COMPONENTS.md).

1:1 parity work resumes after the refactor (see [TODO_1TO1.md](TODO_1TO1.md)). Gaps found while moving code are written down there, not fixed in the move branches. A move never changes a pixel or a behaviour.

## Where we are

| | Lines |
|---|---|
| phoenix-app on 2026-11-30 (one crate) | 246,590 |
| phoenix-app now | 71,104 |
| Target at the deadline | about 25,000 |

34 crates are in the workspace. Done and closed:

- Foundations: phoenix-base, phoenix-i18n, phoenix-theme, phoenix-model, phoenix-text, phoenix-media.
- Contracts: the `Backend` trait and its data types in phoenix-backend, `AppHost` and `Nav` in phoenix-host.
- Backends: phoenix-discord (the real backend, out of phoenix-app) and phoenix-mock (demo data).
- Shared pieces: phoenix-ui-kit primitives, phoenix-shell-ui (window shell, boot screen), phoenix-desktop (notifications, sounds, tray, updater, deep links), phoenix-voice-session, phoenix-spell.
- Feature crates, each with its own host traits: chat, forum, home, inbox, login, members, modals, moderation, nav, pickers, profile, search, server pages, settings, shop, voice.

## What is left in phoenix-app

| Module | Lines | Goes to |
|---|---|---|
| `ui/chat/`, `ui/chat.rs` | 13,494 | phoenix-chat-ui (message list, composer glue, panels) |
| `ui/settings/` | 6,978 | phoenix-settings-ui |
| `ui/modals/` | 5,635 | phoenix-modals-ui |
| `ui/inbox.rs` | 2,452 | phoenix-inbox-ui |
| `ui/pickers/` | 1,446 | phoenix-pickers-ui |
| `ui/search.rs` | 1,360 | phoenix-search-ui |
| `ui/extra_menus.rs`, `ui/nav_menus.rs` | 2,172 | a menus crate or phoenix-nav-ui |
| `ui/call_view.rs` | 1,192 | phoenix-voice-ui |
| `ui/profile.rs`, `ui/dm_profile_panel.rs`, `ui/status_picker.rs` | 2,649 | phoenix-profile-ui |
| `ui/discovery.rs`, `ui/home/` | 1,705 | phoenix-home-ui |
| `ui/components.rs` | 924 | phoenix-chat-ui |
| `ui/channel_unread_bar.rs`, `ui/sidebar.rs`, `ui/favorites.rs` | 2,081 | phoenix-nav-ui |
| `ui/forum.rs` | 650 | phoenix-forum-ui |
| `ui/community.rs`, `ui/guide.rs`, `ui/tag_popout.rs` | 1,719 | phoenix-server-pages-ui |
| other `ui/` files | about 13,200 | their zone crate |
| app core: `app.rs`, `app/`, `host.rs`, `actions/`, `commands/`, `automation/`, `auth/`, `shortcuts/`, `voice/` and smaller files | about 13,400 | stays, minus `actions/` and `commands/` types |

What stays for good: `PhoenixApp`, the `AppHost` impl and the zone trait impls, event handling, the render root, the MCP automation server and the binary entry point.

## Next steps

- [ ] Move the remaining `ui/` files above, one zone per branch, behind a zone trait.
- [ ] `actions/` and `commands/` request and reply types out of phoenix-app.
- [ ] Move the unit tests left in phoenix-app with their code (320 `#[test]` today; tests that read the app tree stay).
- [ ] Per-crate examples, so a UI edit can be rendered without building phoenix-app.
- [ ] Remove the `pub use` shims left by the moves once no call site needs them.
- [ ] Final check: phoenix-app near 25k lines, every crate documented (`scripts/docs/check_crate_docs.sh`), DEV_LOOP numbers measured again.

## Rules for a move branch

- One zone per branch, files of that zone only. Shared crates (phoenix-backend, phoenix-host, phoenix-ui-kit) are append-only for other zones.
- New host methods go in the zone trait, never at the end of `AppHost`.
- Tests move with the code they test.
- Update the crate README and its entry in ARCHITECTURE.md in the same branch.
