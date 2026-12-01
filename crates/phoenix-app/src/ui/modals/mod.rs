pub mod accept_invite;
pub mod add_account;
pub mod account_edit;
pub mod accounts;
pub mod app_install;
pub mod burst_upsell;
pub mod active_threads;
pub use phoenix_modals_ui::channel_overview;
pub use phoenix_modals_ui::channel_perms;
pub use phoenix_modals_ui::channel_perms_data;
pub mod channel_settings;
pub use phoenix_modals_ui::create_channel;
pub mod create_event;
pub use phoenix_modals_ui::countries;
pub mod custom_status;
pub mod follow;
pub mod forward;
pub mod friend_requests;
pub mod gdm;
pub mod gdm_cleanup;
pub mod gift_nitro;
pub mod go_live;
pub mod ignore;
pub mod guild_notify;
pub mod guild_tag;
pub mod leave_link;
pub mod member;
pub mod nickname;
pub mod poll_create;
pub use phoenix_modals_ui::privacy;
pub mod reactions;
pub mod report;
pub mod report_raid;
pub use phoenix_modals_ui::server_settings;
#[cfg(test)]
mod server_settings_tests;
pub use phoenix_modals_ui::settings_form;
pub mod settings_layout {
    pub use phoenix_modals_ui::settings_layout::*;

    pub type Act = phoenix_modals_ui::settings_layout::Act<crate::app::PhoenixApp>;
    pub type Pick = phoenix_modals_ui::settings_layout::Pick<crate::app::PhoenixApp>;
}
pub mod stream_feedback {
    pub use phoenix_modals_ui::stream_feedback::*;

    pub fn open() {
        crate::actions::open_modal(super::Modal::StreamFeedback(State::default()), None);
    }
}
pub mod update;
pub mod voice_pick;
pub mod voice_status;
pub use phoenix_modals_ui::webhooks;

use std::rc::Rc;

use gpui::{AnyElement, Context, Entity, FontWeight, IntoElement, ParentElement, SharedString, Styled, Window, div, prelude::*};
use gpui_component::input::{InputState, TextareaState};

pub use phoenix_modals_ui::card::{area_box, card, card_bare, card_max, card_rich, card_with, close_action, input_box, strong_ranges};

use crate::{
    actions::{close_modal, with_modal},
    app::PhoenixApp,
    model::Id,
    theme::{c, generated::idx, tok, z},
    ui::controls::{BtnKind, button},
};

pub type Submit = Rc<dyn Fn(&mut PhoenixApp, Vec<String>, Option<usize>, &mut Context<PhoenixApp>)>;

pub struct Field {
    pub label: SharedString,
    pub placeholder: SharedString,
    pub initial: String,
    pub input: Option<Entity<InputState>>,
    pub rows: usize,
    pub area: Option<Entity<TextareaState>>,
    pub max_len: Option<usize>,
    pub disabled: bool,
    pub required: bool,
    limit: Option<gpui::Subscription>,
}

impl Field {
    pub fn new(label: SharedString, placeholder: SharedString, initial: impl Into<String>) -> Self {
        Self { label, placeholder, initial: initial.into(), input: None, rows: 1, area: None, max_len: None, disabled: false, required: false, limit: None }
    }

    pub fn rows(mut self, rows: usize) -> Self {
        self.rows = rows.max(1);
        self
    }

    pub fn required(mut self) -> Self {
        self.required = true;
        self
    }

    pub fn disabled(mut self) -> Self {
        self.disabled = true;
        self
    }

    pub fn max_len(mut self, utf16_units: usize) -> Self {
        self.max_len = Some(utf16_units);
        self
    }

    fn value(&self, cx: &gpui::App) -> String {
        match (&self.area, &self.input) {
            (Some(a), _) => a.read(cx).value().to_string(),
            (None, Some(i)) => i.read(cx).value().to_string(),
            _ => String::new(),
        }
    }
}

pub struct Form {
    pub title: SharedString,
    pub subtitle: Option<SharedString>,
    pub fields: Vec<Field>,
    pub choices: Vec<SharedString>,
    pub choice: Option<usize>,
    pub check: Option<(SharedString, bool)>,
    pub submit: SharedString,
    pub danger: bool,
    pub on_submit: Submit,
    pub preview: Option<(gpui::ImageSource, u32, u32)>,
    pub width: f32,
}

