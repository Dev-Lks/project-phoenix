use gpui::{InteractiveElement, SharedString, Styled, img, px};

pub const RATIO: f32 = 1.2;

pub fn geometry(size: f32) -> (f32, f32) {
    let side = size * RATIO;
    ((size - side) / 2., side)
}

pub fn layer(src: SharedString, size: f32) -> gpui::Stateful<gpui::Img> {
    let (off, side) = geometry(size);
    img(src.clone()).id(phoenix_media::anim_id(&src)).absolute().left(px(off)).top(px(off)).size(px(side))
}

pub fn url(d: &serde_json::Value) -> Option<SharedString> {
    let asset = d.get("asset")?.as_str().filter(|a| !a.is_empty())?;
    Some(match d.get("sku_id").and_then(|s| s.as_str()).filter(|s| !s.is_empty()) {
        Some(sku) => format!("https://cdn.discordapp.com/media/v1/collectibles-shop/{sku}/static?asset={asset}").into(),
        None => format!("https://cdn.discordapp.com/avatar-decoration-presets/{asset}.png?size=96&passthrough=false").into(),
    })
}

pub fn animated(url: &str) -> Option<SharedString> {
    let asset = match url.split_once("?asset=") {
        Some((_, a)) => a,
        None => url.split_once(".png?")?.0.rsplit('/').next()?,
    };
    asset.starts_with("a_").then(|| format!("https://cdn.discordapp.com/avatar-decoration-presets/{asset}.webp?size=96&animated=true").into())
}

pub fn src(deco: &SharedString, play: bool) -> SharedString {
    play.then(|| animated(deco)).flatten().unwrap_or_else(|| deco.clone())
}

#[cfg(test)]
mod tests {
    #[test]
    fn border_position_is_minus_ten_percent() {
        let (off, side) = super::geometry(32.);
        assert!((off + 3.2).abs() < 1e-4 && (side - 38.4).abs() < 1e-4);
    }

    #[test]
    fn decoration_hole_is_the_avatar_cut() {
        for (size, c, r) in [(32., 0.786_458_3, 0.208_333_3), (80., 0.791_666_7, 0.145_833_3), (96., 0.777_777_8, 0.156_25), (120., 0.777_777_8, 0.138_888_9)] {
            let (off, side) = super::geometry(size);
            let (cx, cr, _) = crate::status_svg::geometry(size);
            assert!((off + c * side - cx).abs() < 0.05, "{size}: centre {} vs {cx}", off + c * side);
            assert!((r * side - cr).abs() < 0.05, "{size}: radius {} vs {cr}", r * side);
        }
    }
}
