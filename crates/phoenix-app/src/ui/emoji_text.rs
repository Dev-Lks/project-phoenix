use gpui::{AnyElement, InteractiveElement, IntoElement, ParentElement, SharedString, StatefulInteractiveElement, Styled, div, px};

pub use phoenix_ui_kit::emoji_text::*;

#[derive(Clone)]
enum StatusClick {
    Link(String, String),
    Spoiler(usize),
}

pub fn voice_status(
    app: &crate::app::PhoenixApp,
    entity: &gpui::Entity<crate::app::PhoenixApp>,
    channel: crate::model::Id,
    src: &str,
    font_px: f32,
) -> AnyElement {
    let src = src.replace(['\r', '\n'], " ");
    let inline = crate::markdown::parse_voice_status(&src, &app.resolver());
    let always = crate::ui::settings::effects::spoilers_always();
    let revealed = |sp: Option<usize>| sp.is_some_and(|i| always || app.revealed.contains(&(channel, i)));
    let text = inline.text.as_str();
    let segment = |range: std::ops::Range<usize>, last: bool| -> AnyElement {
        let off = range.start;
        let mut highlights = Vec::new();
        let mut clicks: Vec<(std::ops::Range<usize>, StatusClick)> = Vec::new();
        for s in &inline.spans {
            let (a, b) = (s.range.start.max(range.start), s.range.end.min(range.end));
            if a >= b {
                continue;
            }
            let shown = revealed(s.spoiler);
            highlights.push((a - off..b - off, crate::richtext::highlight_for(s.style, shown)));
            let target = match (s.spoiler, &s.link) {
                (Some(sp), _) if !shown => Some(StatusClick::Spoiler(sp)),
                (_, Some(url)) => Some(StatusClick::Link(String::new(), url.clone())),
                _ => None,
            };
            let Some(target) = target else { continue };
            let merged = match (clicks.last_mut(), &target) {
                (Some((r, StatusClick::Link(_, u))), StatusClick::Link(_, url)) if r.end == a - off && u.as_str() == url.as_str() => {
                    r.end = b - off;
                    true
                }
                (Some((r, StatusClick::Spoiler(p))), StatusClick::Spoiler(sp)) if r.end == a - off && *p == *sp => {
                    r.end = b - off;
                    true
                }
                _ => false,
            };
            if !merged {
                clicks.push((a - off..b - off, target));
            }
        }
        let piece = &text[range.clone()];
        for (r, t) in &mut clicks {
            if let StatusClick::Link(label, _) = t {
                *label = piece[r.clone()].to_owned();
            }
        }
        let styled = gpui::StyledText::new(SharedString::from(piece.to_owned())).with_highlights(highlights);
        let wrap = if last { div().min_w_0().text_ellipsis() } else { div().flex_none() };
        if clicks.is_empty() {
            return wrap.child(styled).into_any_element();
        }
        let (ranges, targets): (Vec<_>, Vec<_>) = clicks.into_iter().unzip();
        let e = entity.clone();
        let id = channel.0.wrapping_mul(31).wrapping_add(off as u64);
        wrap.child(gpui::InteractiveText::new(("vc-status-rt", id), styled).on_click(ranges, move |ix, w, cx| {
            cx.stop_propagation();
            match targets[ix].clone() {
                StatusClick::Link(label, url) => e.update(cx, |a, cx| crate::ui::modals::leave_link::click(a, &label, &url, w, cx)),
                StatusClick::Spoiler(sp) => e.update(cx, |a, cx| {
                    a.revealed.insert((channel, sp));
                    cx.notify();
                }),
            }
        }))
        .into_any_element()
    };
    let mut row = div().flex().items_center().min_w_0().overflow_hidden().whitespace_nowrap();
    let mut at = 0;
    for (r, tok) in crate::richtext::emoji_ranges(text) {
        if r.start < at {
            continue;
        }
        if r.start > at {
            row = row.child(segment(at..r.start, false));
        }
        let hidden = inline
            .spans
            .iter()
            .find(|s| s.spoiler.is_some() && s.range.start <= r.start && r.end <= s.range.end && !revealed(s.spoiler))
            .and_then(|s| s.spoiler);
        let size = font_px * 1.375;
        row = row.child(match hidden {
            Some(sp) => {
                let e = entity.clone();
                div()
                    .id(("vc-status-spoiler-emoji", channel.0.wrapping_mul(31).wrapping_add(r.start as u64)))
                    .flex_none()
                    .size(px(size))
                    .bg(crate::theme::c(crate::theme::tok(crate::theme::generated::idx::SPOILER_HIDDEN_BACKGROUND)))
                    .cursor_pointer()
                    .on_click(move |_, _, cx| {
                        cx.stop_propagation();
                        e.update(cx, |a, cx| {
                            a.revealed.insert((channel, sp));
                            cx.notify();
                        });
                    })
                    .into_any_element()
            }
            None => div().flex_none().child(crate::media::emoji::emoji_element(&tok, size)).into_any_element(),
        });
        at = r.end;
    }
    if at < text.len() {
        row = row.child(segment(at..text.len(), true));
    }
    row.into_any_element()
}

