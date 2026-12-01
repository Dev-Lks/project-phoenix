use crate::model::Id;
pub use phoenix_backend::types::home::{RelationshipKind, Relationship, GuildFolder, ChannelExtra, InvitePreview, InviteUser, InviteKind, NavEvent, RelAction, NavRequest, NavReply};

pub use phoenix_home_ui::state::{FriendsTab, HomeView, InviteDialog, NavState, Overlay, ScrollPosition};

#[derive(Debug, Default, PartialEq)]
pub struct NavPrefs {
    pub last_channel: Vec<(Option<u64>, u64)>,
    pub scroll_positions: Vec<(Id, ScrollPosition)>,
    pub collapsed: Vec<u64>,
    pub folders: Vec<u64>,
    pub hide_muted: Vec<u64>,
    pub history: Vec<u64>,
}


impl NavPrefs {
    pub fn path() -> Option<std::path::PathBuf> {
        if crate::demo_account::active() {
            return None;
        }
        crate::paths::config_file("navigation.txt")
    }

    pub fn parse(s: &str) -> Self {
        let mut p = Self::default();
        for line in s.lines() {
            let mut it = line.split_whitespace();
            let key = it.next().unwrap_or_default();
            let nums: Vec<u64> = it.filter_map(|x| x.parse().ok()).collect();
            match (key, nums.as_slice()) {
                ("last", [g, c]) => p.last_channel.push(((*g != 0).then_some(*g), *c)),
                ("scroll", [channel, message, offset]) if u32::try_from(*offset).is_ok() => {
                    p.scroll_positions.push((Id(*channel), ScrollPosition { message: Id(*message), offset: *offset as u32 }));
                }
                ("collapsed", ids) => p.collapsed.extend(ids),
                ("folders", ids) => p.folders.extend(ids),
                ("hide_muted", ids) => p.hide_muted.extend(ids),
                ("history", ids) => p.history.extend(ids),
                _ => {}
            }
        }
        p
    }

    pub fn serialize(&self) -> String {
        let join = |v: &[u64]| v.iter().map(u64::to_string).collect::<Vec<_>>().join(" ");
        let mut out = String::new();
        for (g, c) in &self.last_channel {
            out.push_str(&format!("last {} {c}\n", g.unwrap_or(0)));
        }
        for (channel, position) in &self.scroll_positions {
            out.push_str(&format!("scroll {} {} {}\n", channel.0, position.message.0, position.offset));
        }
        out.push_str(&format!("collapsed {}\n", join(&self.collapsed)));
        out.push_str(&format!("folders {}\n", join(&self.folders)));
        out.push_str(&format!("hide_muted {}\n", join(&self.hide_muted)));
        out.push_str(&format!("history {}\n", join(&self.history)));
        out
    }

    pub fn load() -> Self {
        Self::path().and_then(|p| std::fs::read_to_string(p).ok()).map(|s| Self::parse(&s)).unwrap_or_default()
    }

    pub fn save(&self) {
        if phoenix_api::rest::guard::agent_session() {
            return;
        }
        let Some(p) = Self::path() else { return };
        if let Some(dir) = p.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::write(p, self.serialize());
    }
}

pub fn invite_code(input: &str) -> Option<String> {
    let s = input.trim().trim_end_matches('/');
    if s.is_empty() {
        return None;
    }
    let s = s.strip_prefix("https://").or_else(|| s.strip_prefix("http://")).unwrap_or(s);
    let code = ["discord.gg/", "discord.com/invite/", "discordapp.com/invite/", "ptb.discord.com/invite/", "canary.discord.com/invite/"]
        .iter()
        .find_map(|p| s.strip_prefix(p))
        .unwrap_or(s);
    let code = code.split(['?', '#']).next().unwrap_or_default();
    (!code.is_empty() && code.len() <= 32 && code.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'))
        .then(|| code.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Channel;

    #[test]
    fn invite_codes() {
        assert_eq!(invite_code("https://discord.gg/rust").as_deref(), Some("rust"));
        assert_eq!(invite_code("discord.com/invite/abc-DEF?event=1").as_deref(), Some("abc-DEF"));
        assert_eq!(invite_code("  xyz123 ").as_deref(), Some("xyz123"));
        assert_eq!(invite_code("hello world"), None);
        assert_eq!(invite_code(""), None);
    }

    #[test]
    fn prefs_roundtrip() {
        let p = NavPrefs {
            last_channel: vec![(None, 5), (Some(7), 9)],
            scroll_positions: vec![(Id(9), ScrollPosition { message: Id(42), offset: 13 })],
            collapsed: vec![1, 2],
            folders: vec![3],
            hide_muted: vec![],
            history: vec![9, 5],
        };
        assert_eq!(NavPrefs::parse(&p.serialize()), p);
    }

    #[test]
    fn threads_group_by_parent() {
        let mut s = NavState::default();
        let t = Channel {
            id: Id(10),
            guild: Some(Id(1)),
            parent: Some(Id(2)),
            name: "t".into(),
            topic: None,
            kind: crate::model::ChannelKind::Text,
            position: 0,
            unread: false,
            muted: false,
            mentions: 0,
            voice_users: vec![],
        };
        s.apply(NavEvent::ThreadUpsert(t));
        assert_eq!(s.thread_parent(Id(10)), Some(Id(2)));
        s.apply(NavEvent::ThreadDelete(Id(10)));
        assert!(s.threads[&Id(2)].is_empty());
    }
}
