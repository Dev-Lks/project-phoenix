#[derive(Clone, Debug, Default, PartialEq)]
pub struct AuthorizedApp {
    pub token_id: u64,
    pub app_id: u64,
    pub name: String,
    pub icon: Option<String>,
    pub description: String,
    pub terms: bool,
    pub privacy: bool,
    pub scopes: Vec<String>,
    pub flags: u64,
}
