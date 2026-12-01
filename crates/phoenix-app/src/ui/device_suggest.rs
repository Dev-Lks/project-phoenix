use std::collections::BTreeMap;
use std::time::Duration;

use gpui::{AnyElement, Context, IntoElement, ParentElement, SharedString, Styled, div, prelude::*};

use crate::{
    app::PhoenixApp,
    theme::{c, generated::idx, tok, z},
    ui::{
        controls::{BtnKind, button, radio_option},
        modals::Modal,
    },
    voice::VoiceStatus,
};

pub const PREF: &str = "vo-suggest";
pub const IGNORE_PREFIX: &str = "vo-suggest-ignore:";
pub const POLL: Duration = Duration::from_secs(3);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeviceType {
    Input,
    Output,
    InputAndOutput,
}

#[derive(Clone, Debug, Default)]
pub struct Tracker {
    initialized: bool,
    inputs: Vec<String>,
    outputs: Vec<String>,
    last: BTreeMap<String, DeviceType>,
}

fn merge(prev: Option<DeviceType>, t: DeviceType) -> DeviceType {
    match (prev, t) {
        (Some(DeviceType::Input), DeviceType::Output) | (Some(DeviceType::Output), DeviceType::Input) => DeviceType::InputAndOutput,
        (Some(p), _) => p,
        (None, t) => t,
    }
}

impl Tracker {
    pub fn on_devices(&mut self, inputs: Vec<String>, outputs: Vec<String>, connected: bool) -> bool {
        if !self.initialized {
            self.inputs = inputs;
            self.outputs = outputs;
            self.initialized = true;
            return false;
        }
        let removed = self.inputs.iter().any(|d| !inputs.contains(d)) || self.outputs.iter().any(|d| !outputs.contains(d));
        if removed {
            self.last.clear();
        }
        if connected {
            for d in inputs.iter().filter(|d| !self.inputs.contains(d)) {
                let t = merge(self.last.get(d).copied(), DeviceType::Input);
                self.last.insert(d.clone(), t);
            }
            for d in outputs.iter().filter(|d| !self.outputs.contains(d)) {
                let t = merge(self.last.get(d).copied(), DeviceType::Output);
                self.last.insert(d.clone(), t);
            }
        }
        let changed = self.inputs != inputs || self.outputs != outputs;
        self.inputs = inputs;
        self.outputs = outputs;
        changed
    }

    pub fn clear(&mut self) {
        self.last.clear();
    }

    pub fn pick(&self, never: bool, ignored: &dyn Fn(&str) -> bool, current_in: Option<&str>, current_out: Option<&str>) -> Option<(String, DeviceType)> {
        if never || self.last.is_empty() {
            return None;
        }
        if self.last.keys().any(|n| Some(n.as_str()) == current_in || Some(n.as_str()) == current_out) {
            return None;
        }
        self.last.iter().find(|(n, _)| !ignored(n)).map(|(n, t)| (n.clone(), *t))
    }
}

thread_local! {
    static TRACKER: std::cell::RefCell<Tracker> = std::cell::RefCell::new(Tracker::default());
}

#[derive(Clone, Debug, PartialEq)]
pub struct Suggest {
    pub name: String,
    pub kind: DeviceType,
    pub choice: DeviceType,
}

pub fn ignored(app: &PhoenixApp, name: &str) -> bool {
    app.prefs.local.flag(&format!("{IGNORE_PREFIX}{name}"), false)
}

fn connected(app: &PhoenixApp) -> bool {
    app.vc.voice_channel.is_some() && app.voice.status == VoiceStatus::Connected
}

pub fn on_devices(app: &PhoenixApp, inputs: Vec<String>, outputs: Vec<String>) -> Option<Suggest> {
    let live = connected(app);
    TRACKER.with_borrow_mut(|t| {
        t.on_devices(inputs, outputs, live);
        if !live {
            t.clear();
            return None;
        }
        let (cur_in, cur_out) = {
            let p = crate::voice::prefs::prefs().lock();
            (p.input_device.clone(), p.output_device.clone())
        };
        let never = !app.prefs.local.flag(PREF, true);
        t.pick(never, &|n| ignored(app, n), cur_in.as_deref(), cur_out.as_deref()).map(|(name, kind)| Suggest { name, kind, choice: kind })
    })
}

pub fn watch(app: gpui::WeakEntity<PhoenixApp>, cx: &mut gpui::App) {
    cx.spawn(async move |cx| {
        let mut was_live = false;
        loop {
            cx.background_executor().timer(POLL).await;
            let Ok(live) = app.read_with(cx, |a, _| connected(a)) else { break };
            if !live {
                was_live = false;
                continue;
            }
            if !was_live {
                TRACKER.with_borrow_mut(|t| *t = Tracker::default());
                was_live = true;
            }
            let (inputs, outputs) = cx.background_executor().spawn(async { crate::voice::call::devices() }).await;
            let Ok(()) = app.update(cx, |a, cx| {
                let open = crate::actions::with_modal(|m| m.is_some());
                if let Some(s) = on_devices(a, inputs, outputs)
                    && !open
                {
                    crate::actions::open_modal(Modal::DeviceSuggest(s), None);
                    cx.notify();
                }
            }) else {
                break;
            };
        }
    })
    .detach();
}

