use std::{cell::RefCell, rc::Rc};

use gpui::{AnyElement, App, ClipboardEntry, ClipboardItem, Context, Image, Pixels, Point, SharedString, Window};

use crate::{
    app::PhoenixApp,
    model::Id,
    ui::{
        context_menu::{self, MenuItem},
        home::data::RelAction,
    },
};

pub use phoenix_menus_ui::{
    extra::{boost_bar_items, mod_view_role_items, profile_items, sound_items, wishlist_add_items, wishlist_more_items},
    simple::{ACKNOWLEDGEMENTS_URL, PRIVACY_URL, SUPPORT_URL, TERMS_URL, attachment_link_items, dm_more_items, profile_role_items, settings_more_items, viewer_items},
    builders::{channel_mention_items, friend_row_items, image_items, insert_mention, role_mention_items},
    announce::{announce_flags, announcement_items, set_announce, wishlist_public},
    items::{act, copy, native_link_items},
    links::{
        NITRO_SKU, SLASH_SUGGEST, SPELLCHECK, SPELLCHECK_ARTICLE, WISHLIST_ARTICLE, attachment_id, contact_of, file_name, link_keys, quest_link,
        sized, spellcheck_article_url, wishlist_article_url,
    },
    textarea::{SpellMenu, SpellTarget, TextareaEntry, textarea_layout},
    extra_view::{ExtraMenusHost, search_result_items, security_key_items, spell_target, spellcheck_on, textarea_items},
};

type Area = gpui::Entity<gpui_component::input::TextareaState>;

pub fn open_textarea(area: &Area, window: &mut Window) {
    open(Target::Textarea, window.mouse_position(), window);
    phoenix_menus_ui::extra_view::set_textarea(Some(area));
}

type Ent = gpui::Entity<PhoenixApp>;

#[derive(Clone, Debug, PartialEq)]
pub enum Target {
    Textarea,
    FriendRow(Id),
    ProfileOverflow { user: Id, guild: Option<Id> },
    ShopLook(Id),
    FriendActions(Id),
    EditProfile(Id),
    Viewer,
    SettingsMore,
    DmMore,
    Image(SharedString),
    WishlistAdd,
    WishlistMore(Option<String>),
    AnnouncementSend { channel: Id, can_thread: bool },
    ModViewRoles { user: Id, guild: Id },
    QuestMore(Box<crate::ui::quests_page::Quest>),
    QuestBarMore(Box<crate::ui::quests_page::Quest>),
    SecurityKey { id: String, name: SharedString, last: bool },
    BoostBar(Id),
    Role { guild: Id, role: u64 },
    ChannelMention(Id),
    AttachmentLink { url: SharedString, name: SharedString },
    PipSwitch { channel: Id, shown: Id },
    Sound { id: Id, guild: Option<Id> },
    SoundboardVolume(Option<Id>),
    RoleMention { guild: Id, role: u64 },
    ProfileRole(Id),
    SearchResult { channel: Id, msg: Id, author: Id, pinned: bool, kind: u8, link: Option<SharedString> },
}

thread_local! {
    static OPEN: RefCell<Option<(Target, Point<Pixels>)>> = const { RefCell::new(None) };
}

pub fn open(target: Target, pos: Point<Pixels>, window: &mut Window) {
    phoenix_menus_ui::extra_view::set_textarea(None);
    OPEN.with(|o| *o.borrow_mut() = Some((target, pos)));
    window.refresh();
}

pub fn opened() -> Option<Target> {
    OPEN.with(|o| o.borrow().as_ref().map(|(t, _)| t.clone()))
}

pub fn close() {
    OPEN.with(|o| *o.borrow_mut() = None);
}

thread_local! {
    static SB_VOLUME_DRAG: std::cell::Cell<Option<f32>> = const { std::cell::Cell::new(None) };
}

