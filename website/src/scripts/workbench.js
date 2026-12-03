import {
  PRESETS,
  SAMPLE_BREAKDOWN,
  SAMPLE_DUPLICATES,
  SAMPLE_EMPTY,
  SAMPLE_FILES,
  SAMPLE_REDOWNLOADS,
  SAMPLE_SIMILAR,
  buildSortCsv,
  formatSize,
  plan,
} from '../lib/data.js';
import { iconSvg } from '../lib/icons.js';

const INSTALLERS = ['.exe', '.msi', '.iso'];

function leftoverReason(f) {
  const dot = f.name.lastIndexOf('.');
  const ext = dot > 0 ? f.name.slice(dot).toLowerCase() : '';
  if (f.unpacked) return `Likely leftover: unpacked into ${f.unpacked}`;
  if (INSTALLERS.includes(ext) && f.ageDays > 7) return 'Likely leftover: old installer in Downloads';
  if (['.crdownload', '.part'].includes(ext) && f.ageDays >= 3) return 'Likely leftover: unfinished download';
  return null;
}

function fromBrowserFile(f) {
  const ms = Date.now() - (f.lastModified || Date.now());
  return {
    name: f.name,
    mb: f.size / (1024 * 1024),
    ageDays: Math.max(0, Math.floor(ms / 86400000)),
    hoursOld: Math.max(0, ms / 3600000),
  };
}

function el(tag, className, text) {
  const node = document.createElement(tag);
  if (className) node.className = className;
  if (text !== undefined && text !== null) node.textContent = text;
  return node;
}

