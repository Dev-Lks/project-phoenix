# phoenix-ui-kit

Reusable GPUI primitives with no app dependency: avatars, controls, context menus, tooltips, modal frame, scrollbars, focus rings, hover helpers, popout motion, shadows, squircles, backdrop, code copy button, role dot, emoji labels, nameplates, message component controls (checkbox, radio, poll checks, pill button).

## Contents

`controls.rs`, `context_menu.rs`, `tooltip.rs`, `modal.rs`, `scrollbar.rs`, `avatar.rs`, `guild_icon.rs`, `focus_ring.rs`, `popout_motion.rs`, `a11y.rs`, `bidi.rs`, `unsaved.rs`, `backdrop.rs`, `code_copy.rs`, `role_dot.rs`, `emoji_text.rs`, `nameplate.rs`, `message_controls.rs`, `toast.rs` (top-of-window interaction toast), `count_badge.rs` (red unread count pill shared by the sidebar and the friends tabs), `ticker.rs`. Also `icon.rs` and `icon_fallback.rs`, `hover_icon.rs` (animated hover icons), `blob_mask.rs` (badge cutouts), `squircle.rs`, `status_svg.rs`, `shadow.rs`, `spinner.rs`, `tag.rs`, `tokens.rs`, `viewport.rs`.
- `a11y`: screen reader labels for channels, messages, reactions, members and attachments.
- `hover_buttons`: composer, header and roll buttons shared by the chat and headers.
- `deco`: avatar decoration geometry, animated sources and the hover gate (`may_animate`, `store_hover`, `guard`).
- `color`: sRGB linearisation, luminance and the Lab lightness shift used by banners and profile buttons.
- `hover::blur_all`: clears every hover when the window loses focus.

## Dependencies

- Uses: `phoenix-base`, `phoenix-i18n`, `phoenix-media`, `phoenix-model`, `phoenix-text`, `phoenix-theme`.
- Used by: `phoenix-app`, `phoenix-chat-ui`, `phoenix-discord`, `phoenix-home-ui`, `phoenix-modals-ui`, `phoenix-nav-ui`, `phoenix-pickers-ui`, `phoenix-profile-ui`, `phoenix-search-ui`, `phoenix-settings-ui`.

## Testing

Has unit tests next to the code. Builds and tests go through the integrator (`phoenix-submit`), not a local cargo run. The crate's own tests are `cargo test -p phoenix-ui-kit`.

## Owner zone

Visual / components. Architecture overview: [docs/ARCHITECTURE.md](../../docs/ARCHITECTURE.md).
