use gpui::{AnyElement, Context, FontWeight, IntoElement, ParentElement, SharedString, Styled, div, prelude::*};

use phoenix_settings_ui::system_view::slider_row;

use super::{AppTheme, LocalPrefs, Page, SettingsPatch, SyncedSettings, save, update_local};
use crate::{
    app::PhoenixApp,
    theme::{c, generated::idx, tok, z},
    ui::controls::{self, BtnKind},
};

type Cx<'a> = Context<'a, PhoenixApp>;

pub static VOICE_SOUNDS: &[B] = &[B::Collapse(
    "vo-sounds",
    4,
    &[
        B::Sound("snd-deafen", "sp.snd.deafen"),
        B::Sound("snd-undeafen", "sp.snd.undeafen"),
        B::Sound("snd-mute", "sp.snd.mute"),
        B::Sound("snd-unmute", "sp.snd.unmute"),
        B::Sound("snd-camera_on", "sp.snd.camera_on"),
        B::Sound("snd-camera_off", "sp.snd.camera_off"),
        B::Sound("snd-disconnect", "sp.snd.disconnect"),
        B::Sound("snd-ptt_start", "sp.snd.ptt_start"),
        B::Sound("snd-ptt_stop", "sp.snd.ptt_stop"),
        B::Sound("snd-user_join", "sp.snd.user_join"),
        B::Sound("snd-user_leave", "sp.snd.user_leave"),
        B::Sound("snd-user_moved", "sp.snd.user_moved"),
        B::Sound("snd-call_calling", "sp.snd.call_calling"),
        B::Sound("snd-stream_started", "sp.snd.stream_started"),
        B::Sound("snd-stream_ended", "sp.snd.stream_ended"),
        B::Sound("snd-stream_user_joined", "sp.snd.stream_user_joined"),
        B::Sound("snd-stream_user_left", "sp.snd.stream_user_left"),
        B::Sound("snd-activity_launch", "sp.snd.activity_launch"),
        B::Sound("snd-activity_end", "sp.snd.activity_end"),
        B::Sound("snd-activity_user_join", "sp.snd.activity_user_join"),
        B::Sound("snd-activity_user_left", "sp.snd.activity_user_left"),
        B::Sound("snd-reconnect", "sp.snd.reconnect"),
    ],
)];

pub(super) use phoenix_settings_ui::dropdown::{dropdown, dropdown_with};
pub use phoenix_settings_ui::blocks::*;
pub type B = phoenix_settings_ui::blocks::B<PhoenixApp>;

pub fn titles(p: Page) -> Vec<SharedString> {
    blocks(p).iter().filter_map(|b| if let B::Title(t) = b { Some(tr(t)) } else { None }).collect()
}

pub fn matches(p: Page, q: &str) -> bool {
    if q.is_empty() || p.label().to_lowercase().contains(q) {
        return true;
    }
    let mut keys = Vec::new();
    push_texts(blocks(p), &mut keys);
    keys.extend(extra_search(p).iter().copied());
    keys.iter().filter(|k| !k.is_empty()).any(|k| tr(k).to_lowercase().contains(q))
}

fn extra_search(p: Page) -> &'static [&'static str] {
    match p {
        Page::MyAccount => &[
            "settings.account.mfa",
            "settings.account.devices",
            "settings.account.age_group",
            "settings.account.family",
            "settings.account.family_setup",
            "settings.account.disable",
            "settings.account.close",
            "settings.account.info",
            "settings.account.display_name",
            "settings.account.username",
            "settings.account.email",
            "settings.account.phone",
            "settings.account.security",
            "settings.account.password",
            "settings.account.status",
        ],
        Page::Profiles => &["sp.pf.nameplate", "sp.pf.avatar", "sp.pf.name_style", "sp.pf.theme", "sp.pf.effect"],
        Page::VoiceVideo => &[
            "sp.vo.t1",
            "sp.vo.t2",
            "voice.input_device",
            "voice.output_device",
            "voice.input_volume",
            "voice.output_volume",
            "voice.mic_test",
            "voice.input_mode",
            "voice.sensitivity",
            "voice.echo",
            "voice.noise",
            "voice.agc",
            "voice.attenuation",
        ],
        Page::Devices => &["settings.devices.current"],
        _ => &[],
    }
}

const NONE: &[B] = &[];

