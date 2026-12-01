use std::rc::Rc;

use gpui::{AnyElement, App, Context, Pixels, Point, Window};

pub use phoenix_menus_ui::nav_view::{Target, any_inbox_bell_open, close_bell, forget_local_guild_mute, guild_muted, is_bell_open, is_inbox_bell_open, is_open, open, toggle_bell, toggle_inbox_bell};
use phoenix_menus_ui::nav_view::{NavMenusHost, forum_posts_item, guild_notify_items, level_label, mute_item, notify_radios};
use phoenix_menus_ui::nav::{MANAGE_CHANNELS, MANAGE_EVENTS, SERVER_SETTINGS_PERMS, server_asset_link};
use phoenix_menus_ui::items::{act, copy};

use crate::{
    app::PhoenixApp,
    model::{ChannelKind, Id},
    ui::{
        context_menu::{self, MenuItem},
        home::data::{NavRequest, Overlay},
    },
};

type Ent = gpui::Entity<PhoenixApp>;

fn guild_icon_hash(app: &PhoenixApp, g: Id) -> Option<String> {
    let crate::model::ImageRef::Url(url) = &app.guilds.iter().find(|x| x.id == g)?.icon else { return None };
    phoenix_menus_ui::nav::guild_icon_hash(url, g)
}

fn copy_server_info(app: &PhoenixApp, g: Id, icons: bool) -> Option<MenuItem> {
    if !app.prefs.synced.developer_mode {
        return None;
    }
    let icon = |item: MenuItem, name: &str| if icons { item.with_icon(name) } else { item };
    let mut sub = vec![icon(copy(crate::t!("menu.copy_server_id"), g.0.to_string()), "id")];
    if let Some(h) = guild_icon_hash(app, g) {
        sub.push(icon(copy(crate::t!("menu.copy_server_icon_link"), server_asset_link("icons", g, &h, 1024)), "link"));
    }
    if let Some(h) = app.nav.banners.get(&g) {
        sub.push(icon(copy(crate::t!("menu.copy_server_banner_link"), server_asset_link("banners", g, h, 480)), "link"));
    }
    Some(if icons {
        MenuItem::submenu_with_icon(crate::t!("menu.copy_server_info"), "info", sub)
    } else {
        MenuItem::submenu(crate::t!("menu.copy_server_info"), sub)
    })
}

fn perms(app: &PhoenixApp, g: Id, bit: u64) -> bool {
    crate::ui::inbox::has_perm(app.backend.guild_permissions(g), bit)
}

fn can_server_settings(app: &PhoenixApp, g: Id) -> bool {
    let owner = app.guilds.iter().find(|x| x.id == g).and_then(|x| x.owner) == Some(app.me.id);
    owner || crate::ui::inbox::has_perm(app.backend.guild_permissions(g), SERVER_SETTINGS_PERMS)
}

