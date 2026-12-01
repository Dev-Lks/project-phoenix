use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
    time::{Duration, Instant},
};

use chrono::Local;
use futures::StreamExt;
use gpui::{
    App, AppContext, Context, Entity, FocusHandle, Focusable, IntoElement, KeyBinding,
    ListAlignment, ListState, ParentElement, Render, SharedString, Styled, Subscription, Window,
    actions, div, prelude::*, px,
};
use gpui_component::input::{InputEvent, InputState};

use crate::{
    backend::{AppEvent, Backend, Credentials, EventSink, ReadyData},
    grouping,
    model::*,
    richtext::{self, RenderedMessage},
    theme::{Palette, c},
    ui,
};

mod events;
mod init;
mod members;
mod resolver;
mod time_fmt;
mod frame;
mod render;
mod session;
mod shell;
mod shell_host;

actions!(phoenix, [QuickSwitcher, Escape, EditLast, ToggleMembers]);

pub const CONTEXT: &str = "PhoenixApp";

pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new(crate::shortcuts::platform_keys("ctrl-k"), QuickSwitcher, Some(CONTEXT)),
        KeyBinding::new(crate::shortcuts::platform_keys("ctrl-,"), ui::settings::OpenSettings, Some(CONTEXT)),
        KeyBinding::new("escape", Escape, Some(CONTEXT)),
        KeyBinding::new(crate::shortcuts::platform_keys("ctrl-u"), ToggleMembers, Some(CONTEXT)),
    ]);
    crate::shortcuts::bind_keys(cx);
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Login,
    Main,
}

pub use phoenix_backend::state::lists::{MemberRow, SidebarRow};

const MAX_CACHED_CHANNELS: usize = 32;
const MAX_BG_CHANNEL_MSGS: usize = 200;
const FULL_HISTORY_CHANNELS: usize = 8;

#[derive(Default)]
pub struct ChannelMessages {
    pub msgs: Vec<Message>,
    pub rendered: Vec<RenderedMessage>,
    pub loading: bool,
    pub loaded_once: bool,
    pub reached_start: bool,
    pub detached: bool,
    pub last_used: u64,
}

impl ChannelMessages {
    pub fn index_of(&self, id: Id) -> Option<usize> {
        match self.msgs.binary_search_by_key(&id.0, |m| m.id.0) {
            Ok(i) if self.msgs[i].id == id => Some(i),
            _ => self.msgs.iter().rposition(|m| m.id == id),
        }
    }
}

pub use crate::ui::switcher::Switcher;

pub struct PhoenixApp {
    pub backend: Arc<dyn Backend>,
    pub screen: Screen,
    pub focus: FocusHandle,
    pub(crate) profile_fx_clock: ui::profile_fx::PlaybackClock,

    pub login: crate::auth::LoginForm,
    pub boot: crate::ui::boot::Boot,

    pub me: User,
    pub users: HashMap<Id, User>,
    pub guilds: Vec<Guild>,
    pub channels: HashMap<Id, Channel>,
    pub guild_channels: HashMap<Id, Vec<Id>>,
    pub dms: Vec<Id>,
    pub roles: HashMap<Id, Vec<Role>>,
    pub members: HashMap<Id, Vec<Member>>,
    pub presences: HashMap<Id, Presence>,
    pub messages: HashMap<Id, ChannelMessages>,

    pub sel: phoenix_backend::state::selection::Selection,
    pub side: phoenix_backend::state::side::SideState,
    pub nav: crate::ui::home::data::NavState,

    pub lists: phoenix_backend::state::lists::ListsSlice,


    pub composer: Entity<gpui_component::input::TextareaState>,
    pub composing: phoenix_backend::state::compose::ComposeState,

    pub presence: Presence,
    pub vc: phoenix_backend::state::voice::VoiceSlice,
    pub clips: crate::clips::Clips,
    pub voice: crate::voice::VoiceUi,
    pub show_members: bool,
    pub people: crate::presence::People,

    pub switcher: Option<Switcher>,
    pub settings: Option<ui::settings::SettingsState>,
    pub prefs: ui::settings::Prefs,
    pub login_ui: crate::auth::LoginUi,
    pub chat: crate::ui::chat::ChatState,
    pub parity: crate::commands::ParityUi,
    pub revealed: HashSet<(Id, usize)>,
    pub utc_offset: i64,
    pub(crate) regions: Option<ui::region::Regions>,
    _subs: Vec<Subscription>,
}

pub(crate) use resolver::Resolver;
pub use time_fmt::format_time_full;
pub(crate) use time_fmt::{format_day, format_time_short};

