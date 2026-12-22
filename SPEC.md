# Declutter: Windows file and folder decluttering app

Spec and working rules for Claude Code. Read this fully before writing code.

## Goal
A modern, easy-to-use Windows desktop app that declutters a messy folder safely. Installed via a normal setup `.exe` (per-user, no admin rights). Hosted on GitHub with automated builds.

## Non-negotiable safety rules
1. Every operation shows a preview. Nothing changes until the user confirms.
2. Never permanently delete. Removals go to the Windows Recycle Bin (the Rust `trash` crate in 1.0; `send2trash` in the v0.2.2 Python app).
3. Sort moves are logged to `%LOCALAPPDATA%\Declutter\undo.json` (an old `%APPDATA%` log is migrated); "Undo last sort" must work. Moves never overwrite: name clashes get ` (1)`.
4. Refuse: drive roots, the home folder itself, Windows, Program Files, ProgramData, AppData, `.git`, `node_modules`.
5. Skip symlinks, hidden files and hidden folders.
6. A duplicate group may never have all its copies selected.
7. Never claim a feature works without testing it (see Testing).
8. Leave alone: active downloads (`.crdownload`, `.part`, `.tmp`, `.download`, `.opdownload`, `.!qB`; a `.crdownload` or `.part` untouched for 3 days counts as dead and is offered only in "Likely leftovers"), files modified in the last 5 minutes, and OneDrive online-only placeholders (never hashed or moved).
9. Project folders (containing `.git`, `.svn`, `.hg`, `node_modules`, `.venv`, `venv`, `package.json`, `pyproject.toml`, `Cargo.toml` or a `.sln` file) and portable-app folders (a subfolder holding both an `.exe` and a `.dll`) are never entered, sorted, counted as empty or removed. The folder the user picks is refused if it is a project folder, but an `.exe` next to a `.dll` there is allowed. After a scan the app says how many such folders were skipped and can list them.
10. Removals only on local fixed drives; network and removable drives are refused (the Recycle Bin may not exist there).
11. One failing item never aborts a batch; failures are collected and listed to the user.

