use gpui::{AnyElement, App, Context, Div, Entity, FontWeight, IntoElement, ParentElement, SharedString, Styled, div, prelude::*};
use phoenix_host::AppHost;
use phoenix_model::{Id, Message};
use phoenix_text::richtext::RenderedMessage;
use phoenix_theme::{Palette, c, generated::idx, tok, z};
use phoenix_ui_kit::bidi;

use crate::system::{AUTOMOD_AVATAR, Generic, INTEGRATIONS_ARTICLE, Seg, SysIcon, SysLink, split_punct, split_words};

#[derive(Clone, Copy, Debug)]
pub struct LinkTarget {
    pub channel: Id,
    pub author: Id,
    pub ref_guild: Option<Id>,
    pub ref_channel: Option<Id>,
}

pub trait SysHost: AppHost {
    fn sys_author(&self, entity: &Entity<Self>, msg: &Message) -> AnyElement;
    fn sys_link(&mut self, link: SysLink, target: LinkTarget, cx: &mut Context<Self>);
    fn sys_bot_tag(verified: bool, label: SharedString) -> Div;
}

pub fn author_name<H: AppHost>(app: &H, msg: &Message) -> SharedString {
    msg.author_nick
        .clone()
        .or_else(|| app.member_nick(msg.author))
        .or_else(|| app.user(msg.author).map(|u| u.display_name.clone()))
        .unwrap_or_else(|| phoenix_i18n::t!("sys.someone"))
}

