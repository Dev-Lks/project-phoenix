use gpui::SharedString;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameHit {
    pub id: u64,
    pub name: SharedString,
    pub icon: Option<SharedString>,
    pub platforms: Vec<SharedString>,
}
