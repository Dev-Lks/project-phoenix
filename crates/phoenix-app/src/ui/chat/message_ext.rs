pub(crate) use phoenix_chat_ui::text_runs::{slice_runs, words};
use gpui::{AnyElement, Context, Div, Entity, IntoElement, Pixels, Point, SharedString, Stateful, Styled, Window, div};

use super::state::EmojiTarget;
use crate::{
    app::PhoenixApp,
    assets::Icon,
    model::{Id, ImageRef, Message, Reaction, ThreadRef},
    theme::{generated::idx, z},
};

use super::tk;

pub use phoenix_chat_ui::message_ext::{
    MessageExtHost, burst_pill, edit_box, edit_frame, normal_pill, on_right_click, open_author, open_author_menu, open_user, open_user_menu, reactions, thread_chip, toolbar,
};
pub use phoenix_chat_ui::rich_emoji::{RichEmojiHost, link_icon, new_divider, runs_fg_at};
pub use phoenix_chat_ui::toolbar::{CROSSPOSTED, ToolbarButton, ToolbarCaps, toolbar_layout};

impl RichEmojiHost for PhoenixApp {
    fn hovered_pill(msg: crate::model::Id, bi: usize) -> Option<usize> {
        super::mention::hovered_pill(msg, bi)
    }

    fn hover_pill(msg: crate::model::Id, bi: usize, start: usize, part: u64, hovered: bool, window: &mut Window) {
        super::mention::hover_pill(msg, bi, start, part, hovered, window)
    }

    fn pill_runs(runs: &[gpui::TextRun], r: &std::ops::Range<usize>, role: bool) -> Vec<gpui::TextRun> {
        super::mention::pill_runs(runs, r, role)
    }
}

impl MessageExtHost for PhoenixApp {
    fn is_local(msg: &Message) -> bool {
        super::pending::is_local(msg)
    }

    fn can_edit(&self, msg: &Message) -> bool {
        PhoenixApp::can_edit(self, msg)
    }

    fn bookmarked(&self, msg: Id) -> bool {
        self.parity.inbox.saved.iter().any(|m| m.id == msg)
    }

    fn engagement_section() -> usize {
        crate::ui::modals::server_settings::section_index("menu.gs.engagement")
    }

    fn reaction_a11y(token: &str, count: u32, me: bool, burst: bool) -> SharedString {
        if burst { crate::ui::a11y::super_reaction(token, count, me) } else { crate::ui::a11y::reaction(token, count, me) }
    }

    fn edit_box_probe() -> AnyElement {
        crate::ui::autocomplete::edit_box_probe().into_any_element()
    }

    fn textarea_menu(area: &Entity<gpui_component::input::TextareaState>, window: &mut Window) {
        crate::ui::extra_menus::open_textarea(area, window);
    }

    fn composer_button(id: &'static str, icon: Icon, glyph: f32, hover_bg: bool) -> Stateful<Div> {
        crate::ui::states::composer_button_ext(id, icon, glyph, hover_bg)
    }

    fn thread_author_avatar(&self, thread: Id) -> Option<ImageRef> {
        crate::thread_recent::get(thread).and_then(|r| self.users.get(&r.author).map(|u| u.avatar.clone()))
    }

    fn retry_send(&mut self, channel: Id, msg: Id, cx: &mut Context<Self>) {
        PhoenixApp::retry_send(self, channel, msg, cx);
    }

    fn discard_local(&mut self, channel: Id, msg: Id, cx: &mut Context<Self>) {
        PhoenixApp::discard_local(self, channel, msg, cx);
    }

    fn react_with(&mut self, channel: Id, msg: Id, emoji: SharedString, emoji_id: Option<Id>, cx: &mut Context<Self>) {
        PhoenixApp::react_with(self, channel, msg, emoji, emoji_id, cx);
    }

    fn mark_unread_from(&mut self, channel: Id, msg: Id, cx: &mut Context<Self>) {
        PhoenixApp::mark_unread_from(self, channel, msg, cx);
    }

