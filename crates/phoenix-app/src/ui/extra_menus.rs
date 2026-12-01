use std::{cell::RefCell, rc::Rc};

use gpui::{AnyElement, App, ClipboardEntry, ClipboardItem, Context, Image, Pixels, Point, SharedString, Window};

use crate::{
    app::PhoenixApp,
    model::{Id, ImageRef},
    ui::{
        context_menu::{self, MenuItem},
        home::data::{RelAction, RelationshipKind},
    },
};

pub use phoenix_menus_ui::{
    announce::{announce_flags, announcement_items, set_announce, wishlist_public},
    items::{act, copy, native_link_items},
    links::{
        NITRO_SKU, SLASH_SUGGEST, SPELLCHECK, SPELLCHECK_ARTICLE, WISHLIST_ARTICLE, attachment_id, contact_of, file_name, link_keys, quest_link,
        sized, spellcheck_article_url, wishlist_article_url,
    },
    textarea::{SpellMenu, SpellTarget, TextareaEntry, textarea_layout},
};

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

pub fn image_items(e: &Ent, url: SharedString) -> Vec<MenuItem> {
    let (ci, si) = (url.clone(), url.clone());
    let (ec, es) = (e.clone(), e.clone());
    vec![
        MenuItem::action(crate::t!("msg.copy_image"), Some(crate::icons::path("image")), move |_, _, cx: &mut App| {
            let u = ci.clone();
            ec.update(cx, |a, cx| a.copy_image(u, cx))
        }),
        MenuItem::action(crate::t!("msg.save_image"), Some(crate::icons::path("image")), move |_, _, cx: &mut App| {
            let u = si.clone();
            es.update(cx, |a, cx| a.save_image(u, cx))
        }),
        MenuItem::Separator,
    ]
    .into_iter()
    .chain(native_link_items(e, url))
    .collect()
}

pub fn wishlist_add_items(e: &Ent) -> Vec<MenuItem> {
    vec![
        act(e, crate::t!("wishlist.discord_shop"), |a, _, cx| a.open_home_view(crate::ui::home::data::HomeView::Shop, cx)).with_icon("shop"),
        act(e, crate::t!("wishlist.nitro"), |a, _, cx| a.blocked_write(crate::actions::guard::GuardedWrite::wishlist_add_sku(NITRO_SKU), cx)).with_icon("nitro"),
    ]
}

pub fn wishlist_more_items(e: &Ent, wishlist: Option<String>) -> Vec<MenuItem> {
    let ev = e.clone();
    vec![
        MenuItem::check(crate::t!("wishlist.public"), wishlist_public(), move |_, _, cx: &mut App| {
            let w = crate::actions::guard::GuardedWrite::wishlist_visibility(wishlist.as_deref().unwrap_or_default(), !wishlist_public());
            ev.update(cx, |a, cx| a.blocked_write(w, cx))
        })
        .with_subtext(crate::t!("wishlist.public_sub")),
        MenuItem::Separator,
        MenuItem::action(crate::t!("wishlist.learn_more"), Some(crate::icons::path("menu/open-link")), |_, _, cx: &mut App| cx.open_url(&wishlist_article_url())),
    ]
}

thread_local! {
    static OPEN: RefCell<Option<(Target, Point<Pixels>)>> = const { RefCell::new(None) };
}

pub fn open(target: Target, pos: Point<Pixels>, window: &mut Window) {
    TEXTAREA.with(|t| *t.borrow_mut() = None);
    OPEN.with(|o| *o.borrow_mut() = Some((target, pos)));
    window.refresh();
}

pub fn opened() -> Option<Target> {
    OPEN.with(|o| o.borrow().as_ref().map(|(t, _)| t.clone()))
}

pub fn close() {
    OPEN.with(|o| *o.borrow_mut() = None);
}

