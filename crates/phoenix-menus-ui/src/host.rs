use gpui::{Context, Entity, SharedString, Window};
use phoenix_host::AppHost;
use phoenix_model::{Id, Role, User};
use phoenix_ui_kit::context_menu::MenuItem;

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
    fn open_shop(&mut self, cx: &mut Context<Self>);
    fn wishlist_add_nitro(&mut self, cx: &mut Context<Self>);
    fn set_wishlist_public(&mut self, wishlist: &str, public: bool, cx: &mut Context<Self>);
    fn cached_user(&self, id: Id) -> Option<&User>;
    fn member_roles(&self, guild: Id, user: Id) -> Vec<Id>;
    fn guild_roles(&self, guild: Id) -> &[Role];
    fn set_member_role(&mut self, guild: Id, user: Id, role: Id, add: bool, cx: &mut Context<Self>);
    fn open_full_profile(&mut self, user: Id, cx: &mut Context<Self>);
    fn open_invite_people(&mut self, guild: Id, cx: &mut Context<Self>);
    fn shop_look_item(&self, e: &Entity<Self>, user: Id) -> Option<MenuItem>;
    fn user_ignored(&self, user: Id) -> bool;
    fn request_ignore(&mut self, user: Id, cx: &mut Context<Self>);
    fn user_blocked(&self, user: Id) -> bool;
    fn unblock_user(&mut self, user: Id, cx: &mut Context<Self>);
    fn soundboard_settings_section(&self) -> usize;
    fn sound_url(&self, sound: Id) -> String;
    fn set_boost_bar(&mut self, guild: Id, on: bool, cx: &mut Context<Self>);
}
