// Rules, sample data, and page copy mirrored from Declutter 1.0 (crates/declutter-core, SPEC.md, README.md).

export const REPO = 'https://github.com/w1tneess/declutter';

export const CATEGORIES = [
  ['Images', ['.jpg', '.jpeg', '.png', '.gif', '.bmp', '.webp', '.svg', '.heic', '.tiff', '.ico']],
  ['Documents', ['.pdf', '.doc', '.docx', '.txt', '.rtf', '.odt', '.md', '.ppt', '.pptx', '.xls', '.xlsx', '.csv']],
  ['Videos', ['.mp4', '.mkv', '.avi', '.mov', '.wmv', '.flv', '.webm']],
  ['Audio', ['.mp3', '.wav', '.flac', '.aac', '.ogg', '.m4a']],
  ['Archives', ['.zip', '.rar', '.7z', '.tar', '.gz', '.bz2']],
  ['Installers', ['.exe', '.msi', '.msix', '.apk', '.dmg', '.iso']],
  ['Code', ['.py', '.js', '.ts', '.html', '.css', '.json', '.java', '.c', '.cpp', '.cs', '.ipynb', '.sql']],
];

export const PRESETS = [
  {
    id: 'standard',
    label: 'Standard',
    description: 'All 7 categories plus Other, with Screenshots and Chat sub-folders.',
    rules: null,
  },
  {
    id: 'downloads',
    label: 'Downloads',
    description: 'Built-in Downloads preset: standard types without Code, so loose helper scripts stay put.',
    rules: CATEGORIES.filter(([cat]) => cat !== 'Code').map(([folder, extensions]) => ({ folder, extensions })),
  },
  {
    id: 'photos',
    label: 'Photos',
    description: 'Built-in Photos preset: camera photos, RAW files (Photos/RAW), and Videos.',
    rules: [
      { folder: 'Photos', extensions: ['.jpg', '.jpeg', '.png', '.heic', '.webp', '.gif', '.bmp', '.tiff'] },
      { folder: 'Photos/RAW', extensions: ['.cr2', '.cr3', '.nef', '.arw', '.dng', '.orf', '.rw2', '.raf'] },
      { folder: 'Videos', extensions: ['.mp4', '.mov', '.m4v', '.avi', '.mkv', '.3gp'] },
    ],
  },
  {
    id: 'work',
    label: 'Work',
    description: 'Built-in Work preset: Documents, Spreadsheets, Presentations, Images, and Archives.',
    rules: [
      { folder: 'Documents', extensions: ['.doc', '.docx', '.odt', '.rtf', '.txt', '.md', '.pdf'] },
      { folder: 'Spreadsheets', extensions: ['.xls', '.xlsx', '.ods', '.csv'] },
      { folder: 'Presentations', extensions: ['.ppt', '.pptx', '.odp'] },
      { folder: 'Images', extensions: ['.png', '.jpg', '.jpeg', '.gif', '.svg', '.webp'] },
      { folder: 'Archives', extensions: ['.zip', '.7z', '.rar'] },
    ],
  },
];

const NEVER_MOVED = ['.lnk', '.url', '.ini'];
const IN_PROGRESS = ['.crdownload', '.part', '.tmp', '.download', '.opdownload', '.!qb'];
const DEAD_EXTS = ['.crdownload', '.part'];

function extOf(name) {
  const i = name.lastIndexOf('.');
  return i > 0 ? name.slice(i).toLowerCase() : '';
}

export function plan(file, presetId = 'standard', recentHours = 24) {
  const ext = extOf(file.name);
  if (NEVER_MOVED.includes(ext)) {
    return { stays: ext === '.ini' ? 'Settings file, never moved' : 'Shortcut, never moved' };
  }
  if (IN_PROGRESS.includes(ext)) {
    return { stays: DEAD_EXTS.includes(ext) && file.ageDays >= 3 ? 'Unfinished download' : 'Still downloading' };
  }
  if (recentHours > 0 && file.hoursOld < recentHours) {
    return { stays: `Touched in the last ${recentHours} h` };
  }

  const preset = PRESETS.find(p => p.id === presetId);
  if (preset && preset.rules) {
    const match = preset.rules.find(r => r.extensions.includes(ext));
    if (!match) return { stays: `Left in place by ${preset.label} preset` };
    return { dest: match.folder };
  }

  const hit = CATEGORIES.find(([, exts]) => exts.includes(ext));
  const category = hit ? hit[0] : 'Other';
  if (category === 'Images') {
    const stem = ext ? file.name.slice(0, -ext.length) : file.name;
    if (/^(screenshot|snip|capture)/i.test(stem)) return { dest: 'Images/Screenshots' };
    if (/^(IMG-\d{8}-WA\d+|WhatsApp Image)/i.test(stem)) return { dest: 'Images/Chat' };
  }
  return { dest: category };
}

