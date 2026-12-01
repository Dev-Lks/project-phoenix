# phoenix-shell-ui

The window shell of Discord Phoenix: everything around the actual views.

## Contents
- `title_bar`: title bar buttons and pieces.
- `window_chrome`: client-side decorations and resize handles.
- `shake`, `layout::shaken`: screen shake offset.
- `widgets`: badge, icon button, typing indicator.
- `main_window`: layout of the main screen. `render<H: ShellHost>` stacks the title bar over the row made of the server rail, the channel sidebar, the user panels under them, the pane and the optional notice banner (which pushes the sidebar and pane down by `shell_notice_height`). The host supplies each piece through `ShellHost`.
- `frame`: the order of the per-frame sync run at the start of every root render, through `FrameHost`.

## Depends on
gpui, phoenix-host (`AppHost`), phoenix-i18n, phoenix-media, phoenix-theme, phoenix-ui-kit.

## Used by
phoenix-app: `PhoenixApp` implements `ShellHost` (`app/shell_host.rs`) and `FrameHost` (`app/frame.rs`); `app/render.rs` and `app/shell.rs` call into this crate.

## Testing
`cargo check -p phoenix-shell-ui`. Layout changes must stay pixel-identical: compare `real_shots` or the shared MCP instance before and after.
