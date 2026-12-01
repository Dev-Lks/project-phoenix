

pub fn make_nonce() -> u64 {
    phoenix_api::models::Snowflake::now().0
}

pub use phoenix_text::emoji_table::reaction_name;

pub fn message_link(guild: Option<u64>, channel: u64, id: u64) -> String {
    format!("https://discord.com/channels/{}/{channel}/{id}", guild.map_or_else(|| "@me".to_string(), |g| g.to_string()))
}

pub fn editable_type(type_id: u8) -> bool {
    matches!(type_id, 0 | 19 | 20 | 23 | 26 | 41 | 45 | 47 | 68)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn message_links_use_me_for_dms() {
        assert_eq!(message_link(None, 2, 3), "https://discord.com/channels/@me/2/3");
        assert_eq!(message_link(Some(1), 2, 3), "https://discord.com/channels/1/2/3");
        assert!(editable_type(19) && !editable_type(7));
    }

    #[test]
    fn nonce_is_a_time_snowflake() {
        let n = make_nonce();
        assert_eq!(n & ((1 << 22) - 1), 0, "worker / sequence bits are zero, like the client");
        let ms = phoenix_api::models::Snowflake(n).timestamp_ms();
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as u64;
        assert!(now.abs_diff(ms) < 5_000);
    }
}
