# Scrollbars

Source: client CSS cached on 2026-11-28, `193433.4dd68227404a054c.css` (`scrollerBase_tqapBM`), same rules in `582012.47415bb445cd58bc.css` (`_JFqgFB`).

| Rule | Client | Phoenix | |
|---|---|---|---|
| `thin` | `::-webkit-scrollbar{width:8px}`, track `--scrollbar-thin-track` with a 2px border of the same colour, thumb `--scrollbar-thin-thumb`, `border:2px solid transparent`, `background-clip:padding-box`, `border-radius:4px`, `min-height:40px` | `scrollbar::thin`: 8 dp bar, thumb inset 2 dp, 4 dp wide, radius 2, minimum 40 | ✅ |
| `auto` | 16px bar, track `--scrollbar-auto-track` and thumb `--scrollbar-auto-thumb`, both `border:4px solid transparent`, `border-radius:8px`, padding-box clip, thumb `min-height:40px` | `scrollbar::auto` | ✅ |
| `none` | `width:0;height:0` | no bar | ✅ |
| `fade` | thumb and track `visibility:hidden`, `visible` on `:hover` of the scroller (and while `.scrolling` with focus inside). Visibility, not opacity: no fade animation, it switches on the frame the pointer enters | `group_hover` opacity 0 → 1, no transition | ✅ |
| `scrollbarGutterStable` | `scrollbar-gutter:stable`: the 8px are reserved, the bar never pushes the content | bars are absolute over a reserved gutter | ✅ |
| thumb position and size | Chrome lays every row out, so the thumb only changes when the content really changes; thumb length and offset are whole pixels | lists that are measured lazily (channels, members, pickers, soundboard) use `scrollbar::Estimate`: each row height seen is remembered per row, unseen rows use one average taken once per item count, rows prepended above shift the cache. Thumb top and length are rounded to whole pixels | ✅ wt/scrollbar-flicker |

## Flicker (2026-11-28)

Measured off screen at 60 fps (`screenshot` + `PHX_SCRIPT`, demo data, int-bin ca8ac3b9): the member list thumb went 278 → 592 → 278 px between frames of one wheel step, the channel list thumb 257 → 263 px while scrolling. Cause: `estimated_max_offset` averaged the heights of the rows laid out from the current top only, so the estimated content height changed with every frame and every scroll position. The estimate now keeps the heights it has seen and a fixed average. Unit test `the_thin_thumb_keeps_its_size_while_rows_get_measured` (thumb change below 0.5 px per frame over 120 frames, never moving back while scrolling down).

Chat keeps the list's own height (`auto_scrollbar`): its rows get height hints from `rows::measure_ahead`, covered by `the_thumb_keeps_its_size_while_scrolling_through_loaded_messages`.

After the merge (int-bin 77ee4060, same script): member list thumb 369 px on every frame (was 278 / 592), position follows the scroll. The channel list still changed by 4 px when rows scrolled in for the first time, so `sidebar_list` now uses `measure_all()`: a guild has tens to a few hundred rows, they are all laid out on each `reset`, and the thumb is exact like the client.

## Flicker, second pass (2026-11-29)

`PHX_SCROLLBAR_TRACE=1` prints one line per bar render (`kind key at= vh= max= off= thumb= top=` or `hidden`). On the real account (int-bin ea17d6723, `real_shots`, 1280x800 at 1.5) the channel list bar went `max=3248.7 thumb=86` → `max=0.0 hidden` → `max=3248.7` for one frame every few hundred milliseconds. Cause: `sidebar::rebuild` calls `ListState::reset` on every gateway update (unreads, typing, presence), which drops every measured height, so the bar built in that render saw a zero content height and was not drawn; the next layout measured the rows again. The chat bar had the same gap on reset (`603.3` → `hidden` → `52245`). Lists now keep their last geometry for up to 3 renders while the item count and viewport height stay the same and the list reports no overflow (`scrollbar::Held`, test `a_reset_list_keeps_its_bar_until_it_is_measured_again`). Chrome never drops the bar between two layouts, so the bar stays steady like the client.

## Third pass (2026-11-29)

- Search results: `.scroller_QHVbp3{padding:16px 16px 0}` inside a thin scroller with a stable gutter, so the 8px are always reserved. Phoenix added the 8px only once the bar was shown, which could make the content reflow and the bar toggle; the right padding is now 24 dp at all times.
- Chat on channel open (real account, int-bin 769e1ab89, `real_shots` + `PHX_SCROLLBAR_TRACE=1`): `max` went 36818 → 32751 → … → 5578 over 10 frames while the rows were measured, thumb 40 → 46 px. Chrome lays out the loaded messages before the first paint, so the client thumb has its final size at once. The chat thumb is now drawn only once `max` has been the same for 2 renders (at most 30 renders) after a channel change or a reload of the list (item count changed and content height moved by more than one viewport); the track stays. Test `the_chat_thumb_waits_for_the_opened_channel_to_be_measured`.
- Channel list: hidden for 2 renders when a rebuild also changed the row count (`max=3469` → `hidden` ×2 → `3437`, pins trace). `Held` now keeps the bar across a count change while the viewport height is the same.
- Traced with no flicker found: guild list (`thin` at 0,32, thumb only changes with the window height), member list, settings sidebar and content, pins popout, threads popout, inbox (thumb shrinks only as entries load, like the client), shop (single shift when the catalogue arrives).