    fn set_bookmark(&mut self, channel: Id, msg: Id, on: bool, cx: &mut Context<Self>) {
        if on { self.save_message(channel, msg, cx) } else { self.unsave(channel, msg, cx) }
    }

    fn request_pin(&mut self, channel: Id, msg: Id, skip_confirm: bool, cx: &mut Context<Self>) {
        PhoenixApp::request_pin(self, channel, msg, skip_confirm, cx);
    }

    fn open_create_thread_from(&mut self, channel: Id, msg: Id, window: &mut Window, cx: &mut Context<Self>) {
        PhoenixApp::open_create_thread_from(self, channel, msg, window, cx);
    }

    fn start_reply(&mut self, msg: Id, window: &mut Window, cx: &mut Context<Self>) {
        PhoenixApp::start_reply(self, msg, window, cx);
    }

    fn open_emoji_picker(&mut self, target: EmojiTarget, cx: &mut Context<Self>) {
        PhoenixApp::open_emoji_picker(self, target, cx);
    }

    fn open_thread(&mut self, thread: ThreadRef, window: &mut Window, cx: &mut Context<Self>) {
        PhoenixApp::open_thread(self, thread, window, cx);
    }

    fn open_thread_link(&mut self, thread: ThreadRef, window: &mut Window, cx: &mut Context<Self>) {
        PhoenixApp::open_thread_link(self, thread, window, cx);
    }

    fn publish(&mut self, channel: Id, msg: Id, cx: &mut Context<Self>) {
        self.blocked_write(crate::actions::guard::GuardedWrite::crosspost(channel.0, msg.0), cx);
    }

    fn request_delete(&mut self, channel: Id, msg: Id, skip_confirm: bool, cx: &mut Context<Self>) {
        PhoenixApp::request_delete(self, channel, msg, skip_confirm, cx);
    }

    fn open_message_menu(&mut self, channel: Id, msg: Id, pos: Point<Pixels>, cx: &mut Context<Self>) {
        PhoenixApp::open_message_menu(self, channel, msg, pos, cx);
    }

    fn toggle_reaction(&mut self, channel: Id, msg: Id, r: &Reaction, cx: &mut Context<Self>) {
        PhoenixApp::toggle_reaction(self, channel, msg, r, cx);
    }

    fn cancel_edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        PhoenixApp::cancel_edit(self, window, cx);
    }

    fn save_edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        PhoenixApp::save_edit(self, window, cx);
    }

    fn insert_mention(&mut self, raw: String, window: &mut Window, cx: &mut Context<Self>) {
        super::rich_input::insert_mention(self, raw, window, cx);
    }

    fn open_profile(&mut self, user: Id, guild: Option<Id>, pos: Point<Pixels>, window: &mut Window, cx: &mut Context<Self>) {
        PhoenixApp::open_profile(self, user, guild, pos, window, cx);
    }

    fn open_user_menu(user: Id, guild: Option<Id>, pos: Point<Pixels>, window: &mut Window) {
        crate::ui::user_menu::open(user, guild, pos, window);
    }
}

pub fn rich_with_emoji_scaled(entity: &Entity<PhoenixApp>, msg: crate::model::Id, bi: usize, t: &crate::richtext::RichText, k: f32) -> AnyElement {
    phoenix_chat_ui::rich_emoji::rich_with_emoji_scaled(entity, msg, bi, t, k)
}

pub fn thread_spine(top: f32) -> Div {
    let mh = crate::theme::space::md();
    let av = super::msg_avatar_size();
    div()
        .absolute()
        .left(z(mh + av / 2. - 1.))
        .top(crate::theme::fz(top))
        .bottom(z(29.))
        .w(z(super::msg_left() - mh - av / 2. - 4.))
        .border_l_2()
        .border_b_2()
        .rounded_bl(z(8.))
        .border_color(tk(idx::SPINE_DEFAULT))
}
