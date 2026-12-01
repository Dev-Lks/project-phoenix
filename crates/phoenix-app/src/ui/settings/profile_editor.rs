use gpui::{AnyElement, Context, Div, FontWeight, ParentElement, SharedString, Styled, Window, div};

use super::Page;
use crate::{
    app::PhoenixApp,
    model::Id,
    presence::Profile,
    theme::z,
};

type Cx<'a> = Context<'a, PhoenixApp>;

pub use phoenix_settings_ui::editor::{Draft, EditorState, diff};
pub use phoenix_profile_ui::editor::*;
pub use phoenix_profile_ui::editor_view::EditorHost;

pub fn on_escape(s: &mut super::SettingsState) -> bool {
    if let Some(e) = s.profile.as_mut()
        && (e.switcher_open || e.palette.is_some() || e.picker.is_some() || super::game_draft::close_picker())
    {
        e.picker = None;
        e.switcher_open = false;
        e.palette = None;
        return false;
    }
    if crate::ui::unsaved::block() {
        return false;
    }
    if s.profile.as_ref().is_some_and(|e| e.modal) {
        return true;
    }
    s.profile = None;
    s.page = Page::MyAccount;
    false
}

fn ed(app: &mut PhoenixApp) -> Option<&mut EditorState> {
    app.settings.as_mut()?.profile.as_mut()
}

fn original_for(app: &PhoenixApp, scope: Option<Id>, p: Option<&Profile>) -> Draft {
    let name = match scope {
        Some(_) => p.and_then(|p| p.nick.clone()).unwrap_or_default().to_string(),
        None => app.me.display_name.to_string(),
    };
    Draft {
        name,
        pronouns: p.map(|p| p.pronouns.to_string()).unwrap_or_default(),
        bio: p.map(|p| p.bio.to_string()).unwrap_or_default(),
        theme: p.and_then(|p| p.theme),
    }
}

fn fetch(app: &mut PhoenixApp, cx: &mut Cx) {
    let Some(e) = app.settings.as_ref().and_then(|s| s.profile.as_ref()) else { return };
    let (scope, generation) = (e.scope, e.generation);
    let fut = app.backend.user_profile(app.me.id, scope);
    let wfut = app.backend.profile_widgets(app.me.id);
    let afut = app.backend.recent_activity(app.me.id);
    cx.spawn(async move |this, cx| {
        let Ok(r) = afut.await else { return };
        let _ = this.update(cx, |this, cx| {
            if let Some(e) = ed(this)
                && e.generation == generation
            {
                e.recent = r;
                cx.notify();
            }
        });
    })
    .detach();
    cx.spawn(async move |this, cx| {
        let Ok(w) = wfut.await else { return };
        let _ = this.update(cx, |this, cx| {
            if let Some(e) = ed(this)
                && e.generation == generation
            {
                e.widgets = w;
                cx.notify();
            }
        });
    })
    .detach();
    cx.spawn(async move |this, cx| {
        let res = fut.await;
        let _ = this.update(cx, |this, cx| {
            let Ok(p) = res else { return };
            let orig = original_for(this, scope, Some(&p));
            if let Some(e) = ed(this)
                && e.generation == generation
            {
                e.original = orig;
                e.theme = e.original.theme;
                e.profile = Some(p);
                e.rebuild = true;
                cx.notify();
            }
        });
    })
    .detach();
}

fn switch_scope(app: &mut PhoenixApp, scope: Option<Id>, cx: &mut Cx) {
    let orig = original_for(app, scope, None);
    if let Some(e) = ed(app) {
        let (generation, modal, tab) = (e.generation + 1, e.modal, e.tab);
        *e = EditorState::new(scope);
        e.generation = generation;
        e.modal = modal;
        e.tab = tab;
        e.original = orig;
    }
    fetch(app, cx);
    cx.notify();
}

pub fn open_scoped(app: &mut PhoenixApp, guild: Id, cx: &mut Cx) {
    let orig = original_for(app, Some(guild), None);
    let Some(s) = app.settings.as_mut() else { return };
    let generation = s.profile.as_ref().map_or(0, |e| e.generation + 1);
    let mut e = EditorState::new(Some(guild));
    e.generation = generation;
    e.original = orig;
    s.profile = Some(e);
    fetch(app, cx);
    cx.notify();
}

