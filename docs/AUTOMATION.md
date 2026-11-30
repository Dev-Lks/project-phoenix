# Automation (MCP)

Phoenix can be driven by a test agent the way the official client is driven over CDP: screenshots, element tree, clicks, keys, navigation and state. The automation server is off by default and only starts when the process is launched with `PHX_AUTOMATION=1`. No setting, flag in the UI or network message can turn it on.

There are two pieces:

- the automation server inside Phoenix (`crates/phoenix-app/src/automation*`), which listens on a Unix socket;
- `phoenix-mcp`, a stdio MCP bridge (`crates/phoenix-app/examples/phoenix_mcp.rs`) that speaks JSON-RPC 2.0 to the agent and relays each tool call to the socket.

## Hosts

| Host | What it is | Screenshots |
| --- | --- | --- |
| `automation_host` (example) | Offscreen Phoenix on the demo data (MockBackend). It never opens a window and never connects to Discord. | Yes, read from the rendered frame at the real device scale. |
| `discord-phoenix` with `PHX_AUTOMATION=1` | The real client and its window. | No: the on-screen surface cannot be read back without a GPUI patch. Use the offscreen host for pictures. |

### Shared instance (default for agents)

One offscreen instance runs as a user service and is restarted by the integrator after every merge, so it always runs the latest `int-bin/automation_host`. Agents use it instead of launching `real_shots`, `views` or `screenshot` renders, which each cost a full process and a lot of memory.

```sh
cp scripts/automation/phoenix-automation.service ~/.config/systemd/user/
systemctl --user daemon-reload
systemctl --user enable --now phoenix-automation.service
```

It listens as `demo` (`$XDG_RUNTIME_DIR/discord-phoenix-automation/demo.sock`), with nice 15, CPUQuota 150 % and MemoryMax 1.8 GB.

The instance serves one agent at a time. The first tool call of a session takes a lease that every call renews for 180 s. While it is held, calls from other sessions get `instance busy` with the remaining time. Call `release` when done (the bridge also releases when its stdin closes). A session is `PHX_MCP_SESSION` when set, otherwise one per MCP process (`mcp-<pid>`) or one per calling shell for `phoenix-mcp call` (`cli-<parent pid>`).

Views of the real account still come from `real_shots`, one at a time: the shared instance never opens a second gateway connection on the real account.

## Setup in Claude Code

```sh
claude mcp add phoenix -- ~/discord-phoenix/int-bin/phoenix-mcp
```

The bridge picks the socket from `PHX_AUTOMATION_SOCKET` (full path), else `PHX_AUTOMATION_NAME`, else the shared `demo` instance, else the newest socket that accepts a connection. To give a session a stable name across calls:

```sh
claude mcp add phoenix -e PHX_MCP_SESSION=qa-menus -- ~/discord-phoenix/int-bin/phoenix-mcp
```

From a shell or a script, the same binary has a one-shot mode:

```sh
phoenix-mcp call state
phoenix-mcp call navigate '{"route":"/channels/100/1006"}'
phoenix-mcp call screenshot '{"path":"/tmp/general.png"}'
phoenix-mcp tools
```

A private instance (for example to test a branch binary) starts with:

```sh
PHX_AUTOMATION=1 PHX_AUTOMATION_NAME=mine ~/discord-phoenix/int-bin/automation_host
PHX_AUTOMATION_NAME=mine phoenix-mcp call state
```

`PHX_W`, `PHX_H` and `PHX_SCALE` set the offscreen window size and scale factor (default 1280×800 at 1).

## Tools

Coordinates are window pixels (logical, after page zoom). Elements are addressed by the ids `ui_tree` returns. A negative index counts from the end of a list: `chat#-1` is the last laid out message.

| Tool | Arguments | Result |
| --- | --- | --- |
| `screenshot` | `id` or `region` `[x, y, w, h]`, optional `path` | PNG of the window or the part asked, at device resolution. The MCP reply carries it as an image; `path` also saves it. |
| `ui_tree` | `filter`, `accessibility` | Elements with `id`, `role`, `text` and `bounds`: the window, the guild, channel, message and member lists and every laid out row in them (channel names, categories, threads, voice users, member headers, message author and text), and the settings page. With `accessibility: true`, the GPUI AccessKit tree is added when an assistive technology is connected (it has roles and labels, no bounds). |
| `click`, `right_click`, `double_click`, `hover` | `id` (+ `corner`: `c`, `tl`, `tr`, `bl`, `br`, `t`, `b`, `l`, `r`) or `x`, `y`; `dx`, `dy`; `modifiers` | The point used. Events go through the window's normal dispatch, with a frame between each. |
| `scroll` | same target, `delta_x`, `delta_y` | Ten wheel events over the target. |
| `drag` | `from_id`/`from_x`/`from_y`, `to_id`/`to_x`/`to_y` | Press, twelve moves, release. |
| `key` | `keys`: `"escape"`, `"ctrl-k"` or a list | GPUI keystroke syntax. |
| `type_text` | `text` | Typed into the focused field, character by character. |
| `navigate` | `route`: `home`, `settings`, `/channels/<guild>/<channel>`, `/channels/@me/<dm>`, or a `discord://` / `https://discord.com` channel link | Invites and templates are refused. |
| `state` | | Route, screen, guild and channel, message count, open modal and menus (`message`, `nav`, `user`, `popout`, `profile`), focus (composer, app root), composer text, version, fps and frame time over the last 2 s, RSS. |
| `wait_for` | `id`, `text` and/or `state` (dotted keys, e.g. `{"menus.message": true}`), `timeout_ms` | Polls every 150 ms in the bridge. |
| `logs` | `lines` | Last lines of `phoenix.log`, passed through the log redaction again. The offscreen host does not write a log. |
| `release` | | Gives the shared instance back. |
| `restart` | | The offscreen host exits; the service starts it again on the current binary. |

