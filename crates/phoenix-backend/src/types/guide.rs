use phoenix_model::Id;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GuideEmoji {
    pub id: Option<Id>,
    pub name: Option<String>,
    pub animated: bool,
}

impl GuideEmoji {
    pub fn token(&self) -> Option<String> {
        match (self.id, self.name.as_deref()) {
            (Some(id), n) => Some(format!("<{}:{}:{}>", if self.animated { "a" } else { "" }, n.unwrap_or("e"), id.0)),
            (None, Some(n)) if n.is_ascii() => phoenix_text::emoji_table::by_shortcode(n).map(|i| phoenix_text::emoji_table::glyph(i).to_owned()),
            (None, Some(n)) if !n.is_empty() => Some(n.to_owned()),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GuideTrait {
    pub label: String,
    pub emoji: GuideEmoji,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GuildProfile {
    pub id: Id,
    pub name: String,
    pub icon_hash: Option<String>,
    pub visibility: u8,
    pub member_count: u64,
    pub online_count: u64,
    pub description: String,
    pub tag: Option<String>,
    pub badge_hash: Option<String>,
    pub traits: Vec<GuideTrait>,
    pub custom_banner_hash: Option<String>,
    pub banner_hash: Option<String>,
    pub brand_color_primary: Option<String>,
    pub premium_tier: u8,
    pub premium_subscription_count: u32,
    pub features: Vec<String>,
    pub games: Vec<ProfileGame>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ProfileGame {
    pub id: u64,
    pub name: String,
    pub icon: Option<String>,
    pub high: bool,
    pub score: u64,
}
