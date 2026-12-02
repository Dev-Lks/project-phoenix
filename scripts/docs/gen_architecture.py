#!/usr/bin/env python3
import json
import os
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "docs" / "ARCHITECTURE.md"
TEMPLATE = ROOT / "scripts" / "docs" / "architecture.tmpl.md"
CONTENT_SECTIONS = ("contents", "what it holds")
HOST_SECTION = re.compile(r"^host( traits)?$", re.I)


def metadata():
    raw = subprocess.run(
        ["cargo", "metadata", "--no-deps", "--format-version", "1", "--offline"],
        cwd=ROOT, check=True, capture_output=True, text=True,
    ).stdout
    data = json.loads(raw)
    members = set(data["workspace_members"])
    crates = {}
    for pkg in data["packages"]:
        if pkg["id"] not in members:
            continue
        crates[pkg["name"]] = {"dir": Path(pkg["manifest_path"]).parent, "deps": [], "dev": []}
    for pkg in data["packages"]:
        if pkg["name"] not in crates:
            continue
        normal, dev = set(), set()
        for dep in pkg["dependencies"]:
            if dep["name"] not in crates or dep["name"] == pkg["name"]:
                continue
            (dev if dep.get("kind") == "dev" else normal).add(dep["name"])
        crates[pkg["name"]]["deps"] = sorted(normal)
        crates[pkg["name"]]["dev"] = sorted(dev - normal)
    return crates


def layers(crates):
    memo = {}

    def depth(name, edges):
        if name in memo:
            return memo[name]
        memo[name] = 0
        deps = edges(name)
        memo[name] = 1 + max((depth(d, edges) for d in deps), default=-1)
        return memo[name]

    for name in crates:
        depth(name, lambda n: crates[n]["deps"])
    out = dict(memo)
    for name, c in crates.items():
        if not c["deps"] and c["dev"]:
            out[name] = 1 + max(out[d] for d in c["dev"])
    return out


def rust_lines(directory):
    src = directory / "src"
    base = src if src.is_dir() else directory
    total = 0
    for path in base.rglob("*.rs"):
        if "target" in path.relative_to(directory).parts:
            continue
        with open(path, "rb") as f:
            total += sum(1 for _ in f)
    return total


def relink(text, crate_dir):
    def fix(m):
        target = m.group(2)
        if re.match(r"^[a-z]+:|^#|^/", target):
            return m.group(0)
        path, _, frag = target.partition("#")
        resolved = os.path.relpath((crate_dir / path).resolve(), OUT.parent)
        return f"{m.group(1)}({resolved}{'#' + frag if frag else ''})"

    return re.sub(r"(\]\s?)\(([^)\s]+)\)", fix, text)


def readme_parts(directory):
    path = directory / "README.md"
    if not path.is_file():
        return "", []
    lines = path.read_text().split("\n")
    intro, sections, current = [], [], None
    started = False
    for line in lines:
        m = re.match(r"^(#{1,2})\s+(.*)$", line)
        if m and len(m.group(1)) == 1:
            continue
        if m:
            current = [m.group(2).strip(), []]
            sections.append(current)
            continue
        if current is None:
            if line.strip():
                started = True
                intro.append(line)
            elif started and intro:
                current = ["", []]
                sections.append(current)
            continue
        current[1].append(line)
    picked = []
    for title, body in sections:
        if title.lower() in CONTENT_SECTIONS or HOST_SECTION.match(title):
            text = "\n".join(body).strip("\n")
            text = re.sub(r"^(#{3,})", r"#\1", text, flags=re.M)
            if text:
                picked.append((title, relink(text, directory)))
    return relink("\n".join(intro).strip(), directory), picked


def link(name):
    return f"[`{name}`](../crates/{name})"


def graph_section(crates, layer):
    by_layer = {}
    for name, lv in layer.items():
        by_layer.setdefault(lv, []).append(name)
    rows = ["## Crate graph", "",
            "Computed from `cargo metadata --no-deps` (normal dependencies only). "
            "A crate sits one layer above its highest dependency, so it only depends on lower layers.", "",
            "| Layer | Crates |", "|---|---|"]
    for lv in sorted(by_layer):
        names = sorted(by_layer[lv])
        cells = []
        for n in names:
            cell = link(n)
            if not crates[n]["deps"] and crates[n]["dev"]:
                cell += " (examples only, through dev-dependencies)"
            cells.append(cell)
        rows.append(f"| {lv} | {', '.join(cells)} |")
    hubs = []
    for name, c in crates.items():
        above = {n for n in crates if name in crates[n]["deps"] or name in crates[n]["dev"]}
        if len(crates) > 3 and set(c["deps"]) == set(crates) - {name} - above:
            hubs.append(name)
    rows += ["", "```mermaid", "graph BT"]
    for name in sorted(crates):
        if name in hubs:
            continue
        for d in crates[name]["deps"]:
            rows.append(f"  {name.replace('-', '_')} --> {d.replace('-', '_')}")
    for h in sorted(hubs):
        rows.append(f"  {h.replace('-', '_')} --> everything[\"every other crate\"]")
    rows.append("```")
    if hubs:
        rows += ["", ", ".join(f"`{h}`" for h in sorted(hubs))
                 + " depends on every other crate below it, so its edges are left out of the diagram."]
    return "\n".join(rows)


def crates_section(crates, layer):
    users = {n: [] for n in crates}
    dev_users = {n: [] for n in crates}
    for name, c in crates.items():
        for d in c["deps"]:
            users[d].append(name)
        for d in c["dev"]:
            dev_users[d].append(name)
    out = ["## Crates", "",
           "Line counts are lines of Rust under each crate's `src/` (or the whole crate when it has no `src/`), "
           "measured when this file was generated."]
    for name in sorted(crates, key=lambda n: (layer[n], n)):
        c = crates[name]
        intro, parts = readme_parts(c["dir"])
        out += ["", f"### `{name}`", ""]
        if intro:
            out += [intro, ""]
        out.append(f"About {rust_lines(c['dir']):,} lines.")
        for title, text in parts:
            label = "Contents" if title.lower() in CONTENT_SECTIONS else "Host traits"
            out += ["", f"**{label}**", "", text]
        deps = ", ".join(f"`{d}`" for d in c["deps"]) or "no Phoenix crate"
        line = f"Depends on: {deps}."
        if c["dev"]:
            line += " Dev-dependencies: " + ", ".join(f"`{d}`" for d in c["dev"]) + "."
        used = ", ".join(f"`{u}`" for u in sorted(users[name])) or "nothing"
        line += f" Used by: {used}."
        if dev_users[name]:
            line += " Dev-dependency of: " + ", ".join(f"`{u}`" for u in sorted(dev_users[name])) + "."
        if (c["dir"] / "README.md").is_file():
            line += f" [README](../crates/{name}/README.md)"
        out += ["", line]
    return "\n".join(out)


def render():
    crates = metadata()
    layer = layers(crates)
    text = TEMPLATE.read_text()
    text = text.replace("@GRAPH@", graph_section(crates, layer))
    text = text.replace("@CRATES@", crates_section(crates, layer))
    return text.rstrip("\n") + "\n"


def main():
    text = render()
    if "--check" in sys.argv[1:]:
        current = OUT.read_text() if OUT.is_file() else ""
        if current != text:
            print("docs/ARCHITECTURE.md is out of date: run python3 scripts/docs/gen_architecture.py")
            return 1
        print("docs/ARCHITECTURE.md is up to date")
        return 0
    OUT.write_text(text)
    return 0


if __name__ == "__main__":
    sys.exit(main())
