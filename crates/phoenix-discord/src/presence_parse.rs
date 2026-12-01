use phoenix_model::Id;
use phoenix_model::Member;
use phoenix_model::Presence;
use gpui::SharedString;
use phoenix_api::gateway::MemberListItem;
use phoenix_backend::snowflake_time;
use phoenix_backend::types::presence::Activity;
use phoenix_backend::types::presence::ActivityKind;
use phoenix_backend::types::presence::Badge;
use phoenix_backend::types::presence::BadgeCatalog;
use phoenix_backend::types::presence::Connection;
use phoenix_backend::types::presence::ListEntry;
use phoenix_backend::types::presence::Profile;
use serde_json::Value;


pub fn s(v: &Value, k: &str) -> Option<SharedString> {
    v.get(k).and_then(Value::as_str).filter(|x| !x.trim().is_empty()).map(|x| SharedString::from(x.to_owned()))
}

pub fn asset_url(a: &Value) -> Option<SharedString> {
    let key = a.get("assets")?.get("large_image")?.as_str()?;
    if let Some(id) = key.strip_prefix("spotify:") {
        return Some(format!("https://i.scdn.co/image/{id}").into());
    }
    if let Some(p) = key.strip_prefix("mp:") {
        return Some(format!("https://media.discordapp.net/{p}").into());
    }
    let app = a.get("application_id").and_then(|v| v.as_str().map(str::to_owned).or_else(|| v.as_u64().map(|n| n.to_string())))?;
    Some(format!("https://cdn.discordapp.com/app-assets/{app}/{key}.png").into())
}

pub fn parse_activity(a: &Value) -> Option<Activity> {
    if a.get("type").and_then(Value::as_u64) == Some(6) {
        return None;
    }
    let kind = match a.get("type").and_then(Value::as_u64).unwrap_or(0) {
        1 => ActivityKind::Streaming,
        2 => ActivityKind::Listening,
        3 => ActivityKind::Watching,
        4 => ActivityKind::Custom,
        5 => ActivityKind::Competing,
        _ => ActivityKind::Playing,
    };
    let emoji = a.get("emoji").and_then(|e| match e.get("id").and_then(|i| i.as_str().map(str::to_owned).or_else(|| i.as_u64().map(|n| n.to_string()))) {
        Some(id) => {
            let anim = if e.get("animated").and_then(Value::as_bool).unwrap_or(false) { "a" } else { "" };
            let name = e.get("name").and_then(Value::as_str).filter(|n| !n.is_empty()).unwrap_or("emoji");
            Some(format!("<{anim}:{name}:{id}>").into())
        }
        None => s(e, "name"),
    });
    let act = Activity {
        kind,
        name: s(a, "name").unwrap_or_default(),
        details: s(a, "details"),
        state: s(a, "state"),
        emoji,
        url: s(a, "url"),
        display_type: a.get("status_display_type").and_then(Value::as_u64).map(|n| n as u8),
        image: asset_url(a),
        start: a.get("timestamps").and_then(|t| t.get("start")).and_then(Value::as_i64),
        application_id: a.get("application_id").and_then(|v| v.as_str().map(str::to_owned).or_else(|| v.as_u64().map(|n| n.to_string()))).map(Into::into),
        party: a.get("party").and_then(|p| s(p, "id")),
        platform: s(a, "platform"),
        flags: a.get("flags").and_then(Value::as_u64).unwrap_or(0),
    };
    let empty = match kind {
        ActivityKind::Custom => act.state.is_none() && act.emoji.is_none(),
        _ => act.name.is_empty(),
    };
    (!empty).then_some(act)
}

pub fn parse_activities(list: &[Value]) -> Vec<Activity> {
    list.iter().filter_map(parse_activity).collect()
}

pub fn summary(acts: &[Activity]) -> Option<SharedString> {
    acts.iter()
        .find(|a| a.kind == ActivityKind::Custom)
        .or_else(|| acts.first())
        .map(Activity::headline)
        .filter(|t| !t.trim().is_empty())
}

pub fn status_str(p: Presence) -> &'static str {
    match p {
        Presence::Online => "online",
        Presence::Idle => "idle",
        Presence::Dnd => "dnd",
        Presence::Offline => "invisible",
    }
}

