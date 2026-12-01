use std::{
    cell::RefCell,
    collections::{HashMap, HashSet, VecDeque},
    sync::Arc,
};

use gpui::Context;
use phoenix_backend::backend::Backend;
use phoenix_i18n::stamps::{format_day, format_time_full, format_time_short};
use phoenix_model::{ChannelKind, Id, Message, grouping};
use phoenix_text::{
    markdown::{MentionResolver, SoundboardMention},
    richtext::{self, RenderedMessage},
};

const PRELOAD_CAP: usize = 24;

thread_local! {
    static PRELOADED: RefCell<VecDeque<Id>> = const { RefCell::new(VecDeque::new()) };
}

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

pub trait HistoryHost: Sized + 'static {
    fn history_backend(&self) -> &Arc<dyn Backend>;
    fn selected_channel(&self) -> Option<Id>;
    fn selected_guild(&self) -> Option<Id>;
    fn is_last_channel(&self, id: Id) -> bool;
    fn channel_kind(&self, id: Id) -> Option<ChannelKind>;
    fn guild_target(&self, guild: Option<Id>) -> Option<Id>;
    fn history(&self, id: Id) -> Option<&ChannelMessages>;
    fn history_entry(&mut self, id: Id) -> &mut ChannelMessages;
    fn drop_history(&mut self, id: Id);
    fn load_first_page(&mut self, id: Id, cx: &mut Context<Self>);
}

fn preload_off() -> bool {
    static OFF: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *OFF.get_or_init(|| std::env::var_os("PHX_NO_PRELOAD").is_some())
}

fn preloadable<H: HistoryHost>(app: &H, id: Id) -> bool {
    !preload_off()
        && app.selected_channel() != Some(id)
        && app.channel_kind(id).is_some_and(|k| matches!(k, ChannelKind::Text | ChannelKind::Announcement))
        && !app.history(id).is_some_and(|e| e.loaded_once || e.loading)
}

pub fn preload<H: HistoryHost>(app: &mut H, id: Id, cx: &mut Context<H>) {
    if !preloadable(app, id) {
        return;
    }
    app.history_entry(id).loading = true;
    app.load_first_page(id, cx);
    let evicted = PRELOADED.with_borrow_mut(|q| {
        q.retain(|c| *c != id);
        q.push_back(id);
        if q.len() > PRELOAD_CAP { q.pop_front() } else { None }
    });
    if let Some(old) = evicted
        && app.selected_channel() != Some(old)
        && !app.is_last_channel(old)
        && app.history(old).is_some_and(|e| !e.loading && !e.detached && e.msgs.len() <= 50)
    {
        app.drop_history(old);
    }
}

pub fn hover_channel<H: HistoryHost>(app: &mut H, id: Id, cx: &mut Context<H>) {
    if preload_off() {
        app.history_backend().prefetch_messages(id);
        return;
    }
    if !preloadable(app, id) {
        return;
    }
    if app.history_backend().has_cached_messages(id) {
        preload(app, id, cx);
    } else {
        app.history_backend().prefetch_messages(id);
    }
}

pub fn hover_guild<H: HistoryHost>(app: &mut H, guild: Id, cx: &mut Context<H>) {
    if preload_off() || app.selected_guild() == Some(guild) {
        return;
    }
    if let Some(id) = app.guild_target(Some(guild)) {
        hover_channel(app, id, cx);
    }
}

pub fn warm_recent<H: HistoryHost>(app: &H, cx: &mut Context<H>) {
    if preload_off() {
        return;
    }
    let backend = app.history_backend().clone();
    cx.spawn(async move |this, cx| {
        cx.background_executor().timer(std::time::Duration::from_millis(1500)).await;
        let ids = cx.background_executor().spawn(async move { backend.recent_cached_channels(8) }).await;
        for id in ids {
            if this.update(cx, |a, cx| preload(a, id, cx)).is_err() {
                return;
            }
            cx.background_executor().timer(std::time::Duration::from_millis(150)).await;
        }
    })
    .detach();
}

#[derive(Default)]
pub struct PageResolver {
    pub users: HashMap<u64, String>,
    pub channels: HashMap<u64, String>,
    pub mention_channels: HashMap<u64, phoenix_text::markdown::MentionChannel>,
    pub roles: HashMap<u64, (String, Option<u32>, bool)>,
    pub sounds: HashMap<(u64, u64), SoundboardMention>,
    pub current_guild: Option<u64>,
    pub link_channels: HashMap<u64, phoenix_text::markdown::LinkChannel>,
    pub link_guilds: HashMap<u64, phoenix_text::markdown::LinkGuild>,
}

