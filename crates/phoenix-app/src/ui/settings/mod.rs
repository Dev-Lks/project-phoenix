pub mod account;
pub mod nested;
pub use phoenix_settings_ui::sessions;
pub mod art;
pub mod authorized_apps;
pub mod connections;
mod rewards;
pub use phoenix_settings_ui::billing;
mod boost;
mod gift;
mod games;
mod game_media;
mod nitro;
mod pages;
pub mod subscriptions;
pub mod synced_map;
pub mod game_draft;
pub mod widget_add;
pub mod effects;
pub use phoenix_settings_ui::emoticons;
pub(crate) mod profile_editor;
pub mod collectible_picker;
pub mod collectibles;
pub use phoenix_settings_ui::profile_activity;
pub mod profile_widgets;
mod view;
pub(crate) mod voice;

use gpui::{Context, SharedString, actions};

use crate::app::PhoenixApp;

pub use view::render;

actions!(phoenix_settings, [OpenSettings]);

pub use crate::theme::AppTheme;
pub use phoenix_backend::types::synced::{SyncedSettings, SettingsPatch};

pub use phoenix_backend::types::local_prefs::{LocalPrefs, PROTECTED_WRITES};

pub const LOCAL_THEME: &str = "theme-local";

pub const LOCAL_CLIENT_THEME: &str = "client-theme-local";

pub fn client_source(prefs: &Prefs) -> Option<crate::theme::client_theme::Source> {
    use crate::theme::client_theme::{Source, by_id};
    let preset = |id: u64| u32::try_from(id).ok().and_then(by_id).map(Source::Preset);
    match prefs.local.ui.get(LOCAL_CLIENT_THEME) {
        Some(0) => None,
        Some(v) => preset(v - 1),
        None => match &prefs.synced.custom_theme {
            Some(t) => Some(Source::Custom(t.clone())),
            None => preset(*prefs.synced.proto.get("client-theme")?),
        },
    }
}

pub fn client_preset(prefs: &Prefs) -> Option<&'static crate::theme::client_theme::Preset> {
    match client_source(prefs)? {
        crate::theme::client_theme::Source::Preset(p) => Some(p),
        crate::theme::client_theme::Source::Custom(_) => None,
    }
}

pub fn effective_theme(prefs: &Prefs, os_dark: bool) -> AppTheme {
    if let Some(p) = client_preset(prefs) {
        return if p.light { AppTheme::Light } else { AppTheme::Dark };
    }
    let local = prefs.local.ui.get(LOCAL_THEME).and_then(|i| AppTheme::ALL.get(*i as usize)).copied();
    let base = match local {
        Some(t) if !prefs.local.flag("theme-devices", true) => t,
        _ => prefs.synced.theme,
    };
    if !prefs.local.flag("theme-sync", false) {
        return base;
    }
    match (os_dark, base) {
        (false, _) => AppTheme::Light,
        (true, AppTheme::Light) => AppTheme::Dark,
        (true, t) => t,
    }
}

pub use phoenix_settings_ui::state::Prefs;

pub fn load_prefs() -> Prefs {
    let local = LocalPrefs::load();
    crate::notifications::set_enabled(local.notifications_on());
    crate::sounds::sync_prefs(&local);
    crate::voice::dave_key::sync_prefs(&local);
    Prefs { synced: SyncedSettings::default(), local }
}

pub use phoenix_settings_ui::state::{NAV, Page};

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
    pub profile: Option<profile_editor::EditorState>,
    pub scroll: gpui::ScrollHandle,
    pub nested: Option<nested::Nested>,
    pub active_section: usize,
    pub soundboard_volume_preview: Option<f32>,
    pub soundboard_target: u64,
    pub running_game_apps: Option<Result<Vec<String>, ()>>,
    pub scanning_games: bool,
    pub game_picker_open: bool,
    pub clips_sources: Option<Result<Vec<crate::clips::Source>, String>>,
    pub clips_scanning: bool,
}

pub fn set_proto_bool(app: &mut PhoenixApp, id: &'static str, v: bool, cx: &mut Context<PhoenixApp>) {
    pages::set_proto_bool(app, id, v, cx);
}

pub fn open(app: &mut PhoenixApp, cx: &mut Context<PhoenixApp>) {
    if app.screen == crate::app::Screen::Main {
        app.settings = Some(SettingsState::default());
        nested::reset();
        view::reset_nav();
        account::fetch_sessions(app, cx);
        billing::fetch(app, cx);
        subscriptions::fetch(app, cx);
        authorized_apps::fetch(app, cx);
        connections::fetch(app, cx);
        boost::fetch(app, cx);
        cx.notify();
    }
}

pub fn open_action(app: &mut PhoenixApp, _: &OpenSettings, _: &mut gpui::Window, cx: &mut Context<PhoenixApp>) {
    open(app, cx);
}

