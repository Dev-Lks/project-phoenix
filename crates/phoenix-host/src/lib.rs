use std::{borrow::Cow, sync::Arc};

use gpui::{AnyElement, App, ClickEvent, Context, Pixels, Point, SharedString, Window};
use phoenix_backend::{
    reducers::channel_order::Dest,
    role_gradient::RoleGradient,
    types::{
        actions::ActionRequest,
        commands::ParityRequest,
        presence::Profile,
        local_prefs::LocalPrefs,
        synced::{SettingsPatch, SyncedSettings},
    },
};
use phoenix_model::{Channel, ChannelKind, Guild, Id, Message, Presence, User};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Nav {
    Home,
    Guild(Id),
    Channel(Id),
    DirectMessage(Id),
    Profile(Id),
    ProfileSettings,
}

pub trait AppHost: Sized + 'static {
    type Backend: ?Sized + phoenix_backend::backend::Backend + Send + Sync + 'static;
    type Prefs: 'static;
    type Settings: 'static;
    type Modal: 'static;
    type Chat: 'static;

    fn backend(&self) -> &Arc<Self::Backend>;

    fn me(&self) -> &User;
    fn user(&self, id: Id) -> Option<&User>;
    fn guilds(&self) -> &[Guild];
    fn guild(&self, id: Id) -> Option<&Guild> {
        self.guilds().iter().find(|g| g.id == id)
    }
    fn channel(&self, id: Id) -> Option<&Channel>;
    fn presence_of(&self, user: Id) -> Presence;
    fn selected_guild(&self) -> Option<Id>;
    fn selected_channel(&self) -> Option<Id>;

    fn compose(&self) -> &phoenix_backend::state::compose::ComposeState;
    fn compose_mut(&mut self) -> &mut phoenix_backend::state::compose::ComposeState;

    fn side(&self) -> &phoenix_backend::state::side::SideState;
    fn side_mut(&mut self) -> &mut phoenix_backend::state::side::SideState;

    fn chat(&self) -> &Self::Chat;
    fn chat_mut(&mut self) -> &mut Self::Chat;
    fn synced(&self) -> &SyncedSettings;
    fn local_prefs(&self) -> &LocalPrefs;
    fn member_user(&self, guild: Option<Id>, user: Id) -> Option<Cow<'_, User>>;
    fn member_nick(&self, user: Id) -> Option<SharedString>;
    fn author_role_style(&self, user: Id) -> (Option<u32>, Option<RoleGradient>);
    fn author_role_dot(&self, user: Id) -> Option<(u32, Option<RoleGradient>)>;

    fn prefs(&self) -> &Self::Prefs;
    fn prefs_mut(&mut self) -> &mut Self::Prefs;
    fn settings(&self) -> Option<&Self::Settings>;
    fn settings_mut(&mut self) -> Option<&mut Self::Settings>;

    fn navigate(&mut self, to: Nav, cx: &mut Context<Self>);
    fn toast(&mut self, msg: SharedString, cx: &mut Context<Self>);

    fn has_permission(&self, guild: Option<Id>, bit: u64) -> bool {
        use phoenix_backend::{backend::Backend, perms::has_perm};
        guild.is_some_and(|g| has_perm(<Self::Backend as Backend>::guild_permissions(&**self.backend(), g), bit))
    }

    fn action_toast(&mut self, req: ActionRequest, ok: Option<SharedString>, cx: &mut Context<Self>);
    fn close_modal(&mut self, cx: &mut Context<Self>);
    fn open_modal(&mut self, modal: Self::Modal, window: Option<&mut Window>, cx: &mut Context<Self>);
    fn modal_open(&self) -> bool;
    fn open_settings(&mut self, cx: &mut Context<Self>);

    fn start_edit(&mut self, msg: Id, window: &mut Window, cx: &mut Context<Self>);
    fn delete_message(&mut self, msg: Id, cx: &mut Context<Self>);
    fn copy_message_text(&mut self, channel: Id, msg: Id, cx: &mut Context<Self>);
    fn copy_message_link(&mut self, channel: Id, msg: Id, cx: &mut Context<Self>);
    fn open_forward(&mut self, channel: Id, msg: Id, cx: &mut Context<Self>);
    fn open_thread_form(&mut self, channel: Id, msg: Id, cx: &mut Context<Self>);
    fn remind_message(&mut self, channel: Id, msg: Id, due_unix: u64, cx: &mut Context<Self>);
    fn report_message(&mut self, channel: Id, msg: Id, cx: &mut Context<Self>);

    fn toggle_channel_pin(&mut self, channel: Id, cx: &mut Context<Self>);
    fn move_channel(&mut self, guild: Id, channel: Id, dest: Dest, cx: &mut Context<Self>);
    fn move_category(&mut self, guild: Id, category: Id, last: bool, cx: &mut Context<Self>);
    fn open_server_settings(&mut self, guild: Id, section: usize, cx: &mut Context<Self>);
    fn open_server_profile(&mut self, guild: Id, cx: &mut Context<Self>);
    fn open_voice_chat(&mut self, channel: Id, cx: &mut Context<Self>);
    fn open_call_ui(&mut self, user: Id, cx: &mut Context<Self>);
    fn toggle_ignore(&mut self, user: Id, cx: &mut Context<Self>);
    fn report_user(&mut self, user: Id, guild: Option<Id>, cx: &mut Context<Self>);
    fn open_nitro_home(&mut self, cx: &mut Context<Self>);
    fn open_nitro_settings(&mut self, cx: &mut Context<Self>);
    fn connect_account(&mut self, kind: &str, cx: &mut Context<Self>);
    fn voice_channel(&self) -> Option<Id>;
    fn voice(&self) -> &phoenix_backend::types::voice::VoiceUi;
    fn own_stream_pending(&self) -> bool;

    fn save_settings(&mut self, patch: SettingsPatch, cx: &mut Context<Self>);
    fn parity_toast_request(&mut self, req: ParityRequest, ok: Option<SharedString>, cx: &mut Context<Self>);

    fn profile(&self, user: Id) -> Option<&Profile>;
    fn profile_mut(&mut self, user: Id) -> Option<&mut Profile>;
    fn open_profile_modal_at(&mut self, user: Id, tab: u8, cx: &mut Context<Self>);

    fn channel_guild(&self, channel: Id) -> Option<Id>;
    fn find_channel(&self, channel: Id) -> Option<&Channel>;
    fn member_nick_in(&self, guild: Option<Id>, user: Id) -> Option<SharedString>;
    fn author_role_style_in(&self, guild: Option<Id>, user: Id) -> (Option<u32>, Option<RoleGradient>);
    fn dm_label(&self, channel: Id) -> SharedString;
    fn channel_icon(&self, kind: ChannelKind) -> SharedString;
    fn format_time_full(&self, ts: i64) -> SharedString;
    fn jump_to_message(&mut self, channel: Id, msg: Id, cx: &mut Context<Self>);
    fn focus_chat_composer(&self, window: &mut Window, cx: &mut Context<Self>);
    fn message_extras(&self, msg: &Message, cx: &mut Context<Self>) -> Vec<AnyElement>;
    fn markdown_highlighted(&self, text: &str, msg: Id, query: &str, cx: &mut Context<Self>) -> AnyElement;
    fn role_name(&self, shown: SharedString, user: Option<&User>, size: f32, in_guild: bool, gradient: Option<RoleGradient>) -> AnyElement;
    fn author_badges(&self, guild: Option<Id>, user: Id, author: Option<&User>) -> Vec<AnyElement>;
    fn avatar_deco(&self, user: Option<&User>, size: f32) -> Option<AnyElement>;
    fn reply_placeholder(&self, msg: &Message, preview_empty: bool) -> (Option<&'static str>, Option<AnyElement>);
    fn open_user_click(&self, user: Id, channel: Id, cx: &mut Context<Self>) -> Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;
    fn open_search_result_menu(&mut self, msg: &Message, pos: Point<Pixels>, window: &mut Window, cx: &mut Context<Self>);
    fn adopt_search_threads(&mut self, page: &phoenix_backend::types::search::SearchPage, cx: &mut Context<Self>);
    fn open_search_filters(&mut self, window: &mut Window, cx: &mut Context<Self>);
    fn search_filters_modal(&self, window: &Window, cx: &mut Context<Self>) -> Option<AnyElement>;
}