pub fn guild_dropdown(app: &PhoenixApp, g: Id, cx: &mut Context<PhoenixApp>) -> Vec<MenuItem> {
    let e = cx.entity();
    let mut items = Vec::new();
    let owner = app.guilds.iter().find(|x| x.id == g).and_then(|x| x.owner) == Some(app.me.id);
    let (manage_channels, events) = (perms(app, g, MANAGE_CHANNELS), perms(app, g, MANAGE_EVENTS));
    let community = app.guilds.iter().any(|x| x.id == g && x.community);
    items.push(
        act(&e, crate::t!("settings.page.server_boost"), move |_, _, cx| {
            crate::ui::boost_layer::open(g);
            cx.notify();
        })
        .with_icon("chat/boost"),
    );
    if let Some((tag, badge)) = crate::ui::modals::guild_tag::tag_of(app, g) {
        let chip = crate::ui::modals::guild_tag::chip(g, &tag, badge.as_deref(), &crate::ui::modals::guild_tag::MENU_CHIP);
        let chip = gpui::IntoElement::into_any_element(chip);
        let ee = e.clone();
        let open: crate::ui::context_menu::Handler = std::rc::Rc::new(move |_, _, cx: &mut App| ee.update(cx, |a, cx| a.open_guild_tag_adopt(g, cx)));
        items.push(MenuItem::leading(crate::t!("guild_tag.menu"), chip, None, Some(open)));
    }
    items.push(MenuItem::Separator);
    items.push(act(&e, crate::t!("menu.invite_to_server"), move |a, _, cx| a.open_invite_people(g, cx)).with_icon("add-to-dm"));
    if can_server_settings(app, g) {
        items.push(act(&e, crate::t!("menu.server_settings"), move |a, window, cx| {
            a.open_server_settings(g, 0, cx);
            window.refresh();
        }).with_icon("gear"));
    }
    if crate::ui::modals::server_settings::visible(app, g, "menu.gs.analytics") {
        let section = crate::ui::modals::server_settings::section_index("menu.gs.analytics");
        items.push(act(&e, crate::t!("menu.gs.analytics"), move |a, _, cx| a.open_server_settings(g, section, cx)).with_icon("picker/trending"));
    }
    if manage_channels {
        items.push(act(&e, crate::t!("menu.create_channel"), move |a, _, cx| a.open_create_channel(g, None, crate::model::ChannelKind::Text, cx)).with_icon("plus-circle"));
        items.push(
            act(&e, crate::t!("menu.create_category"), move |a, _, cx| a.open_create_channel(g, None, crate::model::ChannelKind::Category, cx))
                .with_icon("menu/folder-plus"),
        );
    }
    if events {
        items.push(act(&e, crate::t!("menu.create_event"), move |a, _, cx| a.open_create_event(g, cx)).with_icon("inbox/schedule"));
    }
    if !crate::ui::modals::active_threads::active_threads(app, g).is_empty() {
        items.push(act(&e, crate::t!("menu.active_threads"), move |a, _, cx| a.open_active_threads(g, cx)).with_icon("chat"));
    }
    items.push(act(&e, crate::t!("menu.gs.app_directory"), |_, _, cx| crate::ui::modals::server_settings::open_app_directory(cx)).with_icon("apps"));
    items.push(MenuItem::Separator);
    items.extend(crate::actions::channel::show_all_item(app, &e, g).map(|i| i.with_icon("chat/eye")));
    items.push(
        act(&e, crate::t!("menu.notify_settings"), move |a, _, cx| {
            let st = crate::ui::modals::guild_notify::State::new(a, g);
            crate::actions::open_modal(crate::ui::modals::Modal::GuildNotify(st), None);
            cx.notify();
        })
        .with_icon("bell"),
    );
    items.push(act(&e, crate::t!("menu.privacy_settings"), move |a, _, cx| a.open_privacy_settings(g, cx)).with_icon("shield"));
    items.push(MenuItem::Separator);
    items.push(act(&e, crate::t!("menu.edit_server_profile"), move |a, _, cx| a.open_server_profile(g, cx)).with_icon("pen"));
    items.push(MenuItem::check(crate::t!("menu.hide_muted"), app.nav.hide_muted.contains(&g), {
        let e = e.clone();
        move |_, _, cx: &mut App| {
            e.update(cx, |a, cx| {
                if !a.nav.hide_muted.remove(&g) {
                    a.nav.hide_muted.insert(g);
                }
                a.rebuild_sidebar();
                a.save_nav_prefs();
                cx.notify();
            })
        }
    })
    .with_icon("chat/eye-slash"));
    let mut danger = Vec::new();
    if community && perms(app, g, crate::actions::admin::INCIDENT_PERMS) {
        let locked = app.under_lockdown(g);
        let (label, icon) = if locked { (crate::t!("menu.security_actions_edit"), "lock-unlocked") } else { (crate::t!("menu.security_actions"), "lock") };
        danger.push(MenuItem::danger(label, Some(crate::icons::path(icon)), {
            let e = e.clone();
            move |_, _, cx: &mut App| e.update(cx, |a, cx| a.open_security_actions(g, cx))
        }));
    }
    if crate::ui::modals::report_raid::visible(app, g) {
        danger.push(MenuItem::danger(crate::t!("menu.report_raid"), Some(crate::icons::path("shield")), {
            let e = e.clone();
            move |_, _, cx: &mut App| e.update(cx, |a, cx| a.open_report_raid(g, cx))
        }));
    }
    if !owner {
        danger.push(MenuItem::danger(crate::t!("menu.leave_server"), Some(crate::icons::path("door-exit")), {
            let e = e.clone();
            move |_, _, cx: &mut App| e.update(cx, |a, cx| a.show_overlay(Overlay::LeaveGuild(g), cx))
        }));
    }
    if !danger.is_empty() {
        items.push(MenuItem::Separator);
        items.extend(danger);
    }
    if let Some(info) = copy_server_info(app, g, true) {
        items.push(MenuItem::Separator);
        items.push(info);
    }
    items
}

pub fn favorites_items(e: &Ent) -> Vec<MenuItem> {
    let hide = e.clone();
    vec![
        act(e, crate::t!("fav.thread_settings"), |a, _, cx| crate::ui::favorites::open_thread_settings(a, cx)),
        MenuItem::Separator,
        MenuItem::danger(crate::t!("fav.hide"), None, move |_, _, cx: &mut App| hide.update(cx, crate::ui::favorites::hide)),
    ]
}

pub fn favorites_add_items(e: &Ent) -> Vec<MenuItem> {
    vec![
        act(e, crate::t!("fav.add_title"), |_, _, cx| {
            crate::ui::favorites::open_add_modal();
            cx.notify();
        }),
        MenuItem::Separator,
        act(e, crate::t!("fav.create_category"), |_, _, cx| crate::ui::favorites::open_create_category(cx)),
    ]
}


