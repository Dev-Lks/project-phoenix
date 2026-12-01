use phoenix_backend::state::lists::ListsSlice;
pub use phoenix_chat_ui::channel_unread_bar::*;
use phoenix_chat_ui::host::UnreadBarHost;

use crate::{
    app::PhoenixApp,
    model::{Id, User},
};

impl UnreadBarHost for PhoenixApp {
    fn lists(&self) -> &ListsSlice {
        &self.lists
    }

    fn hides_muted(&self, guild: Id) -> bool {
        self.nav.hide_muted.contains(&guild)
    }

    fn guild_channel_ids(&self, guild: Id) -> &[Id] {
        self.guild_channels.get(&guild).map_or(&[], Vec::as_slice)
    }

    fn cached_user(&self, id: Id) -> Option<&User> {
        self.users.get(&id)
    }
}
