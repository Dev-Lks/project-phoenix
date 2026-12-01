use gpui::{Context, Pixels, Point, SharedString, Window};

use crate::{app::PhoenixApp, model::Id};

pub use phoenix_server_pages_ui::tag_popout::*;

impl PhoenixApp {
    pub fn open_tag_popout(
        &mut self,
        guild_id: Id,
        tag: SharedString,
        badge: Option<SharedString>,
        at: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        open(self, guild_id, tag, badge, at, window, cx)
    }
}
