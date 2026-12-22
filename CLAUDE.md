# Declutter (Pure Rust)

100% pure-Rust native Windows desktop app that declutters a messy folder safely. Full safety rules: `SPEC.md`.

## Workspace layout
- `crates/declutter-core/` — scanning, safety checks, planning, undo, Recycle Bin, perceptual hash cache, presets, diagnostics log, Explorer context menu, and Win32 helpers (all `unsafe` lives in `platform.rs`).
- `crates/declutter-app/` — threaded scan pipeline, memoized validation layer, and `--remind` mode (UI-agnostic).
- `crates/declutter-gui/` — native Windows desktop UI built with `eframe`/`egui` (`glow` backend), `rfd` dialogs, `image` async side-by-side previews, `winrt-notification` toasts, and `winresource` icon + `longPathAware` / `PerMonitorV2` manifest.
- `tests/golden/` — behavioral contract JSON fixtures verified by `cargo test -p declutter-core`.

## Rules
- Safety rules in `SPEC.md` are non-negotiable.
- Never permanently delete; always send to the Recycle Bin.
- All `unsafe` Win32 calls live inside `crates/declutter-core/src/platform.rs` with `// SAFETY:` comments.
- Tests must never touch real user folders.
- On Windows machines with Smart App Control in enforcement mode, CI (`rust.yml`) compiles and tests Rust binaries.
