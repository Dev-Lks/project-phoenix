use gpui::{
    AnyWindowHandle, App, AppContext, Bounds, Entity, Focusable, Keystroke, Modifiers, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
    Pixels, PlatformInput, Point, ScrollDelta, ScrollEvent, ScrollSource, TouchPhase, point, px,
};
use serde_json::{Value, json};

use crate::app::{PhoenixApp, SidebarRow};
use phoenix_api::rest::agent_scope::{SANDBOX, VOICE};

pub enum Step {
    Input(PlatformInput),
    Key(Keystroke),
    Text(String),
}

pub enum Outcome {
    Done(Value),
    Steps(Vec<Step>, Value),
    Screenshot(Option<Bounds<Pixels>>),
}

pub struct Ctx {
    pub win: AnyWindowHandle,
    pub app: Entity<PhoenixApp>,
    pub offline: bool,
}

pub struct Element {
    pub id: String,
    pub role: &'static str,
    pub text: Option<String>,
    pub bounds: Bounds<Pixels>,
}

impl Element {
    fn json(&self) -> Value {
        let b = self.bounds;
        json!({
            "id": self.id,
            "role": self.role,
            "text": self.text,
            "bounds": [f32::from(b.origin.x), f32::from(b.origin.y), f32::from(b.size.width), f32::from(b.size.height)],
        })
    }
}

fn arg_f32(a: &Value, k: &str) -> Option<f32> {
    a.get(k).and_then(Value::as_f64).map(|v| v as f32)
}

fn arg_str<'a>(a: &'a Value, k: &str) -> Option<&'a str> {
    a.get(k).and_then(Value::as_str)
}

fn clip(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

pub fn tree(cx: &Ctx, app: &mut App) -> Result<Vec<Element>, String> {
    let (vp, zoom) = app.update_window(cx.win, |_, w, _| (w.viewport_size(), w.page_zoom())).map_err(|e| e.to_string())?;
    let scaled = |b: Bounds<Pixels>| Bounds { origin: point(b.origin.x * zoom, b.origin.y * zoom), size: gpui::size(b.size.width * zoom, b.size.height * zoom) };
    let visible = |b: &Bounds<Pixels>| b.size.width > px(0.) && b.size.height > px(0.) && b.origin.y < vp.height * zoom && b.origin.y + b.size.height > px(0.);
    let tagged = super::tags();
    let a = cx.app.read(app);
    let mut out = vec![Element { id: "window".into(), role: "window", text: None, bounds: Bounds { origin: point(px(0.), px(0.)), size: vp } }];
    let channel_name = |id| a.store.channels.get(&id).map(|c| c.name.to_string());
    let msgs = a.sel.channel.and_then(|c| a.store.messages.get(&c)).map(|e| e.msgs.as_slice()).unwrap_or_default();
    let lists = [("guilds", "guild", &a.lists.guild_list), ("sidebar", "channel", &a.lists.sidebar_list), ("chat", "message", &a.lists.message_list), ("members", "member", &a.lists.member_list)];
    for (name, role, list) in lists {
        let view = scaled(list.viewport_bounds());
        if !visible(&view) {
            continue;
        }
        out.push(Element { id: name.into(), role: "list", text: None, bounds: view });
        let n = list.item_count();
        for ix in 0..n {
            let Some(b) = list.bounds_for_item(ix).map(scaled).filter(visible) else { continue };
            let (role, text) = match name {
                "sidebar" => match a.lists.sidebar_rows.get(ix) {
                    Some(SidebarRow::Category(id)) => ("category", channel_name(*id)),
                    Some(SidebarRow::Channel(id)) => (role, channel_name(*id)),
                    Some(SidebarRow::Thread(id)) => ("thread", channel_name(*id)),
                    Some(SidebarRow::VoiceUser { user }) => ("voice_user", a.store.users.get(user).map(|u| u.display_name.to_string())),
                    Some(SidebarRow::StageAudience(_)) | None => (role, None),
                },
                "chat" if n == msgs.len() => (
                    role,
                    msgs.get(ix).map(|m| {
                        let who = a.store.users.get(&m.author).map(|u| u.display_name.to_string()).unwrap_or_default();
                        format!("{who}: {}", clip(&m.content, 200))
                    }),
                ),
                "members" => match a.lists.member_rows.get(ix) {
                    Some(crate::app::MemberRow::Header(t)) => ("header", Some(t.to_string())),
                    _ => (role, None),
                },
                _ => (role, None),
            };
            out.push(Element { id: format!("{name}#{ix}"), role, text, bounds: b });
        }
    }
    let mut seen: std::collections::HashSet<String> = out.iter().map(|e| e.id.clone()).collect();
    let has_chat_rows = out.iter().any(|e| e.id.starts_with("chat#"));
    let mut extra = Vec::new();
    for (id, b) in tagged.into_iter().rev() {
        let b = scaled(b);
        if !visible(&b) || !seen.insert(id.clone()) {
            continue;
        }
        if !has_chat_rows
            && let Some(mid) = id.strip_prefix("chat-messages-").and_then(|r| r.rsplit('-').next()).and_then(|m| m.parse::<u64>().ok())
            && let Some(ix) = msgs.iter().position(|m| m.id.0 == mid)
        {
            let m = &msgs[ix];
            let who = a.store.users.get(&m.author).map(|u| u.display_name.to_string()).unwrap_or_default();
            extra.push(Element { id: format!("chat#{}", ix + 1), role: "message", text: Some(format!("{who}: {}", clip(&m.content, 200))), bounds: b });
        }
        extra.push(Element { id: id.clone(), role: tag_role(&id), text: super::text_of(&id), bounds: b });
    }
    extra.reverse();
    out.extend(extra);
    if let Some(s) = a.settings.as_ref() {
        let b = scaled(s.scroll.bounds());
        if visible(&b) {
            out.push(Element { id: "settings".into(), role: "page", text: None, bounds: b });
        }
    }
    Ok(out)
}

pub fn tag_role(id: &str) -> &'static str {
    const ROLES: [(&str, &str); 20] = [
        ("chat-messages-", "message"),
        ("message-avatar-", "avatar"),
        ("message-username-", "username"),
        ("message-timestamp-", "timestamp"),
        ("message-content-", "content"),
        ("message-accessories-", "accessories"),
        ("message-reactions-", "reactions"),
        ("guildsnav___folder-", "folder"),
        ("guildsnav___", "guild"),
        ("private-channels___", "dm"),
        ("channels___", "channel"),
        ("menu-item-", "menuitem"),
        ("autocomplete-item-", "option"),
        ("autocomplete", "listbox"),
        ("settings-nav-", "tab"),
        ("hdr-", "button"),
        ("settings-", "page"),
        ("menu", "menu"),
        ("-popout", "popout"),
        ("modal-card", "dialog"),
    ];
    ROLES.iter().find(|(p, _)| if p.starts_with('-') { id.ends_with(p) } else { id.starts_with(p) }).map_or("region", |(_, r)| r)
}