pub fn blocks(p: Page) -> &'static [B] {
    match p {
        Page::DataPrivacy => DATA,
        Page::PrivacySafety => phoenix_settings_ui::privacy_notifications::Pages::<PhoenixApp>::PRIVACY,
        Page::Notifications => phoenix_settings_ui::privacy_notifications::Pages::<PhoenixApp>::NOTIFICATIONS,
        Page::Appearance => APPEARANCE,
        Page::Accessibility => A11Y,
        Page::System | Page::Keybinds => SYSTEM,
        Page::Language => LANGUAGE,
        Page::ActivityPrivacy => ACTIVITY,
        Page::Connections => CONNECTIONS,
        Page::Advanced => DEVELOPER,
        Page::Profiles => PROFILES,
        Page::RegisteredGames => GAMES,
        Page::Clips => super::game_media::CLIPS,
        Page::GameOverlay => super::game_media::OVERLAY,
        Page::Nitro => NITRO,
        Page::ServerBoost => BOOST,
        Page::Subscriptions => SUBSCRIPTIONS,
        Page::GiftInventory => GIFTS,
        Page::Billing => BILLING,
        _ => NONE,
    }
}

static GAMES: &[B] = &[
    B::Title("sp.rg.current"),
    B::Custom("sp.rg.none", super::games::current),
    B::Divider,
    B::Title("sp.rg.added"),
    B::Lead("sp.rg.igdb"),
    B::Custom("sp.rg.added", super::games::added),
    B::Divider,
    B::Related("user-profile", "settings.page.activity", "sp.rg.related_d", Page::ActivityPrivacy),
];

static NITRO: &[B] = &[B::Custom("sp.ni.title", phoenix_settings_ui::nitro::page::<crate::app::PhoenixApp>)];

static BOOST: &[B] = &[B::Custom("sp.bo.title", super::boost::page)];
static SUBSCRIPTIONS: &[B] = &[B::Custom("sp.su.title", phoenix_settings_ui::gift::subscriptions::<PhoenixApp>)];
static GIFTS: &[B] = &[
    B::Custom("sp.gi.buy", phoenix_settings_ui::gift::promo::<PhoenixApp>),
    B::Divider,
    B::Title("sp.gi.codes"),
    B::Custom("sp.gi.code_label", phoenix_settings_ui::gift::redeem::<PhoenixApp>),
    B::Divider,
    B::Title("sp.gi.badge"),
    B::Custom("sp.gi.footer", phoenix_settings_ui::gift::badges::<PhoenixApp>),
    B::Divider,
    B::Title("sp.gi.bought"),
    B::Custom("sp.gi.none", phoenix_settings_ui::gift::purchased::<PhoenixApp>),
];
static BILLING: &[B] = phoenix_settings_ui::billing_view::Billing::<PhoenixApp>::PAGE;

static DATA: &[B] = &[
    B::Title("sp.data.t1"),
    B::Custom("sp.data.core", |_, _| {
        item(tr("sp.data.core"), Some(super::account::linked_desc(tr("sp.data.core_d"))), None, false).into_any_element()
    }),
    B::Switch("data-improve", "sp.data.improve", "sp.data.improve_d", Bind::Proto),
    B::Switch("data-personalize", "sp.data.personalize", "sp.data.personalize_d", Bind::Proto),
    B::Switch("data-sponsored", "sp.data.sponsored", "sp.data.sponsored_d", Bind::Proto),
    B::Switch("data-third", "sp.data.third", "sp.data.third_d", Bind::Proto),
    B::Switch("data-discovery", "sp.data.discovery", "sp.data.discovery_d", Bind::Proto),
    B::Switch("data-clips", "sp.data.clips", "sp.data.clips_d", Bind::Proto),
    B::Action("sp.data.request", "sp.data.request_d", "sp.data.request_b", false),
    B::Related("game-controller", "sp.games", "sp.games_d", Page::RegisteredGames),
    B::Divider,
    B::Title("sp.data.t2"),
    B::Lead("sp.data.t2_d"),
    B::Radios(
        "share-profile",
        "sp.data.share_profile",
        "",
        &[("sp.data.sp_all", "sp.data.sp_all_d"), ("sp.data.sp_small", "sp.data.sp_small_d"), ("sp.data.sp_friends", "sp.data.sp_friends_d")],
        Pick::Proto,
    ),
    B::Switch("share-update", "sp.data.share_update", "sp.data.share_update_d", Bind::Proto),
    B::Related("user-profile", "settings.page.activity", "sp.activity_related_d", Page::ActivityPrivacy),
    B::Divider,
    B::Title("sp.data.t3"),
    B::Switch("e2ee-codes", "sp.data.codes", "sp.data.codes_d", Bind::Pref(false)),
];