pub fn open_modal(app: &mut PhoenixApp, guild: Option<Id>, tab: usize, cx: &mut Cx) {
    let orig = original_for(app, guild, None);
    let mut e = EditorState::new(guild);
    e.modal = true;
    e.tab = tab;
    e.original = orig;
    app.settings = Some(super::SettingsState { page: Page::Profiles, profile: Some(e), ..Default::default() });
    fetch(app, cx);
    cx.notify();
}

fn reset(app: &mut PhoenixApp, cx: &mut Cx) {
    if let Some(e) = ed(app) {
        e.avatar = None;
        e.banner = None;
        e.theme = e.original.theme;
        e.game_drafts.clear();
        e.error = None;
        e.rebuild = true;
    }
    super::game_draft::reset();
    cx.notify();
}

fn data_uri(path: &std::path::Path) -> Option<String> {
    crate::ui::file_pick::data_uri(path)
}

fn save(app: &mut PhoenixApp, cx: &mut Cx) {
    let Some(e) = app.settings.as_ref().and_then(|s| s.profile.as_ref()) else { return };
    if e.saving {
        return;
    }
    let cur = e.current(cx);
    let scope = e.scope;
    let avatar = e.avatar.as_deref().and_then(data_uri);
    let banner = e.banner.as_deref().and_then(data_uri);
    let patch = diff(&e.original, &cur, avatar.as_deref(), banner.as_deref());
    if e.game_drafts.iter().any(|d| !d.games.is_empty()) {
        let board = crate::ui::profile_board::get(app, app.me.id, cx);
        let w = crate::actions::guard::GuardedWrite::put_profile_widgets(super::game_draft::body(&e.game_drafts, &board));
        app.blocked_write(w, cx);
    }
    if let Some(e) = ed(app) {
        e.game_drafts.clear();
    }
    super::game_draft::reset();
    if patch.is_empty() {
        cx.notify();
        return;
    }
    let fut = app.backend.update_profile(scope, patch);
    if let Some(e) = ed(app) {
        e.saving = true;
        e.error = None;
    }
    cx.notify();
    cx.spawn(async move |this, cx| {
        let res = fut.await;
        let _ = this.update(cx, |this, cx| {
            if res.is_ok() && scope.is_none() {
                this.me.display_name = cur.name.clone().into();
            }
            if let Some(e) = ed(this) {
                e.saving = false;
                match res {
                    Ok(()) => {
                        e.original = cur;
                        e.avatar = None;
                        e.banner = None;
                    }
                    Err(err) => {
                        e.error = Some(err.0.into());
                        crate::ui::unsaved::block();
                    }
                }
            }
            cx.notify();
        });
    })
    .detach();
}