fn rail_move(app: &PhoenixApp, e: &Ent, item: crate::ui::modals::gdm::RailRef) -> Option<MenuItem> {
    use crate::ui::modals::gdm::{Dest, RailRef, placement};
    let tree = crate::ui::inbox::folder_tree(app);
    let (in_folder, first, last) = placement(&tree, item)?;
    let go = |dest: Dest| move |a: &mut PhoenixApp, _: &mut Window, cx: &mut Context<PhoenixApp>| a.move_in_rail(item, dest, cx);
    let place = |label: &'static str, disabled: bool, dest: Dest| {
        if disabled { MenuItem::disabled(crate::t!(label), None) } else { act(e, crate::t!(label), go(dest)) }
    };
    let mut items = Vec::new();
    let folders: Vec<&crate::ui::home::data::GuildFolder> = tree.iter().filter(|f| f.id.is_some()).collect();
    if let RailRef::Guild(g) = item
        && !folders.is_empty()
    {
        let current = tree.iter().find(|f| f.guilds.contains(&g)).and_then(|f| f.id);
        let mut dests = vec![place("menu.no_folder", current.is_none(), Dest::NoFolder), MenuItem::Separator];
        for f in folders {
            let id = f.id.unwrap_or_default();
            let name = f.name.clone().unwrap_or_else(|| crate::t!("folder.unnamed"));
            dests.push(if current == Some(id) { MenuItem::disabled(name, None) } else { act(e, name, go(Dest::Folder(id))) });
        }
        items.push(MenuItem::submenu(crate::t!("menu.move_folder"), dests));
        items.push(MenuItem::Separator);
    }
    let (fl, ll) = if in_folder { ("menu.move_first_folder", "menu.move_last_folder") } else { ("menu.move_first", "menu.move_last") };
    items.push(place(fl, first, Dest::First));
    items.push(place(ll, last, Dest::Last));
    Some(MenuItem::submenu(crate::t!("menu.move_to"), items))
}

pub fn render(app: &PhoenixApp, cx: &mut Context<PhoenixApp>) -> Option<AnyElement> {
    let (target, pos) = phoenix_menus_ui::nav_view::opened().filter(|(t, _)| !matches!(t, Target::InboxBell(_)))?;
    render_target(app, target, pos, cx)
}

pub fn render_inbox_bell(app: &PhoenixApp, cx: &mut Context<PhoenixApp>) -> Option<AnyElement> {
    let (target, pos) = phoenix_menus_ui::nav_view::opened().filter(|(t, _)| matches!(t, Target::InboxBell(_)))?;
    render_target(app, target, pos, cx)
}