fn corner(b: Bounds<Pixels>, c: &str) -> Point<Pixels> {
    let (l, t, r, bt) = (b.origin.x + px(1.), b.origin.y + px(1.), b.origin.x + b.size.width - px(1.), b.origin.y + b.size.height - px(1.));
    let (mx, my) = (b.origin.x + b.size.width * 0.5, b.origin.y + b.size.height * 0.5);
    match c {
        "tl" => point(l, t),
        "tr" => point(r, t),
        "bl" => point(l, bt),
        "br" => point(r, bt),
        "t" => point(mx, t),
        "b" => point(mx, bt),
        "l" => point(l, my),
        "r" => point(r, my),
        _ => point(mx, my),
    }
}

fn resolve_id(cx: &Ctx, app: &mut App, id: &str) -> Result<Bounds<Pixels>, String> {
    let els = tree(cx, app)?;
    let wanted = match id.split_once('#') {
        Some((list, ix)) if ix.starts_with('-') => {
            let back: usize = ix[1..].parse().map_err(|_| format!("bad element id {id}"))?;
            let prefix = format!("{list}#");
            let mut items: Vec<&Element> = els.iter().filter(|e| e.id.starts_with(&prefix)).collect();
            items.sort_by_key(|e| e.id[prefix.len()..].parse::<usize>().unwrap_or(0));
            return items.len().checked_sub(back).and_then(|i| items.get(i)).map(|e| e.bounds).ok_or_else(|| format!("no element {id} on screen"));
        }
        _ => id,
    };
    els.iter().find(|e| e.id == wanted).map(|e| e.bounds).ok_or_else(|| format!("no element {id} on screen, see ui_tree"))
}

