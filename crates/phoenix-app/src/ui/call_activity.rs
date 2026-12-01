use crate::app::PhoenixApp;
use crate::model::Id;
pub use phoenix_voice_ui::activity::*;
pub use phoenix_voice_ui::activity_view::*;

impl ActivityHost for PhoenixApp {
    fn call_guild(&self, channel: Id) -> Option<Id> {
        self.channel_guild(channel)
    }
}
