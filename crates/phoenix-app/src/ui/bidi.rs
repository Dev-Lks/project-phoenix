use std::ops::Range;

use gpui::{AnyElement, Div, IntoElement, ParentElement, Styled};
use unicode_bidi::{BidiInfo, Level};

pub fn has_rtl(text: &str) -> bool {
    text.chars().any(crate::ui::profile_bio::is_rtl_char)
}

pub fn item_levels(text: &str, items: &[Range<usize>], neutral: &[Range<usize>], rtl_base: bool) -> Vec<u8> {
    let mut bytes = text.as_bytes().to_vec();
    for r in neutral {
        for b in bytes.get_mut(r.clone()).into_iter().flatten() {
            *b = b'!';
        }
    }
    let masked = String::from_utf8(bytes).unwrap_or_else(|_| text.to_owned());
    let base = if rtl_base { Level::rtl() } else { Level::ltr() };
    let info = BidiInfo::new(&masked, Some(base));
    items
        .iter()
        .map(|r| {
            let at = masked
                .get(r.clone())
                .and_then(|s| s.char_indices().find(|(_, ch)| !ch.is_whitespace()).map(|(i, _)| r.start + i))
                .unwrap_or(r.start);
            info.levels.get(at).map_or(base.number(), Level::number)
        })
        .collect()
}

pub fn nest(items: Vec<(u8, AnyElement)>, level: u8, inner: &dyn Fn() -> Div) -> Vec<AnyElement> {
    let mut out = Vec::new();
    let mut buf = Vec::new();
    for (l, el) in items {
        if l > level {
            buf.push((l, el));
        } else {
            flush(&mut buf, &mut out, level, inner);
            out.push(el);
        }
    }
    flush(&mut buf, &mut out, level, inner);
    out
}

fn flush(buf: &mut Vec<(u8, AnyElement)>, out: &mut Vec<AnyElement>, level: u8, inner: &dyn Fn() -> Div) {
    if buf.is_empty() {
        return;
    }
    let next = level + 1;
    let children = nest(std::mem::take(buf), next, inner);
    let d = inner().flex().max_w_full().min_w_0();
    let d = if next % 2 == 1 { d.flex_row_reverse().justify_end() } else { d };
    out.push(d.children(children).into_any_element());
}

pub enum Piece {
    Item(Range<usize>, AnyElement),
    Break(AnyElement),
}

#[derive(Default)]
pub struct Pieces(Vec<Piece>);

impl Pieces {
    pub fn item(mut self, r: Range<usize>, el: impl IntoElement) -> Self {
        self.0.push(Piece::Item(r, el.into_any_element()));
        self
    }

    pub fn brk(mut self, el: impl IntoElement) -> Self {
        self.0.push(Piece::Break(el.into_any_element()));
        self
    }

    pub fn into_row(self, text: &str, neutral: &[Range<usize>], row: Div, inner: &dyn Fn() -> Div) -> Div {
        if !has_rtl(text) {
            return row.children(self.0.into_iter().map(|p| match p {
                Piece::Item(_, e) | Piece::Break(e) => e,
            }));
        }
        let mut row = row;
        let mut line: Vec<(Range<usize>, AnyElement)> = Vec::new();
        let emit = |row: Div, line: &mut Vec<(Range<usize>, AnyElement)>| -> Div {
            if line.is_empty() {
                return row;
            }
            let (ranges, els): (Vec<_>, Vec<_>) = std::mem::take(line).into_iter().unzip();
            let levels = item_levels(text, &ranges, neutral, false);
            row.children(nest(levels.into_iter().zip(els).collect(), 0, inner))
        };
        for p in self.0 {
            match p {
                Piece::Item(r, e) => line.push((r, e)),
                Piece::Break(e) => {
                    row = emit(row, &mut line).child(e);
                }
            }
        }
        emit(row, &mut line)
    }
}

#[cfg(test)]
fn visual_order(levels: &[u8]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..levels.len()).collect();
    let Some(&max) = levels.iter().max() else { return order };
    let min_odd = levels.iter().copied().filter(|l| l % 2 == 1).min().unwrap_or(max + 1);
    let mut lvl = max;
    while lvl >= min_odd && lvl > 0 {
        let mut i = 0;
        while i < order.len() {
            if levels[order[i]] >= lvl {
                let start = i;
                while i < order.len() && levels[order[i]] >= lvl {
                    i += 1;
                }
                order[start..i].reverse();
            } else {
                i += 1;
            }
        }
        lvl -= 1;
    }
    order
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(text: &str) -> Vec<Range<usize>> {
        crate::ui::chat::message_ext::words(text, 0..text.len())
    }

    #[test]
    fn latin_text_stays_level_zero() {
        let t = "hello 😀 world";
        assert!(!has_rtl(t));
        assert!(item_levels(t, &words(t), &[], false).iter().all(|l| *l == 0));
    }

    #[test]
    fn arabic_words_read_right_to_left_with_emoji_after() {
        let t = "مرحبا بكم 😀";
        let ws = words(t);
        let e = t.find('😀').unwrap();
        let levels = item_levels(t, &ws, std::slice::from_ref(&(e..t.len())), false);
        assert_eq!(levels, vec![1, 1, 0]);
        assert_eq!(visual_order(&levels), vec![1, 0, 2]);
    }

    #[test]
    fn emoji_between_arabic_words_joins_the_rtl_run() {
        let t = "مرحبا 😀 بكم";
        let ws = words(t);
        let e = t.find('😀').unwrap();
        let levels = item_levels(t, &ws, std::slice::from_ref(&(e..e + '😀'.len_utf8())), false);
        assert_eq!(levels, vec![1, 1, 1]);
        assert_eq!(visual_order(&levels), vec![2, 1, 0]);
    }

    #[test]
    fn latin_inside_hebrew_keeps_its_order() {
        let t = "שלום Phoenix client עולם";
        let levels = item_levels(t, &words(t), &[], true);
        assert_eq!(levels, vec![1, 2, 2, 1]);
        assert_eq!(visual_order(&levels), vec![3, 1, 2, 0]);
    }

    #[test]
    fn latin_sentence_with_one_arabic_word() {
        let t = "say مرحبا to all";
        let levels = item_levels(t, &words(t), &[], false);
        assert_eq!(levels, vec![0, 1, 0, 0]);
        assert_eq!(visual_order(&levels), vec![0, 1, 2, 3]);
    }
}
