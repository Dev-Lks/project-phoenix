use gpui::{AnyElement, Context, Window};
use phoenix_backend::types::home::InvitePreview;
pub use phoenix_home_ui::add_server::*;

use crate::{app::PhoenixApp, model::Id};

impl AddServerHost for PhoenixApp {
    fn preview_invite(&mut self, cx: &mut Context<Self>) {
        PhoenixApp::preview_invite(self, cx);
    }

    fn join_invite(&mut self, cx: &mut Context<Self>) {
        PhoenixApp::join_invite(self, cx);
    }

    fn record_guild_creation(&mut self, guild: Id) {
        crate::ui::chat::welcome::record_creation(self, guild);
    }

    fn invite_preview_card(p: &InvitePreview) -> gpui::Div {
        crate::ui::invite::preview_card(p)
    }

    fn invite_modal(id: &'static str, cx: &mut Context<Self>, inner: gpui::Div) -> AnyElement {
        crate::ui::invite::modal(id, cx, inner)
    }
}

impl PhoenixApp {
    pub fn open_add_server(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        open(self, window, cx);
    }
}
