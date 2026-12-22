# Declutter

A pure-Rust native Windows desktop app that tidies a messy folder. No WebView2 runtime, no Electron, no telemetry, and no network connections. It previews every change first and sends removals to the Windows Recycle Bin on local fixed drives.

[![Rust CI](../../actions/workflows/rust.yml/badge.svg)](../../actions/workflows/rust.yml)

## Highlights
- **Pure native Rust executable** (`eframe`/`egui` with native Windows Segoe UI typography, custom vector icons, Per-Monitor V2 DPI awareness, and long-path support).
- **Sort by type**: loose top-level files sorted into Images (`Screenshots`, `Chat`), Documents, Videos, Audio, Archives, Installers, Code, and Other — or use built-in/custom **Sort Presets** (Downloads, Photos, Work, or your own). Undoable (`Undo last sort`), with row-level **Never touch** pinning and transient-error retry preservation.
- **Duplicates**: size → first/last 64 KB → full SHA-256 (with persistent hash cache and NTFS hard-link exclusion), plus a separate **Possible re-downloads** section with exact byte-difference labels, image preview, and **Keep this one** button.
- **Similar images**: optional perceptual dHash grouping with persistent perceptual hash cache, bounded memory usage, keep-one enforcement, and side-by-side image previews decoded asynchronously.
- **Large & old**: decimal MB & age filters, **Likely leftovers** (unpacked zips, installers over 7 days old in Downloads, unfinished downloads over 3 days old), and **Where the space goes** bar charts.
- **Empty folders**: deepest-first cleanup with pre-removal boundary, link, and emptiness re-checks.
- **Windows integration**: drag-and-drop folders onto the window, `declutter.exe <folder>`, optional per-user **Right-click > Tidy with Declutter** context menu, scan-only **Weekly reminder** (`--remind` Windows toast), exact Recycle Bin totals via `SHQueryRecycleBinW`, and local rotating diagnostics log (**Open log folder** / **Copy diagnostics**).

## Safety
- Removals go to the **Windows Recycle Bin** on local fixed drives only (USB sticks and network drives are refused).
- Drive roots, your home folder, Windows, Program Files, ProgramData, AppData, code projects, portable apps (`.exe` + `.dll` subfolders), symlinks/junctions, hidden files, active downloads, files modified in the last 5 minutes, and OneDrive online-only files are skipped.
- Every list acts on **visible rows only** — nothing hidden by a filter is moved or recycled.
- Pin **files or folders** under **Never touch** directly from any row or in Settings.

## Limitations
- Release builds are **not code-signed yet**. SmartScreen shows "Unknown publisher" (choose **More info**, then **Run anyway**). If **Smart App Control** is enabled, Windows refuses to start unsigned apps with no per-app override; Declutter will not ask you to turn it off.
- Items sent to the Recycle Bin are restored from the Bin itself, not from **Undo last sort**.
- Policy: [Code signing policy](docs/CODE_SIGNING_POLICY.md).

## Build & Test
```powershell
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo build --release --locked -p declutter-gui
```

*Note:* If Smart App Control is enabled on your PC, CI builds and tests automatically on every push to `main` and `v1**` branches and uploads `declutter.exe` as a workflow artifact.

## License
MIT