In the demo, guild `100` is the first server and `1006` its `#general`.

## Safety

- Off unless `PHX_AUTOMATION=1` is in the environment of the process. Nothing else enables it.
- Local only: a Unix socket in `$XDG_RUNTIME_DIR/discord-phoenix-automation/` (directory 0700, socket 0600). No TCP port. If `XDG_RUNTIME_DIR` is not set, the server does not start.
- Every request carries a random 256-bit token read from `<name>.token` (0600, created next to the socket, removed on exit). A wrong token is refused before anything runs.
- An automation process is an agent session: `agent_session()` is true, so the REST client refuses every write outside the test channel `1576039645127385188` (and its threads) and the test voice channel `1574900893613039696`, the protected-writes switch stays off, acks are not sent, and the agent posting rights on the other test channel are withdrawn too. The tools add their own check: `Enter` and newlines in `type_text` are refused unless the open channel is one of those two (the offscreen demo host has no network, so it allows them).
- No tool reads the token store, the login token or request headers. `logs` re-applies the log redaction.
- While the mode is on, an `AUTOMATION` badge sits left of the inbox button in the title bar. The official client has nothing there; the badge only exists in this mode.

## Cost when off

With the variable absent, the code is inert: `main` never starts the server or its thread, and the only remaining work is one cached boolean read per render (frame counter) and per title bar render (badge). No socket, file, thread or allocation exists.

## Visual proof with the shared instance

1. Before: the integrator keeps the previous host as `int-bin/automation_host.prev`. Stop the service, run the previous host under the shared name, take the shots, then start the service again (one instance at a time):

   ```sh
   systemctl --user stop phoenix-automation.service
   PHX_AUTOMATION=1 PHX_AUTOMATION_NAME=demo ~/discord-phoenix/int-bin/automation_host.prev &
   phoenix-mcp call navigate '{"route":"/channels/100/1006"}'
   phoenix-mcp call screenshot '{"path":"before.png"}'
   phoenix-mcp call restart
   systemctl --user start phoenix-automation.service
   ```

   For a branch that is not merged yet, the shared instance is the before, and the after comes from a private host built from the branch.
2. After: the service runs the new binary once the branch is merged. Repeat the same calls with `"path":"after.png"`.
3. Compare:

   ```sh
   scripts/automation/pixel_diff.py before.png after.png --out diff.png
   ```

   It prints the number of changed pixels and their bounding box, and writes the changed pixels in red over a dimmed after.

## Automated example

`scripts/automation/demo_test.sh [out dir]` starts a private offscreen host on the demo, opens `#general`, hovers the last message, opens its context menu, checks `menus.message` in `state`, and saves three screenshots (`1-channel.png`, `2-hover.png`, `3-context-menu.png`).

## Phoenix Demo account

Dev only: the account exists only in a dev build (debug profile or the `dev-tools` cargo feature, which the release build never enables) started with `PHX_DEV=1`. Without both, the account switcher is exactly the client's one: no Phoenix Demo entry, no badge, no notice bar, and `switch_account` is refused. The shared instance unit and `demo_test.sh` set `PHX_DEV=1`.

The shared instance starts on the Phoenix Demo account: `automation_host` (and `PHOENIX_MOCK=1`) turn on offline mode before the first frame. In offline mode every REST call, upload, gateway connection and asset download is refused, and protected writes stay off whatever the settings say. The title bar shows a Demo badge.

`phoenix-mcp call switch_account '{"account":"demo"}'` only accepts `demo`. On the shared instance it is a no-op that confirms the account (`state` also reports `"account": "demo"`). On a Phoenix started on the real account it is always refused: only the user switches their own Phoenix, from the account menu (Switch Accounts, then Phoenix Demo).

When the user switches by hand, voice is left, the gateway is suspended with close code 4000 (the session stays resumable), the media client is swapped for the local demo one and the mock data is loaded. A notice bar with "Back to my account" stays visible the whole time. Going back resumes from the on-disk snapshot when the session is still valid, and identifies otherwise. Events from the previous backend are dropped by a generation check on the event sink, and navigation prefs are not written while the demo is active.
