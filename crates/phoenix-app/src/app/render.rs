use super::*;

impl Focusable for PhoenixApp {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for PhoenixApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        phoenix_shell_ui::frame::sync(self, window, cx);
        let body = self.root_body(window, cx);
        let body = phoenix_shell_ui::layout::shaken(body, ui::shake::offset(window, crate::ui::settings::effects::reduced_motion()));
        let boot = ui::boot::render(self, window, cx);
        let root = div()
            .id("phoenix-root")
            .when(ui::a11y::on(), |d| d.role(gpui::Role::Application).aria_label("Discord"));
        let root = self
            .wire_root(root, window, cx)
            .size_full()
            .relative()
            .map(crate::fonts::ui_root)
            .text_color(c(Palette::TEXT_NORMAL))
            .bg(c(Palette::BG_TERTIARY))
            .children(crate::theme::client_theme::backdrop(window))
            .child({
                let (dx, dy) = ui::easter::shake_offset(window);
                ui::popout_motion::base(div().size_full().relative().left(gpui::px(dx)).top(gpui::px(dy)).child(body))
            })
            .children(self.root_layers(boot, window, cx));
        crate::media::lru::scope(root)
    }
}
