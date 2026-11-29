use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use reqwest::Method;
use serde_json::{Value, json};

use super::{Body, RestClient};
use crate::error::Result;

pub const HEARTBEAT_INTERVAL_SECS: u64 = 15 * 60;

static RELEASED: AtomicBool = AtomicBool::new(false);
static USAGE_STATISTICS: AtomicBool = AtomicBool::new(false);

pub fn permitted(released: bool, usage_statistics: bool, agent: bool) -> bool {
    released && usage_statistics && !agent
}

pub fn set_released(on: bool) {
    RELEASED.store(on, Ordering::SeqCst);
}

pub fn set_usage_statistics(on: bool) {
    USAGE_STATISTICS.store(on, Ordering::SeqCst);
}

pub fn enabled() -> bool {
    permitted(RELEASED.load(Ordering::SeqCst), USAGE_STATISTICS.load(Ordering::SeqCst), super::guard::agent_session())
}

fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or_default()
}

pub fn event(kind: &str, heartbeat_session: &str, mut properties: Value, at_ms: u64) -> Value {
    if let Some(m) = properties.as_object_mut() {
        m.insert("client_track_timestamp".into(), at_ms.into());
        m.insert("client_heartbeat_session_id".into(), heartbeat_session.into());
    }
    json!({ "type": kind, "properties": properties })
}

pub fn batch(analytics_token: Option<&str>, events: Vec<Value>, sent_ms: u64) -> Value {
    let events: Vec<Value> = events
        .into_iter()
        .map(|mut e| {
            if let Some(p) = e.get_mut("properties").and_then(Value::as_object_mut) {
                p.insert("client_send_timestamp".into(), sent_ms.into());
            }
            e
        })
        .collect();
    match analytics_token {
        Some(t) => json!({ "token": t, "events": events }),
        None => json!({ "events": events }),
    }
}

impl RestClient {
    pub async fn track(&self, analytics_token: Option<&str>, events: Vec<Value>) -> Result<bool> {
        if !enabled() || events.is_empty() {
            return Ok(false);
        }
        let body = batch(analytics_token, events, now_ms());
        self.raw(Method::POST, "/science", Body::Json(body)).await.map(|_| true)
    }

    pub async fn track_heartbeat(&self, analytics_token: Option<&str>) -> Result<bool> {
        let session = self.properties().client_heartbeat_session_id.clone();
        self.track(analytics_token, vec![event("client_heartbeat", &session, json!({}), now_ms())]).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn science_needs_release_consent_and_no_agent() {
        assert!(permitted(true, true, false));
        assert!(!permitted(false, true, false));
        assert!(!permitted(true, false, false));
        assert!(!permitted(true, true, true));
        assert!(!enabled());
    }

    #[test]
    fn batches_carry_the_token_and_timestamps() {
        let e = event("client_heartbeat", "hs", json!({}), 10);
        let b = batch(Some("tok"), vec![e], 20);
        assert_eq!(b["token"], "tok");
        assert_eq!(b["events"][0]["type"], "client_heartbeat");
        assert_eq!(b["events"][0]["properties"]["client_track_timestamp"], 10);
        assert_eq!(b["events"][0]["properties"]["client_send_timestamp"], 20);
        assert_eq!(b["events"][0]["properties"]["client_heartbeat_session_id"], "hs");
        assert!(batch(None, vec![], 0).get("token").is_none());
    }
}