fn theme_row(app: &PhoenixApp, cx: &mut Context<'_, PhoenixApp>) -> AnyElement {
    let theme = crate::theme::active();
    let gradient = super::client_source(&app.prefs).is_some();
    div()
        .flex()
        .flex_col()
        .pt(z(16.))
        .child(title_text(tr("sp.ap.defaults")).font_weight(FontWeight::SEMIBOLD).pb(z(24.)))
        .child(
            div()
                .flex()
                .gap(z(8.))
                .children(AppTheme::ALL.map(|t| {
                    super::view::theme_card(t, t == theme && !gradient).on_click(cx.listener(move |a, _, _, cx| pick_theme(a, t, cx)))
                }))
                .child(
                    div()
                        .id("theme-sync-os")
                        .size(z(48.))
                        .flex_none()
                        .rounded(z(8.))
                        .bg(c(theme.swatch()))
                        .border_1()
                        .border_color(c(tok(idx::INTERACTIVE_TEXT_DEFAULT)))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .on_click(cx.listener(|a, _, _, cx| {
                            update_local(a, |p| {
                                p.ui.insert("theme-sync".into(), 1);
                            }, cx)
                        }))
                        .child(gpui::svg().path(crate::icons::path("refresh")).size(z(24.)).text_color(c(tok(idx::INTERACTIVE_TEXT_DEFAULT)))),
                ),
        )
        .into_any_element()
}

fn pick_theme(app: &mut PhoenixApp, t: AppTheme, cx: &mut Cx) {
    if super::client_source(&app.prefs).is_some() {
        update_local(app, |p| {
            p.ui.insert(super::LOCAL_CLIENT_THEME.into(), 0);
        }, cx);
    }
    if app.prefs.local.flag("theme-sync", false) {
        update_local(app, |p| {
            p.ui.insert("theme-sync".into(), 0);
        }, cx);
    }
    if app.prefs.local.flag("theme-devices", true) {
        save(app, SettingsPatch::Theme(t), cx);
    } else {
        let ix = AppTheme::ALL.iter().position(|x| *x == t).unwrap_or(0) as u64;
        update_local(app, |p| {
            p.ui.insert(super::LOCAL_THEME.into(), ix);
        }, cx);
    }
}

static APPEARANCE: &[B] = &[
    B::Custom("sp.ap.t1", phoenix_settings_ui::appearance::theme_title::<PhoenixApp>),
    B::Switch("theme-sync", "sp.ap.sync", "sp.ap.sync_d", Bind::Pref(false)),
    B::Custom("sp.ap.defaults", theme_row),
    B::Custom("sp.ap.banner", phoenix_settings_ui::appearance::theme_banner::<PhoenixApp>),
    B::Custom("sp.ap.limited", phoenix_settings_ui::appearance::limited_theme::<PhoenixApp>),
    B::Custom("sp.ap.colors", phoenix_settings_ui::appearance::nitro_themes::<PhoenixApp>),
    B::Switch("theme-devices", "sp.ap.sync_devices", "", Bind::Pref(true)),
    B::Switch("theme-profiles", "sp.ap.apply_profiles", "", Bind::Pref(false)),
    B::Related("help", "settings.page.accessibility", "sp.ap.a11y_d", Page::Accessibility),
    B::Divider,
    B::Custom("sp.ap.icon", phoenix_settings_ui::appearance::nitro_app_icon::<PhoenixApp>),
    B::Divider,
    B::Title("sp.ap.t2"),
    B::Legend("sp.ap.media"),
    B::Switch("media-links", "sp.ap.links", "", Bind::Proto),
    B::Switch("media-uploads", "sp.ap.uploads", "", Bind::Proto),
    B::Switch("embeds", "sp.ap.embeds", "", Bind::Proto),
    B::Switch("reactions", "sp.ap.reactions", "", Bind::Proto),
    B::Select("spoilers", "sp.ap.spoilers", "", &["sp.ap.sp_click", "sp.ap.sp_always", "sp.ap.sp_mod"], Pick::Proto),
    B::Switch("split-threads", "sp.ap.split", "", Bind::Proto),
    B::Switch("avatars", "sp.ap.avatars", "sp.ap.avatars_d", Bind::Proto),
    B::Switch("favs", "sp.ap.favs", "sp.ap.favs_d", Bind::Proto),
    B::Related("help", "settings.page.accessibility", "sp.ap.density_d", Page::Accessibility),
    B::Divider,
    B::Title("sp.ap.t3"),
    B::Switch("md-preview", "sp.ap.preview", "", Bind::Proto),
    B::Switch("emoticons", "sp.ap.emoticons", "sp.ap.emoticons_d", Bind::Proto),
    B::Switch("ac-stickers", "sp.ap.stickers", "", Bind::Proto),
    B::Switch("ac-games", "sp.ap.games_ac", "", Bind::Proto),
    B::Switch("send-btn", "sp.ap.send_btn", "", Bind::Pref(false)),
    B::Divider,
    B::Title("sp.ap.t4"),
    B::Radios("dm-search", "sp.ap.dm_search", "", &[("sp.ap.dm_sel", ""), ("sp.ap.dm_all", "")], Pick::Proto),
    B::Divider,
    B::Title("sp.ap.t5"),
    B::Switch("streamer", "sp.ap.streamer", "sp.ap.streamer_d", Bind::Pref(false)),
    B::Switch("streamer-auto", "sp.ap.streamer_auto", "", Bind::Pref(true)),
    B::Legend("sp.ap.streamer_when"),
    B::Switch("st-info", "sp.ap.hide_info", "", Bind::Pref(true)),
    B::Switch("st-invites", "sp.ap.hide_invites", "", Bind::Pref(true)),
    B::Switch("st-sounds", "sp.ap.no_sounds", "", Bind::Pref(true)),
    B::Switch("st-notifs", "sp.ap.no_notifs", "", Bind::Pref(true)),
];

