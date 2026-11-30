#!/usr/bin/env python3
import argparse
import base64
import fcntl
import io
import json
import os
import socket
import subprocess
import sys
import time
from collections import Counter
from pathlib import Path

from PIL import Image, ImageChops, ImageDraw

HOME = Path.home()
CDP = HOME / "discord-phoenix-ref" / "cdp.mjs"
BIN = Path(os.environ.get("PHX_BIN", HOME / "discord-phoenix" / "int-bin"))
OUT_ROOT = Path("/mnt/windata/project-phoenix/compare/mcp-cdp")
SOCK_DIR = Path(os.environ.get("XDG_RUNTIME_DIR", "/run/user/%d" % os.getuid())) / "discord-phoenix-automation"
CDP_LOCK = "/tmp/discord-cdp-driver.lock"
RENDER_LOCK = "/tmp/phoenix-render.lock"

VIEWS = {
    "dm": {"discord": None, "phoenix": "home"},
    "channel": {"discord": None, "phoenix": "/channels/100/1006"},
}

MEASURE_JS = r"""(() => {
const P = ['background-color','color','font-family','font-size','font-weight','line-height'];
const vis = b => b.width > 0 && b.height > 0 && b.bottom > 0 && b.top < innerHeight && b.right > 0 && b.left < innerWidth;
const box = e => { const b = e.getBoundingClientRect(); return vis(b) ? [b.x, b.y, b.width, b.height] : null; };
const one = s => { for (const q of s) { const e = document.querySelector(q); if (e && box(e)) return e; } return null; };
const style = e => { const s = getComputedStyle(e); return Object.fromEntries(P.map(p => [p, s.getPropertyValue(p)])); };
const font = e => { const t = e.querySelector('[class*=name_], [class*=messageContent_], [class*=username_], span, div') || e; return style(t); };
const lists = {
  guilds: [['nav[class*=guilds_] [class*=scroller_]', 'nav[class*=guilds_]'], 'nav[class*=guilds_] [class*=listItem_]'],
  sidebar: [['#channels', 'nav[class*=privateChannels_] [class*=scroller_]'], '#channels ul > li, nav[class*=privateChannels_] ul > li'],
  chat: [['[class*=messagesWrapper_]'], 'li[id^=chat-messages-]'],
  members: [['[class*=membersWrap_]'], '[class*=membersWrap_] div[class^=member_], [class*=membersWrap_] h3'],
};
const out = { vw: innerWidth, vh: innerHeight, dpr: devicePixelRatio, path: location.pathname,
  theme: [...document.documentElement.classList].filter(c => c.startsWith('theme-') || c.startsWith('density-') || c.startsWith('font-size-')).join(' '),
  active: document.activeElement ? document.activeElement.tagName + (document.activeElement.getAttribute('aria-label') ? ':' + document.activeElement.getAttribute('aria-label').slice(0, 40) : '') : null,
  sidebarW: (document.querySelector('[class*=sidebarList_]')?.getBoundingClientRect().width) || null,
  notice: !!document.querySelector('[class*=chat_] [class*=notice_], [class*=messagesWrapper_] ~ [class*=notice_]'),
  els: [{ id: 'window', role: 'window', bounds: [0, 0, innerWidth, innerHeight], style: style(document.body) }] };
for (const [name, [roots, rows]] of Object.entries(lists)) {
  const root = one(roots);
  if (!root) continue;
  out.els.push({ id: name, role: 'list', bounds: box(root), style: style(root) });
  const rb = root.getBoundingClientRect();
  const seen = new Set();
  const items = [...document.querySelectorAll(rows)].filter(e => { const b = box(e); if (!b || seen.has(e)) return false; seen.add(e); return b[1] + b[3] > rb.top && b[1] < rb.bottom; });
  items.sort((a, b) => a.getBoundingClientRect().y - b.getBoundingClientRect().y);
  items.forEach((e, k) => out.els.push({ id: name + '[' + k + ']', role: 'row', text: (e.innerText || e.getAttribute('aria-label') || '').split('\n')[0].slice(0, 60), bounds: box(e), style: style(e), font: font(e) }));
}
const add = (id, e, font) => { const b = e && box(e); if (b) out.els.push(font ? { id, role: 'tagged', bounds: b, style: style(e), font: style(e) } : { id, role: 'tagged', bounds: b, style: style(e) }); };
const union = es => { const bs = es.map(box).filter(Boolean); if (!bs.length) return null; const x = Math.min(...bs.map(b => b[0])), y = Math.min(...bs.map(b => b[1])); return [x, y, Math.max(...bs.map(b => b[0] + b[2])) - x, Math.max(...bs.map(b => b[1] + b[3])) - y]; };
for (const li of document.querySelectorAll('li[id^=chat-messages-]')) {
  if (!box(li)) continue;
  const mid = li.id.split('-').pop();
  add(li.id, li);
  add('message-avatar-' + mid, li.querySelector('img[class*=avatar_]'));
  add('message-username-' + mid, li.querySelector('[id^=message-username-] [class*=username_], [id^=message-username-]'), true);
  add('message-timestamp-' + mid, li.querySelector('[id^=message-timestamp-]'), true);
  add('message-content-' + mid, li.querySelector('[id^=message-content-]'), true);
  const acc = li.querySelector('[id^=message-accessories-]');
  if (acc) {
    const reactions = acc.querySelector('[class*=reactions_]');
    if (reactions) add('message-reactions-' + mid, reactions);
    const b = union([...acc.children].filter(c => !c.contains(reactions) && !(c.querySelector && c.querySelector('[class*=reactions_]'))));
    if (b) out.els.push({ id: 'message-accessories-' + mid, role: 'tagged', bounds: b });
  }
}
for (const e of document.querySelectorAll('[data-list-item-id]')) {
  const raw = e.getAttribute('data-list-item-id');
  let id = null;
  if (raw.startsWith('guildsnav___')) id = raw;
  else if (raw.startsWith('private-channels-')) id = 'private-channels___' + raw.split('___').pop();
  else if (raw.startsWith('channels___')) id = raw;
  if (id) add(id, e);
}
const header = one(['section[class*=title_]']);
add('channel-header', header);
if (header) [...header.querySelectorAll('[class*=toolbar_] [role=button]')].forEach((e, k) => add('hdr-' + k, e));
add('hdr-search', one(['[class*=toolbar_] [class*=search_]', '[class*=searchBar_]']));
add('composer', one(['form [class*=channelTextArea_]']));
add('user-panel', one(['section[class*=panels_] > div[class*=container_]:last-child', 'section[class*=panels_]']));
const menu = one(['[role=menu]']);
add('menu', menu);
if (menu) [...menu.querySelectorAll('[role=menuitem], [role=menuitemcheckbox], [role=menuitemradio]')].forEach((e, k) => add('menu-item-' + k, e, true));
add('user-popout', one(['[class*=userPopoutOuter_]', '[class*=userPopout_]']));
add('modal-card', one(['[class*=layerContainer_] [role=dialog]', '[role=dialog][class*=root_]']));
const settings = one(['[class*=standardSidebarView_]']);
if (settings) {
  add('settings-sidebar', settings.querySelector('[class*=sidebarRegion_]'));
  add('settings-content', settings.querySelector('[class*=contentRegion_]'));
  [...settings.querySelectorAll('[class*=sidebarRegion_] [role=tab]')].forEach((e, k) => add('settings-nav-' + k, e, true));
}
return out; })()"""