fn finish(_app: &mut PhoenixApp, cx: &mut Context<PhoenixApp>) {
    TRACKER.with_borrow_mut(Tracker::clear);
    crate::actions::close_modal();
    cx.notify();
}

fn switch(app: &mut PhoenixApp, s: &Suggest, cx: &mut Context<PhoenixApp>) {
    let name = s.name.clone();
    let choice = s.choice;
    crate::voice::prefs::update(
        move |p| {
            if matches!(choice, DeviceType::Input | DeviceType::InputAndOutput) {
                p.input_device = Some(name.clone());
            }
            if matches!(choice, DeviceType::Output | DeviceType::InputAndOutput) {
                p.output_device = Some(name);
            }
        },
        true,
    );
    finish(app, cx);
}

fn ignore(app: &mut PhoenixApp, name: String, cx: &mut Context<PhoenixApp>) {
    crate::ui::settings::update_local(app, |p| {
        p.ui.insert(format!("{IGNORE_PREFIX}{name}"), 1);
    }, cx);
    finish(app, cx);
}

pub fn subtitle(s: &Suggest) -> SharedString {
    let key = match s.kind {
        DeviceType::Input => "voice.device_suggest.input",
        DeviceType::Output => "voice.device_suggest.output",
        DeviceType::InputAndOutput => "voice.device_suggest.both",
    };
    crate::t!(key, name = s.name)
}

pub fn render(s: &Suggest, cx: &mut Context<PhoenixApp>) -> AnyElement {
    let mut body = div().flex().flex_col().gap(z(8.));
    if s.kind == DeviceType::InputAndOutput {
        for (n, (t, label)) in [
            (DeviceType::InputAndOutput, crate::t!("voice.device_suggest.switch_both")),
            (DeviceType::Input, crate::t!("voice.device_suggest.switch_input")),
            (DeviceType::Output, crate::t!("voice.device_suggest.switch_output")),
        ]
        .into_iter()
        .enumerate()
        {
            body = body.child(radio_option(("devsuggest-choice", n), label, s.choice == t).on_click(cx.listener(move |_, _, _, cx| {
                crate::actions::with_modal(|m| {
                    if let Some(Modal::DeviceSuggest(s)) = m {
                        s.choice = t;
                    }
                });
                cx.notify();
            })));
        }
    }
    let name = s.name.clone();
    let current = s.clone();
    let footer = div()
        .flex()
        .items_center()
        .w_full()
        .gap(z(8.))
        .child(
            div()
                .id("devsuggest-ignore")
                .flex_1()
                .text_size(z(14.))
                .text_color(c(tok(idx::TEXT_LINK)))
                .cursor_pointer()
                .hover(|d| d.underline())
                .on_click(cx.listener(move |a, _, _, cx| ignore(a, name.clone(), cx)))
                .child(crate::t!("voice.device_suggest.ignore", device = s.name)),
        )
        .child(button("devsuggest-keep", crate::t!("voice.device_suggest.dont_switch"), BtnKind::Secondary).on_click(cx.listener(|a, _, _, cx| finish(a, cx))))
        .child(button("devsuggest-switch", crate::t!("voice.device_suggest.switch"), BtnKind::Primary).on_click(cx.listener(move |a, _, _, cx| switch(a, &current, cx))));
    crate::ui::modals::card(480., crate::t!("voice.device_suggest.title"), Some(subtitle(s)), body.into_any_element(), Some(footer.into_any_element()), cx)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(x: &[&str]) -> Vec<String> {
        x.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn a_device_that_appears_during_a_call_is_suggested_once() {
        let mut t = Tracker::default();
        t.on_devices(v(&["Mic"]), v(&["Speakers"]), true);
        assert_eq!(t.pick(false, &|_| false, None, None), None);
        t.on_devices(v(&["Mic", "Headset"]), v(&["Speakers", "Headset"]), true);
        assert_eq!(t.pick(false, &|_| false, None, None), Some(("Headset".into(), DeviceType::InputAndOutput)));
        assert_eq!(t.pick(true, &|_| false, None, None), None);
        assert_eq!(t.pick(false, &|n| n == "Headset", None, None), None);
        assert_eq!(t.pick(false, &|_| false, Some("Headset"), None), None);
        t.on_devices(v(&["Mic", "Headset"]), v(&["Headset"]), true);
        assert_eq!(t.pick(false, &|_| false, None, None), None, "a removed device resets the suggestion like the client");
    }

    #[test]
    fn devices_plugged_outside_a_call_are_not_suggested() {
        let mut t = Tracker::default();
        t.on_devices(v(&["Mic"]), v(&[]), false);
        t.on_devices(v(&["Mic", "USB Mic"]), v(&[]), false);
        assert_eq!(t.pick(false, &|_| false, None, None), None);
        t.on_devices(v(&["Mic", "USB Mic", "Cam Mic"]), v(&[]), true);
        assert_eq!(t.pick(false, &|_| false, None, None), Some(("Cam Mic".into(), DeviceType::Input)));
    }
}
