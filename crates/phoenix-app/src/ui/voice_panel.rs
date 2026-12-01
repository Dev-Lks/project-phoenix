use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, Context, Div, Entity, Pixels, Point, SharedString, Window, div,
    prelude::*, px,
};

use crate::app::PhoenixApp;
use crate::model::{Channel, Id, User};

pub use crate::voice::prefs::PROFILE_STUDIO;
pub use phoenix_backend::voice_flags::{channel_has_video, flags, set_flags};
pub use phoenix_voice_ui::panel::*;
pub use phoenix_voice_ui::panel_host::VoicePanelHost;
pub use phoenix_voice_ui::panel_ui::*;
pub use phoenix_voice_ui::panel_view::*;

thread_local! {
    static ENLARGE: Cell<Option<bool>> = const { Cell::new(None) };
    static ENLARGE_FETCHING: Cell<bool> = const { Cell::new(false) };
}

pub fn set_target_size_experiment(list: &[(u32, i64)]) {
    let on = phoenix_api::rest::experiments::bucket(
        list,
        phoenix_api::rest::experiments::A11Y_TARGET_SIZE,
    ) >= 1;
    ENLARGE.with(|e| e.set(Some(on)));
}

pub fn enlarge_targets(app: &PhoenixApp, cx: &mut Context<PhoenixApp>) -> bool {
    if let Some(on) = ENLARGE.with(Cell::get) {
        return on;
    }
    if !ENLARGE_FETCHING.with(|f| f.replace(true)) {
        let fut = app.backend.user_experiments();
        cx.spawn(async move |this, cx| {
            let res = fut.await;
            let _ = this.update(cx, |_, cx| {
                match res {
                    Ok(list) => set_target_size_experiment(&list),
                    Err(_) => ENLARGE.with(|e| e.set(Some(false))),
                }
                cx.notify();
            });
        })
        .detach();
    }
    false
}

pub fn close_popout() -> bool {
    phoenix_voice_ui::panel_ui::close_popout::<PhoenixApp>()
}

pub fn media_failure_modal(failure: &crate::voice::MediaFailure, screen: bool) {
    let title = if screen {
        crate::t!("golive.unavailable")
    } else {
        crate::t!("voice.camera_start_failed")
    };
    let (title, body) = match failure {
        crate::voice::MediaFailure::NoDevice => (
            crate::t!("voice.camera_unavailable"),
            crate::t!("voice.no_camera_detected"),
        ),
        crate::voice::MediaFailure::NoFfmpeg => (title, crate::t!("voice.ffmpeg_missing")),
        crate::voice::MediaFailure::Other(e) => (title, SharedString::from(e.clone())),
    };
    crate::actions::open_modal(
        crate::ui::modals::Modal::Form(crate::ui::modals::Form {
            title,
            subtitle: Some(body),
            fields: Vec::new(),
            choices: Vec::new(),
            choice: None,
            check: None,
            submit: crate::t!("common.okay"),
            danger: false,
            preview: None,
            width: 440.,
            on_submit: Rc::new(|_, _, _, _| {}),
        }),
        None,
    );
}

impl VoicePanelHost for PhoenixApp {
    fn self_mic_muted(&self) -> bool {
        self.vc.mic_muted
    }

    fn self_deafened(&self) -> bool {
        self.vc.deafened
    }

    fn toggle_self_mute(&mut self) {
        self.vc.mic_muted = !self.vc.mic_muted;
        crate::voice::sync_self_state(self);
    }

    fn toggle_self_deafen(&mut self) {
        self.vc.deafened = !self.vc.deafened;
        crate::voice::sync_self_state(self);
    }

    fn call_members<'a>(&'a self, channel: &'a Channel) -> &'a [Id] {
        crate::ui::call_view::members(self, channel)
    }

    fn channel_label(&self, channel: &Channel) -> SharedString {
        crate::ui::dm_profile_panel::channel_name(self, channel)
            .to_string()
            .into()
    }

    fn profile_popout_user(&self) -> Option<Id> {
        self.people.popout.as_ref().map(|p| p.user)
    }

    fn voice_user_label(&self, user: Id) -> AnyElement {
        crate::ui::emoji_text::label(crate::ui::sidebar::voice_user_name(self, user), 14.)
    }

    fn enlarge_targets(&self, cx: &mut Context<Self>) -> bool {
        enlarge_targets(self, cx)
    }

    fn soundboard_button(&self, cx: &mut Context<Self>) -> AnyElement {
        crate::ui::pickers::soundboard::panel_button(self, cx)
    }

    fn voice_row_stream_preview(&self, user: Id, entity: Entity<Self>) -> Option<AnyElement> {
        crate::ui::voice_row::stream_preview(self, user, entity)
    }

    fn open_voice_channel(&mut self, cx: &mut Context<Self>) {
        PhoenixApp::open_voice_channel(self, cx);
    }

