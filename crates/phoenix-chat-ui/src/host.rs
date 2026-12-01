use std::ops::Range;

use gpui::{AnyElement, App, Context, Entity, FontWeight, Hsla, SharedString, TextRun, Window};
use phoenix_api::rest::frecency::NewFavoriteGif;
use phoenix_host::AppHost;
use phoenix_media::StickerFormat;
use phoenix_model::{Attachment, Id};
use phoenix_text::richtext::{ClickTarget, RBlock, RichText};

use crate::panels::MenuItemTarget;

pub trait ChatHost: AppHost {
    fn mono_font() -> &'static str;
    fn emoji_label(text: SharedString, font_px: f32) -> AnyElement;
    fn inline_rich(&self, src: &str, base: Hsla, links: bool, weight: FontWeight) -> RichText;
    fn parse_embed_blocks(&self, src: &str) -> Vec<RBlock>;
    fn format_time_full(ts: i64) -> SharedString;
    fn open_link(&mut self, shown: &str, url: &str, window: &mut Window, cx: &mut Context<Self>);
    fn link_tip(entity: &Entity<Self>, label: &str, url: &str, cx: &App) -> SharedString;

    fn anchor_at(ranges: &[Range<usize>], targets: &[ClickTarget], ix: usize) -> Option<(Range<usize>, SharedString)>;
    fn set_anchor(msg: Id, bi: usize, scope: Range<usize>, r: Option<Range<usize>>, window: &mut Window);
    fn anchor_runs(msg: Id, bi: usize, offset: usize, runs: &[TextRun]) -> Option<Vec<TextRun>>;
    fn leave_guard(id: gpui::ElementId, msg: Id, bi: usize, seed: Option<u64>, scope: Range<usize>, child: AnyElement) -> gpui::Stateful<gpui::Div>;

    fn inline_attachments() -> bool;
    fn sticker_wrap(entity: &Entity<Self>, key: SharedString, id: u64, name: SharedString, format: StickerFormat, el: AnyElement) -> AnyElement;
    fn set_menu_item(t: MenuItemTarget);
    fn set_menu_media(url: SharedString);
    fn alt_description(a: &Attachment, hidden_spoiler: bool) -> Option<SharedString>;
    fn alt_badge(key: SharedString, text: SharedString) -> AnyElement;
    fn alt_video_badge(key: SharedString, text: SharedString, controls_group: SharedString) -> AnyElement;
    fn media_bar(a: &Attachment, group: SharedString, width: f32, visual: bool) -> Option<AnyElement>;
    fn video_group(url: &str) -> SharedString;
    fn video_card(a: &Attachment, size: (f32, f32), cx: &App) -> AnyElement;
    fn audio_card(a: &Attachment, cx: &App) -> AnyElement;
    fn file_card(a: &Attachment) -> AnyElement;
    fn video_embed_actions(url: SharedString, stream: Option<SharedString>) -> AnyElement;
    fn stream_open_button(url: SharedString) -> AnyElement;
    fn text_previewable(name: &str) -> bool;
    fn text_preview(a: &Attachment, cx: &App) -> Option<AnyElement>;
    fn mosaic(items: &[&Attachment], cx: &App) -> AnyElement;
    fn gif_favorite(id: SharedString, gif: NewFavoriteGif, group: SharedString, cx: &App) -> gpui::Stateful<gpui::Div>;
}
