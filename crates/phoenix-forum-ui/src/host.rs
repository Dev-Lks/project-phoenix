use gpui::{Context, Entity, Window};
use phoenix_backend::types::commands::ForumPost;
use phoenix_host::AppHost;
use phoenix_model::Id;
use phoenix_ui_kit::context_menu::MenuItem;

use crate::thread_menu::Place;

pub trait ForumHost: AppHost {
    fn thread_guild(&self, thread: Id) -> Option<Id>;
    fn thread_unread(&self, thread: Id) -> bool;
    fn post_unread(&self, post: &ForumPost) -> bool;
    fn favorite_item(&self, entity: &Entity<Self>, channel: Id) -> MenuItem;

    fn mute_thread_for(&mut self, thread: Id, secs: i64, cx: &mut Context<Self>);
    fn unmute_thread(&mut self, thread: Id, cx: &mut Context<Self>);
    fn set_thread_notify(&mut self, thread: Id, level: u8, cx: &mut Context<Self>);
    fn set_thread_archived(&mut self, thread: Id, archived: bool, cx: &mut Context<Self>);
    fn set_thread_locked(&mut self, thread: Id, lock: bool, cx: &mut Context<Self>);
    fn set_thread_pinned(&mut self, thread: Id, pin: bool, cx: &mut Context<Self>);
    fn set_thread_tags(&mut self, thread: Id, tags: Vec<Id>, cx: &mut Context<Self>);
    fn open_thread_settings(&mut self, thread: Id, cx: &mut Context<Self>);
    fn confirm_delete_thread(&mut self, thread: Id, post: bool, cx: &mut Context<Self>);
    fn join_thread(&mut self, thread: Id, place: Place, cx: &mut Context<Self>);
    fn leave_thread(&mut self, thread: Id, place: Place, cx: &mut Context<Self>);
    fn mark_thread_read(&mut self, thread: Id, cx: &mut Context<Self>);
    fn mark_channel_read(&mut self, channel: Id, cx: &mut Context<Self>);
    fn open_thread_full(&mut self, thread: Id, cx: &mut Context<Self>);
    fn open_thread_split(&mut self, thread: Id, window: &mut Window, cx: &mut Context<Self>);
    fn jump_thread_top(&mut self, thread: Id, cx: &mut Context<Self>);
    fn toggle_pins(&mut self, cx: &mut Context<Self>);
    fn focus_search(&mut self, window: &mut Window, cx: &mut Context<Self>);
}
