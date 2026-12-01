use gpui::{Context, Window};
use phoenix_host::AppHost;

pub trait FrameHost: AppHost {
    fn frame_begin(&mut self, cx: &mut Context<Self>) -> bool;
    fn frame_caches(&mut self, full: bool);
    fn frame_window(&mut self, window: &mut Window, cx: &mut Context<Self>);
    fn frame_session(&mut self, window: &mut Window, cx: &mut Context<Self>);
    fn frame_services(&mut self, window: &mut Window, cx: &mut Context<Self>);
    fn frame_input(&mut self, window: &mut Window, cx: &mut Context<Self>);
}

pub fn sync<H: FrameHost>(host: &mut H, window: &mut Window, cx: &mut Context<H>) {
    let full = host.frame_begin(cx);
    host.frame_caches(full);
    host.frame_window(window, cx);
    host.frame_session(window, cx);
    host.frame_services(window, cx);
    host.frame_input(window, cx);
}

pub fn defer_notify<H: 'static>(cx: &mut Context<H>) {
    let e = cx.entity().downgrade();
    cx.defer(move |cx| {
        let _ = e.update(cx, |_, cx| cx.notify());
    });
}
