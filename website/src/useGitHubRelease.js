import { useState, useEffect } from 'react';

const REPO = 'w1tneess/declutter';
const REPO_URL = `https://github.com/${REPO}`;
// Matches release-v1.yml assets until the GitHub Releases API responds.
const LATEST_EXE = `${REPO_URL}/releases/latest/download/Declutter.exe`;
const LATEST_PORTABLE = `${REPO_URL}/releases/latest/download/Declutter-portable.zip`;
const LATEST_SUMS = `${REPO_URL}/releases/latest/download/SHA256SUMS.txt`;

export function useGitHubRelease() {
  const [data, setData] = useState({
    version: null,
    releaseDate: null,
    primaryName: 'Declutter.exe',
    primaryUrl: LATEST_EXE,
    primarySize: null,
    isInstaller: false,
    portableName: 'Declutter-portable.zip',
    portableUrl: LATEST_PORTABLE,
    portableSize: null,
    checksumsUrl: LATEST_SUMS,
    downloadCount: 0,
    notes: '',
    isLive: false,
    loading: true,
  });

  useEffect(() => {
    let mounted = true;

    async function fetchRelease() {
      try {
        const res = await fetch(`https://api.github.com/repos/${REPO}/releases/latest`);
        if (!res.ok) throw new Error('No release found or rate-limited');
        const json = await res.json();

        if (mounted && json && json.tag_name) {
          let exeAsset = null;
          let portableAsset = null;
          let sumsAsset = null;
          let totalDownloads = 0;

          if (Array.isArray(json.assets)) {
            json.assets.forEach(asset => {
              totalDownloads += asset.download_count || 0;
              const name = (asset.name || '').toLowerCase();
              if (name.includes('setup') && name.endsWith('.exe')) {
                exeAsset = asset;
              } else if (!exeAsset && name.endsWith('.exe')) {
                exeAsset = asset;
              } else if (name.includes('portable') || name.endsWith('.zip')) {
                portableAsset = asset;
              } else if (name.includes('sha256') || name.endsWith('.txt')) {
                sumsAsset = asset;
              }
            });
          }

          const formatBytes = (bytes) => {
            if (!bytes) return null;
            const mb = bytes / (1024 * 1024);
            return `${mb.toFixed(1)} MB`;
          };

          const releaseDateFormatted = json.published_at
            ? new Date(json.published_at).toLocaleDateString(undefined, {
                year: 'numeric',
                month: 'short',
                day: 'numeric',
              })
            : null;

          const primaryName = exeAsset?.name || 'Declutter.exe';
          const isInstaller = primaryName.toLowerCase().includes('setup');

          setData({
            version: json.tag_name,
            releaseDate: releaseDateFormatted,
            primaryName,
            primaryUrl: exeAsset?.browser_download_url || `${REPO_URL}/releases/download/${json.tag_name}/${primaryName}`,
            primarySize: formatBytes(exeAsset?.size),
            isInstaller,
            portableName: portableAsset?.name || 'Declutter-portable.zip',
            portableUrl: portableAsset?.browser_download_url || `${REPO_URL}/releases/download/${json.tag_name}/Declutter-portable.zip`,
            portableSize: formatBytes(portableAsset?.size),
            checksumsUrl: sumsAsset?.browser_download_url || null,
            downloadCount: totalDownloads,
            notes: json.body || 'Latest Windows release.',
            isLive: true,
            loading: false,
          });
        }
      } catch {
        if (mounted) setData(prev => ({ ...prev, loading: false }));
      }
    }

    fetchRelease();
    return () => { mounted = false; };
  }, []);

  return data;
}
