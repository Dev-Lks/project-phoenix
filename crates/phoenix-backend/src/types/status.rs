use gpui::SharedString;
use phoenix_model::Id;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StatusEmoji {
    pub id: Option<Id>,
    pub name: SharedString,
    pub animated: bool,
}

impl StatusEmoji {
    pub fn token(&self) -> String {
        match self.id {
            Some(id) => format!("<{}:{}:{}>", if self.animated { "a" } else { "" }, self.name, id.0),
            None => self.name.to_string(),
        }
    }

    pub fn from_token(token: &str) -> Option<Self> {
        if let Some(e) = phoenix_text::emoji::parse_custom(token) {
            return Some(Self { id: Some(Id(e.id)), name: e.name, animated: e.animated });
        }
        let t = token.trim();
        (!t.is_empty()).then(|| Self { id: None, name: t.to_owned().into(), animated: false })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StatusDraft {
    pub text: String,
    pub emoji: Option<StatusEmoji>,
    pub expires_at_ms: u64,
    pub created_at_ms: u64,
}
