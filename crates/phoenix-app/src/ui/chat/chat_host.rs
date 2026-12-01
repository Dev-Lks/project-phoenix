use std::ops::Range;

use gpui::{AnyElement, App, Context, Entity, FontWeight, Hsla, Pixels, Point, SharedString, TextRun, Window};
use phoenix_api::rest::frecency::NewFavoriteGif;
use phoenix_chat_ui::host::ChatHost;
use phoenix_chat_ui::panels::MenuItemTarget;

use super::{message_ext, alt_text, attach, gif_favorite, media_actions, mention, mosaic, panels, plaintext, sticker_popout};
use crate::app::PhoenixApp;
use crate::media::StickerFormat;
use crate::markdown::Mention;
use crate::model::{Attachment, Id};
use crate::richtext::{ClickTarget, RBlock, RichText};
use crate::theme::{Palette, c};

impl ChatHost for PhoenixApp {
    fn mono_font() -> &'static str {
        crate::theme::FONT_MONO()
    }
    fn emoji_label(text: SharedString, font_px: f32) -> AnyElement {
        crate::ui::emoji_text::label(text, font_px)
    }
    fn inline_rich(&self, src: &str, base: Hsla, links: bool, weight: FontWeight) -> RichText {
        crate::ui::emoji_text::inline_rich(self, src, base, links, weight)
    }
    fn parse_embed_blocks(&self, src: &str) -> Vec<RBlock> {
        let parsed = crate::markdown::parse_emoji_links(src, &self.resolver());
        crate::richtext::render_blocks(&parsed, &|_| true, c(Palette::TEXT_NORMAL))
    }
    fn format_time_full(ts: i64) -> SharedString {
        crate::app::format_time_full(ts)
    }
    fn open_link(&mut self, shown: &str, url: &str, window: &mut Window, cx: &mut Context<Self>) {
        crate::ui::modals::leave_link::click(self, shown, url, window, cx)
    }
    fn link_tip(entity: &Entity<Self>, label: &str, url: &str, cx: &App) -> SharedString {
        mention::link_tip(entity, label, url, cx)
    }
    fn anchor_at(ranges: &[Range<usize>], targets: &[ClickTarget], ix: usize) -> Option<(Range<usize>, SharedString)> {
        mention::anchor_at(ranges, targets, ix)
    }
    fn set_anchor(msg: Id, bi: usize, scope: Range<usize>, r: Option<Range<usize>>, window: &mut Window) {
        mention::set_anchor(msg, bi, scope, r, window)
    }
    fn anchor_runs(msg: Id, bi: usize, offset: usize, runs: &[TextRun]) -> Option<Vec<TextRun>> {
        mention::anchor_runs(msg, bi, offset, runs)
    }
    fn hovered_runs(msg: Id, bi: usize, seed: u64, ranges: &[Range<usize>], targets: &[ClickTarget], runs: &[TextRun]) -> Option<Vec<TextRun>> {
        mention::hovered_runs(msg, bi, seed, ranges, targets, runs)
    }
    fn on_hover(msg: Id, bi: usize, seed: u64, ranges: &[Range<usize>], targets: &[ClickTarget], ix: Option<usize>, window: &mut Window) {
        mention::on_hover(msg, bi, seed, ranges, targets, ix, window)
    }
    fn leave(msg: Id, bi: usize, seed: Option<u64>, scope: Range<usize>, window: &mut Window) {
        mention::leave(msg, bi, seed, scope, window)
    }
    fn mention_click(entity: &Entity<Self>, m: &Mention, window: &mut Window, cx: &mut App) {
        mention::click(entity, m, window, cx)
    }
    fn rich_context_menu(entity: &Entity<Self>, msg: Id, bi: usize, pos: Point<Pixels>, window: &mut Window, cx: &mut App) {
        if let Some(u) = mention::hovered_user(msg, bi, 0) {
            cx.stop_propagation();
            let g = entity.read(cx).sel.guild;
            crate::ui::user_menu::open(Id(u), g, pos, window);
        } else if let Some((role, id)) = mention::hovered_tag(msg, bi, 0) {
            let g = entity.read(cx).sel.guild;
            let target = match (role, g) {
                (true, Some(guild)) => Some(crate::ui::extra_menus::Target::RoleMention { guild, role: id }),
                (false, _) => Some(crate::ui::extra_menus::Target::ChannelMention(Id(id))),
                _ => None,
            };
            if let Some(t) = target {
                cx.stop_propagation();
                crate::ui::extra_menus::open(t, pos, window);
            }
        } else if let Some(url) = mention::hovered_link(msg, bi, 0) {
            if let Some((_, name)) = crate::markdown::attachment_link(&url) {
                cx.stop_propagation();
                let t = crate::ui::extra_menus::Target::AttachmentLink { url: url.clone(), name: name.to_owned().into() };
                crate::ui::extra_menus::open(t, pos, window);
                return;
            }
            panels::set_menu_link(url);
        }
    }
    fn rich_with_emoji(entity: &Entity<Self>, msg: Id, bi: usize, t: &RichText, k: f32) -> AnyElement {
        message_ext::rich_with_emoji_scaled(entity, msg, bi, t, k)
    }
    fn reveal_spoiler(&mut self, msg: Id, spoiler: usize, cx: &mut Context<Self>) {
        PhoenixApp::reveal_spoiler(self, msg, spoiler, cx)
    }
    fn leave_guard(id: gpui::ElementId, msg: Id, bi: usize, seed: Option<u64>, scope: Range<usize>, child: AnyElement) -> gpui::Stateful<gpui::Div> {
        mention::leave_guard(id, msg, bi, seed, scope, child)
    }
    fn inline_attachments() -> bool {
        crate::ui::settings::effects::inline_attachments()
    }
    fn sticker_wrap(entity: &Entity<Self>, key: SharedString, id: u64, name: SharedString, format: StickerFormat, el: AnyElement) -> AnyElement {
        sticker_popout::wrap(entity, key, id, name, format, el)
    }
    fn set_menu_item(t: MenuItemTarget) {
        panels::set_menu_item(t)
    }
    fn set_menu_media(url: SharedString) {
        panels::set_menu_media(url)
    }
    fn alt_description(a: &Attachment, hidden_spoiler: bool) -> Option<SharedString> {
        alt_text::description(a, hidden_spoiler)
    }
    fn alt_badge(key: SharedString, text: SharedString) -> AnyElement {
        alt_text::badge(key, text)
    }
    fn alt_video_badge(key: SharedString, text: SharedString, controls_group: SharedString) -> AnyElement {
        alt_text::video_badge(key, text, controls_group)
    }
    fn media_bar(a: &Attachment, group: SharedString, width: f32, visual: bool) -> Option<AnyElement> {
        media_actions::bar(a, group, width, visual)
    }
    fn video_group(url: &str) -> SharedString {
        attach::video_group(url)
    }
    fn video_card(a: &Attachment, size: (f32, f32), cx: &App) -> AnyElement {
        attach::video_card(a, size, cx)
    }
    fn audio_card(a: &Attachment, cx: &App) -> AnyElement {
        attach::audio_card(a, cx)
    }
    fn file_card(a: &Attachment) -> AnyElement {
        attach::file_card(a)
    }
    fn video_embed_actions(url: SharedString, stream: Option<SharedString>) -> AnyElement {
        attach::video_embed_actions(url, stream)
    }
    fn stream_open_button(url: SharedString) -> AnyElement {
        attach::stream_open_button(url)
    }
    fn text_previewable(name: &str) -> bool {
        plaintext::previewable(name)
    }
    fn text_preview(a: &Attachment, cx: &App) -> Option<AnyElement> {
        plaintext::render(a, cx)
    }
    fn mosaic(items: &[&Attachment], cx: &App) -> AnyElement {
        mosaic::render(items, cx)
    }
    fn gif_favorite(id: SharedString, gif: NewFavoriteGif, group: SharedString, cx: &App) -> gpui::Stateful<gpui::Div> {
        gif_favorite::in_media(id, gif, group, cx)
    }
}

