#[derive(Clone)]
pub struct Source {
    pub title: String,
    #[cfg(windows)]
    pub target: phoenix_voice::media::desktop::Target,
}
