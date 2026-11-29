use std::io::Write;
use std::time::{Duration, Instant};

use gpui::{AnyWindowHandle, Entity, HeadlessAppContext, point, px};
use phoenix_app::{
    app::PhoenixApp,
    model::{ChannelKind, Id},
};

fn rss_kib() -> u64 {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| s.lines().find(|l| l.starts_with("VmRSS:")).and_then(|l| l.split_whitespace().nth(1)?.parse().ok()))
        .unwrap_or(0)
}

fn draw(cx: &mut HeadlessAppContext, win: AnyWindowHandle) {
    cx.update_window(win, |_, w, _| w.refresh()).ok();
    cx.run_until_parked();
}

fn frames(cx: &mut HeadlessAppContext, win: AnyWindowHandle, ms: u64) {
    let end = Instant::now() + Duration::from_millis(ms);
    while Instant::now() < end {
        std::thread::sleep(Duration::from_millis(16));
        draw(cx, win);
    }
}

fn targets(a: &PhoenixApp, per_guild: usize, guilds: usize, dms: usize) -> Vec<Id> {
    let read = |c: &Id| a.channels.get(c).is_some_and(|ch| !ch.unread && ch.mentions == 0) && !a.is_trap_channel(*c);
    let mut out = Vec::new();
    for g in a.guilds.iter().filter(|g| a.guild_channels.contains_key(&g.id)).take(guilds) {
        let list = a.guild_channels.get(&g.id).into_iter().flatten().copied();
        out.extend(
            list.filter(|c| read(c) && a.channels.get(c).is_some_and(|ch| matches!(ch.kind, ChannelKind::Text | ChannelKind::Announcement)))
                .take(per_guild),
        );
    }
    out.extend(a.dms.iter().copied().filter(|d| read(d)).take(dms));
    out
}

pub fn run(cx: &mut HeadlessAppContext, win: AnyWindowHandle, v: &Entity<PhoenixApp>, heap: fn() -> i64, steps: usize) {
    let every: usize = std::env::var("PHX_SOAK_EVERY").ok().and_then(|x| x.parse().ok()).unwrap_or(5);
    let per_guild: usize = std::env::var("PHX_SOAK_PER_GUILD").ok().and_then(|x| x.parse().ok()).unwrap_or(4);
    let guilds: usize = std::env::var("PHX_SOAK_GUILDS").ok().and_then(|x| x.parse().ok()).unwrap_or(12);
    let dms: usize = std::env::var("PHX_SOAK_DMS").ok().and_then(|x| x.parse().ok()).unwrap_or(12);
    let csv_path = std::env::var("PHX_SOAK_CSV").unwrap_or_else(|_| "soak.csv".into());
    let mut csv = std::fs::File::create(&csv_path).expect("soak csv");
    let _ = writeln!(csv, "step,secs,rss_kib,heap_kib,cached_channels,cached_msgs,users,members,presences,profiles,channel");
    let plan = cx.update(|cx| targets(v.read(cx), per_guild, guilds, dms));
    println!("soak targets={} steps={steps}", plan.len());
    if plan.is_empty() {
        return;
    }
    let t0 = Instant::now();
    for step in 0..=steps {
        if step > 0 {
            let id = plan[(step - 1) % plan.len()];
            cx.update(|cx| {
                v.update(cx, |a, cx| {
                    let g = a.channels.get(&id).and_then(|c| c.guild);
                    if a.selected_guild != g {
                        a.select_guild(g, cx);
                    }
                    a.select_channel(id, cx);
                })
            });
            let wait = Instant::now();
            while wait.elapsed() < Duration::from_secs(6)
                && !cx.update(|cx| v.read(cx).messages.get(&id).is_some_and(|e| e.loaded_once))
            {
                std::thread::sleep(Duration::from_millis(20));
                draw(cx, win);
            }
            frames(cx, win, 300);
            for _ in 0..4 {
                cx.update(|cx| v.read(cx).message_list.scroll_by(px(-500.)));
                frames(cx, win, 120);
            }
            let (author, image) = cx.update(|cx| {
                let a = v.read(cx);
                let msgs = a.messages.get(&id).map(|e| e.msgs.as_slice()).unwrap_or_default();
                let author = msgs.iter().rev().map(|m| m.author).find(|u| *u != a.me.id);
                let image = msgs.iter().rev().flat_map(|m| m.attachments.iter()).find(|x| x.is_image && !x.spoiler).cloned();
                (author, image)
            });
            if let Some(u) = author {
                cx.update_window(win, |_, window, cx| {
                    v.update(cx, |a, cx| {
                        let g = a.selected_guild;
                        a.open_profile(u, g, point(px(400.), px(300.)), window, cx)
                    })
                })
                .ok();
                frames(cx, win, 400);
                cx.update(|cx| v.update(cx, |a, cx| {
                    a.people.popout = None;
                    cx.notify();
                }));
            }
            if let Some(x) = image {
                cx.update(|cx| {
                    phoenix_app::media::open_viewer(
                        phoenix_app::media::ViewerImage {
                            url: x.url.clone(),
                            original: x.original.clone(),
                            filename: x.filename.clone(),
                            width: x.width,
                            height: x.height,
                            author: None,
                            video: None,
                        },
                        cx,
                    )
                });
                frames(cx, win, 500);
                cx.update(phoenix_app::media::close_viewer);
            }
            cx.update(|cx| v.read(cx).message_list.scroll_to_end());
            frames(cx, win, 150);
        }
        if step % every == 0 {
            let stats = cx.update(|cx| {
                let a = v.read(cx);
                (
                    a.messages.len(),
                    a.messages.values().map(|e| e.msgs.len()).sum::<usize>(),
                    a.users.len(),
                    a.members.values().map(Vec::len).sum::<usize>(),
                    a.presences.len(),
                    a.people.profiles.len(),
                    a.selected_channel.map_or(0, |c| c.0),
                )
            });
            let (rss, hp) = (rss_kib(), heap() / 1024);
            let line = format!(
                "{step},{:.1},{rss},{hp},{},{},{},{},{},{},{}",
                t0.elapsed().as_secs_f32(),
                stats.0,
                stats.1,
                stats.2,
                stats.3,
                stats.4,
                stats.5,
                stats.6
            );
            println!("soak {line}");
            let _ = writeln!(csv, "{line}");
        }
    }
}
