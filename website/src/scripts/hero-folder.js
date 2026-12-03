import { CATEGORIES, PRESETS, SAMPLE_FILES, formatSize, plan } from '../lib/data.js';
import { iconSvg } from '../lib/icons.js';

const ORDER = [
  'Images',
  'Images/Screenshots',
  'Images/Chat',
  'Photos',
  'Photos/RAW',
  ...CATEGORIES.map(([name]) => name).filter(n => n !== 'Images'),
  'Spreadsheets',
  'Presentations',
  'Other',
];

function buildRows(tidy, presetId) {
  const planned = SAMPLE_FILES.map(f => ({ ...f, ...plan(f, presetId) }));
  if (!tidy) return planned;
  const rank = f => (f.dest ? (ORDER.includes(f.dest) ? ORDER.indexOf(f.dest) : ORDER.length) : ORDER.length + 1);
  return [...planned].sort((a, b) => rank(a) - rank(b));
}

export function initHeroFolder(root) {
  if (!root) return;
  const reduced = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
  let tidy = reduced;
  let preset = 'standard';

  const listEl = root.querySelector('[data-hf-list]');
  const summaryEl = root.querySelector('[data-hf-summary]');
  const toggleBtn = root.querySelector('[data-hf-toggle]');
  const presetBtns = [...root.querySelectorAll('[data-hf-preset]')];
  if (!listEl || !summaryEl || !toggleBtn) return;

  const rowMap = new Map();
  listEl.querySelectorAll('[data-hf-name]').forEach(li => {
    rowMap.set(li.getAttribute('data-hf-name'), li);
  });

  function render(animate) {
    const tops = new Map();
    if (animate && !reduced) {
      rowMap.forEach((el, name) => tops.set(name, el.getBoundingClientRect().top));
    }

    const rows = buildRows(tidy, preset);
    const toSort = rows.filter(f => f.dest).length;
    const untouched = SAMPLE_FILES.length - toSort;

    presetBtns.forEach(btn => {
      const active = btn.getAttribute('data-hf-preset') === preset;
      btn.classList.toggle('is-active', active);
      btn.setAttribute('aria-pressed', String(active));
    });

    const frag = document.createDocumentFragment();
    for (const f of rows) {
      const li = rowMap.get(f.name);
      if (!li) continue;
      const isMoving = tidy && Boolean(f.dest);
      const isHeld = tidy && !f.dest;
      li.className = `win-row ${isHeld ? 'is-held' : ''}`.trim();

      const glyph = li.querySelector('.win-glyph');
      if (glyph) {
        glyph.className = `win-glyph ${isMoving ? 'is-folder' : 'is-file'}`;
        glyph.innerHTML = iconSvg(isMoving ? 'folderFilled' : 'document', 16);
      }
      const meta = li.querySelector('.win-meta');
      if (meta) {
        meta.className = `win-meta ${isMoving ? 'is-dest' : ''}`.trim();
        meta.textContent = tidy ? (f.dest ? `${f.dest}/` : f.stays) : formatSize(f.mb);
      }
      frag.appendChild(li);
    }
    listEl.appendChild(frag);

    summaryEl.textContent = tidy
      ? `${toSort} planned to move · ${untouched} left alone`
      : `${toSort} files ready to sort`;
    toggleBtn.textContent = tidy ? 'Show unsorted' : 'Preview sort';

    if (animate && !reduced) {
      let i = 0;
      rowMap.forEach((el, name) => {
        const was = tops.get(name);
        if (was === undefined) return;
        const dy = was - el.getBoundingClientRect().top;
        if (!dy) return;
        el.animate(
          [{ transform: `translateY(${dy}px)` }, { transform: 'none' }],
          { duration: 480, delay: (i++ % 15) * 20, easing: 'cubic-bezier(0.22, 1, 0.36, 1)', fill: 'backwards' },
        );
      });
    }
  }

  presetBtns.forEach(btn => {
    btn.addEventListener('click', () => {
      const id = btn.getAttribute('data-hf-preset');
      if (!PRESETS.some(p => p.id === id)) return;
      preset = id;
      tidy = true;
      render(true);
    });
  });

  toggleBtn.addEventListener('click', () => {
    tidy = !tidy;
    render(true);
  });

  if (reduced) {
    render(false);
  } else {
    setTimeout(() => {
      if (!tidy) {
        tidy = true;
        render(true);
      }
    }, 1100);
  }
}
