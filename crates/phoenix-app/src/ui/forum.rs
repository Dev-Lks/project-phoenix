use crate::theme::z;
use gpui::{AnyElement, Context, FontWeight, ParentElement, SharedString, Window, div, prelude::*, px};
use gpui_component::input::{InputState, TextareaState};

use crate::{
    app::PhoenixApp,
    assets::Icon,
    commands::{
        ParityReply, ParityRequest,
        state::{ForumCompose, ForumSort},
    },
    model::{Id, ThreadRef},
    theme::{c, generated::idx, tok},
};
pub use phoenix_backend::file_types::{is_gif};

pub use phoenix_forum_ui::cards::*;
pub use phoenix_forum_ui::forum_kit::*;
pub use phoenix_forum_ui::view::{ForumViewHost, guidelines_modal, list_scroll, render, search_input, set_search_input};

pub fn apply_defaults(v: &mut crate::commands::state::ForumView, d: &crate::commands::ForumSettings) {
    v.sort = if d.sort_created { ForumSort::Created } else { ForumSort::Recent };
    v.gallery = d.gallery;
    v.match_all = d.match_all;
}

pub fn open_by_id(app: &mut PhoenixApp, thread: Id, cx: &mut Context<PhoenixApp>) {
    if app.channels.contains_key(&thread) {
        app.select_channel(thread, cx);
        return;
    }
    if app.nav.find_thread(thread).is_some() {
        app.select_thread(thread, cx);
        return;
    }
    app.parity_request(ParityRequest::FetchThread { id: thread }, cx, move |a, r, cx| {
        if let Ok(ParityReply::Thread(ch)) = r {
            a.channels.entry(thread).or_insert(ch);
            a.select_channel(thread, cx);
        }
    });
}

pub fn is_op(app: &PhoenixApp, channel: Id, author: Id) -> bool {
    let Some(forum) = app
        .channels
        .get(&channel)
        .and_then(|ch| ch.parent)
        .or_else(|| app.nav.find_thread(channel).and_then(|t| t.parent))
        .or_else(|| open_forum(app))
    else {
        return false;
    };
    app.parity
        .forums
        .get(&forum)
        .and_then(|v| v.posts.iter().chain(v.archived.iter()).find(|p| p.thread == channel))
        .is_some_and(|p| p.owner == Some(author))
}

pub fn follow_button(channel: Id) -> gpui::Stateful<gpui::Div> {
    div().id("announcement-follow").flex_none().py(z(4.)).px(z(8.)).mr(z(8.)).on_click(move |_, w, _| crate::ui::modals::follow::open(channel, w)).child(
        div()
            .h(z(32.))
            .px(z(12.))
            .rounded(z(8.))
            .bg(c(tok(idx::CONTROL_SECONDARY_BACKGROUND_DEFAULT)))
            .border_1()
            .border_color(c(tok(idx::CONTROL_SECONDARY_BORDER_DEFAULT)))
            .hover(|s| s.bg(c(tok(idx::CONTROL_SECONDARY_BACKGROUND_HOVER))))
            .cursor_pointer()
            .flex()
            .items_center()
            .text_size(z(14.))
            .line_height(z(18.))
            .font_weight(FontWeight::MEDIUM)
            .text_color(c(tok(idx::CONTROL_SECONDARY_TEXT_DEFAULT)))
            .child(crate::t!("forum.follow")),
    )
}

const FORUM_AUTO_RETRIES: u32 = 3;
pub(crate) const MAX_POST_FILES: usize = 10;

pub(crate) fn add_files(files: &mut Vec<crate::commands::PostFile>, picked: Vec<std::path::PathBuf>) {
    for p in picked {
        if files.len() >= MAX_POST_FILES {
            break;
        }
        if !files.iter().any(|f| f.path == p) {
            files.push(crate::commands::PostFile::new(p));
        }
    }
}