pub enum Modal {
    Form(Form),
    Forward(forward::Forward),
    Reactions(reactions::Reactions),
    Report(report::Report),
    FollowSuccess { line: usize, art: usize },
    CameraPreview,
    DeviceSuggest(crate::ui::device_suggest::Suggest),
    Call { channel: Id, user: Id },
    ServerSettings(Box<server_settings::State>),
    CreateChannel(create_channel::State),
    ChannelSettings(Box<channel_settings::State>),
    Privacy(privacy::Privacy),
    Security(privacy::Security),
    GuildNotify(guild_notify::State),
    CreatePoll(poll_create::State),
    GoLive(go_live::State),
    LeaveLink(leave_link::State),
    AcceptInvite(Box<accept_invite::State>),
    ReportRaid(report_raid::State),
    GuildTagAdopt(Id),
    Follow(follow::State),
    EditGroup(gdm::EditGroup),
    GroupInvites(gdm::Invites),
    FolderSettings(gdm::Folder),
    Schedule(crate::ui::chat::scheduled::Picker),
    Nickname(nickname::Nickname),
    CreateEvent(Box<create_event::State>),
    FavThreads(crate::ui::favorites::ThreadSettings),
    SwitchAccounts,
    AddAccount,
    Ignore(crate::model::Id),
    GdmCleanup(gdm_cleanup::Cleanup),
    CustomStatus(custom_status::CustomStatus),
    ActiveThreads(crate::model::Id),
    PlaintextFull { url: SharedString, filename: SharedString, size: u64, viewport: Option<gpui::Size<gpui::Pixels>> },
    SpamRequests,
    ClearPending(usize),
    AcceptStranger(crate::model::Id),
    GiftNitro(gift_nitro::State),
    Update,
    Account(account_edit::State),
    StreamFeedback(stream_feedback::State),
    ShopProduct(Box<phoenix_api::rest::collectibles::LookSku>),
    ShopPurchase(Box<crate::ui::shop_buy::State>),
    QuestVideo(Box<crate::ui::quests_page::Quest>),
    QuestDisclosure(Box<crate::ui::quests_page::Quest>),
    BurstUpsell,
    VoiceStatus(voice_status::State),
    VoicePick(voice_pick::VoicePick),
    VoiceSwitch(voice_pick::VoiceSwitch),
    AppInstall(Box<app_install::State>),
}

fn visit_state(f: &mut dyn FnMut(&mut dyn std::any::Any) -> bool) {
    with_modal(|m| match m {
        Some(Modal::Privacy(p)) => {
            f(p);
        }
        Some(Modal::Security(s)) => {
            f(s);
        }
        Some(Modal::StreamFeedback(s)) => {
            f(s);
        }
        Some(Modal::CreateChannel(s)) => {
            f(s);
        }
        Some(Modal::ChannelSettings(cs)) => {
            if let Some(s) = cs.security.as_mut()
                && f(s)
            {
                return;
            }
            f(cs);
        }
        Some(Modal::ServerSettings(ss)) => {
            if let Some(s) = ss.security.as_mut()
                && f(s)
            {
                return;
            }
            f(ss.as_mut());
        }
        _ => {}
    });
}

