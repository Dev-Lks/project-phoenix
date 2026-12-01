# Refactor plan: phoenix-app into feature crates

Deadline: **2026-12-08**. Written 2026-12-01 from `origin/main` b7876f28d.
Method and freezes: docs/MODULARIZATION.md (steps 0 to 6, AppHost contract §6). Component
shape for UI crates: docs/COMPONENTS.md.

**Rule: 1:1 parity work resumes after the refactor; see docs/TODO_1TO1.md and the parity
backlog.** Gaps found during the refactor are written down there, not fixed in the move
branches. A move branch never changes behaviour.

## 1. Target crate graph

Arrows point to dependencies. No crate below `phoenix-app` names `PhoenixApp`.

```
phoenix-base ─┬─ phoenix-i18n ─┐
              ├─ phoenix-theme ┼─ phoenix-text ── phoenix-media
              └─ phoenix-model ┘          │
phoenix-api ── phoenix-backend (trait Backend + data types) ──┐
phoenix-voice ────────────────────────────────────────────────┤
                         phoenix-host (trait AppHost, Nav) ───┤
                         phoenix-ui-kit (primitives) ─────────┤
   ┌──────────────┬──────────────┬─────────────┬──────────────┼──────────────┐
phoenix-chat-ui  phoenix-settings-ui  phoenix-voice-ui  phoenix-modals-ui  phoenix-shell-ui
   └──────────────┴──────────────┴─────────────┴──────────────┴──────────────┘
                                       │
phoenix-discord (discord_backend, mock*) ── phoenix-actions (actions, commands)
                                       │
                 phoenix-app (PhoenixApp, host.rs, app.rs, tray, shortcuts, notifications, main)
```

| Crate | Content | Status |
|---|---|---|
| phoenix-base | paths, perf, memory, idle, logging, prefs, discord_cache, APP_ID | done |
| phoenix-i18n | i18n, `t!`, date formatting | done |
| phoenix-theme | theme, generated.rs, icons, assets | done |
| phoenix-model | model, grouping, member_index, thread_recent, guild_live, saved_accounts | done |
| phoenix-text | markdown, richtext, search_highlight, fonts, emoji parsing | done |
| phoenix-media | media (minus emoji), later sounds | done (sounds pending) |
| phoenix-backend | `Backend` trait, all data types it uses (`types/*`), voice flags | trait moved, types in progress |
| phoenix-host | `AppHost` trait, `Nav` | contract merged, grows per need |
| phoenix-ui-kit | controls, avatar, tooltip, popover, context menu, modal frame, hover icon, burst, states, unsaved bar | started |
| phoenix-chat-ui | `ui/chat/*`, `ui/chat.rs`, forum, threads, inbox, search, pins, composer | started |
| phoenix-settings-ui | `ui/settings/*` | not started (blocked on ui-kit) |
| phoenix-voice-ui | `call_view`, `voice_panel`, `stage`, `call_layout`, `call_activity`, `voice_effects` | started |
| phoenix-modals-ui | `ui/modals/*`, `ui/server_pages/*` (server/channel settings) | started |
| phoenix-shell-ui | home, profile, sidebar, server_bar, nav_menus, pickers, login | not started |
| phoenix-discord | `discord_backend/*`, `mock*`, demo media | not started |
| phoenix-actions | `actions/*`, `commands/*` (UI-free request/reply layer) | not started |
| phoenix-app | `PhoenixApp`, `host.rs`, `app.rs`, tray, shortcuts, notifications, sounds glue, automation, bin | shrinking |

Target size of phoenix-app at the deadline: under 25k lines.

## 2. Lines per crate (origin/main b7876f28d, `git ls-tree` + `wc -l` over `*.rs`)

