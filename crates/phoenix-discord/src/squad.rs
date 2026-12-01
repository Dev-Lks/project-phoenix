use phoenix_backend::types::subscriptions::{Member, Squad};
use phoenix_backend::types::subscriptions::OWNER;
use serde_json::Value;

pub fn parse_members(v: &Value, me: u64) -> Squad {
    let mut members: Vec<Member> = v
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|m| {
            let u: phoenix_api::models::User = serde_json::from_value(m.get("user")?.clone()).ok()?;
            let owner = m.get("member_type").and_then(Value::as_u64) == Some(OWNER);
            let me = u.id.0 == me;
            Some(Member { user: crate::convert::user(&u), owner, me })
        })
        .collect();
    members.sort_by_key(|m| !m.owner);
    Squad { members }
}
