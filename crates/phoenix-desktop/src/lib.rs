#[cfg(target_os = "linux")]
pub mod activation;
pub mod autostart;
pub mod deeplink;
pub mod diagnostics;
pub mod host;
pub mod keymap;
pub mod local_update;
pub mod notify;
pub mod sound_assets;
pub mod shortcuts;
pub mod sounds;
pub mod splash;
#[cfg(target_os = "linux")]
pub mod tray;
pub mod tts;
pub mod updater;

pub const WINDOW_ICON_PNG: &[u8] = include_bytes!("../../../packaging/icons/discord-phoenix.png");
