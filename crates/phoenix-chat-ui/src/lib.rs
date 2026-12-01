pub mod embed_rules;
pub mod files;
pub mod icons;
pub mod page_scroll;
pub mod safety_notice;
pub mod scrollbar;
pub mod selection;
pub mod skeleton;
pub mod spoiler;

pub fn tk(i: usize) -> gpui::Hsla {
    phoenix_theme::c(phoenix_theme::tok(i))
}