pub fn list_rows<'a>(items: impl Iterator<Item = &'a Option<MemberListItem>>) -> (Vec<ListEntry>, Vec<(Id, Vec<Activity>)>) {
    let (mut rows, mut acts) = (Vec::new(), Vec::new());
    for it in items {
        match it {
            None => rows.push(ListEntry::Loading),
            Some(MemberListItem::Group { id, count }) => {
                rows.push(ListEntry::Group { id: id.clone().into(), count: *count })
            }
            Some(MemberListItem::Member(m)) => {
                let Some(u) = &m.member.user else {
                    rows.push(ListEntry::Loading);
                    continue;
                };
                let p = m.presence.as_ref();
                let a = p.and_then(|p| p.get("activities")).and_then(Value::as_array).map(|a| parse_activities(a)).unwrap_or_default();
                let status = p.and_then(|p| p.get("status")).and_then(Value::as_str).unwrap_or("offline");
                let uid = Id(u.id.0);
                rows.push(ListEntry::Member(Member {
                    user: uid,
                    roles: m.member.roles.iter().map(|r| Id(r.0)).collect(),
                    presence: crate::convert::presence(status),
                    activity: summary(&a),
                    nick: None,
                    avatar: None,
                    decoration: None,
                    nameplate: crate::convert::member_nameplate(&m.member),
                    joined_at: m.member.joined_at.as_deref().and_then(iso_to_unix),
                    rejoined: m.member.flags & 1 != 0,
                    premium_since: m.member.premium_since.as_deref().and_then(iso_to_unix),
                }, m.member.nick.clone().filter(|n| !n.is_empty()).map(Into::into)));
                acts.push((uid, a));
            }
        }
    }
    (rows, acts)
}

pub fn catalog_badge_id(legacy: &str) -> Option<u64> {
    const LEGACY: &[(&str, u64)] = &[
        ("staff", 22),
        ("staff_hidden", 22),
        ("staff_personal", 22),
        ("premium", 1),
        ("partner", 2),
        ("certified_moderator", 3),
        ("hypesquad", 4),
        ("hypesquad_house_1", 5),
        ("hypesquad_house_2", 6),
        ("hypesquad_house_3", 7),
        ("bug_hunter_level_1", 8),
        ("bug_hunter_level_2", 9),
        ("verified_developer", 10),
        ("early_supporter", 11),
        ("legacy_username", 13),
        ("quest_completed", 14),
        ("april_fools_2026", 15),
        ("orb_profile_badge", 16),
    ];
    const ENUM: &[&str] = &[
        "PREMIUM_TENURE",
        "PARTNER",
        "CERTIFIED_MODERATOR",
        "HYPESQUAD",
        "HYPESQUAD_HOUSE_1",
        "HYPESQUAD_HOUSE_2",
        "HYPESQUAD_HOUSE_3",
        "BUG_HUNTER_LEVEL_1",
        "BUG_HUNTER_LEVEL_2",
        "VERIFIED_DEVELOPER",
        "EARLY_SUPPORTER",
        "GUILD_BOOSTER",
        "LEGACY_USERNAME",
        "QUEST_COMPLETED",
        "APRIL_FOOLS_2026",
        "ORB_PROFILE",
        "GIFTING",
        "ACCOUNT_AGE",
        "STREAMING",
        "GAME_TIME",
        "GAME_VARIETY",
        "STAFF",
        "ORB_VOID",
    ];
    if let Some((_, n)) = LEGACY.iter().find(|(k, _)| *k == legacy) {
        return Some(*n);
    }
    if legacy.starts_with("premium_tenure_") && legacy.ends_with("_month_v2") {
        return Some(1);
    }
    if legacy.starts_with("guild_booster_lvl") {
        return Some(12);
    }
    let up = legacy.to_ascii_uppercase();
    ENUM.iter().position(|e| *e == up).map(|i| i as u64 + 1)
}

