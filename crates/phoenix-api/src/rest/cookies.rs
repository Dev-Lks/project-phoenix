use std::collections::BTreeMap;

use parking_lot::RwLock;
use reqwest::header::{HeaderMap, SET_COOKIE};

pub const KEPT: [&str; 4] = ["__dcfduid", "__sdcfduid", "__cfruid", "_cfuvid"];

#[derive(Debug, Default)]
pub struct CookieJar {
    values: RwLock<BTreeMap<&'static str, String>>,
}

pub fn parse_set_cookie(line: &str) -> Option<(&'static str, &str)> {
    let pair = line.split(';').next()?.trim();
    let (name, value) = pair.split_once('=')?;
    let name = KEPT.into_iter().find(|k| *k == name.trim())?;
    let value = value.trim();
    (!value.is_empty() && value.bytes().all(|b| b.is_ascii_graphic() && b != b';' && b != b',')).then_some((name, value))
}

impl CookieJar {
    pub fn store(&self, headers: &HeaderMap) {
        let found: Vec<_> = headers
            .get_all(SET_COOKIE)
            .iter()
            .filter_map(|v| v.to_str().ok())
            .filter_map(parse_set_cookie)
            .map(|(k, v)| (k, v.to_owned()))
            .collect();
        if found.is_empty() {
            return;
        }
        let mut values = self.values.write();
        for (k, v) in found {
            values.insert(k, v);
        }
    }

    pub fn header(&self) -> Option<String> {
        let values = self.values.read();
        (!values.is_empty()).then(|| values.iter().map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>().join("; "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use reqwest::header::HeaderValue;

    #[test]
    fn keeps_only_the_cloudflare_cookies() {
        assert_eq!(parse_set_cookie("__dcfduid=abc; Expires=x; HttpOnly; Path=/"), Some(("__dcfduid", "abc")));
        assert_eq!(parse_set_cookie("session=1; Path=/"), None);
        assert_eq!(parse_set_cookie("__cfruid=; Path=/"), None);
        let jar = CookieJar::default();
        assert_eq!(jar.header(), None);
        let mut h = HeaderMap::new();
        h.append(SET_COOKIE, HeaderValue::from_static("__sdcfduid=s2; Path=/; Secure"));
        h.append(SET_COOKIE, HeaderValue::from_static("__dcfduid=d1; Path=/"));
        h.append(SET_COOKIE, HeaderValue::from_static("other=x"));
        jar.store(&h);
        assert_eq!(jar.header().as_deref(), Some("__dcfduid=d1; __sdcfduid=s2"));
        let mut h = HeaderMap::new();
        h.append(SET_COOKIE, HeaderValue::from_static("__dcfduid=d3; Path=/"));
        jar.store(&h);
        assert_eq!(jar.header().as_deref(), Some("__dcfduid=d3; __sdcfduid=s2"));
    }
}
