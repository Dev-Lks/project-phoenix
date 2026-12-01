

pub fn make_nonce() -> u64 {
    phoenix_api::models::Snowflake::now().0
}

pub fn reaction_name(emoji: &str) -> String {
    let t = emoji.trim_start_matches('<').trim_end_matches('>');
    let parts: Vec<&str> = t.split(':').collect();
    match parts.as_slice() {
        [_, name, _id] if emoji.starts_with('<') => (*name).to_string(),
        [name, _id] if emoji.starts_with('<') => (*name).to_string(),
        _ if emoji.starts_with(':') && emoji.ends_with(':') && emoji.len() > 2 => emoji[1..emoji.len() - 1].to_string(),
        _ => emoji.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nonce_is_a_time_snowflake() {
        let n = make_nonce();
        assert_eq!(n & ((1 << 22) - 1), 0, "worker / sequence bits are zero, like the client");
        let ms = phoenix_api::models::Snowflake(n).timestamp_ms();
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as u64;
        assert!(now.abs_diff(ms) < 5_000);
    }
}
