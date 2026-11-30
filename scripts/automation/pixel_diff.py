#!/usr/bin/env python3
import argparse
import sys

from PIL import Image, ImageChops


def main():
    ap = argparse.ArgumentParser(description="Pixel diff of two PNG captures taken with the automation screenshot tool")
    ap.add_argument("before")
    ap.add_argument("after")
    ap.add_argument("--out", help="write a diff image (changed pixels in red over a dimmed after)")
    ap.add_argument("--threshold", type=int, default=8, help="per-channel difference ignored below this value")
    a = ap.parse_args()
    b = Image.open(a.before).convert("RGB")
    f = Image.open(a.after).convert("RGB")
    if b.size != f.size:
        print(f"size differs: {b.size} vs {f.size}")
        return 2
    d = ImageChops.difference(b, f).convert("L").point(lambda v: 255 if v >= a.threshold else 0)
    changed = sum(1 for v in d.getdata() if v)
    total = b.size[0] * b.size[1]
    box = d.getbbox()
    print(f"changed {changed} of {total} pixels ({100 * changed / total:.3f} %), box {box}")
    if a.out:
        base = Image.blend(f, Image.new("RGB", f.size, (0, 0, 0)), 0.6)
        base.paste(Image.new("RGB", f.size, (255, 0, 0)), mask=d)
        base.save(a.out)
    return 0 if changed == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
