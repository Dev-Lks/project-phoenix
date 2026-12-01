# phoenix-shell-ui

The window shell of Discord Phoenix: everything around the actual views.

## Contents
- `title_bar`: title bar buttons and pieces.
- `window_chrome`: client-side decorations and resize handles.
- `shake`, `layout::shaken`: screen shake offset.
- `widgets`: badge, icon button, typing indicator.
- `main_window`: layout of the main screen. `render<H: ShellHost>` stacks the title bar over the row made of the server rail, the channel sidebar, the user panels under them, the pane and the optional notice banner (which pushes the sidebar and pane down by `shell_notice_height`). The host supplies each piece through `ShellHost`.
- `boot`: the start-up screen (spinner, tips, problems links, status page incident). `Boot` holds the fade state; `render<H: BootHost>` draws it, the host supplies readiness, the spinner image, key combos, HTTP and the UI font.
- `frame`: the order of the per-frame sync run at the start of every root render, through `FrameHost`.

## Depends on
gpui, serde_json, phoenix-base (`perf`), phoenix-host (`AppHost`), phoenix-i18n, phoenix-media, phoenix-theme, phoenix-ui-kit.

## Used by
phoenix-app: `PhoenixApp` implements `ShellHost` (`app/shell_host.rs`) and `FrameHost` (`app/frame.rs`) and `BootHost` (`ui/boot.rs`); `app/render.rs` and `app/shell.rs` call into this crate.

## Testing
`cargo test -p phoenix-shell-ui` (boot fade, tips markup, incidents). Layout changes must stay pixel-identical: compare `real_shots` or the shared MCP instance before and after.
