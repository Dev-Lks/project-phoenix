use std::ops::Range;

use gpui::{AnyElement, App, Context, Entity, FontWeight, Hsla, Pixels, Point, SharedString, TextRun, Window};
use phoenix_api::rest::frecency::NewFavoriteGif;
use phoenix_backend::state::lists::ListsSlice;
use phoenix_host::AppHost;
use phoenix_media::StickerFormat;
use phoenix_model::{Attachment, Id, User};
use phoenix_text::markdown::Mention;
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
    fn hovered_runs(msg: Id, bi: usize, seed: u64, ranges: &[Range<usize>], targets: &[ClickTarget], runs: &[TextRun]) -> Option<Vec<TextRun>>;
    fn on_hover(msg: Id, bi: usize, seed: u64, ranges: &[Range<usize>], targets: &[ClickTarget], ix: Option<usize>, window: &mut Window);
    fn leave(msg: Id, bi: usize, seed: Option<u64>, scope: Range<usize>, window: &mut Window);
    fn mention_click(entity: &Entity<Self>, m: &Mention, window: &mut Window, cx: &mut App);
    fn rich_context_menu(entity: &Entity<Self>, msg: Id, bi: usize, pos: Point<Pixels>, window: &mut Window, cx: &mut App);
    fn rich_with_emoji(entity: &Entity<Self>, msg: Id, bi: usize, t: &RichText, k: f32) -> AnyElement;
    fn reveal_spoiler(&mut self, msg: Id, spoiler: usize, cx: &mut Context<Self>);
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

pub trait UnreadBarHost: AppHost {
    fn lists(&self) -> &ListsSlice;
    fn hides_muted(&self, guild: Id) -> bool;
    fn guild_channel_ids(&self, guild: Id) -> &[Id];
    fn cached_user(&self, id: Id) -> Option<&User>;
}
