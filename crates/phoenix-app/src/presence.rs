use std::{cell::Cell, collections::HashMap};

use gpui::{Entity, Pixels, Point, SharedString};
use gpui_component::input::InputState;

use crate::model::{Id, Presence};
pub use phoenix_backend::types::presence::{Activity, ActivityKind, Badge, BadgeCatalog, Connection, ListEntry, Profile};

pub use phoenix_backend::types::presence::{EMBEDDED_FLAG, XBOX_APPLICATION_ID};

pub fn status_label(p: Presence) -> SharedString {
    match p {
        Presence::Online => crate::t!("status.online"),
        Presence::Idle => crate::t!("status.idle"),
        Presence::Dnd => crate::t!("status.dnd"),
        Presence::Offline => crate::t!("status.invisible"),
    }
}

pub fn ranges_for(first_visible: usize) -> Vec<[u32; 2]> {
    let chunk = (first_visible / 100) as u32;
    let mut v = vec![[0, 99]];
    for c in [chunk, chunk + 1] {
        if c > 0 && !v.contains(&[c * 100, c * 100 + 99]) {
            v.push([c * 100, c * 100 + 99]);
        }
    }
    v
}

pub use phoenix_backend::snowflake_time;
pub use crate::discord_backend::presence_parse::{s, asset_url, parse_activity, parse_activities, summary, status_str, list_rows, catalog_badge_id, apply_badge_catalog, connection_url, parse_connections, profile_from_api, sku_of, look_skus};
pub use crate::discord_backend::presence_parse::{iso_to_unix};

pub fn format_date(ts: i64) -> SharedString {
    chrono::DateTime::from_timestamp(ts, 0).map(|d| crate::i18n::medium_date(d.with_timezone(&chrono::Local).date_naive())).unwrap_or_default().into()
}

pub struct Popout {
    pub user: Id,
    pub guild: Option<Id>,
    pub at: Point<Pixels>,
    pub anchor: Option<gpui::Bounds<Pixels>>,
    pub note: Entity<InputState>,
    pub _sub: gpui::Subscription,
}

pub struct TagPopout {
    pub guild_id: Id,
    pub tag: SharedString,
    pub badge: Option<SharedString>,
    pub at: Point<Pixels>,
    pub profile: Option<crate::commands::guide::GuildProfile>,
    pub loading: bool,
    pub private: bool,
    pub error: Option<SharedString>,
}

#[derive(Clone, Copy)]
pub(crate) enum ProfileRequestState {
    Loading,
    Failed(std::time::Instant),
}

#[derive(Default)]
pub struct People {
    pub lists: HashMap<Id, Vec<ListEntry>>,
    pub activities: HashMap<Id, Vec<Activity>>,
    pub profiles: HashMap<Id, Profile>,
    pub(crate) profile_requests: std::cell::RefCell<HashMap<Id, ProfileRequestState>>,
    pub popout: Option<Popout>,
    pub tag_popout: Option<TagPopout>,
    pub modal: Option<Id>,
    pub status_picker: bool,
    pub custom_input: Option<Entity<InputState>>,
    pub custom_sub: Option<gpui::Subscription>,
    pub custom_status: Option<SharedString>,
    pub requested: Cell<(Id, usize)>,
    pub thread_lists: HashMap<Id, Vec<ListEntry>>,
    pub thread_requested: std::cell::RefCell<std::collections::HashSet<Id>>,
    pub feed_requested: std::cell::RefCell<std::collections::HashSet<(Id, Id)>>,
}

impl People {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn on_presence(&mut self, user: Id, p: Presence) -> bool {
        let mut changed = false;
        for rows in self.lists.values_mut() {
            for r in rows.iter_mut() {
                if let ListEntry::Member(m, _) = r
                    && m.user == user
                    && m.presence != p
                {
                    m.presence = p;
                    changed = true;
                }
            }
        }
        changed
    }

    pub fn relocalize(&mut self) {
        for rows in self.lists.values_mut() {
            for r in rows.iter_mut() {
                if let ListEntry::Member(m, _) = r
                    && let Some(acts) = self.activities.get(&m.user)
                {
                    m.activity = summary(acts);
                }
            }
        }
    }