pub fn apply_badge_catalog(badges: &mut [Badge], catalog: &Value, legacy_username: Option<&str>) {
    let Some(list) = catalog.get("badges").and_then(Value::as_array) else { return };
    let text = |v: &Value, k: &str| v.get(k).and_then(Value::as_str).filter(|s| !s.is_empty()).map(|s| SharedString::from(s.to_owned()));
    for b in badges.iter_mut() {
        let Some(want) = catalog_badge_id(&b.id) else { continue };
        let Some(v) = list.iter().find(|v| v.get("badge_id").and_then(Value::as_u64) == Some(want)) else { continue };
        let tier = v.get("current_tier").and_then(Value::as_str).and_then(|k| {
            v.get("tiers")?.as_array()?.iter().find(|t| t.get("key").and_then(Value::as_str) == Some(k))
        });
        let tier_name = tier.and_then(|t| text(t, "name"));
        let nitro = want == 1;
        let name = if nitro { phoenix_i18n::t!("badge.nitro") } else { text(v, "name").unwrap_or_else(|| b.description.clone()) };
        let (eyebrow, title) = match (nitro, tier_name) {
            (true, Some(t)) => (None, SharedString::from(format!("{name} {t}"))),
            (true, None) => (None, name),
            (false, Some(t)) => (Some(name), t),
            (false, None) => (None, name),
        };
        let obtained = v
            .get("current_tier")
            .and_then(Value::as_str)
            .and_then(|k| v.get("tier_obtained_at")?.get(k)?.as_str())
            .or_else(|| v.get("obtained_at").and_then(Value::as_str))
            .and_then(|t| chrono::DateTime::parse_from_rfc3339(t).ok());
        let body = if want == 13 {
            legacy_username.filter(|s| !s.is_empty()).map(|s| SharedString::from(s.to_owned()))
        } else {
            text(v, "info_label").or_else(|| obtained.map(|d| phoenix_i18n::t!("badge.unlocked_on", date = phoenix_i18n::short_date(d.with_timezone(&chrono::Local)))))
        };
        b.tip = Some(BadgeCatalog {
            eyebrow: if want == 13 { None } else { eyebrow },
            title,
            body,
            static_icon: text(v, "complex_icon_static_url").or_else(|| text(v, "simple_icon_url")),
            animated_icon: text(v, "complex_icon_animated_url"),
            nitro,
        });
    }
}

pub fn connection_url(kind: &str, id: &str, name: &str) -> Option<String> {
    Some(match kind {
        "steam" => format!("https://steamcommunity.com/profiles/{id}"),
        "twitch" => format!("https://www.twitch.tv/{name}"),
        "youtube" => format!("https://www.youtube.com/channel/{id}"),
        "github" => format!("https://github.com/{name}"),
        "reddit" => format!("https://www.reddit.com/u/{name}"),
        "spotify" => format!("https://open.spotify.com/user/{id}"),
        "twitter" => format!("https://x.com/{name}"),
        "tiktok" => format!("https://www.tiktok.com/@{name}"),
        "instagram" => format!("https://www.instagram.com/{name}"),
        "bluesky" => format!("https://bsky.app/profile/{id}"),
        "ebay" => format!("https://www.ebay.com/usr/{name}"),
        _ => return None,
    })
}

pub fn parse_connections(v: Option<&Value>) -> Vec<Connection> {
    let Some(list) = v.and_then(Value::as_array) else { return Vec::new() };
    list.iter()
        .filter_map(|c| {
            let kind = c.get("type")?.as_str()?;
            let name = c.get("name").and_then(Value::as_str).unwrap_or_default();
            let id = c.get("id").and_then(Value::as_str).unwrap_or_default();
            let since = c.get("metadata").and_then(|m| m.get("created_at")).and_then(Value::as_str).and_then(iso_to_unix);
            Some(Connection { kind: kind.to_owned().into(), name: name.to_owned().into(), url: connection_url(kind, id, name).map(Into::into), since })
        })
        .collect()
}

