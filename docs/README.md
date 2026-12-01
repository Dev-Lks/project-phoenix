# Documentation index

Start with [ARCHITECTURE.md](ARCHITECTURE.md) for the crate graph and how data reaches the screen. Every crate also has its own `README.md` under `crates/`.

## Architecture and code layout

- [ARCHITECTURE.md](ARCHITECTURE.md): crate graph, one entry per crate, host traits and slices, where state lives, gateway event to pixels.
- [COMPONENTS.md](COMPONENTS.md): the component pattern for UI crates (props in, events out, no `PhoenixApp`), with a template.
- [modularization-notes.md](modularization-notes.md): loose notes gathered during the split.
- [REFACTOR_PLAN.md](REFACTOR_PLAN.md): what moved out of phoenix-app, what is left, and the next steps.
- [gpui-patches.md](gpui-patches.md): the patches applied to GPUI (`gpui-pre`).

## Building, running and testing

- [DEV_LOOP.md](DEV_LOOP.md): fast edit, compile and run loop, with measurements.
- [BUILD.md](BUILD.md): building without freezing the machine (French).
- [PLATFORMS.md](PLATFORMS.md): supported platforms and their status.
- [AUTOMATION.md](AUTOMATION.md): driving Phoenix through the MCP server, and comparing with the official client.
- [HOT_RELOAD.md](HOT_RELOAD.md): study of hot reload for development (French).
- [examples.md](examples.md): the examples shipped with phoenix-app.
- [qa.md](qa.md): input QA checklist.
- [RELEASE.md](RELEASE.md): release process.

## Performance

- [BENCHMARKS.md](BENCHMARKS.md): benchmark setup and numbers.
- [perf.md](perf.md): start-up and message loading performance.
- [OPTIMIZATION.md](OPTIMIZATION.md): instructions for the optimisation phase (French).

## Parity with the official client

- [PARITY.md](PARITY.md): the parity checklist.
- [PARITY_WORKFLOW.md](PARITY_WORKFLOW.md): how visual and functional parity is checked (French).
- [TODO_1TO1.md](TODO_1TO1.md): the remaining work to reach 1:1.
- [PROGRESS.md](PROGRESS.md) and [progress-proof-sample.md](progress-proof-sample.md): real progress and a sample of the proof level behind it (French).
- [parity/](parity): one audit per area, with the measured values and their sources:
  - [a11y](parity/a11y.md): Screen readers (AT-SPI, UIA, NSApplication accessibility)
  - [ACTIONS](parity/ACTIONS.md): Actions and cross-client sync inventory
  - [activities](parity/activities.md): Activities (Embedded App SDK) and voice lobby variants
  - [call-view](parity/call-view.md): Voice call view (2026 vanilla client)
  - [channel-settings](parity/channel-settings.md): Channel and category settings — parity audit
  - [chat](parity/chat.md): Chat parity audit (current client CSS)
  - [composer](parity/composer.md): Composer parity
  - [connection](parity/connection.md): Connection: gateway stability and REST hygiene
  - [context-menus](parity/context-menus.md): Context menus — parity audit
  - [emoji](parity/emoji.md): Emoji and animated media parity
  - [fonts](parity/fonts.md): Fonts (gg sans, gg mono, ABC Ginto) and their fallback stacks
  - [forum](parity/forum.md): Forum channels, forum posts and the thread sidebar
  - [home](parity/home.md): Home area parity (DM list, Friends, Active Now, Message Requests, DM intro)
  - [hover-animations](parity/hover-animations.md): Animations d'icônes au survol
  - [icons](parity/icons.md): Parité des icônes et des libellés (vues sans ack)
  - [interactions](parity/interactions.md): Survol, appui, transitions et curseurs (inventaire 1:1)
  - [inventory](parity/inventory.md): Inventaire 2026 : menus, sous-menus, modales et pages
  - [links](parity/links.md): discord:// links, invites and in-app links
  - [loading](parity/loading.md): Start-up and loading states
  - [login](parity/login.md): Login page and QR block (28/11)
  - [MCP_SWEEP](parity/MCP_SWEEP.md): MCP + CDP sweep (scripts/compare/mcp_cdp.py --real)
  - [mentions-voice-row](parity/mentions-voice-row.md): Mentions and voice channel member rows: states
  - [message-content](parity/message-content.md): Message content parity
  - [navigation](parity/navigation.md): Navigation parity audit
  - [network](parity/network.md): Network identity
  - [notifications](parity/notifications.md): Desktop notifications
  - [pickers](parity/pickers.md): Expression pickers (emoji / GIF / sticker)
  - [popouts](parity/popouts.md): Parity audit: member list, menus, tooltips, popouts
  - [real-compare](parity/real-compare.md): Live comparison, client vs Phoenix (real account)
  - [real-glitches](parity/real-glitches.md): Glitches seen with real data
  - [REMAINING](parity/REMAINING.md): Lignes ⚠ et ❌ restantes : classement (balayage du 26/11)
  - [report](parity/report.md): Parity audit: in-app report modal ("Report Message")
  - [responsive](parity/responsive.md): Responsive layout (narrow windows, zoom 50–200 %)
  - [scrollbars](parity/scrollbars.md): Scrollbars
  - [search](parity/search.md): Message search parity
  - [settings](parity/settings.md): Settings pages parity audit
  - [settings-wiring](parity/settings-wiring.md): Settings wiring audit
  - [shortcuts](parity/shortcuts.md): Keyboard shortcuts parity
  - [sounds](parity/sounds.md): Sounds
  - [spellcheck](parity/spellcheck.md): Correcteur orthographique
  - [states](parity/states.md): Interactive states parity (hover / active / selected / tooltip)
  - [text](parity/text.md): Text rendering parity
  - [themes](parity/themes.md): Themes (Dark, Light, Ash, Onyx, High contrast)
  - [typing](parity/typing.md): Typing indicator (TypingUsers, inTextChannel)
  - [voice-messages](parity/voice-messages.md): Voice messages
  - [window-chrome](parity/window-chrome.md): Window chrome (frameless window, app top bar, window buttons)

## Features

- [VOICE.md](VOICE.md): how audio flows through a call.
- [I18N_ARABIC.md](I18N_ARABIC.md) and [i18n/ar_glossary.md](i18n/ar_glossary.md): Arabic in the interface, plan and glossary (French).

## Project

- [PROJECT_HANDOFF.md](PROJECT_HANDOFF.md): project state and handoff notes.
- [handoffs/](handoffs): dated handoffs for single features.
- [COMMUNITY.md](COMMUNITY.md): the community Discord server.
- [REPORTING_BUGS.md](REPORTING_BUGS.md) / [SIGNALER_UN_BUG.md](SIGNALER_UN_BUG.md): how to report a bug, in English and French.
- [screenshots/](screenshots): images used by the README.