fn compose_body(app: &PhoenixApp, forum: Id) -> Option<gpui::Entity<TextareaState>> {
    app.parity.forums.get(&forum)?.compose.as_ref().map(|c| c.body.clone())
}

pub fn focus_compose_body(app: &mut PhoenixApp, forum: Id, window: &mut Window, cx: &mut Context<PhoenixApp>) {
    if let Some(b) = compose_body(app, forum) {
        b.update(cx, |s, cx| s.focus(window, cx));
    }
}

pub fn insert_compose_body(app: &mut PhoenixApp, forum: Id, text: String, window: &mut Window, cx: &mut Context<PhoenixApp>) {
    if let Some(b) = compose_body(app, forum) {
        b.update(cx, |s, cx| s.insert(text, window, cx));
    }
    cx.notify();
}

impl PhoenixApp {
    pub(crate) fn forums_after_resync(&mut self) {
        for v in self.parity.forums.values_mut() {
            v.generation += 1;
            v.loading = false;
            v.loaded = false;
            v.archived_loading = false;
            v.archived_loaded = false;
            v.archived_more = false;
            v.error = None;
            v.failures = 0;
        }
    }
}

impl ForumViewHost for PhoenixApp {
    fn load_forum(&mut self, forum: Id, fresh: bool, cx: &mut Context<Self>) {
        let defaults = self.backend.forum_settings(forum);
        let v = self.parity.forums.entry(forum).or_default();
        if !v.defaults_applied {
            v.defaults_applied = true;
            if let Some(d) = defaults {
                apply_defaults(v, &d);
            }
        }
        if v.loading {
            return;
        }
        v.loading = true;
        v.error = None;
        if fresh {
            v.posts.clear();
            v.archived.clear();
            v.archived_more = false;
            v.archived_loaded = false;
        }
        let generation = v.generation;
        let req = ParityRequest::ForumPosts {
            forum,
            tags: v.tags.clone(),
            offset: v.posts.len() as u32,
            by_creation: v.sort == ForumSort::Created,
            archived: false,
            match_all: v.match_all,
        };
        self.parity_request(req, cx, move |a, res, cx| {
            let waiting_for_session = a.login.busy;
            let v = a.parity.forums.entry(forum).or_default();
            if v.generation != generation {
                return;
            }
            if res.is_err() && waiting_for_session {
                return;
            }
            v.loading = false;
            v.loaded = true;
            match res {
                Ok(ParityReply::ForumPosts { posts, has_more }) => {
                    v.failures = 0;
                    let got = !posts.is_empty();
                    v.posts.extend(posts);
                    v.has_more = has_more;
                    if has_more && got {
                        a.load_forum(forum, false, cx);
                    } else {
                        a.load_archived(forum, cx);
                    }
                }
                Ok(_) => {}
                Err(e) => {
                    v.failures += 1;
                    v.error = Some(crate::t!("forum.load_failed", e = e.0.clone()).to_string().into());
                    let n = v.failures;
                    a.parity_toast(crate::t!("forum.load_failed", e = e.0).to_string(), cx);
                    if n <= FORUM_AUTO_RETRIES {
                        let delay = std::time::Duration::from_secs(1 << n);
                        cx.spawn(async move |this, cx| {
                            cx.background_executor().timer(delay).await;
                            let _ = this.update(cx, |a, cx| {
                                let still = a.parity.forums.get(&forum).is_some_and(|v| v.error.is_some() && !v.loading);
                                if still && a.sel.channel == Some(forum) {
                                    a.load_forum(forum, true, cx);
                                }
                            });
                        })
                        .detach();
                    }
                }
            }
        });
    }