impl phoenix_chat_ui::intro::IntroHost for PhoenixApp {
    fn intro_welcome(&self, entity: &gpui::Entity<Self>, ch: Id) -> Option<gpui::Div> {
        super::welcome::render(self, entity, ch)
    }
    fn intro_is_group(&self, ch: Id) -> bool {
        crate::ui::dm_profile_panel::is_group_dm(self, ch)
    }
    fn intro_group_avatar(&self, ch: Id, size: f32, ring: Hsla) -> AnyElement {
        crate::ui::group_dm::group_avatar(self, ch, size, ring)
    }
    fn intro_is_thread(&self, ch: Id) -> bool {
        self.nav.thread_parent(ch).is_some()
    }
    fn intro_channel_icon(kind: crate::model::ChannelKind) -> crate::assets::Icon {
        crate::ui::sidebar::channel_icon(kind)
    }
    fn intro_is_friend(&self, user: Id) -> bool {
        self.nav.relationship(user).is_some_and(|r| r.kind == crate::ui::home::data::RelationshipKind::Friend)
    }
    fn intro_open_mutual(&mut self, user: Id, cx: &mut Context<Self>) {
        self.open_profile_modal_at(user, crate::ui::profile::TAB_SERVERS, cx)
    }
    fn intro_add_to_group(&mut self, ch: Id, cx: &mut Context<Self>) {
        self.open_add_to_dm(ch, cx)
    }
    fn intro_edit_group(&mut self, ch: Id, cx: &mut Context<Self>) {
        self.open_edit_group(ch, cx)
    }
    fn intro_toggle_friend(&mut self, user: Id, is_friend: bool, cx: &mut Context<Self>) {
        if is_friend {
            self.confirm_remove_friend(user, cx)
        } else {
            self.relationship_action(user, crate::ui::home::data::RelAction::Accept, cx)
        }
    }
    fn intro_block(&mut self, user: Id, cx: &mut Context<Self>) {
        self.confirm_block(user, cx)
    }
}