pub fn soundboard_volume_items(app: &PhoenixApp, e: &Ent, guild: Option<Id>, cx: &mut Context<PhoenixApp>) -> Vec<MenuItem> {
    use crate::theme::{c, generated::idx, tok, z};
    use gpui::{IntoElement as _, ParentElement as _, Styled as _, div};
    let volume = SB_VOLUME_DRAG.with(|d| d.get()).unwrap_or_else(|| crate::voice::soundboard::setting_volume(app));
    let on_slide: crate::ui::settings::voice::OnSlide = Rc::new(|app, fraction, done, cx| {
        let volume = (fraction * 100.).round();
        SB_VOLUME_DRAG.with(|d| d.set((!done).then_some(volume)));
        if done {
            crate::ui::settings::save(app, crate::ui::settings::SettingsPatch::Proto("sb-volume", u64::from(volume.to_bits())), cx);
        }
        cx.notify();
    });
    let mut items = vec![MenuItem::Custom(
        div()
            .flex()
            .flex_col()
            .child(
                div()
                    .p(z(8.))
                    .text_size(z(14.))
                    .line_height(z(18.))
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .text_color(c(tok(idx::TEXT_STRONG)))
                    .child(crate::t!("soundboard.volume")),
            )
            .child(div().px(z(8.)).mt(z(-4.)).child(crate::ui::settings::voice::slider(
                "menu-soundboard-volume",
                volume / 100.,
                format!("{volume:.0}%").into(),
                Some((tok(idx::SLIDER_INDICATOR_BACKGROUND), tok(idx::SLIDER_TRACK_BACKGROUND))),
                on_slide,
                cx,
            )))
            .pb(z(4.))
            .into_any_element(),
    )];
    if let Some(g) = guild.filter(|g| g.0 != 0)
        && crate::ui::inbox::has_perm(app.backend.guild_permissions(g), crate::ui::modals::server_settings::MANAGE_GUILD_EXPRESSIONS)
    {
        let section = crate::ui::modals::server_settings::section_index("menu.gs.soundboard");
        items.push(act(e, crate::t!("menu.server_settings"), move |a, _, cx| {
            crate::ui::pickers::soundboard::close(cx);
            a.open_server_settings(g, section, cx)
        }));
    }
    items
}