export function initWorkbench(root) {
  if (!root) return;

  const state = {
    tab: 'sort',
    files: SAMPLE_FILES,
    custom: false,
    preset: 'standard',
    recentHours: 24,
    filter: '',
    csvOpen: false,
    binned: [],
    sorted: false,
    skipSort: new Set(),
    keep: { q3: 0, drone: 0 },
    dupPicked: new Set(),
    redlPicked: new Set(),
    simPicked: new Set(),
    minMb: 100,
    olderDays: 30,
    largeView: 'files',
    largeTicked: new Set(),
    emptyOff: new Set(),
    gone: { dupes: new Set(), similar: new Set(), empty: new Set() },
    status: 'Simulation ready. Pick a view or try Sort rules.',
    pendingAction: null,
  };

  const navBtns = [...root.querySelectorAll('[data-wb-tab]')];
  const panelEl = root.querySelector('[data-wb-panel]');
  const statusEl = root.querySelector('[data-wb-status]');
  const privacyEl = root.querySelector('[data-wb-privacy]');
  const pickInput = root.querySelector('[data-wb-pick]');
  const resetBtn = root.querySelector('[data-wb-reset]');
  const dialogEl = root.querySelector('[data-wb-dialog]');
  const dlgTitle = root.querySelector('[data-wb-dlg-title]');
  const dlgBody = root.querySelector('[data-wb-dlg-body]');
  const dlgConfirm = root.querySelector('[data-wb-dlg-confirm]');
  const dlgCancel = root.querySelector('[data-wb-dlg-cancel]');

  function computed() {
    const q = state.filter.trim().toLowerCase();
    const binnedNames = new Set(state.binned.map(b => b.name));
    const visible = state.files.filter(f => !binnedNames.has(f.name));
    const binMb = state.binned.reduce((sum, b) => sum + b.mb, 0);

    const sortRows = visible
      .map(f => ({ f, ...plan(f, state.preset, state.recentHours) }))
      .filter(r => !q || r.f.name.toLowerCase().includes(q));
    const movable = sortRows.filter(r => r.dest);
    const toMove = movable.filter(r => !state.skipSort.has(r.f.name));

    const dupGroups = SAMPLE_DUPLICATES
      .map(g => ({
        ...g,
        copies: g.copies.map((c, i) => ({ ...c, i })).filter(c => !state.gone.dupes.has(`${g.id}:${c.i}`)),
      }))
      .filter(g => g.copies.length > 1 && (!q || g.name.toLowerCase().includes(q) || g.copies.some(c => c.path.toLowerCase().includes(q))));
    const keeperOf = g => (g.copies.some(c => c.i === state.keep[g.id]) ? state.keep[g.id] : g.copies[0].i);
    const dupTicked = dupGroups.flatMap(g =>
      g.copies
        .filter(c => c.i !== keeperOf(g) && state.dupPicked.has(`${g.id}:${c.i}`))
        .map(c => ({ g, c })),
    );
    const redlShown = SAMPLE_REDOWNLOADS.filter(
      r => !binnedNames.has(r.name) && (!q || r.name.toLowerCase().includes(q) || r.original.toLowerCase().includes(q)),
    );
    const redlTicked = redlShown.filter(r => state.redlPicked.has(r.id));
    const dupCount = dupTicked.length + redlTicked.length;

    const simGroups = SAMPLE_SIMILAR
      .map(g => ({ ...g, files: g.files.filter(f => !state.gone.similar.has(`${g.id}:${f.path}`)) }))
      .filter(g => g.files.length > 1 && (!q || g.files.some(f => f.path.toLowerCase().includes(q))));
    const simTicked = simGroups.flatMap(g =>
      g.files.filter(f => state.simPicked.has(`${g.id}:${f.path}`)).map(f => ({ g, f })),
    );

    const large = visible
      .filter(f => (!state.minMb || f.mb >= state.minMb) && (!state.olderDays || f.ageDays >= state.olderDays))
      .filter(f => !q || f.name.toLowerCase().includes(q))
      .sort((a, b) => b.mb - a.mb);
    const largeChosen = large.filter(f => state.largeTicked.has(f.name));

    const emptyLeft = SAMPLE_EMPTY.filter(p => !state.gone.empty.has(p) && (!q || p.toLowerCase().includes(q)));
    const emptyTicked = emptyLeft.filter(p => !state.emptyOff.has(p));

    const counts = {
      sort: state.sorted ? 0 : toMove.length,
      dupes: dupGroups.reduce((acc, g) => acc + g.copies.length - 1, 0) + redlShown.length,
      similar: simGroups.reduce((acc, g) => acc + g.files.length - 1, 0),
      large: large.length,
      empty: emptyLeft.length,
    };

    return {
      binMb,
      sortRows,
      movable,
      toMove,
      dupGroups,
      keeperOf,
      dupTicked,
      redlShown,
      redlTicked,
      dupCount,
      simGroups,
      simTicked,
      large,
      largeChosen,
      emptyLeft,
      emptyTicked,
      counts,
    };
  }

  function updateStatus() {
    const binMb = state.binned.reduce((s, b) => s + b.mb, 0);
    statusEl.textContent =
      state.status +
      (state.binned.length > 0
        ? ` Simulation Bin: ${state.binned.length} ${state.binned.length === 1 ? 'item' : 'items'} (${formatSize(binMb)}).`
        : '');
    privacyEl.hidden = !state.custom;
  }

  function ask(title, body, confirmLabel, onConfirm) {
    state.pendingAction = onConfirm;
    dlgTitle.textContent = title;
    dlgBody.textContent = body;
    dlgConfirm.textContent = confirmLabel;
    if (!dialogEl.open) dialogEl.showModal();
  }

  function toggleInSet(set, key) {
    if (set.has(key)) set.delete(key);
    else set.add(key);
    render();
  }

  function makeToolbar(c) {
    const bar = el('div', 'wb-toolbar');

    const searchWrap = el('label', 'wb-search');
    searchWrap.insertAdjacentHTML('beforeend', iconSvg('search', 16));
    const searchInput = el('input');
    searchInput.type = 'search';
    searchInput.value = state.filter;
    searchInput.placeholder = 'Filter by name';
    searchInput.setAttribute('aria-label', 'Filter visible rows by file name');
    searchInput.addEventListener('input', e => {
      state.filter = e.target.value;
      render({ preserveFocusSelector: '.wb-search input', cursor: e.target.selectionStart });
    });
    searchWrap.appendChild(searchInput);
    bar.appendChild(searchWrap);

    if (state.tab === 'sort') {
      const presetWrap = el('label', 'wb-field');
      presetWrap.appendChild(el('span', '', 'Sort rules'));
      const sel = el('select');
      for (const p of PRESETS) {
        const opt = el('option', '', p.id === 'standard' ? 'Standard (by file type)' : p.label);
        opt.value = p.id;
        opt.selected = p.id === state.preset;
        sel.appendChild(opt);
      }
      sel.addEventListener('change', e => {
        state.preset = e.target.value;
        state.sorted = false;
        state.skipSort.clear();
        render();
      });
      presetWrap.appendChild(sel);
      bar.appendChild(presetWrap);

      const recentWrap = el('label', 'wb-field wb-field-num');
      recentWrap.appendChild(el('span', '', 'Recent (h)'));
      const recInput = el('input');
      recInput.type = 'number';
      recInput.min = '0';
      recInput.max = '72';
      recInput.value = String(state.recentHours);
      recInput.addEventListener('input', e => {
        state.recentHours = Math.min(72, Math.max(0, Number(e.target.value) || 0));
        render({ preserveFocusSelector: '[data-wb-recent]', cursor: e.target.selectionStart });
      });
      recInput.setAttribute('data-wb-recent', '1');
      recentWrap.appendChild(recInput);
      bar.appendChild(recentWrap);

      const csvBtn = el('button', 'btn btn-quiet btn-sm');
      csvBtn.type = 'button';
      csvBtn.disabled = !c.toMove.length;
      csvBtn.insertAdjacentHTML('beforeend', iconSvg('arrowExportLtr', 16));
      csvBtn.appendChild(document.createTextNode(state.csvOpen ? 'Hide CSV' : 'Export CSV'));
      csvBtn.addEventListener('click', () => {
        state.csvOpen = !state.csvOpen;
        render();
      });
      bar.appendChild(csvBtn);
    }

    if (state.tab === 'large') {
      const mbWrap = el('label', 'wb-field wb-field-num');
      mbWrap.appendChild(el('span', '', 'Bigger than (MB)'));
      const mbInput = el('input');
      mbInput.type = 'number';
      mbInput.min = '0';
      mbInput.value = String(state.minMb);
      mbInput.setAttribute('data-wb-mb', '1');
      mbInput.addEventListener('input', e => {
        state.minMb = Math.max(0, Number(e.target.value) || 0);
        render({ preserveFocusSelector: '[data-wb-mb]', cursor: e.target.selectionStart });
      });
      mbWrap.appendChild(mbInput);
      bar.appendChild(mbWrap);

      const dayWrap = el('label', 'wb-field wb-field-num');
      dayWrap.appendChild(el('span', '', 'Older than (days)'));
      const dayInput = el('input');
      dayInput.type = 'number';
      dayInput.min = '0';
      dayInput.value = String(state.olderDays);
      dayInput.setAttribute('data-wb-days', '1');
      dayInput.addEventListener('input', e => {
        state.olderDays = Math.max(0, Number(e.target.value) || 0);
        render({ preserveFocusSelector: '[data-wb-days]', cursor: e.target.selectionStart });
      });
      dayWrap.appendChild(dayInput);
      bar.appendChild(dayWrap);

      const seg = el('div', 'segmented');
      seg.setAttribute('role', 'radiogroup');
      seg.setAttribute('aria-label', 'Large and old display mode');
      for (const [val, label] of [
        ['files', 'Files'],
        ['space', 'Where the space goes'],
      ]) {
        const b = el('button', `seg-btn ${state.largeView === val ? 'is-on' : ''}`, label);
        b.type = 'button';
        b.setAttribute('role', 'radio');
        b.setAttribute('aria-checked', String(state.largeView === val));
        b.addEventListener('click', () => {
          state.largeView = val;
          render();
        });
        seg.appendChild(b);
      }
      bar.appendChild(seg);
    }

    return bar;
  }

  function makeFooter(onAll, onNone, countText, actionText, actionDisabled, onAction) {
    const foot = el('div', 'wb-footer');
    const links = el('div', 'wb-select-links');

    const bAll = el('button', 'btn-link', 'Select all');
    bAll.type = 'button';
    bAll.addEventListener('click', onAll);
    const bNone = el('button', 'btn-link', 'Select none');
    bNone.type = 'button';
    bNone.addEventListener('click', onNone);
    links.append(bAll, bNone, el('span', 'wb-count num', countText));

    const act = el('button', 'btn btn-primary btn-sm', actionText);
    act.type = 'button';
    act.disabled = actionDisabled;
    act.addEventListener('click', onAction);
    foot.append(links, act);
    return foot;
  }

  function renderSort(c) {
    const preset = PRESETS.find(p => p.id === state.preset);
    panelEl.appendChild(el('p', 'wb-hint', preset?.description || ''));

    if (state.sorted) {
      const banner = el('div', 'wb-banner');
      banner.insertAdjacentHTML('beforeend', iconSvg('arrowUndo', 16));
      banner.appendChild(el('span', '', `Your last sort moved ${c.toMove.length} files.`));
      const undoBtn = el('button', 'btn btn-quiet btn-sm', 'Undo last sort');
      undoBtn.type = 'button';
      undoBtn.addEventListener('click', () => {
        state.sorted = false;
        state.status = 'Undid the last sort. Files returned to their places.';
        render();
      });
      banner.appendChild(undoBtn);
      panelEl.appendChild(banner);
    }

    if (state.csvOpen) {
      const box = el('div', 'wb-csv');
      box.setAttribute('aria-label', 'Formula-safe UTF-8 CSV preview');
      const head = el('div', 'wb-csv-head');
      head.appendChild(el('span', '', 'CSV export preview (UTF-8 BOM, CRLF, formula-safe)'));
      const closeBtn = el('button', 'btn-link', 'Close');
      closeBtn.type = 'button';
      closeBtn.addEventListener('click', () => {
        state.csvOpen = false;
        render();
      });
      head.appendChild(closeBtn);
      const pre = el('pre', 'mono', buildSortCsv(c.toMove.slice(0, 5)));
      pre.tabIndex = 0;
      pre.setAttribute('aria-label', 'CSV export preview rows');
      box.append(head, pre);
      panelEl.appendChild(box);
    }

    const ul = el('ul', 'wb-list');
    for (const { f, dest, stays } of c.sortRows) {
      const li = el('li', `wb-row ${stays ? 'is-muted' : ''}`.trim());
      const id = `wb-s-${f.name}`;
      const cb = el('input');
      cb.type = 'checkbox';
      cb.id = id;
      cb.disabled = !dest || state.sorted;
      cb.checked = Boolean(dest) && !state.skipSort.has(f.name);
      cb.addEventListener('change', () => toggleInSet(state.skipSort, f.name));
      const lbl = el('label', 'mono wb-name', f.name);
      lbl.htmlFor = id;
      const sz = el('span', 'wb-size num', formatSize(f.mb));
      const d = el(
        'span',
        `wb-dest ${dest ? 'is-accent' : ''}`.trim(),
        stays ?? (state.sorted && !state.skipSort.has(f.name) ? `Moved to ${dest}/` : `${dest}/`),
      );
      li.append(cb, lbl, sz, d);
      ul.appendChild(li);
    }
    panelEl.appendChild(ul);

    panelEl.appendChild(
      makeFooter(
        () => {
          state.skipSort.clear();
          render();
        },
        () => {
          state.skipSort = new Set(c.movable.map(r => r.f.name));
          render();
        },
        `${c.toMove.length} of ${c.movable.length} selected`,
        `Sort ${c.toMove.length} ${c.toMove.length === 1 ? 'file' : 'files'}`,
        !c.toMove.length || state.sorted,
        () =>
          ask(
            `Sort ${c.toMove.length} ${c.toMove.length === 1 ? 'file' : 'files'}?`,
            `Move ${c.toMove.length} files into folders inside Downloads? Nothing is deleted, and Undo last sort puts them back.`,
            `Sort ${c.toMove.length} ${c.toMove.length === 1 ? 'file' : 'files'}`,
            () => {
              state.sorted = true;
              state.status = `Sorted ${c.toMove.length} files. Undo last sort puts them back.`;
              render();
            },
          ),
      ),
    );
  }

  function renderDupes(c) {
    panelEl.appendChild(
      el('p', 'wb-hint', 'Oldest copy starts marked Keep. Nothing is ticked for you; pick copies or choose Select all.'),
    );
    const scroll = el('div', 'wb-scroll');

    if (c.dupGroups.length === 0 && c.redlShown.length === 0) {
      scroll.appendChild(el('p', 'wb-empty', 'Nothing matches, or all chosen copies were sent to the simulation Recycle Bin.'));
    }

    for (const g of c.dupGroups) {
      const fs = el('fieldset', 'wb-group');
      const leg = el('legend', 'num');
      leg.append(el('span', 'mono', g.name), document.createTextNode(` · ${g.copies.length} copies · ${formatSize(g.mb)} each`));
      fs.appendChild(leg);

      for (const copy of g.copies) {
        const isKeeper = copy.i === c.keeperOf(g);
        const key = `${g.id}:${copy.i}`;
        const row = el('div', 'wb-dupe-row');
        row.addEventListener('keydown', e => {
          if ((e.key === 'k' || e.key === 'K') && !isKeeper) {
            e.preventDefault();
            state.keep[g.id] = copy.i;
            state.dupPicked.delete(key);
            render();
          }
        });
        const cb = el('input');
        cb.type = 'checkbox';
        cb.id = `wb-d-${key}`;
        cb.disabled = isKeeper;
        cb.checked = !isKeeper && state.dupPicked.has(key);
        cb.setAttribute('aria-label', `Select ${copy.path} for Recycle Bin`);
        cb.addEventListener('change', () => toggleInSet(state.dupPicked, key));

        const lbl = el('label', 'mono wb-name', copy.path);
        lbl.htmlFor = cb.id;
        const mod = el('span', 'wb-size num', copy.modified);
        row.append(cb, lbl, mod);

        if (isKeeper) {
          row.appendChild(el('span', 'tag tag-accent', 'Keep'));
        } else {
          const keepBtn = el('button', 'btn-link btn-keep', 'Keep this one');
          keepBtn.type = 'button';
          keepBtn.addEventListener('click', () => {
            state.keep[g.id] = copy.i;
            state.dupPicked.delete(key);
            render();
          });
          row.appendChild(keepBtn);
        }
        fs.appendChild(row);
      }
      scroll.appendChild(fs);
    }

    if (c.redlShown.length > 0) {
      const fs = el('fieldset', 'wb-group');
      fs.appendChild(el('legend', '', 'Possible re-downloads · never ticked for you'));
      for (const r of c.redlShown) {
        const row = el('div', 'wb-dupe-row');
        const cb = el('input');
        cb.type = 'checkbox';
        cb.id = `wb-r-${r.id}`;
        cb.checked = state.redlPicked.has(r.id);
        cb.addEventListener('change', () => toggleInSet(state.redlPicked, r.id));
        const lbl = el('label', 'mono wb-name', r.name);
        lbl.htmlFor = cb.id;
        row.append(cb, lbl, el('span', 'tag', r.note), el('span', 'wb-size', `Stays: ${r.original}`));
        fs.appendChild(row);
      }
      scroll.appendChild(fs);
    }

    panelEl.appendChild(scroll);
    panelEl.appendChild(
      makeFooter(
        () => {
          state.dupPicked = new Set(
            c.dupGroups.flatMap(g => g.copies.filter(copy => copy.i !== c.keeperOf(g)).map(copy => `${g.id}:${copy.i}`)),
          );
          render();
        },
        () => {
          state.dupPicked.clear();
          state.redlPicked.clear();
          render();
        },
        `${c.dupCount} selected`,
        'Send to Recycle Bin',
        !c.dupCount,
        () =>
          ask(
            `Send ${c.dupCount} ${c.dupCount === 1 ? 'item' : 'items'} to the Recycle Bin?`,
            'They are not deleted. You can restore them from the Windows Recycle Bin, and at least one copy of each file stays.',
            `Send ${c.dupCount} ${c.dupCount === 1 ? 'item' : 'items'}`,
            () => {
              for (const { g, c: copy } of c.dupTicked) state.gone.dupes.add(`${g.id}:${copy.i}`);
              state.binned.push(
                ...c.dupTicked.map(({ g }) => ({ name: `${g.name} (copy)`, mb: g.mb })),
                ...c.redlTicked.map(r => ({ name: r.name, mb: r.mb })),
              );
              state.dupPicked.clear();
              state.redlPicked.clear();
              state.status = `Sent ${c.dupCount} items to the Recycle Bin.`;
              render();
            },
          ),
      ),
    );
  }

  function renderSimilar(c) {
    panelEl.appendChild(
      el('p', 'wb-hint', 'New in 1.0: perceptual-hash groups for bursts, crops, and resized photos. Never preselected; one picture per group always stays.'),
    );
    const scroll = el('div', 'wb-scroll');

    if (c.simGroups.length === 0) {
      scroll.appendChild(el('p', 'wb-empty', 'No similar picture groups left. Reset the simulation to restore them.'));
    } else {
      for (const g of c.simGroups) {
        const fs = el('fieldset', 'wb-group');
        fs.appendChild(el('legend', '', g.title));
        for (const f of g.files) {
          const key = `${g.id}:${f.path}`;
          const row = el('div', 'wb-dupe-row');
          const cb = el('input');
          cb.type = 'checkbox';
          cb.id = `wb-sim-${key}`;
          cb.checked = state.simPicked.has(key);
          cb.addEventListener('change', () => {
            if (state.simPicked.has(key)) {
              state.simPicked.delete(key);
            } else {
              const selectedInGroup = g.files.filter(x => state.simPicked.has(`${g.id}:${x.path}`)).length;
              if (selectedInGroup + 1 >= g.files.length) {
                state.status = 'Keep at least one picture in each group.';
                render();
                return;
              }
              state.simPicked.add(key);
            }
            render();
          });
          const lbl = el('label', 'mono wb-name', f.path);
          lbl.htmlFor = cb.id;
          row.append(
            cb,
            lbl,
            el('span', 'wb-size num', `${f.dims} · ${formatSize(f.mb)}`),
            el('span', `tag ${f.first ? 'tag-accent' : ''}`.trim(), f.badge),
          );
          fs.appendChild(row);
        }
        scroll.appendChild(fs);
      }
    }

    panelEl.appendChild(scroll);
    panelEl.appendChild(
      makeFooter(
        () => {
          state.simPicked = new Set(c.simGroups.flatMap(g => g.files.slice(1).map(f => `${g.id}:${f.path}`)));
          render();
        },
        () => {
          state.simPicked.clear();
          render();
        },
        `${c.simTicked.length} selected`,
        'Send to Recycle Bin',
        !c.simTicked.length,
        () =>
          ask(
            `Send ${c.simTicked.length} ${c.simTicked.length === 1 ? 'picture' : 'pictures'} to the Recycle Bin?`,
            'They go to the Windows Recycle Bin. At least one picture in each group stays.',
            `Send ${c.simTicked.length} ${c.simTicked.length === 1 ? 'picture' : 'pictures'}`,
            () => {
              for (const { g, f } of c.simTicked) state.gone.similar.add(`${g.id}:${f.path}`);
              state.binned.push(...c.simTicked.map(({ f }) => ({ name: f.path, mb: f.mb })));
              state.simPicked.clear();
              state.status = `Sent ${c.simTicked.length} similar pictures to the Recycle Bin.`;
              render();
            },
          ),
      ),
    );
  }

  function renderLarge(c) {
    panelEl.appendChild(
      el('p', 'wb-hint', 'Both filters must match (0 turns a filter off). Likely leftovers are highlighted, never preselected.'),
    );

    if (state.largeView === 'space') {
      const grid = el('div', 'wb-bars-grid');
      for (const [title, items] of [
        ['Biggest folders', SAMPLE_BREAKDOWN.folders],
        ['By file type', SAMPLE_BREAKDOWN.types],
      ]) {
        const card = el('div', 'wb-bars-card');
        card.appendChild(el('h4', '', title));
        const ul = el('ul');
        const maxGb = Math.max(...items.map(x => x.gb));
        for (const item of items) {
          const li = el('li');
          const top = el('div', 'bar-top');
          top.append(el('span', '', item.name), el('span', 'num', `${item.gb.toFixed(1)} GB · ${item.files.toLocaleString('en-US')} files`));
          const prog = el('progress', 'bar-meter');
          prog.value = item.gb;
          prog.max = maxGb;
          prog.setAttribute('aria-label', `${item.name}: ${item.gb} GB`);
          li.append(top, prog);
          ul.appendChild(li);
        }
        card.appendChild(ul);
        grid.appendChild(card);
      }
      panelEl.appendChild(grid);
      return;
    }

    if (c.large.length === 0) {
      panelEl.appendChild(el('p', 'wb-empty', 'Nothing matches both filters.'));
    } else {
      const ul = el('ul', 'wb-list');
      for (const f of c.large) {
        const li = el('li', 'wb-row');
        const cb = el('input');
        cb.type = 'checkbox';
        cb.id = `wb-l-${f.name}`;
        cb.checked = state.largeTicked.has(f.name);
        cb.addEventListener('change', () => toggleInSet(state.largeTicked, f.name));
        const lbl = el('label', 'mono wb-name', f.name);
        lbl.htmlFor = cb.id;
        li.append(cb, lbl);
        const reason = leftoverReason(f);
        if (reason) li.appendChild(el('span', 'tag tag-warning', reason));
        li.appendChild(el('span', 'wb-size num', `${formatSize(f.mb)} · ${f.ageDays} d`));
        ul.appendChild(li);
      }
      panelEl.appendChild(ul);
    }

    panelEl.appendChild(
      makeFooter(
        () => {
          state.largeTicked = new Set(c.large.map(f => f.name));
          render();
        },
        () => {
          state.largeTicked.clear();
          render();
        },
        `${c.largeChosen.length} selected`,
        'Send to Recycle Bin',
        !c.largeChosen.length,
        () =>
          ask(
            `Send ${c.largeChosen.length} ${c.largeChosen.length === 1 ? 'file' : 'files'} to the Recycle Bin?`,
            'They go to the Windows Recycle Bin, where you can restore them.',
            `Send ${c.largeChosen.length} ${c.largeChosen.length === 1 ? 'file' : 'files'}`,
            () => {
              state.binned.push(...c.largeChosen.map(f => ({ name: f.name, mb: f.mb })));
              state.largeTicked.clear();
              state.status = `Sent ${c.largeChosen.length} files to the Recycle Bin.`;
              render();
            },
          ),
      ),
    );
  }

  function renderEmpty(c) {
    panelEl.appendChild(
      el('p', 'wb-hint', 'Folders with no files at any depth. desktop.ini and Thumbs.db do not count. Deepest folders go first.'),
    );

    if (c.emptyLeft.length === 0) {
      panelEl.appendChild(el('p', 'wb-empty', 'Nothing to clean. Nice.'));
    } else {
      const ul = el('ul', 'wb-list');
      for (const p of c.emptyLeft) {
        const li = el('li', 'wb-row');
        const cb = el('input');
        cb.type = 'checkbox';
        cb.id = `wb-e-${p}`;
        cb.checked = !state.emptyOff.has(p);
        cb.addEventListener('change', () => toggleInSet(state.emptyOff, p));
        const lbl = el('label', 'mono wb-name', p);
        lbl.htmlFor = cb.id;
        li.append(cb, lbl);
        ul.appendChild(li);
      }
      panelEl.appendChild(ul);
    }

    panelEl.appendChild(
      makeFooter(
        () => {
          state.emptyOff.clear();
          render();
        },
        () => {
          state.emptyOff = new Set(c.emptyLeft);
          render();
        },
        `${c.emptyTicked.length} selected`,
        'Send to Recycle Bin',
        !c.emptyTicked.length,
        () =>
          ask(
            `Send ${c.emptyTicked.length} ${c.emptyTicked.length === 1 ? 'folder' : 'folders'} to the Recycle Bin?`,
            'Deepest folders go first. You can restore them from the Windows Recycle Bin.',
            `Send ${c.emptyTicked.length} ${c.emptyTicked.length === 1 ? 'folder' : 'folders'}`,
            () => {
              for (const p of c.emptyTicked) state.gone.empty.add(p);
              state.status = `Sent ${c.emptyTicked.length} empty folders to the Recycle Bin.`;
              render();
            },
          ),
      ),
    );
  }

  function render(focusOpts) {
    const c = computed();

    navBtns.forEach(btn => {
      const id = btn.getAttribute('data-wb-tab');
      const active = id === state.tab;
      btn.classList.toggle('is-on', active);
      btn.setAttribute('aria-selected', String(active));
      const iconHost = btn.querySelector('[data-wb-icon]');
      if (iconHost) {
        const iconName = active ? btn.getAttribute('data-icon-on') : btn.getAttribute('data-icon-off');
        iconHost.innerHTML = iconSvg(iconName, 18);
      }
      const countEl = btn.querySelector('.wb-nav-count');
      if (countEl) countEl.textContent = String(c.counts[id] ?? 0);
    });

    panelEl.setAttribute('aria-labelledby', `wb-tab-${state.tab}`);
    panelEl.replaceChildren(makeToolbar(c));

    if (state.tab === 'sort') renderSort(c);
    else if (state.tab === 'dupes') renderDupes(c);
    else if (state.tab === 'similar') renderSimilar(c);
    else if (state.tab === 'large') renderLarge(c);
    else renderEmpty(c);

    updateStatus();

    if (focusOpts?.preserveFocusSelector) {
      const target = panelEl.querySelector(focusOpts.preserveFocusSelector);
      if (target) {
        target.focus();
        if (typeof focusOpts.cursor === 'number' && target.setSelectionRange && target.type !== 'number') {
          target.setSelectionRange(focusOpts.cursor, focusOpts.cursor);
        }
      }
    }
  }

  navBtns.forEach(btn => {
    btn.addEventListener('click', () => {
      state.tab = btn.getAttribute('data-wb-tab');
      state.csvOpen = false;
      render();
    });
  });

  if (pickInput) {
    pickInput.addEventListener('change', e => {
      const picked = Array.from(e.target.files || []).slice(0, 300);
      if (!picked.length) return;
      state.files = picked.map(fromBrowserFile);
      state.custom = true;
      state.sorted = false;
      state.skipSort.clear();
      state.largeTicked.clear();
      state.binned = [];
      state.status = `Loaded ${picked.length} local file names into Sort and Large & old. Nothing leaves this page.`;
      e.target.value = '';
      render();
    });
  }

  if (resetBtn) {
    resetBtn.addEventListener('click', () => {
      state.files = SAMPLE_FILES;
      state.custom = false;
      state.preset = 'standard';
      state.recentHours = 24;
      state.filter = '';
      state.csvOpen = false;
      state.binned = [];
      state.sorted = false;
      state.skipSort.clear();
      state.keep = { q3: 0, drone: 0 };
      state.dupPicked.clear();
      state.redlPicked.clear();
      state.simPicked.clear();
      state.minMb = 100;
      state.olderDays = 30;
      state.largeView = 'files';
      state.largeTicked.clear();
      state.emptyOff.clear();
      state.gone = { dupes: new Set(), similar: new Set(), empty: new Set() };
      state.status = 'Simulation reset.';
      render();
    });
  }

  if (dlgCancel) {
    dlgCancel.addEventListener('click', () => {
      state.pendingAction = null;
      dialogEl.close();
    });
  }

  if (dlgConfirm) {
    dlgConfirm.addEventListener('click', () => {
      const fn = state.pendingAction;
      state.pendingAction = null;
      dialogEl.close();
      if (fn) fn();
    });
  }

  render();
}
