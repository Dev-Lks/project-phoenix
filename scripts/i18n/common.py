import pathlib
import re

ROOT = pathlib.Path(__file__).resolve().parents[2]
LOCALES = ROOT / "crates" / "phoenix-app" / "locales"


def load(name):
    out = {}
    for line in (LOCALES / name).read_text(encoding="utf-8").splitlines():
        line = line.strip()
        if not line or line.startswith("#") or ":" not in line:
            continue
        key, value = line.split(":", 1)
        value = value.strip()
        review = value.endswith("# review")
        if review:
            value = value[: value.rfind("# review")].strip()
        out[key.strip()] = (value.strip('"'), review)
    return out


def holes(text):
    return sorted(re.findall(r"\{([^}]*)\}", text))