pub fn render(app: &PhoenixApp, cx: &mut Context<PhoenixApp>) -> Option<AnyElement> {
    let (target, pos) = OPEN.with(|o| o.borrow().clone())?;
    let e = cx.entity();
    let items = match &target {
        Target::Textarea => textarea_items(app, &e, cx),
        Target::FriendRow(u) => friend_row_items(&e, *u),
        Target::ProfileOverflow { user, guild } => {
            crate::ui::shop_look::prefetch(app, *user, cx);
            profile_items(app, &e, *user, *guild)
        }
        Target::ShopLook(u) => {
            crate::ui::shop_look::prefetch(app, *u, cx);
            let items = crate::ui::shop_look::button_items(app, &e, *u);
            if items.is_empty() {
                return None;
            }
            items
        }
        Target::FriendActions(u) => crate::ui::profile_toolbar::friend_action_items(app, &e, *u),
        Target::EditProfile(g) => crate::ui::profile_toolbar::edit_profile_items(&e, *g),
        Target::Viewer => {
            let v = cx.try_global::<crate::media::MediaState>().and_then(|m| m.viewer.clone())?;
            viewer_items(&e, &v, app.prefs.synced.developer_mode)
        }
        Target::SettingsMore => settings_more_items(&e),
        Target::DmMore => dm_more_items(&e),
        Target::Image(url) => image_items(&e, url.clone()),
        Target::WishlistAdd => wishlist_add_items(&e),
        Target::WishlistMore(w) => wishlist_more_items(&e, w.clone()),
        Target::AnnouncementSend { channel, can_thread } => announcement_items(*channel, *can_thread),
        Target::ModViewRoles { user, guild } => mod_view_role_items(app, &e, *user, *guild),
        Target::QuestMore(q) => phoenix_menus_ui::extra_view::quest_items(&e, q),
        Target::QuestBarMore(q) => phoenix_menus_ui::extra_view::quest_bar_items(&e, q),
        Target::SecurityKey { id, name, last } => security_key_items(&e, id.clone(), name.clone(), *last),
        Target::BoostBar(g) => boost_bar_items(app, &e, *g),
        Target::SearchResult { channel, msg, author, pinned, kind, link } => {
            search_result_items(app, &e, *channel, *msg, *author, *pinned, *kind, link.clone())
        }
        Target::Sound { id, guild } => sound_items(app, &e, *id, *guild),
        Target::SoundboardVolume(guild) => soundboard_volume_items(app, &e, *guild, cx),
        Target::PipSwitch { channel, shown } => crate::ui::pip::watched_streams(app, *channel)
            .into_iter()
            .filter(|u| u != shown)
            .map(|u| {
                let name = app.users.get(&u).map(|x| x.display_name.to_string()).unwrap_or_default();
                MenuItem::action(crate::t!("pip.switch_stream", username = name), None, move |_, w, _| {
                    crate::ui::pip::prefer_stream(u);
                    w.refresh();
                })
            })
            .collect(),
        Target::AttachmentLink { url, name } => attachment_link_items(url, name),
        Target::ChannelMention(ch) => channel_mention_items(app, &e, *ch),
        Target::RoleMention { guild, role } => role_mention_items(app, &e, *guild, *role),
        Target::ProfileRole(role) => profile_role_items(role.0),
        Target::Role { guild, role } => {
            let items = crate::ui::modals::server_settings::roles::menu_items(app, &e, *guild, *role);
            if items.is_empty() {
                return None;
            }
            items
        }
    };
    if items.is_empty() {
        return None;
    }
    let dismiss: context_menu::Dismiss = Rc::new(|w, _| {
        close();
        w.refresh();
    });
    if target == Target::DmMore {
        return Some(context_menu::render_anchored(pos, gpui::Anchor::TopLeft, items, dismiss));
    }
    if matches!(target, Target::WishlistAdd | Target::WishlistMore(_)) {
        return Some(context_menu::render_anchored(pos, gpui::Anchor::TopRight, items, dismiss));
    }
    if matches!(target, Target::AnnouncementSend { .. }) {
        return Some(context_menu::render_anchored(pos, gpui::Anchor::BottomRight, items, dismiss));
    }
    if target == Target::SettingsMore {
        return Some(context_menu::render_anchored(pos, gpui::Anchor::BottomCenter, items, dismiss));
    }
    if matches!(target, Target::SecurityKey { .. }) {
        return Some(context_menu::render_anchored(pos, gpui::Anchor::TopRight, items, dismiss));
    }
    if matches!(target, Target::Role { .. }) {
        return Some(context_menu::render_anchored_at(pos, gpui::Anchor::TopLeft, items, dismiss, 24));
    }
    Some(context_menu::render(pos, items, dismiss))
}

impl PhoenixApp {
    pub fn blocked_write(&mut self, w: crate::actions::guard::GuardedWrite, cx: &mut Context<Self>) {
        let fut = self.backend.guarded_write(w);
        cx.spawn(async move |this, cx| {
            let res = fut.await;
            let _ = this.update(cx, |a, cx| {
                if res.is_err() {
                    a.parity_toast(crate::t!("acct.blocked"), cx);
                }
            });
        })
        .detach();
    }

    pub fn confirm_remove_friend(&mut self, user: Id, cx: &mut Context<Self>) {
        let name = self.users.get(&user).map(|u| u.display_name.to_string()).unwrap_or_default();
        crate::actions::open_modal(
            crate::ui::modals::Modal::Form(crate::ui::modals::Form {
                title: crate::t!("friends.remove_title", name = name.clone()),
                subtitle: Some(crate::t!("friends.remove_body", name = name)),
                fields: Vec::new(),
                choices: Vec::new(),
                choice: None,
                check: None,
                submit: crate::t!("menu.remove_friend"),
                danger: true,
                on_submit: Rc::new(move |a, _, _, cx| a.relationship_action(user, RelAction::Remove, cx)),
                preview: None,
                width: 400.,
            }),
            None,
        );
        cx.notify();
    }