impl PhoenixApp {
    pub fn new(backend: Arc<dyn Backend>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let login_email = cx.new(|cx| InputState::new(window, cx));
        let login_password = cx.new(|cx| InputState::new(window, cx).masked(true));
        let login_token = cx.new(|cx| InputState::new(window, cx).masked(true));
        let login_mfa = cx.new(|cx| InputState::new(window, cx).placeholder(crate::t!("login_mfa.code_placeholder")));
        let login_phone = cx.new(|cx| InputState::new(window, cx));
        let max_rows = ((f32::from(window.viewport_size().height) * 0.5 / 22.).floor() as usize).max(2);
        let composer = cx.new(|cx| gpui_component::input::TextareaState::new(window, cx).auto_grow(1, max_rows).submit_on_enter(true));

        let init::Wiring { subs, message_list, logging_in } =
            init::wire(&backend, &composer, [&login_email, &login_password, &login_token, &login_mfa, &login_phone], window, cx);

        let utc_offset = Local::now().offset().local_minus_utc() as i64;
        let (self_mute, self_deaf) = {
            let p = crate::voice::prefs::prefs().lock();
            (p.self_mute, p.self_deaf)
        };
        Self {
            backend,
            profile_fx_clock: ui::profile_fx::PlaybackClock::new(window.is_window_active()),
            screen: Screen::Login,
            focus: cx.focus_handle(),
            login: crate::auth::LoginForm {
                email: login_email,
                password: login_password,
                token: login_token,
                with_token: false,
                mfa: login_mfa,
                phone: login_phone,
                mfa_step: false,
                error: None,
                account: None,
                busy: logging_in,
            },
            boot: Default::default(),
            me: User {
                id: Id(0),
                name: "".into(),
                display_name: "".into(),
                avatar: ImageRef::Default(0),
                bot: false,
                verified_bot: false,
                flags: 0,
                tag: None,
                tag_guild: None,
                nameplate: None,
                name_style: None,
                decoration: None,
            },
            users: HashMap::new(),
            guilds: Vec::new(),
            channels: HashMap::new(),
            guild_channels: HashMap::new(),
            dms: Vec::new(),
            roles: HashMap::new(),
            members: HashMap::new(),
            presences: HashMap::new(),
            messages: HashMap::new(),
            sel: Default::default(),
            side: Default::default(),
            nav: Default::default(),
            lists: phoenix_backend::state::lists::ListsSlice::new(message_list),
            composer,
            composing: Default::default(),
            presence: Presence::Online,
            vc: phoenix_backend::state::voice::VoiceSlice { mic_muted: self_mute, deafened: self_deaf, ..Default::default() },
            clips: Default::default(),
            voice: Default::default(),
            show_members: true,
            people: Default::default(),
            switcher: None,
            chat: Default::default(),
            parity: Default::default(),
            revealed: HashSet::new(),
            utc_offset,
            settings: None,
            prefs: ui::settings::load_prefs(),
            login_ui: Default::default(),
            regions: None,
            _subs: subs,
        }
    }

    pub fn apply_ready(&mut self, r: ReadyData, cx: &mut Context<Self>) {
        if self.login_ui.adding {
            crate::actions::close_modal();
            crate::ui::modals::add_account::end(self);
        }
        self.persist_chat_position();
        let mine = self.people.activities.remove(&r.me.id);
        let known_presences = std::mem::take(&mut self.presences);
        let known_activities = std::mem::take(&mut self.people.activities);
        let old_voice: HashMap<Id, Vec<Id>> = self
            .channels
            .values()
            .filter(|c| c.guild.is_some() && !c.voice_users.is_empty())
            .map(|c| (c.id, c.voice_users.clone()))
            .collect();
        let in_call = self.vc.voice_channel;
        self.clear_session();
        if let Some(a) = mine {
            self.people.custom_status = a.iter().find(|x| x.kind == crate::presence::ActivityKind::Custom).and_then(|x| x.state.clone());
            self.people.activities.insert(r.me.id, a);
        }
        let mine_status = known_presences.get(&r.me.id).copied();
        self.presences = known_presences;
        self.presences.extend(r.presences);
        for (u, a) in known_activities {
            self.people.activities.entry(u).or_insert(a);
        }
        self.me = r.me;
        if let Some(p) = mine_status {
            self.presence = p;
        }
        self.users = r.users.into_iter().map(|u| (u.id, u)).collect();
        self.guilds = r.guilds;
        for (g, roles) in r.roles {
            self.roles.insert(g, roles);
        }
        for mut ch in r.channels {
            if let Some(g) = ch.guild {
                self.guild_channels.entry(g).or_default().push(ch.id);
            }
            if ch.voice_users.is_empty()
                && ch.guild.is_some()
                && let Some(old) = old_voice.get(&ch.id)
            {
                ch.voice_users = old.clone();
            }
            if ch.guild.is_some() {
                for (u, _) in self.vc.pending_voice.iter().filter(|(_, c)| **c == ch.id) {
                    if !ch.voice_users.contains(u) {
                        ch.voice_users.push(*u);
                    }
                }
            }
            self.channels.insert(ch.id, ch);
        }
        for list in self.guild_channels.values_mut() {
            list.sort_by_key(|id| self.channels[id].position);
        }
        self.vc.voice_channel = self.vc.pending_own_voice.take().or(in_call);
        crate::voice::roster::reapply(self);
        if self.vc.voice_channel.is_some() {
            crate::ui::voice_effects::prewarm();
        }
        for ch in r.dm_channels {
            if ch.guild.is_none() && !self.channels.contains_key(&ch.id) {
                self.dms.push(ch.id);
                self.channels.insert(ch.id, ch);
            }
        }
        self.lists.guild_list.reset(self.guilds.len() + 5);
        self.screen = Screen::Main;
        self.nav_after_ready();
        self.refresh_relationships(cx);
        let first = self.guilds.first().map(|g| g.id);
        self.select_guild(first, cx);
        ui::settings::on_ready(self, cx);
    }