fn quest_major_items(e: &Ent, q: &crate::ui::quests_page::Quest) -> Vec<MenuItem> {
    let quest = q.id;
    let mut items = Vec::new();
    if let Some((label, url)) = q.cta.clone().zip(q.cta_link.clone()) {
        items.push(MenuItem::action(label, Some(crate::icons::path("menu/open-link")), move |_, _, cx: &mut App| cx.open_url(&url)));
    }
    let share = e.clone();
    items.push(MenuItem::action(crate::t!("quests.share"), Some(crate::icons::path("chat/link")), move |_, _, cx: &mut App| {
        cx.write_to_clipboard(gpui::ClipboardItem::new_string(quest_link(quest)));
        share.update(cx, |a, cx| a.parity_toast(crate::t!("viewer.link_copied"), cx));
    }));
    items
}

fn quest_bar_items(e: &Ent, q: &crate::ui::quests_page::Quest) -> Vec<MenuItem> {
    let quest = q.id;
    let mut items = quest_major_items(e, q);
    items.push(MenuItem::Separator);
    items.push(act(e, crate::t!("quests.view_more"), |a, _, cx| a.open_home_view(crate::ui::home::data::HomeView::Quests, cx)).with_icon("quests"));
    items.push(
        act(e, crate::t!("quests.hide"), move |a, _, cx| {
            a.blocked_write(crate::actions::guard::GuardedWrite::quest_dismiss(quest, crate::ui::quest_bar::QUEST_BAR_V2), cx)
        })
        .with_subtext(crate::t!("quests.hide_hint")),
    );
    items
}

fn quest_items(e: &Ent, q: &crate::ui::quests_page::Quest) -> Vec<MenuItem> {
    let mut items = quest_major_items(e, q);
    items.push(MenuItem::Separator);
    let why = e.clone();
    let detail = q.clone();
    items.push(MenuItem::action(crate::t!("quests.why"), None, move |_, _, cx: &mut App| {
        let d = detail.clone();
        why.update(cx, |a, cx| a.open_quest_disclosure(d, cx))
    }));
    items
}

fn pref_check(app: &PhoenixApp, e: &Ent, label: SharedString, key: &'static str, default: bool) -> MenuItem {
    let on = app.prefs.local.flag(key, default);
    let e = e.clone();
    MenuItem::check(label, on, move |_, _, cx: &mut App| {
        e.update(cx, |a, cx| {
            let v = !a.prefs.local.flag(key, default);
            a.prefs.local.ui.insert(key.into(), v as u64);
            a.prefs.local.save();
            cx.notify();
        })
    })
}

fn edit_in(area: &Area, label: SharedString, keys: &str, action: fn() -> Box<dyn gpui::Action>) -> MenuItem {
    let area = area.clone();
    MenuItem::action(label, None, move |_, w, cx: &mut App| {
        area.update(cx, |s, cx| s.focus(w, cx));
        w.dispatch_action(action(), cx);
    })
    .with_shortcut(keys)
}

fn synced_check(app: &PhoenixApp, e: &Ent, label: SharedString, key: &'static str) -> MenuItem {
    let on = app.prefs.synced.flag(key);
    let e = e.clone();
    MenuItem::check(label, on, move |_, _, cx: &mut App| {
        e.update(cx, |a, cx| {
            let w = crate::ui::settings::synced_map::bool_wire(&a.prefs.synced.proto, key, !on);
            crate::ui::settings::save(a, crate::ui::settings::SettingsPatch::Proto(key, w), cx);
        })
    })
}

type Area = gpui::Entity<gpui_component::input::TextareaState>;

thread_local! {
    static TEXTAREA: RefCell<Option<gpui::WeakEntity<gpui_component::input::TextareaState>>> = const { RefCell::new(None) };
}

pub fn spellcheck_on(app: &PhoenixApp) -> bool {
    app.prefs.local.flag(SPELLCHECK, true)
}

pub fn open_textarea(area: &Area, window: &mut Window) {
    open(Target::Textarea, window.mouse_position(), window);
    TEXTAREA.with(|t| *t.borrow_mut() = Some(area.downgrade()));
}