GUARD_JS = r"""((route) => {
const a = [...document.querySelectorAll('a[href]')].find(e => e.getAttribute('href') === route);
const unreadDm = document.querySelectorAll('nav[class*=guilds_] a[href^="/channels/@me/"]').length;
const label = a ? (a.getAttribute('aria-label') || '').toLowerCase() : '';
const row = a ? a.closest('li') : null;
const badge = row ? !!row.querySelector('[class*=numberBadge_], [class*=mentionsBadge_], [class*=unread_]') : false;
return { found: !!a, unread: /unread|non lu|mention/.test(label) || badge, unreadDm, path: location.pathname };
})(%s)"""


def log(*a):
    print(*a, file=sys.stderr, flush=True)


def cdp(*args, timeout=15):
    r = subprocess.run(["node", str(CDP), *args], capture_output=True, text=True, timeout=timeout)
    if r.returncode != 0:
        raise RuntimeError("cdp.mjs %s failed: %s" % (args[0], (r.stderr or r.stdout).strip()))
    return r.stdout


def cdp_eval(js):
    return json.loads(cdp("eval", js, timeout=8))


def cdp_click_link(route):
    cdp("eval", "(()=>{const a=[...document.querySelectorAll('a[href]')].find(e=>e.getAttribute('href')===%s);if(a)a.dataset.phxcmpnav=1;return !!a})()" % json.dumps(route))
    cdp("click", '[data-phxcmpnav="1"]')
    cdp("eval", "(()=>{document.querySelectorAll('[data-phxcmpnav]').forEach(e=>delete e.dataset.phxcmpnav);return true})()")


