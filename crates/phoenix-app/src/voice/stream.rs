pub use phoenix_backend::types::stream::*;

pub fn preview_jpeg(width: u32, height: u32, rgba: &[u8]) -> Option<String> {
    use base64::Engine;
    let img = image::RgbaImage::from_raw(width, height, rgba.to_vec())?;
    let scale = (PREVIEW_MAX.0 as f32 / width as f32).min(PREVIEW_MAX.1 as f32 / height as f32);
    let (w, h) = (((width as f32 * scale).round() as u32).max(1), ((height as f32 * scale).round() as u32).max(1));
    let small = image::imageops::resize(&img, w, h, image::imageops::FilterType::Triangle);
    let rgb = image::DynamicImage::ImageRgba8(small).to_rgb8();
    let mut out = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 92).encode_image(&rgb).ok()?;
    Some(format!("data:image/jpeg;base64,{}", base64::engine::general_purpose::STANDARD.encode(out)))
}

#[cfg(test)]
mod tests {
    #[test]
    fn notify_friends_only_for_small_servers() {
        assert!(super::notify_option_shown(false, None));
        assert!(super::notify_option_shown(true, None));
        assert!(!super::notify_option_shown(true, Some(30)));
        assert!(super::notify_option_shown(true, Some(31)));
        assert!(super::notify_option_shown(true, Some(50)));
        assert!(!super::notify_option_shown(true, Some(51)));
    }

    use super::*;

    #[test]
    fn presets_follow_the_client_table() {
        let free = Perks::default();
        let nitro = Perks { nitro: true, guild_tier: 0 };
        assert_eq!(resolve(Quality::default(), free), (720, 30));
        assert_eq!(resolve(Quality::default(), nitro), (1440, 60));
        assert_eq!(resolve(Quality { preset: Preset::Video, ..Default::default() }, Perks { nitro: false, guild_tier: 1 }), (720, 60));
        assert_eq!(resolve(Quality { preset: Preset::Documents, ..Default::default() }, nitro), (0, 15));
        assert_eq!(resolve(Quality { preset: Preset::Documents, ..Default::default() }, free), (0, 5));
        assert_eq!(resolve(Quality { preset: Preset::Custom, resolution: 1080, fps: 60, sound: true }, nitro), (1080, 60));
        assert_eq!(resolve(Quality { preset: Preset::Custom, resolution: 1080, fps: 60, sound: true }, free), (720, 30));
        assert!(!allowed(free, 1080, 30, false));
        assert!(allowed(Perks { nitro: false, guild_tier: 2 }, 1080, 30, false));
    }

    #[test]
    fn stream_keys_round_trip() {
        assert_eq!(key(Some(1), 2, 3), "guild:1:2:3");
        assert_eq!(parse_key("guild:1:2:3"), Some(Key { guild: Some(1), channel: 2, owner: 3 }));
        assert_eq!(parse_key("call:2:3"), Some(Key { guild: None, channel: 2, owner: 3 }));
        assert_eq!(parse_key("nope"), None);
    }

    #[test]
    fn frame_sizes_keep_the_source_aspect() {
        assert_eq!(frame_size(720, Some((1920, 1080))), (1280, 720));
        assert_eq!(frame_size(0, Some((2560, 1440))), (2560, 1440));
        assert_eq!(frame_size(1080, None), (1920, 1080));
    }

    #[test]
    fn camera_sources_drop_screen_share_and_source_resolution() {
        let q = for_camera(Quality { preset: Preset::Documents, resolution: 0, fps: 15, sound: true });
        assert_eq!((q.preset, q.resolution, q.fps), (Preset::Video, 720, 15));
        let custom = Quality { preset: Preset::Custom, resolution: 1080, fps: 60, sound: false };
        assert_eq!(for_camera(custom), custom);
    }

    #[test]
    fn bitrate_follows_set_desktop_encoding_options() {
        assert_eq!(bitrate(720, 30), 3_500_000);
        assert_eq!(bitrate(480, 15), 3_500_000);
        assert_eq!(bitrate(0, 5), 3_500_000);
        assert_eq!(bitrate(0, 15), 9_000_000);
        assert_eq!(bitrate(720, 60), 9_000_000);
        assert_eq!(bitrate(1080, 30), 9_000_000);
        assert_eq!(bitrate(1440, 60), 9_000_000);
    }

    #[test]
    fn preview_is_a_small_jpeg() {
        let rgba = vec![200u8; 64 * 36 * 4];
        let url = preview_jpeg(64, 36, &rgba).unwrap();
        assert!(url.starts_with("data:image/jpeg;base64,"));
        assert!(is_black(&[0, 0, 0, 255, 0, 0, 0, 255]));
        assert!(!is_black(&rgba));
    }
}