fn render_target(app: &PhoenixApp, target: Target, pos: Point<Pixels>, cx: &mut Context<PhoenixApp>) -> Option<AnyElement> {
    let e = cx.entity();
    let dev = app.prefs.synced.developer_mode;
    let mut items = Vec::new();
    match target {
        Target::Channel(id) => {
            let ch = app.channels.get(&id)?;
            let (guild, muted) = (ch.guild, ch.muted);
            if ch.unread || ch.mentions > 0 {
                items.push(act(&e, crate::t!("menu.mark_read"), move |a, _, cx| a.mark_nav_read(Target::Channel(id), cx)));
            } else {
                items.push(MenuItem::disabled(crate::t!("menu.mark_read"), None));
            }
            items.push(MenuItem::Separator);
            if let Some(g) = guild {
                let cat = ch.kind == ChannelKind::Category;
                let voice = matches!(ch.kind, ChannelKind::Voice | ChannelKind::Stage);
                let stage = ch.kind == ChannelKind::Stage;
                let forum = ch.kind == ChannelKind::Forum;
                let manage = perms(app, g, MANAGE_CHANNELS);
                if cat {
                    let collapsed = app.side.collapsed.contains(&id);
                    let ec = e.clone();
                    items.push(MenuItem::check(crate::t!("menu.collapse_category"), collapsed, move |_, _, cx: &mut App| {
                        ec.update(cx, |a, cx| a.toggle_category_saved(id, cx))
                    }));
                    let any_expanded = app
                        .guild_channels
                        .get(&g)
                        .into_iter()
                        .flatten()
                        .filter(|c| app.channels.get(c).is_some_and(|c| c.kind == ChannelKind::Category))
                        .any(|c| !app.side.collapsed.contains(c));
                    if any_expanded {
                        items.push(act(&e, crate::t!("menu.collapse_all"), move |a, _, cx| {
                            let cats: Vec<Id> = a
                                .guild_channels
                                .get(&g)
                                .into_iter()
                                .flatten()
                                .filter(|c| a.channels.get(c).is_some_and(|c| c.kind == ChannelKind::Category))
                                .copied()
                                .collect();
                            for c in cats {
                                if !a.side.collapsed.contains(&c) {
                                    a.toggle_category_saved(c, cx);
                                }
                            }
                        }));
                    }
                } else {
                    items.push(crate::actions::channel::favorite_item(app, &e, id));
                    items.push(MenuItem::Separator);
                    let invite = if voice && !stage { "menu.invite_voice_channel" } else { "menu.invite_channel" };
                    items.push(act(&e, crate::t!(invite), move |a, _, cx| a.open_invite_people(g, cx)));
                    items.push(crate::actions::channel::pin_item(&e, id, false));
                    items.push(copy(crate::t!("menu.copy_link"), format!("https://discord.com/channels/{}/{}", g.0, id.0)));
                    if voice {
                        items.push(MenuItem::Separator);
                        items.push(act(&e, crate::t!("menu.open_voice_chat"), move |a, _, cx| a.open_channel_chat(id, cx)));
                        if app.vc.voice_channel != Some(id) && app.entrance_sound_for(id).is_some() {
                            items.push(act(&e, crate::t!("menu.join_without_sound"), move |a, _, cx| a.join_voice_without_sound(id, cx)));
                        }
                        if app.vc.voice_channel == Some(id) {
                            items.push(act(&e, crate::t!("menu.set_voice_status"), move |a, _, cx| a.open_voice_status(id, cx)));
                        }
                        let hidden = crate::ui::voice_row::names_hidden(id);
                        let e2 = e.clone();
                        items.push(MenuItem::check(crate::t!("menu.hide_voice_names"), hidden, move |_, _, cx: &mut App| {
                            crate::ui::voice_row::set_names_hidden(id, !hidden);
                            e2.update(cx, |a, cx| {
                                a.rebuild_sidebar();
                                cx.notify();
                            });
                        }));
                    }
                }
                items.push(MenuItem::Separator);
                let (mute, unmute) = if cat {
                    (crate::t!("menu.mute_category"), crate::t!("menu.unmute_category"))
                } else {
                    (crate::t!("menu.mute_channel"), crate::t!("menu.unmute_channel"))
                };
                items.push(mute_item(app, &e, mute, unmute, muted, guild, Some(id)));
                if !voice || stage {
                    let mut radios = notify_radios(app, &e, guild, Some(id));
                    if forum {
                        radios.splice(0..0, [forum_posts_item(app, &e, g, id), MenuItem::Separator]);
                    }
                    items.push(MenuItem::submenu(crate::t!("menu.notify_settings"), radios).with_subtext(level_label(app, guild, Some(id))));
                }
                if manage {
                    items.push(MenuItem::Separator);
                    if cat {
                        items.extend(crate::actions::channel::category_move_item(app, &e, g, id));
                    } else {
                        items.push(crate::actions::channel::move_to_item(app, &e, g, id));
                    }
                    items.push(MenuItem::Separator);
                    if cat {
                        items.push(act(&e, crate::t!("menu.edit_category"), move |a, _, cx| a.open_channel_settings(id, cx)));
                        items.push(MenuItem::danger(crate::t!("menu.delete_category"), None, {
                            let e = e.clone();
                            move |_, _, cx: &mut App| e.update(cx, |a, cx| a.confirm_delete_channel(id, cx))
                        }));
                    } else {
                        items.push(act(&e, crate::t!("menu.edit_channel"), move |a, _, cx| a.open_channel_settings(id, cx)));
                        items.push(act(&e, crate::t!("menu.clone_channel"), move |a, _, cx| a.open_clone_channel(g, id, cx)));
                        let parent = app.channels.get(&id).and_then(|c| c.parent);
                        let create = match ch.kind {
                            ChannelKind::Text => Some(("menu.create_text_channel", ChannelKind::Text)),
                            ChannelKind::Voice => Some(("menu.create_voice_channel", ChannelKind::Voice)),
                            _ => None,
                        };
                        if let Some((create, kind)) = create {
                            items.push(act(&e, crate::t!(create), move |a, _, cx| a.open_create_channel(g, parent, kind, cx)));
                        }
                        items.push(MenuItem::danger(crate::t!("menu.delete_channel"), None, {
                            let e = e.clone();
                            move |_, _, cx: &mut App| e.update(cx, |a, cx| a.confirm_delete_channel(id, cx))
                        }));
                    }
                }
                if dev {
                    items.push(MenuItem::Separator);
                    let key = if cat { "menu.copy_category_id" } else { "menu.copy_channel_id" };
                    items.push(copy(crate::t!(key), id.0.to_string()).with_icon("id"));
                }
            } else {
                let peer = ch.voice_users.first().copied();
                let is_group = app.nav.extras.get(&id).is_some_and(|x| x.recipients > 1);
                items.push(crate::actions::channel::pin_item(&e, id, true).with_icon("pin"));
                items.push(crate::actions::channel::favorite_item(app, &e, id));
                items.push(MenuItem::Separator);
                if is_group {
                    if app.nav.extras.get(&id).and_then(|x| x.owner) == Some(app.me.id) {
                        items.push(act(&e, crate::t!("menu.invites"), move |a, _, cx| a.open_group_invites(id, cx)));
                    }
                    items.push(act(&e, crate::t!("menu.edit_group"), move |a, _, cx| a.open_edit_group(id, cx)));
                    items.push(MenuItem::Separator);
                    items.push(mute_item(app, &e, crate::t!("menu.mute_conversation"), crate::t!("menu.unmute_conversation"), muted, None, Some(id)));
                    items.push(MenuItem::Separator);
                    items.push(MenuItem::danger(crate::t!("menu.leave_group"), None, {
                        let e = e.clone();
                        move |_, _, cx: &mut App| e.update(cx, |a, cx| a.close_dm(id, cx))
                    }));
                } else {
                    if let Some(u) = peer {
                        items.push(act(&e, crate::t!("menu.profile"), move |a, _, cx| a.open_profile_modal(u, cx)));
                        items.push(act(&e, crate::t!("menu.call"), move |a, _, cx| a.open_call_ui(u, cx)));
                        items.push(act(&e, crate::t!(crate::actions::user::note_label(app, u)), move |a, _, cx| a.open_profile_modal(u, cx)).with_subtext(crate::t!("menu.note_subtext")));
                        if let Some(r) = app.nav.relationship(u).filter(|r| r.kind == crate::ui::home::data::RelationshipKind::Friend) {
                            items.push(act(&e, crate::ui::modals::nickname::friend_title(r.nickname.is_some()), move |a, _, cx| a.open_friend_nickname(u, cx)));
                        }
                    }
                    items.push(act(&e, crate::t!("menu.close_dm"), move |a, _, cx| a.close_dm(id, cx)));
                    if let Some(u) = peer {
                        items.push(MenuItem::Separator);
                        items.push(MenuItem::submenu(crate::t!("menu.apps"), vec![MenuItem::disabled(crate::t!("menu.apps_none"), None)]));
                        let invites: Vec<MenuItem> = app
                            .guilds
                            .iter()
                            .map(|x| {
                                let gid = x.id;
                                act(&e, x.name.clone(), move |a, _, cx| a.open_invite_people(gid, cx))
                            })
                            .collect();
                        if !invites.is_empty() {
                            items.push(MenuItem::submenu(crate::t!("menu.invite_to_server"), invites));
                        }
                        if app.nav.relationship(u).is_some_and(|r| r.kind == crate::ui::home::data::RelationshipKind::Friend) {
                            items.push(act(&e, crate::t!("menu.remove_friend"), move |a, _, cx| a.confirm_remove_friend(u, cx)));
                        }
                        let ign = if crate::actions::user::is_ignored(u) { "menu.unignore" } else { "menu.ignore" };
                        items.push(act(&e, crate::t!(ign), move |a, _, cx| a.request_ignore(u, cx)));
                        let eb = e.clone();
                        items.push(MenuItem::danger(crate::t!("menu.block"), None, move |_, _, cx: &mut App| eb.update(cx, |a, cx| a.confirm_block(u, cx))));
                    }
                    items.push(MenuItem::Separator);
                    let who = format!("@{}", ch.name);
                    items.push(mute_item(app, &e, crate::t!("menu.mute_who", who = who), crate::t!("menu.unmute_who", who = who), muted, None, Some(id)));
                }
                if dev {
                    items.push(MenuItem::Separator);
                    if let Some(u) = peer.filter(|_| !is_group) {
                        items.push(copy(crate::t!("common.copy_user_id"), u.0.to_string()).with_icon("id"));
                    }
                    items.push(copy(crate::t!("menu.copy_channel_id"), id.0.to_string()).with_icon("id"));
                }
            }
        }
        Target::SidebarBlank(g) => {
            items.push(MenuItem::check(crate::t!("menu.hide_muted"), app.nav.hide_muted.contains(&g), {
                let e = e.clone();
                move |_, _, cx: &mut App| {
                    e.update(cx, |a, cx| {
                        if !a.nav.hide_muted.remove(&g) {
                            a.nav.hide_muted.insert(g);
                        }
                        a.rebuild_sidebar();
                        a.save_nav_prefs();
                        cx.notify();
                    })
                }
            }));
            items.push(MenuItem::Separator);
            if perms(app, g, MANAGE_CHANNELS) {
                items.push(act(&e, crate::t!("menu.create_channel"), move |a, _, cx| a.open_create_channel(g, None, ChannelKind::Text, cx)));
                items.push(act(&e, crate::t!("menu.create_category"), move |a, _, cx| a.open_create_channel(g, None, ChannelKind::Category, cx)));
            }
            items.push(act(&e, crate::t!("menu.invite_to_server"), move |a, _, cx| a.open_invite_people(g, cx)));
        }
        Target::ChannelHeader(id) => {
            let ch = app.channels.get(&id)?;
            let (guild, muted) = (ch.guild, ch.muted);
            let g = guild?;
            let manage = perms(app, g, MANAGE_CHANNELS);
            items.push(crate::actions::channel::pin_item(&e, id, false));
            items.push(MenuItem::Separator);
            items.push(mute_item(app, &e, crate::t!("menu.mute_channel"), crate::t!("menu.unmute_channel"), muted, guild, Some(id)));
            items.push(MenuItem::Separator);
            items.push(crate::actions::channel::favorite_item(app, &e, id));
            items.push(MenuItem::Separator);
            items.push(MenuItem::submenu(crate::t!("menu.notify_settings"), notify_radios(app, &e, guild, Some(id))).with_subtext(level_label(app, guild, Some(id))));
            if manage {
                items.push(act(&e, crate::t!("menu.edit_channel"), move |a, _, cx| a.open_channel_settings(id, cx)));
            }
            items.push(MenuItem::Separator);
            items.push(act(&e, crate::t!("menu.invite_channel"), move |a, _, cx| a.open_invite_people(g, cx)));
            items.push(copy(crate::t!("menu.copy_link"), format!("https://discord.com/channels/{}/{}", g.0, id.0)));
            if manage {
                let parent = ch.parent;
                items.push(act(&e, crate::t!("menu.clone_channel"), move |a, _, cx| a.open_clone_channel(g, id, cx)));
                items.push(act(&e, crate::t!("menu.create_text_channel"), move |a, _, cx| a.open_create_channel(g, parent, ChannelKind::Text, cx)));
                items.push(act(&e, crate::t!("menu.create_voice_channel"), move |a, _, cx| a.open_create_channel(g, parent, ChannelKind::Voice, cx)));
                items.push(MenuItem::danger(crate::t!("menu.delete_channel"), None, {
                    let e = e.clone();
                    move |_, _, cx: &mut App| e.update(cx, |a, cx| a.confirm_delete_channel(id, cx))
                }));
            }
            if dev {
                items.push(MenuItem::Separator);
                items.push(copy(crate::t!("menu.copy_channel_id"), id.0.to_string()).with_icon("id"));
            }
        }
        Target::Guild(g) => {
            let muted = guild_muted(app, g);
            let hide = app.nav.hide_muted.contains(&g);
            let owner = app.guilds.iter().find(|x| x.id == g).and_then(|x| x.owner) == Some(app.me.id);
            let (manage_channels, events) = (perms(app, g, MANAGE_CHANNELS), perms(app, g, MANAGE_EVENTS));
            if app.guilds.iter().find(|x| x.id == g).is_some_and(|x| x.unread || x.mentions > 0) {
                items.push(act(&e, crate::t!("menu.mark_read"), move |a, _, cx| a.mark_nav_read(Target::Guild(g), cx)));
            } else {
                items.push(MenuItem::disabled(crate::t!("menu.mark_read"), None));
            }
            items.push(MenuItem::Separator);
            items.push(act(&e, crate::t!("menu.invite_to_server"), move |a, _, cx| a.open_invite_people(g, cx)));
            items.push(MenuItem::Separator);
            items.push(mute_item(app, &e, crate::t!("menu.mute_server"), crate::t!("menu.unmute_server"), muted, Some(g), None));
            let en = e.clone();
            let mut notify = MenuItem::submenu(crate::t!("menu.notify_settings"), guild_notify_items(app, &e, g)).with_subtext(level_label(app, Some(g), None));
            if let MenuItem::Submenu { on_click, .. } = &mut notify {
                *on_click = Some(Rc::new(move |_, _, cx: &mut App| {
                    en.update(cx, |a, cx| {
                        let st = crate::ui::modals::guild_notify::State::new(a, g);
                        crate::actions::open_modal(crate::ui::modals::Modal::GuildNotify(st), None);
                        cx.notify();
                    })
                }));
            }
            items.push(notify);
            items.push(MenuItem::check(crate::t!("menu.hide_muted"), hide, {
                let e = e.clone();
                move |_, _, cx: &mut App| {
                    e.update(cx, |a, cx| {
                        if !a.nav.hide_muted.remove(&g) {
                            a.nav.hide_muted.insert(g);
                        }
                        a.rebuild_sidebar();
                        a.save_nav_prefs();
                        cx.notify();
                    })
                }
            }));
            items.extend(crate::actions::channel::show_all_item(app, &e, g));
            items.push(MenuItem::Separator);
            if can_server_settings(app, g) {
                items.push(crate::actions::channel::server_settings_item(app, &e, g));
            }
            items.push(act(&e, crate::t!("menu.privacy_settings"), move |a, _, cx| a.open_privacy_settings(g, cx)));
            items.push(act(&e, crate::t!("menu.edit_server_profile"), move |a, _, cx| a.open_server_profile(g, cx)));
            if manage_channels || events {
                items.push(MenuItem::Separator);
                if manage_channels {
                    items.push(act(&e, crate::t!("menu.create_channel"), move |a, _, cx| a.open_create_channel(g, None, crate::model::ChannelKind::Text, cx)));
                    items.push(act(&e, crate::t!("menu.create_category"), move |a, _, cx| a.open_create_channel(g, None, crate::model::ChannelKind::Category, cx)));
                }
                if events {
                    items.push(act(&e, crate::t!("menu.create_event"), move |a, _, cx| a.open_create_event(g, cx)));
                }
            }
            items.push(MenuItem::Separator);
            if let Some(mv) = rail_move(app, &e, crate::ui::modals::gdm::RailRef::Guild(g)) {
                items.push(mv);
                items.push(MenuItem::Separator);
            }
            if app.guilds.iter().any(|x| x.id == g && x.community) && perms(app, g, crate::actions::admin::INCIDENT_PERMS) {
                let label = if app.under_lockdown(g) { crate::t!("menu.security_actions_edit") } else { crate::t!("menu.security_actions") };
                items.push(MenuItem::danger(label, None, {
                    let e = e.clone();
                    move |_, _, cx: &mut App| e.update(cx, |a, cx| a.open_security_actions(g, cx))
                }));
            }
            if !owner {
                items.push(MenuItem::danger(crate::t!("menu.leave_server"), None, {
                    let e = e.clone();
                    move |_, _, cx: &mut App| e.update(cx, |a, cx| a.show_overlay(Overlay::LeaveGuild(g), cx))
                }));
            }
            if let Some(info) = copy_server_info(app, g, false) {
                if !matches!(items.last(), Some(MenuItem::Separator)) {
                    items.push(MenuItem::Separator);
                }
                items.push(info);
            }
            if matches!(items.last(), Some(MenuItem::Separator)) {
                items.pop();
            }
        }
        Target::ChannelBell(id) | Target::InboxBell(id) if app.backend.thread_info(id).is_some() => {
            items.push(crate::ui::thread_menu::mute_item(app, &e, id));
            items.push(MenuItem::Separator);
            if let MenuItem::Submenu { items: radios, .. } = crate::ui::thread_menu::notify_item(app, &e, id) {
                items.extend(radios);
            } else {
                items.push(crate::ui::thread_menu::notify_item(app, &e, id));
            }
        }
        Target::ChannelBell(id) | Target::InboxBell(id) => {
            let ch = app.channels.get(&id)?;
            let guild = ch.guild;
            let muted = ch.muted;
            items.push(mute_item(
                app,
                &e,
                crate::t!("menu.mute_channel"),
                crate::t!("menu.unmute_channel"),
                muted,
                guild,
                Some(id),
            ));
            items.push(MenuItem::Separator);
            if let (Target::InboxBell(_), Some(g)) = (target, guild) {
                items.push(mute_item(app, &e, crate::t!("menu.mute_server"), crate::t!("menu.unmute_server"), guild_muted(app, g), Some(g), None));
                items.push(MenuItem::Separator);
            }
            items.extend(notify_radios(app, &e, guild, Some(id)));
        }
        Target::RtcChannel(id) => {
            let ch = app.channels.get(&id)?;
            if let (Some(g), true) = (ch.guild, matches!(ch.kind, ChannelKind::Voice | ChannelKind::Stage)) {
                let invite = if ch.kind == ChannelKind::Voice { "menu.invite_voice_channel" } else { "menu.invite_channel" };
                items.push(act(&e, crate::t!(invite), move |a, _, cx| a.open_invite_people(g, cx)));
                items.push(copy(crate::t!("menu.copy_link"), format!("https://discord.com/channels/{}/{}", g.0, id.0)));
                items.push(MenuItem::Separator);
            }
            if !crate::ui::call_popout::is_open() {
                items.push(act(&e, crate::t!("call.popout"), |_, _, cx| {
                    let app_entity = cx.entity();
                    cx.defer(move |cx| crate::ui::call_popout::open(app_entity, cx));
                }));
            }
            let shown = app.prefs.local.flag(crate::ui::voice_panel::SHOW_VOICE_STATES, false);
            let ec = e.clone();
            items.push(MenuItem::check(crate::t!("menu.show_voice_states"), shown, move |_, _, cx: &mut App| {
                ec.update(cx, |a, cx| {
                    a.prefs.local.ui.insert(crate::ui::voice_panel::SHOW_VOICE_STATES.into(), u64::from(!shown));
                    a.prefs.local.save();
                    cx.notify();
                })
            }));
        }
        Target::Thread(id) => items.extend(crate::ui::thread_menu::items(app, &e, id, crate::actions::thread::Place::ContextMenu)),
        Target::Favorites => items = favorites_items(&e),
        Target::FavoritesAdd => items = favorites_add_items(&e),
        Target::Folder(f) => {
            let members: Vec<Id> = app.nav.folders.iter().filter(|x| x.id == Some(f)).flat_map(|x| x.guilds.clone()).collect();
            let unread = app.guilds.iter().any(|g| members.contains(&g.id) && (g.unread || g.mentions > 0));
            if unread {
                items.push(act(&e, crate::t!("menu.mark_folder_read"), move |a, _, cx| a.mark_guilds_read(members.clone(), cx)));
            } else {
                items.push(MenuItem::disabled(crate::t!("menu.mark_folder_read"), None));
            }
            items.push(MenuItem::Separator);
            if let Some(mv) = rail_move(app, &e, crate::ui::modals::gdm::RailRef::Folder(f)) {
                items.push(mv);
                items.push(MenuItem::Separator);
            }
            items.push(act(&e, crate::t!("menu.folder_settings"), move |a, _, cx| a.open_folder_settings(f, cx)));
            if !app.nav.expanded_folders.is_empty() {
                items.push(act(&e, crate::t!("menu.close_all_folders"), |a, _, cx| {
                    a.nav.expanded_folders.clear();
                    a.save_nav_prefs();
                    cx.notify();
                }));
            }
        }
    }
    let dismiss: context_menu::Dismiss = Rc::new(|w, _| {
        phoenix_menus_ui::nav_view::close();
        w.refresh();
    });
    Some(match target {
        Target::InboxBell(_) => context_menu::render_anchored(pos, gpui::Anchor::TopRight, items, dismiss),
        _ => context_menu::render(pos, items, dismiss),
    })
}

