#[derive(Clone, Debug, Default, PartialEq)]
pub struct ProfilePatch {
    pub display_name: Option<String>,
    pub pronouns: Option<String>,
    pub bio: Option<String>,
    pub avatar: Option<Option<String>>,
    pub banner: Option<Option<String>>,
    pub theme_colors: Option<(u32, u32)>,
}

impl ProfilePatch {
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}