    fn load_archived(&mut self, forum: Id, cx: &mut Context<Self>) {
        let v = self.parity.forums.entry(forum).or_default();
        if v.archived_loading || (v.archived_loaded && !v.archived_more) {
            return;
        }
        v.archived_loading = true;
        let generation = v.generation;
        let req = ParityRequest::ForumPosts {
            forum,
            tags: v.tags.clone(),
            offset: v.archived.len() as u32,
            by_creation: v.sort == ForumSort::Created,
            archived: true,
            match_all: v.match_all,
        };
        self.parity_request(req, cx, move |a, res, cx| {
            let v = a.parity.forums.entry(forum).or_default();
            if v.generation != generation {
                return;
            }
            v.archived_loading = false;
            v.archived_loaded = true;
            if let Ok(ParityReply::ForumPosts { posts, has_more }) = res {
                v.archived_more = has_more && !posts.is_empty();
                v.archived.extend(posts);
            }
            cx.notify();
        });
    }

    fn toggle_forum_tag(&mut self, forum: Id, tag: Id, cx: &mut Context<Self>) {
        let v = self.parity.forums.entry(forum).or_default();
        if let Some(i) = v.tags.iter().position(|t| *t == tag) {
            v.tags.remove(i);
        } else {
            v.tags.push(tag);
        }
        self.load_forum(forum, true, cx);
        cx.notify();
    }

    fn set_forum_sort(&mut self, forum: Id, sort: ForumSort, cx: &mut Context<Self>) {
        let v = self.parity.forums.entry(forum).or_default();
        v.sort = sort;
        v.sort_menu = false;
        self.load_forum(forum, true, cx);
        cx.notify();
    }

    fn set_forum_layout(&mut self, forum: Id, gallery: bool, cx: &mut Context<Self>) {
        let v = self.parity.forums.entry(forum).or_default();
        v.gallery = gallery;
        v.sort_menu = false;
        cx.notify();
    }

    fn set_forum_match(&mut self, forum: Id, all: bool, cx: &mut Context<Self>) {
        let v = self.parity.forums.entry(forum).or_default();
        v.sort_menu = false;
        if v.match_all == all {
            cx.notify();
            return;
        }
        v.match_all = all;
        let reload = !v.tags.is_empty();
        if reload {
            self.load_forum(forum, true, cx);
        }
        cx.notify();
    }

    fn reset_forum_view(&mut self, forum: Id, cx: &mut Context<Self>) {
        let d = self.backend.forum_settings(forum).unwrap_or_default();
        let v = self.parity.forums.entry(forum).or_default();
        let (sort, all) = (v.sort, v.match_all);
        apply_defaults(v, &d);
        v.sort_menu = false;
        if v.sort != sort || (v.match_all != all && !v.tags.is_empty()) {
            self.load_forum(forum, true, cx);
        }
        cx.notify();
    }

    fn clear_forum_tags(&mut self, forum: Id, cx: &mut Context<Self>) {
        let v = self.parity.forums.entry(forum).or_default();
        v.tags_popout = false;
        if v.tags.is_empty() {
            cx.notify();
            return;
        }
        v.tags.clear();
        self.load_forum(forum, true, cx);
        cx.notify();
    }