impl PhoenixApp {
    pub fn mark_nav_read(&mut self, target: Target, cx: &mut Context<Self>) {
        let req = match target {
            Target::Channel(id) | Target::ChannelBell(id) | Target::InboxBell(id) | Target::Thread(id) => {
                if let Some(ch) = self.channels.get_mut(&id) {
                    ch.unread = false;
                    ch.mentions = 0;
                }
                NavRequest::AckChannel(id)
            }
            Target::Folder(_) | Target::Favorites | Target::FavoritesAdd | Target::RtcChannel(_) | Target::ChannelHeader(_) | Target::SidebarBlank(_) => return,
            Target::Guild(g) => return self.mark_guilds_read(vec![g], cx),
        };
        self.rebuild_sidebar();
        self.nav_request(req, cx, |_, _, _| {});
        cx.notify();
    }

    pub fn mark_guilds_read(&mut self, guilds: Vec<Id>, cx: &mut Context<Self>) {
        for g in &guilds {
            for id in self.guild_channels.get(g).cloned().unwrap_or_default() {
                if let Some(ch) = self.channels.get_mut(&id) {
                    ch.unread = false;
                    ch.mentions = 0;
                }
            }
            if let Some(guild) = self.guilds.iter_mut().find(|x| x.id == *g) {
                guild.unread = false;
                guild.mentions = 0;
            }
        }
        self.rebuild_sidebar();
        self.nav_request(NavRequest::AckGuilds(guilds), cx, |_, _, _| {});
        cx.notify();
    }