    pub fn select_guild(&mut self, guild: Option<Id>, cx: &mut Context<Self>) {
        crate::ui::discovery::close();
        crate::memory::release_soon();
        self.sel.guild = guild;
        self.side.favorites_view = false;
        self.rebuild_sidebar();
        self.rebuild_members();
        self.backend.select_guild(guild).detach_ok();
        let target = self.guild_target(guild);
        self.nav_home_target(guild, target.is_some());
        if let Some(t) = target {
            self.open_channel_chat(t, cx);
        } else {
            self.remember_chat_position();
            self.chat.create_thread = None;
            self.sel.channel = None;
            crate::ui::search::on_context_change(self, cx);
            self.lists.message_list.reset(0);
            self.save_nav_prefs();
        }
        cx.notify();
    }

    pub(crate) fn guild_target(&self, guild: Option<Id>) -> Option<Id> {
        if let Some(g) = guild.filter(|g| ui::join_flow::is_lurking(*g)) {
            return self.guild_channels.get(&g)?.iter().copied().filter(|c| !self.is_trap_channel(*c)).find(|id| {
                self.channels.get(id).is_some_and(|c| matches!(c.kind, ChannelKind::Text | ChannelKind::Announcement | ChannelKind::Forum))
            });
        }
        self.sel.last_channel.get(&guild).copied().filter(|id| !self.is_trap_channel(*id) && self.channels.get(id).is_some_and(|c| c.guild == guild)).or_else(|| match guild {
            Some(g) => self.guild_channels.get(&g).and_then(|l| {
                let open = |id: &Id| !self.is_trap_channel(*id);
                l.iter().copied().filter(open).find(|id| {
                    matches!(self.channels[id].kind, ChannelKind::Text | ChannelKind::Announcement)
                        && matches!(self.channels[id].name.to_lowercase().as_str(), "general" | "général")
                })
                .or_else(|| {
                    l.iter().copied().filter(open).find(|id| self.channels[id].kind == ChannelKind::Text)
                })
                .or_else(|| {
                    l.iter().copied().filter(open).find(|id| matches!(self.channels[id].kind, ChannelKind::Announcement | ChannelKind::Forum))
                })
            }),
            None => None,
        })
    }

    pub fn is_trap_channel(&self, id: Id) -> bool {
        phoenix_api::trap::is_trap(id.0)
            || self.channels.get(&id).is_some_and(|c| phoenix_api::trap::trap_text(&c.name, c.topic.as_deref()))
    }

    pub(crate) fn refuse_trap_in_agent_session(&self, id: Id) {
        if phoenix_api::rest::guard::agent_session() && self.is_trap_channel(id) {
            let msg = format!("agent session tried to open the trap channel {}; stopping before anything is sent", id.0);
            tracing::error!("{msg}");
            eprintln!("{msg}");
            std::process::exit(70);
        }
    }

    fn refresh_guild_mentions(&mut self, guild: Option<Id>) {
        let Some(g) = guild else { return };
        let n = self.guild_channels.get(&g).map_or(0, |l| l.iter().filter_map(|c| self.channels.get(c)).map(|c| c.mentions).sum());
        if let Some(gg) = self.guilds.iter_mut().find(|x| x.id == g) {
            gg.mentions = n;
        }
    }

    pub fn select_channel(&mut self, id: Id, cx: &mut Context<Self>) {
        self.refuse_trap_in_agent_session(id);
        crate::memory::release_soon();
        let Some(ch) = self.channels.get(&id) else { return };
        if matches!(ch.kind, ChannelKind::Voice | ChannelKind::Stage) {
            if ch.guild.is_some_and(ui::join_flow::is_lurking) {
                self.open_channel_chat(id, cx);
                return;
            }
            if self.voice_switch_needs_confirm(id) {
                self.confirm_voice_switch(id, cx);
                return;
            }
            self.enter_voice_channel(id, cx);
            return;
        }
        self.open_channel_chat(id, cx);
    }

    pub(crate) fn enter_voice_channel(&mut self, id: Id, cx: &mut Context<Self>) {
        self.join_voice(Some(id), cx);
        self.open_channel_chat(id, cx);
        crate::ui::call_view::show(id);
    }

