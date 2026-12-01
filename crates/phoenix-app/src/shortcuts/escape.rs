use phoenix_chat_ui::history::HistoryHost as _;
use crate::ui::chat::state::ChatActionsHost;
use std::sync::atomic::{AtomicBool, Ordering};

use gpui::{App, Context, Window};

use crate::{
    app::PhoenixApp,
    model::Id,
    ui::{self, nav_menus::Target},
};

static QUITTING: AtomicBool = AtomicBool::new(false);

pub fn quitting() -> bool {
    QUITTING.load(Ordering::SeqCst)
}

pub fn quit_app(cx: &mut App) {
    match super::main_app() {
        Some(app) => app.update(cx, |a, cx| a.quit(cx)),
        None => cx.quit(),
    }
}

fn close_modals(app: &mut PhoenixApp, cx: &mut Context<PhoenixApp>) -> bool {
    if ui::chat::voice_message::close_modal(cx) {
        return true;
    }
    if app.chat.confirm_delete.take().is_some() || app.chat.confirm_pin.take().is_some() {
        return true;
    }
    if ui::server_pages::with(|s| matches!(s.modal, Some((_, "delete")))) && ui::server_pages::escape() {
        return true;
    }
    if ui::server_pages::with(|s| s.modal.is_some()) && ui::server_pages::escape() {
        return true;
    }
    if crate::actions::with_modal(|m| m.is_some()) && ui::unsaved::block() {
        return true;
    }
    if crate::actions::with_modal(|m| m.take().is_some()) {
        ui::unsaved::clear();
        return true;
    }
    if ui::server_pages::escape() {
        return true;
    }
    if app.parity.modal.take().is_some() || app.parity.moderation.take().is_some() || app.parity.group_dm.take().is_some() {
        return true;
    }
    if ui::events::is_open(cx) {
        ui::events::close(cx);
        return true;
    }
    if let Some(f) = app.sel.channel.and_then(|c| app.parity.forums.get_mut(&c))
        && std::mem::take(&mut f.guidelines_modal)
    {
        return true;
    }
    if app.nav.overlay.take().is_some() {
        return true;
    }
    if crate::shortcuts::on_escape() {
        return true;
    }
    if ui::boost_layer::is_open() {
        ui::boost_layer::close();
        return true;
    }
    false
}

fn close_popouts(app: &mut PhoenixApp, cx: &mut Context<PhoenixApp>) -> bool {
    if ui::chat::emoji_popout::close() {
        return true;
    }
    if app.people.tag_popout.take().is_some() {
        return true;
    }
    if app.people.any_overlay() {
        app.people.close_overlays();
        return true;
    }
    if app.chat.menu.take().is_some() || app.chat.emoji_target.take().is_some() || std::mem::take(&mut app.chat.attach_menu) {
        return true;
    }
    if ui::user_menu::close() || ui::voice_panel::close_popout() {
        return true;
    }
    if phoenix_nav_ui::header_menu::closes_on_escape(app.nav.guild_menu) {
        app.nav.guild_menu = false;
        cx.notify();
        return true;
    }
    app.escape_header_popouts(cx)
}

impl PhoenixApp {
    pub fn escape_stack(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if ui::chat::video_player::exit_fullscreen(window, cx) {
            return;
        }
        if crate::media::close_viewer(cx) {
            return;
        }
        if self.settings.is_some() {
            if !close_modals(self, cx) {
                ui::settings::on_escape(self, cx);
            }
            return;
        }
        if close_popouts(self, cx) || ui::chat::app_launcher::close(self, window, cx) || close_modals(self, cx) {
            return;
        }
        if self.switcher.is_some() {
            self.close_switcher(window, cx);
            return;
        }
        if ui::mod_view::escape() {
            return;
        }
        if self.active_thread_form().is_some() && !ui::search::is_focused(window, cx) {
            self.close_create_thread(window, cx);
            return;
        }
        if ui::search::is_open(cx) {
            ui::search::close(self, window, cx);
            return;
        }
        if self.chat.edit.is_some() {
            self.cancel_edit(window, cx);
            return;
        }
        if self.composing.editing.take().is_some() {
            self.composer.update(cx, |s, cx| s.set_value("", window, cx));
            return;
        }
        if self.composing.replying_to.take().is_some() {
            return;
        }
        let side = self.chat.thread.as_ref().map(|t| t.thread.id);
        let main = self.escape_ack(cx);
        let thread = side.is_some_and(|t| self.ack_side(t, cx));
        if !main && !thread && side.is_some() {
            self.close_thread_and_focus(window, cx);
            return;
        }
        if !self.leave_detached(cx) {
            self.lists.message_list.scroll_to_end();
        }
    }

