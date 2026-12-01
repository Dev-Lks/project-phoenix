use std::rc::Rc;

use gpui::{App, ClickEvent, FontWeight, InteractiveElement, IntoElement, ParentElement, RenderOnce, SharedString, StatefulInteractiveElement, Styled, Window, div, px};
use phoenix_theme::{generated::idx, z};
use phoenix_ui_kit::controls::{BtnKind, button_sm};

use crate::tk;

type Handler = Rc<dyn Fn(&mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct NewMessagesBar {
    text: SharedString,
    on_jump: Handler,
    on_mark_read: Handler,
}

impl NewMessagesBar {
    pub fn new(text: SharedString, on_jump: impl Fn(&mut Window, &mut App) + 'static, on_mark_read: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        Self { text, on_jump: Rc::new(on_jump), on_mark_read: Rc::new(on_mark_read) }
    }
}

impl RenderOnce for NewMessagesBar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let (jump, read) = (self.on_jump, self.on_mark_read);
        div()
            .id("new-messages-bar")
            .absolute()
            .top_0()
            .left(z(8.))
            .right(z(16.))
            .h(z(32.))
            .px(z(16.))
            .rounded_b(z(8.))
            .border_1()
            .border_color(tk(idx::BORDER_SUBTLE))
            .bg(tk(idx::BRAND_500))
            .shadow(vec![gpui::BoxShadow {
                color: gpui::hsla(0., 0., 0., 0.2),
                offset: gpui::point(px(0.), px(1.)),
                blur_radius: px(0.),
                spread_radius: px(0.),
                inset: false,
            }])
            .flex()
            .items_center()
            .text_size(z(14.))
            .font_weight(FontWeight::MEDIUM)
            .text_color(tk(idx::WHITE))
            .child(
                div()
                    .id("new-messages-jump")
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .flex()
                    .items_center()
                    .pl(z(4.))
                    .pr(z(12.))
                    .cursor_pointer()
                    .on_click(move |_: &ClickEvent, w, cx| jump(w, cx))
                    .child(div().truncate().child(self.text)),
            )
            .child(
                div()
                    .id("mark-read")
                    .flex_none()
                    .flex()
                    .items_center()
                    .py(z(4.))
                    .pl(z(4.))
                    .pr(z(8.))
                    .rounded(z(8.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .cursor_pointer()
                    .hover(|s| s.bg(tk(idx::CONTROL_SECONDARY_BACKGROUND_HOVER)))
                    .on_click(move |_: &ClickEvent, w, cx| {
                        cx.stop_propagation();
                        read(w, cx)
                    })
                    .child(phoenix_i18n::t!("menu.mark_read"))
                    .child(gpui::svg().path(phoenix_theme::icons::path("chat-check")).flex_none().size(z(16.)).ml(z(8.)).mt(z(-1.)).text_color(tk(idx::WHITE))),
            )
    }
}

#[derive(IntoElement)]
pub struct JumpBar {
    reply: bool,
    on_go: Handler,
}

impl JumpBar {
    pub fn new(reply: bool, on_go: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        Self { reply, on_go: Rc::new(on_go) }
    }
}

impl RenderOnce for JumpBar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let (a, b) = (self.on_go.clone(), self.on_go);
        let reply = self.reply;
        div().absolute().bottom(z(20.)).left_0().right(z(16.)).flex().justify_center().child(
            div()
                .id("jump-present")
                .min_w(z(284.))
                .min_h(z(44.))
                .py(z(8.))
                .px(z(12.))
                .rounded(z(16.))
                .border_1()
                .border_color(tk(idx::BORDER_NORMAL))
                .bg(tk(idx::BACKGROUND_SURFACE_HIGHEST))
                .shadow(phoenix_ui_kit::shadow::shadow_medium())
                .cursor_pointer()
                .flex()
                .items_center()
                .text_color(tk(idx::TEXT_DEFAULT))
                .on_click(move |_: &ClickEvent, w, cx| a(w, cx))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .pl(z(4.))
                        .pr(z(12.))
                        .text_size(z(14.))
                        .line_height(z(18.))
                        .font_weight(FontWeight::MEDIUM)
                        .whitespace_nowrap()
                        .overflow_hidden()
                        .text_ellipsis()
                        .child(if reply { phoenix_i18n::t!("chat.viewing_reply") } else { phoenix_i18n::t!("chat.older") }),
                )
                .child(
                    button_sm("jump-present-btn", if reply { phoenix_i18n::t!("chat.jump_original") } else { phoenix_i18n::t!("chat.jump_present") }, BtnKind::Primary)
                        .on_click(move |_: &ClickEvent, w, cx| b(w, cx)),
                ),
        )
    }
}
