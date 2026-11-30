#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LinkedAccount {
    pub id: String,
    pub kind: String,
    pub name: String,
    pub verified: bool,
    pub visibility: u8,
    pub show_activity: bool,
    pub friend_sync: bool,
    pub metadata_visibility: u8,
}
