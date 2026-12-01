use std::cell::{Cell, RefCell};
use std::sync::{Mutex, OnceLock};

use gpui::{Context, KeyDownEvent, KeyUpEvent};

use crate::{
    app::PhoenixApp,
    model::Id,
    ui::settings::Page,
    voice::{VoiceControl, prefs::InputMode},
};

pub use phoenix_backend::types::keybind::{ACTIONS, Action, Keybind};

pub fn add(list: &mut Vec<Keybind>) -> u64 {
    let id = list.iter().map(|k| k.id + 1).max().unwrap_or(0);
    list.push(Keybind { id, action: Action::Unassigned, shortcut: String::new(), enabled: true, channel: None });
    id
}

pub fn edit(app: &mut PhoenixApp, id: u64, f: impl FnOnce(&mut Keybind), cx: &mut Context<PhoenixApp>) {
    crate::ui::settings::update_local(app, |p| {
        if let Some(k) = p.keybinds.iter_mut().find(|k| k.id == id) {
            f(k);
        }
    }, cx);
}

thread_local! {
    static RECORDING: Cell<Option<u64>> = const { Cell::new(None) };
    static HELD: RefCell<Vec<Keybind>> = const { RefCell::new(Vec::new()) };
}

pub fn recording() -> Option<u64> {
    RECORDING.with(Cell::get)
}

pub fn set_recording(id: Option<u64>) {
    RECORDING.with(|r| r.set(id));
}

pub fn portal_id(id: u64) -> String {
    format!("kb-{id}")
}

type Bound = Option<Vec<(String, String)>>;

fn portal() -> &'static Mutex<Bound> {
    static P: OnceLock<Mutex<Bound>> = OnceLock::new();
    P.get_or_init(|| Mutex::new(None))
}

pub fn set_portal(bound: Option<Vec<(String, String)>>) {
    if let Ok(mut p) = portal().lock() {
        *p = bound;
    }
}

pub fn portal_active() -> bool {
    portal().lock().is_ok_and(|p| p.is_some())
}

pub fn portal_trigger(id: u64) -> Option<Option<String>> {
    let p = portal().lock().ok()?;
    let list = p.as_ref()?;
    let key = portal_id(id);
    Some(list.iter().find(|(i, _)| *i == key).map(|(_, d)| d.clone()))
}

#[cfg(windows)]
fn windows_bound() -> &'static Mutex<Vec<(String, String)>> {
    static BOUND: OnceLock<Mutex<Vec<(String, String)>>> = OnceLock::new();
    BOUND.get_or_init(Mutex::default)
}

fn portal_bound(id: u64) -> bool {
    #[cfg(windows)]
    if windows_bound().lock().is_ok_and(|keys| keys.iter().any(|(key, _)| key == &portal_id(id))) {
        return true;
    }
    matches!(portal_trigger(id), Some(Some(_)))
}

type GlobalTx = futures::channel::mpsc::UnboundedSender<(u64, bool)>;

fn global_tx() -> &'static Mutex<Option<GlobalTx>> {
    static T: OnceLock<Mutex<Option<GlobalTx>>> = OnceLock::new();
    T.get_or_init(|| Mutex::new(None))
}

pub fn global_event(id: &str, down: bool) {
    let Some(n) = id.strip_prefix("kb-").and_then(|n| n.parse::<u64>().ok()) else { return };
    if let Ok(tx) = global_tx().lock()
        && let Some(tx) = tx.as_ref()
    {
        let _ = tx.unbounded_send((n, down));
    }
}

pub fn listen(cx: &mut Context<PhoenixApp>) {
    let Ok(mut slot) = global_tx().lock() else { return };
    if slot.is_some() {
        return;
    }
    let (tx, mut rx) = futures::channel::mpsc::unbounded::<(u64, bool)>();
    *slot = Some(tx);
    drop(slot);
    cx.spawn(async move |this, cx| {
        use futures::StreamExt;
        while let Some((id, down)) = rx.next().await {
            if this.update(cx, |app, cx| on_global(app, id, down, cx)).is_err() {
                break;
            }
        }
    })
    .detach();
}

pub fn global_list(list: &[Keybind]) -> Vec<(String, String, String)> {
    let mut out: Vec<(String, String, String)> = list
        .iter()
        .filter(|b| b.enabled && b.action != Action::Unassigned && !b.shortcut.is_empty())
        .map(|b| (portal_id(b.id), b.action.label().to_string(), b.shortcut.clone()))
        .collect();
    out.sort();
    out
}

fn available(app: &PhoenixApp, action: Action) -> bool {
    match action {
        Action::SaveClip => app.clips.active(),
        Action::ToggleOverlay => cfg!(windows)
            && app.screen == crate::app::Screen::Main
            && app.prefs.local.flag(crate::ui::game_overlay::ENABLED, false),
        _ => true,
    }
}

