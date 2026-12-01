use std::ops::Range;

use gpui::{AnyElement, App, Context, Entity, FontWeight, Hsla, SharedString, TextRun, Window};
use phoenix_api::rest::frecency::NewFavoriteGif;
use phoenix_chat_ui::host::ChatHost;
use phoenix_chat_ui::panels::MenuItemTarget;

use super::{alt_text, attach, gif_favorite, media_actions, mention, mosaic, panels, plaintext, sticker_popout};
use crate::app::PhoenixApp;
use crate::media::StickerFormat;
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
