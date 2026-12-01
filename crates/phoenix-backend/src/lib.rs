pub mod backend;
pub mod hooks;
pub mod perms;
pub mod rest {
    pub mod discovery;
    pub mod guild_template;
    pub mod join_flow;
    pub mod messages;
    pub mod nameplate;
    pub mod quests;
    pub mod search;
    pub mod shop;
}
pub mod reducers;
pub mod state;
pub mod reminders;
pub mod voice_flags;

pub mod types {
    pub mod account;
    pub mod actions;
    pub mod authorized_apps;
    pub mod auth;
    pub mod billing;
    pub mod collectibles;
    pub mod commands;
    pub mod commands_state;
    pub mod connections;
    pub mod events;
    pub mod friends;
    pub mod game_mention;
    pub mod guide;
    pub mod home;
    pub mod inbox;
    pub mod keybind;
    pub mod local_prefs;
    pub mod notify_prefs;
    pub mod pickers;
    pub mod presence;
    pub mod profile_activity;
    pub mod profile_editor;
    pub mod profile_games;
    pub mod profile_widgets;
    pub mod search;
    pub mod secret;
    pub mod server_settings;
    pub mod sessions;
    pub mod soundboard;
    pub mod status;
    pub mod stream;
    pub mod subscriptions;
    pub mod synced_map;
    pub mod synced;
    pub mod voice;
    pub mod wishlist;
}
