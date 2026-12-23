import { useGitHubRelease } from './useGitHubRelease';
import HeroFolder from './HeroFolder';
import Demo from './Demo';
import { CATEGORIES } from './data';

const REPO = 'https://github.com/w1tneess/declutter';

const TOOLS = [
  {
    name: 'Sort by type',
    does: 'Moves loose top-level files into Images, Documents, Videos, Audio, Archives, Installers, Code and Other, or follows a custom preset (Downloads, Photos, Work, or your own).',
    holds: 'Shortcuts and .ini files stay put, along with unfinished downloads and files touched in the last 24 hours (configurable, 0 to 72). Name clashes become name (1); nothing is overwritten.',
  },
  {
    name: 'Duplicates',
    does: 'Finds identical files by checking size, then the first and last 64 KB, and then SHA-256. NTFS hard links are excluded so linked copies are not flagged as wasted space.',
    holds: 'The oldest copy is kept by default unless you pick another, and at least one copy always stays. Possible re-downloads such as report (1).pdf are listed apart and never ticked for you.',
  },
  {
    name: 'Similar images',
    does: 'Optional check that groups visually alike pictures such as bursts, edits and resized copies using perceptual hashes, cached locally after the first scan. Shows side-by-side previews.',
    holds: 'Off by default so scans stay fast. Nothing is ticked for you, and at least one picture in each group stays.',
  },
  {
    name: 'Large & old',
    does: 'Lists files matching both a size filter and an age filter (0 turns either off), alongside a space breakdown by biggest folders and file types.',
    holds: 'Nothing is ticked for you. Likely leftovers (already unpacked zips, installers over 7 days old in Downloads, unfinished downloads over 3 days old) are marked, not selected.',
  },
  {
    name: 'Empty folders',
    does: 'Finds folders with no files at any depth. desktop.ini and Thumbs.db do not count as files.',
    holds: 'Removes deepest folders first and re-checks right before moving each folder to the Recycle Bin.',
  },
];

const ALSO_BUILT_IN = [
  ['Drag and drop', 'Drop any folder from File Explorer directly onto the window to load it.'],
  ['Right-click menu', 'Optional per-user "Tidy with Declutter" entry in Explorer, with no administrator prompt.'],
  ['Row-level pinning', 'Pin any individual file or folder straight from a result list to add it to Never touch.'],
  ['Weekly reminder', 'Optional scan-only Task Scheduler check (Mondays 09:00) that notifies you without changing files.'],
  ['CSV exports', 'Export visible Sort, Duplicates, Re-downloads, Similar images, Large & old, Leftovers, or Empty folders rows.'],
  ['Local diagnostics', 'Rotating log in %LOCALAPPDATA%\\Declutter\\logs stores counts and errors only, never file contents.'],
  ['Keyboard shortcuts', 'Jump tabs with Ctrl+1 to Ctrl+7, focus the filter with Ctrl+F, select visible items with Ctrl+A.'],
  ['Pure Rust binary', 'Native desktop window with no WebView2 runtime, no bundled browser, and no background service.'],
];

const STEPS = [
  ['Choose a folder', 'Pick Downloads, Desktop or Documents, browse, drop a folder onto the window, or right-click a folder in Explorer.'],
  ['Scan', 'Checks run in the background with progress and a Cancel button.'],
  ['Review', 'Filter, compare image previews side by side, pin items to skip, and tick or untick anything.'],
  ['Confirm', 'A dialog states the exact count and destination before anything changes.'],
];

const LEAVES_ALONE = [
  'Drive roots, your home folder, Windows, Program Files, ProgramData and AppData',
  'Code projects (.git, node_modules, .venv, package.json, .sln and similar) and portable-app folders',
  'Symlinks, junctions, hidden files and hidden folders',
  'NTFS hard links during duplicate checks',
  'Downloads in progress',
  'OneDrive online-only files. They are never read, so nothing gets downloaded',
  'Any file or folder pinned under "Never touch"',
];

