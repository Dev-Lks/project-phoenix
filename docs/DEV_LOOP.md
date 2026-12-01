# Dev loop: edit, compile, run (measured 1 December 2026)

Goal: a one-line UI edit in `phoenix-app` rebuilt in under 10 s, without saturating the 8-core PC.

Method: `cargo build -p phoenix-app --bin discord-phoenix`, 6 jobs, one build at a time. A warm build first, then two edits (one `pub const` appended to `crates/phoenix-app/src/ui/favorites.rs`, a 214k-line crate). Times are cargo's `Finished` line.

## 1. The target dir must be on ext4, never on `/mnt/windata` (NTFS)

| Target dir | Config | Edit 1 | Edit 2 |
|---|---|---|---|
| `/mnt/windata` (NTFS), phoenix-nice idle I/O | stable + mold | 6 min 51 s | 16 min 21 s |
| `/mnt/windata` (NTFS), phoenix-nice idle I/O | stable + mold, debug=0 | 6 min 59 s | 14 min 47 s |
| `~/.cache` (ext4), `nice -n 10` | stable + mold | 31.6 s | 25.8 s |

On NTFS the rustc process sat at under 1 % CPU for 28 min: `/proc/pressure/io` showed 70 to 88 % "full" stall (ntfs3 metadata writes, plus a backup rsync on the same disk), and the idle I/O class of phoenix-nice gets no disk time at all under that load. Memory was not the limit (`memory.events` high = 0). The integrator and every agent target dir should stay on ext4; do not move them to `/mnt/windata` to save `/home` space.

## 2. Compiler levers (ext4, same edit)

| Config | Cold build | Edit 1 | Edit 2 | Target size |
|---|---|---|---|---|
| A: stable 1.97 + mold, `dev` | 17 min 15 s | 31.6 s | 25.8 s | 5.5 GB |
| C: nightly + `-Zshare-generics=y -Zthreads=8`, LLVM | 13 min 14 s | 1 min 20 s | 43.7 s | 3.6 GB |
| E: C + Cranelift for workspace crates, LLVM for deps, debug=0 (= `dev-fast`) | (deps reused) | 23.1 s | 18.8 s | 6.6 GB |

- Cranelift saves about 30 % on the edit loop (A to E). It is the only lever that clearly helped.
- `-Zthreads=8` on top of 6 cargo jobs oversubscribes the CPU: C was slower than stable on edits. Use it only when a single crate is rebuilding.
- debug=0 alone made no measurable difference (NTFS row 2; on ext4 it is folded into E).
- mold: the integrator sets `CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER=phoenix-cc-mold`, which covers bins, examples and tests. `scripts/dev-run.sh` passes `-B<mold>/libexec/mold` when mold is on PATH (`-fuse-ld=mold` fails with this gcc).

## 3. `dev-fast` profile and `scripts/dev-run.sh`

`scripts/dev-run.sh` builds only the binary (or `--example NAME`) with `--profile dev-fast`. With the nightly `rustc-codegen-cranelift-preview` component installed it uses config E (target `target/nightly`), otherwise stable. `--hot` enables the `hot-reload` feature (theme and sizes, see `HOT_RELOAD.md`), `--build` only builds, `PHX_STABLE=1` forces stable.

```
rustup toolchain install nightly --profile minimal -c rustc-codegen-cranelift-preview
scripts/dev-run.sh --hot
```

## 4. Not done

- Dynamic linking of deps (a `phoenix-deps` dylib, like bevy's `dynamic_linking`): not committed. With `members = ["crates/*"]` the integrator would build and link that dylib on every all-crates batch, and the link is not where the time goes (see 5).

## 5. Per-crate target

Measured rate: about 1 s of rebuild per 10k lines in the edited crate (Cranelift), plus the final link. So an edit in a feature crate of 80k lines or less should rebuild in under 10 s, as long as that crate is not depended on by many others (its dependents are re-checked too; `phoenix-app` is always relinked).

Crate sizes on 1 December 2026, evening (`.rs` lines under `src/`):

| Crate | Lines | Edit under 10 s expected |
|---|---|---|
| phoenix-app | 71,104 | yes on the estimate, not measured yet |
| phoenix-theme | 28,534 | yes, but everything depends on it |
| phoenix-modals-ui | 22,296 | yes |
| phoenix-chat-ui | 19,820 | yes |
| phoenix-api | 18,665 | yes |
| phoenix-voice | 14,020 | yes |
| phoenix-server-pages-ui | 12,694 | yes |
| phoenix-discord | 10,694 | yes |
| phoenix-text | 9,486 | yes |
| phoenix-voice-ui | 8,288 | yes |
| other 24 crates | under 8,127 each | yes |

Measured edits in phoenix-chat-ui and phoenix-settings-ui: pending (evening run).

## 6. Remaining limit: size of phoenix-app

The edit loop is dominated by re-type-checking and codegen of `phoenix-app` itself (214k lines when measured, 71k now), not by linking: about 1.2 s per 10k lines with stable (26 to 32 s) and 0.9 to 1.1 s per 10k lines with Cranelift (19 to 23 s). Getting under 10 s means the edited code must live in a crate of roughly 80k lines or less, which is what the split described in `REFACTOR_PLAN.md` is doing; for theme and size tweaks, `--hot` avoids the rebuild entirely.