    pub fn confirm_block(&mut self, user: Id, cx: &mut Context<Self>) {
        let name = self.users.get(&user).map(|u| u.display_name.to_string()).unwrap_or_default();
        crate::actions::open_modal(
            crate::ui::modals::Modal::Form(crate::ui::modals::Form {
                title: crate::t!("block.title", name = name.clone()),
                subtitle: Some(crate::t!("block.body", name = name)),
                fields: Vec::new(),
                choices: Vec::new(),
                choice: None,
                check: None,
                submit: crate::t!("menu.block"),
                danger: true,
                on_submit: Rc::new(move |a, _, _, cx| a.relationship_action(user, RelAction::Block, cx)),
                preview: None,
                width: 400.,
            }),
            None,
        );
        cx.notify();
    }

    pub fn copy_image(&mut self, url: SharedString, cx: &mut Context<Self>) {
        let http = cx.http_client();
        cx.spawn(async move |this, cx| {
            use futures::AsyncReadExt;
            let mut bytes = Vec::new();
            let ok = match http.get(&url, Default::default(), true).await {
                Ok(mut r) => r.status().is_success() && r.body_mut().read_to_end(&mut bytes).await.is_ok(),
                Err(_) => false,
            };
            let png = if ok { cx.background_executor().spawn(async move { to_png(&bytes) }).await } else { None };
            let _ = this.update(cx, |a, cx| match png {
                Some(png) => {
                    cx.write_to_clipboard(ClipboardItem { entries: vec![ClipboardEntry::Image(Image::from_bytes(gpui::ImageFormat::Png, png))] });
                    a.parity_toast(crate::t!("viewer.image_copied"), cx);
                }
                None => a.parity_toast(crate::t!("viewer.image_copy_failed"), cx),
            });
        })
        .detach();
    }

    pub fn save_image(&mut self, url: SharedString, cx: &mut Context<Self>) {
        let name = file_name(&url);
        self.save_file_as(url, name, cx);
    }

    pub fn save_file_as(&mut self, url: SharedString, name: String, cx: &mut Context<Self>) {
        let dir = dirs_download();
        let rx = cx.prompt_for_new_path(&dir, Some(&name));
        let http = cx.http_client();
        cx.spawn(async move |this, cx| {
            use futures::AsyncReadExt;
            let Ok(Ok(Some(path))) = rx.await else { return };
            let mut bytes = Vec::new();
            let ok = match http.get(&url, Default::default(), true).await {
                Ok(mut r) => r.status().is_success() && r.body_mut().read_to_end(&mut bytes).await.is_ok(),
                Err(_) => false,
            };
            let written = ok && cx.background_executor().spawn(async move { std::fs::write(path, bytes).is_ok() }).await;
            if !written {
                let _ = this.update(cx, |a, cx| a.parity_toast(crate::t!("viewer.save_failed"), cx));
            }
        })
        .detach();
    }
}

impl ExtraMenusHost for PhoenixApp {
    fn composer_area(&self) -> Area {
        self.composer.clone()
    }

    fn toggle_local_flag(&mut self, key: &'static str, default: bool, cx: &mut Context<Self>) {
        let v = !self.prefs.local.flag(key, default);
        self.prefs.local.ui.insert(key.into(), v as u64);
        self.prefs.local.save();
        cx.notify();
    }

    fn set_synced_flag(&mut self, key: &'static str, on: bool, cx: &mut Context<Self>) {
        let w = crate::ui::settings::synced_map::bool_wire(&self.prefs.synced.proto, key, on);
        crate::ui::settings::save(self, crate::ui::settings::SettingsPatch::Proto(key, w), cx);
    }

    fn selected_text() -> Option<String> {
        crate::ui::chat::selection::selected_text()
    }

    fn copy_selection(cx: &mut App) {
        crate::ui::chat::selection::copy(cx);
    }

    fn search_url(text: &str) -> String {
        crate::ui::chat::selection::google_url(text)
    }

    fn message_rules(kind: u8) -> (bool, bool) {
        let r = crate::ui::chat::panels::type_rules(kind);
        (r.pin, r.delete)
    }

    fn pin_search_result(&mut self, channel: Id, msg: Id, pinned: bool, skip: bool, cx: &mut Context<Self>) {
        let found = self.find_msg(channel, msg).cloned().or_else(|| self.chat.search_menu_msg.clone().filter(|m| m.id == msg));
        match found {
            Some(mut m) => {
                m.pinned = pinned;
                self.request_pin_message(channel, m, skip, cx)
            }
            None => self.set_pinned_by_id(channel, msg, !pinned, cx),
        }
    }

