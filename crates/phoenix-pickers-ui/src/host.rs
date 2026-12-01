use gpui::{App, Context, Pixels, Point, SharedString, Window};
use phoenix_model::{Guild, Id, SoundboardSound};

use crate::state::Pickers;

pub trait PickersHost: Sized + 'static {
    fn sb_guilds(&self) -> &[Guild];
    fn sb_voice_guild(&self) -> Option<Id>;
    fn sb_in_voice(&self) -> bool;
    fn sb_nitro(&self) -> bool;
    fn sb_disabled_reason(&self) -> Option<SharedString>;
    fn sb_has_new_sounds(&self, cx: &mut Context<Self>) -> bool;
    fn sb_can_play(&self, sound: &SoundboardSound) -> bool;
    fn sb_is_playing(sound: Id) -> bool;
    fn sb_preview(&self, sound: &SoundboardSound, cx: &mut Context<Self>);
    fn sb_play(&mut self, sound: SoundboardSound, cx: &mut Context<Self>);
    fn sb_set_favorite(&mut self, sound: Id, on: bool, cx: &mut Context<Self>);
    fn sb_toast(&mut self, text: SharedString, cx: &mut Context<Self>);
    fn sb_ensure_loaded(&mut self, cx: &mut Context<Self>);
    fn sb_sound_menu(sound: Id, guild: Option<Id>, pos: Point<Pixels>, window: &mut Window);
    fn sb_volume_menu(guild: Option<Id>, pos: Point<Pixels>, window: &mut Window);
}

pub fn with_host<H: 'static>(cx: &mut App, window: &mut Window, f: impl FnOnce(&mut H, &mut Window, &mut Context<H>)) {
    let Some(host) = cx.try_global::<Pickers>().and_then(|p| p.app.upgrade()).and_then(|a| a.downcast::<H>().ok()) else { return };
    host.update(cx, |h, cx| f(h, window, cx));
}

pub trait PickerHost: phoenix_host::AppHost {
    fn picker_close(&mut self, window: &mut Window, cx: &mut Context<Self>);
    fn picker_pick(&mut self, item: crate::item::PickItem, keep_open: bool, window: &mut Window, cx: &mut Context<Self>);
    fn picker_notify(&self, cx: &mut Context<Self>);
    fn picker_tab_data(&mut self, tab: crate::state::Tab, cx: &mut Context<Self>);
    fn picker_side_width(&self) -> f32;
    fn picker_gif_body(&self, cx: &mut Context<Self>) -> gpui::AnyElement;
    fn picker_mark_burst_education(&mut self);
}
