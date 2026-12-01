use gpui::{Context, ListState};

use crate::app::PhoenixApp;

pub use phoenix_chat_ui::rows::*;

impl RowsHost for PhoenixApp {
    fn message_list(&self) -> &ListState {
        &self.lists.message_list
    }

    fn load_older_page(&mut self, cx: &mut Context<Self>) {
        self.load_older(cx);
    }
}