pub fn prepare(window: &mut Window, cx: &mut Context<PhoenixApp>) {
    phoenix_modals_ui::slot::install(visit_state);
    phoenix_modals_ui::server_settings::hooks::install(&SERVER_SETTINGS_HOOKS);
    crate::ui::server_pages::prepare(window, cx);
    with_modal(|m| {
        if let Some(Modal::ChannelSettings(s)) = m {
            channel_settings::prepare_area(s, window, cx);
        } else if let Some(Modal::CreatePoll(s)) = m {
            poll_create::prepare(s, window, cx);
        } else if let Some(Modal::Nickname(s)) = m {
            nickname::prepare(s, window, cx);
        } else if let Some(Modal::CreateEvent(s)) = m {
            create_event::prepare(s, window, cx);
        } else if let Some(Modal::VoiceStatus(s)) = m {
            voice_status::prepare(s, window, cx);
        }
    });
    with_modal(|m| {
        if let Some(Modal::Form(f)) = m {
            for fl in f.fields.iter_mut().filter(|fl| fl.rows > 1 && fl.area.is_none()) {
                let (ph, rows) = (fl.placeholder.clone(), fl.rows);
                let val = match fl.max_len {
                    Some(max) => truncate_utf16(&fl.initial, max).to_owned(),
                    None => fl.initial.clone(),
                };
                let area = cx.new(|cx| TextareaState::new(window, cx).auto_grow(rows, rows).placeholder(ph).default_value(val.clone()));
                if let Some(max) = fl.max_len {
                    let last = Rc::new(std::cell::RefCell::new(val));
                    fl.limit = Some(cx.subscribe_in(&area, window, move |_, st, ev: &gpui_component::input::InputEvent, window, cx| {
                        if !matches!(ev, gpui_component::input::InputEvent::Change) {
                            return;
                        }
                        let now = st.read(cx).value().to_string();
                        let clamped = clamp_insert(&last.borrow(), &now, max);
                        match clamped {
                            Some((text, cursor)) => {
                                st.update(cx, |s, cx| {
                                    s.set_value(text.clone(), window, cx);
                                    s.set_selected_range(cursor..cursor, cx);
                                });
                                *last.borrow_mut() = text;
                            }
                            None => *last.borrow_mut() = now,
                        }
                    }));
                }
                fl.area = Some(area);
            }
        }
    });
    with_modal(|m| {
        if let Some(Modal::ServerSettings(s)) = m {
            server_settings::prepare(s.as_mut(), window, cx);
        }
    });
    with_modal(|m| {
        if let Some(Modal::Account(s)) = m {
            account_edit::prepare(s, window, cx);
        }
    });
    let vp = window.viewport_size();
    let mut mk = |placeholder: SharedString, initial: &str, focus: bool| {
        let i = cx.new(|cx| InputState::new(window, cx).placeholder(placeholder));
        if !initial.is_empty() {
            let v = initial.to_owned();
            i.update(cx, |s, cx| s.set_value(v, window, cx));
        }
        if focus {
            i.update(cx, |s, cx| s.focus(window, cx));
        }
        i
    };
    with_modal(|m| match m {
        Some(Modal::Form(f)) => {
            for (n, fl) in f.fields.iter_mut().enumerate() {
                if fl.rows == 1 && fl.input.is_none() {
                    fl.input = Some(mk(fl.placeholder.clone(), &fl.initial, n == 0 && !fl.disabled));
                }
            }
        }
        Some(Modal::Forward(f)) => {
            if f.search.is_none() {
                let ph = if f.favorites { crate::t!("fav.add_search") } else { crate::t!("fwd.search") };
                f.search = Some(mk(ph, "", true));
            }
            if f.comment.is_none() && !f.favorites {
                f.comment = Some(mk(crate::t!("fwd.comment"), "", false));
            }
        }
        Some(Modal::CreateChannel(s)) => create_channel::prepare(s, &mut mk),
        Some(Modal::ChannelSettings(s)) => channel_settings::prepare(s, &mut mk),
        Some(Modal::Report(r)) => r.viewport = Some(vp),
        Some(m @ (Modal::EditGroup(_) | Modal::FolderSettings(_))) => gdm::prepare(m, &mut mk),
        Some(Modal::GoLive(g)) => g.viewport = Some(vp),
        Some(Modal::PlaintextFull { viewport, .. }) => *viewport = Some(vp),
        Some(Modal::CustomStatus(s)) => custom_status::prepare(s, &mut mk),
        Some(Modal::GuildNotify(s)) => guild_notify::prepare(s, &mut mk),
        Some(Modal::VoicePick(p)) if p.search.is_none() => {
            p.search = Some(mk(crate::t!("kb.search_channel"), "", true));
        }
        _ => {}
    });
}

