use phoenix_model::{Id, Message};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SearchRequest {
    pub guild: Option<Id>,
    pub channel: Option<Id>,
    pub all_dms: bool,
    pub content: Option<String>,
    pub authors: Vec<Id>,
    pub mentions: Vec<Id>,
    pub channels: Vec<Id>,
    pub has: Vec<String>,
    pub min_id: Option<Id>,
    pub max_id: Option<Id>,
    pub pinned: Option<bool>,
    pub author_types: Vec<String>,
    pub attachment_extensions: Vec<String>,
    pub attachment_filenames: Vec<String>,
    pub link_hostnames: Vec<String>,
    pub offset: u32,
    pub sort: SortOrder,
    pub report_indexing: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SortOrder {
    #[default]
    Newest,
    Oldest,
    Relevance,
}

#[derive(Clone, Debug, Default)]
pub struct SearchPage {
    pub total: u32,
    pub messages: Vec<Message>,
    pub indexing: Option<f64>,
    pub threads: Vec<phoenix_model::Channel>,
}
