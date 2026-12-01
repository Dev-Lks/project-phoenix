pub mod mock;

pub use phoenix_server_pages_ui::*;

use gpui::{AnyElement, Context, Window, prelude::*};
use gpui_component::input::{InputState, TextareaState};

use crate::{app::PhoenixApp, model::Id};

impl Host for PhoenixApp {
    fn guild_deleted(&mut self, guild: Id, cx: &mut Context<Self>) {
        self.handle_event(crate::backend::AppEvent::GuildDelete(guild), cx);
    }

    fn profile_bio(bio: &str, clamp: bool, color: gpui::Hsla) -> gpui::Div {
        crate::ui::profile_bio::bio(bio, clamp, color)
    }

    fn checkbox(on: bool) -> gpui::Div {
        crate::ui::community::checkbox(on)
    }

    fn member_nick_in(&self, guild: Option<Id>, user: Id) -> Option<gpui::SharedString> {
        PhoenixApp::member_nick_in(self, guild, user)
    }

    fn tag_adopted(&self, guild: Id) -> bool {
        crate::ui::modals::guild_tag::adopted(self, guild)
    }

    fn tag_chip(tag: &str, badge: Option<AnyElement>) -> gpui::Div {
        crate::ui::modals::guild_tag::chip_with(tag, badge, &crate::ui::modals::guild_tag::PREVIEW_CHIP)
    }

    fn tag_message_row(face: AnyElement, name: gpui::SharedString, name_color: usize, message: gpui::SharedString, deco: Option<AnyElement>, focused: bool) -> gpui::Div {
        crate::ui::modals::guild_tag::message_row(face, name, name_color, message, deco, focused)
    }

    fn tag_preview(lily_chip: AnyElement) -> gpui::Div {
        crate::ui::modals::guild_tag::preview_with(lily_chip)
    }

    fn open_boost_layer(guild: Id) {
        crate::ui::boost_layer::open(guild);
    }

    fn onboarding_wizard(&self, guild: Id, ob: &serde_json::Value, cx: &mut Context<Self>) -> AnyElement {
        onboarding::wizard(self, guild, ob, cx)
    }

    fn open_onboarding_preview(&mut self, guild: Id, onboarding: serde_json::Value, cx: &mut Context<Self>) {
        crate::ui::join_flow::open_onboarding_preview(guild, crate::ui::join_flow::parse_onboarding(&onboarding), cx);
    }

    fn field_label(label: gpui::SharedString, required: bool) -> gpui::Div {
        crate::ui::modals::field_label(label, required)
    }

    fn play_pcm(pcm: std::sync::Arc<phoenix_voice::audio::effects::Pcm>, volume: f32) -> Option<phoenix_voice::audio::effects::Handle> {
        crate::sounds::play_pcm(pcm, volume)
    }

    fn open_expr_emoji_picker(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        crate::ui::pickers::open(self, crate::ui::pickers::Tab::Emoji, crate::ui::pickers::EmojiTarget::ExprUpload, window, cx);
    }

    fn open_guide_emoji_picker(&mut self, answer: bool, window: &mut Window, cx: &mut Context<Self>) {
        let target = if answer { crate::ui::pickers::EmojiTarget::GuideAnswer } else { crate::ui::pickers::EmojiTarget::GuideTask };
        crate::ui::pickers::open(self, crate::ui::pickers::Tab::Emoji, target, window, cx);
    }

    fn volume_slider(id: &'static str, frac: f32, bubble: gpui::SharedString, on: OnSlide<Self>, cx: &mut Context<Self>) -> AnyElement {
        crate::ui::settings::voice::slider(id, frac, bubble, None, on, cx).into_any_element()
    }
}

pub fn prepare(window: &mut Window, cx: &mut Context<PhoenixApp>) {
    tag_colors::sync_hex(window, cx);
    let areas = with(|s| std::mem::take(&mut s.want_area));
    for (g, k, init, rows) in areas {
        let e = cx.new(|cx| TextareaState::new(window, cx).auto_grow(rows.max(1), 12).default_value(init));
        let sub = cx.observe(&e, |_, _, cx| cx.notify());
        with(|s| {
            s.areas.insert((g, k), e);
            s.subs.push(sub);
        });
    }
    let want = with(|s| std::mem::take(&mut s.want));
    if want.is_empty() {
        return;
    }
    for (g, k, init) in want {
        let e = cx.new(|cx| {
            let st = InputState::new(window, cx).masked(k == "delete-mfa-code");
            if k == "tag" { st.placeholder(tag::PLACEHOLDER) } else { st }
        });
        if !init.is_empty() {
            e.update(cx, |s, cx| s.set_value(init, window, cx));
        }
        let enter_key = (g, k.clone());
        let sub = cx.subscribe_in(&e, window, move |_, st, ev: &gpui_component::input::InputEvent, w, cx| match ev {
            gpui_component::input::InputEvent::Change if enter_key.1 == "tag" => {
                let v = st.read(cx).value().to_string();
                let clamped = tag::clamp_tag(&v);
                if clamped != v {
                    st.update(cx, |s, cx| s.set_value(clamped, w, cx));
                }
                cx.notify();
            }
            gpui_component::input::InputEvent::Change => cx.notify(),
            gpui_component::input::InputEvent::PressEnter { .. } if enter_key.1.starts_with("am-rx:") => {
                let v = st.read(cx).value().trim().to_owned();
                if !v.is_empty() {
                    automod::add_regex(&v);
                    st.update(cx, |s, cx| s.set_value("", w, cx));
                }
                cx.notify();
            }
            _ => {}
        });
        with(|s| {
            s.inputs.insert((g, k), e);
            s.subs.push(sub);
        });
    }
    cx.notify();
}

