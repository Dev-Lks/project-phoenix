use super::*;

impl PhoenixApp {
    pub fn handle_event(&mut self, ev: AppEvent, cx: &mut Context<Self>) {
        match ev {
            AppEvent::Ready => {
                self.pull_server_collapse();
                if cx.has_global::<crate::ui::pickers::Pickers>() {
                    crate::ui::pickers::load_frecency(self, cx);
                }
            }
            AppEvent::MessageCreate(m) => {
                ui::call_toasts::on_message(self, &m, cx);
                let me = self.me.id.0;
                let pings = m.mention_everyone || m.content.contains(&format!("<@{me}>")) || m.content.contains(&format!("<@!{me}>"));
                let mention = (m.author != self.me.id && self.sel.channel != Some(m.channel) && !self.nav.is_blocked(m.author)).then_some((m.channel, pings));
                self.append_message(m, cx);
                if let Some((channel, true)) = mention.filter(|_| ui::a11y::on()) {
                    self.announce_mention(channel);
                }
            }
            AppEvent::MessageUpdate(m) => self.replace_message(m, cx),
            AppEvent::BurstReaction { channel, msg, emoji, emoji_id, colors } => {
                if let Some(p) = ui::burst::palette(&colors, !crate::theme::is_light()) {
                    ui::burst::play(ui::burst::Play { channel, msg, token: &emoji, emoji_id, accent: p.accent, kind: ui::burst::Kind::External }, cx);
                }
            }
            AppEvent::HistoryRefresh { channel, messages } => crate::history_ui::on_refresh(self, channel, messages, cx),
            AppEvent::MessageDelete { channel, id } => {
                crate::tts::on_message_delete(channel, id);
                self.parity.inbox.mentions.retain(|m| m.id != id);
                if let Some(mut e) = self.messages.remove(&channel) {
                    if let Some(ix) = e.index_of(id) {
                        e.msgs.remove(ix);
                        e.rendered.remove(ix);
                        let selected = self.sel.channel == Some(channel);
                        if selected {
                            self.lists.message_list.splice(ix + 1..ix + 2, 0);
                        }
                        if ix < e.msgs.len() {
                            e.rendered[ix] = self.render_msg(&e.msgs[ix], ix.checked_sub(1).map(|p| &e.msgs[p]));
                            if selected {
                                ui::chat::rows::refresh(&self.lists.message_list, ix + 1);
                            }
                        }
                    }
                    self.messages.insert(channel, e);
                }
            }
            AppEvent::TypingStart { channel, user, nick } => {
                if user != self.me.id {
                    match nick {
                        Some(n) => { self.composing.typing_nicks.insert((channel, user), n); }
                        None => { self.composing.typing_nicks.remove(&(channel, user)); }
                    }
                    let list = self.composing.typing.entry(channel).or_default();
                    list.retain(|(u, _)| *u != user);
                    list.push((user, Instant::now()));
                    self.update_typing_label();
                }
            }
            AppEvent::PresenceUpdate { user, presence } => {
                let mut changed = false;
                if user == self.me.id && self.presence != presence {
                    self.presence = presence;
                    changed = true;
                }
                changed |= self.people.on_presence(user, presence);
                changed |= self.presences.insert(user, presence) != Some(presence);
                for ms in self.members.values_mut() {
                    for m in ms.iter_mut().filter(|m| m.user == user && m.presence != presence) {
                        m.presence = presence;
                        changed = true;
                    }
                }
                if !changed {
                    return;
                }
                self.rebuild_members();
            }
            AppEvent::GuildMembers { guild, members } => {
                self.members.insert(guild, members);
                crate::member_index::invalidate(guild);
                if self.sel.guild == Some(guild) {
                    self.rebuild_members();
                    self.rebuild_sidebar();
                }
            }
            AppEvent::ChannelUnread { channel, unread, mentions } => {
                if let Some(c) = self.channels.get_mut(&channel) {
                    c.unread = unread;
                    c.mentions = mentions;
                }
                self.rebuild_sidebar();
            }
            AppEvent::VoiceFlags { user, flags } => crate::ui::voice_panel::set_flags(user, flags),
            AppEvent::GuildVoiceReset(guild) => {
                for ch in self.channels.values_mut().filter(|c| c.guild == Some(guild)) {
                    ch.voice_users.retain(|u| crate::voice::roster::is_net(*u));
                }
                if self.sel.guild == Some(guild) {
                    self.rebuild_sidebar();
                }
            }
            AppEvent::VoiceStateUpdate { guild, channel, user, own } => {
                self.apply_voice_state(guild, channel, user, own);
                if own && user == self.me.id {
                    self.maybe_play_entrance_sound(cx);
                }
                self.rebuild_sidebar();
            }
            AppEvent::Voice(e) => {
                if let crate::voice::VoiceUiEvent::Stream(crate::voice::StreamUiEvent::Preview { key, thumbnail }) = &e
                    && self.prefs.synced.flag("vo-stream-preview")
                {
                    let fut = self.backend.upload_stream_preview(key.clone(), thumbnail.clone());
                    let key = key.clone();
                    std::thread::spawn(move || {
                        let ok = futures::executor::block_on(fut).is_ok();
                        crate::voice::call::preview_uploaded(&key, ok);
                    });
                }
                match &e {
                    crate::voice::VoiceUiEvent::SpeakingFlags { user, flags } => {
                        crate::voice::priority::on_flags(self, *user, *flags);
                        if crate::voice::roster::on_clients(self, &[*user], true) {
                            self.rebuild_sidebar();
                        }
                    }
                    crate::voice::VoiceUiEvent::Clients { users, connected } => {
                        if crate::voice::roster::on_clients(self, users, *connected) {
                            self.rebuild_sidebar();
                        }
                    }
                    crate::voice::VoiceUiEvent::CameraFailed(f) => crate::ui::voice_panel::media_failure_modal(f, false),
                    crate::voice::VoiceUiEvent::ScreenFailed(f) => crate::ui::voice_panel::media_failure_modal(f, true),
                    _ => {}
                }
                let connected = matches!(e, crate::voice::VoiceUiEvent::Status(crate::voice::VoiceStatus::Connected));
                self.voice.apply(e);
                if connected {
                    self.maybe_play_entrance_sound(cx);
                }
            }
            AppEvent::Users(users) => {
                let fresh: Vec<u64> = users.iter().filter(|u| !self.users.contains_key(&u.id)).map(|u| u.id.0).collect();
                for u in users {
                    self.users.insert(u.id, u);
                }
                self.rerender_mentions_of(&fresh);
            }
            AppEvent::GuildChannels { guild, channels } => {
                self.set_guild_channels(guild, channels);
                self.pull_server_collapse();
                self.refresh_selected_guild_channels(guild, cx);
            }
            AppEvent::GuildRoles { guild, roles } => {
                self.roles.insert(guild, roles);
                crate::app::members::roles_changed();
                if self.sel.guild == Some(guild) {
                    self.rebuild_members();
                }
                crate::ui::modals::server_settings::roles_changed(self, guild, cx);
            }
            AppEvent::GuildMutes(guild) => {
                crate::ui::nav_menus::forget_local_guild_mute(guild);
                self.inbox_mutes_changed(cx);
            }
            AppEvent::GuildUnread { guild, unread, mentions } => {
                if let Some(g) = self.guilds.iter_mut().find(|g| g.id == guild) {
                    g.unread = unread;
                    g.mentions = mentions;
                }
            }
            AppEvent::GuildCreate { guild, channels, roles } => {
                let gid = guild.id;
                match self.guilds.iter_mut().find(|g| g.id == gid) {
                    Some(g) => *g = guild,
                    None => {
                        self.guilds.insert(0, guild);
                        self.lists.guild_list.reset(self.guilds.len() + 5);
                    }
                }
                self.roles.insert(gid, roles);
                crate::app::members::roles_changed();
                self.set_guild_channels(gid, channels);
                self.refresh_selected_guild_channels(gid, cx);
            }
            AppEvent::GuildDelete(gid) => {
                let was_preview = ui::join_flow::is_lurking(gid);
                ui::join_flow::clear_lurking(gid);
                self.guilds.retain(|g| g.id != gid);
                self.lists.guild_list.reset(self.guilds.len() + 5);
                self.set_guild_channels(gid, Vec::new());
                self.guild_channels.remove(&gid);
                self.members.remove(&gid);
                if self.sel.guild == Some(gid) {
                    self.select_guild(None, cx);
                    if was_preview {
                        ui::discovery::open(ui::discovery::Tab::Servers);
                    }
                }
            }
            AppEvent::DmUpsert(ch) => {
                let id = ch.id;
                if ch.guild.is_some() || self.channels.get(&id).is_some_and(|existing| existing.guild.is_some()) {
                    return;
                }
                let keep_unread = self.sel.channel == Some(id);
                let mut ch = ch;
                if keep_unread {
                    ch.unread = false;
                    ch.mentions = 0;
                }
                self.channels.insert(id, ch);
                self.place_dm(id);
                if self.sel.guild.is_none() {
                    self.rebuild_sidebar();
                }
            }
            AppEvent::DmDelete(id) => {
                if self.channels.get(&id).is_some_and(|channel| channel.guild.is_some()) {
                    return;
                }
                self.dms.retain(|d| *d != id);
                self.channels.remove(&id);
                if self.sel.guild.is_none() {
                    self.rebuild_sidebar();
                }
            }
            AppEvent::Nav(e) => self.on_nav_event(e, cx),
            AppEvent::SettingsChanged => ui::settings::on_ready(self, cx),
            AppEvent::FrecencyChanged => ui::pickers::reload_frecency(self, cx),
            AppEvent::SoundboardSounds { guild, sounds } => ui::pickers::soundboard::on_sounds(self, guild, sounds, cx),
            AppEvent::SoundboardSoundUpsert { guild, sound } => ui::pickers::soundboard::on_sound_upsert(self, guild, sound, cx),
            AppEvent::SoundboardSoundDelete { guild, sound } => ui::pickers::soundboard::on_sound_delete(self, guild, sound, cx),
            AppEvent::VoiceEffect(e) => crate::voice::soundboard::on_effect(self, e, cx),
            ev @ (AppEvent::MemberListRows { .. } | AppEvent::Activities { .. }) => {
                if let AppEvent::Activities { user, activities } = &ev
                    && *user == self.me.id
                {
                    self.people.custom_status = activities.iter().find(|x| x.kind == crate::presence::ActivityKind::Custom).and_then(|x| x.state.clone());
                }
                if !ui::members::on_event(self, ev, cx) {
                    return;
                }
            }
            AppEvent::PresenceReset => {
                let me = self.me.id;
                self.presences.retain(|u, _| *u == me);
                self.people.activities.retain(|u, _| *u == me);
            }
            AppEvent::RemoteAuth(u) => crate::auth::on_remote_auth(self, u, cx),
            AppEvent::Resync(r) => crate::commands::on_resync(self, r, cx),
            AppEvent::Parity(e) => crate::commands::on_event(self, e, cx),
            AppEvent::Connection(up) => self.boot.connection(up, std::time::Instant::now()),
            AppEvent::Disconnected(reason) => {
                self.clear_session();
                self.login.error = Some(reason.into());
                self.screen = Screen::Login;
            }
        }
        crate::sounds::watch::watch(self);
        cx.notify();
    }
}