    fn mark_unread_at(&mut self, channel: Id, msg: Id, cx: &mut Context<Self>) {
        self.mark_unread_by_id(channel, msg, cx)
    }

    fn delete_at(&mut self, channel: Id, msg: Id, skip: bool, cx: &mut Context<Self>) {
        self.request_delete(channel, msg, skip, cx)
    }

    fn open_quests_home(&mut self, cx: &mut Context<Self>) {
        self.open_home_view(crate::ui::home::data::HomeView::Quests, cx)
    }

    fn hide_quest_bar(&mut self, quest: u64, cx: &mut Context<Self>) {
        self.blocked_write(crate::actions::guard::GuardedWrite::quest_dismiss(quest, crate::ui::quest_bar::QUEST_BAR_V2), cx)
    }

    fn open_quest_why(&mut self, quest: crate::ui::quests_page::Quest, cx: &mut Context<Self>) {
        self.open_quest_disclosure(quest, cx)
    }

    fn rename_security_key(&mut self, id: String, name: SharedString, w: &mut Window, cx: &mut Context<Self>) {
        crate::actions::open_modal(
            crate::ui::modals::Modal::Form(crate::ui::modals::Form {
                title: crate::t!("settings.mfa.key_rename_title"),
                subtitle: None,
                fields: vec![crate::ui::modals::Field::new(crate::t!("settings.mfa.key_rename_label"), name, "").max_len(32)],
                choices: Vec::new(),
                choice: None,
                check: None,
                submit: crate::t!("settings.mfa.key_rename_done"),
                danger: false,
                on_submit: Rc::new(move |a, v, _, cx| {
                    let n = v.first().map(|s| s.trim().to_owned()).unwrap_or_default();
                    if (1..=32).contains(&n.chars().count()) {
                        a.blocked_write(crate::actions::guard::GuardedWrite::rename_webauthn(&id, &n), cx);
                    }
                }),
                preview: None,
                width: 440.,
            }),
            Some(w),
        );
        cx.notify();
    }

    fn delete_security_key(&mut self, id: String, last: bool, w: &mut Window, cx: &mut Context<Self>) {
        if !last {
            self.blocked_write(crate::actions::guard::GuardedWrite::delete_webauthn(&id), cx);
            return;
        }
        crate::actions::open_modal(
            crate::ui::modals::Modal::Form(crate::ui::modals::Form {
                title: crate::t!("settings.mfa.key_last_title"),
                subtitle: Some(crate::t!("settings.mfa.key_last_body")),
                fields: Vec::new(),
                choices: Vec::new(),
                choice: None,
                check: None,
                submit: crate::t!("common.delete"),
                danger: true,
                on_submit: Rc::new(move |a, _, _, cx| a.blocked_write(crate::actions::guard::GuardedWrite::delete_webauthn(&id), cx)),
                preview: None,
                width: 440.,
            }),
            Some(w),
        );
        cx.notify();
    }
}

fn to_png(bytes: &[u8]) -> Option<Vec<u8>> {
    let img = image::load_from_memory(bytes).ok()?;
    let mut out = std::io::Cursor::new(Vec::new());
    img.write_to(&mut out, image::ImageFormat::Png).ok()?;
    Some(out.into_inner())
}

fn dirs_download() -> std::path::PathBuf {
    crate::paths::downloads_dir()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slash_suggestions_read_text_and_images_field_8() {
        let e = crate::ui::settings::synced_map::ENTRIES.iter().find(|e| e.id == SLASH_SUGGEST).expect("entry");
        assert_eq!(e.path, &[6, 8]);
        assert_eq!(e.default, 1);
    }

    #[test]
    fn wishlist_writes_are_guarded() {
        let w = crate::actions::guard::GuardedWrite::wishlist_add_sku(NITRO_SKU);
        assert!(w.refusal().is_write_blocked());
        assert_eq!(w.body, Some(serde_json::json!({ "sku_id": NITRO_SKU })));
    }
}