const FAQ = [
  ['What changed in the pure-Rust version?', 'Declutter 1.1 replaces the earlier Python and Tauri builds with a single native Rust desktop executable. It needs no WebView2 runtime, adds perceptual similar-image matching with side-by-side previews, custom sort presets, drag-and-drop, row-level pinning, NTFS hard-link detection, an optional Explorer context menu, and local diagnostic logs.'],
  ['Can Declutter permanently destroy my files?', 'Removals go to the Windows Recycle Bin on local fixed drives, where you can restore them. On USB sticks and network drives removals are refused, because those drives may have no Recycle Bin.'],
  ['How does Undo work?', 'Declutter logs the moves of your most recent sort. Undo last sort puts those files back and removes empty folders created by that sort. Any file changed since the sort is skipped and reported. Undo covers the last sort only; restore removed items from the Recycle Bin.'],
  ['What if a file with the same name already exists?', 'Declutter never overwrites. The moved file gets a counter instead, for example photo (1).jpg.'],
  ['Does it download my OneDrive online-only files?', 'No. Online-only placeholders are never read, moved or removed, so nothing gets downloaded. Other cloud drives are not supported.'],
  ['How are duplicates and similar images different?', 'Duplicates match identical content using size, first and last 64 KB, and SHA-256 (hard links excluded). Similar images is an optional check that uses perceptual hashes to group bursts, edits, and resized copies so you can compare them side by side. In both tools, at least one file per group stays.'],
  ['How do sort presets work?', 'Declutter ships with Standard (by type) plus Downloads, Photos and Work presets. You can copy any built-in preset or create your own extension rules in Settings. Custom rules apply on the next scan and leave unmatched files alone.'],
  ['Where does Declutter keep its data?', 'Settings, presets, hash caches, the undo log and rotating diagnostic logs live in %LOCALAPPDATA%\\Declutter. Diagnostic logs record counts and errors only, never file contents.'],
  ['Does the app use the internet?', 'No. The app makes no network connections and has no telemetry. This website makes one request, to api.github.com, to read the latest release metadata.'],
  ['Does it need administrator rights?', 'No. Run Declutter.exe directly or extract the portable zip. Both the optional Explorer right-click menu and the weekly reminder are registered for your user account only.'],
  ['Why does Windows SmartScreen or Smart App Control warn about it?', 'Release builds are not code-signed yet. SmartScreen warns about an unknown publisher (choose More info, then Run anyway). If Smart App Control is enabled, Windows blocks unsigned apps with no per-app override. Builds run in public on GitHub Actions with SHA-256 checksums.'],
];

const DownloadIcon = () => (
  <svg viewBox="0 0 20 20" width="16" height="16" fill="none" stroke="currentColor" strokeWidth="1.75" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
    <path d="M10 3v9m0 0 3.5-3.5M10 12 6.5 8.5M4 16h12" />
  </svg>
);

