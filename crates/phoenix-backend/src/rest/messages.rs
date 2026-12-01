

pub fn make_nonce() -> u64 {
    phoenix_api::models::Snowflake::now().0
}

pub use phoenix_text::emoji_table::reaction_name;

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