    pub fn voice_switch_needs_confirm(&self, target: Id) -> bool {
        let Some(cur) = self.vc.voice_channel else { return false };
        if cur == target || !self.prefs.local.flag("vo-switch-warn", true) {
            return false;
        }
        let guild = self.channels.get(&target).and_then(|c| c.guild);
        let afk = guild.and_then(|g| self.guilds.iter().find(|x| x.id == g)).and_then(|g| g.afk_channel);
        afk != Some(cur)
    }

    fn confirm_voice_switch(&mut self, id: Id, cx: &mut Context<Self>) {
        crate::actions::open_modal(ui::modals::Modal::VoiceSwitch(ui::modals::voice_pick::VoiceSwitch { channel: id, dont_ask: false }), None);
        cx.notify();
    }

    pub fn open_channel_chat(&mut self, id: Id, cx: &mut Context<Self>) {
        self.refuse_trap_in_agent_session(id);
        self.remember_chat_position();
        crate::ui::discovery::close();
        crate::ui::favorites::on_channel_opened(self, id);
        crate::commands::state::remember_read_mark(self, id);
        let Some(ch) = self.channels.get_mut(&id) else { return };
        ch.unread = false;
        ch.mentions = 0;
        let guild = ch.guild;
        self.refresh_guild_mentions(guild);
        if guild != self.sel.guild {
            self.sel.guild = guild;
            self.rebuild_sidebar();
            self.rebuild_members();
        }
        if self.sel.channel != Some(id) {
            self.chat.create_thread = None;
        }
        self.sel.channel = Some(id);
        crate::ui::search::on_context_change(self, cx);
        crate::notifications::clear(id.0);
        crate::ui::chat::voice_message::on_channel_change(self, cx);
        crate::ui::switcher::visit(self, id);
        if !guild.is_some_and(ui::join_flow::is_lurking) {
            self.sel.last_channel.insert(guild, id);
            self.nav_channel_selected(guild);
        }
        self.composing.replying_to = None;
        self.composing.editing = None;
        self.chat_on_select(id, cx);
        self.update_typing_label();
        self.backend.select_channel(id).detach_ok();
        let tick = self.messages.values().map(|e| e.last_used).max().unwrap_or(0) + 1;
        let entry = self.messages.entry(id).or_default();
        entry.last_used = tick;
        self.lists.message_list.reset(entry.msgs.len() + 1);
        if self.messages.len() > MAX_CACHED_CHANNELS {
            let evict = self
                .messages
                .iter()
                .filter(|(k, e)| **k != id && !e.loading)
                .min_by_key(|(_, e)| e.last_used)
                .map(|(k, _)| *k);
            if let Some(old) = evict {
                self.messages.remove(&old);
            }
        }
        self.trim_old_histories(id);
        let entry = self.messages.entry(id).or_default();
        crate::perf::channel_opened(id.0);
        let cached = entry.loaded_once;
        let now = chrono::Utc::now().timestamp();
        let exp = |u: &SharedString| crate::media::signed_url_expired(u, now);
        let stale = cached
            && entry.msgs.iter().rev().take(50).any(|m| {
                m.attachments.iter().any(|a| exp(&a.url) || exp(&a.original))
                    || m.embeds.iter().any(|e| e.thumbnail.iter().chain(&e.image).chain(&e.images).chain(&e.video).any(|x| exp(&x.url)))
            });
        if cached {
            crate::perf::channel_messages_ready(id.0, "memory");
        }
        if !entry.loaded_once && !entry.loading {
            entry.loading = true;
            crate::history_ui::load_first_page(self, id, cx);
        }
        if cached {
            crate::commands::state::apply_read_mark(self, id);
            self.restore_chat_position(id, cx);
            if stale {
                self.backend.prefetch_messages(id);
            }
        }
        cx.notify();
    }

    fn trim_old_histories(&mut self, current: Id) {
        let mut recent: Vec<u64> = self.messages.iter().filter(|(k, _)| **k != current).map(|(_, e)| e.last_used).collect();
        if recent.len() <= FULL_HISTORY_CHANNELS {
            return;
        }
        recent.sort_unstable_by_key(|u| std::cmp::Reverse(*u));
        let cutoff = recent[FULL_HISTORY_CHANNELS - 1];
        for (k, e) in self.messages.iter_mut() {
            if *k == current || e.last_used >= cutoff || e.loading || e.detached || e.msgs.len() <= MAX_BG_CHANNEL_MSGS {
                continue;
            }
            let drop_n = e.msgs.len() - MAX_BG_CHANNEL_MSGS;
            e.msgs.drain(..drop_n);
            e.rendered.drain(..drop_n.min(e.rendered.len()));
            e.msgs.shrink_to_fit();
            e.rendered.shrink_to_fit();
            e.reached_start = false;
        }
    }

    pub fn load_older(&mut self, cx: &mut Context<Self>) {
        crate::history_ui::load_older(self, cx);
    }

