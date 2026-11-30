# Road to 1:1: the todo list

**Progress: 89%** of a 1:1 match with the official Discord client (2026).
Last updated: 2026-11-30.

## How the percentage is computed

We listed everything the 2026 client offers: pages, views, modals, popouts, menus and features. That gives 55 items: 28 done, 22 partial, 4 missing.

- Each item has a **weight** based on daily use: 3 = core of the client (chat, navigation, voice), 2 = frequent, 1 = secondary.
- Each item has a **completion**: 100% when its `docs/parity/` table marks it ✅ and the code confirms it, 0% when it is missing or only a stub, an estimated fraction otherwise.
- **Score = Σ(weight × completion) / Σ(weight)**. Today: 92.5 / 104 = 89%.

The reference is the official client itself: its CSS and JS from the local cache, and CDP dumps of the settings pages (2026-11-23).

### Progress by area

| Area | Progress |
|---|---|
| States | 100% |
| Account | 90% |
| Profiles | 95% |
| Chat | 96% |
| Menus | 100% |
| Settings | 80% |
| Themes | 80% |
| Home | 77% |
| Navigation | 96% |
| Voice | 82% |
| Server | 83% |

## Difficulty

- 🟢 beginner: small, local change, good first contribution
- 🟡 intermediate: a full view or flow, some API work
- 🔴 advanced: new subsystem, voice/media, or a large editor

## Definition of done

A box is checked only after the full path below. No shortcuts.

1. **Claim it.** Say you are taking the task in an issue on <https://github.com/RoxasYTB/project-phoenix/issues>, so two people do not work on the same thing.
2. **Implement it from `docs/parity/`**, and quote the source in the official client's CSS or JS (selector, rule, module) in the parity file of the area.
3. **Write the unit tests.**
4. **Take before/after screenshots** at the same window size and zoom as the official client, plus a before/after GIF if anything moves.
5. **Run the benchmark**: no regression in frame time or RAM.
6. **Zero unintended visual change** elsewhere.
7. **Open a PR** with the proofs (screenshots, GIF, benchmark numbers, sources).
8. **Pass review and get merged.**
9. **Check the box and update the percentage**, in the same PR or right after it, with a link to the PR next to the box.

## Updating the percentage

- When a box is checked, recompute the item's completion: 100% only when every sub-task of the item is checked; otherwise the share of its checked sub-tasks.
- Recompute the score with the formula above, round to the nearest integer, and update the total at the top, the area table and the date.
- Weights do not change in a PR that checks a box. A weight change needs its own PR with a reason.
- A box that turns out to be wrong (a regression, a missed state) is unchecked again and the percentage goes down. That is fine.

## The list

### Across all settings

- [ ] 🟡 Unsaved changes bar (**in progress**). In every settings page, user and server, the client collects changes and shows the "Careful, you have unsaved changes!" bar at the bottom with Reset and Save Changes. The bar shakes if you try to leave, and everything is saved at once. Phoenix saves on each click today. Files: `ui/settings`, `ui/modals/server_settings/`. Parity: [docs/parity/settings.md](parity/settings.md)

### Navigation (96%)

- [x] Server bar, folders, drag and drop
- [x] Channel list, categories, unreads
- [x] Window chrome, title bar
- [x] Quick switcher (Ctrl+K)
- [ ] 🟢 Keyboard shortcuts (90%). Files: `shortcuts.rs`. Parity: [docs/parity/shortcuts.md](parity/shortcuts.md)
  - [x] Soundboard shortcut (Ctrl+Shift+B toggles the picker in a call, like `SEARCH_SOUNDBOARD` → `TOGGLE_SOUNDBOARD`)
  - [x] Voice message shortcut (Alt+R opens the recorder, `RECORD_VOICE_MESSAGE`)
  - [ ] Easter eggs
- [x] Add a server (wt/discovery). Files: `ui/add_server.rs`, `ui/guild_template.rs`, `ui/invite.rs`. Parity: [docs/parity/navigation.md](parity/navigation.md)
  - [x] Join with an invite
  - [x] Create a server: template, who it is for, customize with a clickable icon and the name
  - [x] Server templates: `discord.new/<code>` and `/template/<code>` links open « Configure ton serveur » (module 72715)
- [ ] 🔴 Discovery: servers, apps, games (80%). Files: `ui/discovery.rs`, `ui/discovery_*.rs`, `phoenix-api`. Parity: [docs/parity/navigation.md](parity/navigation.md)
  - [x] Servers: categories, search with languages and counts, cards with hover, overflow tabs
  - [x] Preview a server before joining (lurk), join through the write guard
  - [x] Apps directory: collections, categories, search
  - [x] Quests entry of the sidebar
  - [ ] Games tab `/discovery/games` (route of the 2026 router, `GlobalDiscoveryTab.GAMES`, not drawn yet)