    fn channel_unread(&self, id: Id) -> bool {
        self.channels.get(&id).is_some_and(|c| c.unread || c.mentions > 0)
    }

    fn escape_ack(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(ch) = self.sel.channel else { return false };
        let detached = phoenix_chat_ui::detached::is_detached(self);
        self.chat.new_messages = None;
        self.chat.unread_marker = None;
        if !self.channel_unread(ch) {
            return detached;
        }
        if let Some(c) = self.channels.get_mut(&ch) {
            c.unread = false;
            c.mentions = 0;
        }
        self.mark_channel_read(cx);
        true
    }

    fn ack_side(&mut self, thread: Id, cx: &mut Context<Self>) -> bool {
        if !self.channel_unread(thread) {
            return false;
        }
        self.mark_nav_read(Target::Thread(thread), cx);
        true
    }

    pub fn guild_has_unread(&self, g: Id) -> bool {
        self.guild_channels
            .get(&g)
            .into_iter()
            .flatten()
            .filter_map(|id| self.channels.get(id))
            .any(|c| (c.unread && !c.muted) || c.mentions > 0)
    }

    pub fn mark_server_read_shortcut(&mut self, cx: &mut Context<Self>) {
        let Some(g) = self.sel.guild else { return };
        if !self.guild_has_unread(g) {
            return;
        }
        self.mark_nav_read(Target::Guild(g), cx);
        if !self.leave_detached(cx) {
            self.lists.message_list.scroll_to_end();
        }
        cx.notify();
    }

    pub fn restart_for_update(&mut self, exe: std::path::PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        let guild = self.sel.guild.map(|g| g.0);
        let channel = self.sel.channel.map(|c| c.0);
        let url = crate::local_update::route_url(guild, channel);
        let args: Vec<String> = std::env::args().collect();
        let bounds = crate::local_update::encode_bounds(&window.window_bounds());
        crate::local_update::schedule(crate::local_update::Restart {
            exe,
            args: crate::local_update::restart_args(&args, url.as_deref()),
            bounds: Some(bounds),
        });
        self.quit(cx);
    }

    pub fn quit(&mut self, cx: &mut Context<Self>) {
        if QUITTING.swap(true, Ordering::SeqCst) {
            return;
        }
        self.persist_chat_position();
        let leave = self.vc.voice_channel.take().map(|_| {
            crate::voice::soundboard::stop_all();
            self.backend.join_voice(None)
        });
        let (tx, rx) = futures::channel::oneshot::channel::<()>();
        match leave {
            Some(fut) => {
                std::thread::spawn(move || {
                    let _ = futures::executor::block_on(fut);
                    let _ = tx.send(());
                });
            }
            None => {
                let _ = tx.send(());
            }
        }
        let restarting = crate::local_update::pending();
        if restarting {
            self.backend.shutdown();
        }
        cx.spawn(async move |_, cx| {
            let timer = cx.background_executor().timer(std::time::Duration::from_millis(1500));
            futures::future::select(rx, Box::pin(timer)).await;
            if restarting {
                cx.background_executor().timer(std::time::Duration::from_millis(150)).await;
                crate::local_update::exec_pending();
            }
            cx.update(|cx| cx.quit());
        })
        .detach();
        cx.notify();
    }
}

#[cfg(test)]
pub fn reset_quitting() {
    QUITTING.store(false, Ordering::SeqCst);
}
