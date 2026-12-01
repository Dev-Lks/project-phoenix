use std::collections::HashSet;

use phoenix_model::Id;

#[derive(Default)]
pub struct SideState {
    pub collapsed: HashSet<Id>,
    pub collapse_synced: HashSet<u64>,
    pub collapse_gen: u64,
    pub favorites_view: bool,
    pub favorites_last: Option<Id>,
    pub favorites_seeded: HashSet<Id>,
}