## Features
| Feature | Behaviour |
|---|---|
| Sort by type | Top-level loose files only (no recursion) go to Images, Documents, Videos, Audio, Archives, Installers, Code, Other. Name collisions get ` (1)`. Screenshots and chat pictures go to `Images/Screenshots` and `Images/Chat` (one level). `.lnk`, `.url`, `.ini` are never moved. Files last touched (later of modified and created time) within N hours, default 24, setting 0 to 72, are left alone. |
| Duplicates | Group by size, then first + last 64 KB, then SHA-256. `.lnk`, `.url`, `.ini` are never listed, here or as re-downloads. Oldest-modified copy is the suggested keeper. User can change the keeper per group. A separate, never-preselected "Possible re-downloads" section lists `name (1).ext` / `name - Copy.ext` siblings within 2 % size; the original always stays. |
| Large and old | Filters: min size (MB) and older than (days). Both must match; 0 disables a filter. Sorted by size, largest first. A "Likely leftovers" group (never "safe", never preselected): zips fully extracted into a same-named sibling folder, installers over 7 days old in the Downloads known folder, `.crdownload` / `.part` over 3 days old. |
| Empty folders | Folders with no files at any depth (`desktop.ini` and `Thumbs.db` don't count). Delete deepest first; the whole folder goes to the Recycle Bin. |
| Sort presets (1.0) | Sort rules the user picks on the Sort screen: built-in Downloads, Photos and Work, plus the user's own (folder names relative, at most two levels, no protected or reserved names; an extension belongs to one rule). A preset leaves files no rule mentions where they are. Same preview, name-clash, recent-file, top-level-only and undo behaviour as the default sort. |
| Similar pictures (1.0) | Perceptual-hash groups of near-identical images (resized or recompressed), never preselected; at least one picture per group must stay; Recycle Bin only. Exact copies stay under Duplicates. |
| Scan-only reminder (1.0) | Optional, off by default. A per-user weekly Windows Task Scheduler task (Mondays 09:00, no admin rights) runs `declutter --remind`: it scans the saved folder and shows one notification. It only scans and notifies; it never moves, deletes or changes anything. One click turns it off and removes the task. |

Out of scope: folder watching (the reminder scans once a week, it does not watch), cloud drives, auto-update. In the v0.2.2 Python app also out of scope: custom sort rules and drag-and-drop.

## UX (modern and simple)
- Single window, sidebar navigation (Home, Sort, Duplicates, Large & Old, Empty Folders, Settings; 1.0 also has Similar images), follows the Windows light/dark theme.
- **Home:** quick-pick buttons for Downloads, Desktop and Documents plus "Choose folder". One **Scan** button runs all four checks and shows summary cards, e.g. "212 files to sort", "38 duplicates, 1.4 GB reclaimable", "9 large files", "14 empty folders". Clicking a card opens its tab.
- Each tab: results table with checkboxes, a "Select all / none" control, a live "Selected: N items, X GB" label, and one clear action button ("Move files", "Send to Recycle Bin").
- Confirmation dialog states the exact count and says items go to the Recycle Bin and can be restored.
- Scans run in background threads with a progress label and a Cancel button. The UI must never freeze.
- Plain-language wording, no jargon. Errors are shown in a dialog, not a stack trace.
- Style: rounded corners, generous spacing, one accent colour, a single font (Segoe UI), clear empty states ("Nothing to clean. Nice.").

## Tech
- **1.1 (pure Rust, current branch `v1-pure-rust`):** Rust core (`crates/declutter-core`, no UI imports) + UI-agnostic app layer (`crates/declutter-app`) + native `eframe`/`egui` GUI (`crates/declutter-gui`). Legacy Python (`src/`), Tauri (`src-tauri/`), and React (`ui/`) sources have been removed; `tests/golden/` remains as the behavioral contract suite. See `docs/ARCHITECTURE.md`.
- **1.0.0 (previous release):** Rust core + Tauri 2 shell + React/TypeScript UI.
- **v0.2.2 (earlier release):** Python 3.12 + CustomTkinter + `send2trash`.

## Repo layout
```
declutter/
  crates/
    declutter-core/   # core rules, safety checks, planning, undo, Recycle Bin, presets, diag, context menu
    declutter-app/    # threaded scan pipeline, memoized validation, --remind mode
    declutter-gui/    # eframe/egui native Windows UI
  tests/golden/       # behavioral contract JSON fixtures
  assets/icon.ico
  website/            # Vite + React site with interactive browser simulation
  docs/               # architecture, API, contract, signing policy, perf notes
  .github/workflows/  # rust.yml, audit.yml, release-v1.yml
  Cargo.toml  Cargo.lock  deny.toml  README.md  LICENSE  CLAUDE.md
```

## CI and release (GitHub Actions, `windows-latest`)
- `rust.yml` runs on pushes and PRs to `main` and `v1**`: `cargo test --workspace --locked` (including `tests/golden/`), `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo build --release --locked -p declutter-gui`, and uploads `declutter-windows-x64`.
- `audit.yml` runs `cargo-deny` (licences, bans, advisories, sources).
- `release-v1.yml` runs on `v1.*` tags (must match `Cargo.toml` workspace version) and publishes `Declutter.exe`, `Declutter-portable.zip`, and `SHA256SUMS.txt` with build provenance attestation.

## Known limitations to state in the README
- The `.exe` is unsigned, so Windows SmartScreen will show "Unknown publisher" (More info, then Run anyway). Code signing costs money; revisit if others will use it.
- Antivirus may occasionally flag PyInstaller builds. Building publicly in CI and publishing from GitHub Releases helps trust.
- Items sent to the Recycle Bin are restored from the Bin, not through the app's Undo.
- 1.0 is unsigned until a signing path exists. Windows Smart App Control, if on, refuses to start unsigned apps without reputation and has no per-app override (`docs/DISTRIBUTION.md`).

## Testing
- `pytest` unit tests for `core.py` on a temp folder tree: sort plan and collisions, apply and undo round trip, duplicates (same content with different names, same size with different content), large/old filters, nested empty folders, refused locations.
- 1.0: `cargo test` runs the golden fixtures against the Rust core, `npm test` and Playwright test the UI; CI is the compiler (`docs/ARCHITECTURE.md`).
- Never let tests touch real user folders.
- GUI: launch manually on Windows against a **copy** of a messy folder before any release. Check theme switching, 125% and 150% display scaling, a folder with 10,000+ files (no freeze), and cancelling a scan.

## Build order for Claude Code
1. Scaffold the repo, add `core.py` (a draft exists, untested; review it, fix issues, do not trust it blindly) and write the tests until green.
2. Build Home plus the Sort tab end to end, including undo.
3. Add Duplicates, Large & Old, Empty Folders.
4. Polish the UI (spacing, empty states, errors, icon).
5. Add `build.bat`, the Inno Setup script and the GitHub Actions workflow.
6. Write the README with screenshots and the limitations above.

## Working rules
- Smallest change that solves the problem. No speculative features.
- Do not invent library APIs; check the docs (customtkinter, send2trash, PyInstaller, Inno Setup).
- Ask before changing the safety rules.
