# Declutter architecture and working rules

Pure-Rust native Windows desktop app (`eframe`/`egui` + `declutter-app` + `declutter-core`). Behavior is specified by `SPEC.md` and `docs/CONTRACT.md`, and verified against the golden fixtures in `tests/golden/`.

```
crates/declutter-core/   Rust library. No UI imports. Every rule and safety check lives here.
  src/model.rs           DTOs shared across layers.
  src/ctx.rs             Ctx = platform + cancel flag + progress sink.
  src/platform.rs        Platform trait: clock, home, known folders, drive type, Recycle Bin, file ID,
                         single-instance mutex, dark-mode detection, Windows version.
  src/diag.rs            Local rotating diagnostics log (%LOCALAPPDATA%\Declutter\logs).
  src/context_menu.rs    Per-user Explorer right-click menu ("Tidy with Declutter").
  tests/golden/          Harness that runs the contract fixtures against declutter-core.
crates/declutter-app/    UI-agnostic scan pipeline, memoized validation layer, and --remind runner.
crates/declutter-gui/    Native Windows desktop UI (eframe/egui glow backend, rfd, image thumbs, toasts).
tests/golden/            Contract JSON fixtures (preserved from the behavioral oracle).
website/                 Vite + React landing site & interactive browser simulation.
```

## Hard rules
1. **Safety first.** `SPEC.md` rules 1-11 are a contract. Never weaken one, never add a path that deletes permanently, never act without a preview.
2. **Everything platform-specific goes through `Platform`.** No direct Win32 clock, Recycle Bin, known-folder, or drive-type calls outside `platform.rs`, so tests can inject a fake.
3. **All `unsafe` stays in `platform.rs`**, with a `// SAFETY:` comment on each block.
4. **No panics on user data.** Unreadable, vanishing, locked, hidden, or weird files return an error string or skip.
5. **One failing item never aborts a batch.** Collect plain-language messages in `ActionResult.errors`.
6. **Cancel and progress.** Long loops check `ctx.cancelled()`; long phases report `Progress` with real `done`/`total`/`bytes`/`eta_secs`.
7. **Quality gates on every commit:** `cargo test --workspace --locked`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, and `cargo-deny` (`audit.yml`).
8. **Windows-only is fine.** The app ships for Windows 10 and 11.

## Building on machines with Smart App Control
When Smart App Control is in enforcement mode, Windows blocks unsigned locally compiled Rust binaries (error 4551). Use GitHub Actions (`rust.yml`) as the compiler and test runner: push your branch and inspect the run with `gh run list -R w1tneess/declutter -b <branch> -L 4`. Node/npm for `website/` runs locally without restriction.
