pub use phoenix_ui_kit::hover::*;
pub use phoenix_ui_kit::hover_buttons::*;

pub fn begin_frame() {
    phoenix_ui_kit::hover::set_view_kept(crate::ui::region::kept);
    phoenix_ui_kit::popout_motion::set_full_layer_open(full_layer_open);
    phoenix_ui_kit::tag::set_enabled(crate::automation::enabled);
    phoenix_ui_kit::hover::begin_frame();
    crate::ui::avatar_deco::sweep(frame());
}

fn full_layer_open() -> bool {
    crate::actions::with_modal(|m| matches!(m, Some(crate::actions::Modal::ServerSettings(_) | crate::actions::Modal::ChannelSettings(_))))
}

pub fn blur_all() {
    crate::ui::avatar_deco::clear();
    crate::media::clear_hover();
    for key in hovered_keys() {
        forget(key);
    }
}

#[cfg(test)]
mod sweep_tests {
    use super::*;

    #[test]
    fn window_blur_clears_every_hover() {
        let k = key("blur-all");
        set_hover(k, true);
        blur_all();
        assert!(!hovered(k));
    }
}

#[cfg(test)]
mod hover_blur_tests {
    #[test]
    fn blur_resets_the_hovered_avatar_so_refocus_shows_the_first_frame() {
        let url: gpui::SharedString = "https://cdn.discordapp.com/avatars/1/a_ff.gif?size=64".into();
        crate::media::HOVERED_AVATAR.with(|h| *h.borrow_mut() = Some(url.clone()));
        assert!(crate::media::avatar_hovered(&url));
        super::blur_all();
        assert!(!crate::media::avatar_hovered(&url));
        crate::media::HOVERED_GIF.with(|h| assert!(h.borrow().is_none()));
    }
}
