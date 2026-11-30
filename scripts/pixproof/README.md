# Pixel proof for optimisations

An optimisation must leave every pixel unchanged. Render the demo scenes with the binary before and after the change, then compare.

```
scripts/pixproof/run.sh bench-bin/views /mnt/windata/project-phoenix/compare/pixproof3/before
scripts/pixproof/run.sh <new>/views    /mnt/windata/project-phoenix/compare/pixproof3/after
scripts/pixproof/run.sh bench-bin/views /mnt/windata/project-phoenix/compare/pixproof3/control
python3 scripts/pixproof/compare.py .../before .../control   # must be 0: proves the scenes are deterministic
python3 scripts/pixproof/compare.py .../before .../after
```

What makes a run deterministic:

- `PHOENIX_DATA_DIR` points at a fresh empty directory for each scene. Without it the mock login read the user's own `navigation.txt` (last channel, scroll positions, collapsed categories) and picker or settings files, so two runs of the same binary opened different channels (pixproof2: `members` showed #showcase in one run and #general in the next, ~450 000 px). Only the Discord install folders under `~/.config` are linked in, for client icons, fonts and the media cache.
- `PHX_FIXED_NOW` fixes the clock the mock uses for timestamps ("Yesterday at…", member activity times) and `TZ=UTC` fixes their display.
- `PHX_WAIT_IMAGES` pumps 20 frames before the shot so every demo image and avatar is decoded, then the clock is advanced 2 s twice (headless test clock) so animations and GIFs settle on the same frame.
- Fixed window size and scale (1280×800 at 1.5).

Renders are serialised by `/tmp/phoenix-render.lock`; run one set at a time.