export function formatSize(mb) {
  if (mb < 1) return `${Math.max(1, Math.round(mb * 1024))} KB`;
  if (mb < 1024) return `${mb >= 100 ? Math.round(mb) : mb.toFixed(1)} MB`;
  return `${(mb / 1024).toFixed(1)} GB`;
}

export function safeCsvCell(raw) {
  const s = String(raw);
  const guarded = /^[=+\-@\t\r]/.test(s) ? `'${s}` : s;
  return `"${guarded.replace(/"/g, '""')}"`;
}

export function buildSortCsv(rows) {
  const header = ['File', 'Moves to', 'Folder', 'Size'];
  const lines = [
    header.map(safeCsvCell).join(','),
    ...rows.map(r => [
      `C:\\Users\\Alex\\Downloads\\${r.f.name}`,
      `C:\\Users\\Alex\\Downloads\\${r.dest.replace(/\//g, '\\')}\\${r.f.name}`,
      r.dest,
      formatSize(r.f.mb),
    ].map(safeCsvCell).join(',')),
  ];
  return lines.join('\r\n');
}

export const SAMPLE_FILES = [
  { name: 'IMG_4471.jpg', mb: 3.4, ageDays: 5, hoursOld: 120 },
  { name: 'Screenshot 2026-10-12 091544.png', mb: 0.8, ageDays: 9, hoursOld: 216 },
  { name: 'IMG-20261108-WA0014.jpg', mb: 1.2, ageDays: 20, hoursOld: 480 },
  { name: 'invoice_october.pdf', mb: 0.4, ageDays: 3, hoursOld: 72 },
  { name: 'docker_setup.exe', mb: 48, ageDays: 62, hoursOld: 1488 },
  { name: 'interview_ep12.mp3', mb: 64, ageDays: 30, hoursOld: 720 },
  { name: 'Q3_report.pdf', mb: 14.2, ageDays: 17, hoursOld: 408 },
  { name: 'backup_assets.zip', mb: 185, ageDays: 46, hoursOld: 1104, unpacked: 'backup_assets' },
  { name: 'drone_footage.mp4', mb: 420, ageDays: 87, hoursOld: 2088 },
  { name: 'ubuntu_24_04.iso', mb: 320, ageDays: 119, hoursOld: 2856 },
  { name: 'notes.txt', mb: 0.002, ageDays: 11, hoursOld: 264 },
  { name: 'app.py', mb: 0.01, ageDays: 21, hoursOld: 504 },
  { name: 'Zoom.lnk', mb: 0.002, ageDays: 40, hoursOld: 960 },
  { name: 'film.mp4.crdownload', mb: 210, ageDays: 0, hoursOld: 2 },
  { name: 'draft_today.docx', mb: 0.3, ageDays: 0, hoursOld: 3 },
];

export const SAMPLE_DUPLICATES = [
  {
    id: 'q3',
    name: 'Q3_report.pdf',
    mb: 14.2,
    copies: [
      { path: 'Q3_report.pdf', modified: '28 Sep 2026' },
      { path: 'old\\Q3_report.pdf', modified: '12 Oct 2026' },
    ],
  },
  {
    id: 'drone',
    name: 'drone_footage.mp4',
    mb: 420,
    copies: [
      { path: 'drone_footage.mp4', modified: '2 Jul 2026' },
      { path: 'backup\\drone_copy.mp4', modified: '14 Oct 2026' },
      { path: 'exports\\drone_footage.mp4', modified: '15 Oct 2026' },
    ],
  },
];

export const SAMPLE_REDOWNLOADS = [
  { id: 'inv', name: 'invoice_october (1).pdf', original: 'invoice_october.pdf', mb: 0.41, note: '412 KB vs 414 KB' },
];

