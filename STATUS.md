# STATUS: Declutter

**Frozen: 2026-12-03** (until March 2027)

## Current state
Declutter 1.0.0 (Rust core + Tauri 2 + React UI) was released unsigned on 2026-11-29; the Python v0.2.2 app stays on the releases page. The website (declutter.advaitachandra.in) is live; this checkout is on `website-v1-redesign`, pushed, clean.

## What works / what's broken
- Works: CI, golden-fixture tests against the Python oracle, installer and portable zip built by CI, website.
- Not verified (from `ROADMAP.md`): nobody has launched the release installer by hand; the UI has never run end to end inside the Tauri shell; R0 hand checks (undo after restart, USB/network refusal, OneDrive online-only) not run; performance gate (M5) not measured.
- Unsigned: Windows SmartScreen / Smart App Control warn or block. Signing via SignPath Foundation is decided but not live.
- Known 1.0 follow-ups are listed in `ROADMAP.md` ("Known follow-ups (1.0)").
- 8 open Dependabot PRs (#78 to #85).
- A second checkout at `D:\Project\Management software` has 2 commits that are not on GitHub (Dependabot schedule changes, on branch `backup-dependabot-schedule`). Left untouched.

## Remaining work
**Smallest shippable next step (1.0.1)**
1. Install the 1.0.0 release on a clean Windows machine and run the R0 hand checks.
2. Fix whatever breaks; ship 1.0.1.

**Later**
- Code signing through SignPath.
- Run the `criterion` benches and the M5 performance gate.
- Work through the "Known follow-ups (1.0)" list.
- Merge `website-v1-redesign` into `main` if the redesign is final.
- Decide what to do with the 2 local commits in `D:\Project\Management software`.

## Resume here
Read `ROADMAP.md`, then download `Declutter-Setup.exe` from the v1.0.0 release and do the R0 hand checks on a real machine.