fn textarea_area(app: &PhoenixApp) -> Area {
    TEXTAREA.with(|t| t.borrow().as_ref().and_then(|w| w.upgrade())).unwrap_or_else(|| app.composer.clone())
}

pub fn spell_target(text: &str, offset: usize, misspelled: impl Fn(&str) -> bool, corrections: impl Fn(&str) -> Option<Vec<String>>, learned: impl Fn(&str) -> Option<String>) -> SpellTarget {
    let word = crate::spell::words::word_at(text, offset).map(|r| (r.clone(), text[r].to_owned())).filter(|(_, w)| misspelled(w));
    let corrections = word.as_ref().and_then(|(_, w)| corrections(w)).unwrap_or_default();
    let learned = if word.is_none() { learned(text) } else { None };
    SpellTarget { word, corrections, learned }
}

fn replace_word(area: &Area, range: std::ops::Range<usize>, word: &str, with: &str, w: &mut Window, cx: &mut App) {
    area.update(cx, |s, cx| {
        let text = s.value().to_string();
        let target = if text.get(range.clone()) == Some(word) { Some(range.clone()) } else { crate::spell::words::nearest(&text, word, s.cursor()) };
        if let Some(r) = target {
            s.set_selected_range(r, cx);
            s.replace(with.to_owned(), w, cx);
        }
        s.focus(w, cx);
    });
}

pub fn textarea_items(app: &PhoenixApp, e: &Ent, cx: &App) -> Vec<MenuItem> {
    use TextareaEntry as T;
    let spell_on = spellcheck_on(app);
    let area = textarea_area(app);
    let (text, offset, selection) = {
        let st = area.read(cx);
        let sel = st.selected_range();
        (st.value().to_string(), st.context_menu_offset().unwrap_or(st.cursor()), !sel.is_empty())
    };
    let target = if spell_on {
        spell_target(&text, offset, crate::spell::is_misspelled, crate::spell::suggestions, crate::spell::learned_in)
    } else {
        SpellTarget::default()
    };
    if let Some((_, w)) = &target.word {
        crate::spell::request_suggestions(w, cx);
    }
    let spell = SpellMenu { corrections: target.corrections.len(), misspelled: target.word.is_some(), learned: target.learned.is_some() };
    textarea_layout(true, true, spell, spell_on, selection)
        .into_iter()
        .map(|entry| match entry {
            T::Suggestions => MenuItem::submenu(crate::t!("ta.suggestions"), vec![synced_check(app, e, crate::t!("ta.slash_commands"), SLASH_SUGGEST)]),
            T::SendButton => pref_check(app, e, crate::t!("ta.send_button"), "send-btn", false),
            T::Correction(i) => {
                let with = target.corrections.get(i).cloned().unwrap_or_default();
                let (range, word) = target.word.clone().unwrap_or_default();
                let area = area.clone();
                MenuItem::action(SharedString::from(with.clone()), None, move |_, w, cx: &mut App| replace_word(&area, range.clone(), &word, &with, w, cx))
            }
            T::AddToDictionary => {
                let word = target.word.as_ref().map(|(_, w)| w.clone()).unwrap_or_default();
                MenuItem::action(crate::t!("ta.add_to_dictionary"), None, move |_, w, _| {
                    crate::spell::learn(&word);
                    w.refresh();
                })
            }
            T::RemoveFromDictionary => {
                let word = target.learned.clone().unwrap_or_default();
                MenuItem::action(crate::t!("ta.remove_from_dictionary"), None, move |_, w, _| {
                    crate::spell::unlearn(&word);
                    w.refresh();
                })
            }
            T::Spellcheck => pref_check(app, e, crate::t!("ta.spellcheck"), SPELLCHECK, true),
            T::Languages => MenuItem::action(crate::t!("ta.languages"), None, |_, _, cx: &mut App| cx.open_url(&spellcheck_article_url())),
            T::Cut => edit_in(&area, crate::t!("ta.cut"), phoenix_menus_ui::textarea::cut_keys(), || Box::new(gpui_component::input::Cut)),
            T::Copy => edit_in(&area, crate::t!("ta.copy"), phoenix_menus_ui::textarea::copy_keys(), || Box::new(gpui_component::input::Copy)),
            T::Paste => edit_in(&area, crate::t!("ta.paste"), phoenix_menus_ui::textarea::paste_keys(), || Box::new(gpui_component::input::Paste)),
            T::PastePlain => {
                let area = area.clone();
                MenuItem::action(crate::t!("ta.paste_plain"), None, move |_, w, cx: &mut App| {
                    area.update(cx, |s, cx| s.focus(w, cx));
                    w.dispatch_action(Box::new(gpui_component::input::Paste), cx);
                })
            }
            T::Separator => MenuItem::Separator,
        })
        .collect()
}