export const SAMPLE_SIMILAR = [
  {
    id: 'burst1',
    title: 'Group 1 · 2 similar pictures',
    files: [
      { path: 'Phone\\IMG_2000.jpg', dims: '4032 × 3024', mb: 6.0, badge: 'First in group', first: true },
      { path: 'Phone\\IMG_2001.jpg', dims: '3024 × 2268', mb: 3.0, badge: 'Very similar · difference 5', first: false },
    ],
  },
  {
    id: 'burst2',
    title: 'Group 2 · 3 similar pictures',
    files: [
      { path: 'Camera\\DSC_0412.jpg', dims: '4032 × 3024', mb: 5.8, badge: 'First in group', first: true },
      { path: 'Camera\\DSC_0412_crop.jpg', dims: '2400 × 1800', mb: 2.4, badge: 'Very similar · difference 7', first: false },
      { path: 'Camera\\DSC_0413.jpg', dims: '4032 × 3024', mb: 5.6, badge: 'Nearly identical · difference 3', first: false },
    ],
  },
];

export const SAMPLE_BREAKDOWN = {
  folders: [
    { name: 'Videos', gb: 41.0, files: 1517 },
    { name: 'Old projects', gb: 23.0, files: 851 },
    { name: 'Backups', gb: 17.0, files: 629 },
    { name: 'Phone', gb: 9.0, files: 333 },
    { name: 'ISO', gb: 4.0, files: 148 },
  ],
  types: [
    { name: 'Videos', gb: 52.0, files: 4732 },
    { name: 'Archives', gb: 21.0, files: 1911 },
    { name: 'Images', gb: 14.0, files: 1274 },
    { name: 'Installers', gb: 6.0, files: 546 },
    { name: 'Documents', gb: 3.0, files: 273 },
  ],
};

export const SAMPLE_EMPTY = [
  'cache\\temporary_build',
  'extracted_assets\\empty_media',
  'logs\\2025_sessions',
];

export const TOOLS = [
  {
    name: 'Sort by type',
    does: 'Moves loose top-level files into Images, Documents, Videos, Audio, Archives, Installers, Code, and Other, or follows a Sort preset. Screenshots and WhatsApp images split into Images/Screenshots and Images/Chat.',
    holds: 'Shortcuts and .ini files stay put. Active downloads and files touched in the last 24 hours (setting 0 to 72) remain untouched. Name clashes become name (1); nothing is overwritten.',
  },
  {
    name: 'Duplicates',
    does: 'Groups identical content by size, then first and last 64 KB, then SHA-256 hash. Marks the oldest copy as Keep; click Keep this one or press K to pick another.',
    holds: 'Nothing starts ticked for you, and at least one copy always stays. Shortcuts and .ini files are skipped. Possible re-downloads such as report (1).pdf appear separately and stay unticked.',
  },
  {
    name: 'Similar images',
    does: 'Optional during a scan: compares pictures by perceptual hash to group bursts, crops, edits, and resized copies alongside dimensions and difference scores.',
    holds: 'Off unless you toggle it on. Nothing is ever ticked for you, and at least one picture in every group must stay. Removals go only to the Recycle Bin.',
  },
  {
    name: 'Large & old',
    does: 'Lists files matching both a minimum size (MB) and age (days), largest first (0 turns a filter off). Includes a Where the space goes breakdown by folder and file type.',
    holds: 'Nothing is ticked for you. Likely leftovers—fully extracted zips beside their folder, old installers in Downloads over 7 days, and dead downloads over 3 days—are flagged, never preselected.',
  },
  {
    name: 'Empty folders',
    does: 'Finds folders with no real files at any depth. Windows metadata files desktop.ini and Thumbs.db do not count as contents.',
    holds: 'Deepest nested folders go first, and each is removed to the Windows Recycle Bin rather than erased.',
  },
];

export const ADDITIONS_V1 = [
  {
    icon: 'arrowSort',
    title: 'Sort presets & custom rules',
    body: 'Switch between Standard, Downloads, Photos, and Work, or define your own two-level folder rules. Presets leave extensions they do not mention right where they are.',
  },
  {
    icon: 'arrowExportLtr',
    title: 'CSV export & space tally',
    body: 'Export any review list to a formula-safe UTF-8 CSV for Excel, inspect folder and file-type space bars, and track space freed locally on your PC.',
  },
  {
    icon: 'alert',
    title: 'Optional weekly reminder',
    body: 'Off by default. One toggle adds a per-user Windows Task Scheduler check (Mondays at 09:00, no admin rights) that scans and notifies—never moving or removing files.',
  },
];

