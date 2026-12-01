use super::*;

impl Focusable for PhoenixApp {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for PhoenixApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let full = ui::region::begin_frame();
        crate::media::lru::next_frame(self.sel.channel.map_or(0, |c| c.0), full);
        if full {
            ui::profile_fx::sweep(cx);
        }
        crate::perf::frame_painted();
        crate::automation::frame();
        crate::perf::on_render(self.sel.channel.map(|c| c.0), self.sel.channel.and_then(|c| self.store.messages.get(&c)).is_some_and(|e| e.loaded_once));
        ui::context_menu::begin_frame();
        if full {
            ui::states::begin_frame();
            crate::voice::start_time::begin_frame();
        }
        ui::chat::selection::begin_frame(self.sel.channel.map(|c| c.0), ui::region::kept);
        ui::a11y::sync(window);
        crate::ui::modals::add_account::sync(self, window, cx);
        crate::auth::ensure_qr(self, cx);
        crate::auth::sync(self, window, cx);
        crate::auth::gate::sync(self, window, cx);
        crate::theme::sync(&self.prefs, window, cx);
        crate::sounds::set_focused(window.is_window_active());
        phoenix_api::props::set_app_skeleton(self.screen == Screen::Main);
        self.backend.set_activity(window.is_window_active(), self.voice.status == crate::voice::VoiceStatus::Connected);
        crate::notifications::sync_focus(window.is_window_active(), self.sel.channel.map(|c| c.0));
        crate::media::emoji::sync_motion(self.prefs.synced.flag("anim-emoji"), window.is_window_active());
        crate::ui::settings::effects::sync(self, cx);
        crate::tts::sync(self);
        if ui::chat::rich_input::needs_sync(self, cx) {
            let e = cx.entity().downgrade();
            cx.defer(move |cx| {
                let _ = e.update(cx, ui::chat::rich_input::sync);
            });
        }
        self.chat_sync_style();
        if ui::focus_ring::sync(window, cx) {
            let e = cx.entity().downgrade();
            cx.defer(move |cx| {
                let _ = e.update(cx, |_, cx| cx.notify());
            });
        }
        let body = match self.screen {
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
        };
        let (sx, sy) = ui::shake::offset(window, crate::ui::settings::effects::reduced_motion()).unwrap_or((0., 0.));
        let body = div().size_full().relative().left(px(sx)).top(px(sy)).child(body).into_any_element();
        let boot = ui::boot::render(self, window, cx);
        let root = div()
            .id("phoenix-root")
            .when(ui::a11y::on(), |d| d.role(gpui::Role::Application).aria_label("Discord"))
            .key_context(CONTEXT)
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
                this.view.show_members = !this.view.show_members;
                cx.notify();
            }))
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
            .children(ui::settings::render(self, window, cx))
            .children(ui::boost_layer::render(self, window, cx).map(|e| if crate::actions::with_modal(|m| m.is_some()) { gpui::deferred(e).with_priority(27).into_any_element() } else { e }))
            .children(ui::chat::panels::overlays(self, window, cx))
            .children(ui::home::overlay(self, window, cx))
            .when_some(self.switcher.as_ref(), |d, sw| d.child(ui::switcher::render(self, sw, cx)))
            .children(ui::image_viewer::render(window, cx))
            .children(ui::autocomplete::render_for_edit(self, window, cx))
            .children(ui::pickers::render_overlays(self, window, cx))
            .children(ui::chat::app_launcher::render(self, window, cx))
            .children(ui::profile::overlays(self, window, cx))
            .children(ui::tag_popout::render(self, window, cx))
            .children(ui::components::overlays(self, window, cx))
            .children(ui::voice_panel::overlays(self, window, cx))
            .children(ui::pip::render(self, window, cx))
            .children(crate::actions::overlays(self, window, cx))
            .children(ui::pickers::render_status_picker(self, window, cx))
            .children(crate::shortcuts::render_help(self, window, cx))
            .children(boot)
            .when(self.screen == Screen::Login && !self.boot.showing(), |d| d.child(ui::title_bar::login_bar(window, cx)))
            .children(ui::window_chrome::resize_handles(window))
            .children(ui::incoming_call::render(self, cx))
            .when(ui::a11y::on(), |d| d.child(ui::a11y::announcer()));
        crate::media::lru::scope(root)
    }
}