fn density_idx(p: &SyncedSettings) -> usize {
    crate::theme::Density::ALL.iter().position(|d| *d == p.density).unwrap_or(0)
}

static A11Y: &[B] = &[
    B::Custom("sp.ac.preview", phoenix_settings_ui::system_view::a11y_preview::<PhoenixApp>),
    B::Title("sp.ac.t1"),
    B::Custom("sp.ac.font", |app, cx| {
        let fs = app.prefs.local.font_size;
        slider_row(
            "sp.ac.font",
            "sp.ac.font_d",
            super::view::slider("font", &[12., 14., 15., 16., 18., 20., 24.], "px", fs, 16., |a, v, cx| update_local(a, |p| p.font_size = v, cx), cx),
        )
    }),
    B::Switch("underline", "sp.ac.underline", "sp.ac.underline_d", Bind::Pref(false)),
    B::Switch("name-styles", "sp.ac.name_styles", "sp.ac.name_styles_d", Bind::Pref(true)),
    B::Divider,
    B::Title("sp.ac.t2"),
    B::Radios(
        "density",
        "settings.appearance.density",
        "sp.ac.density_d",
        &[("settings.density.compact", ""), ("settings.density.default", ""), ("settings.density.cozy", "")],
        Pick::Synced(density_idx, |i| SettingsPatch::Density(crate::theme::Density::ALL[i.min(2)])),
    ),
    B::Radios(
        "display",
        "sp.ac.display",
        "sp.ac.display_d",
        &[("sp.ac.d_default", ""), ("sp.ac.d_compact", "")],
        Pick::Synced(|s| s.compact as usize, |i| SettingsPatch::Compact(i == 1)),
    ),
    B::Custom("sp.ac.zoom", |app, cx| {
        let zoom = app.prefs.local.zoom as f32;
        slider_row(
            "sp.ac.zoom",
            "sp.ac.zoom_d",
            super::view::slider(
                "zoom",
                &crate::shortcuts::ZOOM_SCALES.map(|v| v as f32),
                "",
                zoom,
                crate::shortcuts::ZOOM_DEFAULT as f32,
                |a, v, cx| update_local(a, |p| p.zoom = v as _, cx),
                cx,
            ),
        )
    }),
    B::Divider,
    B::Title("sp.ac.t3"),
    B::Custom("sp.ac.sat", |app, cx| {
        let sat = app.prefs.local.saturation as f32;
        slider_row(
            "sp.ac.sat",
            "sp.ac.sat_d",
            super::view::slider(
                "sat",
                &[0., 10., 20., 30., 40., 50., 60., 70., 80., 90., 100.],
                "%",
                sat,
                100.,
                |a, v, cx| update_local(a, |p| p.saturation = v as _, cx),
                cx,
            ),
        )
    }),
    B::Switch("sat-custom", "sp.ac.sat_custom", "sp.ac.sat_custom_d", Bind::Pref(false)),
    B::Switch("contrast", "sp.ac.contrast", "sp.ac.contrast_d", Bind::Pref(false)),
    B::Select("roles", "sp.ac.roles", "sp.ac.roles_d", &["sp.ac.r_names", "sp.ac.r_next", "sp.ac.r_none"], Pick::Pref(0)),
    B::Switch("indicators", "sp.ac.indicators", "sp.ac.indicators_d", Bind::Pref(false)),
    B::Related("emoji", "settings.page.appearance", "sp.ac.appearance_d", Page::Appearance),
    B::Divider,
    B::Title("sp.ac.t4"),
    B::Switch("reduced-motion", "sp.ac.motion", "sp.ac.motion_d", Bind::Local(|p| super::effects::effective_reduced_motion(p, super::effects::os_reduced_motion()), |p, v| {
        p.reduced_motion = v;
        p.ui.insert("motion-sync".into(), 0);
    })),
    B::Switch("motion-sync", "sp.ac.motion_sync", "", Bind::Local(|p| p.flag("motion-sync", true), |p, v| {
        if !v {
            p.reduced_motion = super::effects::os_reduced_motion();
        }
        p.ui.insert("motion-sync".into(), u64::from(v));
    })),
    B::Switch("gifs", "sp.ac.gifs", "", Bind::Proto),
    B::Switch("anim-emoji", "sp.ac.anim_emoji", "", Bind::Proto),
    B::Radios(
        "stickers",
        "sp.ac.stickers",
        "",
        &[("sp.ac.st_always", ""), ("sp.ac.st_inter", "sp.ac.st_inter_d"), ("sp.ac.st_never", "")],
        Pick::Proto,
    ),
    B::Divider,
    B::Title("sp.ac.t5"),
    B::Switch("alt-text", "sp.ac.alt", "sp.ac.alt_d", Bind::Proto),
    B::Switch("legacy-input", "sp.ac.legacy", "sp.ac.legacy_d", Bind::Proto),
];