pub fn friend_row_items(e: &Ent, user: Id) -> Vec<MenuItem> {
    let rm = e.clone();
    vec![
        act(e, crate::t!("friends.start_video_call"), move |a, _, cx| a.open_call_ui(user, cx)),
        act(e, crate::t!("friends.start_voice_call"), move |a, _, cx| a.open_call_ui(user, cx)),
        MenuItem::danger(crate::t!("menu.remove_friend"), None, move |_, _, cx: &mut App| {
            rm.update(cx, |a, cx| a.confirm_remove_friend(user, cx))
        }),
    ]
}

pub fn mod_view_role_items(app: &PhoenixApp, e: &Ent, user: Id, guild: Id) -> Vec<MenuItem> {
    let has: Vec<Id> = app.members.get(&guild).and_then(|m| m.iter().find(|m| m.user == user)).map(|m| m.roles.clone()).unwrap_or_default();
    let mut roles: Vec<&crate::model::Role> = app.roles.get(&guild).into_iter().flatten().filter(|r| r.id != guild && !r.managed).collect();
    roles.sort_by_key(|r| -r.position);
    roles
        .into_iter()
        .map(|r| {
            let e = e.clone();
            let (role, on) = (r.id, has.contains(&r.id));
            MenuItem::check(r.name.clone(), on, move |_, _, cx: &mut gpui::App| e.update(cx, |a, cx| a.set_member_role(guild, user, role, !on, cx)))
        })
        .collect()
}

pub fn profile_items(app: &PhoenixApp, e: &Ent, user: Id, guild: Option<Id>) -> Vec<MenuItem> {
    let me = user == app.me.id;
    let mut items = Vec::new();
    items.push(act(e, crate::t!("profile.view_full"), move |a, _, cx| a.open_profile_modal(user, cx)));
    let bot = app.users.get(&user).is_some_and(|u| u.bot);
    if !me && !bot {
        let invites: Vec<MenuItem> = app
            .guilds
            .iter()
            .filter(|x| Some(x.id) != guild)
            .map(|x| {
                let gid = x.id;
                act(e, x.name.clone(), move |a, _, cx| a.open_invite_people(gid, cx))
            })
            .collect();
        if !invites.is_empty() {
            items.push(MenuItem::submenu(crate::t!("menu.invite_to_server"), invites));
        }
    }
    items.extend(crate::ui::shop_look::menu_item(app, e, user));
    if !me {
        items.push(MenuItem::Separator);
        let ign = if crate::actions::user::is_ignored(user) { "menu.unignore" } else { "menu.ignore" };
        items.push(act(e, crate::t!(ign), move |a, _, cx| a.request_ignore(user, cx)));
        let blocked = app.nav.relationship(user).is_some_and(|r| r.kind == RelationshipKind::Blocked);
        if blocked {
            items.push(act(e, crate::t!("friends.unblock"), move |a, _, cx| a.relationship_action(user, RelAction::Remove, cx)));
        } else {
            let eb = e.clone();
            items.push(MenuItem::danger(crate::t!("menu.block"), None, move |_, _, cx: &mut App| {
                eb.update(cx, |a, cx| a.confirm_block(user, cx))
            }));
        }
        let er = e.clone();
        items.push(MenuItem::danger(crate::t!("profile.report_user"), None, move |_, _, cx: &mut App| {
            er.update(cx, |a, cx| a.report_user(user, guild, cx))
        }));
    }
    if app.prefs.synced.developer_mode {
        items.push(MenuItem::Separator);
        let mut copies = vec![copy(crate::t!("common.copy_user_id"), user.0.to_string())];
        copies.push(copy(crate::t!("profile.copy_profile_link"), format!("https://discord.com/users/{}", user.0)));
        if let Some(ImageRef::Url(u)) = app.users.get(&user).map(|u| &u.avatar) {
            copies.push(copy(crate::t!("profile.copy_avatar_link"), sized(u, 1024)));
        }
        if let Some(b) = app.people.profiles.get(&user).and_then(|p| p.banner.clone()) {
            copies.push(copy(crate::t!("profile.copy_banner_link"), sized(&b, 1024)));
        }
        items.push(MenuItem::submenu(crate::t!("profile.copy_user_info"), copies));
    }
    items
}

