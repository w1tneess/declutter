const REPO = 'w1tneess/declutter';
const REPO_URL = `https://github.com/${REPO}`;

function formatBytes(bytes) {
  if (!bytes) return null;
  const mb = bytes / (1024 * 1024);
  return `${mb.toFixed(1)} MB`;
}

/** Hydrates release version, sizes, date, and download URLs from GitHub Releases API (the only external request). */
export async function hydrateGitHubRelease() {
  try {
    const res = await fetch(`https://api.github.com/repos/${REPO}/releases/latest`);
    if (!res.ok) return;
    const json = await res.json();
    if (!json || !json.tag_name) return;

    let setupAsset = null;
    let portableAsset = null;
    if (Array.isArray(json.assets)) {
      for (const asset of json.assets) {
        const name = (asset.name || '').toLowerCase();
        if (name.includes('setup') || name.endsWith('.exe')) setupAsset = asset;
        else if (name.includes('portable') || name.endsWith('.zip')) portableAsset = asset;
      }
    }

    const version = json.tag_name;
    const setupUrl = setupAsset?.browser_download_url || `${REPO_URL}/releases/download/${version}/Declutter-Setup.exe`;
    const portableUrl = portableAsset?.browser_download_url || `${REPO_URL}/releases/download/${version}/Declutter-portable.zip`;
    const setupSize = formatBytes(setupAsset?.size);
    const portableSize = formatBytes(portableAsset?.size);
    const releaseDate = json.published_at
      ? new Date(json.published_at).toLocaleDateString(undefined, {
          year: 'numeric',
          month: 'short',
          day: 'numeric',
        })
      : null;

    document.querySelectorAll('[data-release-kicker]').forEach(el => {
      el.textContent = `Windows 10 & 11 · MIT · ${version} · Rust + Tauri`;
    });
    document.querySelectorAll('[data-release-footer]').forEach(el => {
      el.textContent = `Declutter ${version} · MIT License · © 2026 w1tneess`;
    });
    document.querySelectorAll('[data-release-date]').forEach(el => {
      if (releaseDate) el.textContent = ` Latest release: ${version} (${releaseDate}).`;
    });
    document.querySelectorAll('[data-setup-link]').forEach(el => {
      el.setAttribute('href', setupUrl);
    });
    document.querySelectorAll('[data-portable-link]').forEach(el => {
      el.setAttribute('href', portableUrl);
    });
    document.querySelectorAll('[data-setup-label]').forEach(el => {
      const base = el.getAttribute('data-setup-label') || 'Declutter-Setup.exe';
      el.textContent = setupSize ? `${base} (${setupSize})` : base;
    });
    document.querySelectorAll('[data-portable-label]').forEach(el => {
      const base = el.getAttribute('data-portable-label') || 'Declutter-portable.zip';
      el.textContent = portableSize ? `${base} (${portableSize})` : base;
    });
  } catch {
    // Keep fallback releases/latest/download/... links untouched on rate-limit or offline.
  }
}