    pub fn on_activities(&mut self, user: Id, acts: Vec<Activity>) -> bool {
        let sum = summary(&acts);
        let mut changed = false;
        for rows in self.lists.values_mut() {
            for r in rows.iter_mut() {
                if let ListEntry::Member(m, _) = r
                    && m.user == user
                    && m.activity != sum
                {
                    m.activity = sum.clone();
                    changed = true;
                }
            }
        }
        if acts.is_empty() {
            changed |= self.activities.remove(&user).is_some();
        } else if self.activities.get(&user) != Some(&acts) {
            self.activities.insert(user, acts);
            changed = true;
        }
        changed
    }

    pub fn any_overlay(&self) -> bool {
        self.popout.is_some() || self.modal.is_some() || self.status_picker
    }

    pub fn close_overlays(&mut self) {
        crate::ui::profile_toolbar::reset();
        self.popout = None;
        self.tag_popout = None;
        self.modal = None;
        self.status_picker = false;
        self.custom_sub = None;
        self.custom_input = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use phoenix_api::gateway::MemberListItem;
    use serde_json::json;

    #[test]
    fn badge_catalog_gives_the_nitro_tier_title_and_info_label() {
        let mut badges = vec![
            Badge { id: "premium".into(), description: "Abonné depuis le 31 déc. 2025".into(), icon: "p.png".into(), link: None, tip: None },
            Badge { id: "hypesquad_house_1".into(), description: "HypeSquad Bravery".into(), icon: "h.png".into(), link: None, tip: None },
            Badge { id: "unknown_badge".into(), description: "x".into(), icon: "x.png".into(), link: None, tip: None },
        ];
        let catalog = json!({"badges": [
            {"badge_id": 1, "name": "Nitro", "info_label": "Abonné depuis 31/12/2025", "current_tier": "gold",
             "tiers": [{"key": "gold", "name": "Or"}], "complex_icon_static_url": "s.svg", "complex_icon_animated_url": "a.png"},
            {"badge_id": 5, "name": "HypeSquad Bravery", "complex_icon_static_url": "b.svg"}
        ]});
        apply_badge_catalog(&mut badges, &catalog, None);
        let nitro = badges[0].tip.as_ref().unwrap();
        assert_eq!(nitro.title.as_ref(), "Nitro Or");
        assert_eq!(nitro.eyebrow, None);
        assert_eq!(nitro.body.as_deref(), Some("Abonné depuis 31/12/2025"));
        assert_eq!(nitro.animated_icon.as_deref(), Some("a.png"));
        assert!(nitro.nitro);
        let house = badges[1].tip.as_ref().unwrap();
        assert_eq!(house.title.as_ref(), "HypeSquad Bravery");
        assert!(!house.nitro);
        assert!(badges[2].tip.is_none());
        assert_eq!(catalog_badge_id("premium_tenure_24_month_v2"), Some(1));
        assert_eq!(catalog_badge_id("guild_booster_lvl3"), Some(12));
        assert_eq!(catalog_badge_id("account_age"), Some(18));
    }

    #[test]
    fn account_age_badge_shows_its_tier_under_the_badge_name() {
        let mut badges = vec![Badge { id: "account_age".into(), description: "Discord".into(), icon: "a.png".into(), link: None, tip: None }];
        let catalog = json!({"badges": [
            {"badge_id": 18, "name": "Account Age", "owned": true, "current_tier": "y5",
             "tiers": [{"key": "y1", "name": "1 Year"}, {"key": "y5", "name": "5 Years"}],
             "tier_obtained_at": {"y5": "2025-03-01T12:00:00+00:00"}, "simple_icon_url": "t.png"}
        ]});
        apply_badge_catalog(&mut badges, &catalog, None);
        let tip = badges[0].tip.as_ref().unwrap();
        assert_eq!(tip.eyebrow.as_deref(), Some("Account Age"));
        assert_eq!(tip.title.as_ref(), "5 Years");
        assert!(tip.body.is_some());
        assert_eq!(tip.static_icon.as_deref(), Some("t.png"));
        assert!(!tip.nitro);
    }

    #[test]
    fn shop_this_look_reads_decoration_nameplate_effect_and_frame() {
        let p: phoenix_api::rest::profile::UserProfile = serde_json::from_value(json!({
            "user": {"id": "5", "username": "a", "avatar_decoration_data": {"asset": "x", "sku_id": "11"},
                "collectibles": {"nameplate": {"asset": "n/", "sku_id": "22"}}},
            "user_profile": {"bio": "", "collectibles": [{"sku_id": "33", "type": 1}, {"sku_id": "44", "type": 3}]}
        }))
        .unwrap();
        let prof = profile_from_api(&p, String::new());
        assert_eq!(prof.look_skus, vec![11, 22, 33, 44]);
        let p: phoenix_api::rest::profile::UserProfile = serde_json::from_value(json!({
            "user": {"id": "5", "username": "a", "avatar_decoration_data": {"asset": "x", "sku_id": "11"}},
            "guild_member": {"roles": [], "avatar_decoration_data": {"asset": "y", "sku_id": "12"}}
        }))
        .unwrap();
        assert_eq!(look_skus(&p, (None, None)), vec![12]);
    }

    #[test]
    fn custom_status_custom_emoji_become_tokens() {
        let a = parse_activities(&[json!({"type": 4, "name": "Custom Status", "emoji": {"name": "dance", "id": "42", "animated": true}})]);
        assert_eq!(a[0].emoji.as_deref(), Some("<a:dance:42>"));
        let a = parse_activities(&[json!({"type": 4, "name": "Custom Status", "state": "x", "emoji": {"name": "blob", "id": "7"}})]);
        assert_eq!(a[0].emoji.as_deref(), Some("<:blob:7>"));
    }

    #[test]
    fn activities() {
        let a = parse_activities(&[
            json!({"type": 4, "name": "Custom Status", "state": "coding", "emoji": {"name": "🦀"}}),
            json!({"type": 0, "name": "Factorio", "timestamps": {"start": 5}}),
            json!({"type": 2, "name": "Spotify", "details": "Song", "state": "Artist", "assets": {"large_image": "spotify:ab12"}}),
            json!({"type": 4, "name": "Custom Status"}),
        ]);
        assert_eq!(a.len(), 3);
        assert_eq!(a[0].headline().as_ref(), "🦀 coding");
        assert_eq!(a[1].headline().as_ref(), "Playing Factorio");
        assert_eq!(a[1].start, Some(5));
        assert!(a[2].is_spotify());
        assert_eq!(a[2].image.as_deref(), Some("https://i.scdn.co/image/ab12"));
        assert_eq!(summary(&a[1..]).as_deref(), Some("Playing Factorio"));
        assert_eq!(summary(&a).as_deref(), Some("🦀 coding"));
        assert_eq!(summary(&[]), None);
    }

    #[test]
    fn list_rows_and_ranges() {
        let items: Vec<Option<MemberListItem>> = serde_json::from_value::<Vec<MemberListItem>>(json!([
            {"group": {"id": "online", "count": 1}},
            {"member": {"user": {"id": "9", "username": "u"}, "roles": ["3"],
                        "presence": {"status": "dnd", "activities": [{"type": 0, "name": "Game"}]}}},
        ]))
        .unwrap()
        .into_iter()
        .map(Some)
        .chain([None])
        .collect();
        let (rows, acts) = list_rows(items.iter());
        assert_eq!(rows.len(), 3);
        assert!(matches!(&rows[0], ListEntry::Group { id, count: 1 } if id.as_ref() == "online"));
        match &rows[1] {
            ListEntry::Member(m, nick) => {
                assert!(nick.is_none());
                assert_eq!(m.user, Id(9));
                assert_eq!(m.presence, Presence::Dnd);
                assert_eq!(m.roles, vec![Id(3)]);
                assert_eq!(m.activity.as_deref(), Some("Playing Game"));
            }
            _ => panic!(),
        }
        assert!(matches!(rows[2], ListEntry::Loading));
        assert_eq!(acts[0].0, Id(9));

        assert_eq!(ranges_for(0), vec![[0, 99], [100, 199]]);
        assert_eq!(ranges_for(250), vec![[0, 99], [200, 299], [300, 399]]);
    }

    #[test]
    fn dates() {
        assert_eq!(snowflake_time(0), 1_420_070_400);
        assert_eq!(format_date(1_420_070_400).as_ref(), "Jan 1, 2015");
    }
}
