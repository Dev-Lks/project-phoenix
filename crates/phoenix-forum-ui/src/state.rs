use gpui::{Entity, SharedString};
use gpui_component::input::{InputState, TextareaState};
use phoenix_backend::types::commands::{ForumPost, PostFile};
use phoenix_model::Id;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ForumSort {
    #[default]
    Recent,
    Created,
}

pub struct ForumCompose {
    pub title: Entity<InputState>,
    pub body: Entity<TextareaState>,
    pub tags: Vec<Id>,
    pub files: Vec<PostFile>,
    pub blurred: std::collections::HashMap<std::path::PathBuf, std::sync::Arc<gpui::Image>>,
    pub media_hover: bool,
    pub sending: bool,
    pub previewing: bool,
    pub tag_menu: Option<(Entity<InputState>, gpui::Subscription)>,
    pub error: Option<SharedString>,
}

#[derive(Default)]
pub struct ForumView {
    pub posts: Vec<ForumPost>,
    pub archived: Vec<ForumPost>,
    pub archived_more: bool,
    pub archived_loading: bool,
    pub archived_loaded: bool,
    pub has_more: bool,
    pub loading: bool,
    pub loaded: bool,
    pub error: Option<SharedString>,
    pub failures: u32,
    pub tags: Vec<Id>,
    pub sort: ForumSort,
    pub sort_menu: bool,
    pub tags_popout: bool,
    pub gallery: bool,
    pub match_all: bool,
    pub defaults_applied: bool,
    pub compose: Option<ForumCompose>,
    pub guidelines_open: bool,
    pub guidelines_seen: bool,
    pub guidelines_modal: bool,
    pub generation: u64,
}