static SYSTEM: &[B] = &[
    B::Title("sp.sy.t1"),
    B::Switch("startup", "sp.sy.startup", "", Bind::Os(crate::autostart::is_installed, crate::autostart::set)),
    B::Switch("tray", "sp.sy.tray", "sp.sy.tray_d", Bind::Local(|p| p.minimize_to_tray, |p, v| p.minimize_to_tray = v)),
    B::Switch("hwaccel", "sp.sy.hwaccel", "sp.sy.hwaccel_d", Bind::Pref(true)),
    B::Custom("sp.sy.hwaccel", phoenix_settings_ui::system_view::hwaccel_banner::<PhoenixApp>),
    B::Divider,
    B::Title("sp.sy.updates"),
    B::Switch("beta-channel", "sp.sy.beta_channel", "sp.sy.beta_channel_d", Bind::Local(|p| p.beta_channel, |p, v| p.beta_channel = v)),
    B::Custom("sp.sy.updates", updates_section),
    B::Divider,
    B::Custom("sp.sy.t2", phoenix_settings_ui::keybinds_view::custom_keybinds::<PhoenixApp>),
    B::Divider,
    B::Title("sp.sy.t3"),
    B::KeyGroup("", "", &[("sp.kb.show", &["ctrl", "/"])]),
    B::KeyGroup(
        "sp.kb.g_msg",
        "sp.kb.g_msg_d",
        &[
            ("sp.kb.edit", &["e"]),
            ("sp.kb.delete", &["backspace"]),
            ("sp.kb.pin", &["p"]),
            ("sp.kb.react", &["+"]),
            ("sp.kb.reply", &["r"]),
            ("sp.kb.forward", &["f"]),
            ("sp.kb.copy", &["ctrl", "c"]),
            ("sp.kb.unread", &["alt", "enter"]),
            ("sp.kb.focus", &["esc"]),
        ],
    ),
    B::KeyGroup(
        "sp.kb.g_nav",
        "",
        &[
            ("sp.kb.servers", &["ctrl", "alt", "↑ ↓"]),
            ("sp.kb.channels", &["alt", "↑ ↓"]),
            ("sp.kb.history", &["alt", "← →"]),
            ("sp.kb.unreads", &["alt", "shift", "↑ ↓"]),
            ("sp.kb.mentions", &["ctrl", "shift", "alt", "↑ ↓"]),
            ("sp.kb.call", &["ctrl", "shift", "alt", "v"]),
            ("sp.kb.last", &["ctrl", "alt", "→"]),
            ("sp.kb.switcher", &["ctrl", "k"]),
            ("sp.kb.create", &["ctrl", "shift", "n"]),
        ],
    ),
    B::KeyGroup(
        "sp.kb.g_chat",
        "",
        &[
            ("sp.kb.server_read", &["shift", "esc"]),
            ("sp.kb.channel_read", &["esc"]),
            ("sp.kb.group", &["ctrl", "shift", "t"]),
            ("sp.kb.pins", &["ctrl", "p"]),
            ("sp.kb.inbox", &["ctrl", "i"]),
            ("sp.kb.members", &["ctrl", "u"]),
            ("sp.kb.emoji", &["ctrl", "e"]),
            ("sp.kb.gif", &["ctrl", "g"]),
            ("sp.kb.sticker", &["ctrl", "s"]),
            ("sp.kb.scroll", &["page up", "page down"]),
            ("sp.kb.oldest", &["shift", "page up"]),
            ("sp.kb.upload", &["ctrl", "shift", "u"]),
        ],
    ),
    B::KeyGroup(
        "sp.kb.g_voice",
        "",
        &[
            ("sp.kb.mute", &["ctrl", "shift", "m"]),
            ("sp.kb.deafen", &["ctrl", "shift", "d"]),
            ("sp.kb.answer", &["ctrl", "enter"]),
            ("sp.kb.decline", &["esc"]),
        ],
    ),
    B::KeyGroup(
        "sp.kb.g_misc",
        "",
        &[("sp.kb.help", &["ctrl", "shift", "h"]), ("sp.kb.search", &["ctrl", "f"]), ("sp.kb.settings", &["ctrl", ","])],
    ),
    B::Divider,
    B::Title("sp.sy.t4"),
    B::Action("sp.sy.perf", "sp.sy.perf_d", "sp.sy.capture", false),
];

