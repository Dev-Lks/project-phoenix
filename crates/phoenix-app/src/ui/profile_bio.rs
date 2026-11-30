use gpui::{div, prelude::*, Div, Hsla, InteractiveText, SharedString, StyledText, TextRun};

use crate::{
    markdown::{parse_inline, NoResolve},
    richtext::{rich_inline, ClickTarget, RichText},
    theme::{c, generated::idx, tok, z},
};

pub const MAX_VISIBLE_BADGES: usize = 6;

pub fn split_badges<T>(badges: &[T], bot: bool) -> (&[T], usize) {
    if bot || badges.len() <= MAX_VISIBLE_BADGES {
        return (badges, 0);
    }
    (&badges[..MAX_VISIBLE_BADGES], badges.len() - MAX_VISIBLE_BADGES)
}

pub fn overflow_slot(n: usize) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .h(z(20.))
        .min_w(z(20.))
        .px(z(2.))
        .text_size(z(14.))
        .line_height(z(18.))
        .text_color(c(tok(idx::TEXT_DEFAULT)))
        .child(format!("+{n}"))
}

pub(crate) fn slice_runs(runs: &[TextRun], range: std::ops::Range<usize>) -> Vec<TextRun> {
    let mut out = Vec::new();
    let mut pos = 0;
    for r in runs {
        let (s, e) = (pos, pos + r.len);
        pos = e;
        let (a, b) = (s.max(range.start), e.min(range.end));
        if a < b {
            let mut n = r.clone();
            n.len = b - a;
            out.push(n);
        }
    }
    out
}

fn whole_rich(bio: &str, color: Hsla) -> RichText {
    let mut n = 0;
    rich_inline(&parse_inline(bio.trim_end(), &NoResolve, &mut n), &|_| true, color)
}

fn shift(r: &std::ops::Range<usize>, range: &std::ops::Range<usize>) -> Option<std::ops::Range<usize>> {
    (r.start >= range.start && r.end <= range.end).then(|| r.start - range.start..r.end - range.start)
}

fn sub_rich(t: &RichText, range: std::ops::Range<usize>) -> RichText {
    let text = t.text[range.clone()].to_owned();
    let runs = slice_runs(&t.runs, range.clone());
    let mut click_ranges = Vec::new();
    let mut click_targets = Vec::new();
    for (cr, tg) in t.click_ranges.iter().zip(&t.click_targets) {
        if let Some(r) = shift(cr, &range) {
            click_ranges.push(r);
            click_targets.push(tg.clone());
        }
    }
    let emoji = t.emoji.iter().filter_map(|(r, tok)| shift(r, &range).map(|r| (r, tok.clone()))).collect();
    RichText { text: text.into(), runs, click_ranges, click_targets, emoji }
}

pub fn is_rtl_char(ch: char) -> bool {
    matches!(ch as u32, 0x0590..=0x08FF | 0xFB1D..=0xFDFF | 0xFE70..=0xFEFF | 0x10800..=0x10FFF | 0x1E800..=0x1EFFF)
}

pub fn paragraph_rtl(text: &str) -> bool {
    text.chars().find(|ch| is_rtl_char(*ch) || ch.is_alphabetic()).is_some_and(is_rtl_char)
}

fn line_ranges(text: &str) -> Vec<std::ops::Range<usize>> {
    let mut out = Vec::new();
    let mut start = 0;
    for (i, ch) in text.char_indices() {
        if ch == '\n' {
            out.push(start..i);
            start = i + 1;
        }
    }
    out.push(start..text.len());
    out
}

fn text_el(id: u64, t: &RichText, range: std::ops::Range<usize>) -> gpui::AnyElement {
    let styled = StyledText::new(SharedString::from(t.text[range.clone()].to_owned())).with_runs(slice_runs(&t.runs, range.clone()));
    let mut ranges = Vec::new();
    let mut urls = Vec::new();
    for (cr, tg) in t.click_ranges.iter().zip(&t.click_targets) {
        if let ClickTarget::Link(u) = tg
            && cr.start >= range.start
            && cr.end <= range.end
        {
            ranges.push(cr.start - range.start..cr.end - range.start);
            urls.push(u.clone());
        }
    }
    if ranges.is_empty() {
        return styled.into_any_element();
    }
    InteractiveText::new(("profile-bio", id), styled).on_click(ranges, move |ix, _w, cx| cx.open_url(&urls[ix])).into_any_element()
}

