# phoenix-chat-ui

Chat view components: message rows, reactions and burst reactions, replies, forwards, spoilers, files and upload previews, video player, voice messages, composer pieces, skeletons, the chat state and the unread and mention pills of the channel list (`channel_unread_bar.rs`, generic over `host::UnreadBarHost`).

## Contents

`row.rs`, `message_bits.rs` (time tooltip, edited marker, header labels, discovery notice text, embed video player), `reactions.rs`, `burst.rs`, `reply.rs`, `forward.rs`, `files.rs`, `upload_preview.rs`, `video_player.rs`, `voice_message.rs`, `emoji_popout.rs` and `sticker_popout.rs` (the popouts opened by clicking an emoji or a sticker in a message: source lookup, guild card, Nitro and join buttons), `composer.rs`, `toolbar.rs`, `selection.rs`, `state.rs`.
`row.rs`, `reactions.rs`, `burst.rs`, `reply.rs`, `forward.rs`, `files.rs`, `upload_preview.rs`, `video_player.rs`, `voice_message.rs`, `composer.rs`, `toolbar.rs`, `selection.rs`, `state.rs`, `plaintext.rs` (text file attachment preview, language picker, full-file modal), `invite_kit.rs` (invite link parsing and the leaf pieces of the invite cards), `thread_panel.rs` (thread side panel and forum post toolbar), `drop_zone.rs` (file drop tracking and overlay), `menu_targets.rs` (media, link and emoji targets of the message menu, developer details and tail items), `favorites.rs` (emoji, sticker, sound and GIF favorites and the frequent reactions submenu).
`host.rs` (`ChatHost: AppHost`, what the chat view asks of the app: link handling, mention anchors, attachment cards, alt text, media bars, sticker popouts), `embed.rs` (attachments and link embeds, generic over `H: ChatHost`), `text_runs.rs` (run slicing and word splitting), `row.rs`, `message_bits.rs` (time tooltip, edited marker, header labels, discovery notice text, embed video player), `reactions.rs`, `burst.rs`, `reply.rs`, `forward.rs`, `files.rs`, `upload_preview.rs`, `video_player.rs`, `voice_message.rs`, `composer.rs`, `toolbar.rs`, `selection.rs`, `state.rs`.
`row.rs`, `message_bits.rs` (time tooltip, edited marker, header labels, discovery notice text, embed video player), `reactions.rs`, `burst.rs`, `reply.rs`, `forward.rs`, `files.rs`, `upload_preview.rs`, `video_player.rs`, `voice_message.rs`, `composer.rs`, `toolbar.rs`, `selection.rs`, `state.rs`.
`row.rs`, `reactions.rs`, `burst.rs`, `reply.rs`, `forward.rs`, `files.rs`, `upload_preview.rs`, `video_player.rs`, `voice_message.rs`, `composer.rs`, `toolbar.rs`, `selection.rs`, `state.rs`, `plaintext.rs` (text file attachment preview, language picker, full-file modal), `invite_kit.rs` (invite link parsing and the leaf pieces of the invite cards), `thread_panel.rs` (thread side panel and forum post toolbar).
`host.rs` (`ChatHost: AppHost`, what the chat view asks of the app: link handling, mention anchors, attachment cards, alt text, media bars, sticker popouts, mention hover and right-click menus on message text), `embed.rs` (attachments and link embeds, generic over `H: ChatHost`), `rich_body.rs` (message text blocks with links, mentions, spoilers, edited marker and selection, generic over `H: ChatHost`), `text_runs.rs` (run slicing and word splitting), `row.rs`, `message_bits.rs` (time tooltip, edited marker, header labels, discovery notice text, embed video player), `reactions.rs`, `burst.rs`, `reply.rs`, `forward.rs`, `files.rs`, `upload_preview.rs`, `video_player.rs`, `voice_message.rs`, `composer.rs`, `toolbar.rs`, `selection.rs`, `state.rs`.
`row.rs`, `message_bits.rs` (time tooltip, edited marker, header labels, discovery notice text, embed video player), `reactions.rs`, `burst.rs`, `reply.rs`, `forward.rs`, `files.rs`, `upload_preview.rs`, `video_player.rs`, `voice_message.rs`, `composer.rs`, `toolbar.rs`, `selection.rs`, `state.rs`, `plaintext.rs` (text file attachment preview, language picker, full-file modal), `invite_kit.rs` (invite link parsing and the leaf pieces of the invite cards), `invite_embed.rs` (invite resolution cache, server, group and friend cards, baked banner and games row, generic over `InviteHost`, implemented by the app in `ui/chat/invite_embed.rs`).
`channel_unread_bar.rs` (channel list unread pills, generic over `UnreadBarHost` in `host.rs`).