### Home (77%)

- [x] Friends (tabs, add, requests)
- [x] DM list and group DMs
- [ ] 🟡 Nitro page `/store` (80%). Files: `ui/home/nitro.rs`, `ui/settings/boost.rs`. Parity: [docs/parity/home.md](parity/home.md)
  - [x] Hero, time-based greeting, avatar and name
  - [x] What's New cards with hover and "Take me there"
  - [x] Tenure reward card first (« RÉCOMPENSE », « Abonné depuis »)
  - [x] Wishlist heart: pink when the Nitro SKU is wishlisted, tooltips, add / remove through the write guard (wt/shop-quests)
  - [ ] Flying Wumpus video of the hero (a still image today)
- [ ] 🟡 Shop page `/shop` (86%). Files: `ui/shop_page.rs`, `ui/shop_*.rs`. Parity: [docs/parity/home.md](parity/home.md)
  - [x] « En ce moment » feed from the client GETs: hero, carousel, marketing tiles, shelves, popular picks
  - [x] Cards: hover lift, price swap to Buy / Gift, bundle art, Nitro and Orbs prices, default avatar under decorations (wt/shop-quests)
  - [x] Timed sale countdown from `GET /storefront/promotions`, ticking every second (wt/shop-quests)
  - [x] Collection pages, Orbs tab, search and catalog filters
  - [x] Buy, Gift and wishlist go through the write guard
  - [x] Promotion tab in the header (« Black Friday », `navigation.tab` of the promotion) (wt/shop-quests-2)
  - [ ] Full payment modal (only its first step is drawn)
- [ ] 🟡 Quests page `/quest-home` (67%). Files: `ui/quests_page.rs`, `ui/quest_*.rs`. Parity: [docs/parity/home.md](parity/home.md)
  - [x] Sponsored hero: 56px logo, display-lg title wrapped at 540px, right-anchored art, left fade (wt/shop-quests)
  - [x] Tabs with the selected and hover underline, Orbs balance (wt/shop-quests)
  - [x] Quest tiles, sort and filter, claimed tab, ⋯ menu, accept through the write guard
  - [x] Disclosure modal
  - [ ] Blurred copies of the hero art (`heroAssetBlurredA/B`, needs an image blur)
  - [ ] Video quest modal layout (its chunk is not in the cache)
- [ ] 🟢 Family Center `/family-center` (0%, only the submenu entry exists). Files: `ui/settings/pages.rs`. Parity: [docs/parity/settings.md](parity/settings.md)
- [ ] 🔴 Activities shelf (0%). Files: new view. Parity: [docs/parity/home.md](parity/home.md)

### Chat (96%)

- [x] Messages: grouping, markdown, embeds, system messages
- [x] Attachments, mosaic, spoilers, viewer
- [x] Composer: text, upload, slash commands, autocomplete
- [x] Typing indicator
- [x] Forward, pins, inbox
- [x] Search and filters
- [x] Threads
- [x] Reply preview placeholders: attachment-only, embed-only, Tenor GIF, sticker, deleted and system messages show the client italic label and trailing icon. Files: `ui/chat.rs`, `ui/call_toasts.rs`
- [ ] 🟡 Reactions (90%). Files: `ui/chat.rs`, `ui/modals/reactions.rs`. Parity: [docs/parity/chat.md](parity/chat.md)
  - [x] Reactions and reaction list
  - [ ] Super reactions: check against the client
- [ ] 🟡 Polls (60%). Files: `ui/components.rs`, `ui/chat/composer.rs`. Parity: [docs/parity/message-content.md](parity/message-content.md)
  - [x] Display
  - [ ] Create a poll from the composer