static LANGUAGE: &[B] = &[
    B::Custom("sp.la.select", phoenix_settings_ui::system_view::language_row::<PhoenixApp>),
    B::Radios("time-format", "sp.la.time", "", &[("sp.la.auto", ""), ("sp.la.h12", ""), ("sp.la.h24", "")], Pick::Proto),
];

static ACTIVITY: &[B] = &[
    B::Title("sp.at.t1"),
    B::Switch("act-share", "sp.at.share", "sp.at.share_d", Bind::Proto),
    B::Switch("act-online", "sp.at.online", "sp.at.online_d", Bind::Proto),
    B::Switch("act-stream", "sp.at.stream", "sp.at.stream_d", Bind::Proto),
    B::Related("game-controller", "sp.games", "sp.games_d", Page::RegisteredGames),
    B::Divider,
    B::Title("sp.at.t2"),
    B::Radios("act-where", "sp.at.auto", "sp.at.auto_d", &[("sp.at.a_all", ""), ("sp.at.a_small", ""), ("sp.at.a_none", "")], Pick::Proto),
    B::Related("lock", "settings.page.privacy", "sp.data.t2_d", Page::DataPrivacy),
    B::Divider,
    B::Title("sp.at.t3"),
    B::Lead("sp.at.t3_d"),
    B::Switch("act-friends", "sp.at.friends", "sp.at.friends_d", Bind::Proto),
    B::Switch("act-voice", "sp.at.voice", "sp.at.voice_d", Bind::Proto),
];

static CONNECTIONS: &[B] = &[
    B::Title("sp.cn.t1"),
    B::Lead("sp.cn.t1_d"),
    B::Custom("sp.cn.add", phoenix_settings_ui::system_view::connection_tiles::<PhoenixApp>),
    B::Custom("sp.cn.empty", super::connections::render),
    B::Divider,
    B::Title("sp.cn.t2"),
    B::Lead("sp.cn.t2_d"),
    B::Custom("sp.cn.t2", super::authorized_apps::render),
];

