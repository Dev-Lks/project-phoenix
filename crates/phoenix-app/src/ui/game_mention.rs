use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

use gpui::{Context, SharedString};
use serde_json::Value;

use crate::app::PhoenixApp;

pub const FILTER_GROUP: &str = "default";
pub const SETTING: &str = "ac-games";
pub const SENTINEL: &str = "@game";
pub const MAX_QUERY: usize = 100;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameHit {
    pub id: u64,
    pub name: SharedString,
    pub icon: Option<SharedString>,
    pub platforms: Vec<SharedString>,
}

#[derive(Default)]
struct Cache {
    results: HashMap<String, Vec<GameHit>>,
    fetching: HashSet<String>,
    names: HashMap<u64, SharedString>,
}

thread_local! {
    static CACHE: RefCell<Cache> = RefCell::new(Cache::default());
}

pub fn enabled(app: &PhoenixApp) -> bool {
    app.prefs.synced.flag(SETTING)
}

pub fn normalize(q: &str) -> Option<String> {
    let t: String = q.trim().to_lowercase().replace('_', " ").chars().take(MAX_QUERY).collect();
    (!t.is_empty()).then_some(t)
}

pub fn path(q: &str) -> String {
    format!("/games/autocomplete?q={}&filter_group={FILTER_GROUP}", crate::ui::discovery::encode(q))
}

pub fn icon_url(id: u64, icon: &Value) -> Option<SharedString> {
    let hash = match icon.get("type").and_then(Value::as_str) {
        Some("hash") => icon.get("value").and_then(Value::as_str)?,
        _ => return None,
    };
    Some(format!("https://cdn.discordapp.com/app-icons/{id}/{hash}.png?size=32").into())
}

pub fn parse(v: &Value) -> Vec<GameHit> {
    v.as_array()
        .into_iter()
        .flatten()
        .filter_map(|g| {
            let id = match g.get("id")? {
                Value::String(s) => s.parse().ok()?,
                Value::Number(n) => n.as_u64()?,
                _ => return None,
            };
            let name: SharedString = g.get("name")?.as_str()?.to_owned().into();
            let icon = g.get("icon").and_then(|i| icon_url(id, i));
            let platforms = g
                .get("platform_availability")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .map(|p| SharedString::from(p.to_owned()))
                .collect();
            Some(GameHit { id, name, icon, platforms })
        })
        .collect()
}

pub fn token(id: u64) -> String {
    format!("<@${id}>")
}

pub fn name(id: u64) -> Option<SharedString> {
    CACHE.with_borrow(|c| c.names.get(&id).cloned())
}

pub fn store(q: &str, hits: Vec<GameHit>) {
    CACHE.with_borrow_mut(|c| {
        c.fetching.remove(q);
        for h in &hits {
            c.names.insert(h.id, h.name.clone());
        }
        c.results.insert(q.to_owned(), hits);
    });
}

pub fn closest(q: &str) -> Option<(String, Vec<GameHit>)> {
    let q = normalize(q)?;
    CACHE.with_borrow(|c| {
        let mut ends: Vec<usize> = q.char_indices().map(|(i, _)| i).skip(1).collect();
        ends.push(q.len());
        ends.into_iter().rev().find_map(|e| c.results.get(&q[..e]).map(|r| (q[..e].to_owned(), r.clone())))
    })
}

pub fn suppressed(q: &str) -> bool {
    CACHE.with_borrow(|c| {
        if c.results.contains_key(q) || c.fetching.contains(q) {
            return false;
        }
        let ends: Vec<usize> = q.char_indices().map(|(i, _)| i).skip(1).collect();
        for (n, e) in ends.iter().enumerate().rev() {
            if let Some(r) = c.results.get(&q[..*e]) {
                return r.is_empty() && n + 1 >= 7;
            }
        }
        false
    })
}

