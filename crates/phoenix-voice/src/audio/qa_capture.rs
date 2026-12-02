use std::process::Command;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use serde_json::Value;

pub const ENV: &str = "PHX_QA_CAPTURE_NODE";
pub const NULL_SINK_FACTORY: &str = "support.null-audio-sink";
pub const VIRTUAL_SOURCE_CLASS: &str = "Audio/Source/Virtual";

const HARDWARE_KEYS: [&str; 6] = ["device.api", "api.alsa.path", "api.alsa.card", "alsa.card", "api.bluez5.address", "device.bus"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    Missing(String),
    Hardware(String),
    NotVirtual(String),
    Unavailable(String),
    Unsupported,
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Refusal::Missing(n) => write!(f, "no PipeWire/Pulse node named exactly {n:?}"),
            Refusal::Hardware(n) => write!(f, "{n:?} is a hardware device"),
            Refusal::NotVirtual(n) => write!(f, "{n:?} is neither a null sink nor an {VIRTUAL_SOURCE_CLASS} node"),
            Refusal::Unavailable(why) => write!(f, "node check unavailable: {why}"),
            Refusal::Unsupported => write!(f, "{ENV} is only supported on Linux with PipeWire"),
        }
    }
}

pub fn requested() -> Option<String> {
    std::env::var_os(ENV).map(|v| v.to_string_lossy().into_owned())
}

fn prop<'a>(d: &'a Value, k: &str) -> Option<&'a str> {
    d.get("properties")?.get(k)?.as_str()
}

fn is_hardware(d: &Value) -> bool {
    HARDWARE_KEYS.iter().any(|k| prop(d, k).is_some()) || d.get("ports").and_then(Value::as_array).is_some_and(|p| !p.is_empty())
}

fn named<'a>(list: &'a Value, wanted: &str) -> Option<&'a Value> {
    list.as_array()?.iter().find(|d| d.get("name").and_then(Value::as_str) == Some(wanted))
}

pub fn check(wanted: &str, sinks: &Value, sources: &Value) -> Result<(), Refusal> {
    let refuse = |r: fn(String) -> Refusal| Err(r(wanted.to_owned()));
    let Some(src) = named(sources, wanted).filter(|_| !wanted.is_empty()) else {
        return refuse(Refusal::Missing);
    };
    if is_hardware(src) {
        return refuse(Refusal::Hardware);
    }
    match src.get("monitor_of_sink").and_then(Value::as_str).filter(|m| !m.is_empty() && *m != "n/a") {
        Some(sink_name) => {
            let Some(sink) = named(sinks, sink_name) else {
                return refuse(Refusal::Missing);
            };
            if is_hardware(sink) {
                return refuse(Refusal::Hardware);
            }
            let null = |d: &Value| prop(d, "factory.name") == Some(NULL_SINK_FACTORY);
            if wanted == format!("{sink_name}.monitor") && null(sink) && null(src) { Ok(()) } else { refuse(Refusal::NotVirtual) }
        }
        None if prop(src, "media.class") == Some(VIRTUAL_SOURCE_CLASS) => Ok(()),
        None => refuse(Refusal::NotVirtual),
    }
}

pub fn still_valid(wanted: &str) -> bool {
    matches!((pactl_list("sinks"), pactl_list("sources")), (Ok(k), Ok(s)) if check(wanted, &k, &s).is_ok())
}

pub fn watch(wanted: String) -> Arc<AtomicBool> {
    let live = Arc::new(AtomicBool::new(true));
    let flag = live.clone();
    std::thread::Builder::new()
        .name("qa-capture-watch".into())
        .spawn(move || {
            while Arc::strong_count(&flag) > 1 {
                std::thread::sleep(Duration::from_millis(250));
                if !still_valid(&wanted) {
                    flag.store(false, Ordering::SeqCst);
                    tracing::warn!(node = %wanted, "QA capture node changed or vanished, capture muted for good");
                    return;
                }
            }
        })
        .map_err(|_| live.store(false, Ordering::SeqCst))
        .ok();
    live
}

