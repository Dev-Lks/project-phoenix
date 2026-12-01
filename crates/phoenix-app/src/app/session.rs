use super::*;

impl PhoenixApp {
    pub fn submit_login(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.login_with_undelete(false, window, cx)
    }

    pub fn restore_account(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.login_with_undelete(true, window, cx)
    }

    pub fn return_to_login(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.login_account = None;
        self.login_email.update(cx, |s, cx| s.set_value("", window, cx));
        self.login_password.update(cx, |s, cx| s.set_value("", window, cx));
        self.login_error = None;
        cx.notify();
    }

    pub(crate) fn login_with_undelete(&mut self, undelete: bool, _window: &mut Window, cx: &mut Context<Self>) {
        if self.logging_in {
            return;
        }
        if self.login_mfa_step && !self.login_with_token {
            return crate::auth::submit_mfa(self, cx);
        }
        let creds = if self.login_with_token {
            Credentials::Token(self.login_token.read(cx).value().to_string())
        } else {
            Credentials::Password {
                login: self.login_email.read(cx).value().to_string(),
                password: self.login_password.read(cx).value().to_string(),
                undelete,
            }
        };
        self.logging_in = true;
        self.login_error = None;
        cx.notify();
        let fut = self.backend.login(creds);
        cx.spawn(async move |this, cx| {
            let res = fut.await;
            let _ = this.update(cx, |this, cx| {
                this.logging_in = false;
                match res {
                    Ok(ready) => {
                        this.login_mfa_step = false;
                        this.login_account = None;
                        this.apply_ready(ready, cx)
                    }
                    Err(_) if this.backend.needs_mfa() => {
                        this.login_account = None;
                        crate::auth::start_mfa(this, cx)
                    }
                    Err(e) => match e.account_status() {
                        Some(status) => {
                            if status == crate::backend::AccountStatus::Suspended && this.login_ui.adding {
                                crate::actions::close_modal();
                                crate::ui::modals::add_account::end(this);
                            }
                            let entering = this.login_account != Some(status);
                            this.login_account = Some(status);
                            crate::auth::retry_qr(this, cx);
                            if entering {
                                crate::auth::gate::enter(this, status, cx)
                            }
                        }
                        None => {
                            this.login_account = None;
                            this.login_error = Some(e.0.into())
                        }
                    },
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn clear_session(&mut self) {
        self.clips.stop();
        self.users.clear();
        self.guilds.clear();
        self.channels.clear();
        self.guild_channels.clear();
        self.dms.clear();
        self.roles.clear();
        self.members.clear();
        self.people.clear();
        self.presences.clear();
        self.messages.clear();
        self.selected_guild = None;
        self.chat.create_thread = None;
        self.selected_channel = None;
        self.last_channel.clear();
        self.nav.scroll_positions.clear();
        self.nav.prefs_loaded = false;
        self.lists.sidebar_rows.clear();
        self.lists.member_rows.clear();
        self.composing.typing.clear();
        self.composing.typing_label = None;
        self.composing.replying_to = None;
        self.composing.editing = None;
        self.vc.voice_channel = None;
        self.vc.voice_taken_elsewhere = None;
        self.switcher = None;
        self.chat = Default::default();
        self.lists.guild_list.reset(0);
        self.lists.sidebar_list.reset(0);
        self.lists.message_list.reset(0);
        self.lists.member_list.reset(0);
    }

    pub fn logout(&mut self, cx: &mut Context<Self>) {
        crate::ui::game_overlay::close(cx);
        self.persist_chat_position();
        let fut = self.backend.logout();
        cx.spawn(async move |_, _| {
            let _ = fut.await;
        })
        .detach();
        self.clear_session();
        self.nav.relationships.clear();
        self.nav.pending_friend_actions.clear();
        self.nav.relationship_revision = self.nav.relationship_revision.wrapping_add(1);
        self.login_mfa_step = false;
        self.login_ui.mfa = Default::default();
        self.login_error = None;
        self.screen = Screen::Login;
        cx.notify();
    }

    pub fn switch_account(&mut self, id: u64, cx: &mut Context<Self>) {
        if id == self.me.id.0 {
            return;
        }
        if id == crate::demo_account::ID {
            if crate::demo_account::enabled() {
                self.enter_demo(cx);
            }
            return;
        }
        if crate::demo_account::active() {
            if crate::demo_account::parked_id() == Some(id) {
                self.leave_demo(cx);
            }
            return;
        }
        crate::ui::game_overlay::close(cx);
        self.persist_chat_position();
        let fut = self.backend.switch_account(id);
        cx.spawn(async move |this, cx| {
            let res = fut.await;
            let _ = this.update(cx, |this, cx| {
                match res {
                    Ok(ready) => this.apply_ready(ready, cx),
                    Err(e) if e.0 == crate::t!("accounts.switch_failed").as_ref() => {}
                    Err(e) => {
                        this.logout(cx);
                        this.login_error = Some(e.0.into());
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn add_account(&mut self, cx: &mut Context<Self>) {
        crate::actions::close_modal();
        self.people.close_overlays();
        self.login_error = None;
        self.login_account = None;
        self.login_mfa_step = false;
        self.login_with_token = false;
        self.login_ui.adding = true;
        self.login_ui.clear_fields = true;
        self.login_ui.qr = crate::auth::QrState::Idle;
        crate::actions::open_modal(crate::ui::modals::Modal::AddAccount, None);
        cx.notify();
    }
}