`autocomplete_state.rs`: the composer autocomplete state (`Autocomplete` global, `Active`, `Item`), game rows, insertion text, the edit box probe and the popup rows behind `AutocompleteHost: AppHost`. The app implements it in `ui/autocomplete.rs`, which keeps the suggestion sources, refresh, accept and key handling.
`row.rs`, `message_bits.rs` (time tooltip, edited marker, header labels, discovery notice text, embed video player), `reactions.rs`, `burst.rs`, `reply.rs`, `forward.rs`, `files.rs`, `upload_preview.rs`, `video_player.rs`, `voice_message.rs`, `composer.rs`, `toolbar.rs`, `selection.rs`, `state.rs`, `plaintext.rs` (text file attachment preview, language picker, full-file modal), `invite_kit.rs` (invite link parsing and the leaf pieces of the invite cards), `invite_embed.rs` (invite resolution cache, server, group and friend cards, baked banner and games row, generic over `InviteHost`, implemented by the app in `ui/chat/invite_embed.rs`), `invite_cards.rs` (voice channel, live stream and event invite cards on the same `InviteHost`).

## Dependencies

- Uses: `phoenix-api`, `phoenix-backend`, `phoenix-base`, `phoenix-home-ui`, `phoenix-host`, `phoenix-i18n`, `phoenix-media`, `phoenix-model`, `phoenix-pickers-ui`, `phoenix-text`, `phoenix-theme`, `phoenix-ui-kit`, `phoenix-voice`, `phoenix-voice-ui`.
- Used by: `phoenix-app`, `phoenix-mock`.

## Testing

Has unit tests next to the code. Builds and tests go through the integrator (`phoenix-submit`), not a local cargo run. The crate's own tests are `cargo test -p phoenix-chat-ui`.

## Owner zone

Chat. Architecture overview: [docs/ARCHITECTURE.md](../../docs/ARCHITECTURE.md).

## Host traits

