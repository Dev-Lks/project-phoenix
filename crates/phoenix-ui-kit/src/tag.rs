static ENABLED: std::sync::OnceLock<fn() -> bool> = std::sync::OnceLock::new();

thread_local! {
    static TAGS: std::cell::RefCell<Vec<(String, gpui::Bounds<gpui::Pixels>)>> = const { std::cell::RefCell::new(Vec::new()) };
    static TEXTS: std::cell::RefCell<std::collections::HashMap<String, String>> = std::cell::RefCell::new(std::collections::HashMap::new());
}

pub fn set_enabled(f: fn() -> bool) {
    let _ = ENABLED.set(f);
}

pub fn enabled() -> bool {
    ENABLED.get().is_some_and(|f| f())
}

pub trait Tag: gpui::ParentElement + Sized {
    fn tag(self, id: impl FnOnce() -> String) -> Self {
        if !enabled() {
            return self;
        }
        use gpui::Styled as _;
        let id = id();
        self.child(gpui::canvas(move |b, _, _| TAGS.with(|t| t.borrow_mut().push((id, b))), |_, _, _, _| {}).absolute().top_0().left_0().size_full())
    }
}

impl<T: gpui::ParentElement> Tag for T {}

pub fn tags() -> Vec<(String, gpui::Bounds<gpui::Pixels>)> {
    TAGS.with(|t| t.borrow().clone())
}

pub fn note_text(id: &str, text: &str) {
    TEXTS.with(|t| t.borrow_mut().insert(id.to_owned(), text.to_owned()));
}

pub fn text_of(id: &str) -> Option<String> {
    TEXTS.with(|t| t.borrow().get(id).cloned())
}

pub fn clear() {
    TAGS.with(|t| t.borrow_mut().clear());
    TEXTS.with(|t| t.borrow_mut().clear());
}