pub fn profile_from_api(p: &phoenix_api::rest::profile::UserProfile, note: String) -> Profile {
    let u = &p.user;
    if std::env::var_os("PHX_DEBUG_PROFILE").is_some() {
        eprintln!(
            "profile {}: badges={} widgets={} extra_keys={:?}",
            u.id,
            Value::Array(p.badges.clone()),
            Value::Array(p.widgets.clone()),
            p.extra.keys().collect::<Vec<_>>()
        );
    }
    let ext = |h: &str| if h.starts_with("a_") { "gif" } else { "png" };
    let guild_banner = p.guild_member_profile.as_ref().and_then(|g| Some((g.guild_id?, g.banner.clone()?))).map(|(g, h)| {
        SharedString::from(format!("https://cdn.discordapp.com/guilds/{}/users/{}/banners/{h}.{}?size=600", g.0, u.id, ext(&h)))
    });
    let banner = guild_banner.or_else(|| {
        p.user_profile
            .as_ref()
            .and_then(|g| g.banner.clone())
            .or_else(|| u.banner.clone())
            .map(|h| SharedString::from(format!("https://cdn.discordapp.com/banners/{}/{h}.{}?size=600", u.id, ext(&h))))
    });
    let decoration = u
        .avatar_decoration_data
        .as_ref()
        .and_then(phoenix_model::deco::url);
    let accent = p
        .user_profile
        .as_ref()
        .and_then(|x| x.theme_colors.as_ref().and_then(|t| t.first().copied()).or(x.accent_color))
        .or(u.accent_color);
    let gm = p.guild_member.as_ref();
    let fx = [p.guild_member_profile.as_ref(), p.user_profile.as_ref()]
        .into_iter()
        .flatten()
        .map(|m| phoenix_backend::types::collectibles::applied_skus(&m.collectibles))
        .find(|f| f.0.is_some() || f.1.is_some())
        .unwrap_or_default();
    Profile {
        user: Id(u.id.0),
        banner,
        accent,
        decoration,
        pronouns: p.pronouns().to_owned().into(),
        bio: p.bio().to_owned().into(),
        roles: gm.map(|m| m.roles.iter().map(|r| Id(r.0)).collect()).unwrap_or_default(),
        nick: gm.and_then(|m| m.nick.clone()).map(Into::into),
        created: snowflake_time(u.id.0),
        premium_since: p.premium_since.as_deref().and_then(iso_to_unix),
        joined: gm.and_then(|m| m.joined_at.as_deref()).and_then(iso_to_unix),
        note: note.into(),
        mutual_guilds: p.mutual_guilds.len(),
        mutual_friends_count: p.mutual_friends_count.unwrap_or(0).max(p.mutual_friends.len() as u32) as usize,
        mutual_friends: p.mutual_friends.iter().map(crate::convert::user).collect(),
        mutual_guild_ids: p.mutual_guilds.iter().map(|g| Id(g.id.0)).collect(),
        badges: p
            .badges
            .iter()
            .filter_map(|b| {
                let icon = b.get("icon")?.as_str()?;
                let text = |k: &str| b.get(k).and_then(Value::as_str).unwrap_or_default().to_owned();
                Some(Badge {
                    id: text("id").into(),
                    description: text("description").into(),
                    icon: format!("https://cdn.discordapp.com/badge-icons/{icon}.png").into(),
                    link: b.get("link").and_then(Value::as_str).filter(|l| !l.is_empty()).map(|l| l.to_owned().into()),
                    tip: None,
                })
            })
            .collect(),
        theme: [p.guild_member_profile.as_ref(), p.user_profile.as_ref()]
            .into_iter()
            .flatten()
            .find_map(|x| x.theme_colors.as_ref())
            .and_then(|t| Some((*t.first()?, *t.get(1)?))),
        effect_sku: fx.0,
        frame_sku: fx.1,
        look_skus: look_skus(p, fx),
        discriminator: Some(u.discriminator.as_str()).filter(|d| !d.is_empty() && *d != "0").map(|d| d.to_owned().into()),
        connections: parse_connections(p.extra.get("connected_accounts")),
        private: p.extra.get("private").and_then(Value::as_bool).unwrap_or(false),
    }
}

pub fn sku_of(v: Option<&Value>) -> Option<u64> {
    v?.get("sku_id")?.as_str()?.parse().ok()
}

pub fn look_skus(p: &phoenix_api::rest::profile::UserProfile, fx: (Option<u64>, Option<u64>)) -> Vec<u64> {
    let gm = p.guild_member.as_ref();
    let deco = sku_of(gm.and_then(|m| m.avatar_decoration_data.as_ref())).or_else(|| sku_of(p.user.avatar_decoration_data.as_ref()));
    let plate = sku_of(gm.and_then(|m| m.collectibles.as_ref()).and_then(|c| c.get("nameplate")))
        .or_else(|| sku_of(p.user.collectibles.as_deref().and_then(|c| c.get("nameplate"))));
    [deco, plate, fx.0, fx.1].into_iter().flatten().collect()
}

pub fn iso_to_unix(s: &str) -> Option<i64> {
    chrono::DateTime::parse_from_rfc3339(s).ok().map(|d| d.timestamp())
}
