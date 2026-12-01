use std::rc::Rc;

use gpui::{AnyElement, Context, Entity, SharedString};

use crate::{
    app::PhoenixApp,
    commands::GuildEvent,
    model::{Channel, Id},
    ui::home::data::{InvitePreview, NavRequest, RelationshipKind},
};

pub use phoenix_chat_ui::{invite_embed::*, invite_kit::*};

impl PhoenixApp {
    pub fn accept_embed_invite(
        &mut self,
        code: String,
        guild: Option<Id>,
        channel: Option<Id>,
        cx: &mut gpui::Context<Self>,
    ) {
        self.nav_request(NavRequest::AcceptInvite(code), cx, move |this, res, cx| {
            if res.is_ok()
                && let Some(g) = guild
            {
                this.go_to_invite(g, channel, cx);
            }
        });
    }

    pub fn go_to_invite(&mut self, guild: Id, channel: Option<Id>, cx: &mut gpui::Context<Self>) {
        if !self.guilds.iter().any(|g| g.id == guild) {
            return;
        }
        self.parity.inbox.open = false;
        self.select_guild(Some(guild), cx);
        if let Some(ch) = channel.filter(|ch| self.channels.contains_key(ch)) {
            self.select_channel(ch, cx);
        }
    }
}

impl InviteHost for PhoenixApp {
    fn refresh_invite(&self, needle: &str) {
        super::rows::refresh_containing(self, needle);
    }

    fn invite_accept(&mut self, code: String, guild: Option<Id>, channel: Option<Id>, cx: &mut Context<Self>) {
        self.accept_embed_invite(code, guild, channel, cx);
    }

    fn invite_goto(&mut self, guild: Id, channel: Option<Id>, cx: &mut Context<Self>) {
        self.go_to_invite(guild, channel, cx);
    }

    fn invite_open_dm(&mut self, user: Id, cx: &mut Context<Self>) {
        self.open_dm_with(user, cx);
    }

    fn invite_is_friend(&self, user: Id) -> bool {
        self.nav.relationship(user).is_some_and(|r| r.kind == RelationshipKind::Friend)
    }

    fn invite_group_members(&self, channel: Id) -> Option<Vec<Id>> {
        self.nav.extras.get(&channel).map(|e| e.members.clone())
    }

    fn invite_voice_channel(&self, p: &InvitePreview) -> Option<&Channel> {
        super::invite_cards::visible_voice_channel(self, p)
    }

    fn invite_voice_list_card(&self, entity: &Entity<Self>, ch: &Channel) -> AnyElement {
        super::invite_cards::voice_list_card(self, entity, ch)
    }

    fn invite_stream_card(&self, entity: &Entity<Self>, p: &Rc<InvitePreview>) -> AnyElement {
        super::invite_cards::stream_card(self, entity, p)
    }

    fn invite_event_card(&self, entity: &Entity<Self>, p: &Rc<InvitePreview>, e: &GuildEvent) -> AnyElement {
        super::invite_cards::event_card(self, entity, p, e)
    }

    fn emoji_label(text: SharedString, font_px: f32) -> AnyElement {
        crate::ui::emoji_text::label(text, font_px)
    }

    fn lab_shift(rgb: u32, d: f32) -> u32 {
        crate::ui::settings::profile_editor::lab_shift(rgb, d)
    }
}

#[cfg(test)]
mod tests {
    use phoenix_chat_ui::invite_kit::radial_banner_pixel;

    #[test]
    fn default_banner_gradient_matches_the_client() {
        let base = 0x000000;
        let light = crate::ui::settings::profile_editor::lab_shift(base, 31.5);
        let ch = |v: u32, s: u32| (v >> s) & 0xff;
        assert!((ch(light, 16) as i32 - 74).abs() <= 2, "{light:06x}");
        let bottom = radial_banner_pixel(base, light, 0.5, 1.0);
        assert!(
            (i32::from(bottom[0]) - ch(light, 16) as i32).abs() <= 2,
            "{bottom:?}"
        );
        assert_eq!(radial_banner_pixel(base, light, 0.5, 0.0), [0, 0, 0]);
    }
}