    pub(crate) fn resolver(&self) -> Resolver<'_> {
        Resolver { users: &self.users, channels: &self.channels, roles: &self.roles, members: &self.members, soundboard_sounds: &[], me: self.me.id, guild: self.sel.guild, guilds: &self.guilds, nav: &self.nav }
    }

    pub(crate) fn resolver_with_sounds<'a>(&'a self, sounds: &'a [crate::model::SoundboardSound], channel: Id) -> Resolver<'a> {
        let guild = self.channels.get(&channel).or_else(|| self.nav.find_thread(channel)).and_then(|c| c.guild).or(self.sel.guild);
        Resolver { users: &self.users, channels: &self.channels, roles: &self.roles, members: &self.members, soundboard_sounds: sounds, me: self.me.id, guild, guilds: &self.guilds, nav: &self.nav }
    }

    pub(crate) fn render_msg(&self, m: &Message, prev: Option<&Message>) -> RenderedMessage {
        let revealed = |i: usize| self.revealed.contains(&(m.id, i));
        let (parsed, mut blocks, mentions_me, preview, preview_mentions) =
            richtext::build(&m.content, &self.resolver_with_sounds(&m.soundboard_sounds, m.channel), self.me.id, &revealed);
        if m.send_state == crate::model::SendState::Failed {
            blocks = richtext::render_blocks(&parsed, &revealed, ui::chat::tk(crate::theme::generated::idx::TEXT_FEEDBACK_CRITICAL));
        }
        RenderedMessage {
            group_start: grouping::starts_group(prev, m, self.utc_offset),
            day_divider: (prev.is_none() || grouping::day_divider(prev, m, self.utc_offset))
                .then(|| format_day(m.timestamp)),
            time_full: format_time_full(m.timestamp),
            time_short: format_time_short(m.timestamp),
            blocks,
            mentions_me,
            preview,
            preview_mentions,
            parsed,
        }
    }

    pub(crate) fn insert_history(&mut self, ch: Id, page: Vec<Message>, older: bool, cx: &mut Context<Self>) {
        if !older {
            crate::perf::channel_messages_ready(ch.0, "load");
        }
        let mut entry = self.messages.remove(&ch).unwrap_or_default();
        entry.loading = false;
        entry.loaded_once = true;
        if page.len() < 50 {
            entry.reached_start = true;
        }
        let n = page.len();
        let mut all = page;
        if older {
            all.extend(std::mem::take(&mut entry.msgs));
        }
        let rendered: Vec<RenderedMessage> = if older {
            let mut r: Vec<_> = (0..n.min(all.len()))
                .map(|i| self.render_msg(&all[i], i.checked_sub(1).map(|p| &all[p])))
                .collect();
            let mut old = std::mem::take(&mut entry.rendered);
            if let Some(first) = old.first_mut()
                && n < all.len()
            {
                *first = self.render_msg(&all[n], n.checked_sub(1).map(|p| &all[p]));
            }
            r.extend(old);
            r
        } else {
            (0..all.len())
                .map(|i| self.render_msg(&all[i], i.checked_sub(1).map(|p| &all[p])))
                .collect()
        };
        entry.msgs = all;
        entry.rendered = rendered;
        let len = entry.msgs.len();
        self.messages.insert(ch, entry);
        if self.sel.channel == Some(ch) {
            if older {
                ui::chat::rows::prepend(&self.lists.message_list, ch, n, len);
            } else {
                self.lists.message_list.reset(len + 1);
            }
        }
        self.resume_pending_jump(ch, cx);
        cx.notify();
    }

    pub(crate) fn append_message(&mut self, m: Message, cx: &mut Context<Self>) {
        crate::tts::on_message(self, &m);
        if self.take_echo(&m, cx) {
            return;
        }
        ui::chat::welcome::record_message(self, &m);
        let ch = m.channel;
        let selected = self.sel.channel == Some(ch);
        let mention = m.content.contains(&format!("<@{}>", self.me.id.0)) && !self.nav.is_blocked(m.author);
        if let Some(t) = self.composing.typing.get_mut(&ch) {
            t.retain(|(u, _)| *u != m.author);
        }
        if self.messages.get(&ch).is_some_and(|e| e.detached) {
            if selected {
                self.chat_note_incoming(false, m.timestamp);
            }
            cx.notify();
            return;
        }
        let Some(mut entry) = self.messages.remove(&ch) else {
            if let Some(c) = self.channels.get_mut(&ch) {
                c.unread = true;
                if mention {
                    c.mentions += 1;
                }
            }
            return;
        };
        if entry.msgs.last().is_some_and(|l| l.id.0 >= m.id.0) && entry.index_of(m.id).is_some() {
            self.messages.insert(ch, entry);
            return;
        }
        let r = self.render_msg(&m, entry.msgs.last());
        let (own, ts) = (m.author == self.me.id, m.timestamp);
        entry.msgs.push(m);
        entry.rendered.push(r);
        if !selected && entry.msgs.len() > MAX_BG_CHANNEL_MSGS {
            let drop_n = entry.msgs.len() - MAX_BG_CHANNEL_MSGS;
            entry.msgs.drain(..drop_n);
            entry.rendered.drain(..drop_n);
            entry.reached_start = false;
        }
        let len = entry.msgs.len();
        self.messages.insert(ch, entry);
        if selected {
            ui::chat::rows::insert(&self.lists.message_list, len, 1);
            self.chat_note_incoming(own, ts);
        } else if let Some(c) = self.channels.get_mut(&ch) {
            c.unread = true;
        }
        self.update_typing_label();
        cx.notify();
    }

    pub(crate) fn replace_message(&mut self, m: Message, cx: &mut Context<Self>) {
        let ch = m.channel;
        let Some(mut entry) = self.messages.remove(&ch) else { return };
        if let Some(ix) = entry.index_of(m.id) {
            entry.rendered[ix] = self.render_msg(&m, ix.checked_sub(1).map(|p| &entry.msgs[p]));
            entry.msgs[ix] = m;
            if self.sel.channel == Some(ch) {
                ui::chat::rows::refresh(&self.lists.message_list, ix + 1);
            }
        }
        self.messages.insert(ch, entry);
        cx.notify();
    }

    pub(crate) fn rerender_mentions_of(&mut self, users: &[u64]) {
        if users.is_empty() {
            return;
        }
        let pats: Vec<String> = users.iter().flat_map(|u| [format!("<@{u}>"), format!("<@!{u}>")]).collect();
        self.rerender_matching(&pats);
    }

    pub(crate) fn rerender_channel_mentions_of(&mut self, channels: &[u64]) {
        let pats: Vec<String> = channels.iter().map(|c| format!("<#{c}>")).collect();
        self.rerender_matching(&pats);
    }

    fn rerender_matching(&mut self, pats: &[String]) {
        if pats.is_empty() {
            return;
        }
        let chans: Vec<Id> = self.messages.keys().copied().collect();
        for ch in chans {
            let Some(mut entry) = self.messages.remove(&ch) else { continue };
            for ix in 0..entry.msgs.len().min(entry.rendered.len()) {
                if pats.iter().any(|p| entry.msgs[ix].content.contains(p.as_str())) {
                    entry.rendered[ix] = self.render_msg(&entry.msgs[ix], ix.checked_sub(1).map(|p| &entry.msgs[p]));
                    if self.sel.channel == Some(ch) {
                        ui::chat::rows::refresh(&self.lists.message_list, ix + 1);
                    }
                }
            }
            self.messages.insert(ch, entry);
        }
    }

    pub fn reveal_spoiler(&mut self, msg: Id, spoiler: usize, cx: &mut Context<Self>) {
        self.revealed.insert((msg, spoiler));
        let Some(ch) = self.sel.channel else { return };
        if let Some(m) = self
            .messages
            .get(&ch)
            .and_then(|e| e.msgs.iter().find(|x| x.id == msg).cloned())
        {
            self.replace_message(m, cx);
        }
    }

    fn announce_mention(&self, channel: Id) {
        let Some(ch) = self.channels.get(&channel) else { return };
        let dm = ch.guild.is_none();
        let group = self.nav.extras.get(&channel).is_some_and(|e| e.recipients > 1 || e.group_icon.is_some());
        let info = ui::a11y::ChannelInfo { unread: ch.unread, mentions: ch.mentions.max(1), ..Default::default() };
        ui::a11y::announce(ui::a11y::channel(ui::a11y::Kind::of(ch.kind, dm, group), &ch.name, &info), false);
    }

    pub fn apply_voice_state(&mut self, guild: Option<Id>, channel: Option<Id>, user: Id, own: bool) {
        let guild = guild.or_else(|| channel.and_then(|c| self.channels.get(&c)).and_then(|c| c.guild));
        let call_guild = self.vc.voice_channel.and_then(|c| self.channels.get(&c)).map(|c| c.guild);
        if guild.is_none() {
            let dm = channel.filter(|c| self.channels.get(c).is_some_and(|x| x.guild.is_none()));
            crate::commands::state::call_voice_state(&mut self.parity.call_users, dm, user);
        }
        if guild.is_some() && call_guild == Some(guild) {
            crate::voice::roster::forget(user);
        }
        match (guild, channel) {
            (Some(g), _) => {
                for ch in self.channels.values_mut().filter(|c| c.guild == Some(g)) {
                    ch.voice_users.retain(|u| *u != user);
                }
                self.vc.pending_voice.remove(&user);
                if let Some(c) = channel.and_then(|c| self.channels.get_mut(&c)) {
                    c.voice_users.push(user);
                } else if let Some(c) = channel {
                    self.vc.pending_voice.insert(user, c);
                }
            }
            (None, Some(c)) if !self.channels.contains_key(&c) => {
                self.vc.pending_voice.insert(user, c);
            }
            _ => {}
        }
        if user == self.me.id && !own && channel.is_some() && call_guild == Some(guild) {
            crate::voice::roster::reset(self);
            self.vc.voice_taken_elsewhere = self.vc.voice_channel;
            self.vc.voice_channel = None;
            self.vc.pending_own_voice = None;
        }
        if user == self.me.id && own {
            let stale_leave = channel.is_none() && guild.is_some() && call_guild.is_some_and(|g| g != guild);
            if !stale_leave {
                let prev = self.vc.voice_channel;
                if channel != prev {
                    crate::voice::roster::reset(self);
                }
                if channel.is_some() {
                    crate::ui::voice_effects::prewarm();
                    self.vc.voice_taken_elsewhere = None;
                }
                self.vc.voice_channel = channel;
                self.vc.pending_own_voice = channel.filter(|c| !self.channels.contains_key(c));
            }
        }
    }

    fn refresh_selected_guild_channels(&mut self, guild: Id, cx: &mut Context<Self>) {
        if self.sel.guild != Some(guild) {
            return;
        }
        if ui::join_flow::is_lurking(guild) && self.sel.channel.is_none() && ui::discovery::current().is_none() {
            if let Some(channel) = self.guild_target(Some(guild)) {
                self.open_channel_chat(channel, cx);
            } else {
                self.lists.message_list.reset(0);
            }
        }
        self.rebuild_sidebar();
    }

    fn set_guild_channels(&mut self, guild: Id, channels: Vec<crate::model::Channel>) {
        if let Some(old) = self.guild_channels.remove(&guild) {
            for id in old {
                self.channels.remove(&id);
            }
        }
        let mut ids = Vec::with_capacity(channels.len());
        for mut ch in channels {
            if self.sel.channel == Some(ch.id) {
                ch.unread = false;
                ch.mentions = 0;
            }
            ids.push(ch.id);
            self.channels.insert(ch.id, ch);
        }
        ids.sort_by_key(|id| self.channels[id].position);
        self.guild_channels.insert(guild, ids);
        crate::voice::roster::reapply(self);
        if let Some(sel) = self.sel.channel
            && !self.channels.contains_key(&sel)
        {
            self.chat.create_thread = None;
            self.sel.channel = None;
        }
    }

    pub fn delete_message(&mut self, id: Id, cx: &mut Context<Self>) {
        let Some(ch) = self.sel.channel else { return };
        if self.messages.get(&ch).and_then(|e| e.index_of(id).map(|i| &e.msgs[i])).is_some_and(ui::chat::pending::is_local) {
            self.discard_local(ch, id, cx);
            return;
        }
        self.backend.delete_message(ch, id).detach_ok();
        cx.notify();
    }

    fn expire_typing(&mut self, cx: &mut Context<Self>) {
        let before = self.composing.typing.values().map(Vec::len).sum::<usize>();
        for v in self.composing.typing.values_mut() {
            v.retain(|(_, t)| t.elapsed() < Duration::from_secs(10));
        }
        if before != self.composing.typing.values().map(Vec::len).sum::<usize>() {
            self.update_typing_label();
            cx.notify();
        }
    }

    pub fn typing_name(&self, channel: Id, user: Id) -> Option<SharedString> {
        if self.nav.is_blocked(user) || self.nav.is_ignored(user) {
            return None;
        }
        self.composing.typing_nicks
            .get(&(channel, user))
            .cloned()
            .or_else(|| self.member_nick(user))
            .or_else(|| self.users.get(&user).map(|u| u.display_name.clone()))
    }

    fn update_typing_label(&mut self) {
        let names: Vec<SharedString> = self
            .sel.channel
            .and_then(|c| self.composing.typing.get(&c).map(|v| (c, v)))
            .map(|(c, v)| v.iter().filter_map(|(u, _)| self.typing_name(c, *u)).collect())
            .unwrap_or_default();
        self.composing.typing_label = match names.as_slice() {
            [] => None,
            [a] => Some(crate::t!("chat.typing_one", a = a)),
            [a, b] => Some(crate::t!("chat.typing_two", a = a, b = b)),
            [a, b, c] => Some(crate::t!("chat.typing_three", a = a, b = b, c = c)),
            _ => Some(crate::t!("chat.typing_many")),
        };
    }

    fn on_composer_change(&mut self, cx: &mut Context<Self>) {
        ui::chat::rich_input::sync(self, cx);
        if let Some(ch) = self.sel.channel
            && !self.composer.read(cx).value().is_empty()
        {
            self.backend.trigger_typing(ch).detach_ok();
        }
    }

    pub fn submit_composer(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.composing.editing.is_none() && ui::chat::composer::channel_read_only(self) {
            return;
        }
        if self.composing.editing.is_none() {
            let announce = ui::chat::announce::is_active(self);
            if announce && !ui::chat::announce::prepare_submit(self, window, cx) {
                return;
            }
            let handled = self.chat_submit(window, cx);
            if announce {
                let sent = self.composer.read(cx).value().is_empty();
                ui::chat::announce::finish_submit(self, sent, window, cx);
            }
            if handled {
                return;
            }
        }
        let Some(ch) = self.sel.channel else { return };
        let text = ui::chat::rich_input::take_plain(self.composer.read(cx).value().trim());
        if text.is_empty() {
            return;
        }
        if self.composing.editing.is_none() && ui::chat::composer::send_held(self, ch) {
            ui::chat::composer::emphasize_cooldown();
            cx.notify();
            return;
        }
        self.composer.update(cx, |s, cx| s.set_value("", window, cx));
        let text = if self.prefs.synced.flag("emoticons") { ui::settings::emoticons::convert(&text) } else { text };
        if let Some(id) = self.composing.editing.take() {
            let fut = self.backend.edit_message(ch, id, text);
            cx.spawn(async move |this, cx| {
                if let Ok(m) = fut.await {
                    let _ = this.update(cx, |this, cx| this.replace_message(m, cx));
                }
            })
            .detach();
        } else {
            let reply = self.composing.replying_to.take();
            ui::chat::composer::note_sent(ch);
            let fut = self.backend.send_message(ch, text, reply);
            cx.spawn(async move |this, cx| {
                if let Ok(m) = fut.await {
                    let _ = this.update(cx, |this, cx| this.append_message(m, cx));
                }
            })
            .detach();
        }
        cx.notify();
    }

    pub fn edit_last(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if !self.composer.read(cx).value().is_empty() {
            return false;
        }
        let Some(ch) = self.sel.channel else { return false };
        let Some(m) = self
            .messages
            .get(&ch)
            .and_then(|e| e.msgs.iter().rev().find(|m| self.can_edit(m)))
        else {
            return false;
        };
        let id = m.id;
        self.start_edit(id, window, cx);
        true
    }

    pub fn start_reply(&mut self, id: Id, window: &mut Window, cx: &mut Context<Self>) {
        self.composing.replying_to = Some(id);
        self.composing.editing = None;
        self.composer.update(cx, |s, cx| s.focus(window, cx));
        cx.notify();
    }

    pub fn open_switcher(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        ui::switcher::open(self, window, cx);
    }

    pub fn close_switcher(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.switcher = None;
        self.composer.update(cx, |s, cx| s.focus(window, cx));
        cx.notify();
    }

    pub(crate) fn on_escape(&mut self, _: &Escape, window: &mut Window, cx: &mut Context<Self>) {
        self.escape_stack(window, cx);
        cx.notify();
    }
}