fn target(cx: &Ctx, app: &mut App, a: &Value, prefix: &str) -> Result<Point<Pixels>, String> {
    let key = |k: &str| format!("{prefix}{k}");
    let mut p = if let Some(id) = arg_str(a, &key("id")) {
        corner(resolve_id(cx, app, id)?, arg_str(a, &key("corner")).unwrap_or("c"))
    } else {
        match (arg_f32(a, &key("x")), arg_f32(a, &key("y"))) {
            (Some(x), Some(y)) => point(px(x), px(y)),
            _ => return Err(format!("give {} or {} and {}", key("id"), key("x"), key("y"))),
        }
    };
    p.x += px(arg_f32(a, &key("dx")).unwrap_or(0.));
    p.y += px(arg_f32(a, &key("dy")).unwrap_or(0.));
    Ok(p)
}

fn modifiers(a: &Value) -> Modifiers {
    let list: Vec<&str> = a.get("modifiers").and_then(Value::as_array).map(|v| v.iter().filter_map(Value::as_str).collect()).unwrap_or_default();
    Modifiers {
        control: list.contains(&"ctrl"),
        alt: list.contains(&"alt"),
        shift: list.contains(&"shift"),
        platform: list.contains(&"super") || list.contains(&"cmd"),
        ..Default::default()
    }
}

fn mv(at: Point<Pixels>, pressed: Option<MouseButton>, m: Modifiers) -> Step {
    Step::Input(PlatformInput::MouseMove(MouseMoveEvent { position: at, pressed_button: pressed, modifiers: m }))
}

fn press(at: Point<Pixels>, b: MouseButton, m: Modifiers, count: usize, out: &mut Vec<Step>) {
    out.push(Step::Input(PlatformInput::MouseDown(MouseDownEvent { button: b, position: at, modifiers: m, click_count: count, first_mouse: false })));
    out.push(Step::Input(PlatformInput::MouseUp(MouseUpEvent { button: b, position: at, modifiers: m, click_count: count })));
}

fn channel_allows_writes(cx: &Ctx, app: &App) -> bool {
    cx.offline || cx.app.read(app).sel.channel.is_some_and(|c| c.0 == SANDBOX || c.0 == VOICE)
}

pub const QA_ASSETS: &str = "/mnt/windata/project-phoenix/qa/assets";

pub fn qa_asset(path: &str) -> Result<std::path::PathBuf, String> {
    let root = std::fs::canonicalize(QA_ASSETS).map_err(|_| format!("{QA_ASSETS} does not exist"))?;
    let p = std::fs::canonicalize(path).map_err(|_| format!("{path} does not exist"))?;
    if !p.starts_with(&root) || !p.is_file() {
        return Err(format!("only files under {QA_ASSETS} can be attached"));
    }
    Ok(p)
}

fn sends(ks: &Keystroke) -> bool {
    ks.key == "enter" && !ks.modifiers.shift
}