    pub(crate) fn apply_nav_mute(&mut self, guild: Option<Id>, channel: Option<Id>, muted: bool, secs: Option<u32>, cx: &mut Context<Self>) {
        match channel {
            Some(id) => {
                let mut category = false;
                if let Some(ch) = self.channels.get_mut(&id) {
                    ch.muted = muted;
                    category = ch.kind == ChannelKind::Category;
                }
                if muted && category && self.side.collapsed.insert(id) {
                    self.save_nav_prefs();
                }
            }
            None => {
                if let Some(g) = guild {
                    phoenix_menus_ui::nav_view::remember_guild_mute(g, muted);
                }
            }
        }
        self.rebuild_sidebar();
        self.nav_request(NavRequest::Mute { guild, channel, muted, secs }, cx, |_, _, _| {});
        self.inbox_mutes_changed(cx);
        cx.notify();
    }
}

impl NavMenusHost for PhoenixApp {
    fn set_nav_mute(&mut self, guild: Option<Id>, channel: Option<Id>, muted: bool, secs: Option<u32>, cx: &mut Context<Self>) {
        self.apply_nav_mute(guild, channel, muted, secs, cx)
    }

    fn nav_notify_level(&mut self, guild: Option<Id>, channel: Option<Id>, level: u8, cx: &mut Context<Self>) {
        self.nav_request(NavRequest::NotifyLevel { guild, channel, level }, cx, |_, _, _| {})
    }

    fn nav_guild_notify(&mut self, guild: Id, fields: serde_json::Value, cx: &mut Context<Self>) {
        self.nav_request(NavRequest::GuildNotify { guild, fields }, cx, |_, _, _| {})
    }
}
