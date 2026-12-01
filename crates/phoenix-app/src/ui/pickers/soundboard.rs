use std::cell::Cell;
use std::collections::HashSet;

use gpui::{Context, Pixels, Point, SharedString, Window};

pub use phoenix_pickers_ui::sound::*;
pub use phoenix_pickers_ui::soundboard_view::*;
pub use phoenix_pickers_ui::state::{Kind, Row, Section, SoundboardState};
use phoenix_pickers_ui::host::PickersHost;
use super::Pickers;
use crate::{
    app::PhoenixApp,
    model::{Guild, Id, SoundboardSound},
};

thread_local! {
    static BADGE_EXP: Cell<Option<bool>> = const { Cell::new(None) };
    static BADGE_FETCHING: Cell<bool> = const { Cell::new(false) };
    static BADGE_REQUESTED: std::cell::RefCell<HashSet<Id>> = std::cell::RefCell::new(HashSet::new());
}

pub fn set_badge_experiment(list: &[(u32, i64)]) {
    let on = phoenix_api::rest::experiments::bucket(list, phoenix_api::rest::experiments::SOUNDBOARD_NEW_SOUNDS_BADGE) == 1;
    BADGE_EXP.with(|e| e.set(Some(on)));
}

fn badge_experiment(app: &PhoenixApp, cx: &mut Context<PhoenixApp>) -> bool {
    if let Some(on) = BADGE_EXP.with(Cell::get) {
        return on;
    }
    if !BADGE_FETCHING.with(|f| f.replace(true)) {
        let fut = app.backend.user_experiments();
        cx.spawn(async move |this, cx| {
            let res = fut.await;
            let _ = this.update(cx, |_, cx| {
                match res {
                    Ok(list) => set_badge_experiment(&list),
                    Err(_) => BADGE_EXP.with(|e| e.set(Some(false))),
                }
                cx.notify();
            });
        })
        .detach();
    }
    false
}

pub fn has_new_sounds(app: &PhoenixApp, cx: &mut Context<PhoenixApp>) -> bool {
    let Some(g) = voice_guild(app) else { return false };
    if !badge_experiment(app, cx) {
        return false;
    }
    let Some(seen) = app.nav.sounds_seen.get(&g).copied() else { return false };
    match cx.global::<Pickers>().soundboard.guild_sounds.get(&g) {
        Some(sounds) => sounds.iter().any(|s| is_new_sound(s, seen, app.me.id)),
        None => {
            if BADGE_REQUESTED.with(|r| r.borrow_mut().insert(g)) {
                app.backend.request_soundboard_sounds(vec![g]);
            }
            false
        }
    }
}

pub fn disabled(app: &PhoenixApp) -> bool {
    disabled_reason(app).is_some()
}

pub fn disabled_reason(app: &PhoenixApp) -> Option<SharedString> {
    let f = crate::ui::voice_panel::flags(app.me.id);
    if app.vc.deafened || f.server_deaf {
        Some(crate::t!("soundboard.disabled_deaf"))
    } else if f.server_mute {
        Some(crate::t!("soundboard.disabled_server_mute"))
    } else if f.suppress {
        Some(crate::t!("soundboard.disabled_suppressed"))
    } else {
        None
    }
}

fn voice_guild(app: &PhoenixApp) -> Option<Id> {
    app.vc.voice_channel.and_then(|c| app.channels.get(&c)).and_then(|c| c.guild)
}

pub(crate) fn ensure_loaded(app: &PhoenixApp, cx: &mut Context<PhoenixApp>) {
    let vg = voice_guild(app);
    let (need_defaults, need_guilds, need_top) = {
        let st = &mut cx.global_mut::<Pickers>().soundboard;
        let nd = st.defaults.is_none() && !st.loading;
        if nd {
            st.loading = true;
        }
        let ng = !st.requested_guilds;
        st.requested_guilds = true;
        let nt = vg.filter(|g| st.top_requested.insert(*g));
        (nd, ng, nt)
    };
    if need_defaults {
        let fut = app.backend.soundboard_default_sounds();
        cx.spawn(async move |this, cx| {
            let res = fut.await.unwrap_or_default();
            let _ = this.update(cx, |app, cx| {
                let st = &mut cx.global_mut::<Pickers>().soundboard;
                st.defaults = Some(res);
                st.loading = false;
                refresh(app, cx);
                cx.notify();
            });
        })
        .detach();
    }
    if need_guilds {
        let guild_ids: Vec<Id> = app.guilds.iter().map(|g| g.id).collect();
        if !guild_ids.is_empty() {
            app.backend.request_soundboard_sounds(guild_ids);
        }
    }
    if let Some(g) = need_top {
        let fut = app.backend.top_soundboard_sounds(g);
        cx.spawn(async move |this, cx| {
            let res = fut.await.unwrap_or_default();
            let _ = this.update(cx, |app, cx| {
                cx.global_mut::<Pickers>().soundboard.top.insert(g, res);
                refresh(app, cx);
                cx.notify();
            });
        })
        .detach();
    }
}

impl PickersHost for PhoenixApp {
    fn sb_guilds(&self) -> &[Guild] {
        &self.guilds
    }

    fn sb_voice_guild(&self) -> Option<Id> {
        voice_guild(self)
    }

    fn sb_in_voice(&self) -> bool {
        self.vc.voice_channel.is_some()
    }

    fn sb_nitro(&self) -> bool {
        self.backend.premium_tier2()
    }

    fn sb_disabled_reason(&self) -> Option<SharedString> {
        disabled_reason(self)
    }

    fn sb_has_new_sounds(&self, cx: &mut Context<Self>) -> bool {
        has_new_sounds(self, cx)
    }

    fn sb_can_play(&self, sound: &SoundboardSound) -> bool {
        crate::voice::soundboard::can_play(self, sound)
    }

    fn sb_is_playing(sound: Id) -> bool {
        crate::voice::soundboard::is_sound_playing(sound)
    }

    fn sb_preview(&self, sound: &SoundboardSound, cx: &mut Context<Self>) {
        crate::voice::soundboard::preview(self, sound, cx)
    }

    fn sb_play(&mut self, sound: SoundboardSound, cx: &mut Context<Self>) {
        crate::voice::soundboard::play_own(self, sound, cx)
    }

    fn sb_set_favorite(&mut self, sound: Id, on: bool, cx: &mut Context<Self>) {
        self.set_favorite_expression(crate::actions::ActionRequest::FavoriteSound { id: sound.0, on }, cx);
    }

    fn sb_toast(&mut self, text: SharedString, cx: &mut Context<Self>) {
        self.parity_toast(text, cx);
    }

    fn sb_ensure_loaded(&mut self, cx: &mut Context<Self>) {
        ensure_loaded(self, cx);
        super::load_frecency(self, cx);
    }

    fn sb_sound_menu(sound: Id, guild: Option<Id>, pos: Point<Pixels>, window: &mut Window) {
        crate::ui::extra_menus::open(crate::ui::extra_menus::Target::Sound { id: sound, guild }, pos, window);
    }

    fn sb_volume_menu(guild: Option<Id>, pos: Point<Pixels>, window: &mut Window) {
        crate::ui::extra_menus::open(crate::ui::extra_menus::Target::SoundboardVolume(guild), pos, window);
    }
}
