pub enum Group<'a> {
    Role(&'a str),
    Online,
    Offline,
}

pub fn group_title(group: Group) -> String {
    match group {
        Group::Role(name) => name.to_owned(),
        Group::Online => phoenix_i18n::t!("status.online").to_string(),
        Group::Offline => phoenix_i18n::t!("status.offline").to_string(),
    }
}

pub fn row_dimmed(offline: bool, is_me: bool) -> bool {
    offline && !is_me
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_group_titles_keep_the_client_case() {
        assert_eq!(group_title(Group::Offline), phoenix_i18n::t!("status.offline").to_string());
        assert_eq!(group_title(Group::Online), phoenix_i18n::t!("status.online").to_string());
        assert_eq!(group_title(Group::Role("Modérateurs")), "Modérateurs");
    }

    #[test]
    fn own_row_stays_opaque_while_invisible() {
        assert!(!row_dimmed(true, true));
        assert!(row_dimmed(true, false));
        assert!(!row_dimmed(false, false));
    }
}
