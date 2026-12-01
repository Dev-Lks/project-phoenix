use gpui::{AnyElement, ParentElement, Pixels, Point, SharedString, Styled, div, prelude::*};

use crate::app::PhoenixApp;
use crate::model::{Channel, Id};
use crate::theme::z;
pub use phoenix_voice_ui::voice_row::*;

impl VoiceRowHost for PhoenixApp {
    fn speaking_avatar(&self, user: Id, size: f32, speaking: bool) -> AnyElement {
        crate::ui::voice_panel::speaking_avatar(self.users.get(&user), size, None, crate::ui::voice_panel::speaking_plays(speaking))
    }

    fn open_user_menu(user: Id, guild: Option<Id>, pos: Point<Pixels>, window: &mut gpui::Window) {
        crate::ui::user_menu::open(user, guild, pos, window);
    }

    fn stream_key_in(&self, owner: Id) -> Option<String> {
        crate::ui::call_view::stream_key_in(self, owner)
    }

    fn streamer_voice_channel(&self, user: Id) -> Option<&Channel> {
        crate::ui::profile_voice::voice_channel_of(self, user)
    }

    fn voice_channel_locked(&self, channel: Id) -> bool {
        self.nav.extras.get(&channel).is_some_and(|e| e.locked)
    }

    fn join_voice_button(id: gpui::ElementId, label: SharedString) -> gpui::Stateful<gpui::Div> {
        crate::ui::profile::mana_button(id, label, false, false)
    }

    fn close_profile_popout(&mut self) {
        self.people.popout = None;
    }

    fn open_channel_chat_from_card(&mut self, channel: Id, cx: &mut gpui::Context<Self>) {
        self.open_channel_chat(channel, cx);
    }
}

pub fn voice_activity_card(app: &PhoenixApp, user: Id, entity: gpui::Entity<PhoenixApp>) -> Option<AnyElement> {
    let themed = crate::ui::profile_theme::active_scheme().is_some();
    let card = crate::ui::profile_voice::card(app, user, crate::ui::profile_voice::Colors::popout(themed), entity)?;
    Some(div().id(("profile-voice-card", user.0)).pb(z(8.)).child(card).into_any_element())
}

pub fn options_button(user: Id, guild: Option<Id>, in_call: bool) -> AnyElement {
    phoenix_voice_ui::voice_row::options_button::<PhoenixApp>(user, guild, in_call)
}
