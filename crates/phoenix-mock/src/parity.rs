use phoenix_model::{Channel, Guild, Id, Role, User, acronym};
use phoenix_backend::types::synced::SyncedSettings;
use serde_json::Value;

pub const ENV: &str = "PHX_MOCK_PARITY";

pub fn load() -> Option<&'static Value> {
    static DATA: std::sync::OnceLock<Option<Value>> = std::sync::OnceLock::new();
    DATA.get_or_init(|| {
        let path = std::env::var_os(ENV)?;
        serde_json::from_str(&std::fs::read_to_string(path).ok()?).ok()
    })
    .as_ref()
}

pub fn guild_permissions(guild: Id) -> u64 {
    load().filter(|_| guild == crate::PARITY_GUILD).and_then(|d| d.get("permissions")).and_then(Value::as_u64).unwrap_or(0)
}

fn strs(v: &Value, key: &str) -> Vec<String> {
    v.get(key).and_then(Value::as_array).map(|a| a.iter().filter_map(|s| s.as_str().map(str::to_owned)).collect()).unwrap_or_default()
}

pub fn apply(data: &Value, users: &mut [User], guilds: &mut [Guild], channels: &mut [Channel], roles: &mut [(Id, Vec<Role>)], settings: &mut SyncedSettings) {
    settings.developer_mode = data.get("developer_mode").and_then(Value::as_bool).unwrap_or(true);
    let unread: Vec<u64> = data.get("unread").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_u64).collect()).unwrap_or_default();
    for c in channels.iter_mut().filter(|c| unread.contains(&c.id.0)) {
        c.unread = true;
    }
    for (g, name) in guilds.iter_mut().zip(strs(data, "guilds")) {
        g.acronym = acronym(&name);
        g.name = name.into();
    }
    if let Some(map) = data.get("channels").and_then(Value::as_object) {
        for c in channels.iter_mut() {
            if let Some(n) = map.get(c.name.as_ref()).and_then(Value::as_str) {
                c.name = n.to_owned().into();
            }
        }
    }
    if let Some(list) = data.get("users").and_then(Value::as_array) {
        for (u, p) in users.iter_mut().skip(1).zip(list) {
            if let Some(d) = p.get("display").and_then(Value::as_str) {
                u.display_name = d.to_owned().into();
            }
            if let Some(n) = p.get("name").and_then(Value::as_str) {
                u.name = n.to_owned().into();
            }
        }
    }
    let names = strs(data, "roles");
    if names.is_empty() {
        return;
    }
    if let Some((gid, list)) = roles.first_mut() {
        let top = names.len() as i32;
        let mut out = Vec::with_capacity(names.len());
        for (k, name) in names.into_iter().enumerate() {
            let mut r = list.get(k).cloned().unwrap_or_else(|| Role { id: Id(gid.0 * 1000 + k as u64), name: Default::default(), color: None, position: 0, hoist: false, icon: None, managed: false, connection: false });
            r.name = name.into();
            r.position = top - k as i32;
            out.push(r);
        }
        *list = out;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parity_names_replace_the_demo_ones() {
        let mut b = crate::MockBackend::new();
        let data = serde_json::json!({"guilds": ["Aperture"], "channels": {"general": "discussion"}, "users": [{"display": "Fox"}], "roles": ["A", "B", "C", "D"], "unread": [1006]});
        let inner = std::sync::Arc::get_mut(&mut b.inner).unwrap().get_mut().unwrap();
        apply(&data, &mut inner.users, &mut inner.guilds, &mut inner.channels, &mut inner.roles, &mut inner.settings);
        assert!(inner.settings.developer_mode);
        assert!(inner.channels.iter().any(|c| c.id == Id(1006) && c.unread));
        assert_eq!(inner.guilds[0].name.as_ref(), "Aperture");
        assert!(inner.channels.iter().any(|c| c.name.as_ref() == "discussion"));
        assert_eq!(inner.users[1].display_name.as_ref(), "Fox");
        let r = &inner.roles[0].1;
        assert_eq!(r.iter().map(|r| r.name.as_ref()).collect::<Vec<_>>(), ["A", "B", "C", "D"]);
        assert_eq!(r[0].position, 4);
        assert_eq!(r[0].id, Id(1001));
    }
}
