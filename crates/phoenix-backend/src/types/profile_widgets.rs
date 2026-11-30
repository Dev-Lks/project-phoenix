use gpui::SharedString;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct WidgetItem {
    pub name: SharedString,
    pub value: SharedString,
    pub image: Option<SharedString>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AppWidget {
    pub app_id: u64,
    pub name: SharedString,
    pub icon: Option<SharedString>,
    pub title: SharedString,
    pub subtitle: SharedString,
    pub hero: Option<SharedString>,
    pub items: Vec<WidgetItem>,
    pub contained: bool,
    pub progress: Option<(f32, WidgetItem)>,
    pub mini_stat: SharedString,
    pub mini_hero: Option<SharedString>,
    pub order: usize,
}