export default function App() {
  const release = useGitHubRelease();

  return (
    <>
      <a className="skip" href="#main">Skip to content</a>

      <header className="site-nav">
        <div className="wrap nav-row">
          <a href="#top" className="brand" aria-label="Declutter, back to top">
            <img src="./favicon.svg" alt="" className="brand-mark" width="26" height="26" />
            <span>Declutter</span>
          </a>
          <nav aria-label="Page sections">
            <ul className="nav-links">
              <li><a href="#try">Try it</a></li>
              <li><a href="#tools">Tools</a></li>
              <li><a href="#safety">Safety</a></li>
              <li><a href="#faq">FAQ</a></li>
              <li><a href="#download" className="nav-download">Download</a></li>
            </ul>
          </nav>
        </div>
      </header>

      <main id="main">
        <section className="hero" id="top">
          <div className="wrap hero-grid">
            <div className="hero-copy">
              <span className="eyebrow">
                <span className="eyebrow-dot" aria-hidden="true" />
                <span>{release.version ? `${release.version} · ` : 'v1.1.0 · '}Pure Rust for Windows 10 &amp; 11</span>
              </span>
              <h1>Tidy a messy folder, check every change first</h1>
              <p className="lead">
                Declutter sorts loose files, finds exact duplicates and similar images, spots large old files and empty folders, and sends removals to the Recycle Bin.
              </p>
              <div className="hero-actions">
                <a href={release.primaryUrl} className="btn btn-primary btn-large">
                  <DownloadIcon />
                  Download for Windows{release.primarySize ? ` (${release.primarySize})` : ''}
                </a>
                <a href={REPO} className="btn btn-quiet btn-large">View source</a>
              </div>
              <p className="hero-meta">
                <span>No WebView2</span>
                <span>Recycle Bin only</span>
                <span>No telemetry</span>
                <span>MIT License</span>
              </p>
              <p className="hero-fine">
                Not code-signed yet, so Windows SmartScreen shows &ldquo;Unknown publisher&rdquo;: choose <strong>More info</strong>, then <strong>Run anyway</strong>. With Smart App Control turned on, Windows will not start unsigned apps.
              </p>
            </div>
            <HeroFolder />
          </div>
        </section>

        <section className="band" id="try">
          <div className="wrap">
            <div className="section-head">
              <h2>Try the five tools</h2>
              <p className="section-lead">
                Work through a sample Downloads folder, switch sort presets, and compare simulated photo groups. Every action asks to confirm first, as it does in the app. This is a simulation in your browser and moves no real files.
              </p>
            </div>
            <Demo />
          </div>
        </section>

        <section className="band" id="tools">
          <div className="wrap">
            <div className="section-head">
              <h2>What each tool does, and what it holds back</h2>
              <p className="section-lead">
                Five focused tools, one consistent review flow, and no hidden bulk deletions.
              </p>
            </div>
            <div className="tool-table" role="table" aria-label="The five tools">
              <div className="tool-head" role="row">
                <span role="columnheader">Tool</span>
                <span role="columnheader">What it does</span>
                <span role="columnheader">What it holds back</span>
              </div>
              {TOOLS.map(t => (
                <div className="tool-row" role="row" key={t.name}>
                  <h3 role="rowheader">{t.name}</h3>
                  <p role="cell">{t.does}</p>
                  <p role="cell">{t.holds}</p>
                </div>
              ))}
            </div>
            <div className="bento-grid">
              {ALSO_BUILT_IN.map(([title, text]) => (
                <div className="bento-card" key={title}>
                  <h3>{title}</h3>
                  <p>{text}</p>
                  {title === 'Keyboard shortcuts' && (
                    <div className="bento-keys" aria-hidden="true">
                      <kbd>Ctrl+1–7</kbd>
                      <kbd>Ctrl+F</kbd>
                      <kbd>Ctrl+A</kbd>
                    </div>
                  )}
                </div>
              ))}
            </div>
          </div>
        </section>

        <section className="band" id="safety">
          <div className="wrap safety-grid">
            <div>
              <h2>Nothing changes until you confirm</h2>
              <ol className="steps">
                {STEPS.map(([title, text]) => (
                  <li key={title}>
                    <strong>{title}.</strong> {text}
                  </li>
                ))}
              </ol>
              <h3>Undo and the Recycle Bin</h3>
              <p>
                Removals go to the Windows Recycle Bin on local fixed drives only. On USB sticks and network drives removals are refused. <strong>Undo last sort</strong> puts back the files of your most recent sort; it does not restore items from the Recycle Bin, so bring those back from the Bin itself.
              </p>
              <h3>Where your data stays</h3>
              <p>
                The app makes no network connections and has no telemetry. Settings, presets, hash caches, the undo log and rotating diagnostic logs (counts and errors only) stay in <code className="mono">%LOCALAPPDATA%\Declutter</code>.
              </p>
            </div>
            <div>
              <h3 className="list-title">Declutter never enters or changes</h3>
              <ul className="plain-list">
                {LEAVES_ALONE.map(item => <li key={item}>{item}</li>)}
              </ul>
            </div>
          </div>
        </section>

        <section className="band" id="app">
          <div className="wrap">
            <h2>The app</h2>
            <p className="section-lead">
              Follows your Windows light or dark setting, or switch manually in Settings. Screenshots below are from the earlier v1 interface using generated test files.
            </p>
            <div className="shots">
              <figure>
                <img src="./app-duplicates-light.png" width="1100" height="720" loading="lazy" alt="The Duplicates screen in the light theme. Each group lists its copies with a Keep option on the oldest, and a Send to Recycle Bin button at the bottom." />
                <figcaption>Duplicates, light theme</figcaption>
              </figure>
              <figure>
                <img src="./app-large-old-dark.png" width="1375" height="900" loading="lazy" alt="The Large and old files screen in the dark theme, with size and age filters, nothing ticked, and a Send to Recycle Bin button." />
                <figcaption>Large &amp; old, dark theme</figcaption>
              </figure>
            </div>
          </div>
        </section>

        <section className="band" id="folders">
          <div className="wrap">
            <h2>Where sorted files go</h2>
            <p className="section-lead">
              Default Standard (by type) rules. Switch to Downloads, Photos, Work, or your own custom preset inside the app.
            </p>
            <dl className="folders">
              {CATEGORIES.map(([name, exts]) => (
                <div key={name} className="folders-row">
                  <dt>{name}</dt>
                  <dd className="mono">{exts.join(' ')}</dd>
                </div>
              ))}
              <div className="folders-row">
                <dt>Other</dt>
                <dd>Any other extension in Standard mode. Shortcuts (.lnk, .url) and .ini files are never moved.</dd>
              </div>
            </dl>
          </div>
        </section>

        <section className="band" id="download">
          <div className="wrap">
            <h2>Download Declutter</h2>
            <p className="section-lead">
              Free and open source under the MIT license, for Windows 10 and 11.{release.releaseDate ? ` Latest release: ${release.version}, ${release.releaseDate}.` : ''}
            </p>
            <div className="downloads">
              <div className="download-card">
                <h3>{release.isInstaller ? 'Installer' : 'Standalone executable'}</h3>
                <p>
                  {release.isInstaller
                    ? 'Installs for your account only, with no administrator rights.'
                    : 'Single pure-Rust native binary. No WebView2 runtime, no installer, no administrator rights.'}
                </p>
                <a href={release.primaryUrl} className="btn btn-primary">
                  <DownloadIcon />
                  {release.primaryName}{release.primarySize ? ` (${release.primarySize})` : ''}
                </a>
              </div>
              <div className="download-card">
                <h3>Portable zip</h3>
                <p>Extract anywhere and run Declutter.exe. Nothing is written outside %LOCALAPPDATA%\Declutter.</p>
                <a href={release.portableUrl} className="btn btn-quiet">
                  <DownloadIcon />
                  {release.portableName}{release.portableSize ? ` (${release.portableSize})` : ''}
                </a>
              </div>
            </div>
            {release.checksumsUrl && (
              <p className="checksum-note">
                Verify downloads against <a href={release.checksumsUrl} className="mono">SHA256SUMS.txt</a> from the GitHub release.
              </p>
            )}
            <p className="smartscreen">
              <strong>Windows may warn you the first time.</strong> Declutter is not code-signed, so SmartScreen shows &ldquo;Windows protected your PC&rdquo; and an unknown publisher. Choose <strong>More info</strong>, then <strong>Run anyway</strong>. If <strong>Smart App Control</strong> is on, Windows refuses to start unsigned apps and has no per-app override; Declutter will not ask you to turn that protection off. Signed releases are planned. Files are built in public on GitHub Actions, and the source and workflows are in the <a href={REPO}>repository</a>.
            </p>
          </div>
        </section>

        <section className="band" id="faq">
          <div className="wrap faq-wrap">
            <h2>Questions</h2>
            <div className="faq">
              {FAQ.map(([q, a]) => (
                <details key={q}>
                  <summary>{q}</summary>
                  <p>{a}</p>
                </details>
              ))}
            </div>
          </div>
        </section>
      </main>

      <footer className="site-footer">
        <div className="wrap footer-row">
          <p className="footer-brand">
            <img src="./favicon.svg" alt="" width="20" height="20" />
            <span>Declutter {release.version ?? 'v1.1.0'} &middot; MIT License &middot; &copy; 2026 w1tneess</span>
          </p>
          <ul>
            <li><a href={REPO}>GitHub</a></li>
            <li><a href={`${REPO}/releases`}>Releases</a></li>
            <li><a href={`${REPO}/issues`}>Report a problem</a></li>
            <li><a href="https://support.advaitachandra.in">Support the developer</a></li>
            <li><a href={`${REPO}/blob/main/LICENSE`}>License</a></li>
          </ul>
        </div>
      </footer>
    </>
  );
}