- `rows::RowsHost: HistoryHost` drives the message list rows: height cache and measure-ahead, prepend anchor, skeleton detection and loading older pages when the top is on screen.
- `pending::PendingHost: RowsHost` handles optimistic sends: local copies, gateway echo matching, failed sends with the Clyde notice, retry and dismiss of local or ephemeral messages.
- `media_actions::MediaActionsHost: HistoryHost` renders the edit, remove and download buttons on attachments and patches them; the app opens the edit and remove forms.
- `command_msg::CommandHost: MessageExtHost` tracks slash command interactions (sending, thinking, failed, timed out) and renders their header, status line and dismiss link.
- `system_view::SysHost: AppHost` renders system message lines (author chip, links, bot tag).
- `intro::IntroHost: AppHost` renders the start of a channel, DM or group DM (welcome text, mutual servers, friend and block buttons).
- `header::ChatHeaderHost: IntroHost + ChatHost + FriendsHost` renders the channel header (icon or avatar, thread breadcrumb, topic, call, pin, bell, members and search buttons), the slim header of a voice channel chat and the discovery notice under it.
- `system_view::SysHost: AppHost` renders every system message line: joins with the wave button, pins, calls, threads, poll results and the generic types (author chip, links, bot tag). The app only supplies the context, thread lookup and navigation hooks.
- `components_view::ComponentsHost: ChatHost` renders interactive message components (action rows, buttons, select menus, sections, containers, thumbnails, galleries, files) with `render` and `render_static`. The host supplies the component store, markdown, select state, mosaic grid and the interaction requests.
- `poll_view` renders message polls (answers, results, vote buttons) through the same `ComponentsHost`.
- `interaction_modal` holds the bot modal window (`Field`, `ModalView`, `build_modal`, `collect_fields`, `modal_el`), also driven by `ComponentsHost`; the app only sends the submit request.
- `popout_host::PopoutHost: AppHost` lets the emoji and sticker popouts lurk or open a guild, open the Nitro upsell, load sticker packs and open the sticker picker.
- `burst_tip::BurstTipHost: PopoutHost` backs the hover card of reaction and burst reaction pills (reactor names cache, delays, Nitro footer). The app implements it in `ui/chat/burst_tip.rs`.
- `app_launcher::LauncherHost: AppHost` backs the app launcher and the voice activities shelf (search, recents, collections, commands). The app implements it in `ui/chat/app_launcher.rs`.
- `attach::AttachHost: ChatHost` backs the upload progress card. `attach.rs` also holds the file, audio and video attachment cards and the embed play/open buttons, called directly by `embed.rs` and `components_view.rs`.
- `rich_emoji::RichEmojiHost: ChatHost + PopoutHost` renders message text with inline emoji, mention pills, link icons and code spans (`rich_with_emoji_scaled`); the app supplies the mention pill hover state.
- `message_ext::MessageExtHost: BurstTipHost` backs the message hover toolbar (capabilities and actions), reaction pills, the inline edit box, the scheduled message edit frame, the thread chip and the author click and right-click handlers. The app keeps `thread_spine`, which depends on the chat layout.
- `voice_msg_view::VoiceMsgHost: AppHost` backs `voice_msg_view.rs`: voice message recording, sending and upload, the composer recording bar and the "unsent voice message" modal. The app implements it in `ui/chat/voice_message.rs`.
- `message_menu::MenuHost: SysHost` builds the message context menu. The app supplies data it alone owns (emoji grid, app commands, interaction info, developer/media/link tail) and the action callbacks; the item order and visibility rules live in `message_menu.rs`.
- `favorites::FavoritesHost` gives access to the frecency store and saves a favorite change; `favorites::ReactionPickerHost` lists the frequent reactions shown in the message menu's "Add Reaction" submenu.
- `thread_panel::ThreadHost` drives the thread side panel: the forum post toolbar (reactions, follow, copy link, back to top), the thread intro and the panel frame (header, composer box). The app builds the message list, reaction pills and drop target and passes them in.
- `bars::BarsHost` drives the new messages bar and the jump bar (time formatting, jump to unread, mark read, jump to message or present).
- `history::HistoryHost` owns the per-channel message cache seen by the history code. `history.rs` holds `ChannelMessages`, the page mention resolver, `render_page` and the hover/preload policy (`preload`, `hover_channel`, `hover_guild`, `warm_recent`). The app keeps the async page loading and list scrolling in `history_ui.rs`.
- `welcome::WelcomeHost: AppHost` backs the new server checklist above the first message of a server you own: step state, saved progress in the local prefs, and the step actions (invite, app directory, boost, composer focus).
- `scheduled.rs` holds the scheduled message logic and widgets: drafts, presets and limits, request bodies, the calendar and the time list. Both widgets are generic over the host; the app keeps the modal glue and the `PhoenixApp` actions in `ui/chat/scheduled.rs`.
- `automod.rs` parses AutoMod system messages (header, footer, alert actions, raid cards, keyword highlight) and holds the card widgets; the app keeps the parts that read users, roles and channels in `ui/chat/automod.rs`.
- `announce.rs` holds the announcement composer state (experiment flag, titles, hero image, thread and publish options per send) and its text rules; the app keeps the composer view in `ui/chat/announce.rs`.
