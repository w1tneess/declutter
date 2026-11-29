import { VERIFY_CMDS } from '../lib/data.js';
import { iconSvg } from '../lib/icons.js';
import { hydrateGitHubRelease } from '../lib/release.js';
import { initHeroFolder } from './hero-folder.js';
import { initWorkbench } from './workbench.js';

export function initSite() {
  // 1. Theme switcher (System | Light | Dark)
  let theme = 'system';
  const themeBtn = document.querySelector('[data-theme-toggle]');
  const themeLabel = document.querySelector('[data-theme-label]');
  const applyTheme = next => {
    theme = next;
    const root = document.documentElement;
    if (theme === 'light' || theme === 'dark') root.dataset.theme = theme;
    else delete root.dataset.theme;
    const name = theme === 'system' ? 'System' : theme === 'light' ? 'Light' : 'Dark';
    if (themeLabel) themeLabel.textContent = name;
    if (themeBtn) themeBtn.setAttribute('aria-label', `Color theme: ${name}. Click to switch`);
    window.dispatchEvent(new CustomEvent('declutter:theme', { detail: theme }));
  };
  if (themeBtn) {
    themeBtn.addEventListener('click', () => {
      applyTheme(theme === 'system' ? 'light' : theme === 'light' ? 'dark' : 'system');
    });
  }

  // 2. Mobile navigation menu
  const navToggle = document.querySelector('[data-nav-toggle]');
  const mobileNav = document.getElementById('mobile-nav');
  const setMenu = open => {
    if (!navToggle || !mobileNav) return;
    navToggle.setAttribute('aria-expanded', String(open));
    navToggle.setAttribute('aria-label', open ? 'Close navigation menu' : 'Open navigation menu');
    navToggle.innerHTML = iconSvg(open ? 'dismiss' : 'menu', 18);
    mobileNav.hidden = !open;
  };
  if (navToggle && mobileNav) {
    navToggle.addEventListener('click', () => setMenu(mobileNav.hidden));
    mobileNav.querySelectorAll('a').forEach(a => a.addEventListener('click', () => setMenu(false)));
    window.addEventListener('keydown', e => {
      if (e.key === 'Escape' && !mobileNav.hidden) setMenu(false);
    });
  }

  // 3. Copy download verification commands
  const copyBtn = document.querySelector('[data-copy-verify]');
  if (copyBtn) {
    copyBtn.addEventListener('click', async () => {
      try {
        await navigator.clipboard.writeText(VERIFY_CMDS);
        copyBtn.textContent = 'Copied commands';
        setTimeout(() => {
          copyBtn.textContent = 'Copy commands';
        }, 2000);
      } catch {
        copyBtn.textContent = 'Copy commands';
      }
    });
  }

  // 4. Screenshot viewer (Astro-optimized WebP assets passed via data attribute)
  const viewer = document.querySelector('[data-viewer]');
  if (viewer) {
    const screens = JSON.parse(viewer.dataset.screens || '{}');
    const order = JSON.parse(viewer.dataset.order || '[]');
    const img = viewer.querySelector('[data-sv-img]');
    const cap = viewer.querySelector('[data-sv-cap]');
    const panel = viewer.querySelector('[data-sv-panel]');
    const tabBtns = [...viewer.querySelectorAll('[data-sv-tab]')];
    const themeBtns = [...viewer.querySelectorAll('[data-sv-theme]')];

    let activeId = order[0] || 'home';
    let manualTheme = null;
    const resolveTheme = () => {
      if (manualTheme) return manualTheme;
      const sysDark = window.matchMedia('(prefers-color-scheme: dark)').matches;
      return theme === 'system' ? (sysDark ? 'dark' : 'light') : theme;
    };

    const renderViewer = () => {
      const mode = resolveTheme();
      const s = screens[activeId];
      if (!s || !img || !cap || !panel) return;
      img.src = s[mode].src;
      img.alt = s[mode].alt;
      cap.textContent = `${s.caption} Generated sample files.`;
      panel.setAttribute('aria-labelledby', `sv-tab-${activeId}`);
      tabBtns.forEach(b => {
        const on = b.getAttribute('data-sv-tab') === activeId;
        b.classList.toggle('is-on', on);
        b.setAttribute('aria-selected', String(on));
      });
      themeBtns.forEach(b => {
        const on = b.getAttribute('data-sv-theme') === mode;
        b.classList.toggle('is-on', on);
        b.setAttribute('aria-checked', String(on));
      });
    };

    tabBtns.forEach(b =>
      b.addEventListener('click', () => {
        activeId = b.getAttribute('data-sv-tab');
        renderViewer();
      }),
    );
    themeBtns.forEach(b =>
      b.addEventListener('click', () => {
        manualTheme = b.getAttribute('data-sv-theme');
        renderViewer();
      }),
    );
    window.addEventListener('declutter:theme', () => {
      if (!manualTheme) renderViewer();
    });
    renderViewer();
  }

  // 5. Interactive HeroFolder + 1.0 Workbench + Live GitHub Release lookup
  initHeroFolder(document.querySelector('[data-hero-folder]'));
  initWorkbench(document.querySelector('[data-workbench]'));
  void hydrateGitHubRelease();
}