def discord_route_go(route):
    if route == "/channels/@me":
        g = cdp_eval(GUARD_JS % json.dumps(route))
        if g["unreadDm"]:
            raise RuntimeError("refused: unread DMs in the guild rail, Home could open one and ack it")
        cdp("eval", "(()=>{const e=document.querySelector('[data-list-item-id=guildsnav___home]');if(e)e.dataset.phxcmpnav=1;return !!e})()")
        cdp("click", '[data-phxcmpnav="1"]')
        for _ in range(15):
            time.sleep(0.3)
            if cdp_eval("location.pathname").startswith("/channels/@me") and cdp_eval(GUARD_JS % json.dumps(route))["found"]:
                break
        if cdp_eval("location.pathname") != route:
            g = cdp_eval(GUARD_JS % json.dumps(route))
            if not g["found"]:
                raise RuntimeError("Friends link not found")
            cdp_click_link(route)
    else:
        g = cdp_eval(GUARD_JS % json.dumps(route))
        if not g["found"]:
            raise RuntimeError("refused: no link to %s in the current sidebar" % route)
        if g["unread"]:
            raise RuntimeError("refused: %s has unread messages, opening it would ack them" % route)
        cdp_click_link(route)
    for _ in range(20):
        time.sleep(0.3)
        if cdp_eval("location.pathname") == route:
            break
    time.sleep(1.5)


def capture_discord(route, out):
    lockf = open(CDP_LOCK, "w")
    t0 = time.time()
    while True:
        try:
            fcntl.flock(lockf, fcntl.LOCK_EX | fcntl.LOCK_NB)
            break
        except BlockingIOError:
            if time.time() - t0 > 120:
                raise RuntimeError("CDP driver lock busy for 2 min")
            time.sleep(5)
    try:
        start = cdp_eval("({path: location.pathname, active: document.activeElement && document.activeElement.tagName})")
        moved = False
        try:
            if route and route != start["path"]:
                moved = True
                discord_route_go(route)
            m = cdp_eval(MEASURE_JS)
            cdp("shot", str(out / "discord.png"))
        finally:
            if moved:
                now = cdp_eval("location.pathname")
                if now == route or (now.startswith("/channels/@me") and route == "/channels/@me"):
                    for _ in range(3):
                        cdp("eval", "(()=>{history.back();return true})()")
                        for _ in range(10):
                            time.sleep(0.3)
                            if cdp_eval("location.pathname") != route:
                                break
                        now = cdp_eval("location.pathname")
                        if now == start["path"] or now.startswith("/channels/") is False:
                            break
                        route = now
                else:
                    log("route changed during the pass (%s), not restoring: the user is using Discord" % now)
        end = cdp_eval("location.pathname")
        m["restored"] = end == start["path"]
        m["start_path"] = start["path"]
        if not m["restored"]:
            log("warning: Discord ended on %s, started on %s" % (end, start["path"]))
        return m
    finally:
        fcntl.flock(lockf, fcntl.LOCK_UN)
        lockf.close()


class Phoenix:
    def __init__(self, name, session):
        sock = SOCK_DIR / ("%s.sock" % name)
        self.token = (SOCK_DIR / ("%s.token" % name)).read_text().strip()
        self.s = socket.socket(socket.AF_UNIX)
        self.s.connect(str(sock))
        self.f = self.s.makefile("rwb")
        self.session = session
        self.n = 0

    def call(self, tool, **args):
        self.n += 1
        msg = {"id": self.n, "token": self.token, "session": self.session, "tool": tool, "args": args}
        self.f.write((json.dumps(msg) + "\n").encode())
        self.f.flush()
        r = json.loads(self.f.readline())
        if not r.get("ok"):
            raise RuntimeError("phoenix %s: %s" % (tool, r.get("error")))
        return r["result"]

    def wait_for(self, check, timeout=10):
        t0 = time.time()
        while time.time() - t0 < timeout:
            if check():
                return True
            time.sleep(0.15)
        return False


