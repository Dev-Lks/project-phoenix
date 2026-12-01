pub use phoenix_chat_ui::slash::{app_icon, name_query, next_nonce, nsfw_commands_allowed, popup, type_hint};

use std::collections::HashMap;

use gpui::{AnyElement, App, Context, Window};
use serde_json::{Value, json};

use crate::{
    app::PhoenixApp,
    commands::{ParityReply, ParityRequest, SlashCommand, builtin, slash},
    model::Id,
    ui::chat::command_msg,
};

#[derive(Default)]
pub struct SlashUi {
    cache: HashMap<Id, Vec<SlashCommand>>,
    loading: Option<Id>,
    selected: usize,
    dismissed: Option<String>,
    auto_nonce: Option<u64>,
    auto_key: String,
    auto_choices: Vec<(String, Value)>,
}

impl gpui::Global for SlashUi {}

fn state(cx: &mut App) -> &mut SlashUi {
    if cx.try_global::<SlashUi>().is_none() {
        cx.set_global(SlashUi::default());
    }
    cx.global_mut::<SlashUi>()
}

pub fn autocomplete_result(nonce: u64, choices: Vec<(String, Value)>, cx: &mut App) {
    let st = state(cx);
    if st.auto_nonce == Some(nonce) {
        st.auto_choices = choices;
    }
}

pub fn autocomplete_failed(nonce: u64, cx: &mut App) -> bool {
    let st = state(cx);
    if st.auto_nonce == Some(nonce) {
        st.auto_nonce = None;
        return true;
    }
    false
}

fn text(app: &PhoenixApp, cx: &App) -> String {
    app.composer.read(cx).value().to_string()
}

pub fn ensure_loaded(app: &PhoenixApp, cx: &mut Context<PhoenixApp>) {
    let Some(ch) = app.sel.channel else { return };
    let st = state(cx);
    if st.cache.contains_key(&ch) || st.loading == Some(ch) {
        return;
    }
    st.loading = Some(ch);
    let guild = app.channels.get(&ch).and_then(|c| c.guild);
    let fut = app.backend.parity(ParityRequest::Commands { guild, channel: ch });
    cx.spawn(async move |this, cx| {
        let list = match fut.await {
            Ok(ParityReply::Commands(v)) => v,
            _ => Vec::new(),
        };
        let _ = this.update(cx, |_, cx| {
            let st = state(cx);
            st.loading = None;
            st.cache.insert(ch, list);
            cx.notify();
        });
    })
    .detach();
}

pub fn cached_commands(app: &PhoenixApp, cx: &App) -> Vec<SlashCommand> {
    let Some(ch) = app.sel.channel else { return vec![] };
    let nsfw = allow_nsfw(app, ch);
    cx.try_global::<SlashUi>()
        .and_then(|s| s.cache.get(&ch))
        .map(|v| v.iter().filter(|c| nsfw || !c.nsfw).cloned().collect())
        .unwrap_or_default()
}

pub fn allow_nsfw(app: &PhoenixApp, ch: Id) -> bool {
    let adult = crate::ui::settings::account::info().adult;
    let target = app.nav.thread_parent(ch).unwrap_or(ch);
    let guild = app.channel_guild(ch).map(|g| {
        app.nav.extras.get(&target).is_some_and(|e| e.nsfw) || app.guilds.iter().find(|x| x.id == g).is_some_and(|x| x.age_restricted)
    });
    nsfw_commands_allowed(adult, guild, app.prefs.synced.flag("age-cmds"))
}

pub fn message_commands(app: &PhoenixApp, cx: &App) -> Vec<SlashCommand> {
    context_commands(app, 3, cx)
}

pub fn user_commands(app: &PhoenixApp, cx: &App) -> Vec<SlashCommand> {
    context_commands(app, 2, cx)
}

fn context_commands(app: &PhoenixApp, kind: u8, cx: &App) -> Vec<SlashCommand> {
    let mut v: Vec<SlashCommand> = cached_commands(app, cx).into_iter().filter(|c| c.kind == kind).collect();
    v.sort_by(|a, b| a.app_name.cmp(&b.app_name).then(a.name.cmp(&b.name)));
    v
}

