# Declutter website

The site at the project's Vercel deployment: Astro static site, one page. The root `vercel.json` builds it with
`--prefix website`; `website/vercel.json` mirrors the security headers.

## Commands
Run from `website/`:
- `npm ci`: install from the lockfile
- `npm run dev`: dev server
- `npm run lint`: oxlint (must pass)
- `npm run build`: production build into `dist/` (must pass)
- `npm run preview`: serve the built `dist/` bundle locally

## Layout
- `astro.config.mjs`: static build with external stylesheets (`inlineStylesheets: 'never'`) for strict CSP
- `src/layouts/BaseLayout.astro`: document shell, metadata, and bundled client entrypoint
- `src/pages/index.astro`: landing sections (hero, workbench, tools table, safety, screenshots, sort folders, download, FAQ)
- `src/components/`: static `.astro` UI components (`Header`, `HeroFolder`, `Workbench`, `ScreenViewer`, `AppMark`, `FluentIcon`)
- `src/scripts/`: client-side interactivity (`site.js`, `hero-folder.js`, `workbench.js`) bundled to `/assets/*.js`
- `src/lib/`: `data.js` (rules and sample sets mirrored from `crates/declutter-core`), `icons.js`, `release.js`
- `src/styles/global.css`: Fluent design tokens and layout styles, light and dark from the Windows setting
- `src/assets/screens/`: 1.0 app screenshots optimized to WebP at build time via `astro:assets`
- `public/`: `favicon.svg`, `icon.ico`, and `og-preview.png`

## Rules
See [`AGENTS.md`](AGENTS.md): what the site may claim, the banned words, no third-party hosts, one change per PR.
