use gpui::SharedString;
use phoenix_api::rest::search::FilterKey;
use phoenix_backend::types::search::SearchRequest;
use phoenix_host::AppHost;
use phoenix_model::{Id, User};

use crate::query::Answer;

pub trait SearchHost: AppHost {
    fn build_search_request(&self, text: &str) -> Result<SearchRequest, String>;
    fn search_cross_dm(&self) -> bool {
        crate::scope::cross_dm(self)
    }
    fn dm_peer(&self, channel: Id) -> Option<&User>;
    fn dm_tag(&self, channel: Id) -> SharedString;
    fn search_user_named(&self, lowercase: &str) -> Option<&User>;
    fn search_answers(&self, key: FilterKey, partial: &str) -> Vec<Answer>;
    fn search_cross_answers(&self, word: &str, skip_in: bool) -> Vec<(FilterKey, Vec<Answer>)>;
}
