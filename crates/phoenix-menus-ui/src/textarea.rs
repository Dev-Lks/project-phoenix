#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextareaEntry {
    Suggestions,
    SendButton,
    Correction(usize),
    AddToDictionary,
    RemoveFromDictionary,
    Spellcheck,
    Languages,
    Cut,
    Copy,
    Paste,
    PastePlain,
    Separator,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SpellMenu {
    pub corrections: usize,
    pub misspelled: bool,
    pub learned: bool,
}

pub fn textarea_layout(
    commands: bool,
    send_button: bool,
    spell: SpellMenu,
    spellcheck_on: bool,
    selection: bool,
) -> Vec<TextareaEntry> {
    use TextareaEntry as T;
    let mut out = Vec::new();
    if commands {
        out.push(T::Suggestions);
    }
    if send_button {
        out.push(T::SendButton);
    }
    if spell.corrections > 0 {
        out.push(T::Separator);
        out.extend((0..spell.corrections).map(T::Correction));
    }
    out.push(T::Separator);
    if spell.misspelled {
        out.push(T::AddToDictionary);
    } else if spell.learned {
        out.push(T::RemoveFromDictionary);
    }
    out.push(T::Spellcheck);
    if spellcheck_on {
        out.push(T::Languages);
    }
    out.push(T::Separator);
    if selection {
        out.push(T::Cut);
        out.push(T::Copy);
    }
    out.push(T::Paste);
    out.push(T::PastePlain);
    out
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SpellTarget {
    pub word: Option<(std::ops::Range<usize>, String)>,
    pub corrections: Vec<String>,
    pub learned: Option<String>,
}

pub fn cut_keys() -> &'static str {
    if cfg!(target_os = "macos") {
        "⌘X"
    } else {
        "Ctrl+X"
    }
}

pub fn copy_keys() -> &'static str {
    if cfg!(target_os = "macos") {
        "⌘C"
    } else {
        "Ctrl+C"
    }
}

pub fn paste_keys() -> &'static str {
    if cfg!(target_os = "macos") {
        "⌘V"
    } else {
        "Ctrl+V"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn textarea_menu_follows_the_client_order() {
        use TextareaEntry as T;
        assert_eq!(
            textarea_layout(true, true, SpellMenu::default(), true, true),
            vec![
                T::Suggestions,
                T::SendButton,
                T::Separator,
                T::Spellcheck,
                T::Languages,
                T::Separator,
                T::Cut,
                T::Copy,
                T::Paste,
                T::PastePlain
            ]
        );
        assert_eq!(
            textarea_layout(false, false, SpellMenu::default(), false, false),
            vec![
                T::Separator,
                T::Spellcheck,
                T::Separator,
                T::Paste,
                T::PastePlain
            ]
        );
        let typo = SpellMenu {
            corrections: 2,
            misspelled: true,
            learned: false,
        };
        assert_eq!(
            textarea_layout(true, false, typo, true, false),
            vec![
                T::Suggestions,
                T::Separator,
                T::Correction(0),
                T::Correction(1),
                T::Separator,
                T::AddToDictionary,
                T::Spellcheck,
                T::Languages,
                T::Separator,
                T::Paste,
                T::PastePlain
            ]
        );
        let learned = SpellMenu {
            corrections: 0,
            misspelled: false,
            learned: true,
        };
        assert_eq!(
            textarea_layout(false, false, learned, true, false),
            vec![
                T::Separator,
                T::RemoveFromDictionary,
                T::Spellcheck,
                T::Languages,
                T::Separator,
                T::Paste,
                T::PastePlain
            ]
        );
        let unsure = SpellMenu {
            corrections: 0,
            misspelled: true,
            learned: true,
        };
        assert_eq!(
            textarea_layout(false, false, unsure, false, false),
            vec![
                T::Separator,
                T::AddToDictionary,
                T::Spellcheck,
                T::Separator,
                T::Paste,
                T::PastePlain
            ]
        );
    }
}
