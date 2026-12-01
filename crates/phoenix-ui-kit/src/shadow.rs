use phoenix_theme::{
    AppTheme,
    generated::{Shadow, shadow},
    z,
};

fn shadow_tok(t: &[&[Shadow]; 4]) -> Vec<gpui::BoxShadow> {
    let ix = match phoenix_theme::active() {
        AppTheme::Dark => 0,
        AppTheme::Light => 1,
        AppTheme::Ash => 2,
        AppTheme::Onyx => 3,
    };
    t[ix]
        .iter()
        .map(|s| gpui::BoxShadow {
            color: gpui::rgba(s.color).into(),
            offset: gpui::point(z(s.x), z(s.y)),
            blur_radius: z(s.blur),
            spread_radius: z(s.spread),
            inset: s.inset,
        })
        .collect()
}

pub fn low_shadow() -> Vec<gpui::BoxShadow> {
    shadow_tok(&shadow::SHADOW_LOW)
}

pub fn shadow_medium() -> Vec<gpui::BoxShadow> {
    shadow_tok(&shadow::SHADOW_MEDIUM)
}

pub fn shadow_high() -> Vec<gpui::BoxShadow> {
    shadow_tok(&shadow::SHADOW_HIGH)
}

pub fn shadow_border() -> Vec<gpui::BoxShadow> {
    shadow_tok(&shadow::SHADOW_BORDER)
}

pub fn popout_shadow() -> Vec<gpui::BoxShadow> {
    let mut v = shadow_tok(&shadow::SHADOW_BORDER);
    v.extend(shadow_tok(&shadow::SHADOW_HIGH));
    v
}