pub fn icon_el(glyph: SysIcon) -> AnyElement {
    match glyph {
        SysIcon::Named(name, size, tint) => div()
            .absolute()
            .left(z(44. - size / 2.))
            .top(z(15. - size / 2.))
            .child(
                gpui::svg()
                    .path(phoenix_theme::icons::path(name))
                    .size(z(size))
                    .text_color(tint.map_or_else(|| c(Palette::TEXT_MUTED), |t| c(tok(t)))),
            )
            .into_any_element(),
        SysIcon::Asset(url) => div().absolute().left(z(36.)).top(z(7.)).child(gpui::img(SharedString::new_static(url)).size(z(16.))).into_any_element(),
        SysIcon::Glyph(icon, color) => div().absolute().left(z(36.)).top(z(7.)).child(crate::icons::icon(icon, 16., c(color))).into_any_element(),
        SysIcon::Live => div()
            .absolute()
            .left(z(8.))
            .top(z(2.))
            .w(z(72.))
            .h(z(22.))
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .flex_none()
                    .h(z(16.))
                    .px(z(8.))
                    .rounded_full()
                    .bg(c(tok(idx::BADGE_NOTIFICATION_BACKGROUND)))
                    .flex()
                    .items_center()
                    .text_size(z(12.))
                    .line_height(z(16.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(c(tok(idx::BADGE_NOTIFICATION_TEXT)))
                    .child(phoenix_i18n::t!("voice.live").to_uppercase()),
            )
            .into_any_element(),
    }
}

pub fn generic_line<H: SysHost>(app: &H, entity: &Entity<H>, msg: &Message, r: &RenderedMessage, g: Generic) -> AnyElement {
    let text_color = if g.strong_text { c(tok(idx::TEXT_STRONG)) } else { c(Palette::TEXT_MUTED) };
    let target = LinkTarget {
        channel: msg.channel,
        author: msg.author,
        ref_guild: msg.sys.as_ref().and_then(|d| d.ref_guild),
        ref_channel: msg.sys.as_ref().and_then(|d| d.ref_channel),
    };
    let rtl_text = phoenix_i18n::is_rtl() && g.segs.iter().any(|s| matches!(s, Seg::Text(t) if bidi::has_rtl(t)));
    let words = |t: &str| if rtl_text { split_words(t).into_iter().flat_map(split_punct).collect() } else { split_words(t) };
    let mut children: Vec<(String, AnyElement)> = Vec::new();
    for seg in g.segs {
        match seg {
            Seg::Text(t) => children.extend(words(&t).into_iter().map(|w| (w.clone(), div().child(w).into_any_element()))),
            Seg::Strong(t) => children.extend(words(&t).into_iter().map(|w| (w.clone(), div().font_weight(FontWeight::SEMIBOLD).child(w).into_any_element()))),
            Seg::Name(t) => children.extend(
                split_words(&t).into_iter().map(|w| (w.clone(), div().font_weight(FontWeight::MEDIUM).text_color(c(tok(idx::TEXT_STRONG))).child(w).into_any_element())),
            ),
            Seg::Author => children.push((author_name(app, msg).to_string(), app.sys_author(entity, msg))),
            Seg::Link(i, label) => {
                let text = label.to_string();
                let kind = g.links.get(i).copied();
                let color = if matches!(kind, Some(SysLink::EditGroup | SysLink::Learn)) { idx::TEXT_LINK } else { idx::INTERACTIVE_TEXT_ACTIVE };
                let e = entity.clone();
                let el = div()
                    .id(("sys-link", msg.id.0.wrapping_mul(8).wrapping_add(i as u64)))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(c(tok(color)))
                    .cursor_pointer()
                    .hover(|s| s.underline())
                    .child(label)
                    .on_click(move |_, _, cx: &mut App| match kind {
                        Some(SysLink::HelpCenter) => {
                            cx.open_url(&format!("https://support.discord.com/hc/{}/articles/{INTEGRATIONS_ARTICLE}", phoenix_i18n::locale().to_lowercase()));
                        }
                        Some(SysLink::Followed | SysLink::Learn | SysLink::Inert) | None => {}
                        Some(link) => e.update(cx, |a, cx| a.sys_link(link, target, cx)),
                    });
                children.push((text, el.into_any_element()));
            }
        }
    }
    let children = rtl_pieces(children);
    let rtl = children.1;
    div()
        .id(("sysmsg", msg.id.0))
        .relative()
        .pl(z(80.))
        .pr(z(48.))
        .py(z(2.))
        .mt(z(if r.group_start { 17. } else { 0. }))
        .min_h(z(22.))
        .flex()
        .flex_wrap()
        .items_center()
        .text_size(z(16.))
        .line_height(z(22.))
        .text_color(text_color)
        .when(rtl, |d| d.flex_row_reverse())
        .child(icon_el(g.icon))
        .children(children.0)
        .child(div().when(rtl, |d| d.mr(z(6.))).when(!rtl, |d| d.ml(z(6.))).text_size(z(12.)).text_color(c(Palette::TEXT_MUTED)).child(r.time_full.clone()))
        .into_any_element()
}

fn rtl_pieces(items: Vec<(String, AnyElement)>) -> (Vec<AnyElement>, bool) {
    let text: String = items.iter().map(|(t, _)| t.as_str()).collect();
    if !phoenix_i18n::is_rtl() || !bidi::has_rtl(&text) {
        return (items.into_iter().map(|(_, e)| e).collect(), false);
    }
    let mut at = 0;
    let mut ranges = Vec::with_capacity(items.len());
    let mut els = Vec::with_capacity(items.len());
    for (t, e) in items {
        ranges.push(at..at + t.len());
        at += t.len();
        els.push(e);
    }
    let levels = bidi::item_levels(&text, &ranges, &[], true);
    let base = || div().flex_wrap().items_center();
    (bidi::nest(levels.into_iter().zip(els).collect(), 1, &base), true)
}

pub fn automod_line<H: SysHost>(app: &H, entity: &Entity<H>, msg: &Message, r: &RenderedMessage, g: Generic) -> AnyElement {
    let mut children: Vec<AnyElement> = Vec::new();
    for seg in g.segs {
        match seg {
            Seg::Author => children.push(app.sys_author(entity, msg)),
            Seg::Text(t) | Seg::Strong(t) | Seg::Name(t) | Seg::Link(_, t) => children.extend(split_words(&t).into_iter().map(|w| div().child(w).into_any_element())),
        }
    }
    let header = div()
        .flex()
        .items_center()
        .h(z(22.))
        .child(div().mr(z(4.)).font_weight(FontWeight::SEMIBOLD).text_color(c(tok(idx::TEXT_BRAND))).child(phoenix_i18n::t!("sys.automod")))
        .child(H::sys_bot_tag(true, phoenix_i18n::t!("sys.official")).ml_0().mr(z(2.)).mt(z(2.)))
        .child(div().ml(z(4.)).text_size(z(12.)).text_color(c(Palette::TEXT_MUTED)).child(r.time_full.clone()));
    div()
        .id(("sysmsg", msg.id.0))
        .relative()
        .pl(z(80.))
        .pr(z(48.))
        .py(z(2.))
        .mt(z(if r.group_start { 17. } else { 0. }))
        .min_h(z(44.))
        .flex()
        .flex_col()
        .text_size(z(16.))
        .line_height(z(22.))
        .child(div().absolute().left(z(24.)).top(z(2.)).child(gpui::img(SharedString::new_static(AUTOMOD_AVATAR)).size(z(40.)).rounded_full()))
        .child(header)
        .child(div().flex().flex_wrap().items_center().line_height(z(24.)).text_color(c(tok(idx::TEXT_DEFAULT))).children(children))
        .into_any_element()
}
pub fn nitro_notification(msg: &Message, r: &RenderedMessage) -> AnyElement {
    let pink = c(tok(idx::PREMIUM_NITRO_PINK_LIGHT));
    let grad = gpui::linear_gradient(
        90.,
        gpui::linear_color_stop(c(tok(idx::PREMIUM_TIER_2_PURPLE_FOR_GRADIENTS)), 0.),
        gpui::linear_color_stop(c(tok(idx::PREMIUM_TIER_2_PINK_FOR_GRADIENTS)), 1.),
    );
    let button = div()
        .id(("nitro-notif", msg.id.0))
        .flex()
        .items_center()
        .h(z(32.))
        .px(z(16.))
        .gap(z(4.))
        .rounded(z(8.))
        .bg(grad)
        .cursor_pointer()
        .whitespace_nowrap()
        .text_size(z(14.))
        .line_height(z(16.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(gpui::white())
        .child(gpui::svg().path(phoenix_theme::icons::path("nitro")).flex_none().size(z(16.)).text_color(gpui::white()))
        .child(phoenix_i18n::t!("sys.get_nitro"));
    div()
        .id(("sysmsg", msg.id.0))
        .relative()
        .pl(z(80.))
        .pr(z(48.))
        .py(z(2.))
        .mt(z(if r.group_start { 17. } else { 0. }))
        .child(div().absolute().left(z(36.)).top(z(14.)).child(gpui::svg().path(phoenix_theme::icons::path("bell")).size(z(16.)).text_color(pink)))
        .child(
            div().pt(z(12.)).flex().child(
                div()
                    .flex_1()
                    .flex()
                    .p(z(16.))
                    .rounded(z(8.))
                    .bg(c(tok(idx::BACKGROUND_MOD_NORMAL)))
                    .text_color(c(tok(idx::TEXT_STRONG)))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(div().text_size(z(14.)).line_height(z(18.)).font_weight(FontWeight::MEDIUM).child(msg.content.clone()))
                            .child(
                                div()
                                    .mt(z(2.))
                                    .flex()
                                    .items_center()
                                    .child(gpui::svg().path(phoenix_theme::icons::path("nitro")).flex_none().size(z(16.)).text_color(pink))
                                    .child(div().ml(z(4.)).text_size(z(12.)).line_height(z(16.)).font_weight(FontWeight::MEDIUM).text_color(pink).child(phoenix_i18n::t!("sys.nitro_powered"))),
                            ),
                    )
                    .child(div().flex_none().ml(z(24.)).pt(z(2.)).child(button)),
            ),
        )
        .into_any_element()
}


pub fn with_divider(r: &RenderedMessage, line: AnyElement) -> AnyElement {
    match r.day_divider.clone() {
        Some(label) => div().child(crate::row::day_divider(label)).child(line).into_any_element(),
        None => line,
    }
}