pub fn plan(cx: &Ctx, tool: &str, a: &Value, app: &mut App) -> Result<Outcome, String> {
    let m = modifiers(a);
    let point_json = |p: Point<Pixels>| json!({ "x": f32::from(p.x), "y": f32::from(p.y) });
    Ok(match tool {
        "ui_tree" => {
            let filter = arg_str(a, "filter").map(str::to_lowercase);
            let els = tree(cx, app)?;
            let keep = |e: &&Element| filter.as_ref().is_none_or(|f| e.id.contains(f.as_str()) || e.text.as_ref().is_some_and(|t| t.to_lowercase().contains(f.as_str())));
            let zoom = app.update_window(cx.win, |_, w, _| w.page_zoom()).unwrap_or(1.);
            let mut out = json!({ "zoom": zoom, "elements": els.iter().filter(keep).map(Element::json).collect::<Vec<_>>() });
            if a.get("accessibility").and_then(Value::as_bool) == Some(true) {
                let raw = app.update_window(cx.win, |_, w, _| w.debug_a11y_tree_json()).ok().flatten();
                out["accessibility"] = raw.and_then(|r| serde_json::from_str::<Value>(&r).ok()).unwrap_or(Value::Null);
            }
            Outcome::Done(out)
        }
        "screenshot" => {
            let region = match (arg_str(a, "id"), a.get("region").and_then(Value::as_array)) {
                (Some(id), _) => Some(resolve_id(cx, app, id)?),
                (None, Some(r)) if r.len() == 4 => {
                    let v: Vec<f32> = r.iter().filter_map(Value::as_f64).map(|v| v as f32).collect();
                    (v.len() == 4).then(|| Bounds { origin: point(px(v[0]), px(v[1])), size: gpui::size(px(v[2]), px(v[3])) })
                }
                _ => None,
            };
            Outcome::Screenshot(region)
        }
        "hover" => {
            let p = target(cx, app, a, "")?;
            Outcome::Steps(vec![mv(p, None, m)], point_json(p))
        }
        "click" | "right_click" | "double_click" => {
            let p = target(cx, app, a, "")?;
            let b = match (tool, arg_str(a, "button")) {
                ("right_click", _) | (_, Some("right")) => MouseButton::Right,
                (_, Some("middle")) => MouseButton::Middle,
                _ => MouseButton::Left,
            };
            let mut steps = vec![mv(p, None, m)];
            press(p, b, m, 1, &mut steps);
            if tool == "double_click" {
                press(p, b, m, 2, &mut steps);
            }
            Outcome::Steps(steps, point_json(p))
        }
        "scroll" => {
            let p = target(cx, app, a, "")?;
            let (dx, dy) = (arg_f32(a, "delta_x").unwrap_or(0.), arg_f32(a, "delta_y").unwrap_or(0.));
            let n = 10;
            let mut steps = vec![mv(p, None, m)];
            for _ in 0..n {
                steps.push(Step::Input(PlatformInput::Scroll(ScrollEvent {
                    position: p,
                    delta: ScrollDelta::Pixels(point(px(dx / n as f32), px(dy / n as f32))),
                    modifiers: m,
                    touch_phase: TouchPhase::Moved,
                    source: ScrollSource::Pointer,
                })));
            }
            Outcome::Steps(steps, point_json(p))
        }
        "drag" => {
            let from = target(cx, app, a, "from_")?;
            let to = target(cx, app, a, "to_")?;
            let mut steps = vec![mv(from, None, m)];
            steps.push(Step::Input(PlatformInput::MouseDown(MouseDownEvent { button: MouseButton::Left, position: from, modifiers: m, click_count: 1, first_mouse: false })));
            for i in 1..=12 {
                let t = i as f32 / 12.;
                steps.push(mv(point(from.x + (to.x - from.x) * t, from.y + (to.y - from.y) * t), Some(MouseButton::Left), m));
            }
            steps.push(Step::Input(PlatformInput::MouseUp(MouseUpEvent { button: MouseButton::Left, position: to, modifiers: m, click_count: 1 })));
            Outcome::Steps(steps, json!({ "from": point_json(from), "to": point_json(to) }))
        }
        "key" => {
            let keys: Vec<&str> = match a.get("keys") {
                Some(Value::Array(v)) => v.iter().filter_map(Value::as_str).collect(),
                Some(Value::String(s)) => s.split_whitespace().collect(),
                _ => return Err("give keys, for example \"ctrl-k\" or [\"escape\"]".into()),
            };
            let mut steps = Vec::new();
            for k in keys {
                let ks = Keystroke::parse_with_os(k, gpui::OperatingSystem::Linux).map_err(|e| format!("bad keystroke {k}: {e:?}"))?;
                if sends(&ks) && !channel_allows_writes(cx, app) {
                    return Err("refused: Enter could send a message outside the test channel".into());
                }
                steps.push(Step::Key(ks));
            }
            Outcome::Steps(steps, json!({}))
        }
        "type_text" => {
            let text = arg_str(a, "text").ok_or("give text")?.to_owned();
            if text.contains('\n') && !channel_allows_writes(cx, app) {
                return Err("refused: a newline could send a message outside the test channel".into());
            }
            Outcome::Steps(vec![Step::Text(text)], json!({}))
        }
        "navigate" => Outcome::Done(navigate(cx, arg_str(a, "route").ok_or("give route")?, app)?),
        "state" => Outcome::Done(state(cx, app)?),
        "switch_account" => Outcome::Done(switch_account(cx, arg_str(a, "account").unwrap_or("demo"), app)?),
        "attach_file" => {
            let path = qa_asset(arg_str(a, "path").ok_or("give path")?)?;
            if !channel_allows_writes(cx, app) {
                return Err("attach_file only works in the test channels".into());
            }
            let shown = path.display().to_string();
            cx.app.update(app, |a, cx| a.add_paths(vec![path], cx));
            Outcome::Done(json!({ "attached": shown }))
        }
        "logs" => Outcome::Done(logs(a.get("lines").and_then(Value::as_u64).unwrap_or(100).min(2000) as usize)),
        _ => return Err(format!("unknown tool {tool}")),
    })
}

