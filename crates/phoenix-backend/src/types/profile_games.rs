use gpui::SharedString;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Favorite,
    Current,
    WantToPlay,
    Played,
}

impl Kind {
    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "favorite_games" => Self::Favorite,
            "current_games" => Self::Current,
            "want_to_play_games" => Self::WantToPlay,
            "played_games" => Self::Played,
            _ => return None,
        })
    }
    pub fn cap(self) -> usize {
        match self {
            Self::Favorite => 1,
            Self::Current => 5,
            _ => 20,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Game {
    pub id: u64,
    pub name: SharedString,
    pub cover: Option<SharedString>,
    pub icon: Option<SharedString>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct GameWidget {
    pub kind: Kind,
    pub games: Vec<Game>,
    pub order: usize,
}
