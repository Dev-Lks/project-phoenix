use gpui::Context;

use crate::app::{ChannelMessages, PhoenixApp};
use crate::model::Id;
pub use phoenix_chat_ui::wave::*;

impl WaveHost for PhoenixApp {
    fn channel_messages(&self, channel: Id) -> Option<&ChannelMessages> {
        self.messages.get(&channel)
    }

    fn open_wave_channel(&mut self, channel: Id, cx: &mut Context<Self>) {
        self.select_channel(channel, cx);
    }
}
