use gpui::{AnyElement, App, Div, FontWeight, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div, prelude::*};
use phoenix_theme::z;

use crate::icons::{ChatIcon, icon};

#[derive(Clone, Debug, PartialEq)]
pub struct MenuItemTarget {
    pub sticker: bool,
    pub id: u64,
    pub image: Option<SharedString>,
    pub fav: Option<SharedString>,
}

pub fn sticker_id(url: &str) -> Option<u64> {
    let rest = &url[url.find("/stickers/")? + "/stickers/".len()..];
    let end = rest.find(|c: char| !c.is_ascii_digit()).unwrap_or(rest.len());
    rest[..end].parse().ok()
}

pub const REPLYABLE: [u8; 21] = [0, 7, 19, 20, 23, 24, 25, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 45, 46, 69];
pub const FORWARDABLE: [u8; 5] = [0, 19, 20, 23, 35];
pub const UNDELETABLE: [u8; 11] = [1, 2, 3, 4, 5, 21, 35, 56, 57, 64, 68];
pub const USER_MESSAGE: [u8; 9] = [0, 19, 20, 23, 26, 41, 45, 47, 68];
pub const NON_REPORTABLE: u8 = 67;

pub fn wire_type(m: &phoenix_model::Message) -> u8 {
    use phoenix_model::MessageKind as K;
    if m.type_id != 0 {
        return m.type_id;
    }
    match m.kind {
        K::Default => 0,
        K::Reply => 19,
        K::Join => 7,
        K::Pin => 6,
        K::Boost(n) => 8 + n.min(3),
        K::ThreadCreated => 18,
        K::RecipientAdd(_) => 1,
        K::RecipientRemove(_) => 2,
        K::Call => 3,
        K::ChannelNameChange => 4,
        K::StageStart => 27,
        K::StageEnd => 28,
        K::StageSpeaker => 29,
        K::StageTopic => 31,
        K::PollResult(_) => 46,
        K::OtherSystem => u8::MAX,
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TypeRules {
    pub reply: bool,
    pub forward: bool,
    pub thread: bool,
    pub pin: bool,
    pub delete: bool,
    pub report: bool,
    pub configure: bool,
}

pub fn type_rules(ty: u8) -> TypeRules {
    let user = USER_MESSAGE.contains(&ty);
    TypeRules {
        reply: REPLYABLE.contains(&ty),
        forward: FORWARDABLE.contains(&ty),
        thread: user,
        pin: user,
        delete: !UNDELETABLE.contains(&ty),
        report: ty != NON_REPORTABLE,
        configure: ty == 7,
    }
}

pub fn forum_bar_max_reactions(width: f32) -> usize {
    ((width - 280.) / 58.).floor().max(0.) as usize
}

pub const DROP_ANIM_MS: f32 = 1435.;

pub fn keyframes(stops: &[(f32, f32)], p: f32) -> f32 {
    let ease = phoenix_ui_kit::hover::cubic_bezier(0.25, 0.1, 0.25, 1.);
    let p = p.clamp(0., 1.);
    for w in stops.windows(2) {
        let ((t0, v0), (t1, v1)) = (w[0], w[1]);
        if p <= t1 {
            let k = if t1 > t0 { ease((p - t0) / (t1 - t0)) } else { 1. };
            return v0 + (v1 - v0) * k;
        }
    }
    stops.last().map_or(0., |s| s.1)
}

pub fn icon_pose(p: f32) -> (f32, f32, f32, f32) {
    const T: [f32; 7] = [0., 0.041667, 0.308334, 0.583334, 0.75, 0.833334, 1.];
    const X: [f32; 7] = [0., 0., -48., -41., -45., -44., -44.];
    const Y: [f32; 7] = [0., -1., -10., -3., -8., -7., -6.];
    const O: [f32; 7] = [0.6, 0.68, 1., 1., 1., 1., 1.];
    const R: [f32; 7] = [0., 0., -36., -28., -32., -30.5, -30.];
    let at = |v: &[f32; 7]| keyframes(&T.iter().copied().zip(v.iter().copied()).collect::<Vec<_>>(), p);
    (at(&X), at(&Y), at(&O), at(&R))
}

pub fn text_pose(ms: f32, delay: f32, dur: f32) -> (f32, f32) {
    let p = ((ms - delay) / dur).clamp(0., 1.);
    let k = keyframes(&[(0., 0.), (0.08334, 0.), (0.458, 1.), (1., 1.)], p);
    (k, -4. * (1. - k))
}

pub fn drop_scale(ms: f32, reduced: bool) -> f32 {
    if reduced {
        return 1.;
    }
    keyframes(&[(0., 0.99), (0.333334, 1.005), (0.541667, 0.995), (0.708334, 1.), (1., 1.)], ms / 800.)
}

pub fn upload_icons_at(ms: Option<f32>) -> AnyElement {
    use phoenix_theme::icons::art;
    let Some(arts) = art::upload_icons() else {
        return icon(ChatIcon::Upload, 48., gpui::white()).into_any_element();
    };
    let pad = (art::UPLOAD_CANVAS_W - 100.) / 2.;
    let place = |p: &std::path::PathBuf, x: f32, y: f32| {
        gpui::img(p.clone()).absolute().left(z(x - pad)).top(z(y)).w(z(art::UPLOAD_CANVAS_W)).h(z(art::UPLOAD_CANVAS_H))
    };
    let (x, y, o, r) = ms.map_or((-44., -6., 1., -30.), |ms| icon_pose(ms / 800.));
    let tilt = ((-r).round().max(0.) as usize).min(art::UPLOAD_MAX_TILT);
    let g = art::UPLOAD_GLOW_PAD;
    div()
        .relative()
        .flex_none()
        .w(z(100.))
        .h(z(60.))
        .child(place(&arts.one[tilt], x, -70. + y).opacity(o))
        .child(place(&arts.three[tilt], -x, -70. + y).opacity(o))
        .child(gpui::img(arts.two.clone()).absolute().left(z(-g)).top(z(-80. + y - g)).w(z(100. + 2. * g)).h(z(130. + 2. * g)))
        .into_any_element()
}

fn drop_inner(title: SharedString, ms: Option<f32>, reduced: bool) -> Div {
    let (to, ty) = ms.map_or((1., 0.), |ms| text_pose(ms, 175., 1000.));
    let (io, iy) = ms.map_or((1., 0.), |ms| text_pose(ms, 185., 1250.));
    div()
        .flex_1()
        .min_w_0()
        .rounded(z(6.))
        .border_2()
        .border_dashed()
        .border_color(crate::tk(phoenix_theme::generated::idx::OPACITY_WHITE_40))
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .child(upload_icons_at(ms.filter(|_| !reduced)))
        .child(
            div()
                .w_full()
                .relative()
                .top(z(ty))
                .opacity(to)
                .px(z(8.))
                .text_size(z(22.))
                .font_weight(FontWeight::BOLD)
                .text_color(gpui::white())
                .text_center()
                .child(title),
        )
        .child(
            div()
                .w_full()
                .relative()
                .top(z(iy))
                .opacity(io)
                .mt(z(4.))
                .px(z(8.))
                .text_size(z(12.))
                .line_height(z(16.))
                .text_color(gpui::white())
                .text_center()
                .child(phoenix_i18n::t!("chat.upload_hint")),
        )
}

#[derive(IntoElement)]
pub struct DropCard {
    title: SharedString,
    ms: Option<f32>,
    reduced: bool,
}

impl DropCard {
    pub fn new(title: SharedString, ms: Option<f32>, reduced: bool) -> Self {
        Self { title, ms, reduced }
    }
}

impl RenderOnce for DropCard {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        drop_inner(self.title, self.ms, self.reduced)
    }
}