fn line_el(id: u64, t: &RichText) -> Div {
    let size = 19.25;
    let rtl = paragraph_rtl(&t.text);
    let mut items: Vec<(std::ops::Range<usize>, gpui::AnyElement)> = Vec::new();
    let mut last = 0;
    let mut k = 0u64;
    let mut push = |items: &mut Vec<(std::ops::Range<usize>, gpui::AnyElement)>, range: std::ops::Range<usize>| {
        for r in words(&t.text, range) {
            items.push((r.clone(), div().flex_none().h(z(18.)).child(text_el(id << 12 | k, t, r)).into_any_element()));
            k += 1;
        }
    };
    for (r, token) in &t.emoji {
        if last < r.start {
            push(&mut items, last..r.start);
        }
        items.push((
            r.clone(),
            div()
                .flex_none()
                .ml(z(1.4))
                .mr(z(0.7))
                .size(z(size))
                .overflow_hidden()
                .child(crate::media::emoji::emoji_element(token, size * crate::theme::zoom()))
                .into_any_element(),
        ));
        last = r.end;
    }
    if last < t.text.len() {
        push(&mut items, last..t.text.len());
    }
    let row = div().flex().flex_wrap().min_w_0().items_end().when(rtl, |d| d.flex_row_reverse());
    let (ranges, els): (Vec<_>, Vec<_>) = items.into_iter().unzip();
    let neutral: Vec<std::ops::Range<usize>> = t.emoji.iter().map(|(r, _)| r.clone()).collect();
    let levels = crate::ui::bidi::item_levels(&t.text, &ranges, &neutral, rtl);
    let base = || div().flex_wrap().items_end();
    row.children(crate::ui::bidi::nest(levels.into_iter().zip(els).collect(), u8::from(rtl), &base))
}

fn words(text: &str, range: std::ops::Range<usize>) -> Vec<std::ops::Range<usize>> {
    let mut out = Vec::new();
    let mut start = range.start;
    let mut in_space = false;
    for (i, ch) in text[range.clone()].char_indices() {
        let i = range.start + i;
        if ch.is_whitespace() {
            in_space = true;
        } else if in_space {
            out.push(start..i);
            start = i;
            in_space = false;
        }
    }
    if start < range.end {
        out.push(start..range.end);
    }
    out
}

fn plain_el(id: u64, t: &RichText) -> Div {
    if t.text.is_empty() {
        return div().flex_none().h(z(18.));
    }
    if !t.emoji.is_empty() {
        return line_el(id, t);
    }
    div().w_full().when(paragraph_rtl(&t.text), |d| d.text_right()).child(text_el(id, t, 0..t.text.len()))
}

pub fn bio(bio: &str, clamp: bool, color: Hsla) -> Div {
    let id = {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        bio.hash(&mut h);
        h.finish() >> 16
    };
    let whole = whole_rich(bio, color);
    let lines = line_ranges(&whole.text);
    let mut col = div().flex().flex_col().min_w_0().text_size(z(14.)).line_height(z(18.)).text_color(color);
    for (n, r) in lines.into_iter().enumerate() {
        col = col.child(plain_el(id ^ n as u64, &sub_rich(&whole, r)).flex_none());
    }
    if clamp {
        col = col.max_h(z(54.)).overflow_hidden();
    }
    col
}

pub fn bio_is_long(bio: &str) -> bool {
    let lines = bio.trim_end().lines().count();
    lines > 3 || (lines == 1 && bio.chars().count() > 120)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn six_then_overflow() {
        let b: Vec<u8> = (0..9).collect();
        assert_eq!(split_badges(&b, false), (&b[..6], 3));
        assert_eq!(split_badges(&b, true), (&b[..], 0));
        assert_eq!(split_badges(&b[..6], false).1, 0);
    }

    #[test]
    fn words_keep_spaces() {
        let t = "ab  c d";
        let w: Vec<&str> = words(t, 0..t.len()).into_iter().map(|r| &t[r]).collect();
        assert_eq!(w, ["ab  ", "c ", "d"]);
        assert_eq!(words(t, 4..7), [4..6, 6..7]);
    }

    #[test]
    fn bold_spans_lines_and_rtl_is_per_paragraph() {
        let t = whole_rich("**\u{627}\u{641}\u{636}\u{644} \u{628}\u{648}\u{62a}.\n Bot Drox Support**", gpui::black());
        assert!(!t.text.contains('*'));
        let lines = line_ranges(&t.text);
        assert_eq!(lines.len(), 2);
        assert!(paragraph_rtl(&t.text[lines[0].clone()]));
        assert!(!paragraph_rtl(&t.text[lines[1].clone()]));
        let second = sub_rich(&t, lines[1].clone());
        assert_eq!(second.text.as_ref(), " Bot Drox Support");
        assert!(second.runs.iter().all(|r| r.font.weight == gpui::FontWeight::BOLD));
        assert_eq!(second.runs.iter().map(|r| r.len).sum::<usize>(), second.text.len());
        assert!(!paragraph_rtl("123 abc"));
        assert!(!paragraph_rtl(""));
    }

    #[test]
    fn bio_markdown_runs() {
        let t = whole_rich("**bold** *it* __u__ ~~s~~ `c` 😀", gpui::black());
        assert_eq!(t.text.as_ref(), "bold it u s c 😀");
        assert_eq!(t.emoji.len(), 1);
        assert!(t.runs.iter().any(|r| r.font.weight == gpui::FontWeight::BOLD));
        assert!(t.runs.iter().any(|r| r.underline.is_some()));
        assert!(t.runs.iter().any(|r| r.strikethrough.is_some()));
    }
}
