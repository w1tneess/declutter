import { useEffect, useMemo, useRef, useState } from 'react';
import {
  PRESETS, SAMPLE_DUPLICATES, SAMPLE_EMPTY, SAMPLE_FILES, SAMPLE_REDOWNLOADS, SAMPLE_SIMILAR, formatSize, plan,
} from './data';

const TABS = [
  ['sort', 'Sort'],
  ['dupes', 'Duplicates'],
  ['similar', 'Similar images'],
  ['large', 'Large & old'],
  ['empty', 'Empty folders'],
];

const INSTALLERS = ['.exe', '.msi', '.iso'];
const leftoverReason = f => {
  const ext = f.name.slice(f.name.lastIndexOf('.')).toLowerCase();
  if (f.unpacked) return `Likely leftover: unpacked into ${f.unpacked}`;
  if (INSTALLERS.includes(ext) && f.ageDays > 7) return 'Likely leftover: installer over 7 days old';
  return null;
};

const fromBrowserFile = f => {
  const ms = Date.now() - (f.lastModified || Date.now());
  return {
    name: f.name,
    mb: f.size / (1024 * 1024),
    ageDays: Math.max(0, Math.floor(ms / 86400000)),
    hoursOld: Math.max(0, ms / 3600000),
  };
};

export default function Demo() {
  const [tab, setTab] = useState('sort');
  const [presetId, setPresetId] = useState('standard');
  const [files, setFiles] = useState(SAMPLE_FILES);
  const [custom, setCustom] = useState(false);
  const [binned, setBinned] = useState([]); // { name, mb }
  const [sorted, setSorted] = useState(false);
  const [skipSort, setSkipSort] = useState(() => new Set());
  const [keep, setKeep] = useState({ q3: 0, drone: 0 });
  const [dupOff, setDupOff] = useState(() => new Set());
  const [redl, setRedl] = useState(() => new Set());
  const [simSel, setSimSel] = useState(() => new Set());
  const [simActive, setSimActive] = useState({ groupId: 'sunset', fileName: 'IMG_4471_resized.jpg' });
  const [minMb, setMinMb] = useState(100);
  const [olderDays, setOlderDays] = useState(30);
  const [largeTicked, setLargeTicked] = useState(() => new Set());
  const [emptyOff, setEmptyOff] = useState(() => new Set());
  const [gone, setGone] = useState({ dupes: new Set(), sim: new Set(), empty: new Set() });
  const [dialog, setDialog] = useState(null);
  const [status, setStatus] = useState('');
  const dialogRef = useRef(null);

  useEffect(() => {
    const d = dialogRef.current;
    if (!d) return;
    if (dialog && !d.open) d.showModal();
    if (!dialog && d.open) d.close();
  }, [dialog]);

  const binnedNames = useMemo(() => new Set(binned.map(b => b.name)), [binned]);
  const visible = files.filter(f => !binnedNames.has(f.name));
  const binMb = binned.reduce((sum, b) => sum + b.mb, 0);

  const ask = (title, body, confirm, run) => setDialog({ title, body, confirm, run });
  const finish = message => { setDialog(null); setStatus(message); };

  // ---- Sort
  const activePreset = PRESETS.find(p => p.id === presetId) || PRESETS[0];
  const rows = visible.map(f => ({ f, ...plan(f, presetId) }));
  const movable = rows.filter(r => r.dest);
  const toMove = movable.filter(r => !skipSort.has(r.f.name));
  const toggleSkip = name => setSkipSort(prev => {
    const next = new Set(prev);
    if (next.has(name)) next.delete(name); else next.add(name);
    return next;
  });

  // ---- Duplicates
  const groups = SAMPLE_DUPLICATES
    .map(g => ({ ...g, copies: g.copies.map((c, i) => ({ ...c, i })).filter(c => !gone.dupes.has(`${g.id}:${c.i}`)) }))
    .filter(g => g.copies.length > 1);
  const keeperOf = g => (g.copies.some(c => c.i === keep[g.id]) ? keep[g.id] : g.copies[0].i);
  const dupTicked = groups.flatMap(g => g.copies
    .filter(c => c.i !== keeperOf(g) && !dupOff.has(`${g.id}:${c.i}`))
    .map(c => ({ g, c })));
  const redlShown = SAMPLE_REDOWNLOADS.filter(r => !binnedNames.has(r.name));
  const redlTicked = redlShown.filter(r => redl.has(r.id));
  const dupCount = dupTicked.length + redlTicked.length;

  // ---- Similar images
  const simGroups = SAMPLE_SIMILAR
    .map(g => ({ ...g, files: g.files.filter(f => !gone.sim.has(`${g.id}:${f.name}`)) }))
    .filter(g => g.files.length > 1);
  const simTicked = simGroups.flatMap(g => {
    const rm = g.files.filter(f => simSel.has(`${g.id}:${f.name}`));
    if (!rm.length || rm.length >= g.files.length) return [];
    return rm.map(f => ({ g, f }));
  });
  const activeSimGroup = simGroups.find(g => g.id === simActive.groupId) || simGroups[0] || null;
  const activeSimRef = activeSimGroup?.files[0] || null;
  const activeSimCand = activeSimGroup?.files.find(f => f.name === simActive.fileName) || activeSimGroup?.files[1] || activeSimRef;

  const toggleSim = (g, f) => {
    const key = `${g.id}:${f.name}`;
    setSimActive({ groupId: g.id, fileName: f.name });
    setSimSel(prev => {
      const next = new Set(prev);
      if (next.has(key)) {
        next.delete(key);
        return next;
      }
      const already = g.files.filter(item => next.has(`${g.id}:${item.name}`)).length;
      if (already + 1 >= g.files.length) {
        setStatus('Keep at least one picture in each group.');
        return prev;
      }
      next.add(key);
      return next;
    });
  };

  // ---- Large and old
  const large = visible
    .filter(f => (!minMb || f.mb >= minMb) && (!olderDays || f.ageDays >= olderDays))
    .sort((a, b) => b.mb - a.mb);
  const largeCount = large.filter(f => largeTicked.has(f.name)).length;

  // ---- Empty folders
  const emptyLeft = SAMPLE_EMPTY.filter(p => !gone.empty.has(p));
  const emptyTicked = emptyLeft.filter(p => !emptyOff.has(p));

  const toggleIn = (setter, value) => setter(prev => {
    const next = new Set(prev);
    if (next.has(value)) next.delete(value); else next.add(value);
    return next;
  });

  const doSort = () => ask(
    `Move ${toMove.length} ${toMove.length === 1 ? 'file' : 'files'}?`,
    'They go into folders inside this one. Nothing is overwritten, and Undo last sort puts them back.',
    `Move ${toMove.length} ${toMove.length === 1 ? 'file' : 'files'}`,
    () => { setSorted(true); finish(`Moved ${toMove.length} ${toMove.length === 1 ? 'file' : 'files'}. Undo last sort puts them back.`); },
  );

  const doDupes = () => ask(
    `Send ${dupCount} ${dupCount === 1 ? 'file' : 'files'} to the Recycle Bin?`,
    `You can restore ${dupCount === 1 ? 'it' : 'them'} from the Windows Recycle Bin. At least one copy of each file stays.`,
    'Send to Recycle Bin',
    () => {
      setGone(prev => ({ ...prev, dupes: new Set([...prev.dupes, ...dupTicked.map(({ g, c }) => `${g.id}:${c.i}`)]) }));
      setBinned(prev => [
        ...prev,
        ...dupTicked.map(({ g }) => ({ name: `${g.name} (copy)`, mb: g.mb })),
        ...redlTicked.map(r => ({ name: r.name, mb: r.mb })),
      ]);
      finish(`Sent ${dupCount} ${dupCount === 1 ? 'file' : 'files'} to the Recycle Bin.`);
    },
  );

  const doSimilar = () => ask(
    `Send ${simTicked.length} ${simTicked.length === 1 ? 'picture' : 'pictures'} to the Recycle Bin?`,
    `At least one picture in each group stays. In the app, ${simTicked.length === 1 ? 'it goes' : 'they go'} to the Windows Recycle Bin.`,
    'Send to Recycle Bin',
    () => {
      setGone(prev => ({ ...prev, sim: new Set([...prev.sim, ...simTicked.map(({ g, f }) => `${g.id}:${f.name}`)]) }));
      setBinned(prev => [...prev, ...simTicked.map(({ f }) => ({ name: f.name, mb: f.mb }))]);
      setSimSel(new Set());
      finish(`Sent ${simTicked.length} ${simTicked.length === 1 ? 'picture' : 'pictures'} to the Recycle Bin.`);
    },
  );

  const doLarge = () => {
    const chosen = large.filter(f => largeTicked.has(f.name));
    ask(
      `Send ${chosen.length} ${chosen.length === 1 ? 'file' : 'files'} to the Recycle Bin?`,
      `You can restore ${chosen.length === 1 ? 'it' : 'them'} from the Windows Recycle Bin.`,
      'Send to Recycle Bin',
      () => {
        setBinned(prev => [...prev, ...chosen.map(f => ({ name: f.name, mb: f.mb }))]);
        setLargeTicked(new Set());
        finish(`Sent ${chosen.length} ${chosen.length === 1 ? 'file' : 'files'} to the Recycle Bin.`);
      },
    );
  };

  const doEmpty = () => ask(
    `Send ${emptyTicked.length} ${emptyTicked.length === 1 ? 'folder' : 'folders'} to the Recycle Bin?`,
    `Deepest folders go first. You can restore ${emptyTicked.length === 1 ? 'it' : 'them'} from the Windows Recycle Bin.`,
    'Send to Recycle Bin',
    () => {
      setGone(prev => ({ ...prev, empty: new Set([...prev.empty, ...emptyTicked]) }));
      finish(`Sent ${emptyTicked.length} empty ${emptyTicked.length === 1 ? 'folder' : 'folders'} to the Recycle Bin.`);
    },
  );

  const reset = () => {
    setFiles(SAMPLE_FILES); setCustom(false); setBinned([]); setSorted(false); setSkipSort(new Set());
    setPresetId('standard');
    setKeep({ q3: 0, drone: 0 }); setDupOff(new Set()); setRedl(new Set());
    setSimSel(new Set()); setSimActive({ groupId: 'sunset', fileName: 'IMG_4471_resized.jpg' });
    setMinMb(100); setOlderDays(30); setLargeTicked(new Set()); setEmptyOff(new Set());
    setGone({ dupes: new Set(), sim: new Set(), empty: new Set() });
    setStatus('Demo reset.');
  };

  const onPick = e => {
    const picked = Array.from(e.target.files || []).slice(0, 300);
    if (!picked.length) return;
    setFiles(picked.map(fromBrowserFile));
    setCustom(true); setSorted(false); setSkipSort(new Set()); setLargeTicked(new Set()); setBinned([]);
    setStatus(`Loaded ${picked.length} file names. Duplicates, Similar images and Empty folders keep the sample data.`);
    e.target.value = '';
  };

  const tabRefs = useRef([]);
  const tabsListRef = useRef(null);
  const [tabsOverflow, setTabsOverflow] = useState(false);

  useEffect(() => {
    const el = tabsListRef.current;
    if (!el) return undefined;
    const check = () => setTabsOverflow(el.scrollWidth - el.clientWidth - el.scrollLeft > 4);
    check();
    el.addEventListener('scroll', check, { passive: true });
    window.addEventListener('resize', check);
    return () => {
      el.removeEventListener('scroll', check);
      window.removeEventListener('resize', check);
    };
  }, []);

  const onTabKeyDown = (e, idx) => {
    let nextIdx = null;
    if (e.key === 'ArrowRight') nextIdx = (idx + 1) % TABS.length;
    else if (e.key === 'ArrowLeft') nextIdx = (idx - 1 + TABS.length) % TABS.length;
    else if (e.key === 'Home') nextIdx = 0;
    else if (e.key === 'End') nextIdx = TABS.length - 1;
    if (nextIdx === null) return;
    e.preventDefault();
    const [id] = TABS[nextIdx];
    setTab(id);
    setStatus('');
    tabRefs.current[nextIdx]?.focus();
  };

  return (
    <div className="demo">
      <div className={`demo-tabs-wrap ${tabsOverflow ? 'has-overflow' : ''}`}>
        <div ref={tabsListRef} className="demo-tabs" role="tablist" aria-label="Declutter tools">
          {TABS.map(([id, label], idx) => (
            <button
              key={id}
              ref={el => { tabRefs.current[idx] = el; }}
              id={`tab-${id}`}
              role="tab"
              type="button"
              tabIndex={tab === id ? 0 : -1}
              aria-selected={tab === id}
              aria-controls="demo-panel"
              className="demo-tab"
              onClick={() => { setTab(id); setStatus(''); }}
              onKeyDown={e => onTabKeyDown(e, idx)}
            >
              {label}
            </button>
          ))}
        </div>
      </div>

      <div className="demo-panel" id="demo-panel" role="tabpanel" aria-labelledby={`tab-${tab}`}>
        {tab === 'sort' && (
          <>
            <p className="demo-lead">
              Loose files at the top of the folder go into folders according to the active preset. Untick any file to leave it where it is.
            </p>
            <div className="demo-toolbar">
              <label className="demo-preset">
                <span>Preset</span>
                <select
                  value={presetId}
                  onChange={e => { setPresetId(e.target.value); setSorted(false); setSkipSort(new Set()); }}
                >
                  {PRESETS.map(p => <option key={p.id} value={p.id}>{p.name}</option>)}
                </select>
              </label>
              <span className="demo-preset-note">{activePreset.note}</span>
            </div>
            <ul className="demo-list">
              {rows.map(({ f, dest, stays }) => (
                <li key={f.name} className={`demo-row ${stays ? 'is-muted' : ''}`}>
                  <input
                    type="checkbox"
                    id={`s-${f.name}`}
                    disabled={!dest || sorted}
                    checked={Boolean(dest) && !skipSort.has(f.name)}
                    onChange={() => toggleSkip(f.name)}
                  />
                  <label htmlFor={`s-${f.name}`} className="mono demo-name">{f.name}</label>
                  <span className="demo-size">{formatSize(f.mb)}</span>
                  <span className="demo-dest">
                    {stays ?? (sorted && !skipSort.has(f.name) ? `Moved to ${dest}/` : `${dest}/`)}
                  </span>
                </li>
              ))}
            </ul>
            <div className="demo-actions">
              <span className="demo-selected">{toMove.length} of {movable.length} files will move</span>
              {sorted ? (
                <button type="button" className="btn btn-quiet" onClick={() => { setSorted(false); setStatus('Undid the last sort.'); }}>
                  Undo last sort
                </button>
              ) : (
                <button type="button" className="btn btn-primary" disabled={!toMove.length} onClick={doSort}>
                  Move {toMove.length} {toMove.length === 1 ? 'file' : 'files'}
                </button>
              )}
            </div>
          </>
        )}

        {tab === 'dupes' && (
          <>
            <p className="demo-lead">
              Files with identical content. The oldest copy is kept by default; choose another if you prefer. At least one copy stays.
            </p>
            {groups.length === 0 && redlShown.length === 0 && <p className="demo-empty">No duplicates left. Reset the demo to see them again.</p>}
            {groups.map(g => (
              <fieldset key={g.id} className="dupe-group">
                <legend><span className="mono">{g.name}</span> · {g.copies.length} copies · {formatSize(g.mb)} each</legend>
                {g.copies.map(c => {
                  const isKeeper = c.i === keeperOf(g);
                  const key = `${g.id}:${c.i}`;
                  return (
                    <div key={key} className="dupe-copy">
                      <input
                        type="radio"
                        name={`keep-${g.id}`}
                        id={`k-${key}`}
                        checked={isKeeper}
                        onChange={() => setKeep(prev => ({ ...prev, [g.id]: c.i }))}
                      />
                      <label htmlFor={`k-${key}`}>Keep</label>
                      <input
                        type="checkbox"
                        id={`d-${key}`}
                        disabled={isKeeper}
                        checked={!isKeeper && !dupOff.has(key)}
                        onChange={() => toggleIn(setDupOff, key)}
                        aria-label={`Send ${c.path} to the Recycle Bin`}
                      />
                      <span className="mono demo-name">{c.path}</span>
                      <span className="demo-size">{c.modified}</span>
                    </div>
                  );
                })}
              </fieldset>
            ))}
            {redlShown.length > 0 && (
              <fieldset className="dupe-group">
                <legend>Possible re-downloads · never ticked for you</legend>
                {redlShown.map(r => (
                  <div key={r.id} className="dupe-copy is-redl">
                    <input
                      type="checkbox"
                      id={`r-${r.id}`}
                      checked={redl.has(r.id)}
                      onChange={() => toggleIn(setRedl, r.id)}
                    />
                    <label htmlFor={`r-${r.id}`} className="mono demo-name">{r.name}</label>
                    <span className="demo-size">{r.note}; {r.original} stays</span>
                  </div>
                ))}
              </fieldset>
            )}
            <div className="demo-actions">
              <span className="demo-selected">{dupCount} {dupCount === 1 ? 'file' : 'files'} selected</span>
              <button type="button" className="btn btn-primary" disabled={!dupCount} onClick={doDupes}>
                Send to Recycle Bin
              </button>
            </div>
          </>
        )}

        {tab === 'similar' && (
          <>
            <p className="demo-lead">
              Optional check that groups visually alike photos such as bursts, edits and resized copies. Compare side by side; at least one picture per group stays.
            </p>
            {simGroups.length === 0 ? (
              <p className="demo-empty">No similar picture groups left. Reset the demo to see them again.</p>
            ) : (
              <div className="sim-grid">
                <div>
                  {simGroups.map(g => (
                    <fieldset key={g.id} className="dupe-group">
                      <legend>{g.label} · {g.files.length} pictures</legend>
                      {g.files.map(f => {
                        const key = `${g.id}:${f.name}`;
                        return (
                          <div key={key} className="sim-row">
                            <input
                              type="checkbox"
                              id={`sim-${key}`}
                              checked={simSel.has(key)}
                              onChange={() => toggleSim(g, f)}
                            />
                            <label
                              htmlFor={`sim-${key}`}
                              className="mono demo-name"
                              onMouseEnter={() => setSimActive({ groupId: g.id, fileName: f.name })}
                            >
                              {f.name}
                            </label>
                            <span className="demo-size">{f.dims} · {formatSize(f.mb)} · {f.tag}</span>
                          </div>
                        );
                      })}
                    </fieldset>
                  ))}
                </div>
                {activeSimGroup && (
                  <div className="sim-compare" aria-label="Simulated side-by-side preview">
                    <span className="sim-compare-head">Side-by-side comparison (placeholder swatches)</span>
                    <div className="sim-pair">
                      <div className="sim-card">
                        <span className="sim-card-role">Reference (largest)</span>
                        <div className={`sim-thumb is-${activeSimRef.tone}`}>
                          <span className="sim-thumb-label">{activeSimRef.dims}</span>
                        </div>
                        <span className="sim-card-meta">{activeSimRef.name} · {formatSize(activeSimRef.mb)}</span>
                      </div>
                      <div className="sim-card">
                        <span className="sim-card-role">Selected copy</span>
                        <div className={`sim-thumb is-${activeSimCand.tone}`}>
                          <span className="sim-thumb-label">{activeSimCand.dims}</span>
                        </div>
                        <span className="sim-card-meta">{activeSimCand.name} · {formatSize(activeSimCand.mb)}</span>
                      </div>
                    </div>
                  </div>
                )}
              </div>
            )}
            <div className="demo-actions">
              <span className="demo-selected">{simTicked.length} {simTicked.length === 1 ? 'picture' : 'pictures'} selected</span>
              <button type="button" className="btn btn-primary" disabled={!simTicked.length} onClick={doSimilar}>
                Send to Recycle Bin
              </button>
            </div>
          </>
        )}

        {tab === 'large' && (
          <>
            <p className="demo-lead">
              Big or long-untouched files. Nothing is selected for you. Both filters must match; 0 turns a filter off.
            </p>
            <div className="demo-filters">
              <label>
                Bigger than (MB)
                <input type="number" min="0" value={minMb} onChange={e => setMinMb(Math.max(0, Number(e.target.value) || 0))} />
              </label>
              <label>
                Older than (days)
                <input type="number" min="0" value={olderDays} onChange={e => setOlderDays(Math.max(0, Number(e.target.value) || 0))} />
              </label>
            </div>
            {large.length === 0 ? (
              <p className="demo-empty">Nothing matches both filters.</p>
            ) : (
              <ul className="demo-list">
                {large.map(f => {
                  const reason = leftoverReason(f);
                  return (
                    <li key={f.name} className="demo-row">
                      <input
                        type="checkbox"
                        id={`l-${f.name}`}
                        checked={largeTicked.has(f.name)}
                        onChange={() => toggleIn(setLargeTicked, f.name)}
                      />
                      <label htmlFor={`l-${f.name}`} className="mono demo-name">{f.name}</label>
                      <span className="demo-size">{formatSize(f.mb)} · {f.ageDays} days old</span>
                      <span className="demo-dest">{reason ? <span className="demo-tag">{reason}</span> : null}</span>
                    </li>
                  );
                })}
              </ul>
            )}
            <div className="demo-actions">
              <span className="demo-selected">{largeCount} {largeCount === 1 ? 'file' : 'files'} selected</span>
              <button type="button" className="btn btn-primary" disabled={!largeCount} onClick={doLarge}>
                Send to Recycle Bin
              </button>
            </div>
          </>
        )}

        {tab === 'empty' && (
          <>
            <p className="demo-lead">
              Folders with no files at any depth. desktop.ini and Thumbs.db do not count. Deepest folders go first.
            </p>
            {emptyLeft.length === 0 ? (
              <p className="demo-empty">No empty folders left.</p>
            ) : (
              <ul className="demo-list">
                {emptyLeft.map(p => (
                  <li key={p} className="demo-row is-empty-row">
                    <input type="checkbox" id={`e-${p}`} checked={!emptyOff.has(p)} onChange={() => toggleIn(setEmptyOff, p)} />
                    <label htmlFor={`e-${p}`} className="mono demo-name">{p}</label>
                  </li>
                ))}
              </ul>
            )}
            <div className="demo-actions">
              <span className="demo-selected">{emptyTicked.length} {emptyTicked.length === 1 ? 'folder' : 'folders'} selected</span>
              <button type="button" className="btn btn-primary" disabled={!emptyTicked.length} onClick={doEmpty}>
                Send to Recycle Bin
              </button>
            </div>
          </>
        )}
      </div>

      <div className="demo-foot">
        <p className="demo-status" role="status">
          {status || (binned.length || gone.dupes.size || gone.sim.size || gone.empty.size
            ? ''
            : 'Simulation in your browser. It moves no real files.')}
          {binned.length > 0 && ` Demo Recycle Bin: ${binned.length} ${binned.length === 1 ? 'item' : 'items'}, ${formatSize(binMb)}. In the app, restore items from the Windows Recycle Bin.`}
        </p>
        <div className="demo-tools">
          <label className="link-button demo-pick">
            Use names from your own files
            <input type="file" multiple onChange={onPick} />
          </label>
          <button type="button" className="link-button" onClick={reset}>Reset demo</button>
        </div>
        {custom && <p className="demo-fineprint">Your browser reads names, sizes and dates only. Nothing leaves this page.</p>}
      </div>

      <dialog ref={dialogRef} className="confirm" onClose={() => setDialog(null)} aria-labelledby="confirm-title">
        {dialog && (
          <form method="dialog">
            <h3 id="confirm-title">{dialog.title}</h3>
            <p>{dialog.body}</p>
            <div className="confirm-actions">
              <button type="button" className="btn btn-quiet" onClick={() => setDialog(null)}>Cancel</button>
              <button type="button" className="btn btn-primary" onClick={dialog.run}>{dialog.confirm}</button>
            </div>
          </form>
        )}
      </dialog>
    </div>
  );
}
