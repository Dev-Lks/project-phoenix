use gpui::SharedString;
use phoenix_backend::types::{local_prefs::LocalPrefs, synced::SyncedSettings};

#[derive(Clone, Debug, Default)]
pub struct Prefs {
    pub synced: SyncedSettings,
    pub local: LocalPrefs,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Page {
    #[default]
    MyAccount,
    Profiles,
    DataPrivacy,
    PrivacySafety,
    Devices,
    Connections,
    Notifications,
    Keybinds,
    Language,
    Appearance,
    Accessibility,
    VoiceVideo,
    Advanced,
    System,
    ActivityPrivacy,
    RegisteredGames,
    Clips,
    GameOverlay,
    Nitro,
    ServerBoost,
    Subscriptions,
    GiftInventory,
    Billing,
}

impl Page {
    pub fn label(self) -> SharedString {
        match self {
            Self::MyAccount => phoenix_i18n::t!("settings.page.my_account"),
            Self::Profiles => phoenix_i18n::t!("settings.page.profiles"),
            Self::DataPrivacy => phoenix_i18n::t!("settings.page.privacy"),
            Self::PrivacySafety => phoenix_i18n::t!("settings.page.content_social"),
            Self::System => phoenix_i18n::t!("settings.page.system"),
            Self::ActivityPrivacy => phoenix_i18n::t!("settings.page.activity"),
            Self::Devices => phoenix_i18n::t!("settings.page.devices"),
            Self::Connections => phoenix_i18n::t!("settings.page.connections"),
            Self::Notifications => phoenix_i18n::t!("settings.page.notifications"),
            Self::Keybinds => phoenix_i18n::t!("settings.page.keybinds"),
            Self::Language => phoenix_i18n::t!("settings.page.language"),
            Self::Appearance => phoenix_i18n::t!("settings.page.appearance"),
            Self::Accessibility => phoenix_i18n::t!("settings.page.accessibility"),
            Self::VoiceVideo => phoenix_i18n::t!("settings.page.voice_video"),
            Self::Advanced => phoenix_i18n::t!("settings.page.advanced"),
            Self::RegisteredGames => phoenix_i18n::t!("sp.games"),
            Self::Clips => phoenix_i18n::t!("game.clips"),
            Self::GameOverlay => phoenix_i18n::t!("game.overlay"),
            Self::Nitro => phoenix_i18n::t!("settings.page.nitro"),
            Self::ServerBoost => phoenix_i18n::t!("settings.page.server_boost"),
            Self::Subscriptions => phoenix_i18n::t!("settings.page.subscriptions"),
            Self::GiftInventory => phoenix_i18n::t!("settings.page.gift_inventory"),
            Self::Billing => phoenix_i18n::t!("settings.page.billing"),
        }
    }
}

#[cfg(windows)]
const APPS_NAV: &[Page] = &[Page::RegisteredGames, Page::ActivityPrivacy, Page::Clips, Page::GameOverlay, Page::Connections];
#[cfg(not(windows))]
const APPS_NAV: &[Page] = &[Page::RegisteredGames, Page::ActivityPrivacy, Page::Connections];

pub const NAV: &[(&str, &[Page])] = &[
    ("settings.nav.user", &[Page::MyAccount, Page::DataPrivacy, Page::PrivacySafety, Page::Notifications]),
    ("settings.nav.billing", &[Page::Nitro, Page::ServerBoost, Page::Subscriptions, Page::GiftInventory, Page::Billing]),
    ("settings.nav.app", &[Page::VoiceVideo, Page::Appearance, Page::Accessibility, Page::System, Page::Language]),
    ("settings.nav.apps", APPS_NAV),
    ("", &[Page::Advanced]),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Nested {
    Mfa,
    Devices,
    Standing,
    FamilyCenter,
}

impl Nested {
    pub fn title(self) -> SharedString {
        match self {
            Self::Mfa => phoenix_i18n::t!("settings.account.mfa"),
            Self::Devices => phoenix_i18n::t!("settings.devices.title"),
            Self::Standing => phoenix_i18n::t!("settings.account.status"),
            Self::FamilyCenter => phoenix_i18n::t!("settings.account.family"),
        }
    }

    pub fn sub_index(self) -> usize {
        match self {
            Self::Mfa | Self::Devices => 1,
            Self::Standing => 2,
            Self::FamilyCenter => 3,
        }
    }
}

#[derive(Default)]
pub struct SettingsState {
    pub page: Page,
    pub confirm_logout: bool,
    pub show_changelog: bool,
    pub confirm_hwaccel: Option<bool>,
    pub error: Option<SharedString>,
    pub reveal_email: bool,
    pub reveal_phone: bool,
    pub toggles: std::collections::HashMap<&'static str, bool>,
    pub picks: std::collections::HashMap<&'static str, usize>,
    pub expanded: std::collections::HashSet<&'static str>,
    pub open_select: Option<&'static str>,
    pub search: Option<gpui::Entity<gpui_component::input::InputState>>,
    pub search_sub: Option<gpui::Subscription>,
    pub profile: Option<crate::editor::EditorState>,
    pub scroll: gpui::ScrollHandle,
    pub nested: Option<Nested>,
    pub active_section: usize,
    pub soundboard_volume_preview: Option<f32>,
    pub soundboard_target: u64,
    pub running_game_apps: Option<Result<Vec<String>, ()>>,
    pub scanning_games: bool,
    pub game_picker_open: bool,
    pub clips_sources: Option<Result<Vec<phoenix_backend::types::clips::Source>, String>>,
    pub clips_scanning: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nested_panels_light_their_sub_nav_row() {
        assert_eq!(Nested::Devices.sub_index(), 1);
        assert_eq!(Nested::Mfa.sub_index(), 1);
        assert_eq!(Nested::Standing.sub_index(), 2);
        assert_eq!(Nested::FamilyCenter.sub_index(), 3);
    }
}