impl EditorHost for PhoenixApp {
    fn editor(&self) -> Option<&EditorState> {
        self.settings.as_ref()?.profile.as_ref()
    }
    fn editor_mut(&mut self) -> Option<&mut EditorState> {
        ed(self)
    }
    fn editor_init(&mut self, cx: &mut Cx) {
        let orig = original_for(self, None, None);
        if let Some(s) = self.settings.as_mut()
            && s.profile.is_none()
        {
            let mut e = EditorState::new(None);
            e.original = orig;
            s.profile = Some(e);
        }
        fetch(self, cx);
        cx.notify();
    }
    fn editor_switch_scope(&mut self, scope: Option<Id>, cx: &mut Cx) {
        switch_scope(self, scope, cx)
    }
    fn editor_reset(&mut self, cx: &mut Cx) {
        reset(self, cx)
    }
    fn editor_save(&mut self, cx: &mut Cx) {
        save(self, cx)
    }
    fn editor_name_text(&self, text: SharedString, size: f32) -> AnyElement {
        crate::fonts::name_text(text, Some(&self.me), size)
    }
    fn open_collectibles(&mut self, kind: super::collectibles::Kind, cx: &mut Cx) {
        phoenix_profile_ui::collectible_picker::open(self, kind, cx)
    }
    fn editor_collectible_picker(&self, cx: &mut Cx) -> Option<AnyElement> {
        let e = self.editor()?;
        phoenix_profile_ui::collectible_picker::render(self, e, cx)
    }
    fn editor_widget_add(&self, viewport_h: f32, cx: &mut Cx) -> Option<AnyElement> {
        let e = self.editor()?;
        super::widget_add::modal(taken_kinds(self, e, cx), viewport_h, super::widget_add::add_draft, cx)
    }
    fn editor_game_drafts(&self, strong: gpui::Hsla, muted: gpui::Hsla, card: gpui::Hsla, cx: &mut Cx) -> Vec<Div> {
        let Some(e) = self.editor() else { return Vec::new() };
        super::game_draft::render(&e.game_drafts, &super::game_draft::Colors { strong, muted, card }, cx)
    }
    fn editor_effect(&self, c: &super::collectibles::Collectible, w: f32, cx: &mut Cx) -> Option<AnyElement> {
        crate::ui::profile_fx::effect(self, c, w, cx)
    }
    fn editor_roles(&self, scope: Option<Id>, cx: &mut Cx) -> Option<Div> {
        crate::ui::profile::roles_section(self, scope, self.me.id, cx)
    }
    fn editor_status(&self, scope: Option<Id>, themed: bool, cx: &mut Cx) -> Option<AnyElement> {
        let me = self.me.id;
        crate::ui::profile_toolbar::status(self, me, scope, crate::ui::profile_toolbar::Layout::Modal, themed, crate::ui::profile::info(self, me, scope).custom, cx)
    }
    fn editor_current_activity(&self, scope: Option<Id>, col: crate::ui::profile_voice::Colors, cx: &mut Cx) -> Option<Div> {
        current_activity(self, scope, col, cx)
    }
    fn streamer_hides_info(&self) -> bool {
        self.prefs.local.streamer_hides_info()
    }
    fn close_settings(&mut self) {
        self.settings = None;
    }
    fn close_profile_page(&mut self) {
        if let Some(s) = self.settings.as_mut() {
            s.profile = None;
            s.page = Page::MyAccount;
        }
    }
    fn unsaved_block() -> bool {
        crate::ui::unsaved::block()
    }
}

fn taken_kinds(app: &PhoenixApp, e: &EditorState, cx: &mut Cx) -> Vec<&'static str> {
    let board = crate::ui::profile_board::get(app, app.me.id, cx);
    e.game_drafts.iter().map(|d| d.kind).chain(board.games.iter().filter(|g| !g.games.is_empty()).map(|g| super::game_draft::kind_str(g.kind))).collect()
}

fn current_activity(app: &PhoenixApp, scope: Option<Id>, col: crate::ui::profile_voice::Colors, cx: &mut Cx) -> Option<Div> {
    let me = app.me.id;
    let i = crate::ui::profile::info(app, me, scope);
    let offline = matches!(i.presence, crate::model::Presence::Offline);
    if offline {
        return None;
    }
    let mut cards: Vec<AnyElement> = i.acts.iter().filter_map(|a| crate::ui::profile::activity_block(a, true, false)).collect();
    let entity = cx.entity();
    match crate::ui::voice_row::stream_activity_card(app, me, entity.clone(), cx) {
        Some(card) => cards.push(card),
        None => cards.extend(crate::ui::profile_voice::card(app, me, col, entity)),
    }
    (!cards.is_empty()).then(|| {
        div()
            .flex()
            .flex_col()
            .gap(z(8.))
            .child(div().text_size(z(12.)).line_height(z(16.)).font_weight(FontWeight::MEDIUM).text_color(col.subtle).child(crate::t!("profile.current_activity")))
            .children(cards)
    })
}

pub fn render(app: &PhoenixApp, window: &mut Window, cx: &mut Cx) -> AnyElement {
    phoenix_profile_ui::editor_view::render(app, window, cx)
}

#[cfg(test)]
mod tests {
    use phoenix_backend::types::profile_editor::ProfilePatch;

    #[test]
    fn guild_patch_goes_to_member_endpoint_body() {
        let p = ProfilePatch { display_name: Some("Nick".into()), bio: Some("b".into()), ..Default::default() };
        let (acct, prof) = crate::discord_backend::profile_edit_bodies(true, &p);
        assert_eq!(acct.get("nick").and_then(|v| v.as_str()), Some("Nick"));
        assert_eq!(acct.get("bio").and_then(|v| v.as_str()), Some("b"));
        assert!(prof.is_empty());
        let (acct, prof) = crate::discord_backend::profile_edit_bodies(false, &p);
        assert_eq!(acct.get("global_name").and_then(|v| v.as_str()), Some("Nick"));
        assert_eq!(prof.get("bio").and_then(|v| v.as_str()), Some("b"));
    }
}
