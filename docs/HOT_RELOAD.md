# Hot reload for development (study of 30/11/2026)

## Verdict

`subsecond` (Dioxus 0.7, `dx serve --hotpatch`) does not work with Phoenix without reorganising everything.

- Subsecond only patches the "tip" crate, the one that holds `main.rs`. Changes to other workspace crates are ignored, and the docs say a `main.rs` that imports a `lib.rs` does not patch correctly. Workspace support is planned, but it is missing from 0.7.10 as well as 0.8.0-alpha.
- Here, `crates/phoenix-app/src/main.rs` is 51 lines long. The ~94,000 lines of UI live in the `phoenix_app` lib, which also serves the examples (`real_shots`, etc.) and the tests. A hot patch would therefore touch no UI code.
- It would also need `dx` (dioxus-cli), which adds a big build and ~1 to 2 GB on `/home` (then at 90%). Thread-locals are reset on every patch, which would break the GPUI runtime.
- On the GPUI side it would be possible: there is a single root `impl Render for PhoenixApp` (`app.rs`), so one `subsecond::call` would be enough. The crate layout is what blocks it.

For these reasons no experimental subsecond build was run. The `hot-reload` feature is used instead for the hot-reloaded theme (option 1, below).

## Current numbers (integrator logs, `~/.local/share/phoenix-queue/logs/batch-*.log`)

| Step | Duration |
|---|---|
| Incremental rebuild of `phoenix-app` (dev) | 17 to 45 s, often about 30 s |
| Batch touching several crates | 1 to 4 min |
| Test batch (`test`) | up to 7 min 14 s |

No fast linker is configured (no mold or lld in `.cargo/config.toml`, and neither is installed). Linking a GPUI binary of this size takes a good share of those ~30 s.

## Hot-reloaded theme and sizes (`hot-reload` feature, in place)

Dev builds only: `cargo run -p phoenix-app --features hot-reload`. Without the feature (release, bench, integrator), `theme::hot` reduces to empty inlined functions: no extra dependency, no cost.

Phoenix reads `hot-theme.json` from its config folder (or the path given by `PHX_HOT_THEME`), watches it through inotify (`notify` crate) and redraws every window on each write. The file may not exist: it is picked up as soon as it is created. An invalid file is ignored (warning in the log) and the last values stay active.

```json
{
  "colors": { "--background-base-lower": "#1a1a1e", "text-default": "#efeff1cc" },
  "sizes": { "space.md": 18, "member-list-w": 250, "server-bar-w": 72 }
}
```

- `colors`: any token from `theme/generated.rs` (`NAMES`), with or without `--`, as `#rrggbb` or `#rrggbbaa`. The value wins over the profile theme and the client theme.
- `sizes`: `space.xxs` to `space.xxl` (density scale), `member-list-w`, `server-bar-w`. To tune another value, replace it once with `theme::hot::size("my-key", 8.)`: after that single build, `"my-key"` can be tuned live. Then move the value you found into the code (with its CSS source) and remove the call.
- The integrator also runs `cargo clippy -p phoenix-app --features hot-reload --lib` when a batch touches `theme/hot.rs` or `crates/phoenix-app/Cargo.toml`.

## mold on the integrator machine (in place)

mold 3.0.0 (official binary, SHA-256 checked) lives in `~/.local/opt/mold`. `phoenix-integrate` exports `CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER=~/.local/bin/phoenix-cc-mold` (`cc -B…/libexec/mold`). The repository is not changed: contributors keep their linker, and release and bench builds (other scripts, other target) are unchanged.

## What would work, from most to least worthwhile

1. **(Done, see above.) Theme and dimensions as hot-reloaded data.** Colors, sizes and spacing go into a file (RON or JSON) that the app rereads in dev when it changes (with `notify`, behind a `hot-reload` feature disabled in release), then `cx.refresh_windows()` is called. That gives 0 s of build and a visible change in under 100 ms for every visual tweak, which is most of the 1:1 parity work. Limit: view logic and structure still need a build.
2. **Automatic restart that keeps the session and route.** Save the current route (server, channel, open panel, scroll) on close and restore it at startup with `PHX_RESTORE_ROUTE=1`, plus a `cargo watch` that restarts the app. The cost is the incremental build (~30 s), but you land straight back on the right view. The session already survives through the keyring.
3. **(Done, see above.) mold** (`-C link-arg=-fuse-ld=mold`, dev profile only). It saves part of the link time on every build, for agents and the integrator alike. It has to be installed (`mold` package) and validated by the integrator.
4. **Reloaded UI dylib** (`dlopen` of a `cdylib` crate). Rejected: Rust has no stable ABI, GPUI keeps types and statics shared between the host and the dylib (entities, `TypeId`, allocator), and it risks crashes that are hard to diagnose. The gain over 2 and 3 does not justify that risk.

## For agents

Agents do not build themselves: they go through `phoenix-submit` and a shared `target/`. Hot patching would not change their loop. Options 1 and 3 help everyone. Option 1 also lets an agent fix a parity value without going through the integration queue, as long as the value is then moved into the committed theme file.

## To revisit

Once subsecond can patch workspace crates (follow the DioxusLabs/dioxus releases), wrapping `PhoenixApp::render` in `subsecond::call` behind the `hot-reload` feature will be enough.
