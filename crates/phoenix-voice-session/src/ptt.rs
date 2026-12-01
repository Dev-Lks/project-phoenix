pub fn label(keystroke: &str) -> String {
    keystroke
        .split('-')
        .filter(|p| !p.is_empty())
        .map(|p| match p {
            "cmd" | "super" | "platform" => "META".to_string(),
            "grave" => "`".to_string(),
            k => k.to_uppercase(),
        })
        .collect::<Vec<_>>()
        .join(" + ")
}

pub fn base_key(binding: &str) -> &str {
    binding.rsplit('-').next().unwrap_or(binding)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_and_base_keys() {
        assert_eq!(label("ctrl-shift-a"), "CTRL + SHIFT + A");
        assert_eq!(label("grave"), "`");
        assert_eq!(base_key("ctrl-shift-a"), "a");
    }
}
