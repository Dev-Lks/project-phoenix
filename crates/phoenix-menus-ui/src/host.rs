use gpui::{Context, SharedString, Window};
use phoenix_host::AppHost;
use phoenix_model::Id;

pub trait MenusHost: AppHost {
    fn channel_guild(&self, channel: Id) -> Option<Id>;
    fn copy_image(&mut self, url: SharedString, cx: &mut Context<Self>);
    fn save_image(&mut self, url: SharedString, cx: &mut Context<Self>);
    fn save_file_as(&mut self, url: SharedString, name: String, cx: &mut Context<Self>);
    fn confirm_remove_friend(&mut self, user: Id, cx: &mut Context<Self>);
    fn confirm_block(&mut self, user: Id, cx: &mut Context<Self>);
    fn insert_mention(&mut self, raw: String, window: &mut Window, cx: &mut Context<Self>);
    fn open_role_settings(&mut self, guild: Id, role: u64, cx: &mut Context<Self>);
    fn open_gdm_cleanup(&mut self, cx: &mut Context<Self>);
    fn open_changelog(&mut self, cx: &mut Context<Self>);
}
