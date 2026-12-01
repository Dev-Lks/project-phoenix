# phoenix-ui-kit

Reusable GPUI primitives with no app dependency: avatars, controls, context menus, tooltips, modal frame, scrollbars, focus rings, hover helpers, popout motion, shadows, squircles, backdrop, code copy button, role dot, emoji labels, nameplates, message component controls (checkbox, radio, poll checks, pill button).

## Contents

`controls.rs`, `context_menu.rs`, `tooltip.rs`, `modal.rs`, `scrollbar.rs`, `avatar.rs`, `guild_icon.rs`, `focus_ring.rs`, `popout_motion.rs`, `a11y.rs`, `bidi.rs`, `unsaved.rs`, `backdrop.rs`, `code_copy.rs`, `role_dot.rs`, `emoji_text.rs`, `nameplate.rs`, `message_controls.rs`, `toast.rs` (top-of-window interaction toast).
`controls.rs`, `context_menu.rs`, `tooltip.rs`, `modal.rs`, `scrollbar.rs`, `avatar.rs`, `guild_icon.rs`, `focus_ring.rs`, `popout_motion.rs`, `a11y.rs`, `bidi.rs`, `unsaved.rs`, `backdrop.rs`, `code_copy.rs`, `role_dot.rs`, `emoji_text.rs`, `nameplate.rs`, `message_controls.rs`, `count_badge.rs` (red unread count pill shared by the sidebar and the friends tabs).
- `a11y`: screen reader labels for channels, messages, reactions, members and attachments.

## Dependencies

- Uses: `phoenix-base`, `phoenix-i18n`, `phoenix-media`, `phoenix-model`, `phoenix-text`, `phoenix-theme`.
- Used by: `phoenix-app`, `phoenix-chat-ui`, `phoenix-discord`, `phoenix-home-ui`, `phoenix-modals-ui`, `phoenix-nav-ui`, `phoenix-pickers-ui`, `phoenix-profile-ui`, `phoenix-search-ui`, `phoenix-settings-ui`.

## Testing

Has unit tests next to the code. Builds and tests go through the integrator (`phoenix-submit`), not a local cargo run. The crate's own tests are `cargo test -p phoenix-ui-kit`.

## Owner zone

Visual / components. Architecture overview: [docs/ARCHITECTURE.md](../../docs/ARCHITECTURE.md).
