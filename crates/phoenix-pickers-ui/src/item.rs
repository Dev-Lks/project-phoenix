use gpui::SharedString;
use phoenix_backend::types::pickers::GuildEmoji;
use phoenix_text::emoji_table as emoji;

#[derive(Clone, Debug, PartialEq)]
pub enum PickItem {
    Unicode(usize),
    Custom(GuildEmoji),
}

impl PickItem {
    pub fn name(&self) -> SharedString {
        match self {
            Self::Unicode(ix) => emoji::shortcode(*ix).into(),
            Self::Custom(e) => e.name.clone(),
        }
    }
}

impl PickItem {
    pub fn text(&self, tone: u8) -> String {
        match self {
            Self::Unicode(ix) => emoji::toned(*ix, tone),
            Self::Custom(e) => e.token(),
        }
    }

    pub fn unicode(&self, tone: u8) -> Option<String> {
        match self {
            Self::Unicode(ix) => Some(emoji::toned(*ix, tone)),
            Self::Custom(_) => None,
        }
    }

    pub fn custom(&self) -> Option<&GuildEmoji> {
        match self {
            Self::Unicode(_) => None,
            Self::Custom(e) => Some(e),
        }
    }
}