pub fn sync_global(app: &PhoenixApp) {
    if phoenix_api::rest::guard::agent_session() {
        return;
    }
    #[cfg(windows)]
    sync_windows(app);
    #[cfg(target_os = "linux")]
    sync_portal(app);
}

#[cfg(windows)]
fn sync_windows(app: &PhoenixApp) {
    thread_local! {
        static WORKER: RefCell<Option<phoenix_voice::win_hotkey::Worker>> = const { RefCell::new(None) };
        static LAST: RefCell<Vec<(String, String)>> = const { RefCell::new(Vec::new()) };
    }
    let keys: Vec<_> = app.prefs.local.keybinds.iter()
        .filter(|key| key.enabled && !key.shortcut.is_empty()
            && matches!(key.action, Action::SaveClip | Action::ToggleOverlay) && available(app, key.action))
        .map(|key| (portal_id(key.id), key.shortcut.clone())).collect();
    let changed = LAST.with(|last| *last.borrow() != keys);
    if !changed {
        return;
    }
    WORKER.with(|slot| {
        let mut worker = slot.borrow_mut();
        if worker.is_none() {
            *worker = phoenix_voice::win_hotkey::Worker::start(
                |id| global_event(id, false),
                |keys| {
                    if let Ok(mut bound) = windows_bound().lock() {
                        *bound = keys;
                    }
                },
            ).ok();
        }
        if worker.as_ref().is_some_and(|worker| worker.replace(keys.clone())) {
            LAST.with(|last| *last.borrow_mut() = keys);
        }
    });
}

#[cfg(target_os = "linux")]
fn sync_portal(app: &PhoenixApp) {
    thread_local! {
        static LAST: RefCell<Bound> = const { RefCell::new(None) };
    }
    if phoenix_api::rest::guard::agent_session() {
        return;
    }
    let list = global_list(&app.prefs.local.keybinds);
    let keys: Vec<(String, String)> = list.iter().map(|(i, _, k)| (i.clone(), k.clone())).collect();
    let changed = LAST.with(|l| {
        let mut l = l.borrow_mut();
        if l.as_ref() == Some(&keys) {
            return false;
        }
        *l = Some(keys);
        true
    });
    if changed {
        crate::voice::call::manager().apply_control(None, VoiceControl::SetGlobalKeybinds(list));
    }
}

fn on_global(app: &mut PhoenixApp, id: u64, down: bool, cx: &mut Context<PhoenixApp>) {
    if suspended(app) {
        return;
    }
    let Some(b) = app.prefs.local.keybinds.iter().find(|b| b.id == id && b.enabled).cloned() else { return };
    if b.action.hold() {
        hold(app, b.action, down);
    } else if !down {
        trigger(app, &b, cx);
    }
}

pub fn suspended(app: &PhoenixApp) -> bool {
    app.settings.as_ref().is_some_and(|s| matches!(s.page, Page::System | Page::Keybinds))
}

pub fn on_key_down(app: &mut PhoenixApp, ev: &KeyDownEvent, cx: &mut Context<PhoenixApp>) -> bool {
    if let Some(id) = recording() {
        set_recording(None);
        if ev.keystroke.key != "escape" {
            let k = crate::voice::ptt::stroke_string(&ev.keystroke);
            edit(app, id, |b| b.shortcut = k, cx);
        }
        cx.stop_propagation();
        cx.notify();
        return true;
    }
    if ev.is_held || suspended(app) {
        return false;
    }
    let stroke = crate::voice::ptt::stroke_string(&ev.keystroke);
    let hits: Vec<Keybind> = app.prefs.local.keybinds.iter().filter(|b| b.fires_on(&stroke) && available(app, b.action) && !portal_bound(b.id)).cloned().collect();
    for b in hits {
        if b.action.hold() {
            hold(app, b.action, true);
        }
        HELD.with(|h| h.borrow_mut().push(b));
    }
    false
}

pub fn on_key_up(app: &mut PhoenixApp, ev: &KeyUpEvent, cx: &mut Context<PhoenixApp>) {
    let released: Vec<Keybind> = HELD.with(|h| {
        let mut h = h.borrow_mut();
        let (out, keep): (Vec<Keybind>, Vec<Keybind>) = h.drain(..).partition(|b| crate::voice::ptt::base_key(&b.shortcut) == ev.keystroke.key);
        *h = keep;
        out
    });
    for b in released {
        if b.action.hold() {
            hold(app, b.action, false);
        } else {
            trigger(app, &b, cx);
        }
    }
}

fn hold(app: &PhoenixApp, a: Action, down: bool) {
    let mode = crate::voice::prefs::prefs().lock().input_mode;
    match a {
        Action::PushToTalk | Action::PushToTalkPriority if mode == InputMode::PushToTalk => {
            if a == Action::PushToTalkPriority {
                crate::voice::call::manager().apply_control(None, VoiceControl::SetPriority(down));
            }
            crate::voice::call::manager().apply_control(None, VoiceControl::SetPttPressed(down));
            crate::sounds::watch::on_ptt(app, down);
        }
        Action::VadPriority if mode == InputMode::VoiceActivity => {
            crate::voice::call::manager().apply_control(None, VoiceControl::SetPriority(down));
        }
        Action::PushToMute if mode == InputMode::VoiceActivity && app.vc.voice_channel.is_some() => {
            drop(app.backend.voice_control(VoiceControl::SetMute(down || app.vc.mic_muted || app.vc.deafened)));
        }
        _ => {}
    }
}

