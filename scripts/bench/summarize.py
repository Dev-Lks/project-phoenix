import json, re, statistics, sys

rows = {}
def add(k, v):
    rows.setdefault(k, []).append(float(v))

for line in open(sys.argv[1]):
    tag, _, rest = line.strip().partition(" ")
    if tag in ("official_idle", "phoenix_live_idle", "phoenix_headless", "load"):
        for k, v in re.findall(r"(\w+)=(-?[\d.]+)(?=\s|$)", rest):
            add(f"{tag}.{k}", v)
    elif tag == "official_scroll":
        try:
            d = json.loads(rest)
        except ValueError:
            continue
        if d.get("user_moved") or "error" in d:
            continue
        for k, v in d.items():
            if isinstance(v, (int, float)) and not isinstance(v, bool):
                add(f"{tag}.{k}", v)

print("| metric | median | min | max | n |")
print("|---|---|---|---|---|")
for k, v in sorted(rows.items()):
    print(f"| {k} | {statistics.median(v):g} | {min(v):g} | {max(v):g} | {len(v)} |")
