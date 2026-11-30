#[derive(Clone, Debug, Default, PartialEq)]
pub struct Session {
    pub id_hash: String,
    pub os: Option<String>,
    pub platform: Option<String>,
    pub location: Option<String>,
    pub last_used: i64,
}