fn trigger(app: &mut PhoenixApp, b: &Keybind, cx: &mut Context<PhoenixApp>) {
    match b.action {
        Action::ToggleMute => {
            app.vc.mic_muted = !app.vc.mic_muted;
            crate::voice::sync_self_state(app);
        }
        Action::ToggleDeafen => {
            app.vc.deafened = !app.vc.deafened;
            crate::voice::sync_self_state(app);
        }
        Action::ToggleVoiceMode => crate::voice::prefs::update(
            |p| p.input_mode = if p.input_mode == InputMode::PushToTalk { InputMode::VoiceActivity } else { InputMode::PushToTalk },
            true,
        ),
        Action::ToggleStreamerMode => {
            let on = crate::streamer::enabled(&app.prefs.local);
            crate::ui::settings::update_local(app, |p| {
                p.ui.insert("streamer".into(), u64::from(!on));
            }, cx);
        }
        Action::ToggleVoiceChannelChat if app.vc.voice_channel.is_some() => {
            crate::ui::call_view::toggle_chat(app.vc.voice_channel.unwrap_or_default());
        }
        Action::ToggleCamera if app.vc.voice_channel.is_some() => {
            let on = !crate::ui::voice_panel::flags(app.store.me.id).video;
            crate::ui::camera_preview::set_camera(app, on, cx);
        }
        Action::NavigateBack => app.history_step(true, cx),
        Action::NavigateForward => app.history_step(false, cx),
        Action::SwitchToVoiceChannel => {
            if let Some(ch) = b.channel.map(Id).filter(|c| app.store.channels.contains_key(c) && app.vc.voice_channel != Some(*c)) {
                app.select_channel(ch, cx);
            }
        }
        Action::DisconnectFromVoiceChannel if app.vc.voice_channel.is_some() => app.join_voice(None, cx),
        Action::SaveClip if app.clips.active() => crate::clips::save(app, cx),
        Action::ToggleOverlay if app.screen == crate::app::Screen::Main => crate::ui::game_overlay::toggle(app, cx),
        _ => return,
    }
    cx.notify();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keybinds_roundtrip_and_ids_follow_the_client() {
        let mut list = Vec::new();
        assert_eq!(add(&mut list), 0);
        assert_eq!(add(&mut list), 1);
        assert_eq!(list[1].action, Action::Unassigned);
        assert!(list[1].enabled && list[1].shortcut.is_empty());
        list[0] = Keybind { id: 0, action: Action::SwitchToVoiceChannel, shortcut: "ctrl-shift-v".into(), enabled: false, channel: Some(42) };
        for k in &list {
            assert_eq!(Keybind::from_json(&k.to_json()).as_ref(), Some(k));
        }
        for a in ACTIONS {
            assert_eq!(Action::from_code(a.code()), *a);
        }
        assert_eq!(Action::from_code("TOGGLE_OVERLAY"), Action::ToggleOverlay);
    }

    #[test]
    fn global_list_keeps_live_bindings_and_routes_portal_ids() {
        let k = |id, action, shortcut: &str, enabled| Keybind { id, action, shortcut: shortcut.into(), enabled, channel: None };
        let list = vec![k(3, Action::ToggleMute, "ctrl-m", true), k(1, Action::Unassigned, "f9", true), k(2, Action::ToggleDeafen, "", true), k(4, Action::PushToMute, "f10", false), k(0, Action::PushToTalk, "f8", true)];
        let ids: Vec<String> = global_list(&list).into_iter().map(|(i, _, _)| i).collect();
        assert_eq!(ids, ["kb-0", "kb-3"]);
        set_portal(Some(vec![("kb-3".into(), "Ctrl+M".into())]));
        assert_eq!(portal_trigger(3), Some(Some("Ctrl+M".into())));
        assert_eq!(portal_trigger(0), Some(None));
        assert!(portal_bound(3) && !portal_bound(0));
        set_portal(None);
        assert_eq!(portal_trigger(3), None);
    }

    #[test]
    fn only_enabled_assigned_bindings_fire() {
        let mut k = Keybind { id: 0, action: Action::ToggleMute, shortcut: "ctrl-m".into(), enabled: true, channel: None };
        assert!(k.fires_on("ctrl-m"));
        assert!(!k.fires_on("m"));
        k.enabled = false;
        assert!(!k.fires_on("ctrl-m"));
        k.enabled = true;
        k.action = Action::Unassigned;
        assert!(!k.fires_on("ctrl-m"));
    }
}