export const STEPS = [
  ['Choose a folder', 'Pick Downloads, Desktop, or Documents, drag a folder onto the window, or browse to one.'],
  ['Scan in the background', 'Checks stream results per tab with progress and time remaining. Cancel stops a scan at any moment.'],
  ['Review and filter', 'Filter any list by file name, adjust keepers or pins, or export the preview to CSV. Only visible rows count when acting.'],
  ['Confirm exact counts', 'A dialog states the exact number of items and where they go before a single file moves or enters the Recycle Bin.'],
];

export const LEAVES_ALONE = [
  'Drive roots (C:\\), your home folder, Windows, Program Files, ProgramData, $Recycle.Bin, and AppData',
  'Code projects (.git, .svn, .hg, node_modules, .venv, venv, package.json, pyproject.toml, Cargo.toml, *.sln)',
  'Portable-app subfolders holding both an .exe and a .dll (skipped and listed after the scan)',
  'Symlinks, junctions, hidden files, and hidden folders',
  'Active downloads (.crdownload, .part, .tmp, .download, .opdownload, .!qB) and files modified in the last 5 minutes',
  'OneDrive online-only placeholders—never hashed or moved, so nothing downloads',
  'Any folder or file you pin under Never touch',
];

export const FAQ = [
  [
    'Can Declutter permanently destroy my files?',
    'Removals go to the Windows Recycle Bin on local fixed drives, where you can restore them. On USB sticks and network shares removals are refused because those drives may have no Recycle Bin.',
  ],
  [
    'How does Undo work?',
    'Declutter logs the moves of your most recent sort in %LOCALAPPDATA%\\Declutter. Undo last sort puts those files back and removes the empty folders it created, skipping and reporting any file modified since. Undo covers the last sort only; restore removed items from the Windows Recycle Bin.',
  ],
  [
    'What if a file with the same name already exists?',
    'Declutter never overwrites an existing file. If a destination name is taken, the moved file gets a counter such as photo (1).jpg.',
  ],
  [
    'Does it download my OneDrive online-only files?',
    'No. Online-only cloud placeholders are skipped before reading, hashing, or moving, so OneDrive does not pull them down.',
  ],
  [
    'How do Duplicates and Similar images differ?',
    'Duplicates finds byte-identical files (same size, same first and last 64 KB, then SHA-256 hash) and marks the oldest copy as Keep. Similar images is optional per scan and uses perceptual hashing to group crops, bursts, and resized edits—never preselecting anything.',
  ],
  [
    'What are likely leftovers and possible re-downloads?',
    'Large & old marks likely leftovers: zips whose entire contents already sit in an adjacent same-named folder, installers in Downloads older than 7 days, and .crdownload/.part files untouched for 3 days. Duplicates lists numbered siblings like report (1).pdf within 2% size under Possible re-downloads. Neither group is ever ticked for you.',
  ],
  [
    'Why do SmartScreen and Smart App Control warn about the installer?',
    'Declutter 1.0 is not code-signed yet. SmartScreen warns "Unknown publisher"—click More info, then Run anyway. If Windows Smart App Control is in enforcement mode, Windows blocks unsigned builds with no per-app override, and Declutter will not ask you to disable it. Signed releases are planned.',
  ],
  [
    'Does the app use the internet or need administrator rights?',
    'No. The desktop app makes zero network calls, stores settings locally in %LOCALAPPDATA%\\Declutter, and installs per-user with no UAC prompt. Only this website queries the public GitHub Releases API to display the latest version and file sizes.',
  ],
];

export const NAV_ITEMS = [
  ['#try', 'Workbench'],
  ['#tools', 'Capabilities'],
  ['#safety', 'Safety'],
  ['#app', 'Screenshots'],
  ['#download', 'Download'],
  ['#faq', 'FAQ'],
];

export const VERIFY_CMDS =
  'Get-FileHash .\\Declutter-Setup.exe -Algorithm SHA256\ngh attestation verify .\\Declutter-Setup.exe --repo w1tneess/declutter';