pub fn open_sub(guild: Id, s: &str) {
    match s {
        "verification" => {
            set_sub(guild, safety::SECTION, Sub::DmSpam);
            open_modal(guild, "verification");
        }
        "wizard" => set_flag(guild, "onboarding-wizard", true),
        w if w.starts_with("community-wizard") => community::request_wizard(w.split(':').nth(1).and_then(|n| n.parse().ok()).unwrap_or(0)),
        w if w.starts_with("upload-sticker") || w.starts_with("upload-sound") => {
            let (kind, path) = w.split_once('=').unwrap_or((w, ""));
            if kind == "upload-sound" {
                expr_upload::open_sound(guild);
            } else {
                expr_upload::open_sticker(guild, kind == "upload-sticker-partnered");
            }
            let (path, play) = path.split_once("#play=").map_or((path, None), |(p, ms)| (p, ms.parse::<f64>().ok()));
            if !path.is_empty() {
                expr_upload::load_path(std::path::Path::new(path));
            }
            if let Some(ms) = play {
                expr_upload::play_silent_from::<PhoenixApp>(ms);
            }
        }
        w if w.starts_with("wizard:") => {
            set_flag(guild, "onboarding-wizard", true);
            let mut parts = w.split(':').skip(1);
            onboarding::set_step(guild, parts.next().and_then(|n| n.parse::<usize>().ok()).unwrap_or(1).saturating_sub(1));
            match parts.next() {
                Some("tip") => {}
                Some(spec) => {
                    onboarding::dismiss_tips(guild);
                    guide_editors::request(guild, spec);
                }
                None => onboarding::dismiss_tips(guild),
            }
        }
        _ => {
            if let Some((section, sub)) = parse_sub(s) {
                set_sub(guild, section, sub);
            }
        }
    }
}

pub fn content(app: &PhoenixApp, guild: Id, key: &str, cx: &mut Context<PhoenixApp>) -> Option<AnyElement> {
    let page = match key {
        "menu.gs.tag" => tag::render(app, guild, cx),
        "menu.gs.boost_perks" => boost::render(app, guild, cx),
        "menu.gs.integrations" => integrations::render(app, guild, cx),
        "menu.gs.safety" => safety::render(app, guild, cx),
        "menu.gs.community" => community::render(app, guild, cx),
        "menu.gs.onboarding" => community::onboarding(app, guild, cx),
        "menu.gs.analytics" => analytics::render(app, guild, cx),
        "menu.gs.discovery" => presence::render(app, guild, cx),
        "menu.gs.templates" => template::render(app, guild, cx),
        "menu.gs.delete" => delete::render(app, guild, cx),
        _ => return None,
    };
    Some(page)
}

pub fn notice(app: &PhoenixApp, guild: Id, key: &str, cx: &mut Context<PhoenixApp>) -> Option<AnyElement> {
    match key {
        "menu.gs.onboarding" => onboarding::notice(app, guild, cx),
        "menu.gs.community" => community::notice(app, guild, cx),
        "menu.gs.tag" => tag::notice(app, guild, cx),
        _ => None,
    }
}

pub fn modal(app: &PhoenixApp, cx: &mut Context<PhoenixApp>) -> Option<AnyElement> {
    if let Some(m) = expr_upload::render(cx) {
        return Some(m);
    }
    if let Some((guild, m)) = with(|s| s.menu.clone()) {
        return Some(automod::rule_menu(guild, m, cx));
    }
    let (guild, which) = with(|s| s.modal)?;
    match which {
        "delete" => Some(delete::modal(app, guild, cx)),
        "verification" => Some(safety::verification_modal(app, guild, cx)),
        "obw-editor" => guide_editors::modal(app, guild, cx),
        "community-wizard" => community::wizard_modal(app, cx),
        "community-disable" => Some(community::disable_modal(guild, cx)),
        _ => None,
    }
}

pub fn escape() -> bool {
    if let Some((guild, "delete")) = with(|s| s.modal) {
        delete::cancel(guild);
        return true;
    }
    with(|s| s.menu.take().is_some() || s.modal.take().is_some())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn open_sub_routes() {
        let g = Id(78);
        open_sub(g, "app:7");
        assert_eq!(sub(g, "menu.gs.integrations"), Sub::App("7".into()));
    }
}
