use super::*;

fn push<I>(v: &mut Vec<gpui::AnyElement>, items: I)
where
    I: IntoIterator,
    I::Item: IntoElement,
{
    v.extend(items.into_iter().map(IntoElement::into_any_element));
}

impl PhoenixApp {
    pub(super) fn root_body(&mut self, window: &mut Window, cx: &mut Context<Self>) -> gpui::AnyElement {
        match self.screen {
            Screen::Login => ui::login::render(self, window, cx).into_any_element(),
            Screen::Main if self.login.account == Some(crate::backend::AccountStatus::Suspended) => ui::login_gate::suspended_page(self, cx),
            Screen::Main => {
                let title = ui::title_bar::render(self, window, cx).into_any_element();
                let regions = self.regions.get_or_insert_with(|| ui::region::Regions::new(cx));
                let rail = regions.rail();
                let sidebar = regions.sidebar();
                let pane = regions.pane();
                let notice = crate::demo_account::notice(self, cx)
                    .or_else(|| ui::join_flow::lurker_banner(self, cx))
                    .or_else(|| ui::voice_elsewhere::notice(self, cx))
                    .or_else(|| ui::no_input::notice(self, cx))
                    .or_else(|| crate::streamer::notice(self, cx))
                    .or_else(|| ui::view_as::notice(self, cx));
                let shift = notice.is_some();
                let below_notice = |el: gpui::AnyElement, grow: bool| {
                    if !shift {
                        return el;
                    }
                    div()
                        .when(grow, |d| d.flex_1().min_w_0())
                        .when(!grow, |d| d.flex_none())
                        .h_full()
                        .flex()
                        .flex_col()
                        .child(div().flex_none().h(crate::theme::z(crate::streamer::NOTICE_H)))
                        .child(div().flex_1().min_h_0().flex().child(el))
                        .into_any_element()
                };
                let sidebar = below_notice(sidebar, false);
                let panels = ui::sidebar::panels(self, cx).into_any_element();
                let pane = below_notice(pane, true);
                let left_col = div()
                    .flex_none()
                    .h_full()
                    .flex()
                    .flex_col()
                    .child(div().flex_1().min_h_0().flex().flex_row().child(rail).child(sidebar))
                    .child(panels);
                div()
                    .size_full()
                    .flex()
                    .flex_col()
                    .child(title)
                    .child(
                        div()
                            .flex_1()
                            .min_h_0()
                            .flex()
                            .flex_row()
                            .relative()
                            .child(left_col)
                            .child(pane)
                            .children(notice),
                    )
                    .into_any_element()
            }
        }
    }

    pub(super) fn wire_root(&self, d: gpui::Stateful<gpui::Div>, window: &Window, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
        d.key_context(CONTEXT)
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, _: &QuickSwitcher, w, cx| this.open_switcher(w, cx)))
            .on_action(cx.listener(Self::on_escape))
            .on_action(cx.listener(ui::settings::open_action))
            .on_modifiers_changed(cx.listener(|this, ev: &gpui::ModifiersChangedEvent, _, cx| {
                if this.chat.shift_held != ev.modifiers.shift {
                    this.chat.shift_held = ev.modifiers.shift;
                    cx.notify();
                }
            }))
            .capture_key_down(cx.listener(|this, ev, _, cx| {
                if !crate::keybinds::on_key_down(this, ev, cx) {
                    crate::voice::ptt::on_key_down(this, ev, cx)
                }
            }))
            .capture_key_up(cx.listener(|this, ev, _, cx| {
                crate::keybinds::on_key_up(this, ev, cx);
                crate::voice::ptt::on_key_up(this, ev, cx)
            }))
            .on_key_down(cx.listener(|this, ev: &gpui::KeyDownEvent, w, cx| {
                if ui::focus_ring::on_key_down(ev, w, cx) {
                    cx.stop_propagation();
                    return;
                }
                let k = &ev.keystroke;
                if k.key == "enter" && k.modifiers.number_of_modifiers() == 0 && !ev.is_held && ui::chat::voice_message::on_enter(this, cx) {
                    cx.stop_propagation();
                }
            }))
            .map(|d| crate::shortcuts::handlers(self, d, window, cx))
            .on_action(cx.listener(|this, _: &ToggleMembers, _, cx| {
                this.show_members = !this.show_members;
                cx.notify();
            }))
    }

    pub(super) fn root_layers(&mut self, boot: Option<gpui::AnyElement>, window: &mut Window, cx: &mut Context<Self>) -> Vec<gpui::AnyElement> {
        let mut v = Vec::new();
        push(&mut v, ui::settings::render(self, window, cx));
        push(&mut v, ui::boost_layer::render(self, window, cx).map(|e| if crate::actions::with_modal(|m| m.is_some()) { gpui::deferred(e).with_priority(27).into_any_element() } else { e }));
        push(&mut v, ui::chat::panels::overlays(self, window, cx));
        push(&mut v, ui::home::overlay(self, window, cx));
        if let Some(sw) = self.switcher.as_ref() {
            v.push(ui::switcher::render(self, sw, cx).into_any_element());
        }
        push(&mut v, ui::image_viewer::render(window, cx));
        push(&mut v, ui::autocomplete::render_for_edit(self, window, cx));
        push(&mut v, ui::pickers::render_overlays(self, window, cx));
        push(&mut v, ui::chat::app_launcher::render(self, window, cx));
        push(&mut v, ui::profile::overlays(self, window, cx));
        push(&mut v, ui::tag_popout::render(self, window, cx));
        push(&mut v, ui::components::overlays(self, window, cx));
        push(&mut v, ui::voice_panel::overlays(self, window, cx));
        push(&mut v, ui::pip::render(self, window, cx));
        push(&mut v, crate::actions::overlays(self, window, cx));
        push(&mut v, ui::pickers::render_status_picker(self, window, cx));
        push(&mut v, crate::shortcuts::render_help(self, window, cx));
        v.extend(boot);
        if self.screen == Screen::Login && !self.boot.showing() {
            v.push(ui::title_bar::login_bar(window, cx).into_any_element());
        }
        push(&mut v, ui::window_chrome::resize_handles(window));
        push(&mut v, ui::incoming_call::render(self, cx));
        if ui::a11y::on() {
            v.push(ui::a11y::announcer().into_any_element());
        }
        v
    }
}