trait DetachOk {
    fn detach_ok(self);
}
impl<T: Send + 'static> DetachOk for crate::backend::BoxFuture<T> {
    fn detach_ok(self) {
        std::thread::spawn(move || {
            let _ = futures::executor::block_on(self);
        });
    }
}

#[cfg(test)]
mod trap_tests {
    use std::sync::Arc;

    use super::PhoenixApp;
    use crate::{backend::Backend, mock::MockBackend, model::ChannelKind};

    #[gpui::test]
    fn opening_a_server_never_lands_on_a_honeypot(cx: &mut gpui::TestAppContext) {
        let backend = Arc::new(MockBackend::synchronous());
        let ready = futures::executor::block_on(backend.login(crate::backend::Credentials::Token("x".into()))).unwrap();
        cx.update(gpui_component::init);
        let window = cx.add_window(|w, cx| PhoenixApp::new(backend.clone(), w, cx));
        window
            .update(cx, |app, _, cx| {
                app.apply_ready(ready, cx);
                let g = app.guilds[0].id;
                let text: Vec<_> = app.guild_channels[&g].iter().copied().filter(|c| app.channels[c].kind == ChannelKind::Text).collect();
                assert!(text.len() >= 2);
                for c in app.guild_channels[&g].clone() {
                    if let Some(ch) = app.channels.get_mut(&c) {
                        ch.name = "salon".into();
                    }
                }
                app.sel.last_channel.clear();
                app.channels.get_mut(&text[0]).unwrap().name = "〢🍯・honeypot".into();
                assert!(app.is_trap_channel(text[0]));
                assert!(!app.is_trap_channel(text[1]));
                assert_eq!(app.guild_target(Some(g)), Some(text[1]));
                app.channels.get_mut(&text[1]).unwrap().topic = Some("Honeypot, do not post here".into());
                assert!(app.is_trap_channel(text[1]));
                assert_ne!(app.guild_target(Some(g)), Some(text[1]));
                app.sel.last_channel.insert(Some(g), text[0]);
                assert_ne!(app.guild_target(Some(g)), Some(text[0]));
                app.select_guild(Some(g), cx);
                assert!(app.sel.channel.is_none_or(|c| !app.is_trap_channel(c)));
            })
            .unwrap();
    }
}

