#!/usr/bin/env python3
import argparse
import datetime
import fnmatch
import json
import os
import re
import shutil
import signal
import socket
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DUMPS = Path("/mnt/windata/project-phoenix/dumps")
OUT = Path("/mnt/windata/project-phoenix/compare")
MAP = Path(__file__).with_name("dump_map.json")
BIN = Path(os.environ.get("PHX_BIN", Path.home() / "discord-phoenix/int-bin")) / "automation_host"
TOL = 1.0
INTERACTIVE = {"link", "button", "tab", "menuitem", "menuitemradio", "menuitemcheckbox", "switch", "checkbox", "radio", "option", "treeitem", "listitem", "dialog", "textbox", "combobox", "searchbox", "slider"}


class Instance:
    def __init__(self, w, h, name):
        self.name = name
        base = Path(os.environ["XDG_RUNTIME_DIR"]) / "discord-phoenix-automation"
        self.run = base / "private" / name
        self.sock = base / f"{name}.sock"
        if self.run.exists():
            shutil.rmtree(self.run)
        (self.run / "config").mkdir(parents=True, mode=0o700)
        d = 300 + os.getpid() % 500
        while Path(f"/tmp/.X{d}-lock").exists():
            d += 1
        self.display = f":{d}"
        self.xvfb = subprocess.Popen(["Xvfb", self.display, "-screen", "0", "1920x1200x24", "-nolisten", "tcp"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        while subprocess.run(["xdpyinfo", "-display", self.display], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL).returncode != 0:
            if self.xvfb.poll() is not None:
                raise RuntimeError(f"Xvfb {self.display} did not start")
            time.sleep(0.2)
        env = {k: v for k, v in os.environ.items() if k not in ("WAYLAND_DISPLAY", "DISPLAY", "PHX_QA_REAL")}
        env.update(DISPLAY=self.display, PHOENIX_MOCK="1", PHOENIX_MULTI_INSTANCE="1", PHX_AGENT="1", PHX_AUTOMATION="1", PHX_DEV="1",
                   PHOENIX_CONFIG_DIR=str(self.run / "config"), PHX_AUTOMATION_NAME=name, PHX_W=str(w), PHX_H=str(h),
                   PHOENIX_LOCALE=os.environ.get("PHOENIX_LOCALE", "fr"))
        self.log = open(self.run / "host.log", "w")
        self.host = subprocess.Popen(["phoenix-nice", str(BIN)], env=env, stdout=self.log, stderr=subprocess.STDOUT, stdin=subprocess.DEVNULL, start_new_session=True)
        deadline = time.time() + 120
        while not (self.sock.exists() and self.sock.with_suffix(".token").exists()):
            if time.time() > deadline or self.host.poll() is not None:
                self.stop()
                raise RuntimeError(f"automation host did not start, see {self.run / 'host.log'}")
            time.sleep(0.2)
        self.token = self.sock.with_suffix(".token").read_text().strip()
        self.conn = socket.socket(socket.AF_UNIX)
        self.conn.connect(str(self.sock))
        self.io = self.conn.makefile("rw")
        self.seq = 0
        time.sleep(2)

    def call(self, tool, **args):
        self.seq += 1
        self.io.write(json.dumps({"id": self.seq, "token": self.token, "tool": tool, "session": f"parity-{self.name}", "args": args}) + "\n")
        self.io.flush()
        r = json.loads(self.io.readline())
        if not r.get("ok"):
            raise RuntimeError(f"{tool} {args}: {r.get('error')}")
        return r["result"]

    def stop(self):
        for p in (getattr(self, "host", None), self.xvfb):
            if p and p.poll() is None:
                try:
                    os.killpg(p.pid, signal.SIGTERM) if p is getattr(self, "host", None) else p.terminate()
                except ProcessLookupError:
                    pass
        shutil.rmtree(self.run, ignore_errors=True)
        for f in (self.sock, self.sock.with_suffix(".token")):
            f.unlink(missing_ok=True)


def norm(s):
    return re.sub(r"\s+", " ", (s or "").replace(" ", " ")).strip().lower()


class Dump:
    def __init__(self, path):
        d = json.loads(path.read_text())
        self.path = path
        self.viewport = tuple(d["viewport"])
        self.nodes = d["nodes"]

    def ancestors(self, n):
        while n is not None:
            yield n
            n = self.nodes[n["p"]] if n["p"] >= 0 else None

    def find(self, sel):
        out = []
        for n in self.nodes:
            if n["box"][2] <= 0 or n["box"][3] <= 0:
                continue
            if "text" in sel and norm(n["text"]) != norm(sel["text"]):
                continue
            if "aria" in sel and norm(n.get("aria")) != norm(sel["aria"]):
                continue
            if "cls" in sel and not any(c.startswith(sel["cls"]) for c in n["cls"].split()):
                continue
            if "tag" in sel and n["tag"] != sel["tag"]:
                continue
            if "role" in sel and n["role"] != sel["role"]:
                continue
            if "within" in sel and not (sel["within"][0] <= n["box"][1] < sel["within"][1]):
                continue
            hit = n
            if "climb" in sel:
                hit = next((a for a in self.ancestors(n) if a["role"] == sel["climb"] or any(c.startswith(sel["climb"]) for c in a["cls"].split())), None)
            if hit is not None and hit not in out:
                out.append(hit)
        return out


def phoenix_find(tree, sel):
    if isinstance(sel, str):
        sel = {"id": sel}
    for e in tree:
        if "id" in sel and e["id"] != sel["id"]:
            continue
        if "glob" in sel and not fnmatch.fnmatchcase(e["id"], sel["glob"]):
            continue
        if "text" in sel and norm(e.get("text")) != norm(sel["text"]):
            continue
        return e
    return None


def rel(box, anchor):
    return [box[0] - anchor[0], box[1] - anchor[1], box[2], box[3]]


def style_of(n):
    s = n.get("style", {})
    return {"background": s.get("background-color"), "color": s.get("color"), "font_size": s.get("font-size")}


def unscroll(dump, u):
    if not u:
        return 0
    c, k = dump.find({"cls": u["container"]}), dump.find({"cls": u["content"]})
    return (c[0]["box"][1] + u.get("offset", 0)) - k[0]["box"][1] if c and k else 0


def compare(spec, dump, tree, labels):
    pa = phoenix_find(tree, spec.get("anchor", {}).get("phoenix", "window"))
    da_sel = spec.get("anchor", {}).get("dump")
    da = dump.find(da_sel)[0]["box"] if da_sel else [0, 0, *dump.viewport]
    panchor = pa["bounds"] if pa else [0, 0, 0, 0]
    pairs = list(spec.get("pairs", []))
    seen = {p["phoenix"] if isinstance(p["phoenix"], str) else json.dumps(p["phoenix"]) for p in pairs}
    for e in tree:
        key = e["id"]
        if key in seen:
            continue
        for prefix, rule in labels.items():
            if key.startswith(prefix) and key[len(prefix):] in rule["names"]:
                pairs.append({"phoenix": key, "dump": {**rule.get("dump", {}), "text": rule["names"][key[len(prefix):]]}, "auto": "label"})
                break
        else:
            if e.get("text") and e["role"] not in ("message", "list", "window"):
                pairs.append({"phoenix": key, "dump": {"text": e["text"]}, "auto": "text"})
    rows = []
    for p in pairs:
        pe = phoenix_find(tree, p["phoenix"])
        name = p.get("name") or (p["phoenix"] if isinstance(p["phoenix"], str) else json.dumps(p["phoenix"]))
        if pe is None:
            rows.append({"element": name, "status": "missing in Phoenix"})
            continue
        cands = dump.find(p["dump"])
        if not cands:
            if not p.get("auto"):
                rows.append({"element": name, "status": "missing in dump"})
            continue
        pb = rel(pe["bounds"], panchor)
        shift = unscroll(dump, p["dump"].get("unscroll"))
        boxes = [(n, rel([n["box"][0], n["box"][1] + shift, *n["box"][2:]], da)) for n in cands]
        best, db = min(boxes, key=lambda nb: sum(abs(a - b) for a, b in zip(nb[1], pb)))
        delta = [round(a - b, 1) for a, b in zip(pb, db)]
        worst = max(abs(v) for v in delta)
        rows.append({
            "element": name, "match": p.get("auto", "map"), "dump_node": best["i"], "dump_cls": best["cls"][:60],
            "phoenix": [round(v, 1) for v in pb], "dump": db, "delta": delta, "worst": worst,
            "status": "OK" if worst <= TOL else "⚠",
            "dump_style": style_of(best), "phoenix_style": None,
        })
    return rows


def run_steps(inst, steps):
    for s in steps:
        s = dict(s)
        tool = s.pop("tool")
        wait = s.pop("wait", 0.35)
        reveal = s.pop("reveal", None)
        if "id" in s:
            wait_for(inst, s["id"], reveal=reveal)
        if tool != "sleep":
            inst.call(tool, **s)
        time.sleep(wait)


def wait_for(inst, eid, timeout=20, reveal=None):
    end, k = time.time() + timeout, 0
    while time.time() < end:
        tree = {e["id"]: e["bounds"] for e in inst.call("ui_tree")["elements"]}
        box, inside = tree.get(eid), tree.get((reveal or {}).get("inside"))
        if box and (not inside or (box[1] >= inside[1] and box[1] + box[3] <= inside[1] + inside[3])):
            return
        if reveal:
            r = {k: v for k, v in reveal.items() if k != "inside"}
            r["delta_y"] = 250 if (k // 6) % 2 else -250
            inst.call("scroll", **r)
            k += 1
        time.sleep(0.4)
    raise RuntimeError(f"{eid} never showed up")


def reset(inst):
    for _ in range(3):
        try:
            inst.call("key", keys=["escape"])
        except RuntimeError:
            pass
        time.sleep(0.15)
    inst.call("navigate", route="home")
    time.sleep(0.3)


def report_md(name, spec, rows, when):
    ok = sum(r["status"] == "OK" for r in rows)
    lines = [f"# {name}", "", f"Measured {when} against reference dump `{name}` ({spec.get('view', '')}).", "",
             f"{ok}/{len(rows)} elements within {TOL:g} px. Phoenix does not expose colours or font sizes through ui_tree yet, so only geometry decides the verdict; the dump's computed style is listed for reference.", "",
             "| element | match | Phoenix x y w h | dump x y w h | delta | verdict | dump bg / color / font |", "|---|---|---|---|---|---|---|"]
    for r in rows:
        if "delta" not in r:
            lines.append(f"| `{r['element']}` | | | | | {r['status']} | |")
            continue
        st = r["dump_style"]
        lines.append(f"| `{r['element']}` | {r['match']} | {' '.join(map(str, r['phoenix']))} | {' '.join(map(str, r['dump']))} | {' '.join(map(str, r['delta']))} | {r['status']} | {st['background']} / {st['color']} / {st['font_size']} |")
    return "\n".join(lines) + "\n"


def apply_rows(spec, name, rows, when):
    by = {r["element"]: r for r in rows}
    changed = []
    for row in spec.get("rows", []):
        res = [by.get(e) for e in row["elements"]]
        if not res or any(r is None or r.get("status") != "OK" for r in res):
            continue
        doc = ROOT / row["doc"]
        text = doc.read_text().split("\n")
        for i, line in enumerate(text):
            if row["contains"] not in line or "✅ measured" in line:
                continue
            cells = line.split("|")
            last = max(k for k, c in enumerate(cells) if c.strip())
            cell = cells[last].strip()
            if not cell.startswith("✅"):
                continue
            proof = f"✅ measured {when}: measured against reference dump {name} ({len(res)} elements within {TOL:g} px)"
            rest = cell[1:].strip(" ,;")
            cells[last] = f" {proof}{'; ' + rest if rest else ''} "
            text[i] = "|".join(cells)
            changed.append(f"{row['doc']}:{i + 1}")
            doc.write_text("\n".join(text))
            break
    return changed


def main():
    ap = argparse.ArgumentParser(description="Compare Phoenix demo renders with the reference DOM dumps")
    ap.add_argument("dumps", nargs="*", help="dump names or globs (default: every mapped dump)")
    ap.add_argument("--apply", action="store_true", help="mark mapped docs/parity rows whose elements are all within tolerance")
    ap.add_argument("--out", type=Path, default=None)
    a = ap.parse_args()
    cfg = json.loads(MAP.read_text())
    names = [n for n in cfg["dumps"] if not a.dumps or any(fnmatch.fnmatch(n, g) or fnmatch.fnmatch(n, g + ".json") for g in a.dumps)]
    when = datetime.date.today().isoformat()
    out = a.out or OUT / f"parity-{datetime.datetime.now():%Y%m%d-%H%M%S}"
    out.mkdir(parents=True, exist_ok=True)
    groups = {}
    for n in names:
        p = DUMPS / n
        if not p.exists():
            print(f"skip {n}: no such dump", file=sys.stderr)
            continue
        d = Dump(p)
        groups.setdefault(d.viewport, []).append((n, d))
    summary, changed, t0 = [], [], time.time()
    for (w, h), items in groups.items():
        inst = Instance(w, h, f"parity-{os.getpid()}-{w}x{h}")
        try:
            for n, d in items:
                spec = cfg["dumps"][n]
                try:
                    reset(inst)
                    run_steps(inst, spec["steps"])
                    time.sleep(spec.get("settle", 0.8))
                    tree = inst.call("ui_tree")["elements"]
                    rows = compare(spec, d, tree, cfg.get("labels", {}))
                except RuntimeError as e:
                    summary.append({"dump": n, "error": str(e)})
                    print(f"{n}: {e}", file=sys.stderr)
                    continue
                stem = n.removesuffix(".json")
                (out / f"{stem}.json").write_text(json.dumps({"dump": n, "viewport": [w, h], "measured": when, "elements": rows, "phoenix_tree": tree}, indent=1, ensure_ascii=False))
                (out / f"{stem}.md").write_text(report_md(n, spec, rows, when))
                ok = sum(r["status"] == "OK" for r in rows)
                summary.append({"dump": n, "matched": sum("delta" in r for r in rows), "ok": ok, "total": len(rows)})
                print(f"{n}: {ok}/{len(rows)} OK")
                if a.apply:
                    changed += apply_rows(spec, n, rows, when)
        finally:
            inst.stop()
    secs = time.time() - t0
    done = sum("error" not in s for s in summary)
    (out / "summary.json").write_text(json.dumps({"measured": when, "seconds": round(secs, 1), "dumps_per_minute": round(done / secs * 60, 1) if secs else 0, "dumps": summary, "applied": changed}, indent=1, ensure_ascii=False))
    print(f"{done} dumps in {secs:.0f} s ({done / secs * 60:.1f}/min), reports in {out}")
    if changed:
        print("updated rows:", *changed, sep="\n  ")


if __name__ == "__main__":
    main()
