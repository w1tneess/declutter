import { VERIFY_CMDS } from '../lib/data.js';
import { iconSvg } from '../lib/icons.js';
import { hydrateGitHubRelease } from '../lib/release.js';
import { initHeroFolder } from './hero-folder.js';
import { initWorkbench } from './workbench.js';

export function initSite() {
  const root = document.documentElement;
  const reducedMotion = window.matchMedia('(prefers-reduced-motion: reduce)').matches;

  // 1. Theme switcher (System | Light | Dark) with single-frame transition freeze
  let theme = 'system';
  const themeBtn = document.querySelector('[data-theme-toggle]');
  const themeLabel = document.querySelector('[data-theme-label]');

  const applyTheme = (next, suppressTransitions = false) => {
    theme = next;
    if (suppressTransitions) {
      root.classList.add('is-theme-switching');
      void root.offsetHeight;
    }
    if (theme === 'light' || theme === 'dark') root.dataset.theme = theme;
    else delete root.dataset.theme;
    const name = theme === 'system' ? 'System' : theme === 'light' ? 'Light' : 'Dark';
    if (themeLabel) themeLabel.textContent = name;
    if (themeBtn) themeBtn.setAttribute('aria-label', `Color theme: ${name}. Click to switch`);
    window.dispatchEvent(new CustomEvent('declutter:theme', { detail: theme }));
    if (suppressTransitions) {
      requestAnimationFrame(() => root.classList.remove('is-theme-switching'));
    }
  };

  if (themeBtn) {
    themeBtn.addEventListener('click', () => {
      applyTheme(theme === 'system' ? 'light' : theme === 'light' ? 'dark' : 'system', true);
    });
  }

  // 2. Sticky header elevation on scroll via sentinel observer
  const siteNav = document.querySelector('[data-site-nav]');
  const sentinel = document.querySelector('[data-scroll-sentinel]');
  if (siteNav && sentinel && 'IntersectionObserver' in window) {
    const navObs = new IntersectionObserver(
      entries => {
        const entry = entries[0];
        if (!entry) return;
        siteNav.classList.toggle('is-scrolled', !entry.isIntersecting);
      },
      { threshold: 0 },
    );
    navObs.observe(sentinel);
  }

  // 3. Restrained scroll reveal choreography (opt-in when motion is allowed)
  const revealEls = [...document.querySelectorAll('[data-reveal]')];
  if (!reducedMotion && 'IntersectionObserver' in window && revealEls.length) {
    const syncVisible = () => {
      const vh = window.innerHeight || 900;
      for (const el of revealEls) {
        if (el.classList.contains('is-visible')) continue;
        const rect = el.getBoundingClientRect();
        if (rect.top <= vh + 80) {
          el.classList.remove('reveal-pending');
          el.classList.add('is-visible');
        }
      }
    };

    const revObs = new IntersectionObserver(
      entries => {
        for (const entry of entries) {
          if (!entry.isIntersecting && entry.boundingClientRect.top > window.innerHeight) continue;
          entry.target.classList.remove('reveal-pending');
          entry.target.classList.add('is-visible');
          revObs.unobserve(entry.target);
        }
      },
      { threshold: 0, rootMargin: '80px 0px 80px 0px' },
    );

    const vh = window.innerHeight || 900;
    for (const el of revealEls) {
      if (el.getBoundingClientRect().top <= vh + 40) {
        el.classList.add('is-visible');
      } else {
        el.classList.add('reveal-pending');
        revObs.observe(el);
      }
    }

    window.addEventListener('hashchange', syncVisible);
    window.addEventListener('scroll', syncVisible, { passive: true });
  } else {
    revealEls.forEach(el => el.classList.add('is-visible'));
  }

  // 4. Mobile navigation menu
  const navToggle = document.querySelector('[data-nav-toggle]');
  const mobileNav = document.getElementById('mobile-nav');
  const setMenu = open => {
    if (!navToggle || !mobileNav) return;
    navToggle.setAttribute('aria-expanded', String(open));
    navToggle.setAttribute('aria-label', open ? 'Close navigation menu' : 'Open navigation menu');
    navToggle.innerHTML = iconSvg(open ? 'dismiss' : 'menu', 18);
    mobileNav.hidden = !open;
    if (!open) navToggle.focus();
  };
  if (navToggle && mobileNav) {
    navToggle.addEventListener('click', () => setMenu(mobileNav.hidden));
    mobileNav.querySelectorAll('a').forEach(a => a.addEventListener('click', () => {
      mobileNav.hidden = true;
      navToggle.setAttribute('aria-expanded', 'false');
      navToggle.setAttribute('aria-label', 'Open navigation menu');
      navToggle.innerHTML = iconSvg('menu', 18);
    }));
    window.addEventListener('keydown', e => {
      if (e.key === 'Escape' && !mobileNav.hidden) setMenu(false);
    });
  }

  // 5. Copy download verification commands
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

  // 6. Screenshot viewer (Astro-optimized WebP assets passed via data attribute)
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

    const renderViewer = (animateSwap = false) => {
      const mode = resolveTheme();
      const s = screens[activeId];
      if (!s || !img || !cap || !panel) return;
      img.src = s[mode].src;
      img.alt = s[mode].alt;
      cap.textContent = `${s.caption} Generated sample files.`;
      panel.setAttribute('aria-labelledby', `sv-tab-${activeId}`);
      if (animateSwap && !reducedMotion && typeof img.animate === 'function') {
        img.animate(
          [{ opacity: 0.72, transform: 'translateY(4px)' }, { opacity: 1, transform: 'none' }],
          { duration: 220, easing: 'cubic-bezier(0.23, 1, 0.32, 1)' },
        );
      }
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
        const nextId = b.getAttribute('data-sv-tab');
        if (nextId !== activeId) {
          activeId = nextId;
          renderViewer(true);
        }
      }),
    );
    themeBtns.forEach(b =>
      b.addEventListener('click', () => {
        const nextMode = b.getAttribute('data-sv-theme');
        if (nextMode !== resolveTheme()) {
          manualTheme = nextMode;
          renderViewer(true);
        }
      }),
    );
    window.addEventListener('declutter:theme', () => {
      if (!manualTheme) renderViewer(false);
    });
    renderViewer(false);
  }

  // 7. Interactive HeroFolder + 1.0 Workbench + Live GitHub Release lookup
  initHeroFolder(document.querySelector('[data-hero-folder]'));
  initWorkbench(document.querySelector('[data-workbench]'));
  void hydrateGitHubRelease();
}