pub fn apply(cx: &Ctx, step: Step, app: &mut App) {
    let target = cx.app.clone();
    let _ = app.update_window(cx.win, |_, window, cx| {
        match step {
            Step::Input(ev) => {
                window.dispatch_event(ev, cx);
            }
            Step::Key(ks) => {
                window.dispatch_keystroke(ks, cx);
            }
            Step::Text(text) => {
                for ch in text.chars().filter(|c| *c != '\n') {
                    let key = if ch == ' ' { "space".to_string() } else { ch.to_lowercase().to_string() };
                    let modifiers = Modifiers { shift: ch.is_uppercase(), ..Default::default() };
                    window.dispatch_keystroke(Keystroke { modifiers, key, key_char: Some(ch.to_string()) }, cx);
                }
                if text.contains('\n') {
                    window.dispatch_keystroke(Keystroke { modifiers: Modifiers::default(), key: "enter".into(), key_char: None }, cx);
                }
            }
        }
        target.update(cx, |_, cx| cx.notify());
        window.refresh();
    });
}

fn navigate(cx: &Ctx, route: &str, app: &mut App) -> Result<Value, String> {
    let route = route.trim();
    let url = match route {
        "home" | "@me" | "/channels/@me" => {
            cx.app.update(app, |a, cx| {
                a.settings = None;
                a.select_guild(None, cx);
            });
            return Ok(json!({ "route": "home" }));
        }
        "settings" => {
            cx.app.update(app, crate::ui::settings::open);
            return Ok(json!({ "route": "settings" }));
        }
        r if r.ends_with("/customize-community") || r.ends_with("/channel-browser") => {
            let g = r.trim_start_matches("/channels/").split('/').next().and_then(|g| g.parse::<u64>().ok()).ok_or_else(|| format!("unknown route {route}"))?;
            let browse = r.ends_with("/channel-browser");
            cx.app.update(app, |a, cx| {
                a.settings = None;
                a.select_guild(Some(crate::model::Id(g)), cx);
                crate::ui::community::open_tab(a, crate::model::Id(g), browse, cx);
            });
            return Ok(json!({ "route": route }));
        }
        r if r.starts_with("/channels/") => format!("{}://-{r}", crate::deeplink::PROTOCOL),
        r => r.to_owned(),
    };
    match crate::deeplink::parse(&url) {
        Some(crate::deeplink::Target::Channel { .. }) => {}
        Some(_) => return Err("refused: only channel, DM, home and settings routes can be opened".into()),
        None => return Err(format!("unknown route {route}")),
    }
    cx.app.update(app, |a, cx| {
        a.settings = None;
        a.open_deep_link(&url, cx)
    });
    Ok(json!({ "route": url }))
}

fn rss_mb() -> Option<f64> {
    let statm = std::fs::read_to_string("/proc/self/statm").ok()?;
    let pages: f64 = statm.split_whitespace().nth(1)?.parse().ok()?;
    Some(pages * 4096. / 1_048_576.)
}

pub fn switch_account_allowed(offline: bool, demo_active: bool, target: &str) -> Result<bool, String> {
    if target != "demo" {
        return Err("refused: agents may only use the Phoenix Demo account".into());
    }
    if demo_active {
        return Ok(false);
    }
    if !offline {
        return Err("refused: agents never switch the user's own Phoenix, only the user can pick Phoenix Demo in the account menu".into());
    }
    Ok(true)
}

fn switch_account(cx: &Ctx, target: &str, app: &mut App) -> Result<Value, String> {
    if !crate::demo_account::enabled() {
        return Err(format!("refused: the Phoenix Demo account needs a dev build with {}=1", crate::demo_account::DEV_ENV));
    }
    let changed = switch_account_allowed(cx.offline, crate::demo_account::active(), target)?;
    if changed {
        cx.app.update(app, |a, cx| a.enter_demo(cx));
    }
    Ok(json!({ "account": "demo", "changed": changed }))
}