fn pactl_list(kind: &str) -> Result<Value, Refusal> {
    let out = Command::new("pactl").env("LC_ALL", "C").args(["-f", "json", "list", kind]).output().map_err(|e| Refusal::Unavailable(e.to_string()))?;
    if !out.status.success() {
        return Err(Refusal::Unavailable(format!("pactl list {kind} failed")));
    }
    serde_json::from_slice(&out.stdout).map_err(|e| Refusal::Unavailable(e.to_string()))
}

#[cfg(target_os = "linux")]
pub fn device(wanted: &str) -> Result<cpal::Device, Refusal> {
    use cpal::traits::{DeviceTrait, HostTrait};
    check(wanted, &pactl_list("sinks")?, &pactl_list("sources")?)?;
    let host = cpal::host_from_id(cpal::HostId::PulseAudio).map_err(|e| Refusal::Unavailable(e.to_string()))?;
    let id = cpal::DeviceId::new(cpal::HostId::PulseAudio, wanted);
    let dev = host
        .input_devices()
        .map_err(|e| Refusal::Unavailable(e.to_string()))?
        .find(|d| d.id().ok().as_ref() == Some(&id))
        .ok_or_else(|| Refusal::Missing(wanted.to_owned()))?;
    Ok(dev)
}

#[cfg(not(target_os = "linux"))]
pub fn device(_wanted: &str) -> Result<cpal::Device, Refusal> {
    Err(Refusal::Unsupported)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn alsa_source(name: &str, class: &str) -> Value {
        json!({ "name": name, "monitor_of_sink": null, "ports": [{ "name": "analog-input-mic" }], "properties": { "device.api": "alsa", "api.alsa.path": "front:1", "factory.name": "api.alsa.pcm.source", "media.class": class } })
    }

    fn lists() -> (Value, Value) {
        let sinks = json!([
            { "name": "phoenix-qa-src", "ports": [], "properties": { "factory.name": NULL_SINK_FACTORY, "media.class": "Audio/Sink" } },
            { "name": "alsa_output.pci-0000_00_1f.3.analog-stereo", "ports": [{ "name": "speaker" }], "properties": { "device.api": "alsa", "media.class": "Audio/Sink" } },
            { "name": "other-null", "ports": [], "properties": { "factory.name": "support.node.driver", "media.class": "Audio/Sink" } }
        ]);
        let sources = json!([
            alsa_source("alsa_input.pci-0000_00_1f.3.analog-stereo", "Audio/Source"),
            { "name": "phoenix-qa-src.monitor", "monitor_of_sink": "phoenix-qa-src", "ports": [], "properties": { "factory.name": NULL_SINK_FACTORY, "media.class": "Audio/Sink", "device.class": "monitor" } },
            { "name": "alsa_output.pci-0000_00_1f.3.analog-stereo.monitor", "monitor_of_sink": "alsa_output.pci-0000_00_1f.3.analog-stereo", "ports": [], "properties": { "media.class": "Audio/Sink", "device.class": "monitor" } },
            { "name": "other-null.monitor", "monitor_of_sink": "other-null", "ports": [], "properties": { "factory.name": "support.node.driver", "media.class": "Audio/Sink" } },
            { "name": "qa-virtual-mic", "monitor_of_sink": null, "ports": [], "properties": { "media.class": VIRTUAL_SOURCE_CLASS } }
        ]);
        (sinks, sources)
    }

    #[test]
    fn the_qa_null_sink_monitor_and_a_virtual_source_are_accepted() {
        let (sinks, sources) = lists();
        assert_eq!(check("phoenix-qa-src.monitor", &sinks, &sources), Ok(()));
        assert_eq!(check("qa-virtual-mic", &sinks, &sources), Ok(()));
    }

    #[test]
    fn a_missing_node_is_refused() {
        let (sinks, sources) = lists();
        assert_eq!(check("phoenix-qa-other.monitor", &sinks, &sources), Err(Refusal::Missing("phoenix-qa-other.monitor".into())));
        assert_eq!(check("", &sinks, &sources), Err(Refusal::Missing(String::new())));
        assert_eq!(check("input_default", &sinks, &sources), Err(Refusal::Missing("input_default".into())));
        assert_eq!(check("@DEFAULT_SOURCE@", &sinks, &sources), Err(Refusal::Missing("@DEFAULT_SOURCE@".into())));
        assert_eq!(check("phoenix-qa-src", &sinks, &sources), Err(Refusal::Missing("phoenix-qa-src".into())));
        assert_eq!(check("phoenix-qa-src.monitor", &json!([]), &json!([])), Err(Refusal::Missing("phoenix-qa-src.monitor".into())));
        let orphan = json!([{ "name": "gone.monitor", "monitor_of_sink": "gone", "ports": [], "properties": { "factory.name": NULL_SINK_FACTORY } }]);
        assert_eq!(check("gone.monitor", &json!([]), &orphan), Err(Refusal::Missing("gone.monitor".into())));
    }

    #[test]
    fn a_name_that_only_looks_like_the_node_is_refused() {
        let (sinks, sources) = lists();
        for near in ["phoenix-qa-src.monito", "Phoenix-QA-src.monitor", "phoenix-qa-src.monitor ", " phoenix-qa-src.monitor", "phoenix-qa-src.monitor2", "phoenix_qa_src.monitor", "phoenix-qa", "alsa_input.pci-0000_00_1f.3", "qa-virtual"] {
            assert_eq!(check(near, &sinks, &sources), Err(Refusal::Missing(near.into())), "{near:?}");
        }
    }

    #[test]
    fn hardware_devices_are_refused_even_when_named_exactly() {
        let (sinks, sources) = lists();
        let mic = "alsa_input.pci-0000_00_1f.3.analog-stereo";
        assert_eq!(check(mic, &sinks, &sources), Err(Refusal::Hardware(mic.into())));
        let speaker_monitor = "alsa_output.pci-0000_00_1f.3.analog-stereo.monitor";
        assert_eq!(check(speaker_monitor, &sinks, &sources), Err(Refusal::Hardware(speaker_monitor.into())));
        let disguised = json!([alsa_source("fake-virtual", VIRTUAL_SOURCE_CLASS)]);
        assert_eq!(check("fake-virtual", &json!([]), &disguised), Err(Refusal::Hardware("fake-virtual".into())));
        let ported = json!([{ "name": "ported", "ports": [{ "name": "mic" }], "properties": { "media.class": VIRTUAL_SOURCE_CLASS } }]);
        assert_eq!(check("ported", &json!([]), &ported), Err(Refusal::Hardware("ported".into())));
        let usb = json!([{ "name": "usb-mic", "ports": [], "properties": { "device.bus": "usb", "media.class": VIRTUAL_SOURCE_CLASS } }]);
        assert_eq!(check("usb-mic", &json!([]), &usb), Err(Refusal::Hardware("usb-mic".into())));
    }

    #[test]
    fn nodes_that_are_neither_null_sinks_nor_virtual_sources_are_refused() {
        let (sinks, sources) = lists();
        assert_eq!(check("other-null.monitor", &sinks, &sources), Err(Refusal::NotVirtual("other-null.monitor".into())));
        let plain = json!([{ "name": "plain", "ports": [], "properties": { "media.class": "Audio/Source" } }]);
        assert_eq!(check("plain", &json!([]), &plain), Err(Refusal::NotVirtual("plain".into())));
        let renamed = json!([{ "name": "trick", "monitor_of_sink": "phoenix-qa-src", "ports": [], "properties": { "factory.name": NULL_SINK_FACTORY } }]);
        assert_eq!(check("trick", &sinks, &renamed), Err(Refusal::NotVirtual("trick".into())));
    }
}