| Crate | Lines |
|---|---|
| phoenix-app | 209 774 |
| phoenix-theme | 28 534 |
| phoenix-api | 19 640 |
| phoenix-voice | 14 442 |
| phoenix-text | 8 978 |
| phoenix-backend | 3 713 |
| phoenix-media | 2 911 |
| phoenix-chat-ui | 2 318 |
| phoenix-ui-kit | 2 294 |
| phoenix-i18n | 1 363 |
| phoenix-model | 1 190 |
| phoenix-base | 1 111 |
| phoenix-modals-ui | 879 |
| phoenix-voice-ui | 446 |
| phoenix-host | 41 |

Still inside phoenix-app (same measure): `ui/chat` 28 879 + `ui/chat.rs` 3 246, `ui/modals`
27 023, `ui/settings` 14 573, `ui/server_pages` 11 803, `discord_backend` 9 388, `ui/profile`
5 661, `ui/home` 4 149, `ui/pickers` 3 806, `voice` 3 416, `ui/search` 3 206, `ui/inbox` 3 135,
`ui/call_view` 2 917, `commands` 2 492, `ui/sidebar` 2 248, `mock` 2 247, `actions` 2 227,
`app.rs` 2 202, `notifications` 2 198, `ui/server_bar` 1 828, `ui/voice_panel` 1 779,
`ui/login` 1 775, `shortcuts` 1 662, `ui/components` 1 559, `sounds` 976, `ui/stage` 984,
`ui/nav_menus` 967, `automation` 855, `tray` 770.

## 3. Areas and file ownership

One area per agent. An agent only edits files of its area, plus the one-line `pub use`/`mod`
changes in `crates/phoenix-app/src/lib.rs`, `ui/mod.rs`, `Cargo.toml` and `Cargo.lock` during
an announced short freeze (COORDINATOR_PLAYBOOK.md). Shared crates (`phoenix-backend`,
`phoenix-host`, `phoenix-ui-kit`) are append-only for other areas: add an item, never rename one.

| Area | Owns |
|---|---|
| backend | `crates/phoenix-backend`, `backend.rs`, `discord_backend/*`, `mock*`, `demo_media`, future `phoenix-discord`; types listed in `~/.local/share/phoenix-queue/backend-extraction-inventory.md` |
| ui-kit + settings | `crates/phoenix-ui-kit`, `ui/components/*`, `ui/controls`, `ui/modal.rs`, `ui/tooltip*`, `ui/popover*`, `ui/context_menu*`, `ui/unsaved.rs`, `ui/states.rs`, `ui/settings/*`, future `phoenix-settings-ui` |
| chat-ui | `crates/phoenix-chat-ui`, `ui/chat/*`, `ui/chat.rs`, `ui/forum*`, `ui/threads*`, `ui/inbox/*`, `ui/search/*` |
| voice-ui | `crates/phoenix-voice-ui`, `ui/call_view/*`, `ui/voice_panel/*`, `ui/stage/*`, `ui/call_layout.rs`, `ui/call_activity.rs`, `ui/voice_effects.rs`, `voice/*` (UI side) |
| modals-ui | `crates/phoenix-modals-ui`, `ui/modals/*`, `ui/server_pages/*` |
| home/profile/nav/pickers/login ui | future `phoenix-shell-ui`, `ui/home/*`, `ui/profile*`, `ui/sidebar*`, `ui/server_bar*`, `ui/nav_menus*`, `ui/pickers/*`, `ui/login*` |
| actions/commands split | `actions/*`, `commands/*`, future `phoenix-actions`; the 37 `impl PhoenixApp` blocks that live outside `ui/` |
| dev loop | integrator per crate (`phoenix-integrate`), `scripts/`, `docs/BUILD.md`, `docs/MODULARIZATION.md` results table, examples list in int-bin |

The coordinator owns `app.rs`, `lib.rs`, `host.rs` and the playbook freezes.

## 4. Steps, order and dependencies