def capture_phoenix(route, w, h, scale, out, shared, m=None):
    session = "compare-%d" % os.getpid()
    host = None
    lockf = None
    if shared:
        name = "demo"
    else:
        name = session
        lockf = open(RENDER_LOCK, "w")
        fcntl.flock(lockf, fcntl.LOCK_EX)
        env = dict(os.environ, PHX_AUTOMATION="1", PHX_DEV="1", PHX_AUTOMATION_NAME=name, PHX_W=str(w), PHX_H=str(h), PHX_SCALE=str(scale))
        if m and m.get("sidebarW"):
            env["PHX_SIDEBAR_W"] = str(m["sidebarW"])
        cmd = [str(BIN / "automation_host")]
        nice = subprocess.run(["sh", "-c", "command -v phoenix-nice"], capture_output=True, text=True).stdout.strip()
        if nice:
            cmd = [nice, *cmd]
        host = subprocess.Popen(cmd, env=env, stdout=open(out / "host.log", "w"), stderr=subprocess.STDOUT)
    try:
        sock = SOCK_DIR / ("%s.sock" % name)
        t0 = time.time()
        while not sock.exists():
            if host and host.poll() is not None:
                raise RuntimeError("automation_host exited, see %s" % (out / "host.log"))
            if time.time() - t0 > 300:
                raise RuntimeError("automation_host did not start")
            time.sleep(0.5)
        time.sleep(0.5)
        p = Phoenix(name, session)
        try:
            p.call("key", keys="escape")
            p.call("navigate", route=route)
            if route != "home":
                p.wait_for(lambda: any(e["id"].startswith("chat#") for e in p.call("ui_tree")["elements"]), 15)
            if m is not None and not m.get("notice"):
                els = {e["id"]: e["bounds"] for e in p.call("ui_tree")["elements"]}
                chat, side = els.get("chat"), els.get("sidebar")
                if chat and side and chat[1] - side[1] > 30 * w / 1280:
                    p.call("click", x=chat[0] + chat[2] - 10, y=chat[1] - 25)
                    time.sleep(0.5)
            time.sleep(2.5)
            shot = p.call("screenshot")
            data = shot.get("png_base64") if isinstance(shot, dict) else None
            if not data:
                raise RuntimeError("screenshot returned no image")
            (out / "phoenix.png").write_bytes(base64.b64decode(data))
            tree = p.call("ui_tree")
            state = p.call("state")
        finally:
            try:
                p.call("restart" if host else "release")
            except Exception:
                pass
            p.s.close()
        return {"tree": tree, "state": state}
    finally:
        if host:
            try:
                host.wait(10)
            except subprocess.TimeoutExpired:
                host.kill()
                host.wait()
            for ext in ("sock", "token"):
                (SOCK_DIR / ("%s.%s" % (name, ext))).unlink(missing_ok=True)
        if lockf:
            fcntl.flock(lockf, fcntl.LOCK_UN)
            lockf.close()


def capture_real(m, out):
    env = dict(os.environ, PHX_AGENT="1", PHX_ROUTE=m["path"], PHX_W=str(m["vw"]), PHX_H=str(m["vh"]), PHX_SCALE=str(m["dpr"]), PHX_UI_TREE=str(out / "phoenix_tree.json"))
    for k in ("PHX_WRITE", "PHX_SEND", "PHX_VOICE", "PHX_DEV", "PHX_AUTOMATION"):
        env.pop(k, None)
    if m.get("sidebarW"):
        env["PHX_SIDEBAR_W"] = str(m["sidebarW"])
    cmd = [str(BIN / "real_shots"), str(out / "phoenix.png")]
    nice = subprocess.run(["sh", "-c", "command -v phoenix-nice"], capture_output=True, text=True).stdout.strip()
    if nice:
        cmd = [nice, *cmd]
    with open(RENDER_LOCK, "w") as lockf:
        fcntl.flock(lockf, fcntl.LOCK_EX)
        r = subprocess.run(cmd, env=env, stdout=open(out / "host.log", "w"), stderr=subprocess.STDOUT, timeout=600)
    if r.returncode != 0 or not (out / "phoenix_tree.json").exists():
        raise RuntimeError("real_shots failed, see %s" % (out / "host.log"))
    return {"tree": json.loads((out / "phoenix_tree.json").read_text()), "state": {"route": m["path"], "account": "real"}}


