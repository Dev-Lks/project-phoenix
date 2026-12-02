use gpui::Context;

pub use phoenix_modals_ui::guild_tag::*;

use crate::{app::PhoenixApp, model::Id};

pub fn open(guild: Id, window: Option<&mut gpui::Window>) {
    super::simple(guild, |a, g, cx| render(a, *g, cx)).open(window);
}

impl PhoenixApp {
    pub fn open_guild_tag_adopt(&mut self, guild: Id, cx: &mut Context<Self>) {
        if tag_of(&*self, guild).is_some() {
            open(guild, None);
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