fn state(cx: &Ctx, app: &mut App) -> Result<Value, String> {
    let entity = cx.app.clone();
    let (composer, focused) = app
        .update_window(cx.win, |_, window, cx| {
            let a = entity.read(cx);
            (Focusable::focus_handle(a.composer.read(cx), cx).is_focused(window), a.focus.is_focused(window))
        })
        .map_err(|e| e.to_string())?;
    let a = entity.read(app);
    let guild = a.sel.guild.and_then(|g| a.store.guilds.iter().find(|x| x.id == g));
    let channel = a.sel.channel.and_then(|c| a.store.channels.get(&c));
    let route = match (a.settings.is_some(), a.sel.guild, a.sel.channel) {
        (true, _, _) => "settings".to_string(),
        (_, Some(g), Some(c)) => format!("/channels/{}/{}", g.0, c.0),
        (_, None, Some(c)) => format!("/channels/@me/{}", c.0),
        (_, Some(g), None) => format!("/channels/{}", g.0),
        _ => "/channels/@me".to_string(),
    };
    let (fps, frame_ms) = super::frame_stats();
    Ok(json!({
        "route": route,
        "screen": if a.screen == crate::app::Screen::Main { "main" } else { "login" },
        "account": if crate::demo_account::active() { "demo" } else { "real" },
        "guild": guild.map(|g| json!({ "id": g.id.0.to_string(), "name": g.name.to_string() })),
        "channel": channel.map(|c| json!({ "id": c.id.0.to_string(), "name": c.name.to_string() })),
        "messages": a.sel.channel.and_then(|c| a.store.messages.get(&c)).map_or(0, |e| e.msgs.len()),
        "modal": crate::actions::with_modal(|m| m.is_some()),
        "menus": {
            "message": a.chat.menu.is_some(),
            "nav": crate::ui::nav_menus::is_open(),
            "user": crate::ui::user_menu::is_open(),
            "popout": a.people.popout.is_some(),
            "profile": a.people.modal.is_some(),
        },
        "focus": { "composer": composer, "app_root": focused },
        "composer_text": clip(&a.composer.read(app).value(), 500),
        "version": crate::diagnostics::version_line(),
        "fps": fps,
        "frame_ms": frame_ms,
        "rss_mb": rss_mb(),
    }))
}

fn logs(n: usize) -> Value {
    let Some(path) = crate::logging::log_file() else { return json!({ "lines": [] }) };
    let text = std::fs::read_to_string(&path).unwrap_or_default();
    let all: Vec<&str> = text.lines().collect();
    let lines: Vec<String> = all[all.len().saturating_sub(n)..].iter().map(|l| crate::logging::redact(l).into_owned()).collect();
    json!({ "lines": lines })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn switch_account_is_limited_to_the_demo_account_and_never_touches_the_user_instance() {
        assert_eq!(switch_account_allowed(true, true, "demo"), Ok(false));
        assert_eq!(switch_account_allowed(true, false, "demo"), Ok(true));
        assert!(switch_account_allowed(false, false, "demo").is_err());
        assert!(switch_account_allowed(true, true, "real").is_err());
        assert!(switch_account_allowed(false, true, "123").is_err());
    }

    #[test]
    fn only_a_plain_enter_counts_as_a_send() {
        let k = |s: &str| Keystroke::parse_with_os(s, gpui::OperatingSystem::Linux).unwrap();
        assert!(sends(&k("enter")));
        assert!(!sends(&k("shift-enter")));
        assert!(!sends(&k("escape")));
    }

    #[test]
    fn tagged_ids_get_the_role_of_their_dom_counterpart() {
        assert_eq!(tag_role("chat-messages-1006-42"), "message");
        assert_eq!(tag_role("message-username-42"), "username");
        assert_eq!(tag_role("guildsnav___folder-3"), "folder");
        assert_eq!(tag_role("guildsnav___home"), "guild");
        assert_eq!(tag_role("private-channels___9"), "dm");
        assert_eq!(tag_role("pins-popout"), "popout");
        assert_eq!(tag_role("composer"), "region");
    }

    #[test]
    fn attachments_stay_in_the_qa_assets_dir() {
        assert!(qa_asset("/etc/passwd").is_err());
        assert!(qa_asset(&format!("{QA_ASSETS}/../../../../etc/passwd")).is_err());
    }

    #[test]
    fn corners_stay_inside_the_element() {
        let b = Bounds { origin: point(px(10.), px(20.)), size: gpui::size(px(100.), px(40.)) };
        assert_eq!(corner(b, "c"), point(px(60.), px(40.)));
        assert_eq!(corner(b, "tl"), point(px(11.), px(21.)));
        assert_eq!(corner(b, "br"), point(px(109.), px(59.)));
    }
}