def phoenix_zoom(ph, width):
    if isinstance(ph["tree"], dict) and ph["tree"].get("zoom"):
        return float(ph["tree"]["zoom"])
    w = next((e["bounds"][2] for e in ph["tree"]["elements"] if e["id"] == "window"), width)
    return width / w if w else 1.0


MSG_PARTS = {"message-avatar-": "avatar", "message-username-": "username", "message-timestamp-": "timestamp",
             "message-content-": "content", "message-accessories-": "accessories", "message-reactions-": "reactions"}
FAMILIES = [("guildsnav___", "guild", 1), ("private-channels___", "dm", 1), ("channels___", "channel", 1),
            ("menu-item-", "menuitem", 1), ("settings-nav-", "tab", 1), ("hdr-", "hdr", 0)]
FIXED = {"guildsnav___home": "guild.home", "guildsnav___create-join-button": "guild.add", "guildsnav___guild-discover-button": "guild.discover",
         "hdr-search": "search", "hdr-dm-profile": "hdr.profile", "modal-card": "dialog"}


def normalize_tagged(els):
    out, msgs, fams = [], {}, {}
    for e in els:
        i = e["id"]
        if i in FIXED or i.endswith("-popout"):
            out.append(dict(e, id=FIXED.get(i, "popout"), tag=i))
            continue
        if i.startswith("chat-messages-"):
            msgs.setdefault(i.rsplit("-", 1)[1], {})["row"] = e
            continue
        part = next((v for k, v in MSG_PARTS.items() if i.startswith(k)), None)
        if part:
            msgs.setdefault(i.rsplit("-", 1)[1], {})[part] = e
            continue
        fam = next((f for f in FAMILIES if i.startswith(f[0])), None)
        if fam:
            fams.setdefault(fam, []).append(e)
            continue
        out.append(e)
    rows = sorted((m for m in msgs.values() if "row" in m), key=lambda m: -m["row"]["bounds"][1])
    for k, m in enumerate(rows, 1):
        for part, e in m.items():
            out.append(dict(e, id="msg[-%d]" % k if part == "row" else "msg[-%d].%s" % (k, part), role="message" if part == "row" else part, tag=e["id"]))
    for (_, name, axis), items in fams.items():
        items.sort(key=lambda e: e["bounds"][axis])
        for k, e in enumerate(items):
            out.append(dict(e, id="%s[%d]" % (name, k), tag=e["id"]))
    return out


def phoenix_elements(tree):
    els = tree.get("elements", tree) if isinstance(tree, dict) else tree
    out = []
    rows = {}
    tagged = []
    for e in els:
        if "#" not in e["id"] and e["id"] not in ("window", "guilds", "sidebar", "chat", "members", "settings"):
            tagged.append(e)
        elif "#" in e["id"]:
            name, ix = e["id"].split("#", 1)
            rows.setdefault(name, []).append((int(ix), e))
        else:
            out.append({"id": e["id"], "role": e["role"], "text": e.get("text"), "bounds": e["bounds"]})
    for name, items in rows.items():
        items.sort(key=lambda t: t[1]["bounds"][1])
        for k, (ix, e) in enumerate(items):
            out.append({"id": "%s[%d]" % (name, k), "role": e["role"], "text": e.get("text"), "bounds": e["bounds"], "phoenix_id": e["id"]})
    for e in normalize_tagged(tagged):
        out.append({"id": e["id"], "role": e["role"], "text": e.get("text"), "bounds": e["bounds"], "phoenix_id": e.get("tag", e["id"])})
    return out


def realign_chat(d, p):
    dc = [e for e in d if e["id"].startswith("chat[")]
    pc = [e for e in p if e["id"].startswith("chat[")]
    shift = len(pc) - len(dc)
    if shift > 0:
        for e in pc:
            k = int(e["id"][5:-1]) - shift
            e["id"] = "chat[%d]" % k if k >= 0 else "chat[extra%d]" % (k + shift)
    elif shift < 0:
        for e in dc:
            k = int(e["id"][5:-1]) + shift
            e["id"] = "chat[%d]" % k if k >= 0 else "chat[extra%d]" % (k - shift)