pub fn run_message_command(app: &mut PhoenixApp, cmd: SlashCommand, ch: Id, target: Id, cx: &mut Context<PhoenixApp>) {
    let guild = app.channels.get(&ch).and_then(|c| c.guild);
    let nonce = next_nonce();
    let bot = cmd.bot_id.or(cmd.app_id).unwrap_or(Id(0));
    command_msg::track(nonce, command_msg::Pending { channel: ch, app_name: cmd.app_name.clone(), phase: command_msg::Phase::Sending, interaction: None });
    let ph = command_msg::placeholder(app, ch, nonce, bot, &cmd.name, cmd.kind, (cmd.kind == 2).then_some(target));
    app.append_message(ph, cx);
    let fut = app.backend.parity(ParityRequest::ContextCommand { guild, channel: ch, command: cmd.raw.clone(), target, nonce });
    cx.spawn(async move |this, cx| {
        if let Err(e) = fut.await {
            let _ = this.update(cx, |a, cx| {
                command_msg::set_phase(nonce, command_msg::Phase::Failed(Some(crate::t!("slash.failed", e = format!("{e:?}")).to_string())));
                a.refresh_message(ch, Id(nonce));
                cx.notify();
            });
        }
    })
    .detach();
    cx.notify();
}

pub fn builtins(app: &PhoenixApp) -> Vec<SlashCommand> {
    let Some(ch) = app.sel.channel else { return vec![] };
    builtin::list(&builtin::Context::of(app, ch))
}

fn all_slash(app: &PhoenixApp, cx: &App) -> Vec<SlashCommand> {
    let Some(ch) = app.sel.channel else { return vec![] };
    let cached = cx.try_global::<SlashUi>().and_then(|s| s.cache.get(&ch));
    let nsfw = allow_nsfw(app, ch);
    builtins(app)
        .into_iter()
        .chain(cached.into_iter().flatten().filter(|c| c.kind == 1 && (nsfw || !c.nsfw)).cloned())
        .collect()
}

fn matches(app: &PhoenixApp, q: &str, cx: &App) -> Vec<SlashCommand> {
    let all = all_slash(app, cx);
    let q = q.trim();
    if q.is_empty() {
        let mut v = all;
        v.sort_by(|a, b| a.builtin().cmp(&b.builtin()).then(a.app_name.cmp(&b.app_name)).then(a.name.cmp(&b.name)));
        v.truncate(50);
        return v;
    }
    let mut scored: Vec<(u8, SlashCommand)> = all
        .into_iter()
        .filter_map(|c| slash::score(&c.name, &c.description, c.options(), q).map(|s| (s, c)))
        .collect();
    scored.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.name.cmp(&b.1.name)));
    scored.truncate(25);
    scored.into_iter().map(|(_, c)| c).collect()
}

fn find(app: &PhoenixApp, text: &str, cx: &App) -> Option<(SlashCommand, String)> {
    let all = all_slash(app, cx);
    let (cmd, rest) = slash::match_command(text, &all, |c| c.name.as_str())?;
    Some((cmd.clone(), rest.to_owned()))
}

fn list_open(app: &PhoenixApp, cx: &App) -> Option<(String, Vec<SlashCommand>)> {
    let t = text(app, cx);
    let q = name_query(&t)?;
    if cx.try_global::<SlashUi>().is_some_and(|s| s.dismissed.as_deref() == Some(t.as_str())) {
        return None;
    }
    let m = matches(app, q, cx);
    (!m.is_empty()).then(|| (t.clone(), m))
}

fn fill(app: &mut PhoenixApp, cmd: &SlashCommand, window: &mut Window, cx: &mut Context<PhoenixApp>) {
    let first_req = cmd.options().iter().find(|o| slash::required(o)).map(slash::name);
    let v = match first_req {
        Some(o) => format!("/{} {}:", cmd.name, o),
        None => format!("/{} ", cmd.name),
    };
    app.composer.update(cx, |s, cx| super::rich_input::set_value_at_end(s, v, window, cx));
    let st = state(cx);
    st.selected = 0;
    st.auto_choices.clear();
    st.auto_key.clear();
    cx.notify();
}