    fn leave_voice(&mut self, cx: &mut Context<Self>) {
        self.join_voice(None, cx);
    }

    fn set_camera(&mut self, on: bool, cx: &mut Context<Self>) {
        crate::ui::camera_preview::set_camera(self, on, cx);
    }

    fn set_camera_device(&self, name: String) {
        drop(
            self.backend
                .voice_control(crate::voice::VoiceControl::SetCameraDevice(Some(name))),
        );
    }

    fn open_activities(&mut self, cx: &mut Context<Self>) {
        crate::ui::chat::app_launcher::open_activities(self, cx);
    }

    fn open_voice_settings(&mut self, cx: &mut Context<Self>) {
        crate::ui::settings::open(self, cx);
        if let Some(s) = self.settings.as_mut() {
            s.page = crate::ui::settings::Page::VoiceVideo;
        }
    }

    fn open_profile_at(
        &mut self,
        user: Id,
        guild: Option<Id>,
        at: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open_profile(user, guild, at, window, cx);
    }

    fn focus_call_tile(&mut self, channel: Id, user: Id, cx: &mut Context<Self>) {
        self.select_channel(channel, cx);
        crate::ui::call_view::show(channel);
        crate::ui::call_view::set_focus(crate::ui::call_view::Focus::Tile(user, false));
    }

    fn open_rtc_channel_menu(channel: Id, pos: Point<Pixels>, window: &mut Window) {
        crate::ui::nav_menus::open(
            crate::ui::nav_menus::Target::RtcChannel(channel),
            pos,
            window,
        );
    }

    fn open_user_context_menu(
        user: Id,
        guild: Option<Id>,
        pos: Point<Pixels>,
        window: &mut Window,
    ) {
        crate::ui::user_menu::open(user, guild, pos, window);
    }

    fn voice_row_record(user: Id, bounds: Bounds<Pixels>) {
        crate::ui::voice_row::record(user, bounds);
    }

    fn voice_row_anchor(user: Id, fallback: Point<Pixels>) -> Point<Pixels> {
        crate::ui::voice_row::popout_anchor(user, fallback)
    }

    fn voice_row_hovered(entity: &Entity<Self>, user: Id, hovered: bool, cx: &mut App) {
        if crate::ui::voice_row::set_stream_hover(user, hovered) {
            entity.update(cx, |a, cx| {
                if hovered
                    && flags(user).stream
                    && let Some(k) = crate::ui::call_view::stream_key_in(a, user)
                {
                    crate::ui::voice_row::fetch_preview(a, k, cx);
                }
                cx.notify()
            });
        }
    }

    fn voice_row_options(user: Id, guild: Option<Id>, in_call: bool) -> AnyElement {
        crate::ui::voice_row::options_button(user, guild, in_call)
    }

    fn speaking_avatar(
        user: Option<&User>,
        size: f32,
        cdn: Option<u32>,
        speaking: bool,
    ) -> AnyElement {
        speaking_avatar(user, size, cdn, speaking_plays(speaking))
    }

    fn quick_mic_test(cx: &mut Context<Self>) -> Div {
        crate::ui::settings::voice::quick_mic_test(cx)
    }

    fn stop_quick_mic_test() {
        crate::ui::settings::voice::stop_quick_mic_test();
    }

    fn live_level() -> Option<(f32, bool)> {
        crate::ui::settings::voice::live_level()
    }

    fn mono_font() -> &'static str {
        crate::theme::FONT_MONO()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::generated::idx;
    use crate::voice::Quality;

    #[test]
    fn speaking_ring_is_all_or_nothing() {
        assert_eq!(speaking_alpha(true), 1.);
        assert_eq!(speaking_alpha(false), 0.);
        assert_eq!(self_ring_inset(true, false), Some(SELF_SPEAKING_INSET));
        assert_eq!(self_ring_inset(false, true), Some(SELF_SPEAKING_INSET));
        assert_eq!(self_ring_inset(false, false), None);
    }

    #[test]
    fn connection_icon_follows_the_client_quality_map() {
        assert_eq!(
            connection_icon(Quality::Good),
            ("connection-fine", idx::ICON_FEEDBACK_POSITIVE)
        );
        assert_eq!(
            connection_icon(Quality::Fair),
            ("connection-average", idx::ICON_FEEDBACK_WARNING)
        );
        assert_eq!(
            connection_icon(Quality::Bad),
            ("connection-bad", idx::ICON_FEEDBACK_CRITICAL)
        );
        assert_eq!(
            connection_icon(Quality::Unknown),
            ("connection-unknown", idx::INTERACTIVE_ICON_DEFAULT)
        );
    }

