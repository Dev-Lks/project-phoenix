use std::rc::Rc;

use gpui::Context;
use phoenix_api::rest::guild_manage::{AdminCall, NewChannelKind};
use serde_json::{Value, json};

use super::{ActionReply, ActionRequest, open_modal};
use crate::{
    app::PhoenixApp,
    model::{Channel, ChannelKind, Id},
    ui::modals::{Form, Modal, channel_settings, create_channel, privacy},
};

pub use phoenix_modals_ui::host::sf;
pub use phoenix_mock::admin_mock::{mock_reply};

pub fn new_kind(k: ChannelKind) -> NewChannelKind {
    match k {
        ChannelKind::Text => NewChannelKind::Text,
        ChannelKind::Voice => NewChannelKind::Voice,
        ChannelKind::Announcement => NewChannelKind::Announcement,
        ChannelKind::Forum => NewChannelKind::Forum,
        ChannelKind::Stage => NewChannelKind::Stage,
        ChannelKind::Category => NewChannelKind::Category,
    }
}

pub use phoenix_modals_ui::channel_settings::channel_name;

fn id_of(v: &Value) -> Option<Id> {
    v.get("id")?.as_str()?.parse().ok().map(Id)
}

impl PhoenixApp {
    pub fn admin(&mut self, call: AdminCall, cx: &mut Context<Self>, done: impl FnOnce(&mut Self, Result<Value, String>, &mut Context<Self>) + 'static) {
        self.action(ActionRequest::Admin(call), cx, move |a, r, cx| {
            done(
                a,
                match r {
                    Ok(ActionReply::Json(v)) => Ok(v),
                    Ok(_) => Ok(Value::Null),
                    Err(e) => Err(e.0),
                },
                cx,
            )
        });
    }

    pub fn admin_toast(&mut self, call: AdminCall, ok: Option<gpui::SharedString>, cx: &mut Context<Self>) {
        self.admin(call, cx, move |a, r, cx| match r {
            Ok(_) => {
                if let Some(ok) = ok {
                    a.parity_toast(ok, cx)
                }
            }
            Err(e) => a.parity_toast(e, cx),
        });
    }

    fn put_channel_local(&mut self, ch: Channel) {
        let Some(g) = ch.guild else { return };
        let list = self.guild_channels.entry(g).or_default();
        if !list.contains(&ch.id) {
            list.push(ch.id);
        }
        self.channels.insert(ch.id, ch);
        self.rebuild_sidebar();
    }

    fn drop_channel_local(&mut self, channel: Id) {
        if let Some(ch) = self.channels.remove(&channel)
            && let Some(list) = ch.guild.and_then(|g| self.guild_channels.get_mut(&g))
        {
            list.retain(|c| *c != channel);
        }
        for c in self.channels.values_mut() {
            if c.parent == Some(channel) {
                c.parent = None;
            }
        }
        if self.sel.channel == Some(channel) {
            self.chat.create_thread = None;
            self.sel.channel = None;
        }
        self.rebuild_sidebar();
    }

    pub fn open_create_channel(&mut self, guild: Id, parent: Option<Id>, kind: ChannelKind, cx: &mut Context<Self>) {
        open_modal(Modal::CreateChannel(create_channel::State::new(guild, parent, kind)), None);
        cx.notify();
    }

    #[allow(clippy::too_many_arguments)]
    pub fn create_channel(&mut self, guild: Id, parent: Option<Id>, kind: ChannelKind, name: String, private: bool, members: Vec<(Id, u8)>, cx: &mut Context<Self>) {
        let name = channel_name(kind, &name);
        if name.is_empty() {
            return;
        }
        let me = self.me.id;
        let call = AdminCall::CreateChannel { guild: sf(guild), name: name.clone(), kind: new_kind(kind), parent: parent.map(sf), private, me: sf(me), members: members.into_iter().map(|(i, t)| (sf(i), t)).collect() };
        self.admin(call, cx, move |a, r, cx| match r {
            Ok(v) => {
                if let Some(id) = id_of(&v) {
                    let position = a.guild_channels.get(&guild).map_or(0, |l| l.len() as i32);
                    let parent = if kind == ChannelKind::Category { None } else { parent };
                    a.put_channel_local(Channel {
                        id,
                        guild: Some(guild),
                        parent,
                        name: name.into(),
                        topic: None,
                        kind,
                        position,
                        unread: false,
                        muted: false,
                        mentions: 0,
                        voice_users: Vec::new(),
                    });
                    if kind != ChannelKind::Category && kind != ChannelKind::Voice && kind != ChannelKind::Stage {
                        a.chat.create_thread = None;
                        a.sel.channel = Some(id);
                    }
                }
                cx.notify();
            }
            Err(e) => a.parity_toast(e, cx),
        });
    }

    pub fn confirm_delete_channel(&mut self, channel: Id, cx: &mut Context<Self>) {
        let Some(ch) = self.channels.get(&channel) else { return };
        let cat = ch.kind == ChannelKind::Category;
        let name = ch.name.to_string();
        open_modal(
            Modal::Form(Form {
                title: crate::t!(if cat { "admin.delete_category_title" } else { "admin.delete_channel_title" }),
                subtitle: Some(crate::t!(if cat { "admin.delete_category_body" } else { "admin.delete_channel_body" }, name = name)),
                fields: Vec::new(),
                choices: Vec::new(),
                choice: None,
                check: None,
                submit: crate::t!(if cat { "menu.delete_category" } else { "menu.delete_channel" }),
                danger: true,
                preview: None,
                width: 400.,
                on_submit: Rc::new(move |a, _, _, cx| a.delete_channel(channel, cx)),
            }),
            None,
        );
        cx.notify();
    }