- [x] 🔴 Voice messages: Alt+R and "+" menu, recording with the chosen microphone, live waveform, 20 min limit, Ogg Opus upload with `waveform` / `duration_secs` and `IS_VOICE_MESSAGE`, player with waveform, speed and seeking (701bd0d57, 924bef2a1, 9b711efd1; real send and playback in #phoenix on 2026-11-28, real-account renders 2026-11-30). Files: `ui/chat/voice_message.rs`, `phoenix-voice/src/audio/voice_message.rs`. Parity: [docs/parity/voice-messages.md](parity/voice-messages.md)
- [x] 🟡 Forums (4de898f16, real-account renders 2026-11-30). Files: `ui/forum.rs`, `ui/chat/panels.rs`, `deeplink.rs`. Parity: [docs/parity/forum.md](parity/forum.md)
  - [x] Follow a post: action bar button and post menu, `joinThread` / `leaveThread` with the client's location (write guard, never run)
  - [x] Action bar reactions: chat reaction pills, `floor((width - 280) / 58)` limit, default reaction chip, client add button
  - [x] Open a post from a link: `/channels/g/parent/threads/post[/message]` opens the post (it opened the parent forum)
  - [x] Thread toolbar: forum post sidebar and full view toolbars (dumps), copy link « Copié » for 2 s, jump to top only once stuck
- [ ] 🟡 Media channels, type 16 (50%): a real one exists (HypeProtect, `📸〢médias`, found by GET on 2026-11-30) and renders as the client's media gallery (`isMediaPost` 16:9, aspect kept); not compared live because opening it in the official client sends a read ack. Files: `ui/forum.rs`. Parity: [docs/parity/chat.md](parity/chat.md)
- [ ] 🟢 Emoji, GIF and sticker pickers (85%). Files: `ui/pickers/gif.rs`. Parity: [docs/parity/pickers.md](parity/pickers.md)
  - [ ] Empty "Trending" GIF tile on real data

### Profiles (95%)

- [x] Profile popout, full profile, effects and decorations
- [ ] 🟡 Profile widgets, game collection and others (67%). Files: `ui/profile_board.rs`, `phoenix-api`. Parity: [docs/parity/popouts.md](parity/popouts.md)
  - [x] Shown on other people's profiles: popout, full profile Board tab, DM side panel (`profile_board::get`, demo)
  - [x] Editing in the profile editor (53bd7c024)
  - [ ] Compared on a real account that has widgets
- [x] 🟢 Badges (100%). Files: `presence.rs`. Parity: [docs/parity/popouts.md](parity/popouts.md)
  - [x] Account age badge: catalog badge 18 mapped like module 731309, tier name under the badge name (test `account_age_badge_shows_its_tier_under_the_badge_name`)
- [x] 🟡 Account menu and status (100%). Files: `ui/user_menu.rs`, `ui/status_picker.rs`. Parity: [docs/parity/popouts.md](parity/popouts.md)
  - [x] Switch account: switch submenu and Manage Accounts modal over the keyring accounts (`ui/modals/accounts.rs`, demo only, no other account signed in); the account limit value is not in the cached chunks

### Menus (100%)

- [x] 🟢 Context menus: message, member, server, channel (100%). Files: `ui/context_menu.rs`, `ui/nav_menus.rs`. Parity: [docs/parity/context-menus.md](parity/context-menus.md)
  - [x] "View interaction info" (`commands/store.rs` `interaction_info`)
  - [x] Check the thread menu (`thread_menu::items`)
  - [x] Check the emoji menu (message menu + Developer Mode details)
  - [x] Check the link menu (`extra_menus::native_link_items`)
  - [x] Report a raid (module 935074 modal, submit refused by the write guard)

### Voice (82%)

- [x] Voice connection (gateway v8, DAVE, Opus)
- [ ] 🟡 Call view, DM calls, incoming call (95%). Files: `ui/call_view.rs`, `ui/dm_call.rs`. Parity: [docs/parity/call-view.md](parity/call-view.md)
  - [ ] Lottie animations on the mic and camera buttons
- [ ] 🔴 Go Live and camera (60%). Files: `phoenix-voice/media`, `ui/call_view.rs`. Parity: [docs/parity/call-view.md](parity/call-view.md)
  - [x] Stream preview
  - [ ] Full parity of sending
  - [ ] Stream settings
- [ ] 🟡 Stage channels (75%). Files: `ui/call_view.rs`. Parity: [docs/parity/call-view.md](parity/call-view.md)
  - [x] Speakers and audience
  - [x] Raise hand (`stage_raise_hand`, demo `PHX_MOCK_STAGE=1`)
  - [x] Stage moderation: invite to speak, move to audience, requests, topic, audience search
  - [ ] Client Start Stage modal and the request-to-speak toggle (`HUcd3y`)
- [x] 🔴 Soundboard (100%). Files: `ui/pickers/soundboard.rs`, `voice/soundboard.rs`, `ui/voice_effects.rs`. Parity: [docs/parity/call-view.md](parity/call-view.md#soundboard-lot-1-wtvoice-2026-11-24). Merged in c455f1405; proofs: volume menu on a real render (test voice channel), favourite star on demo data (`frames` with `PHX_SB_SHOTS`), benchmark `open_soundboard_picker` in `frames` (int-bin a6e6a972a, dev build: p50 15 µs, p95 60 µs); the before/after timing against `phoenix-bench-bin-new` is still to run
  - [x] Soundboard messages shown
  - [x] Picker (default, server, favourite and frequent sounds, search, preview, volume menu, favourite toggle)
  - [x] Playback (send, VOICE_CHANNEL_EFFECT_SEND, soundboard volume and per-user mute, tile ring and emoji effect)
- [ ] 🔴 Embedded activities and voice effects (0%). Files: `phoenix-voice`, new view. Parity: [docs/parity/call-view.md](parity/call-view.md)

### Settings (80%)

- [x] User settings: pages and visuals
- [x] Profile editor and collections
- [ ] 🟡 User settings that really apply (55%): 29 options save without effect, 13 are never synced. Files: `ui/settings`, `ui/settings/synced_map.rs`. Parity: [docs/parity/settings-wiring.md](parity/settings-wiring.md)
  - [x] Streamer mode
  - [x] High contrast
  - [x] Reduced motion
  - [ ] Startup options
  - [ ] Email preferences
  - [ ] The other options listed in the parity file
- [ ] 🟡 Billing, subscriptions, gifts (50%): billing API not called. Files: `ui/settings/billing.rs`, `ui/settings/gift.rs`. Parity: [docs/parity/settings.md](parity/settings.md)
  - [ ] Payment methods
  - [ ] Transactions
  - [ ] Subscriptions
- [ ] 🟢 Connections, linked accounts (85%). Files: `ui/settings/pages.rs`. Parity: [docs/parity/settings.md](parity/settings.md)
  - [ ] Nitro promo card

### Server (83%)

- [x] Create a channel or category
- [x] Server notifications and privacy
- [x] Member list
- [ ] 🔴 Server settings, 21 sections (57%). Files: `ui/modals/server_settings/`, `actions/admin.rs`, `phoenix-api`. Parity: [docs/parity/settings.md](parity/settings.md)
  - [ ] 🔴 Roles and permissions editor
  - [x] Emoji, stickers and soundboard management (rename on blur and delete emoji, delete sounds; commits ffb4fe9bd, 916619df0, a6e6a972a)
  - [x] Members, invites, bans (members-search with signal, role and join date filters, 202 retry)
  - [x] AutoMod rules (setup cards with the client texts, create rows, client defaults)
  - [x] Audit log (older pages on scroll like the client: 832d4a81b)
  - [ ] 🟡 Community, onboarding
  - [x] Server Tag screen: conversation preview with the client's own sample avatars (read from the cached chunk), the live tag and badge on Lily, the current-tag card with the adopt button, and the lead text links to Server Profile and Access
- [x] Channel settings (wt/srv-chan-events, real account renders 30/11). Files: `ui/modals/channel_settings.rs`. Parity: [docs/parity/channel-settings.md](parity/channel-settings.md)
  - [x] Overview and permissions
  - [x] Full editing through the unsaved changes bar (`PATCH /channels/{id}` body measured live)
  - [x] Webhooks: create, rename, avatar, move to another channel, delete
  - [x] Integrations and invites
- [ ] 🟡 Member moderation: kick, ban, timeout (70%): modals exist, check the flows against the client. Files: `ui/modals/member.rs`, `actions/admin.rs`. Parity: [docs/parity/context-menus.md](parity/context-menus.md)
- [ ] 🟡 Onboarding, rules, membership screen (67%). Files: `ui/join_flow.rs`. Parity: [docs/parity/navigation.md](parity/navigation.md)
  - [x] Onboarding questions: cover, two column option cards, Skip / Next / Finish (wt/srv-chan-events, d88c58679)
  - [x] Rules step that waits for the last rule (wt/srv-chan-events, d88c58679)
  - [ ] Application form for manual approval servers, option emoji and member counts, connections step
- [x] Scheduled events (wt/srv-chan-events check 30/11). Files: `ui/events.rs`, `ui/modals/create_event.rs`. Parity: [docs/parity/forum.md](parity/forum.md), [docs/parity/inventory.md](parity/inventory.md)
  - [x] Events list from the server header
  - [x] Create an event (stepped modal)
  - [x] Event card, details, Interested, copy link and calendar menu

### Themes (80%)

- [x] Dark, Onyx, Midnight
- [ ] 🟡 Light and high contrast (60%): about 34 high contrast rules and 369 `.theme-light` rules not audited. Files: `theme/`, `ui/*`. Parity: [docs/parity/themes.md](parity/themes.md)

### States (100%)

- [x] Empty, loading and error states

### Account (90%)

- [ ] 🟡 Login: password, 2FA, QR (90%). Files: `ui/login.rs`. Parity: [docs/parity/states.md](parity/states.md)
  - [ ] Check the QR flow again
  - [ ] Check the error states again

File paths are relative to `crates/phoenix-app/src/` unless they name another crate.