def dominant(img, b, scale):
    x, y, w, h = [round(v * scale) for v in b]
    x0, y0 = max(0, x), max(0, y)
    x1, y1 = min(img.width, x + w), min(img.height, y + h)
    if x1 - x0 < 2 or y1 - y0 < 2:
        return None
    crop = img.crop((x0, y0, x1, y1)).convert("RGB")
    crop.thumbnail((64, 64), Image.NEAREST)
    c = Counter((r >> 2 << 2, g >> 2 << 2, bl >> 2 << 2) for r, g, bl in (crop.get_flattened_data() if hasattr(crop, "get_flattened_data") else crop.getdata())).most_common(1)[0][0]
    return "#%02x%02x%02x" % c


def hexdist(a, b):
    if not a or not b:
        return None
    pa = [int(a[i:i + 2], 16) for i in (1, 3, 5)]
    pb = [int(b[i:i + 2], 16) for i in (1, 3, 5)]
    return max(abs(x - y) for x, y in zip(pa, pb))


def draw_boxes(img, els, scale, colour, width=2):
    d = ImageDraw.Draw(img)
    for e in els:
        if e["id"] == "window":
            continue
        x, y, w, h = [v * scale for v in e["bounds"]]
        d.rectangle([x, y, x + w - 1, y + h - 1], outline=colour, width=width if e["role"] == "list" else 1)


def compare(m, ph, out, scale):
    dimg = Image.open(out / "discord.png").convert("RGB")
    pimg = Image.open(out / "phoenix.png").convert("RGB")
    if pimg.size != dimg.size:
        log("size differs: discord %s, phoenix %s; phoenix is resized for the overlay" % (dimg.size, pimg.size))
        pimg = pimg.resize(dimg.size, Image.LANCZOS)
    d_els = [e for e in m["els"] if e.get("role") != "tagged"] + normalize_tagged([e for e in m["els"] if e.get("role") == "tagged"])
    p_els = phoenix_elements(ph["tree"])
    realign_chat(d_els, p_els)
    by_p = {e["id"]: e for e in p_els}
    by_d = {e["id"]: e for e in d_els}
    rows = []
    for e in d_els:
        q = by_p.get(e["id"])
        db = [round(v, 1) for v in e["bounds"]]
        row = {"id": e["id"], "discord_text": e.get("text"), "discord": db}
        row["discord_bg_css"] = e.get("style", {}).get("background-color")
        row["discord_bg_px"] = dominant(dimg, e["bounds"], scale)
        f = e.get("font") or {}
        if f:
            row["discord_font"] = "%s %s/%s %s" % (f.get("font-size"), f.get("font-weight"), f.get("line-height"), f.get("color"))
        if q:
            pb = [round(v, 1) for v in q["bounds"]]
            row.update({"phoenix_text": q.get("text"), "phoenix": pb, "phoenix_id": q.get("phoenix_id", q["id"]),
                        "dx": round(pb[0] - db[0], 1), "dy": round(pb[1] - db[1], 1), "dw": round(pb[2] - db[2], 1), "dh": round(pb[3] - db[3], 1),
                        "phoenix_bg_px": dominant(pimg, q["bounds"], scale)})
            row["bg_delta"] = hexdist(row["discord_bg_px"], row["phoenix_bg_px"])
        rows.append(row)
    only_p = [e["id"] for e in p_els if e["id"] not in by_d]

    sbs = Image.new("RGB", (dimg.width * 2 + 8, dimg.height), (255, 0, 255))
    a, b = dimg.copy(), pimg.copy()
    draw_boxes(a, d_els, scale, (0, 255, 120))
    draw_boxes(b, p_els, scale, (255, 60, 200))
    sbs.paste(a, (0, 0))
    sbs.paste(b, (dimg.width + 8, 0))
    sbs.save(out / "side_by_side.png")

    ov = Image.blend(dimg, pimg, 0.5)
    draw_boxes(ov, d_els, scale, (0, 255, 120))
    draw_boxes(ov, p_els, scale, (255, 60, 200))
    ov.save(out / "overlay.png")

    diff = ImageChops.difference(dimg, pimg).convert("L")
    mask = diff.point(lambda v: 255 if v > 24 else 0)
    heat = Image.composite(Image.new("RGB", dimg.size, (255, 40, 40)), Image.blend(dimg, Image.new("RGB", dimg.size), 0.6), mask)
    draw_boxes(heat, d_els, scale, (0, 255, 120))
    heat.save(out / "diff.png")
    changed = sum(1 for v in (mask.get_flattened_data() if hasattr(mask, "get_flattened_data") else mask.getdata()) if v)

    summary = {"discord_path": m["path"], "discord_start_path": m.get("start_path"), "restored": m.get("restored"), "viewport": [m["vw"], m["vh"]], "dpr": m["dpr"],
               "discord_theme": m.get("theme"), "phoenix_zoom": ph.get("zoom"), "phoenix_state": {k: ph["state"].get(k) for k in ("route", "screen", "account", "version") if isinstance(ph["state"], dict)},
               "changed_pixels_pct": round(100 * changed / (dimg.width * dimg.height), 2), "only_in_phoenix": only_p, "elements": rows}
    (out / "deltas.json").write_text(json.dumps(summary, indent=1, ensure_ascii=False))

    lines = ["# %s vs Phoenix" % m["path"], "",
             "Viewport %dx%d CSS px, dpr %s, Discord %s. Pixels over 24/255 different: %s %%." % (m["vw"], m["vh"], m["dpr"], m.get("theme"), summary["changed_pixels_pct"]), "",
             "| element | Discord x,y,w,h | Phoenix x,y,w,h | dx | dy | dw | dh | bg Discord | bg Phoenix | Δbg | Discord font |",
             "| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |"]
    fmt = lambda b: ",".join("%g" % v for v in b) if b else "—"
    for r in rows:
        lines.append("| %s | %s | %s | %s | %s | %s | %s | %s | %s | %s | %s |" % (
            r["id"], fmt(r["discord"]), fmt(r.get("phoenix")), r.get("dx", "—"), r.get("dy", "—"), r.get("dw", "—"), r.get("dh", "—"),
            r.get("discord_bg_px") or "—", r.get("phoenix_bg_px") or "—", "—" if r.get("bg_delta") is None else r["bg_delta"], r.get("discord_font", "")))
    if only_p:
        lines += ["", "Only in Phoenix: " + ", ".join(only_p)]
    (out / "deltas.md").write_text("\n".join(lines) + "\n")
    return summary