static DEVELOPER: &[B] = &[
    B::Switch(
        "dev-mode",
        "settings.advanced.dev_mode",
        "sp.dv.mode_d",
        Bind::Synced(|s| s.developer_mode, SettingsPatch::DeveloperMode),
    ),
    B::Switch("app-test", "sp.dv.test", "sp.dv.test_d", Bind::Ui(false)),
    B::Switch(
        super::PROTECTED_WRITES,
        "sp.dv.protected",
        "sp.dv.protected_d",
        Bind::Local(LocalPrefs::protected_writes, |p, v| {
            p.ui.insert(super::PROTECTED_WRITES.to_owned(), u64::from(v));
            crate::actions::guard::set_writes_enabled(v);
        }),
    ),
];

static PROFILES: &[B] = &[B::Custom("sp.pf.main", |app, _| super::view::profiles(app).into_any_element())];

fn updates_section(app: &PhoenixApp, cx: &mut Cx) -> AnyElement {
    use crate::updater::{self, UpdateStatus};
    let status = updater::status();
    let beta = app.prefs.local.beta_channel;
    let status_text: SharedString = match &status {
        UpdateStatus::Idle => format!("Discord Phoenix v{}", crate::diagnostics::VERSION).into(),
        UpdateStatus::Checking => crate::t!("update.checking"),
        UpdateStatus::UpToDate => format!("{} (v{})", crate::t!("update.up_to_date"), crate::diagnostics::VERSION).into(),
        UpdateStatus::Available(r)
        | UpdateStatus::Downloading { release: r, .. }
        | UpdateStatus::Verifying(r)
        | UpdateStatus::ReadyToRestart { release: r, .. }
        | UpdateStatus::Installed { release: r, .. } => format!("{} {}", crate::t!("update.available_short"), r.tag).into(),
        UpdateStatus::Error(e) => e.clone().into(),
    };
    let status_color = match &status {
        UpdateStatus::Available(_) | UpdateStatus::ReadyToRestart { .. } | UpdateStatus::Installed { .. } => idx::TEXT_FEEDBACK_WARNING,
        UpdateStatus::Error(_) => idx::TEXT_FEEDBACK_CRITICAL,
        _ => idx::TEXT_SUBTLE,
    };
    let check_btn = controls::button(eid("check-updates"), crate::t!("update.check_now"), BtnKind::Secondary)
        .on_click(cx.listener(move |_, _, _, cx| updater::spawn_check(beta, cx)));
    let has_release = status.release().is_some();
    let mut row = div()
        .flex()
        .items_center()
        .justify_between()
        .gap(z(12.))
        .child(div().flex_1().min_w_0().text_size(z(14.)).line_height(z(18.)).text_color(c(tok(status_color))).child(status_text))
        .child(check_btn);
    if has_release {
        row = row.child(
            controls::button(eid("view-update"), crate::t!("update.view_update"), BtnKind::Warning).on_click(cx.listener(|_, _, w, cx| {
                crate::actions::open_modal(crate::ui::modals::Modal::Update, Some(w));
                cx.notify();
            })),
        );
    }
    row.into_any_element()
}

#[cfg(test)]
mod search_tests {
    use super::*;

    static SAMPLE: &[B] = &[
        B::Title("settings.account.security"),
        B::Lead("settings.account.family_d"),
        B::Action("settings.account.password", "", "", false),
        B::Action("settings.account.devices", "", "", false),
        B::Divider,
        B::Title("settings.account.family"),
        B::Action("settings.account.family_setup", "", "", false),
    ];

    fn titles(v: &[&B]) -> Vec<String> {
        v.iter()
            .map(|b| match b {
                B::Title(t) | B::Lead(t) => (*t).to_owned(),
                B::Action(t, ..) => (*t).to_owned(),
                B::Divider => "-".to_owned(),
                _ => "?".to_owned(),
            })
            .collect()
    }

    #[test]
    fn empty_query_keeps_everything() {
        assert_eq!(filter(SAMPLE, "").len(), SAMPLE.len());
    }

    #[test]
    fn query_keeps_matching_rows_under_their_title() {
        let q = tr("settings.account.devices").to_lowercase();
        assert_eq!(titles(&filter(SAMPLE, &q)), ["settings.account.security", "settings.account.devices"]);
    }

    #[test]
    fn matching_title_keeps_its_whole_section() {
        let q = tr("settings.account.family").to_lowercase();
        let got = titles(&filter(SAMPLE, &q));
        assert!(got.ends_with(&["settings.account.family".to_owned(), "settings.account.family_setup".to_owned()]));
    }
}
