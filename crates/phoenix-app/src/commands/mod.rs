pub mod builtin;
pub mod exec;
pub mod guide;
pub mod slash;
pub mod state;
pub mod store;

pub use state::{ParityEvent, ParityUi, from_gateway, on_event};

use std::sync::OnceLock;

use gpui::Context;
use parking_lot::Mutex;

use crate::app::PhoenixApp as App;
pub use phoenix_backend::types::events::{GuildEvent};
pub use phoenix_backend::reducers::parse::{parse_event, parse_onboarding, shows_new_badge};
pub use phoenix_backend::types::commands::{FolderSync, ForumPost, ForumSettings, ForumTag, InventoryEntry, ModAction, OnboardingOption, OnboardingPrompt, ParityReply, ParityRequest, PollAnswerDraft, PostFile, Resync, SlashCommand};

fn session_slot() -> &'static Mutex<String> {
    static S: OnceLock<Mutex<String>> = OnceLock::new();
    S.get_or_init(|| Mutex::new(String::new()))
}

pub fn set_session_id(id: &str) {
    *session_slot().lock() = id.to_owned();
}

pub fn session_id() -> String {
    session_slot().lock().clone()
}

pub fn on_resync(app: &mut App, r: Resync, cx: &mut Context<App>) {
    let (guild, channel) = (app.selected_guild, app.selected_channel);
    let (home, discovery) = (app.nav.home, crate::ui::discovery::current());
    app.apply_ready(r.0, cx);
    app.forums_after_resync();
    crate::ui::quests_page::after_resync();
    if guild.is_none() || app.guilds.iter().any(|g| Some(g.id) == guild) {
        app.select_guild(guild, cx);
    }
    if let Some(c) = channel
        && app.channels.contains_key(&c)
    {
        app.select_channel(c, cx);
    }
    if guild.is_none() && channel.is_none() {
        app.nav.home = home;
    }
    if let Some(tab) = discovery {
        crate::ui::discovery::open(tab);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Id;
    use crate::{backend::Backend, mock::MockBackend};

    #[gpui::test]
    fn resync_rebuilds_and_keeps_selection(cx: &mut gpui::TestAppContext) {
        let backend = std::sync::Arc::new(MockBackend::synchronous());
        let ready = || futures::executor::block_on(backend.login(crate::backend::Credentials::Token("x".into()))).unwrap();
        let first = ready();
        cx.update(gpui_component::init);
        let window = cx.add_window(|w, cx| App::new(backend.clone(), w, cx));
        window
            .update(cx, |app, _, cx| {
                app.apply_ready(first, cx);
                let g = app.guilds[0].id;
                app.select_guild(Some(g), cx);
                let ch = app.guild_channels[&g]
                    .iter()
                    .copied()
                    .find(|c| app.channels[c].kind == crate::model::ChannelKind::Text)
                    .unwrap();
                app.select_channel(ch, cx);
                app.guilds.clear();
                on_resync(app, Resync(ready()), cx);
                assert!(!app.guilds.is_empty());
                assert_eq!(app.selected_guild, Some(g));
                assert_eq!(app.selected_channel, Some(ch));
            })
            .unwrap();
    }

    #[gpui::test]
    fn resync_keeps_the_open_home_page(cx: &mut gpui::TestAppContext) {
        use crate::ui::{discovery, home::data::HomeView};
        let backend = std::sync::Arc::new(MockBackend::synchronous());
        let ready = || futures::executor::block_on(backend.login(crate::backend::Credentials::Token("x".into()))).unwrap();
        let first = ready();
        cx.update(gpui_component::init);
        let window = cx.add_window(|w, cx| App::new(backend.clone(), w, cx));
        window
            .update(cx, |app, _, cx| {
                app.apply_ready(first, cx);
                app.select_guild(None, cx);
                app.chat.create_thread = None;
                app.selected_channel = None;
                app.nav.home = HomeView::Quests;
                on_resync(app, Resync(ready()), cx);
                assert_eq!(app.nav.home, HomeView::Quests);
                assert_eq!(app.selected_guild, None);
                discovery::open(discovery::Tab::Apps);
                on_resync(app, Resync(ready()), cx);
                assert_eq!(discovery::current(), Some(discovery::Tab::Apps));
                discovery::close();
            })
            .unwrap();
    }

    #[gpui::test]
    fn forum_loads_again_after_resync(cx: &mut gpui::TestAppContext) {
        let backend = std::sync::Arc::new(MockBackend::synchronous());
        let ready = || futures::executor::block_on(backend.login(crate::backend::Credentials::Token("x".into()))).unwrap();
        let first = ready();
        cx.update(gpui_component::init);
        let window = cx.add_window(|w, cx| App::new(backend.clone(), w, cx));
        window
            .update(cx, |app, _, cx| {
                app.apply_ready(first, cx);
                let forum = Id(4_242_424);
                let v = app.parity.forums.entry(forum).or_default();
                v.loading = true;
                v.archived_loading = true;
                v.error = Some("Not logged in.".into());
                on_resync(app, Resync(ready()), cx);
                let v = &app.parity.forums[&forum];
                assert!(!v.loading && !v.loaded && !v.archived_loading && v.error.is_none());
                assert_eq!(v.generation, 1);
            })
            .unwrap();
    }

    #[gpui::test]
    fn voice_users_survive_ready_after_supplemental(cx: &mut gpui::TestAppContext) {
        use crate::backend::AppEvent;
        let backend = std::sync::Arc::new(MockBackend::synchronous());
        let ready = || futures::executor::block_on(backend.login(crate::backend::Credentials::Token("x".into()))).unwrap();
        let first = ready();
        cx.update(gpui_component::init);
        let window = cx.add_window(|w, cx| App::new(backend.clone(), w, cx));
        window
            .update(cx, |app, _, cx| {
                app.apply_ready(first, cx);
                let vc = app.channels.values().find(|c| c.kind == crate::model::ChannelKind::Voice && c.guild.is_some()).map(|c| c.id).unwrap();
                let user = crate::model::Id(4242);
                app.handle_event(AppEvent::VoiceStateUpdate { guild: None, channel: Some(vc), user, own: false }, cx);
                let flags = crate::model::VoiceFlags { self_mute: true, self_deaf: true, ..Default::default() };
                app.handle_event(AppEvent::VoiceFlags { user, flags }, cx);
                let mut live = ready();
                for c in live.channels.iter_mut().filter(|c| c.guild.is_some()) {
                    c.voice_users.clear();
                }
                on_resync(app, Resync(live), cx);
                assert!(app.channels[&vc].voice_users.contains(&user), "voice row lost by the ReadyData after READY_SUPPLEMENTAL");
                let f = crate::ui::voice_panel::flags(user);
                assert!(f.self_mute && f.self_deaf);
                app.handle_event(AppEvent::VoiceStateUpdate { guild: app.channels[&vc].guild, channel: None, user, own: false }, cx);
                assert!(!app.channels[&vc].voice_users.contains(&user));
            })
            .unwrap();
    }

    fn voice_app(cx: &mut gpui::TestAppContext) -> gpui::WindowHandle<App> {
        let backend = std::sync::Arc::new(MockBackend::synchronous());
        let first = futures::executor::block_on(backend.login(crate::backend::Credentials::Token("x".into()))).unwrap();
        cx.update(gpui_component::init);
        let window = cx.add_window(|w, cx| App::new(backend.clone(), w, cx));
        window.update(cx, |app, _, cx| app.apply_ready(first, cx)).unwrap();
        window
    }

    fn guild_voice(app: &App) -> (crate::model::Id, crate::model::Id) {
        let c = app.channels.values().find(|c| c.kind == crate::model::ChannelKind::Voice && c.guild.is_some()).unwrap();
        (c.id, c.guild.unwrap())
    }

    #[gpui::test]
    fn dm_call_lists_ourselves_next_to_the_peer(cx: &mut gpui::TestAppContext) {
        use crate::backend::AppEvent;
        let window = voice_app(cx);
        window
            .update(cx, |app, _, cx| {
                let dm = app.channels.values().find(|c| c.guild.is_none() && !c.voice_users.is_empty()).unwrap();
                let (dm, peer) = (dm.id, dm.voice_users[0]);
                let me = app.me.id;
                app.handle_event(AppEvent::VoiceStateUpdate { guild: None, channel: Some(dm), user: peer, own: false }, cx);
                app.handle_event(AppEvent::VoiceStateUpdate { guild: None, channel: Some(dm), user: me, own: true }, cx);
                assert_eq!(app.vc.voice_channel, Some(dm));
                assert_eq!(crate::ui::call_view::members(app, &app.channels[&dm]), [peer, me]);
                assert_eq!(app.channels[&dm].voice_users, [peer], "the DM recipient was overwritten");
                app.handle_event(AppEvent::VoiceStateUpdate { guild: None, channel: None, user: me, own: true }, cx);
                assert_eq!(crate::ui::call_view::members(app, &app.channels[&dm]), [peer]);
            })
            .unwrap();
    }

    #[gpui::test]
    fn leaving_voice_in_another_guild_or_a_dm_keeps_the_member(cx: &mut gpui::TestAppContext) {
        use crate::backend::AppEvent;
        use crate::model::Id;
        let window = voice_app(cx);
        window
            .update(cx, |app, _, cx| {
                let (vc, g) = guild_voice(app);
                let user = Id(5151);
                app.handle_event(AppEvent::VoiceStateUpdate { guild: Some(g), channel: Some(vc), user, own: false }, cx);
                app.handle_event(AppEvent::VoiceStateUpdate { guild: Some(Id(999_001)), channel: None, user, own: false }, cx);
                assert!(app.channels[&vc].voice_users.contains(&user), "a null voice state from another guild removed the member");
                app.handle_event(AppEvent::VoiceStateUpdate { guild: None, channel: None, user, own: false }, cx);
                assert!(app.channels[&vc].voice_users.contains(&user), "a DM call leave removed the guild member");
                let me = app.me.id;
                app.handle_event(AppEvent::VoiceStateUpdate { guild: Some(g), channel: Some(vc), user: me, own: true }, cx);
                app.handle_event(AppEvent::VoiceStateUpdate { guild: Some(Id(999_001)), channel: Some(Id(999_002)), user: me, own: false }, cx);
                app.handle_event(AppEvent::VoiceStateUpdate { guild: Some(Id(999_001)), channel: None, user: me, own: true }, cx);
                assert!(app.channels[&vc].voice_users.contains(&me), "our other session in another guild hid us");
                assert_eq!(app.vc.voice_channel, Some(vc), "a stale leave from another guild ended our call");
                app.handle_event(AppEvent::VoiceStateUpdate { guild: Some(g), channel: None, user, own: false }, cx);
                assert!(!app.channels[&vc].voice_users.contains(&user));
                app.handle_event(AppEvent::VoiceStateUpdate { guild: Some(g), channel: None, user: me, own: true }, cx);
                assert_eq!(app.vc.voice_channel, None);
            })
            .unwrap();
    }

    #[gpui::test]
    fn another_client_taking_voice_in_our_guild_ends_our_call(cx: &mut gpui::TestAppContext) {
        use crate::backend::AppEvent;
        let window = voice_app(cx);
        window
            .update(cx, |app, _, cx| {
                let (vc, g) = guild_voice(app);
                let me = app.me.id;
                app.handle_event(AppEvent::VoiceStateUpdate { guild: Some(g), channel: Some(vc), user: me, own: true }, cx);
                assert_eq!(app.vc.voice_channel, Some(vc));
                app.handle_event(AppEvent::VoiceStateUpdate { guild: Some(g), channel: None, user: me, own: false }, cx);
                assert_eq!(app.vc.voice_channel, Some(vc), "a leave of another client ended our call");
                app.handle_event(AppEvent::VoiceStateUpdate { guild: Some(g), channel: Some(vc), user: me, own: false }, cx);
                assert_eq!(app.vc.voice_channel, None, "another client took our voice and we stayed in the call");
            })
            .unwrap();
    }

    #[gpui::test]
    fn members_heard_on_the_voice_gateway_join_the_list(cx: &mut gpui::TestAppContext) {
        use crate::backend::AppEvent;
        use crate::model::Id;
        use crate::voice::VoiceUiEvent;
        let window = voice_app(cx);
        window
            .update(cx, |app, _, cx| {
                let (vc, g) = guild_voice(app);
                let (a, b, c) = (Id(6161), Id(6262), Id(6363));
                for u in [a, b, c] {
                    crate::voice::roster::forget(u);
                }
                let me = app.me.id;
                app.handle_event(AppEvent::VoiceStateUpdate { guild: Some(g), channel: Some(vc), user: me, own: true }, cx);
                app.handle_event(AppEvent::VoiceStateUpdate { guild: Some(g), channel: Some(vc), user: a, own: false }, cx);
                app.handle_event(AppEvent::Voice(VoiceUiEvent::Clients { users: vec![a, b, me], connected: true }), cx);
                app.handle_event(AppEvent::Voice(VoiceUiEvent::SpeakingFlags { user: c, flags: 1 }), cx);
                let users = app.channels[&vc].voice_users.clone();
                for u in [a, b, c, me] {
                    assert_eq!(users.iter().filter(|x| **x == u).count(), 1, "{u:?} missing or doubled in {users:?}");
                }
                let channels: Vec<_> = app.guild_channels[&g].iter().map(|id| {
                    let mut ch = app.channels[id].clone();
                    ch.voice_users.retain(|u| *u == a || *u == me);
                    ch
                }).collect();
                app.handle_event(AppEvent::GuildChannels { guild: g, channels }, cx);
                assert!(app.channels[&vc].voice_users.contains(&b), "a channel rebuild dropped a member only known from the voice gateway");
                app.handle_event(AppEvent::Voice(VoiceUiEvent::Clients { users: vec![b], connected: false }), cx);
                assert!(!app.channels[&vc].voice_users.contains(&b));
                app.handle_event(AppEvent::VoiceStateUpdate { guild: Some(g), channel: Some(vc), user: c, own: false }, cx);
                app.handle_event(AppEvent::Voice(VoiceUiEvent::Clients { users: vec![a, c], connected: false }), cx);
                assert!(app.channels[&vc].voice_users.contains(&a) && app.channels[&vc].voice_users.contains(&c), "the voice gateway overrode a voice state");
                app.handle_event(AppEvent::Voice(VoiceUiEvent::Clients { users: vec![b], connected: true }), cx);
                app.handle_event(AppEvent::VoiceStateUpdate { guild: Some(g), channel: None, user: me, own: true }, cx);
                assert!(!app.channels[&vc].voice_users.contains(&b), "leaving kept a member only known from the voice gateway");
            })
            .unwrap();
    }

    #[gpui::test]
    fn ready_supplemental_replaces_stale_voice_rows(cx: &mut gpui::TestAppContext) {
        use crate::backend::AppEvent;
        use crate::model::Id;
        let window = voice_app(cx);
        window
            .update(cx, |app, _, cx| {
                let (vc, g) = guild_voice(app);
                let (gone, here) = (Id(7171), Id(7272));
                app.handle_event(AppEvent::VoiceStateUpdate { guild: Some(g), channel: Some(vc), user: gone, own: false }, cx);
                app.handle_event(AppEvent::GuildVoiceReset(g), cx);
                app.handle_event(AppEvent::VoiceStateUpdate { guild: Some(g), channel: Some(vc), user: here, own: false }, cx);
                assert!(!app.channels[&vc].voice_users.contains(&gone));
                assert!(app.channels[&vc].voice_users.contains(&here));
            })
            .unwrap();
    }
}
