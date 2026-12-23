# Brief for agents working on the Declutter website

You may redesign and rewrite anything inside `website/`. This file says what the site must stay true to.
The site tells people what a tool that touches their files will and will not do, so accuracy comes before style.

## Scope
- Edit only `website/` (and `vercel.json` if deployment needs it).
- No new dependency without the owner's OK: name it, give its size and say why.
- `npm run build` and `npm run lint` must pass. Never push to `main`.
- No tracking, analytics, cookies, fonts or scripts from third-party hosts. The only allowed request is the
  public GitHub Releases lookup in `useGitHubRelease.js`; do not describe the *site* as "offline".

## Sources of truth
1. `SPEC.md` (safety rules and feature table). 2. `crates/declutter-core/src/{sort,presets,paths}.rs` and
   `crates/declutter-gui/`. 3. `README.md`. If the site disagrees with them, the site is wrong.

## Facts you can use
- Free, open source (MIT), Windows 10/11 only. Pure-Rust native GUI (`eframe`/`egui`) since `v1-pure-rust`; no WebView2, no macOS or Linux build.
- Downloads from `.github/workflows/release-v1.yml`: `Declutter.exe` (standalone native binary), `Declutter-portable.zip`, and `SHA256SUMS.txt` on the latest GitHub Release. Older v0.2.x releases shipped `Declutter-Setup.exe`; `useGitHubRelease.js` handles either asset dynamically.
- The app is **not code-signed**: Windows SmartScreen shows "Unknown publisher" (More info, then Run anyway), and Smart App Control blocks unsigned apps outright. Say both next to the download button.
- The app makes no network connections and has no telemetry. Settings, presets, hash caches, undo log and rotating diagnostic logs (counts and errors only) stay in `%LOCALAPPDATA%\Declutter`.
- Five tools: Sort by type (with built-in presets Downloads, Photos, Work, plus custom presets), Duplicates (SHA-256 with NTFS hard-link exclusion), Similar images (optional perceptual-hash matching with side-by-side preview and local cache), Large & old (with space breakdown and likely leftovers), Empty folders (deepest first).
- Additional built-in features: drag-and-drop folder loading, optional per-user Explorer right-click menu ("Tidy with Declutter"), row-level pinning ("Never touch" for files and folders), optional scan-only weekly reminder (Task Scheduler, Mondays 09:00), CSV export for visible rows, keyboard shortcuts (`Ctrl+1..7`, `Ctrl+F`, `Ctrl+A`), and local diagnostics copy/open.
- Sort: top-level loose files only, into Images, Documents, Videos, Audio, Archives, Installers, Code, Other (or the active preset). Screenshots and chat pictures go to `Images/Screenshots` and `Images/Chat` in Standard mode. `.lnk`, `.url`, `.ini` are never moved. Files touched in the last 24 hours (setting, 0 to 72) are left alone. Name clashes become `name (1)`.
- Undo: "Undo last sort" puts the files of the **most recent sort** back. It does not undo Recycle Bin removals; restore those from the Recycle Bin. Files changed since the sort are skipped and reported.
- Removals go to the Recycle Bin, **only on local fixed drives**. On USB sticks and network drives removal is refused.
- Never entered or touched: drive roots, the home folder, Windows, Program Files, ProgramData, AppData, code projects (`.git`, `node_modules`, `.venv`, `package.json`, `.sln`), portable-app folders, symlinks and junctions, hidden files, downloads in progress, OneDrive online-only files, and anything pinned under "Never touch".

## Words
- Banned: "100%", "guarantee", "impossible", "zero risk", "military-grade", "safe to delete", "safely deleted", "bit-for-bit", "instant", "perfect".
- Say "likely leftover", not "safe to delete". Say "removed to the Recycle Bin", never "deleted".
- Do not attack other cleaners. Describe Declutter only.
- Do not promise features that are not built: folder watching, cloud drive syncing, auto-update, Dropbox or Google Drive handling, macOS or Linux, AI.
- Plain words, short sentences, no exclamation marks, no trailing periods on headings/labels/buttons, no emoji in headings or toasts.

## Keeping the site true to the app
`src/data.js` mirrors `CATEGORIES`, `PRESETS`, and the left-alone rules in `crates/declutter-core/src/{sort,presets,paths}.rs`. When those change, update `data.js` and `src/App.jsx` together.

## Design
Ink-tinted neutral ramp matching `crates/declutter-gui/src/theme.rs` (`#0063B1` light / `#4DA3FF` dark accent), system Segoe UI / Cascadia Mono fonts, 4px spacing scale, nested radii, tabular numerals, visible keyboard focus, `prefers-reduced-motion` respected, works at phone width.