pub fn render(app: &PhoenixApp, cx: &mut Context<PhoenixApp>) -> Option<AnyElement> {
    poll_create::restore_if_dismissed();
    if with_modal(|m| matches!(m, Some(Modal::SpamRequests))) && friend_requests::other_requests(&app.nav.relationships).is_empty() {
        close_modal();
    }
    with_modal(|m| {
        Some(match m.as_ref()? {
            Modal::Form(f) => form(f, cx),
            Modal::Forward(f) => forward::render(app, f, cx),
            Modal::Reactions(r) => reactions::render(app, r, cx),
            Modal::Report(r) => report::render(app, r, cx),
            Modal::FollowSuccess { line, art } => follow::success(*line, *art, cx),
            Modal::CameraPreview => crate::ui::camera_preview::render(app, cx),
            Modal::DeviceSuggest(s) => crate::ui::device_suggest::render(s, cx),
            Modal::Call { channel, user } => member::call_card(app, *channel, *user, cx),
            Modal::ServerSettings(s) => server_settings::render(app, s.as_ref(), cx),
            Modal::CreateChannel(s) => create_channel::render(app, s, cx),
            Modal::ChannelSettings(s) => channel_settings::render(app, s, cx),
            Modal::Privacy(p) => privacy::render_privacy(app, p, cx),
            Modal::Security(s) => privacy::render_security(s, cx),
            Modal::GuildNotify(s) => guild_notify::render(app, s, cx),
            Modal::CreatePoll(s) => poll_create::render(app, s, cx),
            Modal::GoLive(s) => go_live::render(app, s, cx),
            Modal::LeaveLink(s) => leave_link::render(s, cx),
            Modal::AcceptInvite(s) => accept_invite::render(app, s, cx),
            Modal::AppInstall(s) => app_install::render(app, s, cx),
            Modal::ReportRaid(s) => report_raid::render(s, cx),
            Modal::GuildTagAdopt(g) => guild_tag::render(app, *g, cx),
            Modal::StreamFeedback(s) => stream_feedback::render(s, cx),
            Modal::Follow(s) => follow::render(app, s, cx),
            Modal::EditGroup(g) => gdm::render_edit_group(g, cx),
            Modal::GroupInvites(s) => gdm::render_invites(s, cx),
            Modal::FolderSettings(f) => gdm::render_folder(f, cx),
            Modal::Schedule(p) => crate::ui::chat::scheduled::render(p, cx),
            Modal::Nickname(s) => nickname::render(s, cx),
            Modal::CreateEvent(s) => create_event::render(app, s, cx),
            Modal::FavThreads(s) => crate::ui::favorites::render_thread_settings(s, cx),
            Modal::SwitchAccounts => accounts::render(app, cx),
            Modal::AddAccount => return None,
            Modal::Ignore(u) => ignore::render(app, *u, cx),
            Modal::GdmCleanup(s) => gdm_cleanup::render(app, s, cx),
            Modal::CustomStatus(s) => custom_status::render(app, s, cx),
            Modal::ActiveThreads(g) => active_threads::render(app, *g, cx),
            Modal::PlaintextFull { url, filename, size, viewport } => crate::ui::chat::plaintext::render_full(url, filename, *size, *viewport, cx),
            Modal::SpamRequests => friend_requests::render_spam(app, cx),
            Modal::ClearPending(n) => friend_requests::render_clear(*n, cx),
            Modal::AcceptStranger(u) => friend_requests::render_stranger(*u, cx),
            Modal::GiftNitro(s) => gift_nitro::render(app, s, cx),
            Modal::Update => update::render(app, cx),
            Modal::Account(s) => account_edit::render(app, s, cx),
            Modal::ShopProduct(l) => crate::ui::shop_pdp::render(app, l, cx),
            Modal::ShopPurchase(s) => crate::ui::shop_buy::render(app, s, cx),
            Modal::QuestVideo(q) => crate::ui::quest_modals::render_video(q, cx),
            Modal::QuestDisclosure(q) => crate::ui::quest_modals::render_disclosure(q, cx),
            Modal::BurstUpsell => burst_upsell::render(cx),
            Modal::VoiceStatus(s) => voice_status::render(s, cx),
            Modal::VoicePick(p) => voice_pick::render_pick(app, p, cx),
            Modal::VoiceSwitch(s) => voice_pick::render_switch(app, s, cx),
        })
    })
}

fn utf16_len(s: &str) -> usize {
    s.chars().map(char::len_utf16).sum()
}

fn truncate_utf16(s: &str, max: usize) -> &str {
    let mut units = 0;
    for (i, ch) in s.char_indices() {
        units += ch.len_utf16();
        if units > max {
            return &s[..i];
        }
    }
    s
}

