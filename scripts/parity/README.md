# Bulk geometry check against the reference dumps

    python3 scripts/parity/compare_dumps.py 'vanilla-settings-*'          # reports only
    python3 scripts/parity/compare_dumps.py --apply 'vanilla-settings-01*'  # also marks docs/parity rows

For each dump listed in `dump_map.json`, the tool starts a private demo instance (its own Xvfb, `PHOENIX_MOCK=1`, isolated `PHOENIX_CONFIG_DIR`, French locale, window size = the dump's viewport; one instance per viewport), replays the mapped steps through the automation socket, reads `ui_tree`, pairs Phoenix elements with dump nodes and compares x, y, w, h relative to the anchor (window by default). An element is OK within 1 px.

Pairs come from three sources: explicit `pairs` of a dump, the `labels` table (Phoenix id suffix → dump text, then the first ancestor matching `climb`; `unscroll` cancels the dump's scroll offset of a list), and Phoenix elements whose text equals a dump node's text.

`ui_tree` exposes no colours or font sizes yet, so the verdict is geometry only; the dump's background, text colour and font size are written next to each element for reference.

Reports (`<dump>.json` with the Phoenix tree, `<dump>.md`, `summary.json` with the throughput) go to `/mnt/windata/project-phoenix/compare/parity-<timestamp>/`, never into git.

`--apply` edits the rows listed under `rows` of a dump when every listed element is OK and the row's status cell starts with ✅: it becomes `✅ measured <date>: measured against reference dump <file> (...)`. Run `python3 scripts/progress/treemap.py` afterwards.

`PHX_BIN` selects the directory holding `automation_host` (default `~/discord-phoenix/int-bin`).