pub fn viewer_items(e: &Ent, v: &crate::media::ViewerImage, dev: bool) -> Vec<MenuItem> {
    let mut items = Vec::new();
    let (img, link) = (v.original.clone(), v.original.clone());
    let ei = e.clone();
    items.push(MenuItem::action(crate::t!("msg.copy_image"), Some(crate::icons::path("chat/copy")), move |_, _, cx: &mut App| {
        let url = img.clone();
        ei.update(cx, |a, cx| a.copy_image(url, cx))
    }));
    let el = e.clone();
    items.push(MenuItem::action(crate::t!("viewer.copy_link"), Some(crate::icons::path("chat/link")), move |_, _, cx: &mut App| {
        cx.write_to_clipboard(ClipboardItem::new_string(link.to_string()));
        el.update(cx, |a, cx| a.parity_toast(crate::t!("viewer.link_copied"), cx))
    }));
    if let Some(att) = attachment_id(&v.original) {
        items.push(MenuItem::Separator);
        let mut details = vec![copy(crate::t!("viewer.file_name"), v.filename.to_string()).with_subtext(v.filename.clone())];
        if v.width > 0 && v.height > 0 {
            let dims = format!("{} x {}", v.width, v.height);
            details.push(copy(crate::t!("viewer.size"), dims.clone()).with_subtext(dims));
        }
        items.push(MenuItem::submenu(crate::t!("viewer.details"), details));
        if dev {
            items.push(MenuItem::Separator);
            items.push(copy(crate::t!("viewer.copy_attachment_id"), att.to_string()).with_icon("id"));
        }
    }
    items
}

