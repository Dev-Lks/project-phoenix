use std::collections::HashMap;

use phoenix_model::Id;

#[derive(Default)]
pub struct Selection {
    pub guild: Option<Id>,
    pub channel: Option<Id>,
    pub last_channel: HashMap<Option<Id>, Id>,
}
