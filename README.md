<div align="center">

<img src="assets/icon-512.png" width="88" height="88" alt="Declutter logo" />

<h1>Declutter</h1>

<p>
  <strong>A pure-Rust native Windows app that tidies a messy folder.</strong><br />
  Preview every change first. Send removals to the Recycle Bin. No WebView2, no telemetry, no network calls.
</p>

<p>
  <a href="https://github.com/w1tneess/declutter/actions/workflows/rust.yml"><img src="https://github.com/w1tneess/declutter/actions/workflows/rust.yml/badge.svg" alt="Rust CI" /></a>
  <a href="https://github.com/w1tneess/declutter/actions/workflows/audit.yml"><img src="https://github.com/w1tneess/declutter/actions/workflows/audit.yml/badge.svg" alt="Audit" /></a>
  <img src="https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-0063B1?style=flat" alt="Windows 10 and 11" />
  <img src="https://img.shields.io/badge/built%20with-Rust%20%2B%20egui-2b3445?style=flat" alt="Built with Rust and egui" />
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-2b3445?style=flat" alt="MIT License" /></a>
</p>

<p>
  <a href="https://github.com/w1tneess/declutter/releases/latest">Download</a>
  &nbsp;&middot;&nbsp;
  <a href="https://github.com/w1tneess/declutter/releases">All Releases</a>
  &nbsp;&middot;&nbsp;
  <a href="docs/CODE_SIGNING_POLICY.md">Code Signing Policy</a>
  &nbsp;&middot;&nbsp;
  <a href="https://github.com/w1tneess/declutter/issues">Report an Issue</a>
</p>

</div>

---

## Preview

| Duplicates (light) | Large & old (dark) |
| :---: | :---: |
| ![Declutter Duplicates screen in light theme](website/public/app-duplicates-light.png) | ![Declutter Large and old screen in dark theme](website/public/app-large-old-dark.png) |

<sub>Screenshots show generated test files from the earlier v1 interface. Updated captures from the pure-Rust 1.1 executable are tracked in <a href="ROADMAP.md">ROADMAP.md</a>.</sub>

---

## Tools

Every tool scans in the background, supports live filtering (`Ctrl+F`), acts on **visible selected rows only**, and asks to confirm the exact count before changing a file.

| Tool | What it does | What stays put |
| :--- | :--- | :--- |
| **Sort by type** | Moves loose top-level files into `Images` (`Screenshots`, `Chat`), `Documents`, `Videos`, `Audio`, `Archives`, `Installers`, `Code`, and `Other` — or follows a built-in/custom **Sort Preset** (`Downloads`, `Photos`, `Work`, or yours). Reversible via **Undo last sort**. | Shortcuts (`.lnk`, `.url`), `.ini` files, active downloads, and files touched in the last 24 hours (configurable `0–72`). Name clashes become `name (1)`. |
| **Duplicates** | Groups identical content by size, first and last 64 KB, and full SHA-256 (cached locally). Excludes NTFS hard links so linked files are not flagged as wasted space. | Keeps the oldest copy by default (changeable via **Keep this one**); at least one copy always stays. **Possible re-downloads** are listed separately and never preselected. |
| **Similar images** | Optional perceptual-hash (`dHash`) grouping for bursts, edits, and resized copies, with cached hashes and async side-by-side image previews. | Off by default. Never preselected, and at least one picture in each group stays. |
| **Large & old** | Filters by decimal MB and age in days (both must match; `0` turns either off), plus **Where the space goes** breakdown charts by folder and file type. | Nothing is preselected. **Likely leftovers** (already unpacked zips, installers over 7 days old in Downloads, unfinished downloads over 3 days old) are labelled, not ticked. |
| **Empty folders** | Finds folders with no files at any depth (`desktop.ini` and `Thumbs.db` ignored). | Removes deepest folders first and re-checks boundary, links, and emptiness right before recycling. |

### Also built in

- **Drag and drop** — drop any folder from File Explorer onto the window (or pass a folder path on the command line: `Declutter.exe "C:\path\to\folder"`).
- **Right-click menu** — optional per-user Explorer entry (**Tidy with Declutter**) registered under `HKCU`, with no admin rights required.
- **Row-level pinning** — pin any individual file or folder straight from a result row (or in Settings) to add it to **Never touch**.
- **Weekly reminder** — optional scan-only Task Scheduler job (Mondays `09:00`) that runs `Declutter.exe --remind` and shows a Windows toast without modifying files.
- **CSV exports** — export visible rows from Sort, Duplicates, Re-downloads, Similar images, Large & old, Leftovers, or Empty folders.
- **Local diagnostics** — rotating log with **Open log folder** and **Copy diagnostics** buttons in Settings (counts and errors only, never file contents).
- **Pure native binary** — `eframe`/`egui` (`glow`) with native Segoe UI and Consolas fonts, custom vector icons, Per-Monitor V2 DPI awareness, and long-path support. No WebView2 or bundled browser runtime.

---

## Safety rules

Declutter follows the non-negotiable contract in [`SPEC.md`](SPEC.md):

