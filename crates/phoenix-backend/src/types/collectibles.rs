use gpui::SharedString;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Decoration,
    Effect,
    Nameplate,
    Frame,
}

impl Kind {
    pub fn from_type(t: u64) -> Option<Self> {
        Some(match t {
            0 => Self::Decoration,
            1 => Self::Effect,
            2 => Self::Nameplate,
            3 => Self::Frame,
            _ => return None,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Collectible {
    pub sku: u64,
    pub kind: Kind,
    pub name: SharedString,
    pub preview: Option<SharedString>,
    pub full: Option<SharedString>,
    pub effects: Vec<EffectLayer>,
    pub frame: Option<FrameSpec>,
    pub persistent: bool,
    pub static_frame: Option<SharedString>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct EffectLayer {
    pub src: SharedString,
    pub looping: bool,
    pub start: u64,
    pub duration: u64,
    pub loop_delay: u64,
    pub z: i64,
    pub x: f32,
    pub y: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Anchor {
    Top,
    Center,
    Bottom,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FrameSpec {
    pub layers: Vec<(SharedString, Anchor, bool)>,
    pub inner_width: f32,
    pub overflow_top: f32,
    pub overflow_bottom: f32,
    pub overflow_horizontal: f32,
    pub staple: Vec<bool>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShopCatalog {
    pub nitro: Vec<Collectible>,
    pub shop: Vec<Collectible>,
}