def main():
    ap = argparse.ArgumentParser(description="Compare one view of the official client (CDP, read-only) with Phoenix (automation host, demo data).")
    ap.add_argument("view", choices=["dm", "channel", "current"])
    ap.add_argument("--discord-route", help="route to open in Discord, e.g. /channels/@me (refused when unread); default: stay on the current route")
    ap.add_argument("--phoenix-route", help="route for Phoenix: home, settings, /channels/<guild>/<channel>")
    ap.add_argument("--shared", action="store_true", help="use the shared demo instance (fixed 1280x800 at scale 1) instead of a private host at Discord's size")
    ap.add_argument("--real", action="store_true", help="render Phoenix on the real account with real_shots (read-only, no acks) on the client's route, so rows hold the same content")
    ap.add_argument("--out", type=Path)
    a = ap.parse_args()
    v = VIEWS.get(a.view, {"discord": None, "phoenix": "/channels/100/1006"})
    droute = a.discord_route or v["discord"]
    proute = a.phoenix_route or v["phoenix"]
    out = a.out or OUT_ROOT / ("%s-%s" % (time.strftime("%Y%m%d-%H%M%S"), a.view))
    out.mkdir(parents=True, exist_ok=True)
    m = capture_discord(droute, out)
    log("discord: %s %dx%d dpr %s" % (m["path"], m["vw"], m["vh"], m["dpr"]))
    if a.real:
        ph = capture_real(m, out)
    else:
        ph = capture_phoenix(proute, m["vw"], m["vh"], m["dpr"], out, a.shared, m)
    zoom = phoenix_zoom(ph, m["vw"])
    if not a.shared and not a.real and abs(zoom - 1) > 0.01:
        log("phoenix page zoom %.3g, relaunching at %gx%g scale %.4g" % (zoom, m["vw"] * zoom, m["vh"] * zoom, m["dpr"] / zoom))
        ph = capture_phoenix(proute, round(m["vw"] * zoom), round(m["vh"] * zoom), m["dpr"] / zoom, out, False, m)
        zoom = phoenix_zoom(ph, round(m["vw"] * zoom))
    ph["zoom"] = zoom
    for e in ph["tree"]["elements"]:
        if e["id"] != "window":
            e["bounds"] = [v / zoom for v in e["bounds"]]
    s = compare(m, ph, out, m["dpr"])
    log("phoenix: %s" % s["phoenix_state"])
    print(out)


if __name__ == "__main__":
    main()
