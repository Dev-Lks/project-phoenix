pub use phoenix_server_pages_ui::guide::*;

use gpui::Context;

use crate::{app::PhoenixApp, model::Id, presence::TagPopout};

impl GuideHost for PhoenixApp {
    fn tag_popout(&self) -> Option<&TagPopout> {
        self.people.tag_popout.as_ref()
    }

    fn tag_popout_slot(&mut self) -> &mut Option<TagPopout> {
        &mut self.people.tag_popout
    }

    fn guild_channel_ids(&self, guild: Id) -> Vec<Id> {
        self.guild_channels.get(&guild).cloned().unwrap_or_default()
    }

    fn ensure_my_profile(&self, guild: Id, cx: &mut Context<Self>) {
        crate::ui::community::ensure_my_profile(self, guild, cx)
    }

    fn my_profile_column(&self, guild: Id) -> gpui::Div {
        crate::ui::community::profile_column(self, guild)
    }
}