    pub fn delete_channel(&mut self, channel: Id, cx: &mut Context<Self>) {
        self.admin(AdminCall::DeleteChannel { channel: sf(channel) }, cx, move |a, r, cx| match r {
            Ok(_) => {
                if crate::actions::with_modal(|m| matches!(m, Some(Modal::ChannelSettings(s)) if s.channel == channel)) {
                    crate::actions::close_modal();
                }
                a.drop_channel_local(channel);
                cx.notify();
            }
            Err(e) => a.parity_toast(e, cx),
        });
    }

    pub fn open_channel_settings(&mut self, channel: Id, cx: &mut Context<Self>) {
        let Some(ch) = self.channels.get(&channel) else { return };
        open_modal(Modal::ChannelSettings(Box::new(channel_settings::State::new(ch))), None);
        self.admin(AdminCall::Channel { channel: sf(channel) }, cx, move |_, r, cx| {
            if let Ok(v) = r {
                crate::actions::with_modal(|m| {
                    if let Some(Modal::ChannelSettings(s)) = m
                        && s.channel == channel
                    {
                        s.load_channel(&v);
                    }
                });
            }
            cx.notify();
        });
        cx.notify();
    }

    pub fn apply_channel_overview(&mut self, channel: Id, name: &str, topic: &str) {
        if let Some(c) = self.channels.get_mut(&channel) {
            c.name = name.to_owned().into();
            c.topic = (!topic.is_empty()).then(|| topic.to_owned().into());
        }
        self.rebuild_sidebar();
    }

    pub fn open_privacy_settings(&mut self, guild: Id, cx: &mut Context<Self>) {
        open_modal(Modal::Privacy(privacy::Privacy::new(guild)), None);
        self.admin(AdminCall::UserSettings, cx, move |a, r, cx| {
            match r {
                Ok(v) => crate::actions::with_modal(|m| {
                    if let Some(Modal::Privacy(p)) = m {
                        p.load(&v);
                    }
                }),
                Err(e) => a.parity_toast(e, cx),
            }
            cx.notify();
        });
        cx.notify();
    }

    pub fn set_guild_privacy(&mut self, guild: Id, key: &'static str, restricted: bool, current: Value, cx: &mut Context<Self>) {
        let list = phoenix_api::rest::guild_manage::toggle_list(&current, sf(guild), restricted);
        self.admin_toast(AdminCall::PatchUserSettings { patch: json!({ key: list }) }, None, cx);
    }

    pub fn security_state(&self, guild: Id) -> privacy::Security {
        let feature = self.backend.guild_features(guild).iter().any(|f| f == "INVITES_DISABLED");
        let now = chrono::Utc::now();
        let inc = self.backend.guild_incidents(guild);
        let invites = feature || inc.as_ref().is_some_and(|i| incident_active(i.invites_disabled_until.as_deref(), now));
        let dms = inc.as_ref().is_some_and(|i| incident_active(i.dms_disabled_until.as_deref(), now));
        privacy::Security::with_state(guild, invites, dms, inc.and_then(|i| i.lockdown_duration_hours), false)
    }

    pub fn under_lockdown(&self, guild: Id) -> bool {
        self.backend.guild_incidents(guild).is_some_and(|i| lockdown(&i, chrono::Utc::now()))
    }

    pub fn open_security_actions(&mut self, guild: Id, cx: &mut Context<Self>) {
        open_modal(Modal::Security(self.security_state(guild)), None);
        cx.notify();
    }
}

pub fn incident_active(until: Option<&str>, now: chrono::DateTime<chrono::Utc>) -> bool {
    until.and_then(|u| chrono::DateTime::parse_from_rfc3339(u).ok()).is_some_and(|t| t > now)
}

pub fn lockdown(i: &phoenix_api::models::IncidentsData, now: chrono::DateTime<chrono::Utc>) -> bool {
    incident_active(i.dms_disabled_until.as_deref(), now) || incident_active(i.invites_disabled_until.as_deref(), now)
}

pub const INCIDENT_PERMS: u64 = super::ADMINISTRATOR | super::MANAGE_GUILD | (1 << 2) | (1 << 1) | super::MODERATE_MEMBERS;

#[cfg(test)]
mod tests {
    use super::*;
    use phoenix_api::models::Snowflake;

    #[test]
    fn lockdown_follows_the_future_pause_dates() {
        let now = chrono::DateTime::parse_from_rfc3339("2026-11-26T12:00:00+00:00").unwrap().with_timezone(&chrono::Utc);
        let mut i = phoenix_api::models::IncidentsData { invites_disabled_until: Some("2026-01-23T19:31:24.511000+00:00".into()), ..Default::default() };
        assert!(!lockdown(&i, now));
        i.dms_disabled_until = Some("2026-11-26T14:00:00.000000+00:00".into());
        assert!(lockdown(&i, now));
        assert!(!incident_active(Some("garbage"), now) && !incident_active(None, now));
    }

    #[test]
    fn names() {
        assert_eq!(channel_name(ChannelKind::Text, "  Hello  World -x "), "hello-world-x");
        assert_eq!(channel_name(ChannelKind::Voice, " Hello World "), "Hello World");
        assert_eq!(channel_name(ChannelKind::Forum, "A"), "a");
    }

    #[test]
    fn mock_lists() {
        assert!(mock_reply(&AdminCall::Bans { guild: Snowflake(1) }).as_array().is_some_and(|a| !a.is_empty()));
        let v = mock_reply(&AdminCall::CreateChannel { guild: Snowflake(1), name: "x".into(), kind: NewChannelKind::Text, parent: None, private: false, me: Snowflake(2), members: Vec::new() });
        assert!(id_of(&v).is_some());
    }
}