fn insert_mention(e: &Ent, raw: String) -> MenuItem {
    act(e, crate::t!("menu.mention"), move |a, w, cx| crate::ui::chat::rich_input::insert_mention(a, raw.clone(), w, cx))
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

pub fn sound_items(app: &PhoenixApp, e: &Ent, sound: Id, guild: Option<Id>) -> Vec<MenuItem> {
    use phoenix_api::rest::settings::JoinSound;
    let mut items = Vec::new();
    if let Some(g) = guild.filter(|g| g.0 != 0)
        && crate::ui::inbox::has_perm(app.backend.guild_permissions(g), crate::ui::modals::server_settings::MANAGE_GUILD_EXPRESSIONS)
    {
        let section = crate::ui::modals::server_settings::section_index("menu.gs.soundboard");
        items.push(act(e, crate::t!("soundboard.menu_edit"), move |a, _, cx| a.open_server_settings(g, section, cx)));
    }
    if app.backend.premium_tier2() {
        let source_guild = guild.map_or(0, |g| g.0);
        let js = JoinSound { sound: sound.0, source_guild };
        if let Some(here) = app.sel.guild {
            items.push(act(e, crate::t!("soundboard.menu_entrance_server"), move |a, _, cx| {
                crate::ui::settings::save(a, crate::ui::settings::SettingsPatch::JoinSound(here.0, Some(js)), cx)
            }));
        }
        items.push(act(e, crate::t!("soundboard.menu_entrance_global"), move |a, _, cx| {
            crate::ui::settings::save(a, crate::ui::settings::SettingsPatch::JoinSound(0, Some(js)), cx)
        }));
    }
    if guild.is_some_and(|g| g.0 != 0) {
        let url: SharedString = crate::voice::soundboard::sound_url(sound).into();
        let name = format!("{}.mp3", sound.0);
        items.push(act(e, crate::t!("soundboard.menu_download"), move |a, _, cx| a.save_file_as(url.clone(), name.clone(), cx)));
    }
    if app.prefs.synced.developer_mode {
        items.push(copy(crate::t!("soundboard.menu_copy_id"), sound.0.to_string()));
    }
    items
}

pub fn channel_mention_items(app: &PhoenixApp, e: &Ent, channel: Id) -> Vec<MenuItem> {
    let mut items = Vec::new();
    if app.sel.channel.is_some() {
        items.push(insert_mention(e, format!("<#{}>", channel.0)));
        items.push(MenuItem::Separator);
    }
    let scope = app.channel_guild(channel).map_or_else(|| "@me".to_owned(), |g| g.0.to_string());
    items.push(copy(crate::t!("menu.copy_link"), format!("https://discord.com/channels/{scope}/{}", channel.0)));
    if app.prefs.synced.developer_mode {
        items.push(copy(crate::t!("menu.copy_channel_id"), channel.0.to_string()));
    }
    items
}

pub fn role_mention_items(app: &PhoenixApp, e: &Ent, guild: Id, role: u64) -> Vec<MenuItem> {
    let mut groups: Vec<Vec<MenuItem>> = Vec::new();
    if app.sel.channel.is_some() {
        groups.push(vec![insert_mention(e, format!("<@&{role}>"))]);
    }
    if crate::ui::inbox::has_perm(app.backend.guild_permissions(guild), 1 << 28) {
        groups.push(vec![act(e, crate::t!("menu.role_open_settings"), move |a, _, cx| a.open_role_settings(guild, role, cx))]);
    }
    if app.prefs.synced.developer_mode {
        groups.push(vec![copy(crate::t!("gs.role.copy_id"), role.to_string())]);
    }
    phoenix_menus_ui::items::grouped(groups)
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
        Target::DmMore => vec![act(&e, crate::t!("gdm.cleanup.menu"), |a, _, cx| a.open_gdm_cleanup(cx))],
        Target::Image(url) => image_items(&e, url.clone()),
        Target::WishlistAdd => wishlist_add_items(&e),
        Target::WishlistMore(w) => wishlist_more_items(&e, w.clone()),
        Target::AnnouncementSend { channel, can_thread } => announcement_items(*channel, *can_thread),
        Target::ModViewRoles { user, guild } => mod_view_role_items(app, &e, *user, *guild),
        Target::QuestMore(q) => quest_items(&e, q),
        Target::QuestBarMore(q) => quest_bar_items(&e, q),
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
        Target::AttachmentLink { url, name } => vec![
            copy(crate::t!("viewer.copy_link"), url.to_string()),
            copy(crate::t!("msg.copy_text"), name.to_string()),
        ],
        Target::ChannelMention(ch) => channel_mention_items(app, &e, *ch),
        Target::RoleMention { guild, role } => role_mention_items(app, &e, *guild, *role),
        Target::ProfileRole(role) => {
            let id = role.0.to_string();
            vec![MenuItem::action(crate::t!("gs.role.copy_id"), Some(crate::icons::path("id")), move |_, _, cx: &mut App| {
                cx.write_to_clipboard(ClipboardItem::new_string(id.clone()))
            })]
        }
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

#[allow(clippy::too_many_arguments)]
pub fn search_result_items(
    app: &PhoenixApp,
    e: &Ent,
    channel: Id,
    msg: Id,
    author: Id,
    pinned: bool,
    kind: u8,
    link: Option<SharedString>,
) -> Vec<MenuItem> {
    let mut groups: Vec<Vec<MenuItem>> = Vec::new();
    if let Some(sel) = crate::ui::chat::selection::selected_text() {
        groups.push(vec![MenuItem::action(crate::t!("ta.copy"), None, |_, _, cx: &mut App| {
            crate::ui::chat::selection::copy(cx);
        })
        .with_shortcut(phoenix_menus_ui::textarea::copy_keys())]);
        let url = crate::ui::chat::selection::google_url(&sel);
        groups.push(vec![MenuItem::action(crate::t!("msg.search_google"), Some(crate::icons::path("search")), move |_, _, cx: &mut App| cx.open_url(&url))]);
    }
    let rules = crate::ui::chat::panels::type_rules(kind);
    let guild = app.channels.get(&channel).and_then(|c| c.guild);
    let manage = crate::actions::has(app, guild, crate::actions::MANAGE_MESSAGES);
    let mut acts = Vec::new();
    if rules.pin && (guild.is_none() || crate::actions::has(app, guild, crate::actions::MANAGE_MESSAGES | (1 << 51))) {
        let label = if pinned { crate::t!("msg.unpin") } else { crate::t!("msg.pin") };
        let ep = e.clone();
        acts.push(MenuItem::action(label, Some(crate::icons::path("pin")), move |ev, _, cx: &mut App| {
            let skip = ev.modifiers().shift;
            ep.update(cx, |a, cx| {
                let found = a.find_msg(channel, msg).cloned().or_else(|| a.chat.search_menu_msg.clone().filter(|m| m.id == msg));
                match found {
                    Some(mut m) => {
                        m.pinned = pinned;
                        a.request_pin_message(channel, m, skip, cx)
                    }
                    None => a.set_pinned_by_id(channel, msg, !pinned, cx),
                }
            })
        }));
    }
    let eu = e.clone();
    acts.push(MenuItem::action(crate::t!("msg.mark_unread"), Some(crate::icons::path("mark-unread")), move |_, _, cx: &mut App| {
        eu.update(cx, |a, cx| a.mark_unread_by_id(channel, msg, cx))
    }));
    let el = e.clone();
    acts.push(MenuItem::action(crate::t!("msg.copy_link"), Some(crate::icons::path("link")), move |_, _, cx: &mut App| {
        el.update(cx, |a, cx| a.copy_message_link(channel, msg, cx))
    }));
    if rules.delete && (author == app.me.id || manage) {
        let ed = e.clone();
        acts.push(MenuItem::danger(crate::t!("msg.delete"), Some(crate::icons::path("delete")), move |ev, _, cx: &mut App| {
            let skip = ev.modifiers().shift;
            ed.update(cx, |a, cx| a.request_delete(channel, msg, skip, cx))
        }));
    }
    groups.push(acts);
    if let Some(url) = link {
        groups.push(native_link_items(e, url));
    }
    if app.prefs.synced.developer_mode {
        groups.push(vec![
            MenuItem::action(crate::t!("msg.copy_id"), Some(crate::icons::path("id")), move |_, _, cx: &mut App| {
                cx.write_to_clipboard(ClipboardItem::new_string(msg.0.to_string()))
            }),
            MenuItem::action(crate::t!("msg.copy_author_id"), Some(crate::icons::path("id")), move |_, _, cx: &mut App| {
                cx.write_to_clipboard(ClipboardItem::new_string(author.0.to_string()))
            }),
        ]);
    }
    let mut out = Vec::new();
    for g in groups {
        if !out.is_empty() {
            out.push(MenuItem::Separator);
        }
        out.extend(g);
    }
    out
}

pub fn security_key_items(e: &Ent, id: String, name: SharedString, last: bool) -> Vec<MenuItem> {
    let id2 = id.clone();
    vec![
        act(e, crate::t!("settings.mfa.key_edit"), move |_, w, cx| {
            let id = id.clone();
            crate::actions::open_modal(
                crate::ui::modals::Modal::Form(crate::ui::modals::Form {
                    title: crate::t!("settings.mfa.key_rename_title"),
                    subtitle: None,
                    fields: vec![crate::ui::modals::Field::new(crate::t!("settings.mfa.key_rename_label"), name.clone(), "").max_len(32)],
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
        }),
        {
            let e = e.clone();
            MenuItem::danger(crate::t!("common.delete"), None, move |_, w, cx: &mut App| {
                let id = id2.clone();
                e.update(cx, |a, cx| {
                    if !last {
                        a.blocked_write(crate::actions::guard::GuardedWrite::delete_webauthn(&id), cx);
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
                })
            })
        },
    ]
}

pub fn boost_bar_items(app: &PhoenixApp, e: &Ent, guild: Id) -> Vec<MenuItem> {
    let on = app.backend.guild_boosts(guild).is_some_and(|(_, on)| on);
    let manage = crate::actions::has(app, Some(guild), crate::actions::MANAGE_GUILD);
    let e = e.clone();
    vec![MenuItem::check(crate::t!("guild.boost_goal.enable"), on, move |_, _, cx: &mut App| {
        if !manage {
            return;
        }
        e.update(cx, |a, cx| {
            let edit = phoenix_api::rest::guild_server::SafetyEdit { premium_progress_bar_enabled: Some(!on), ..Default::default() };
            crate::ui::server_pages::write(a, phoenix_api::rest::guild_server::ServerCall::EditSafety { guild: crate::ui::server_pages::sf(guild), edit }, None, cx);
        })
    })]
}

pub const ACKNOWLEDGEMENTS_URL: &str = "https://discord.com/acknowledgements";
pub const SUPPORT_URL: &str = "https://support.discord.com";
pub const PRIVACY_URL: &str = "https://discord.com/privacy";
pub const TERMS_URL: &str = "https://discord.com/terms";

pub fn settings_more_items(e: &Ent) -> Vec<MenuItem> {
    let url = |label: SharedString, url: &'static str| MenuItem::action(label, None, move |_, _, cx: &mut App| cx.open_url(url));
    vec![
        act(e, crate::t!("settings.more.changelog"), |a, _, cx| {
            if let Some(s) = a.settings.as_mut() {
                s.show_changelog = true;
            }
            crate::updater::spawn_changelog(cx);
            cx.notify();
        }),
        url(crate::t!("settings.more.acknowledgements"), ACKNOWLEDGEMENTS_URL),
        url(crate::t!("settings.more.support"), SUPPORT_URL),
    ]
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
    fn spell_target_reads_the_word_under_the_pointer() {
        let text = "salut fauxx ami";
        let t = spell_target(text, 8, |w| w == "fauxx", |_| Some(vec!["faux".into()]), |_| Some("ami".into()));
        assert_eq!(t.word, Some((6..11, "fauxx".to_owned())));
        assert_eq!(t.corrections, vec!["faux".to_owned()]);
        assert_eq!(t.learned, None);
        let t = spell_target(text, 1, |w| w == "fauxx", |_| None, |_| Some("ami".into()));
        assert_eq!(t.word, None);
        assert_eq!(t.learned.as_deref(), Some("ami"));
        let t = spell_target(text, 8, |w| w == "fauxx", |_| None, |_| None);
        assert!(t.corrections.is_empty());
        assert!(spellcheck_article_url().ends_with("/articles/360000877191"));
    }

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