pub fn on_escape(app: &mut PhoenixApp, cx: &mut Context<PhoenixApp>) -> bool {
    let Some(s) = app.settings.as_mut() else { return false };
    if widget_add::close() {
        cx.notify();
        return true;
    }
    if s.page == Page::Profiles {
        if profile_editor::on_escape(s) {
            app.settings = None;
        }
        cx.notify();
        return true;
    }
    if authorized_apps::close_confirm() {
        cx.notify();
        return true;
    }
    if s.confirm_hwaccel.is_some() {
        s.confirm_hwaccel = None;
    } else if s.show_changelog {
        s.show_changelog = false;
    } else if s.confirm_logout {
        s.confirm_logout = false;
    } else if s.open_select.is_some() {
        s.open_select = None;
    } else {
        app.settings = None;
    }
    cx.notify();
    true
}

pub fn on_ready(app: &mut PhoenixApp, cx: &mut Context<PhoenixApp>) {
    let fut = app.backend.load_settings();
    cx.spawn(async move |this, cx| {
        let res = fut.await;
        let _ = this.update(cx, |this, cx| {
            if let Ok(s) = res {
                crate::i18n::set_locale(&s.locale);
                this.prefs.synced = s;
                this.chat.style_gen = u32::MAX;
                cx.notify();
            }
        });
    })
    .detach();
}

pub fn save(app: &mut PhoenixApp, patch: SettingsPatch, cx: &mut Context<PhoenixApp>) {
    let before = app.prefs.synced.clone();
    app.prefs.synced.apply(&patch);
    let fut = app.backend.save_settings(patch);
    cx.notify();
    cx.spawn(async move |this, cx| {
        let res = fut.await;
        let _ = this.update(cx, |this, cx| {
            match res {
                Ok(mut s) => {
                    for (k, v) in &this.prefs.synced.proto {
                        s.proto.entry(*k).or_insert(*v);
                    }
                    for (k, v) in &this.prefs.synced.rest {
                        s.rest.entry(*k).or_insert(*v);
                    }
                    crate::i18n::set_locale(&s.locale);
                    this.prefs.synced = s
                }
                Err(e) => {
                    crate::i18n::set_locale(&before.locale);
                    this.prefs.synced = before;
                    if let Some(st) = this.settings.as_mut() {
                        st.error = Some(e.0.into());
                    }
                }
            }
            cx.notify();
        });
    })
    .detach();
}

pub fn update_local(app: &mut PhoenixApp, f: impl FnOnce(&mut LocalPrefs), cx: &mut Context<PhoenixApp>) {
    f(&mut app.prefs.local);
    if app.clips.active() && !app.prefs.local.flag(crate::clips::ENABLED, false) {
        app.clips.stop();
    }
    if crate::ui::game_overlay::is_open() && !app.prefs.local.flag(crate::ui::game_overlay::ENABLED, false) {
        crate::ui::game_overlay::close(cx);
    }
    crate::notifications::set_enabled(app.prefs.local.notifications_on());
    crate::sounds::sync_prefs(&app.prefs.local);
    crate::voice::dave_key::sync_prefs(&app.prefs.local);
    app.prefs.local.save();
    cx.notify();
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn local_prefs_roundtrip_and_clamp() {
        let p = LocalPrefs { font_size: 20., zoom: 125, desktop_notifications: false, ..Default::default() };
        assert_eq!(LocalPrefs::from_json(&p.to_json()), p);
        let c = LocalPrefs::from_json(&json!({"font_size": 99, "zoom": 10}));
        assert_eq!((c.font_size, c.zoom), (24., 50));
        assert_eq!(LocalPrefs::from_json(&json!(null)), LocalPrefs::default());
    }

    #[test]
    fn patches_apply() {
        let mut s = SyncedSettings::default();
        s.apply(&SettingsPatch::Theme(AppTheme::Onyx));
        s.apply(&SettingsPatch::DeveloperMode(true));
        assert_eq!(s.theme, AppTheme::Onyx);
        assert!(s.developer_mode);
    }

    #[test]
    fn device_theme_and_local_theme() {
        let mut p = Prefs::default();
        p.synced.theme = AppTheme::Onyx;
        assert_eq!(effective_theme(&p, false), AppTheme::Onyx);
        p.local.ui.insert("theme-sync".into(), 1);
        assert_eq!(effective_theme(&p, false), AppTheme::Light);
        assert_eq!(effective_theme(&p, true), AppTheme::Onyx);
        p.synced.theme = AppTheme::Light;
        assert_eq!(effective_theme(&p, true), AppTheme::Dark);
        p.local.ui.insert("theme-sync".into(), 0);
        p.local.ui.insert(LOCAL_THEME.into(), 1);
        assert_eq!(effective_theme(&p, true), AppTheme::Light);
        p.local.ui.insert("theme-devices".into(), 0);
        assert_eq!(effective_theme(&p, true), AppTheme::Ash);
    }
}