| Step | Content | Depends on | Status |
|---|---|---|---|
| 0–4c | base, i18n, theme, model, text, media | — | done (30/11) |
| 6.0 AppHost | `phoenix-host` crate, trait + `host.rs` | 4c | done |
| B1 | backend data types → `phoenix-backend::types` | 6.0 | done 234a7ddb7 |
| B3 | `Backend` trait → `phoenix-backend` | B1 | done f7643891f |
| B2a | voice flags registry | B3 | done 531956c31 |
| B2b | Keybind, LocalPrefs | B3 | done 4012143e3 |
| V2 | voice UI state and stream types → backend types | B3 | done ab028dc16 |
| K1 | settings controls → ui-kit | 6.0 | done 836b23fff |
| V3 | avatar elements → ui-kit | K1 | done dff3232ce |
| C1 | chat leaf modules → chat-ui | K1 | done 630224b13 |
| C2 | attach, safety notice, selection, automod, video player, forward, app launcher | C1 | done 82159c155 |
| M1 | modals-ui tables (countries, perms, role links) | 6.0 | done 2c6db1a0c |
| V1 | voice-ui: call layout, activity, effects | V3 | done fd4919b7f |
| B4 | remaining backend types (actions, auth, commands, notifications, presence) | B3 | in progress |
| B5 | `discord_backend` + `mock` → `phoenix-discord` | B4 | todo |
| K2 | tooltip, popover, context menu, modal frame, unsaved bar, states → ui-kit | K1 | todo |
| S1 | settings pages → `phoenix-settings-ui` over `AppHost` | K2, B4 | todo |
| C3 | message list, composer, embeds, reactions, polls → chat-ui components | K2, B4 | todo |
| C4 | forum, threads, inbox, search → chat-ui | C3 | todo |
| V4 | call view, voice panel, stage → voice-ui | K2, V1 | todo |
| M2 | modal bodies → modals-ui | K2 | todo |
| M3 | server and channel settings pages → modals-ui | M2, S1 | todo |
| H1 | home, profile, sidebar, server bar, nav menus, pickers, login → shell-ui | K2 | todo |
| A1 | actions/commands request/reply types → `phoenix-actions` | B4 | todo |
| A2 | `impl PhoenixApp` blocks outside `ui/` become AppHost methods or actions | A1 | todo |
| D1 | integrator builds and tests only changed crates and their dependents | — | in progress |
| D2 | per-crate examples so a UI edit can be rendered without building phoenix-app | S1/C3 | todo |
| F | phoenix-app under 25k lines, docs updated, results table filled | all | todo |

Parallel tracks once K2 is merged: S1, C3, V4, M2, H1 and A1 run at the same time, one agent
each. B5 and D1 never wait on UI work.

## 5. Remaining work

- [ ] B4 remaining backend types (inventory: actions, auth, commands, notifications, presence)
- [ ] B5 `phoenix-discord` crate (discord_backend 9.4k, mock 2.2k)
- [ ] K2 ui-kit primitives (tooltip, popover, context menu, modal frame, unsaved bar, states)
- [ ] S1 `phoenix-settings-ui` (14.6k)
- [ ] C3 chat core into chat-ui (messages, composer, embeds, reactions, polls)
- [ ] C4 forum, threads, inbox, search into chat-ui
- [ ] V4 call view, voice panel, stage into voice-ui
- [ ] M2 modal bodies into modals-ui (27k)
- [ ] M3 server and channel settings pages into modals-ui (11.8k)
- [ ] H1 `phoenix-shell-ui` (home, profile, sidebar, server bar, nav menus, pickers, login)
- [ ] A1 `phoenix-actions` crate
- [ ] A2 `impl PhoenixApp` blocks outside `ui/` moved behind AppHost
- [ ] D1 per-crate integrator
- [ ] D2 per-crate examples
- [ ] F final: phoenix-app < 25k lines, MODULARIZATION.md results, requeue parked branches (wt/captcha-webview, wt/selrender)

## 6. Day by day