    fn pick_compose_files(&mut self, forum: Id, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(gpui::PathPromptOptions { files: true, directories: false, multiple: true, prompt: None });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = rx.await {
                let _ = this.update(cx, |a, cx| {
                    if let Some(cmp) = a.parity.forums.get_mut(&forum).and_then(|v| v.compose.as_mut()) {
                        add_files(&mut cmp.files, paths);
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }

    fn toggle_compose_tag_menu(&mut self, forum: Id, window: &mut Window, cx: &mut Context<Self>) {
        let Some(comp) = self.parity.forums.get_mut(&forum).and_then(|v| v.compose.as_mut()) else { return };
        if comp.tag_menu.take().is_none() {
            let input = cx.new(|cx| InputState::new(window, cx).placeholder(crate::t!("forum.find_tag")));
            input.update(cx, |s, cx| s.focus(window, cx));
            let sub = cx.subscribe(&input, |_: &mut PhoenixApp, _, ev: &gpui_component::input::InputEvent, cx| {
                if let gpui_component::input::InputEvent::Change = ev {
                    cx.notify();
                }
            });
            comp.tag_menu = Some((input, sub));
        }
        cx.notify();
    }

    fn toggle_post_spoiler(&mut self, forum: Id, ix: usize, cx: &mut Context<Self>) {
        let Some(cmp) = self.parity.forums.get_mut(&forum).and_then(|v| v.compose.as_mut()) else { return };
        let Some(f) = cmp.files.get_mut(ix) else { return };
        f.spoiler = !f.spoiler;
        let path = f.path.clone();
        if f.spoiler && !cmp.blurred.contains_key(&path) && crate::ui::file_pick::accepts(&path, &crate::ui::file_pick::IMAGES) {
            let read = path.clone();
            let task = cx.background_spawn(async move { std::fs::read(&read).ok().and_then(|b| crate::ui::chat::spoiler::blurred_image(&b)) });
            cx.spawn(async move |this, cx| {
                let Some(img) = task.await else { return };
                let _ = this.update(cx, |a, cx| {
                    if let Some(cmp) = a.parity.forums.get_mut(&forum).and_then(|v| v.compose.as_mut()) {
                        cmp.blurred.insert(path, img);
                    }
                    cx.notify();
                });
            })
            .detach();
        }
        cx.notify();
    }

    fn edit_post_file(&mut self, forum: Id, ix: usize, cx: &mut Context<Self>) {
        use crate::ui::modals::{Field, Form, Modal};
        let Some(f) = self.parity.forums.get(&forum).and_then(|v| v.compose.as_ref()).and_then(|c| c.files.get(ix)).cloned() else { return };
        let name = f.filename();
        let preview = crate::ui::chat::state::is_image_name(&name).and_then(|fmt| {
            let bytes = std::fs::read(&f.path).ok()?;
            let (w, h) = image::ImageReader::new(std::io::Cursor::new(bytes.as_slice())).with_guessed_format().ok()?.into_dimensions().ok()?;
            Some((gpui::ImageSource::from(std::sync::Arc::new(gpui::Image::from_bytes(fmt, bytes))), w, h))
        });
        let path = f.path.clone();
        crate::actions::open_modal(
            Modal::Form(Form {
                title: crate::t!("upload.modify"),
                subtitle: None,
                fields: vec![
                    Field::new(crate::t!("upload.filename"), "".into(), name),
                    Field::new(crate::t!("upload.description"), crate::t!("upload.description_ph"), f.description.clone()).rows(3).max_len(1024),
                ],
                choices: Vec::new(),
                choice: None,
                check: Some((crate::t!("upload.mark_spoiler"), f.spoiler)),
                submit: crate::t!("upload.save"),
                danger: false,
                preview,
                width: 480.,
                on_submit: std::rc::Rc::new(move |a: &mut PhoenixApp, v: Vec<String>, _, cx: &mut Context<PhoenixApp>| {
                    let mut v = v.into_iter();
                    let (name, description, spoiler) = (v.next().unwrap_or_default(), v.next().unwrap_or_default(), v.next().is_some_and(|s| s == "1"));
                    let mut toggle = None;
                    if let Some(cmp) = a.parity.forums.get_mut(&forum).and_then(|v| v.compose.as_mut())
                        && let Some((i, u)) = cmp.files.iter_mut().enumerate().find(|(_, u)| u.path == path)
                    {
                        if !name.trim().is_empty() {
                            u.name = Some(name.trim().to_string());
                        }
                        u.description = description.trim().to_string();
                        if u.spoiler != spoiler {
                            toggle = Some(i);
                        }
                    }
                    if let Some(i) = toggle {
                        a.toggle_post_spoiler(forum, i, cx);
                    }
                    cx.notify();
                }),
            }),
            None,
        );
        cx.notify();
    }

    fn submit_post(&mut self, forum: Id, cx: &mut Context<Self>) {
        let Some(comp) = self.parity.forums.get_mut(&forum).and_then(|v| v.compose.as_mut()) else { return };
        let title = comp.title.read(cx).value().trim().to_owned();
        let content = comp.body.read(cx).value().trim().to_owned();
        let files = comp.files.clone();
        if title.is_empty() || (content.is_empty() && files.is_empty()) {
            comp.error = Some(crate::t!("forum.needs_title"));
            cx.notify();
            return;
        }
        let tags = comp.tags.clone();
        if !self.backend.forum_settings(forum).unwrap_or_default().can_post(&tags) {
            if let Some(comp) = self.parity.forums.get_mut(&forum).and_then(|v| v.compose.as_mut()) {
                comp.error = Some(crate::t!("forum.needs_tag"));
            }
            cx.notify();
            return;
        }
        let Some(comp) = self.parity.forums.get_mut(&forum).and_then(|v| v.compose.as_mut()) else { return };
        comp.sending = true;
        self.parity_request(ParityRequest::CreatePost { forum, title: title.clone(), content, tags, files }, cx, move |a, res, cx| {
            match res {
                Ok(ParityReply::Channel(t)) => {
                    crate::ui::chat::composer::note_sent(forum);
                    if let Some(v) = a.parity.forums.get_mut(&forum) {
                        v.compose = None;
                    }
                    a.load_forum(forum, true, cx);
                    a.parity.forum_open_thread = Some(ThreadRef { id: t, name: title.into(), message_count: 0 });
                }
                Ok(_) => {}
                Err(e) => {
                    if let Some(comp) = a.parity.forums.get_mut(&forum).and_then(|v| v.compose.as_mut()) {
                        comp.sending = false;
                        comp.error = Some(e.0.into());
                    }
                }
            }
        });
        cx.notify();
    }

    fn forums(&self) -> &std::collections::HashMap<Id, crate::commands::state::ForumView> {
        &self.parity.forums
    }

    fn forums_mut(&mut self) -> &mut std::collections::HashMap<Id, crate::commands::state::ForumView> {
        &mut self.parity.forums
    }

    fn request_forum_compose(&mut self, forum: Id) {
        self.parity.forum_compose_request = Some(forum);
    }

    fn markdown(&self, text: &str) -> AnyElement {
        crate::ui::components::markdown(self, text)
    }

    fn markdown_body_sm(&self, text: &str) -> AnyElement {
        crate::ui::components::markdown_body_sm(self, text)
    }

    fn slowmode_label(&self, forum: Id) -> Option<SharedString> {
        crate::ui::chat::composer::slowmode_label(self, forum)
    }

    fn slowmode_secs(&self, forum: Id) -> Option<u32> {
        self.nav.extras.get(&forum).map(|e| e.slowmode)
    }

    fn cooldown_left(&self, forum: Id) -> u64 {
        crate::ui::chat::composer::cooldown_left(self, forum)
    }

    fn emoji_picker_open(&self, forum: Id, cx: &gpui::App) -> bool {
        matches!(crate::ui::pickers::open_tab(cx), Some((_, crate::ui::pickers::EmojiTarget::ForumPost(f))) if f == forum)
    }

    fn composer_button(id: &'static str, icon: Icon, glyph: f32, hover_bg: bool, active: bool) -> gpui::Stateful<gpui::Div> {
        crate::ui::states::composer_button_full(id, icon, glyph, hover_bg, active)
    }

    fn edit_forum_guidelines(&mut self, forum: Id, cx: &mut Context<Self>) {
        self.open_channel_settings(forum, cx);
    }

    fn toggle_emoji_picker(&mut self, forum: Id, window: &mut Window, cx: &mut Context<Self>) {
        crate::ui::pickers::toggle(self, crate::ui::pickers::Tab::Emoji, crate::ui::pickers::EmojiTarget::ForumPost(forum), window, cx);
    }
}

pub fn prepare(app: &mut PhoenixApp, window: &mut Window, cx: &mut Context<PhoenixApp>) {
    if let Some(t) = app.parity.forum_open_thread.take() {
        app.open_thread(t, window, cx);
    }
    let Some(forum) = open_forum(app) else { return };
    if search_input(forum).is_none() {
        let input = cx.new(|cx| InputState::new(window, cx).placeholder(crate::t!("forum.search")));
        cx.subscribe(&input, move |a: &mut PhoenixApp, _, ev: &gpui_component::input::InputEvent, cx| match ev {
            gpui_component::input::InputEvent::Change => cx.notify(),
            gpui_component::input::InputEvent::PressEnter { shift: true, .. } => {
                a.parity.forum_compose_request = Some(forum);
                cx.notify();
            }
            _ => {}
        })
        .detach();
        set_search_input(forum, input);
    }
    if let Some(i) = search_input(forum) {
        crate::ui::locale_inputs::keep_placeholder(&i, "forum.search", window, cx);
    }
    let v = app.parity.forums.entry(forum).or_default();
    if !v.loaded && !v.loading {
        app.load_forum(forum, true, cx);
    }
    let (off, max) = { let h = list_scroll(); (h.offset().y, h.max_offset().y) };
    let v = app.parity.forums.entry(forum).or_default();
    if v.archived_more && !v.archived_loading && max > px(0.) && -off > max - px(600.) {
        app.load_archived(forum, cx);
    }
    if app.parity.forum_compose_request == Some(forum) {
        app.parity.forum_compose_request = None;
        let title = cx.new(|cx| InputState::new(window, cx).placeholder(crate::t!("forum.post_title")));
        let body = cx.new(|cx| TextareaState::new(window, cx).auto_grow(4, 12).placeholder(crate::t!("forum.type_message")));
        let query = search_input(forum).map(|i| i.read(cx).value().to_string()).unwrap_or_default();
        title.update(cx, |s, cx| {
            if !query.trim().is_empty() {
                s.set_value(query.trim().to_string(), window, cx);
            }
            s.focus(window, cx)
        });
        let v = app.parity.forums.entry(forum).or_default();
        v.compose = Some(ForumCompose { title, body, tags: Vec::new(), files: Vec::new(), blurred: Default::default(), media_hover: false, sending: false, previewing: false, tag_menu: None, error: None });
        if !v.guidelines_seen {
            v.guidelines_seen = true;
            v.guidelines_open = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::AttachmentKind;

    #[test]
    fn tag_row_keeps_the_first_line_and_flags_the_rest() {
        let p = (100., 50., 0., false);
        let p = tag_row_step(p, 54., 180., 24.);
        let p = tag_row_step(p, 54., 260., 24.);
        assert_eq!(p, (100., 50., 160., false));
        let p = tag_row_step(p, 82., 150., 24.);
        assert_eq!(p, (100., 50., 160., true));
    }

    #[test]
    fn tag_search_is_a_subsequence_match() {
        assert!(fuzzy_match("", "annonces"));
        assert!(fuzzy_match("ane", "annonces"));
        assert!(!fuzzy_match("zz", "annonces"));
    }

    #[test]
    fn post_slowmode_tooltip_uses_the_post_strings() {
        let tip = crate::ui::chat::composer::slowmode_tip_in(90, true);
        if crate::i18n::locale() == "fr" {
            assert!(tip.contains("créer un post"));
            assert!(tip.ends_with("1\u{a0}minute et 30\u{a0}secondes"));
        } else {
            assert_eq!(tip, "Slowmode is enabled. Members can create one post every 1 minute 30 seconds");
        }
    }

    #[test]
    fn relative_times() {
        assert_eq!(ago(1000, 1000), "now");
        assert_eq!(ago(4000, 400), "1h ago");
        assert_eq!(ago(200_000, 0), "2d ago");
    }

    #[test]
    fn preview_strips_block_markdown() {
        assert_eq!(preview_text("-# oui je vais\n> en cours"), "oui je vais en cours");
    }

    #[test]
    fn snowflake_seconds() {
        assert_eq!(snowflake_time(Id(175928847299117063)), 1462015105);
    }

    #[test]
    fn edit_tags_toggles_up_to_five() {
        assert_eq!(toggle_tag(&[Id(1), Id(2)], Id(1)), vec![Id(2)]);
        assert_eq!(toggle_tag(&[Id(1)], Id(3)), vec![Id(1), Id(3)]);
        let full: Vec<Id> = (1..=5).map(Id).collect();
        assert_eq!(toggle_tag(&full, Id(9)), full);
    }

    #[test]
    fn forum_defaults_follow_the_channel() {
        let raw = r#"{"id":"1","type":15,"flags":16,"default_sort_order":1,"default_forum_layout":2,"default_tag_setting":"match_all","default_reaction_emoji":{"emoji_id":null,"emoji_name":"✅"},"topic":"Règles"}"#;
        let ch: phoenix_api::models::Channel = serde_json::from_str(raw).unwrap();
        let d = crate::commands::ForumSettings::from_channel(&ch);
        assert!(d.sort_created && d.gallery && d.require_tag && d.match_all);
        assert_eq!(d.reaction, Some((None, "✅".to_owned())));
        assert_eq!(d.guidelines.as_deref(), Some("Règles"));
        assert!(!d.can_post(&[]));
        assert!(d.can_post(&[Id(3)]));
        let mut v = crate::commands::state::ForumView::default();
        apply_defaults(&mut v, &d);
        assert_eq!(v.sort, ForumSort::Created);
        assert!(v.gallery && v.match_all);
        let plain: phoenix_api::models::Channel = serde_json::from_str(r#"{"id":"2","type":15,"default_reaction_emoji":{"emoji_id":null,"emoji_name":null}}"#).unwrap();
        let d = crate::commands::ForumSettings::from_channel(&plain);
        assert_eq!(d, crate::commands::ForumSettings::default());
    }

    #[test]
    fn gallery_grid_matches_the_client_masonry() {
        assert_eq!(grid_columns(300.), (1, 252.));
        assert_eq!(grid_columns(939.), (2, 437.5));
        let (n, w) = grid_columns(1200.);
        assert_eq!(n, 3);
        assert!((w - 373.333).abs() < 0.01);
        assert_eq!(grid_media_size(437.5, THREE_BY_TWO), (411.5, 275.));
        assert_eq!(grid_media_size(437.5, SIXTEEN_BY_NINE), (411.5, 232.));
    }

    #[test]
    fn media_mosaic_follows_the_client_layout() {
        assert_eq!(mosaic(1, 400., 300.), vec![(0., 0., 400., 300.)]);
        assert_eq!(mosaic(2, 401., 300.), vec![(0., 0., 199., 300.), (203., 0., 199., 300.)]);
        assert_eq!(mosaic(3, 400., 301.)[2], (202., 153., 198., 149.));
        let four = mosaic(6, 400., 300.);
        assert_eq!(four.len(), 4);
        assert_eq!(four[1], (0., 152., 198., 148.));
    }

    #[test]
    fn gif_badge_follows_the_file_type() {
        let a = |name: &str, url: &str, kind| crate::model::Attachment { filename: name.to_string().into(), url: url.to_string().into(), kind, ..Default::default() };
        assert!(is_gif(&a("cat.GIF", "https://cdn.discordapp.com/x", AttachmentKind::Image)));
        assert!(is_gif(&a("", "https://cdn.discordapp.com/a/b.gif?size=1024", AttachmentKind::Image)));
        assert!(!is_gif(&a("cat.png", "https://cdn.discordapp.com/a/b.png", AttachmentKind::Image)));
        assert!(!is_gif(&a("clip.gif", "https://cdn.discordapp.com/a/clip.gif", AttachmentKind::Video)));
    }
}
