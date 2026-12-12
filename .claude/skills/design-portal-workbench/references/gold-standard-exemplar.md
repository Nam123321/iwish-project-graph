# Gold-Standard Exemplar Slice — `/design-portal-workbench` & `/preview-fe` (`GP-4` Floor-Without-Ceiling)

> **Purpose:** Shows how a bespoke agent-authored `specs/design/visuals/design-system-and-portals.html` consumes `iwish-viz-runtime.js` + `iwish-ssot-bundle.js` (`window.__IWISH_FE_WORKBENCH__`), binds Light/Dark CSS custom properties 100% from `specs/brand/tokens/tokens.json` & `specs/DESIGN.md`, escapes dynamic text via `IWishVizRuntime.esc()`, and renders `shelled` vs `chromeless` portals over zero-port `file://` without any `.slot-box` debug stubs, code-viewer tab, or JS function-name handcuffs.

## Minimal Structural Slice (`specs/design/visuals/design-system-and-portals.html`)

```html
<!DOCTYPE html>
<!-- @iwish-viz-provenance: agent-v2v4 -->
<html lang="en" data-theme="dark">
<head>
  <meta charset="UTF-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1.0" />
  <title>Unified Multi-Portal FE & Design Workbench</title>
  <!-- Optional: <link rel="stylesheet" href="brand-fonts.generated.css" /> ONLY when specs/brand/assets/fonts/*.woff2 exists -->
  <script src="vendor/tailwind-play.local.js"></script>
  <script src="iwish-viz-runtime.js"></script>
  <script src="iwish-ssot-bundle.js"></script>
</head>
<body>
  <header>
    <span>Derived Visual Artifact — NOT SSOT</span>
    <nav id="portal-tabs" aria-label="Project Portals"></nav>
    <button type="button" id="theme-switch">Light / Dark</button>
  </header>

  <main id="portal-host-shell" data-screen-state="populated"></main>

  <script>
    (function initDesignWorkbench() {
      const rt = window.IWishVizRuntime || {};
      const esc = rt.esc || ((v) => String(v ?? '').replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c])));
      const bundle = window.__IWISH_FE_WORKBENCH__ || {};
      const portals = bundle.portals || [];
      const tabsEl = document.getElementById('portal-tabs');
      const stageEl = document.getElementById('portal-host-shell');

      function renderPortal(portalId) {
        const portal = portals.find((p) => p.id === portalId) || portals[0] || { id: 'app', mode: 'shelled', label: 'App' };
        if (rt.savePortalPreference) rt.savePortalPreference(portal.id);
        stageEl.dataset.activePortal = portal.id;
        stageEl.innerHTML = `<section data-portal-mode="${esc(portal.mode)}"><h2>${esc(portal.label || portal.id)}</h2></section>`;
      }

      tabsEl.innerHTML = portals
        .map((p) => `<button type="button" data-portal-id="${esc(p.id)}">${esc(p.label || p.id)}</button>`)
        .join('');
      tabsEl.addEventListener('click', (e) => {
        const btn = e.target.closest('[data-portal-id]');
        if (btn) renderPortal(btn.dataset.portalId);
      });
      document.getElementById('theme-switch').addEventListener('click', () => {
        document.documentElement.dataset.theme = document.documentElement.dataset.theme === 'dark' ? 'light' : 'dark';
      });
      renderPortal((rt.loadPortalPreference && rt.loadPortalPreference()) || (portals[0] && portals[0].id));
    })();
  </script>
</body>
</html>
```