    #[test]
    fn enlarged_voice_panel_lands_on_the_client_boxes() {
        let b = panel_box(true);
        let ping = 1. + b.pad_top + b.ping_top;
        let buttons = 1. + b.pad_top + 40. + b.gap;
        let separator = buttons + 32. + b.pad_bottom;
        assert_eq!((ping, buttons, separator), (15., 59., 105.));
        let d = panel_box(false);
        assert_eq!(d.pad_top + 32. + d.gap + 32. + d.pad_bottom, 100.);
    }

    #[test]
    fn target_size_experiment_turns_on_for_both_enabled_buckets() {
        let h = phoenix_api::rest::experiments::murmur3(
            phoenix_api::rest::experiments::A11Y_TARGET_SIZE,
        );
        for (bucket, on) in [(0, false), (1, true), (2, true)] {
            set_target_size_experiment(&[(h, bucket)]);
            assert_eq!(ENLARGE.with(Cell::get), Some(on));
        }
        set_target_size_experiment(&[]);
        assert_eq!(ENLARGE.with(Cell::get), Some(false));
    }

    #[test]
    fn video_connected_follows_any_camera_in_the_channel() {
        use crate::model::{Id, VoiceFlags};
        let (me, other) = (Id(1), Id(2));
        assert!(!super::channel_has_video(&[me, other]));
        super::set_flags(
            other,
            VoiceFlags {
                video: true,
                ..Default::default()
            },
        );
        assert!(super::channel_has_video(&[me, other]));
        assert!(!super::channel_has_video(&[me]));
        assert!(!super::channel_has_video(&[]));
    }

    #[test]
    fn camera_pick_falls_back_to_the_first_device() {
        let cams = vec!["A".to_owned(), "B".to_owned()];
        assert_eq!(picked_camera(&cams, None), Some(0));
        assert_eq!(picked_camera(&cams, Some("B")), Some(1));
        assert_eq!(picked_camera(&cams, Some("gone")), Some(0));
        assert_eq!(picked_camera(&[], None), None);
    }
}

pub fn speaking_animates(speaking: bool, focused: bool, reduced: bool) -> bool {
    speaking && crate::ui::avatar_deco::may_animate(focused, reduced, None, false)
}

pub fn speaking_plays(speaking: bool) -> bool {
    speaking && crate::ui::avatar_deco::ambient()
}

pub fn speaking_avatar_src(url: &str, play: bool) -> SharedString {
    if play {
        url.to_owned().into()
    } else {
        crate::media::static_variant(url)
    }
}

pub fn speaking_avatar(
    user: Option<&crate::model::User>,
    size: f32,
    cdn: Option<u32>,
    play: bool,
) -> AnyElement {
    match user.map(|u| &u.avatar) {
        Some(crate::model::ImageRef::Url(url)) if crate::media::is_animated(url) => {
            let url = cdn.map_or_else(|| url.clone(), |s| crate::media::with_cdn_size(url, s));
            let first = crate::media::lru::cached(gpui::img(speaking_avatar_src(&url, false)))
                .size(px(size))
                .rounded_full();
            let moving = play.then(|| {
                let mut im = gpui::img(url.clone());
                if let Some(cache) = crate::media::lru::chat() {
                    im = im.image_cache(&cache);
                }
                im.id(crate::media::anim_id(&url))
                    .absolute()
                    .inset_0()
                    .size(px(size))
                    .rounded_full()
            });
            div()
                .relative()
                .size(px(size))
                .flex_none()
                .rounded_full()
                .overflow_hidden()
                .child(first)
                .children(moving)
                .into_any_element()
        }
        _ => match cdn {
            Some(s) => crate::ui::avatar_cdn(user, size, s),
            None => crate::ui::avatar(user, size),
        },
    }
}

pub fn speaking_deco_avatar(
    user: Option<&crate::model::User>,
    size: f32,
    play: bool,
) -> AnyElement {
    let face = speaking_avatar(user, size, None, play);
    match user.and_then(|u| u.decoration.clone()) {
        Some(deco) => div()
            .relative()
            .flex_none()
            .size(px(size))
            .child(face)
            .child(crate::ui::avatar_deco::layer(
                crate::ui::avatar_deco::src(&deco, play),
                size,
            ))
            .into_any_element(),
        None => face,
    }
}

#[cfg(test)]
mod speaking_avatar_tests {
    use super::{speaking_animates, speaking_avatar_src};

    #[test]
    fn animates_only_while_speaking_in_a_focused_window() {
        assert!(speaking_animates(true, true, false));
        assert!(!speaking_animates(false, true, false));
        assert!(!speaking_animates(true, false, false));
        assert!(!speaking_animates(true, true, true));
    }

    #[test]
    fn silent_avatar_uses_the_first_frame() {
        let gif = "https://cdn.discordapp.com/avatars/1/a_ab.gif?size=80";
        assert_eq!(speaking_avatar_src(gif, true).as_ref(), gif);
        assert_eq!(
            speaking_avatar_src(gif, false).as_ref(),
            "https://cdn.discordapp.com/avatars/1/a_ab.png?size=80"
        );
    }
}