fn fill_option(app: &mut PhoenixApp, cmd_name: &str, opt_name: &str, val: Option<&str>, window: &mut Window, cx: &mut Context<PhoenixApp>) {
    let cur = text(app, cx);
    let next = if let Some(v) = val {
        let prefix = format!("{opt_name}:");
        if let Some(pos) = cur.rfind(&prefix) {
            format!("{}{prefix}{v} ", &cur[..pos])
        } else {
            format!("{} {opt_name}:{v} ", cur.trim_end())
        }
    } else if cur.trim_end().ends_with(&format!("/{cmd_name}")) {
        format!("/{cmd_name} {opt_name}:")
    } else {
        format!("{} {opt_name}:", cur.trim_end())
    };
    app.composer.update(cx, |s, cx| super::rich_input::set_value_at_end(s, next, window, cx));
    cx.notify();
}

fn maybe_autocomplete(app: &PhoenixApp, cmd: &SlashCommand, args: &str, cx: &mut Context<PhoenixApp>) {
    if cmd.builtin() {
        return;
    }
    let Some((opt_name, raw_val)) = slash::option_at(args, args.len()) else { return };
    let Some(opt) = cmd.options().iter().find(|o| slash::name(o) == opt_name && slash::autocomplete(o)) else { return };
    let Some(ch) = app.sel.channel else { return };
    let key = format!("{}:{}:{opt_name}:{raw_val}", ch.0, cmd.id);
    if state(cx).auto_key == key {
        return;
    }
    let nonce = next_nonce();
    {
        let st = state(cx);
        st.auto_key = key;
        st.auto_nonce = Some(nonce);
    }
    let mut leaf_opts = Vec::new();
    for (k, v) in slash::pairs(args) {
        if k == opt_name {
            leaf_opts.push(json!({ "name": k, "type": slash::kind(opt), "value": raw_val, "focused": true }));
        } else if let Some(o) = cmd.options().iter().find(|o| slash::name(o) == k)
            && let Ok(tv) = slash::typed(o, &v, &[])
        {
            leaf_opts.push(json!({ "name": k, "type": slash::kind(o), "value": tv }));
        }
    }
    if !leaf_opts.iter().any(|o| o.get("name").and_then(Value::as_str) == Some(opt_name.as_str())) {
        leaf_opts.push(json!({ "name": opt_name, "type": slash::kind(opt), "value": raw_val, "focused": true }));
    }
    let options = slash::wrap(&cmd.path, leaf_opts);
    let guild = app.channels.get(&ch).and_then(|c| c.guild);
    let fut = app.backend.parity(ParityRequest::Autocomplete { guild, channel: ch, command: cmd.raw.clone(), options, nonce });
    cx.spawn(async move |_, _| {
        let _ = fut.await;
    })
    .detach();
}

pub fn on_key(app: &mut PhoenixApp, key: &str, window: &mut Window, cx: &mut Context<PhoenixApp>) -> bool {
    if super::rich_input::legacy(app) {
        return false;
    }
    let Some((t, items)) = list_open(app, cx) else { return false };
    let n = items.len();
    let sel = state(cx).selected.min(n - 1);
    match key {
        "up" => state(cx).selected = (sel + n - 1) % n,
        "down" => state(cx).selected = (sel + 1) % n,
        "tab" | "enter" => fill(app, &items[sel], window, cx),
        "escape" => state(cx).dismissed = Some(t),
        _ => return false,
    }
    cx.notify();
    true
}

pub fn command_active(app: &PhoenixApp, cx: &App) -> bool {
    let t = text(app, cx);
    t.starts_with('/') && find(app, t.trim(), cx).is_some()
}

