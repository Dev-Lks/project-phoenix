use gpui::{AnyElement, App, Bounds, Context, Div, Entity, Pixels, Point, SharedString, Window};
use phoenix_host::AppHost;
use phoenix_model::{Channel, Id, User};

pub trait VoicePanelHost: AppHost {
    fn self_mic_muted(&self) -> bool;
    fn self_deafened(&self) -> bool;
    fn toggle_self_mute(&mut self);
    fn toggle_self_deafen(&mut self);
    fn call_members<'a>(&'a self, channel: &'a Channel) -> &'a [Id];
    fn channel_label(&self, channel: &Channel) -> SharedString;
    fn profile_popout_user(&self) -> Option<Id>;
    fn voice_user_label(&self, user: Id) -> AnyElement;
    fn enlarge_targets(&self, cx: &mut Context<Self>) -> bool;
    fn soundboard_button(&self, cx: &mut Context<Self>) -> AnyElement;
    fn voice_row_stream_preview(&self, user: Id, entity: Entity<Self>) -> Option<AnyElement>;

    fn open_voice_channel(&mut self, cx: &mut Context<Self>);
    fn leave_voice(&mut self, cx: &mut Context<Self>);
    fn set_camera(&mut self, on: bool, cx: &mut Context<Self>);
    fn set_camera_device(&self, name: String);
    fn open_activities(&mut self, cx: &mut Context<Self>);
    fn open_voice_settings(&mut self, cx: &mut Context<Self>);
    fn open_profile_at(
        &mut self,
        user: Id,
        guild: Option<Id>,
        at: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    );
    fn focus_call_tile(&mut self, channel: Id, user: Id, cx: &mut Context<Self>);

    fn open_rtc_channel_menu(channel: Id, pos: Point<Pixels>, window: &mut Window);
    fn open_user_context_menu(user: Id, guild: Option<Id>, pos: Point<Pixels>, window: &mut Window);
    fn voice_row_record(user: Id, bounds: Bounds<Pixels>);
    fn voice_row_anchor(user: Id, fallback: Point<Pixels>) -> Point<Pixels>;
    fn voice_row_hovered(entity: &Entity<Self>, user: Id, hovered: bool, cx: &mut App);
    fn voice_row_options(user: Id, guild: Option<Id>, in_call: bool) -> AnyElement;
    fn speaking_avatar(
        user: Option<&User>,
        size: f32,
        cdn: Option<u32>,
        speaking: bool,
    ) -> AnyElement;
    fn quick_mic_test(cx: &mut Context<Self>) -> Div;
    fn stop_quick_mic_test();
    fn live_level() -> Option<(f32, bool)>;
    fn mono_font() -> &'static str;
}