| Day | Goal |
|---|---|
| Tue 12/01 | B4 merged, K2 started, D1 merged. Plan and dashboard tasks in place |
| Wed 12/02 | K2 merged. S1, C3, V4, M2, H1, A1 start in parallel |
| Thu 12/03 | First half of each track merged (settings pages, message list, call view, half of modals, home + sidebar, actions types). B5 merged |
| Fri 12/04 | C4, M3 start. Second half of S1, V4, H1. A2 starts |
| Sat 12/05 | All tracks merged except C4, M3, A2. D2 started |
| Sun 12/06 | C4, M3, A2 merged. phoenix-app measured |
| Mon 12/07 | Cleanup: leftover `pub use` shims, dead reexports, F checklist, timings in MODULARIZATION.md |
| Tue 12/08 | Deadline. Freeze lifted, parked branches requeued, 1:1 parity work resumes from docs/TODO_1TO1.md |

## 7. Unit tests left in phoenix-app (12/01)

Tests that only exercise code already in another crate move next to that code (batches on `wt/test-move`, see the playbook). The tests below still test pure logic that lives in phoenix-app: they move with that logic, in the same step, so they build only when their crate changes.

| Logic still in phoenix-app | Tests | Goes with |
|---|---|---|
| `notifications.rs` rules (levels, mutes, overrides, collapse payload) | 19 | B (notify reducer in phoenix-backend) |
| `ui/server_bar.rs` DM stack order, badges, folder preview | 26 | H1 |
| `ui/home/friends.rs` activity cards, affinity order | 20 | H1 (phoenix-home-ui) |
| `ui/shop_page.rs` storefront feed, tabs, prices, countdown | 18 | H1 / shop |
| `ui/channel_unread_bar.rs` unread pills walk | 15 | H1 (phoenix-nav-ui) |
| `ui/modals/server_settings/{access,roles,people,mod}.rs` | 50 | M3 (phoenix-modals-ui) |
| `voice/call.rs` call manager state machine | 23 | V (phoenix-voice-ui / backend voice) |
| `commands/state.rs` gateway reducers (voice states, polls, unread bar) | 8 | B (phoenix-backend reducers) |
| `ui/join_flow.rs` lurking and NSFW acceptance state | 1 | M2 |
| `ui/discovery.rs` parsers, request paths, layout widths | 12 | H1 |
| `presence.rs` badge catalog, activities, list rows | 7 | phoenix-profile-ui / backend presence |
| `ui/quests_page.rs`, `ui/quest_bar.rs` quest parse and bar state | 13 | H1 |
| `ui/pip.rs`, `ui/call_view.rs`, `ui/voice_panel.rs`, `ui/voice_row.rs`, `ui/stage.rs` | 47 | V4 |
| `ui/forum.rs`, `ui/inbox.rs`, `ui/search.rs`, `ui/chat/automod.rs`, `ui/chat/invite_embed.rs`, `ui/chat/pending.rs` | 41 | C3 / C4 |
| `ui/profile*.rs`, `ui/dm_profile_panel.rs`, `ui/role_gradient.rs` (style_for_roles) | 31 | phoenix-profile-ui |
| `ui/a11y.rs` label builders, `ui/settings/nested.rs`, `ui/settings/profile_editor.rs` | 19 | ui-kit / S1 |
| `keybinds.rs`, `actions/pins.rs`, `ui/game_mention.rs`, `ui/settings/authorized_apps.rs` (app-side state helpers) | 9 | A1 |
| `actions/guard.rs` exec tests (`request_with` through `phoenix-discord`) | 4 | phoenix-discord (needs tokio `net`/`io-util` dev-deps) |

Moved in batch 3: `ui/chat/system.rs` (15) to phoenix-chat-ui, and `ui/join_flow.rs` (9), `ui/mod_view.rs` (4) and `ui/member_application.rs` (2) to phoenix-moderation-ui. `ui/mod_view.rs` keeps 2 tests on `mod_chips` and `search_request`.

Tests that read the app tree (`fonts.rs`, `actions/guard.rs` examples scan, `ui/*_tests.rs`, `include_str!` checks) stay in phoenix-app.
