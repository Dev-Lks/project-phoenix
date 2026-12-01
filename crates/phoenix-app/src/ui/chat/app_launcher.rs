use gpui::{App, Context, Entity};
use gpui_component::input::TextareaState;

pub use phoenix_chat_ui::app_launcher::*;

use crate::{app::PhoenixApp, commands::SlashCommand, model::Id};

impl LauncherHost for PhoenixApp {
    fn launcher_guild(&self) -> Option<Id> {
        self.vc.voice_channel.and_then(|ch| self.channel_guild(ch))
    }

    fn launcher_composer(&self) -> Entity<TextareaState> {
        self.composer.clone()
    }

    fn launcher_prepare(&mut self, cx: &mut Context<Self>) {
        crate::ui::pickers::load_frecency(self, cx);
        crate::ui::chat::slash::ensure_loaded(self, cx);
    }

    fn launcher_commands(&self, cx: &App) -> Vec<SlashCommand> {
        crate::ui::chat::slash::cached_commands(self, cx)
    }

    fn launcher_stub(&mut self, what: &str, cx: &mut Context<Self>) {
        self.stub(what, cx);
    }
}