pub fn status_wrapped(text: SharedString, tips: bool) -> AnyElement {
    let ranges = crate::richtext::emoji_ranges(&text);
    if ranges.is_empty() {
        return text.into_any_element();
    }
    let zoom = crate::theme::zoom();
    let emoji_only = ranges.len() == 1
        && text[..ranges[0].0.start].trim().is_empty()
        && text[ranges[0].0.end..].trim().is_empty();
    if emoji_only {
        let e = div().flex_none().child(crate::media::emoji::emoji_element(&ranges[0].1, 32. * zoom));
        return div().flex().items_center().justify_center().child(tipped(e, &ranges[0].1, 300, tips)).into_any_element();
    }
    let mut row = div().flex().flex_wrap().items_center();
    let mut at = 0;
    let words = |row: gpui::Div, r: std::ops::Range<usize>| {
        crate::ui::chat::message_ext::words(&text, r)
            .into_iter()
            .fold(row, |row, w| row.child(div().flex_none().whitespace_nowrap().child(SharedString::from(text[w].to_string()))))
    };
    for (r, tok) in &ranges {
        row = words(row, at..r.start);
        let e = div().flex_none().mr(gpui::px(4. * zoom)).child(crate::media::emoji::emoji_element(tok, 16. * zoom));
        row = row.child(tipped(e, tok, 300, tips));
        at = r.end;
    }
    words(row, at..text.len()).into_any_element()
}

pub fn rich_static(t: &crate::richtext::RichText, font_px: f32, emoji_px: f32) -> AnyElement {
    use gpui::StyledText;
    let zoom = crate::theme::zoom();
    let words = |mut row: gpui::Div, range: std::ops::Range<usize>| -> gpui::Div {
        let mut start = range.start;
        for (i, piece) in t.text[range.clone()].split('\n').enumerate() {
            let r = start..start + piece.len();
            if i > 0 {
                row = row.child(div().w_full().h_0());
            }
            for w in crate::ui::chat::message_ext::words(&t.text, r.clone()) {
                let runs = crate::ui::chat::message_ext::slice_runs(&t.runs, w.clone());
                let text: SharedString = t.text[w].to_owned().into();
                row = row.child(div().flex_none().max_w_full().child(StyledText::new(text).with_runs(runs)));
            }
            start = r.end + 1;
        }
        row
    };
    let mut row = div().flex().flex_wrap().items_center().min_w_0().text_size(crate::theme::fz(font_px));
    let mut last = 0;
    for (r, token) in &t.emoji {
        if r.start < last || crate::richtext::channel_icon_name(token).is_some() {
            continue;
        }
        if let Some(icon) = crate::richtext::parse_link_token(token) {
            row = words(row, last..r.start);
            let fg = crate::ui::chat::message_ext::runs_fg_at(&t.runs, r.end);
            row = row.child(div().flex_none().h(crate::theme::fz(font_px * 1.375)).flex().items_center().child(crate::ui::chat::message_ext::link_icon(&icon, font_px, fg)));
            last = r.end;
            continue;
        }
        row = words(row, last..r.start);
        row = row.child(div().flex_none().mx(gpui::px(zoom)).child(crate::media::emoji::emoji_element(token, emoji_px * zoom * crate::theme::font_scale())));
        last = r.end;
    }
    words(row, last..t.text.len()).into_any_element()
}

pub fn inline_markdown(app: &crate::app::PhoenixApp, src: &str, base: gpui::Hsla, weight: gpui::FontWeight, font_px: f32, custom: bool) -> AnyElement {
    let mut t = inline_rich(app, src, base, false, weight);
    if !custom {
        drop_custom(&mut t);
    }
    if t.emoji.is_empty() && t.runs.len() <= 1 {
        return div().child(t.text).into_any_element();
    }
    rich_static(&t, font_px, font_px * 1.375)
}

pub fn inline_rich(app: &crate::app::PhoenixApp, src: &str, base: gpui::Hsla, links: bool, weight: gpui::FontWeight) -> crate::richtext::RichText {
    inline_rich_with(src, &app.resolver(), base, links, weight)
}