pub(crate) fn clamp_insert(old: &str, new: &str, max: usize) -> Option<(String, usize)> {
    if utf16_len(new) <= max {
        return None;
    }
    let prefix = old.char_indices().zip(new.chars()).take_while(|((_, a), b)| a == b).last().map_or(0, |((i, a), _)| i + a.len_utf8());
    let suffix = old[prefix..]
        .chars()
        .rev()
        .zip(new[prefix..].chars().rev())
        .take_while(|(a, b)| a == b)
        .map(|(a, _)| a.len_utf8())
        .sum::<usize>();
    let inserted = &new[prefix..new.len() - suffix];
    let kept = utf16_len(&new[..prefix]) + utf16_len(&new[new.len() - suffix..]);
    let fit = truncate_utf16(inserted, max.saturating_sub(kept));
    let mut text = String::with_capacity(prefix + fit.len() + suffix);
    text.push_str(&new[..prefix]);
    text.push_str(fit);
    text.push_str(&new[new.len() - suffix..]);
    if utf16_len(&text) > max {
        let t = truncate_utf16(&text, max).to_owned();
        let cursor = t.len();
        return Some((t, cursor));
    }
    Some((text, prefix + fit.len()))
}


fn disabled_input_box(i: &Entity<InputState>) -> gpui::Div {
    input_box(i).opacity(0.5).child(div().absolute().inset_0().cursor(gpui::CursorStyle::OperationNotAllowed).on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())).relative()
}


pub fn field_label(t: SharedString, required: bool) -> gpui::Div {
    div()
        .flex()
        .gap(z(4.))
        .mb(z(8.))
        .text_size(z(16.))
        .line_height(z(20.))
        .child(div().font_weight(FontWeight::MEDIUM).text_color(c(tok(idx::TEXT_STRONG))).child(t))
        .when(required, |d| d.child(div().text_color(c(tok(idx::TEXT_FEEDBACK_CRITICAL))).child("*")))
}

pub fn label(t: SharedString) -> gpui::Div {
    field_label(t, false)
}

pub fn values(f: &Form, cx: &gpui::App) -> Vec<String> {
    let mut v: Vec<String> = f.fields.iter().map(|fl| fl.value(cx)).collect();
    if let Some((_, on)) = &f.check {
        v.push(if *on { "1" } else { "0" }.to_string());
    }
    v
}

fn form(f: &Form, cx: &mut Context<PhoenixApp>) -> AnyElement {
    let mut body = div().flex().flex_col().gap(z(16.));
    if let Some((im, iw, ih)) = &f.preview {
        let (w, h) = crate::media::fit(*iw, *ih, f.width - 80., 150.);
        body = body.child(div().mt(z(8.)).ml(z(16.)).child(gpui::img(im.clone()).w(z(w)).h(z(h)).object_fit(gpui::ObjectFit::Contain)));
    }
    for (n, fl) in f.fields.iter().enumerate() {
        let mut col = div().id(("aform-field", n)).flex().flex_col().child(field_label(fl.label.clone(), fl.required));
        if let Some(a) = &fl.area {
            col = col.child(area_box(a, fl.rows));
        } else if let Some(i) = &fl.input {
            col = col.child(if fl.disabled { disabled_input_box(i) } else { input_box(i) });
        }
        body = body.child(col);
    }
    for (n, ch) in f.choices.iter().enumerate() {
        let on = f.choice == Some(n);
        body = body.child(crate::ui::controls::radio_option(("aform-choice", n), ch.clone(), on).on_click(cx.listener(move |_, _, _, cx| {
            with_modal(|m| {
                if let Some(Modal::Form(f)) = m {
                    f.choice = Some(n);
                }
            });
            cx.notify();
        })));
    }
    if let Some((text, on)) = f.check.clone() {
        body = body.child(crate::ui::controls::checkbox_option("aform-check", text, on).on_click(cx.listener(move |_, _, _, cx| {
            with_modal(|m| {
                if let Some(Modal::Form(f)) = m
                    && let Some((_, v)) = &mut f.check
                {
                    *v = !*v;
                }
            });
            cx.notify();
        })));
    }
    let alert = f.fields.is_empty() && f.choices.is_empty() && (f.submit == crate::t!("common.okay") || f.submit == crate::t!("forum.got_it"));
    let footer = div()
        .flex()
        .gap(z(8.))
        .when(!alert, |d| {
            d.child(button("aform-cancel", crate::t!("common.cancel"), BtnKind::Secondary).on_click({
                let close = close_action(cx);
                move |_, w, cx| close(w, cx)
            }))
        })
        .child(
            button("aform-submit", f.submit.clone(), if f.danger { BtnKind::Critical } else { BtnKind::Primary }).on_click(cx.listener(|a, _, _, cx| {
                let taken = with_modal(|m| match m.take() {
                    Some(Modal::Form(f)) => Some(f),
                    other => {
                        *m = other;
                        None
                    }
                });
                if let Some(f) = taken {
                    let vals = values(&f, cx);
                    (f.on_submit)(a, vals, f.choice, cx);
                }
                cx.notify();
            })),
        );
    card(f.width, f.title.clone(), f.subtitle.clone(), body.into_any_element(), Some(footer.into_any_element()), cx)
}

