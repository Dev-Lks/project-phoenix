import sys, os
from PIL import Image, ImageChops

a_dir, b_dir = sys.argv[1], sys.argv[2]
bad = 0
for f in sorted(x for x in os.listdir(a_dir) if x.endswith(".png")):
    if not os.path.exists(os.path.join(b_dir, f)):
        print("MISSING", f); bad += 1; continue
    a = Image.open(os.path.join(a_dir, f)).convert("RGB")
    b = Image.open(os.path.join(b_dir, f)).convert("RGB")
    if a.size != b.size:
        print("SIZE", f, a.size, b.size); bad += 1; continue
    d = ImageChops.difference(a, b).convert("L").point(lambda v: 255 if v else 0)
    n = d.histogram()[255]
    print(("OK  " if n == 0 else "DIFF"), f, n, "px", d.getbbox() or "")
    bad += n != 0
print("RESULT", bad, "files differ")
sys.exit(1 if bad else 0)