pub fn submit(app: &mut PhoenixApp, window: &mut Window, cx: &mut Context<PhoenixApp>) -> bool {
    let t = text(app, cx);
    let Some((cmd, args)) = find(app, t.trim(), cx) else { return false };
    let Some(ch) = app.sel.channel else { return false };
    if super::rich_input::legacy(app) && !cmd.builtin() {
        return false;
    }
    let auto = cx.try_global::<SlashUi>().map(|s| s.auto_choices.clone()).unwrap_or_default();
    let vals = match slash::leaf_values(&cmd.leaf, &args, &auto) {
        Ok(v) => v,
        Err(err) => {
            app.chat.error = Some(if err.option.is_empty() {
                err.message.into()
            } else {
                format!("{}: {}", err.option, err.message).into()
            });
            cx.notify();
            return true;
        }
    };
    if cmd.builtin() {
        if cmd.id == "-4" {
            let message = builtin::text(&vals, "message");
            if message.is_empty() {
                return true;
            }
            app.composer.update(cx, |s, cx| s.set_value("", window, cx));
            app.chat.error = None;
            let fut = app.backend.send_tts_message(ch, message);
            cx.spawn(async move |this, cx| match fut.await {
                Ok(m) => {
                    let _ = this.update(cx, |a, cx| a.append_message(m, cx));
                }
                Err(e) => {
                    let _ = this.update(cx, |a, cx| {
                        a.chat.error = Some(crate::t!("slash.failed", e = format!("{e:?}")));
                        cx.notify();
                    });
                }
            })
            .detach();
            cx.notify();
            return true;
        }
        if let Some(content) = builtin::content(&cmd.id, &vals) {
            app.composer.update(cx, |s, cx| s.set_value("", window, cx));
            app.chat.error = None;
            let fut = app.backend.send_message(ch, content, None);
            cx.spawn(async move |this, cx| match fut.await {
                Ok(m) => {
                    let _ = this.update(cx, |a, cx| a.append_message(m, cx));
                }
                Err(e) => {
                    let _ = this.update(cx, |a, cx| {
                        a.chat.error = Some(crate::t!("slash.failed", e = format!("{e:?}")));
                        cx.notify();
                    });
                }
            })
            .detach();
            cx.notify();
            return true;
        }
        app.composer.update(cx, |s, cx| s.set_value("", window, cx));
        app.chat.error = None;
        cx.notify();
        return true;
    }
    let options = slash::wrap(&cmd.path, vals);
    let guild = app.channels.get(&ch).and_then(|c| c.guild);
    let nonce = next_nonce();
    let bot = cmd.bot_id.or(cmd.app_id).unwrap_or(Id(0));
    command_msg::track(
        nonce,
        command_msg::Pending { channel: ch, app_name: cmd.app_name.clone(), phase: command_msg::Phase::Sending, interaction: None },
    );
    let ph = command_msg::placeholder(app, ch, nonce, bot, &cmd.name, cmd.kind, None);
    app.append_message(ph, cx);
    let fut = app.backend.parity(ParityRequest::RunCommand { guild, channel: ch, command: cmd.raw.clone(), options, nonce });
    app.composer.update(cx, |s, cx| s.set_value("", window, cx));
    app.chat.error = None;
    cx.spawn(async move |this, cx| {
        if let Err(e) = fut.await {
            let _ = this.update(cx, |a, cx| {
                command_msg::set_phase(nonce, command_msg::Phase::Failed(Some(crate::t!("slash.failed", e = format!("{e:?}")).to_string())));
                a.refresh_message(ch, Id(nonce));
                cx.notify();
            });
        }
    })
    .detach();
    cx.notify();
    true
}

pub fn render(app: &PhoenixApp, cx: &mut Context<PhoenixApp>) -> Option<AnyElement> {
    let t = text(app, cx);
    if !t.starts_with('/') || super::rich_input::legacy(app) {
        return None;
    }
    ensure_loaded(app, cx);
    let ev = phoenix_chat_ui::slash_view::Events::<PhoenixApp> { fill, fill_option };
    if let Some(q) = name_query(&t) {
        let loading = cx.try_global::<SlashUi>().is_some_and(|s| s.loading == app.sel.channel);
        let Some((_, items)) = list_open(app, cx) else {
            return loading.then(phoenix_chat_ui::slash_view::loading);
        };
        let sel = cx.try_global::<SlashUi>().map_or(0, |s| s.selected).min(items.len() - 1);
        return Some(phoenix_chat_ui::slash_view::command_list(q, &items, sel, ev, cx));
    }
    let (cmd, args) = find(app, t.trim_start(), cx)?;
    maybe_autocomplete(app, &cmd, &args, cx);
    let auto_choices = cx.try_global::<SlashUi>().map(|s| s.auto_choices.clone());
    Some(phoenix_chat_ui::slash_view::options_bar(&cmd, &args, auto_choices, ev, cx))
}