static SERVER_SETTINGS_HOOKS: phoenix_modals_ui::server_settings::hooks::Hooks = phoenix_modals_ui::server_settings::hooks::Hooks {
    user_menu: crate::ui::user_menu::open,
    close_modal: crate::actions::close_modal,
    open_app_directory: || crate::ui::discovery::open(crate::ui::discovery::Tab::Apps),
    open_dm_spam: |g| crate::ui::server_pages::set_sub(g, crate::ui::server_pages::safety::SECTION, crate::ui::server_pages::Sub::DmSpam),
    role_menu: |guild, role, pos, w| crate::ui::extra_menus::open(crate::ui::extra_menus::Target::Role { guild, role }, pos, w),
    boost_layer: crate::ui::boost_layer::open,
    open_sticker: crate::ui::server_pages::expr_upload::open_sticker,
    open_sound: crate::ui::server_pages::expr_upload::open_sound,
    cached: crate::ui::server_pages::cached,
    mention_content: crate::ui::chat::rich_input::content,
    render_token: crate::ui::chat::rich_input::render_token,
    discovery_card: |c, w, h| {
        let card = crate::ui::discovery::StaticCard {
            guild: crate::ui::discovery::DiscoverableGuild {
                id: c.id,
                name: c.name.clone(),
                description: c.description.clone(),
                icon: c.icon.clone(),
                banner: c.banner.clone(),
                online: c.online.unwrap_or(0),
                members: c.members.unwrap_or(0),
                verified: c.verified,
                partnered: c.partnered,
            },
            online: c.online,
            members: c.members,
            local_splash: c.local_splash.clone(),
        };
        crate::ui::discovery::static_card(&card, w, h).into_any_element()
    },
    group_digits: crate::ui::discovery::group_digits,
    name_text: |t, size, stops| crate::fonts::name_text_with(t, None, size, stops),
    icon_palette: crate::ui::avatar_color::icon_palette,
    ensure_palette: crate::ui::avatar_color::ensure_palette,
    embed_anchor_probe: || crate::ui::pickers::embed_anchor_probe().into_any_element(),
    picker_w: crate::ui::pickers::PICKER_W,
    picker_h_no_tabs: crate::ui::pickers::PICKER_H_NO_TABS,
    static_card_h: crate::ui::discovery::STATIC_CARD_H,
};

impl phoenix_modals_ui::host::ModalsHost for PhoenixApp {
    fn roles(&self, guild: Id) -> Option<&[crate::model::Role]> {
        self.roles.get(&guild).map(Vec::as_slice)
    }

    fn members(&self, guild: Id) -> Option<&[crate::model::Member]> {
        self.members.get(&guild).map(Vec::as_slice)
    }

    fn guild_channels(&self, guild: Id) -> Option<&[Id]> {
        self.guild_channels.get(&guild).map(Vec::as_slice)
    }

    fn parity_toast(&mut self, msg: impl Into<SharedString>, cx: &mut Context<Self>) {
        PhoenixApp::parity_toast(self, msg, cx);
    }

    fn confirm_delete_thread(&mut self, thread: Id, post: bool, cx: &mut Context<Self>) {
        PhoenixApp::confirm_delete_thread(self, thread, post, cx);
    }

    fn apply_channel_overview(&mut self, channel: Id, name: &str, topic: &str) {
        PhoenixApp::apply_channel_overview(self, channel, name, topic);
    }

    fn delete_channel(&mut self, channel: Id, cx: &mut Context<Self>) {
        PhoenixApp::delete_channel(self, channel, cx);
    }

    fn security_state(&self, guild: Id) -> privacy::Security {
        PhoenixApp::security_state(self, guild)
    }

    fn server_fetch(&self, guild: Id, call: phoenix_api::rest::guild_server::ServerCall, cx: &mut Context<Self>) -> Option<serde_json::Value> {
        crate::ui::server_pages::fetch(self, guild, call, cx)
    }

    fn server_page(&self, guild: Id, key: &str, cx: &mut Context<Self>) -> Option<AnyElement> {
        crate::ui::server_pages::content(self, guild, key, cx)
    }

