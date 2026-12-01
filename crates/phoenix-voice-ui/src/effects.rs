use serde_json::Value;

pub const COMP_W: f32 = 1280.;
pub const COMP_H: f32 = 720.;
pub const PREMIUM: u8 = 0;
pub const BASIC: u8 = 1;
pub const MAX_ACTIVE: usize = 50;

pub use phoenix_base::discord_cache::unescape_js;

pub fn extract(js: &str) -> Vec<Value> {
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(i) = js[from..].find("JSON.parse('") {
        let start = from + i + "JSON.parse('".len();
        let bytes = js.as_bytes();
        let mut j = start;
        while j < bytes.len() && !(bytes[j] == b'\'' && bytes[j - 1] != b'\\') {
            j += 1;
        }
        from = j.min(js.len());
        let raw = &js[start..from];
        if raw.contains("\"nm\":\"FrameEffect_")
            && let Ok(v) = serde_json::from_str::<Value>(&unescape_js(raw))
        {
            out.push(v);
        }
    }
    out
}

pub fn pick(list: &[Value], kind: u8, id: u32) -> Option<&Value> {
    if kind == BASIC {
        return list.first();
    }
    let premium = list.get(1..)?;
    if premium.is_empty() {
        return list.first();
    }
    premium.get(id as usize).or_else(|| premium.get(id as usize % premium.len()))
}

pub fn with_image(anim: &Value, data_uri: &str) -> Value {
    let mut v = anim.clone();
    if let Some(assets) = v.get_mut("assets").and_then(Value::as_array_mut) {
        for a in assets.iter_mut() {
            if a.get("layers").is_none()
                && let Some(o) = a.as_object_mut()
            {
                o.insert("p".into(), Value::String(data_uri.to_owned()));
                o.insert("u".into(), Value::String(String::new()));
                o.insert("e".into(), Value::from(1));
            }
        }
    }
    v
}

pub fn geometry(w: f32, h: f32) -> (f32, f32, f32, f32) {
    let s = (w / COMP_W).max(h / COMP_H);
    let (iw, ih) = (COMP_W * s, COMP_H * s);
    ((w - iw) / 2., h - ih, iw, ih)
}