pub fn query_at(text: &str, cursor: usize) -> Option<(String, usize)> {
    let cursor = cursor.min(text.len());
    if !text.is_char_boundary(cursor) {
        return None;
    }
    let before = &text[..cursor];
    let line = before.rfind('\n').map_or(0, |i| i + 1);
    let mut from = line;
    let mut found = None;
    while let Some(i) = before[from..].find(SENTINEL) {
        let start = from + i;
        let ok = start == 0 || before[..start].ends_with(char::is_whitespace);
        if ok && before[start + SENTINEL.len()..].starts_with(' ') {
            found = Some(start);
        }
        from = start + SENTINEL.len();
    }
    let start = found?;
    let q = &before[start + SENTINEL.len() + 1..];
    (!q.contains(['<', '>']) && q.chars().count() <= MAX_QUERY).then(|| (q.to_owned(), start))
}

pub fn results(app: &PhoenixApp, q: &str, cx: &mut Context<PhoenixApp>) -> Vec<GameHit> {
    if !enabled(app) {
        return Vec::new();
    }
    let Some(n) = normalize(q) else { return Vec::new() };
    let need = CACHE.with_borrow(|c| !c.results.contains_key(&n) && !c.fetching.contains(&n));
    if need {
        if suppressed(&n) {
            store(&n, Vec::new());
        } else {
            CACHE.with_borrow_mut(|c| c.fetching.insert(n.clone()));
            let fut = app.backend.games_autocomplete(n.clone());
            cx.spawn(async move |this, cx| {
                let hits = fut.await;
                let _ = this.update(cx, |app, cx| {
                    match hits {
                        Ok(h) => store(&n, h),
                        Err(_) => {
                            CACHE.with_borrow_mut(|c| c.fetching.remove(&n));
                        }
                    }
                    crate::ui::autocomplete::games_arrived(app, cx);
                });
            })
            .detach();
        }
    }
    closest(q).map(|(_, r)| r).unwrap_or_default()
}

#[cfg(test)]
pub fn reset() {
    CACHE.with_borrow_mut(|c| *c = Cache::default());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_the_autocomplete_route_shape() {
        let v: Value = serde_json::from_str(r#"[{"id":"1197827812623650866","name":"Palworld","icon":{"type":"hash","value":"f2039761488809de552d44ebc6739ffe"},"platform_availability":["console","desktop"]}]"#).unwrap();
        let hits = parse(&v);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].id, 1197827812623650866);
        assert_eq!(hits[0].name.as_ref(), "Palworld");
        assert_eq!(hits[0].icon.as_deref(), Some("https://cdn.discordapp.com/app-icons/1197827812623650866/f2039761488809de552d44ebc6739ffe.png?size=32"));
        assert_eq!(hits[0].platforms.len(), 2);
        assert_eq!(path("Sea of_Thieves"), "/games/autocomplete?q=Sea%20of_Thieves&filter_group=default");
        assert_eq!(token(42), "<@$42>");
    }

    #[test]
    fn query_follows_the_client_normalisation_and_closest_prefix() {
        reset();
        assert_eq!(normalize("  Sea_Of "), Some("sea of".into()));
        assert_eq!(normalize("   "), None);
        store("pal", vec![GameHit { id: 1, name: "Palworld".into(), icon: None, platforms: Vec::new() }]);
        assert_eq!(closest("Palw").map(|(q, r)| (q, r.len())), Some(("pal".into(), 1)));
        assert_eq!(name(1).as_deref(), Some("Palworld"));
        store("zzzzzz", Vec::new());
        assert!(!suppressed("zzzzzzz"));
        store("zzzzzzz", Vec::new());
        assert!(suppressed("zzzzzzzz"));
        reset();
    }

    #[test]
    fn game_query_starts_after_the_at_game_entry() {
        assert_eq!(query_at("hi @game pal", 12), Some(("pal".into(), 3)));
        assert_eq!(query_at("@game ", 6), Some((String::new(), 0)));
        assert_eq!(query_at("x@game pal", 10), None);
        assert_eq!(query_at("@game\npal", 9), None);
        assert_eq!(query_at("@gamer pal", 10), None);
    }
}
