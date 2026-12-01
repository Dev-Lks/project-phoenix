pub mod call;
pub mod dave_key;
pub mod prefs;
pub mod priority;
pub mod roster;
pub mod soundboard;
pub mod start_time;
pub mod stream;
pub mod ptt;

pub use phoenix_voice::connection::ConnStats;

use crate::model::Id;
pub use phoenix_backend::types::voice::{MediaFailure, PING_HISTORY, Quality, StatusKind, StreamSource, StreamUiEvent, VoiceControl, VoiceStatus, VoiceUi, VoiceUiEvent};

pub fn on_join_clicked(app: &mut crate::app::PhoenixApp, channel: Option<Id>) {
    app.voice.apply(VoiceUiEvent::Status(if channel.is_some() { VoiceStatus::AwaitingEndpoint } else { VoiceStatus::Idle }));
    crate::sounds::watch::on_join_requested(channel);
}

pub fn sync_self_state(app: &crate::app::PhoenixApp) {
    drop(app.backend.voice_control(VoiceControl::SetMute(app.vc.mic_muted || app.vc.deafened)));
    drop(app.backend.voice_control(VoiceControl::SetDeaf(app.vc.deafened)));
    let (m, d) = (app.vc.mic_muted, app.vc.deafened);
    prefs::update(|p| (p.self_mute, p.self_deaf) = (m, d), true);
    crate::sounds::watch::on_self_toggle(app);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_labels_follow_the_client() {
        assert_eq!(VoiceStatus::Connected.label(false), ("voice.connected", StatusKind::Connected));
        assert_eq!(VoiceStatus::Connected.label(true), ("voice.video_connected", StatusKind::Connected));
        assert_eq!(VoiceStatus::AwaitingEndpoint.label(false).0, "voice.waiting_server");
        assert_eq!(VoiceStatus::Connecting.label(false), ("voice.rtc_connecting", StatusKind::Connecting));
        assert_eq!(VoiceStatus::Idle.label(false), ("voice.disconnected", StatusKind::Error));
        assert_eq!(VoiceStatus::from_disconnect("timed out: ip discovery"), VoiceStatus::NoRoute);
        assert_eq!(VoiceStatus::from_disconnect("gateway closed (code Some(4006)): session"), VoiceStatus::Failed);
        assert_eq!(VoiceStatus::Failed.label(false), ("voice.rtc_disconnected", StatusKind::Error));
    }

    #[test]
    fn ui_state_follows_events() {
        let mut v = VoiceUi::default();
        v.apply(VoiceUiEvent::Status(VoiceStatus::Connected));
        v.apply(VoiceUiEvent::Ping(42));
        v.apply(VoiceUiEvent::Speaking { user: Id(5), speaking: true });
        assert!(v.is_speaking(Id(5)));
        assert_eq!(v.quality(), Quality::Good);
        v.apply(VoiceUiEvent::Speaking { user: Id(5), speaking: false });
        assert!(!v.is_speaking(Id(5)));
        v.apply(VoiceUiEvent::Speaking { user: Id(6), speaking: true });
        v.apply(VoiceUiEvent::Status(VoiceStatus::Idle));
        assert!(v.speaking.is_empty() && v.ping_ms.is_none());
        for p in 0..50 {
            v.apply(VoiceUiEvent::Ping(p));
        }
        assert_eq!(v.ping_history.len(), PING_HISTORY);
        assert_eq!(v.average_ping(), Some((10..50).sum::<u32>() / 40));
        v.apply(VoiceUiEvent::Stats(ConnStats { packets_received: 90, packets_lost: 10, ..Default::default() }));
        assert!((v.inbound_loss_pct() - 10.).abs() < 0.01);
    }
}
