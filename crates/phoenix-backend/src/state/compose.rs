use std::{collections::HashMap, time::Instant};

use gpui::SharedString;
use phoenix_model::Id;

#[derive(Default)]
pub struct ComposeState {
    pub replying_to: Option<Id>,
    pub editing: Option<Id>,
    pub typing: HashMap<Id, Vec<(Id, Instant)>>,
    pub typing_label: Option<SharedString>,
    pub typing_nicks: HashMap<(Id, Id), SharedString>,
}