impl phoenix_chat_ui::header::ChatHeaderHost for PhoenixApp {
    fn hdr_channel_name(&self, ch: &crate::model::Channel) -> SharedString {
        crate::ui::dm_profile_panel::channel_name(self, ch)
    }
    fn hdr_nav_thread_parent(&self, ch: Id) -> Option<Id> {
        self.nav.thread_parent(ch)
    }
    fn hdr_locked(&self, ch: Id) -> bool {
        self.nav.extras.get(&ch).is_some_and(|e| e.locked)
    }
    fn hdr_is_rules(&self, ch: &crate::model::Channel) -> bool {
        crate::ui::sidebar::is_rules_channel(self, ch)
    }
    fn hdr_icon_override(kind: crate::model::ChannelKind, rules: bool, locked: bool) -> Option<&'static str> {
        crate::ui::sidebar::channel_icon_override(kind, rules, locked)
    }
    fn hdr_cross_dm(&self) -> bool {
        crate::ui::search::cross_dm(self)
    }
    fn hdr_peer_in_voice(&self) -> bool {
        crate::ui::dm_profile_panel::peer(self).is_some_and(|uid| {
            !crate::ui::voice_panel::flags(uid).undiscoverable && self.channels.values().any(|ch| ch.guild.is_some() && ch.voice_users.contains(&uid))
        })
    }
    fn hdr_topic_preview(&self, topic: &SharedString) -> SharedString {
        super::reply_preview_text(self, topic)
    }
    fn hdr_pins_open(&self) -> bool {
        self.chat.pins.is_some()
    }
    fn hdr_show_members(&self) -> bool {
        self.view.show_members
    }
    fn hdr_toggle_members(&mut self) {
        self.view.show_members = !self.view.show_members;
    }
    fn hdr_select_channel(&mut self, ch: Id, cx: &mut Context<Self>) {
        PhoenixApp::select_channel(self, ch, cx)
    }
    fn hdr_ring_call(&mut self, ch: Id, cx: &mut Context<Self>) {
        self.blocked_write(crate::actions::guard::GuardedWrite::ring_call(ch.0), cx);
    }
    fn hdr_toggle_pins(&mut self, cx: &mut Context<Self>) {
        PhoenixApp::toggle_pins(self, cx)
    }
    fn hdr_add_to_dm(&mut self, ch: Id, cx: &mut Context<Self>) {
        self.open_add_to_dm(ch, cx)
    }
    fn hdr_toggle_threads(&mut self, cx: &mut Context<Self>) {
        self.toggle_threads_popout(cx)
    }
    fn hdr_open_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        crate::ui::search::open(self, window, cx)
    }
    fn hdr_follow_button(ch: Id) -> AnyElement {
        gpui::IntoElement::into_any_element(crate::ui::forum::follow_button(ch))
    }
    fn hdr_dm_profile_fits() -> bool {
        crate::ui::title_bar::dm_profile_fits(crate::ui::title_bar::viewport_w_css())
    }
    fn hdr_header_button(id: &'static str, path: SharedString, selected: bool, label: SharedString) -> gpui::Stateful<gpui::Div> {
        crate::ui::states::header_button(id, path, selected, label)
    }
    fn hdr_button_disabled(id: &'static str, path: SharedString, label: SharedString) -> gpui::Stateful<gpui::Div> {
        crate::ui::states::header_button_disabled(id, path, label)
    }
    fn hdr_channel_menu(ch: Id, pos: Point<Pixels>, window: &mut Window) {
        crate::ui::nav_menus::open(crate::ui::nav_menus::Target::ChannelHeader(ch), pos, window)
    }
    fn hdr_bell_open() -> bool {
        crate::ui::nav_menus::is_bell_open()
    }
    fn hdr_toggle_bell(ch: Id, pos: Point<Pixels>, window: &mut Window) {
        crate::ui::nav_menus::toggle_bell(ch, pos, window)
    }
    fn hdr_thread_menu(thread: Id, pos: Point<Pixels>, window: &mut Window) {
        crate::ui::thread_menu::open(thread, pos, window)
    }
    fn hdr_note_pin_button(bounds: gpui::Bounds<Pixels>, viewport: gpui::Size<Pixels>) {
        crate::ui::inbox::note_pin_button(bounds, viewport)
    }
    fn hdr_close_call_chat(ch: Id) {
        crate::ui::call_view::set_chat_open(ch, false);
    }
}
