use gpui::{AnyElement, Hsla, IntoElement, ParentElement, Rgba, Styled, div};

const COLS: usize = 24;
const ROWS: usize = 12;

pub fn mask_alpha(x: f32, y: f32) -> f32 {
    let d = ((x - 0.5).powi(2) + (y - 1.).powi(2)).sqrt();
    ((d - 0.6) / 0.4).clamp(0., 1.)
}

fn mix(a: Hsla, b: Hsla, t: f32) -> Hsla {
    let (a, b) = (Rgba::from(a), Rgba::from(b));
    let l = |x: f32, y: f32| x + (y - x) * t;
    Rgba { r: l(a.r, b.r), g: l(a.g, b.g), b: l(a.b, b.b), a: l(a.a, b.a) }.into()
}

pub fn wash(start: Hsla, end: Hsla) -> AnyElement {
    div()
        .absolute()
        .inset_0()
        .flex()
        .flex_col()
        .children((0..ROWS).map(|r| {
            let y = (r as f32 + 0.5) / ROWS as f32;
            div().flex_1().w_full().flex().children((0..COLS).map(move |k| {
                let x = (k as f32 + 0.5) / COLS as f32;
                div().flex_1().h_full().bg(mix(start, end, x).opacity(mask_alpha(x, y)))
            }))
        }))
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wash_fades_in_towards_the_top_corners() {
        assert_eq!(mask_alpha(0.5, 1.), 0.);
        assert_eq!(mask_alpha(0.5, 0.45), 0.);
        assert!(mask_alpha(0., 0.) > 0.9);
        assert!(mask_alpha(0.5, 0.) > 0.9);
    }
}