    fn server_page_notice(&self, guild: Id, key: &str, cx: &mut Context<Self>) -> Option<AnyElement> {
        crate::ui::server_pages::notice(self, guild, key, cx)
    }

    fn server_page_modal(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        crate::ui::server_pages::modal(self, cx)
    }

    fn markdown_md(&self, text: &str) -> AnyElement {
        crate::ui::components::markdown_md(self, text)
    }

    fn mention_resolver(&self) -> Box<dyn crate::markdown::MentionResolver + '_> {
        Box::new(self.resolver())
    }

    fn all_roles(&self) -> Vec<&crate::model::Role> {
        self.roles.values().flatten().collect()
    }

    fn developer_mode(&self) -> bool {
        self.prefs.synced.developer_mode
    }

    fn view_as(&mut self, guild: Id, role: Id, cx: &mut Context<Self>) {
        crate::ui::view_as::start(self, guild, role, cx);
    }

    fn open_role_icon_picker(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        crate::ui::pickers::open(self, crate::ui::pickers::Tab::Emoji, crate::ui::pickers::EmojiTarget::RoleIcon, window, cx);
    }

    fn blocked_write(&mut self, write: crate::actions::guard::GuardedWrite, cx: &mut Context<Self>) {
        PhoenixApp::blocked_write(self, write, cx);
    }

    fn open_invite_people(&mut self, guild: Id, cx: &mut Context<Self>) {
        PhoenixApp::open_invite_people(self, guild, cx);
    }

    fn take_create_channel(&mut self) -> Option<create_channel::State> {
        with_modal(|m| match m.take() {
            Some(Modal::CreateChannel(s)) => Some(s),
            other => {
                *m = other;
                None
            }
        })
    }

    #[allow(clippy::too_many_arguments)]
    fn create_channel(&mut self, guild: Id, parent: Option<Id>, kind: crate::model::ChannelKind, name: String, private: bool, members: Vec<(Id, u8)>, cx: &mut Context<Self>) {
        PhoenixApp::create_channel(self, guild, parent, kind, name, private, members, cx);
    }

    fn save_nickname(&mut self, cx: &mut Context<Self>) {
        PhoenixApp::save_nickname(self, cx);
    }

    fn confirm_block(&mut self, user: Id, cx: &mut Context<Self>) {
        PhoenixApp::confirm_block(self, user, cx);
    }

    fn open_emoji_field(&mut self, field: phoenix_modals_ui::host::Field, window: &mut Window, cx: &mut Context<Self>) {
        crate::ui::pickers::open(self, crate::ui::pickers::Tab::Emoji, crate::ui::pickers::EmojiTarget::Field(field), window, cx);
    }

    fn viewport_w_css() -> f32 {
        crate::ui::title_bar::viewport_w_css()
    }

    fn admin(&mut self, call: phoenix_api::rest::guild_manage::AdminCall, cx: &mut Context<Self>, done: impl FnOnce(&mut Self, Result<serde_json::Value, String>, &mut Context<Self>) + 'static) {
        PhoenixApp::admin(self, call, cx, done);
    }

    fn admin_toast(&mut self, call: phoenix_api::rest::guild_manage::AdminCall, ok: Option<SharedString>, cx: &mut Context<Self>) {
        PhoenixApp::admin_toast(self, call, ok, cx);
    }

    fn set_guild_privacy(&mut self, guild: Id, key: &'static str, restricted: bool, current: serde_json::Value, cx: &mut Context<Self>) {
        PhoenixApp::set_guild_privacy(self, guild, key, restricted, current, cx);
    }
}

#[cfg(test)]
mod tests {

    use super::clamp_insert;

    #[test]
    fn max_length_truncates_the_inserted_text_like_a_textarea() {
        assert_eq!(clamp_insert("abc", "abcd", 4), None);
        assert_eq!(clamp_insert("abc", "abcdef", 4), Some(("abcd".into(), 4)));
        assert_eq!(clamp_insert("abef", "abXYZef", 5), Some(("abXef".into(), 3)));
        assert_eq!(clamp_insert("ab", "ab😀", 3), Some(("ab".into(), 2)));
        assert_eq!(clamp_insert("", "é😀x", 3), Some(("é😀".into(), "é😀".len())));
        assert_eq!(clamp_insert("aaaa", "aaaaa", 4), Some(("aaaa".into(), 4)));
    }
}
