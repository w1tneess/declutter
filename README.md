# Declutter

A fast, **100% pure Rust** native Windows desktop app that tidies a messy folder safely. Zero WebView2, zero Electron, zero telemetry, zero network access. It previews everything first and never permanently deletes anything.

[![Rust CI](../../actions/workflows/rust.yml/badge.svg)](../../actions/workflows/rust.yml)

## Highlights
- **Pure native Rust executable** (`eframe`/`egui` with crisp native Windows Segoe UI typography, custom vector icons, Per-Monitor V2 DPI awareness, and long-path support).
- **Sort by type**: loose top-level files sorted into Images (`Screenshots`, `Chat`), Documents, Videos, Audio, Archives, Installers, Code, and Other — or use built-in/custom **Sort Presets**. Undoable (`Undo last sort`), with row-level **Never touch** pinning and transient-error retry preservation.
- **Duplicates**: size → first/last 64 KB → full SHA-256 (with persistent hash cache and NTFS hard-link exclusion), plus a separate **Possible re-downloads** section with exact byte-difference pills, live image preview, and **Keep this one** button.
- **Similar images**: perceptual dHash grouping with persistent perceptual hash cache, bounded memory usage, keep-one safety enforcement, and **real side-by-side image previews** decoded asynchronously.
- **Large & old**: decimal MB & age filters, **Likely leftovers** (unpacked zips, old installers in Downloads, unfinished downloads), and **Where the space goes** visual bar charts.
- **Empty folders**: deepest-first cleanup with pre-removal boundary, link, and emptiness re-checks.
- **Windows integration**: drag-and-drop folders onto the window, `declutter.exe <folder>`, optional per-user **Right-click > Tidy with Declutter** context menu, scan-only **Weekly reminder** (`--remind` native Windows toast), exact Recycle Bin totals via `SHQueryRecycleBinW`, and local rotating diagnostics log (**Open log folder** / **Copy diagnostics**).

## Safety
- Every removal goes to the **Windows Recycle Bin** on local fixed drives only (USB sticks and network drives are refused).
- Drive roots, your home folder, Windows, Program Files, ProgramData, AppData, code projects, portable apps (`.exe` + `.dll` subfolders), symlinks/junctions, hidden files, active downloads, files modified in the last 5 minutes, and OneDrive online-only files are skipped.
- Every list filters **visible rows only** — nothing hidden by a filter is ever moved or recycled.
- Pin **files or folders** under **Never touch** directly from any row or in Settings.

## Build & Test
```powershell
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo build --release -p declutter-gui
```

*Note:* If Smart App Control is enabled on your PC, CI builds and tests automatically on every push to `main` and `v1**` branches and uploads `declutter.exe` as a workflow artifact.

## License
MIT