| Enforced on every action | Never entered or touched |
| :--- | :--- |
| Preview before any move or removal | Drive roots, your home folder, `Windows`, `Program Files`, `ProgramData`, `AppData` |
| Removals go to the **Windows Recycle Bin** on local fixed drives only | USB sticks and network drives (scanning and sorting allowed; removals refused) |
| **Undo last sort** restores the most recent sort and skips files changed since | Code projects (`.git`, `.svn`, `.hg`, `node_modules`, `.venv`, `venv`, `package.json`, `pyproject.toml`, `Cargo.toml`, `.sln`) |
| Never overwrites on name clash (`photo (1).jpg`) | Portable-app subfolders holding both an `.exe` and a `.dll` |
| One failing file never aborts a batch; errors are collected and shown | Symlinks, junctions, hidden files and folders, OneDrive online-only placeholders |
| At least one file stays in every duplicate and similar-image group | Active downloads, files modified in the last 5 minutes, and pinned **Never touch** items |

> **Note:** **Undo last sort** restores moved files from the most recent sort only. Restore removed items from the Windows Recycle Bin.

---

## Download

From the [latest release](https://github.com/w1tneess/declutter/releases/latest) (Windows 10 and 11, x64):

- **`Declutter.exe`** — standalone pure-Rust executable (no installer, no admin rights).
- **`Declutter-portable.zip`** — the same executable archived for portable use.
- **`SHA256SUMS.txt`** — checksums generated on GitHub Actions.

<sub>Note: Release `v1.0.0` on GitHub is the earlier Tauri build (`Declutter-Setup.exe`). Once PR #86 merges and `v1.1.0` is tagged, `release-v1.yml` publishes `Declutter.exe`, `Declutter-portable.zip`, and `SHA256SUMS.txt`.</sub>

> **Unsigned build notice:** Releases are **not code-signed yet**.
> - **Windows SmartScreen** shows *"Unknown publisher"* — choose **More info**, then **Run anyway**.
> - **Smart App Control**, if turned on, blocks unsigned apps with no per-app override. Declutter will not ask you to disable that protection.
>
> Free code signing is planned via SignPath Foundation (see [Code signing policy](docs/CODE_SIGNING_POLICY.md)). Until then, verify downloads against `SHA256SUMS.txt`:
>
> ```powershell
> Get-FileHash .\Declutter.exe -Algorithm SHA256
> gh attestation verify .\Declutter.exe --repo w1tneess/declutter
> ```

---

## Keyboard shortcuts

| Key | Action |
| :--- | :--- |
| `Ctrl+1` … `Ctrl+7` | Switch between Home, Sort, Duplicates, Similar images, Large & old, Empty folders, and Settings |
| `Ctrl+F` | Focus the filter input on the current tab |
| `Ctrl+A` | Select all visible eligible items (keeps the reference image unselected in Similar images) |
| `Esc` | Close the open confirmation or alert dialog |
| Double-click row | Reveal the file or folder in File Explorer |

---

## Local data

Declutter makes **no network connections** and has **no telemetry**. Everything stays on your PC under `%LOCALAPPDATA%\Declutter`:

| File | Purpose |
| :--- | :--- |
| `settings.json` | Theme, grace period, size/age filters, active preset, pinned paths, last folder |
| `presets.json` | Your custom sort rules (unrecognized entries are preserved across saves) |
| `undo.json` | Move log for **Undo last sort** |
| `hashcache.bin` / `phashcache.bin` | Bounded LRU caches for SHA-256 and perceptual image hashes |
| `logs/declutter.log` | Rotating local diagnostics log (1 MiB &times; 3 files; counts and errors only) |

---

## Workspace & build

| Path | Description |
| :--- | :--- |
| `crates/declutter-core` | Core scanning, safety checks, planning, undo, Recycle Bin, presets, hash caches, diagnostics, Explorer context menu, and Win32 layer (`unsafe` isolated to `platform.rs`) |
| `crates/declutter-app` | UI-agnostic threaded scan pipeline, memoized validation layer, and `--remind` runner |
| `crates/declutter-gui` | Native Windows GUI (`eframe`/`egui` glow backend, `rfd`, async `image` previews, `winrt-notification` toasts, `winresource` icon & manifest) |
| `tests/golden` | Behavioral contract JSON fixtures checked on every CI run |
| `website` | Vite + React landing page and interactive browser simulation (zero third-party fonts/scripts; only `api.github.com`) |

```powershell
# Rust app (requires Windows)
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo build --release --locked -p declutter-gui

# Website
cd website
npm ci
npm run lint
npm run build
```

> If **Smart App Control** is enabled on your machine, local unsigned builds will be blocked (os error `4551`). Push a branch and let [`.github/workflows/rust.yml`](.github/workflows/rust.yml) compile, test, clippy-check, and upload `declutter-windows-x64`.

---

## Documentation

[Spec](SPEC.md) &middot;
[Roadmap](ROADMAP.md) &middot;
[Architecture](docs/ARCHITECTURE.md) &middot;
[Distribution & Signing](docs/DISTRIBUTION.md) &middot;
[Code Signing Policy](docs/CODE_SIGNING_POLICY.md) &middot;
[License (MIT)](LICENSE)
