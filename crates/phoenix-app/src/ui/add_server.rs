use gpui::{Context, Window};
pub use phoenix_home_ui::add_server::*;

use crate::{app::PhoenixApp, model::Id};

impl AddServerHost for PhoenixApp {
    fn record_guild_creation(&mut self, guild: Id) {
        crate::ui::chat::welcome::record_creation(self, guild);
    }
}

impl PhoenixApp {
    pub fn open_add_server(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        open(self, window, cx);
    }
}
