use gpui::Context;

pub use phoenix_modals_ui::guild_tag::*;

use crate::{actions::open_modal, app::PhoenixApp, model::Id, ui::modals::Modal};

impl PhoenixApp {
    pub fn open_guild_tag_adopt(&mut self, guild: Id, cx: &mut Context<Self>) {
        if tag_of(&*self, guild).is_some() {
            open_modal(Modal::GuildTagAdopt(guild), None);
            cx.notify();
        }
    }

    pub fn open_profile_settings(&mut self, cx: &mut Context<Self>) {
        crate::ui::settings::open(self, cx);
        if let Some(s) = self.settings.as_mut() {
            s.page = crate::ui::settings::Page::Profiles;
        }
        cx.notify();
    }
}