impl MentionResolver for PageResolver {
    fn user(&self, id: u64) -> Option<String> {
        self.users.get(&id).cloned()
    }
    fn channel(&self, id: u64) -> Option<String> {
        self.channels.get(&id).cloned()
    }
    fn mention_channel(&self, id: u64) -> Option<phoenix_text::markdown::MentionChannel> {
        self.mention_channels.get(&id).copied()
    }
    fn role(&self, id: u64) -> Option<String> {
        self.roles.get(&id).map(|r| r.0.clone())
    }
    fn role_color(&self, id: u64) -> Option<u32> {
        self.roles.get(&id).and_then(|r| r.1)
    }
    fn has_role(&self, id: u64) -> bool {
        self.roles.get(&id).is_some_and(|r| r.2)
    }
    fn current_guild(&self) -> Option<u64> {
        self.current_guild
    }
    fn link_channel(&self, id: u64) -> Option<phoenix_text::markdown::LinkChannel> {
        self.link_channels.get(&id).cloned()
    }
    fn link_guild(&self, id: u64) -> Option<phoenix_text::markdown::LinkGuild> {
        self.link_guilds.get(&id).cloned()
    }
    fn soundboard(&self, guild_id: u64, sound_id: u64) -> Option<SoundboardMention> {
        self.sounds.get(&(guild_id, sound_id)).or_else(|| self.sounds.get(&(0, sound_id))).cloned()
    }
}

pub fn link_ids(text: &str, guilds: &mut HashSet<u64>, channels: &mut HashSet<u64>) {
    for (i, _) in text.match_indices("https://") {
        if let Some(m) = phoenix_text::markdown::channel_link::match_url(&text[i..]) {
            if let Some(g) = m.guild {
                guilds.insert(g);
            }
            if let Some(c) = m.channel {
                channels.insert(c);
            }
        }
    }
}

pub fn mention_ids(text: &str, users: &mut HashSet<u64>, roles: &mut HashSet<u64>, channels: &mut HashSet<u64>) {
    for (i, _) in text.match_indices('<') {
        let rest = &text[i + 1..];
        let (set, body) = if let Some(b) = rest.strip_prefix("@&") {
            (&mut *roles, b)
        } else if let Some(b) = rest.strip_prefix("@!") {
            (&mut *users, b)
        } else if let Some(b) = rest.strip_prefix('@') {
            (&mut *users, b)
        } else if let Some(b) = rest.strip_prefix('#') {
            (&mut *channels, b)
        } else {
            continue;
        };
        let digits: &str = &body[..body.find(|c: char| !c.is_ascii_digit()).unwrap_or(body.len())];
        if body[digits.len()..].starts_with('>')
            && let Ok(id) = digits.parse()
        {
            set.insert(id);
        }
    }
}

struct MessagePageResolver<'a> {
    base: &'a PageResolver,
    sounds: &'a [phoenix_model::SoundboardSound],
}

impl MentionResolver for MessagePageResolver<'_> {
    fn user(&self, id: u64) -> Option<String> {
        self.base.user(id)
    }
    fn channel(&self, id: u64) -> Option<String> {
        self.base.channel(id)
    }
    fn mention_channel(&self, id: u64) -> Option<phoenix_text::markdown::MentionChannel> {
        self.base.mention_channel(id)
    }
    fn role(&self, id: u64) -> Option<String> {
        self.base.role(id)
    }
    fn role_color(&self, id: u64) -> Option<u32> {
        self.base.role_color(id)
    }
    fn has_role(&self, id: u64) -> bool {
        self.base.has_role(id)
    }
    fn current_guild(&self) -> Option<u64> {
        self.base.current_guild()
    }
    fn link_channel(&self, id: u64) -> Option<phoenix_text::markdown::LinkChannel> {
        self.base.link_channel(id)
    }
    fn link_guild(&self, id: u64) -> Option<phoenix_text::markdown::LinkGuild> {
        self.base.link_guild(id)
    }
    fn soundboard(&self, guild_id: u64, sound_id: u64) -> Option<SoundboardMention> {
        self.sounds
            .iter()
            .find(|s| s.id.0 == sound_id && (guild_id == 0 || s.guild.is_none_or(|g| g.0 == guild_id)))
            .map(|sound| SoundboardMention {
                name: sound.name.as_ref().map(ToString::to_string).filter(|n| !n.is_empty()).unwrap_or_else(|| "Unknown".into()),
                emoji_name: sound.emoji_name.as_ref().map(ToString::to_string),
            })
            .or_else(|| self.base.soundboard(guild_id, sound_id))
    }
}

pub fn render_page(
    msgs: &[Message],
    resolver: &PageResolver,
    me: Id,
    utc_offset: i64,
    revealed: &HashSet<(Id, usize)>,
) -> Vec<RenderedMessage> {
    (0..msgs.len())
        .map(|i| {
            let (m, prev) = (&msgs[i], i.checked_sub(1).map(|p| &msgs[p]));
            let message_resolver = MessagePageResolver {
                base: resolver,
                sounds: &m.soundboard_sounds,
            };
            let rev = |s: usize| revealed.contains(&(m.id, s));
            let (parsed, blocks, mentions_me, preview, preview_mentions) = richtext::build(&m.content, &message_resolver, me, &rev);
            RenderedMessage {
                group_start: grouping::starts_group(prev, m, utc_offset),
                day_divider: (prev.is_none() || grouping::day_divider(prev, m, utc_offset))
                    .then(|| format_day(m.timestamp)),
                time_full: format_time_full(m.timestamp),
                time_short: format_time_short(m.timestamp),
                blocks,
                mentions_me,
                preview,
                preview_mentions,
                parsed,
            }
        })
        .collect()
}

