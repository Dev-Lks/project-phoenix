use super::*;

impl phoenix_forum_ui::ForumHost for PhoenixApp {
    fn thread_guild(&self, thread: Id) -> Option<Id> {
        self.nav.find_thread(thread).and_then(|c| c.guild)
    }

    fn thread_unread(&self, thread: Id) -> bool {
        ui::sidebar::thread_unread(self, thread).0
    }

    fn author_style_in(&self, guild: Option<Id>, user: Id) -> (Option<u32>, Option<ui::role_gradient::RoleGradient>) {
        self.author_role_style_in(guild, user)
    }

    fn role_name(&self, name: gpui::SharedString, user: Option<&crate::model::User>, size: f32, in_guild: bool, gradient: Option<ui::role_gradient::RoleGradient>) -> gpui::AnyElement {
        crate::fonts::role_name_text(name, user, size, in_guild, gradient, false)
    }

    fn unread_label(&self, thread: u64, message_count: u32, unread: bool) -> Option<String> {
        crate::discord_backend::forum_unreads::label(thread, message_count, unread)
    }

    fn reply_preview(&self, text: &gpui::SharedString) -> gpui::SharedString {
        ui::chat::reply_preview_text(self, text)
    }

    fn favorite_item(&self, entity: &gpui::Entity<Self>, channel: Id) -> ui::context_menu::MenuItem {
        crate::actions::channel::favorite_item(self, entity, channel)
    }

    fn mute_thread_for(&mut self, thread: Id, secs: i64, cx: &mut Context<Self>) {
        PhoenixApp::mute_thread_for(self, thread, secs, cx);
    }

    fn unmute_thread(&mut self, thread: Id, cx: &mut Context<Self>) {
        PhoenixApp::unmute_thread(self, thread, cx);
    }

    fn set_thread_notify(&mut self, thread: Id, level: u8, cx: &mut Context<Self>) {
        PhoenixApp::set_thread_notify(self, thread, level, cx);
    }

    fn set_thread_archived(&mut self, thread: Id, archived: bool, cx: &mut Context<Self>) {
        PhoenixApp::set_thread_archived(self, thread, archived, cx);
    }

    fn set_thread_locked(&mut self, thread: Id, lock: bool, cx: &mut Context<Self>) {
        PhoenixApp::set_thread_locked(self, thread, lock, cx);
    }

    fn set_thread_pinned(&mut self, thread: Id, pin: bool, cx: &mut Context<Self>) {
        PhoenixApp::set_thread_pinned(self, thread, pin, cx);
    }

    fn set_thread_tags(&mut self, thread: Id, tags: Vec<Id>, cx: &mut Context<Self>) {
        PhoenixApp::set_thread_tags(self, thread, tags, cx);
    }

    fn open_thread_settings(&mut self, thread: Id, cx: &mut Context<Self>) {
        PhoenixApp::open_thread_settings(self, thread, cx);
    }

    fn confirm_delete_thread(&mut self, thread: Id, post: bool, cx: &mut Context<Self>) {
        PhoenixApp::confirm_delete_thread(self, thread, post, cx);
    }

    fn join_thread(&mut self, thread: Id, place: crate::actions::thread::Place, cx: &mut Context<Self>) {
        PhoenixApp::join_thread(self, thread, place, cx);
    }

    fn leave_thread(&mut self, thread: Id, place: crate::actions::thread::Place, cx: &mut Context<Self>) {
        PhoenixApp::leave_thread(self, thread, place, cx);
    }

    fn mark_thread_read(&mut self, thread: Id, cx: &mut Context<Self>) {
        self.mark_nav_read(ui::nav_menus::Target::Thread(thread), cx);
    }

    fn mark_channel_read(&mut self, channel: Id, cx: &mut Context<Self>) {
        self.mark_nav_read(ui::nav_menus::Target::Channel(channel), cx);
    }

    fn open_thread_full(&mut self, thread: Id, cx: &mut Context<Self>) {
        PhoenixApp::open_thread_full(self, thread, cx);
    }

    fn open_thread_split(&mut self, thread: Id, window: &mut Window, cx: &mut Context<Self>) {
        PhoenixApp::open_thread_split(self, thread, window, cx);
    }

    fn jump_thread_top(&mut self, thread: Id, cx: &mut Context<Self>) {
        PhoenixApp::jump_thread_top(self, thread, cx);
    }

    fn toggle_reaction(&mut self, channel: Id, msg: Id, reaction: &crate::model::Reaction, cx: &mut Context<Self>) {
        PhoenixApp::toggle_reaction(self, channel, msg, reaction, cx);
    }

    fn open_thread(&mut self, thread: crate::model::ThreadRef, window: &mut Window, cx: &mut Context<Self>) {
        PhoenixApp::open_thread(self, thread, window, cx);
    }

    fn toggle_pins(&mut self, cx: &mut Context<Self>) {
        PhoenixApp::toggle_pins(self, cx);
    }

    fn focus_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        ui::search::open(self, window, cx);
    }
}
