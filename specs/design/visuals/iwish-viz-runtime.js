/**
 * I-Wish 2.0 Visual Workbench Runtime Utility (`iwish-viz-runtime.js`)
 * Lightweight, zero-dependency browser runtime for Agent-Authored Visual Workbenches.
 * Provides:
 * 1. XSS-safe string sanitizer (`esc(value)`) for untrusted Markdown / SSOT values (`SIM-F06`)
 * 2. Optional per-story error boundary & unmount controller (`registerScreen`, `mountStoryWithBoundary`)
 * 3. Bidirectional URL Hash Router (`#portal=<id>&route=<slug>&view=<view>&pattern=<id>&lifecycle=<state>&viewport=<vp>`)
 * 4. Responsive Viewport Resizer (`375px` | `768px` | `1280px` | `1440px` | `1920px`)
 * 5. Dark / Light Theme Token Switcher (`html.dark` <-> `html.light`)
 * 6. Interactive Diagram Viewport (`DiagramViewport`: zoom, pan, trace animation, search, SVG/PNG export)
 * 7. Zero-Dep System Map Renderer (`SystemMapCanvas`: Domain Overview <-> 4-Layer Flow SVG graph + tour)
 */
(function (global) {
  "use strict";

  global.__IWISH_SCREENS__ = global.__IWISH_SCREENS__ || {};
  global.__IWISH_SCREEN_ERRORS__ = global.__IWISH_SCREEN_ERRORS__ || {};

  const IWishVizRuntime = {
    version: "2.9.0",
    VIEWPORT_PRESETS: ["375px", "768px", "1280px", "1440px", "1920px"],
    state: {
      portal: "app",
      route: "/",
      view: "preview",
      pattern: "",
      lifecycle: "populated",
      viewport: "1920px",
      theme: "dark",
      phase: 0,
    },
    listeners: [],
    _activeUnmounts: new WeakMap(),

    esc(value) {
      return String(value == null ? "" : value)
        .replace(/&/g, "&amp;")
        .replace(/</g, "&lt;")
        .replace(/>/g, "&gt;")
        .replace(/"/g, "&quot;")
        .replace(/'/g, "&#39;")
        .replace(/`/g, "&#96;");
    },

    registerScreen(storyId, screenDef) {
      const id = String(storyId || "").trim();
      if (!id || !screenDef || (typeof screenDef !== "object" && typeof screenDef !== "function")) {
        return false;
      }
      global.__IWISH_SCREENS__ = global.__IWISH_SCREENS__ || {};
      global.__IWISH_SCREENS__[id] =
        typeof screenDef === "function" ? { render: screenDef } : screenDef;
      return true;
    },

    getScreens() {
      return Object.assign({}, global.__IWISH_SCREENS__ || {});
    },

    mountStoryWithBoundary(containerEl, storyId, context) {
      const id = String(storyId || "").trim();
      if (!containerEl) {
        return { ok: false, storyId: id, error: "Missing container element" };
      }

      const prevCleanup = this._activeUnmounts.get(containerEl);
      if (typeof prevCleanup === "function") {
        try {
          prevCleanup();
        } catch (cleanupErr) {
          /* isolate cleanup error */
        }
        this._activeUnmounts.delete(containerEl);
      }

      const doc = global.document;
      const scopeEl = doc && typeof doc.createElement === "function"
        ? doc.createElement("div")
        : { attributes: {}, innerHTML: "", setAttribute(k, v) { this.attributes[k] = v; } };

      if (typeof scopeEl.setAttribute === "function") {
        scopeEl.setAttribute("data-story-scope", id);
      }
      scopeEl.className = "iwish-story-boundary";

      const loadErr = global.__IWISH_SCREEN_ERRORS__ && global.__IWISH_SCREEN_ERRORS__[id];
      const screen =
        (context && context.screen) ||
        (global.__IWISH_SCREENS__ && global.__IWISH_SCREENS__[id]) ||
        null;

      try {
        if (loadErr) {
          throw new Error(String(loadErr));
        }
        if (!screen) {
          throw new Error("No screen capsule registered for " + id);
        }

        const safeContext = Object.assign(
          {
            storyId: id,
            runtime: this,
            esc: this.esc.bind(this),
            ssot: global.__IWISH_SSOT__ || null,
          },
          context || {}
        );

        let customUnmount = null;
        if (typeof screen.mount === "function") {
          const ret = screen.mount(scopeEl, safeContext);
          if (typeof ret === "function") {
            customUnmount = ret;
          }
        } else if (typeof screen.render === "function") {
          const htmlOut = screen.render(safeContext);
          scopeEl.innerHTML = String(htmlOut == null ? "" : htmlOut);
        } else {
          throw new Error("Screen capsule " + id + " must expose mount() or render()");
        }

        const unmountFn = () => {
          try {
            if (typeof customUnmount === "function") {
              customUnmount();
            } else if (typeof screen.unmount === "function") {
              screen.unmount(scopeEl, safeContext);
            }
          } catch (e) {
            /* isolate unmount exception */
          }
        };

        this._activeUnmounts.set(containerEl, unmountFn);
        containerEl.innerHTML = "";
        if (typeof containerEl.appendChild === "function") {
          containerEl.appendChild(scopeEl);
        }
        return { ok: true, storyId: id, unmount: unmountFn };
      } catch (err) {
        const msg = err && err.message ? err.message : String(err);
        if (typeof scopeEl.setAttribute === "function") {
          scopeEl.setAttribute("data-story-error", "true");
        }
        scopeEl.innerHTML =
          '<div class="iwish-story-error-card" role="alert">' +
          "<strong>Story Screen Isolated (" + this.esc(id) + "):</strong> " +
          "<span>" + this.esc(msg) + "</span>" +
          "</div>";
        containerEl.innerHTML = "";
        if (typeof containerEl.appendChild === "function") {
          containerEl.appendChild(scopeEl);
        }
        return { ok: false, storyId: id, error: msg };
      }
    },

    savePortalPreference(portalId, projectKey) {
      if (!portalId) return false;
      try {
        if (global.localStorage) {
          const storageKey = "iwish_viz_portal_" + String(projectKey || "default");
          global.localStorage.setItem(storageKey, String(portalId));
          return true;
        }
      } catch (e) {
        return false;
      }
      return false;
    },

    loadPortalPreference(projectKey) {
      try {
        if (global.localStorage) {
          const storageKey = "iwish_viz_portal_" + String(projectKey || "default");
          const val = global.localStorage.getItem(storageKey);
          return val ? String(val) : null;
        }
      } catch (e) {
        return null;
      }
      return null;
    },

    cloneSSOT() {
      if (typeof global.__IWISH_SSOT__ !== "undefined" && global.__IWISH_SSOT__ !== null) {
        try {
          return JSON.parse(JSON.stringify(global.__IWISH_SSOT__));
        } catch (e) {
          return global.__IWISH_SSOT__;
        }
      }
      return null;
    },

    init(initialDefaults) {
      if (initialDefaults && typeof initialDefaults === "object") {
        Object.assign(this.state, initialDefaults);
      }
      const savedPortal = this.loadPortalPreference(initialDefaults && initialDefaults.projectKey);
      if (savedPortal) {
        this.state.portal = savedPortal;
      }
      this.parseHash();
      global.addEventListener("hashchange", () => {
        this.parseHash();
        this.notify();
      });
      this.applyTheme(this.state.theme);
      return this;
    },

    parseHash() {
      const raw = (global.location.hash || "").replace(/^#/, "").trim();
      if (!raw) return;
      const params = new URLSearchParams(raw);
      ["portal", "route", "view", "pattern", "lifecycle", "viewport", "theme", "story"].forEach((key) => {
        if (params.has(key)) {
          this.state[key] = params.get(key);
        }
      });
    },

    updateHash(patch) {
      if (patch && typeof patch === "object") {
        Object.assign(this.state, patch);
      }
      const params = new URLSearchParams();
      ["portal", "route", "view", "pattern", "lifecycle", "viewport", "theme"].forEach((k) => {
        if (this.state[k]) {
          params.set(k, String(this.state[k]));
        }
      });
      const nextHash = "#" + params.toString();
      if (global.location.hash !== nextHash) {
        if (global.history && global.history.replaceState) {
          global.history.replaceState(null, "", nextHash);
        } else {
          global.location.hash = nextHash;
        }
      }
      this.notify();
    },

    toggleTheme() {
      const next = this.state.theme === "dark" ? "light" : "dark";
      this.applyTheme(next);
      this.updateHash({ theme: next });
      return next;
    },

    applyTheme(theme) {
      this.state.theme = theme;
      const root = global.document && global.document.documentElement;
      if (!root) return;
      root.classList.remove("dark", "light");
      root.classList.add(theme);
      root.setAttribute("data-theme", theme);
    },

    setViewport(frameEl, widthSpec) {
      this.updateHash({ viewport: widthSpec });
      if (frameEl) {
        frameEl.style.width = widthSpec === "full" ? "100%" : widthSpec;
        frameEl.style.maxWidth = "100%";
        frameEl.setAttribute("data-viewport", widthSpec);
      }
    },

    onChange(fn) {
      if (typeof fn === "function") {
        this.listeners.push(fn);
      }
    },

    notify() {
      this.listeners.forEach((fn) => {
        try {
          fn(this.state);
        } catch (err) {
          console.error("[IWishVizRuntime] listener error:", err);
        }
      });
    },

    _ensureAtlasStyles() {
      const doc = global.document;
      if (!doc || !doc.head || doc.getElementById("iwish-system-atlas-styles")) return;
      const st = doc.createElement("style");
      st.id = "iwish-system-atlas-styles";
      st.textContent = [
        ".iw-atlas-shell {",
        "  --at-bg:#f3f3f1; --at-grid:#e1e1dc; --at-ink:20,20,20;",
        "  --at-surface:#ffffff; --at-surface-hover:#f9f9f7; --at-raise:#eeeeea;",
        "  --at-elev:rgba(255,255,255,.92); --at-hair:rgba(0,0,0,.09); --at-hair-2:rgba(0,0,0,.17);",
        "  --at-text:#141414; --at-text-2:#4f4f4f; --at-text-3:#555555;",
        "  --at-on:#141414; --at-on-text:#ffffff;",
        "  --at-ok:#0f6a44; --at-ok-bg:rgba(15,106,68,.10);",
        "  --at-warn:#8c4e05; --at-warn-bg:rgba(140,78,5,.10);",
        "  --at-err:#a32222; --at-err-bg:rgba(163,34,34,.10);",
        "  --at-shadow-card:0 1px 2px rgba(0,0,0,.05), 0 8px 20px -14px rgba(0,0,0,.18);",
        "  --at-shadow-float:0 1px 2px rgba(0,0,0,.06), 0 18px 42px -18px rgba(0,0,0,.22);",
        "  --at-k-ui:#2e6ff2; --at-k-service:#0b846d; --at-k-api:#0b846d; --at-k-worker:#8a56d6;",
        "  --at-k-data:#0c7b93; --at-k-db:#0c7b93; --at-k-feature:#b4690e; --at-k-library:#5c6670;",
        "  --at-k-config:#646a73; --at-k-infra:#c93b3b; --at-k-external:#27739a; --at-k-file:#525252;",
        "  --at-k-route:#1a8a5b; --at-k-script:#6e59a5;",
        "  --at-e-http:#3c6fe0; --at-e-data:#0e8a72; --at-e-call:#7848c9; --at-e-rpc:#4c5fd5;",
        "  --at-e-queue:#b4690e; --at-e-event:#be4b84; --at-e-config:#6b7280; --at-e-firewall:#c93b3b; --at-e-import:#68707a;",
        "  --at-sans:ui-sans-serif,-apple-system,BlinkMacSystemFont,'Segoe UI',Roboto,sans-serif;",
        "  --at-mono:ui-monospace,SFMono-Regular,Menlo,Monaco,Consolas,monospace;",
        "  position:relative; display:flex; flex-direction:column; border-radius:16px; overflow:hidden;",
        "  border:1px solid var(--at-hair, rgba(0,0,0,.09)); background:var(--at-bg, #f3f3f1); color:var(--at-text, #141414); font-family:var(--at-sans, sans-serif); font-size:12.5px;",
        "}",
        ".iw-atlas-shell.iw-at-dark {",
        "  --at-bg:var(--bg-subtle, #0B1118); --at-grid:rgba(255,255,255,.06); --at-ink:255,255,255;",
        "  --at-surface:var(--bg-card, #131B2B); --at-surface-hover:var(--bg-surface, #1E293B); --at-raise:var(--bg-surface, #1E293B);",
        "  --at-elev:rgba(19,27,43,.94); --at-hair:var(--border-color, rgba(255,255,255,.10)); --at-hair-2:var(--border-strong, rgba(255,255,255,.20));",
        "  --at-text:var(--text-main, #E5EAF2); --at-text-2:var(--text-muted, #A3A8B7); --at-text-3:#94A3B8;",
        "  --at-on:#E5EAF2; --at-on-text:#0E1420;",
        "  --at-ok:#6fd7a8; --at-ok-bg:rgba(111,215,168,.14);",
        "  --at-warn:#f0c36b; --at-warn-bg:rgba(240,195,107,.15);",
        "  --at-err:#f28b8b; --at-err-bg:rgba(242,139,139,.16);",
        "  --at-shadow-card:0 0 0 1px rgba(255,255,255,.07), 0 10px 26px -16px rgba(0,0,0,.9);",
        "  --at-shadow-float:0 0 0 1px rgba(255,255,255,.08), 0 20px 50px -22px rgba(0,0,0,.92);",
        "  --at-k-ui:#7aa7ff; --at-k-service:#6fd7a8; --at-k-api:#6fd7a8; --at-k-worker:#c09dff;",
        "  --at-k-data:#63d2b8; --at-k-db:#63d2b8; --at-k-feature:#f0c36b; --at-k-library:#a7b0ba;",
        "  --at-k-config:#9aa2ac; --at-k-infra:#f28b8b; --at-k-external:#79b8ff; --at-k-file:#b4b4b4;",
        "  --at-k-route:#6fd7a8; --at-k-script:#b49cff;",
        "  --at-e-http:#7aa7ff; --at-e-data:#63d2b8; --at-e-call:#b49cff; --at-e-rpc:#8f9bff;",
        "  --at-e-queue:#f0c36b; --at-e-event:#f19ac7; --at-e-config:#9aa2ac; --at-e-firewall:#f28b8b; --at-e-import:#9aa2ac;",
        "}",
        ".iw-atlas-shell.iw-at-fs { position:fixed !important; inset:12px; z-index:9999; border-radius:18px; height:calc(100vh - 24px) !important; }",
        ".iw-at-glass { background:var(--at-elev, rgba(255,255,255,.92)); backdrop-filter:blur(16px) saturate(1.18); -webkit-backdrop-filter:blur(16px) saturate(1.18); box-shadow:var(--at-shadow-float, 0 1px 2px rgba(0,0,0,.06)); border:1px solid var(--at-hair, rgba(0,0,0,.09)); }",
        ".iw-at-hdr { display:flex; flex-wrap:wrap; align-items:center; justify-content:space-between; gap:6px; padding:8px 12px; border-bottom:1px solid var(--at-hair, rgba(0,0,0,.09)); background:var(--at-elev, rgba(255,255,255,.92)); z-index:4; }",
        ".iw-at-hl, .iw-at-hr { display:flex; align-items:center; gap:5px; flex-wrap:wrap; min-width:0; }",
        ".iw-at-crumbs { display:flex; align-items:center; gap:2px; flex-wrap:wrap; }",
        ".iw-at-crumb { border:0; background:transparent; padding:3px 7px; border-radius:999px; cursor:pointer; color:var(--at-text-3, #6e6e6e); font-size:11.5px; font-weight:600; }",
        ".iw-at-crumb.cur { color:var(--at-text, #141414); background:rgba(var(--at-ink, 17,17,17),.08); }",
        ".iw-at-btn { height:27px; display:inline-flex; align-items:center; gap:4px; padding:0 9px; border-radius:999px; border:1px solid var(--at-hair, rgba(0,0,0,.09)); background:transparent; color:var(--at-text-2, #4f4f4f); cursor:pointer; font-size:11px; font-weight:600; white-space:nowrap; }",
        ".iw-at-btn:hover { background:rgba(var(--at-ink, 17,17,17),.07); color:var(--at-text, #141414); }",
        ".iw-at-btn.active, .iw-at-btn.primary { background:var(--at-on, #141414); color:var(--at-on-text, #ffffff); border-color:transparent; }",
        ".iw-at-btn.soft { background:rgba(var(--at-ink, 17,17,17),.06); color:var(--at-text, #141414); }",
        ".iw-at-btn.gate-ok { color:var(--at-ok, #1a8a5b); border-color:rgba(26,138,91,.35); }",
        ".iw-at-btn.gate-warn { color:var(--at-err, #c93b3b); background:var(--at-err-bg, rgba(201,59,59,.13)); border-color:rgba(201,59,59,.4); }",
        ".iw-at-search { height:27px; width:165px; border-radius:999px; border:1px solid var(--at-hair, rgba(0,0,0,.09)); background:var(--at-raise, #eeeeea); color:var(--at-text, #141414); padding:0 10px; font-size:11px; outline:none; }",
        ".iw-at-pillnum { font:700 10px var(--at-mono, monospace); padding:1px 5px; border-radius:999px; background:rgba(var(--at-ink, 17,17,17),.09); }",
        ".iw-at-hubs { display:flex; align-items:center; gap:4px; padding:5px 12px; border-bottom:1px solid var(--at-hair, rgba(0,0,0,.09)); background:rgba(var(--at-ink, 17,17,17),.02); flex-wrap:wrap; }",
        ".iw-at-story { display:flex; flex-wrap:wrap; align-items:center; justify-content:space-between; gap:8px; padding:8px 12px; border-bottom:1px solid var(--at-hair, rgba(0,0,0,.09)); background:rgba(var(--at-ink, 17,17,17),.03); }",
        ".iw-at-story-copy { flex:1; min-width:260px; display:flex; flex-direction:column; gap:3px; }",
        ".iw-at-story-head { font-weight:700; font-size:12px; color:var(--at-text, #141414); }",
        ".iw-at-story-desc { font-size:11px; color:var(--at-text-2, #4f4f4f); line-height:1.35; }",
        ".iw-at-story-trigs { display:flex; flex-wrap:wrap; gap:4px; margin-top:2px; }",
        ".iw-at-trig { font:600 10px var(--at-mono, monospace); padding:2px 7px; border-radius:999px; background:rgba(var(--at-ink, 17,17,17),.06); color:var(--at-text-2, #4f4f4f); border:1px solid var(--at-hair, rgba(0,0,0,.09)); }",
        ".iw-at-stage { position:relative; height:640px; min-height:560px; overflow:hidden; background-color:var(--at-bg, #f3f3f1); background-image:radial-gradient(var(--at-grid, #e2e2dd) 1.1px, transparent 1.1px); background-size:22px 22px; }",
        ".iw-atlas-shell.iw-at-fs .iw-at-stage { flex:1; height:auto; }",
        ".iw-at-svg { width:100%; height:100%; display:block; cursor:grab; user-select:none; touch-action:none; }",
        ".iw-at-svg.panning { cursor:grabbing; }",
        ".iw-at-zone-box { fill:rgba(var(--at-ink, 17,17,17),.024); stroke:var(--at-hair-2, rgba(0,0,0,.17)); stroke-width:1.2; stroke-dasharray:6 5; }",
        ".iw-at-zone-b .iw-at-zone-box { stroke:var(--at-err, #c93b3b); stroke-opacity:.5; fill:rgba(201,59,59,.04); }",
        ".iw-at-zone-title { font:700 10.5px var(--at-sans, sans-serif); letter-spacing:.05em; fill:var(--at-text-2, #4f4f4f); }",
        ".iw-at-zone-sub { font:500 9.5px var(--at-sans, sans-serif); fill:var(--at-text-3, #6e6e6e); }",
        ".iw-at-edge { color:var(--at-e-config, #6b7280); transition:opacity .18s ease; }",
        ".iw-at-edge.k-http { color:var(--at-e-http, #3c6fe0); } .iw-at-edge.k-data { color:var(--at-e-data, #0e8a72); }",
        ".iw-at-edge.k-call { color:var(--at-e-call, #7848c9); } .iw-at-edge.k-rpc { color:var(--at-e-rpc, #4c5fd5); }",
        ".iw-at-edge.k-queue { color:var(--at-e-queue, #b4690e); } .iw-at-edge.k-event { color:var(--at-e-event, #be4b84); }",
        ".iw-at-edge.k-firewall { color:var(--at-e-firewall, #c93b3b); } .iw-at-edge.k-import { color:var(--at-e-import, #68707a); }",
        ".iw-at-edge .trace { fill:none; stroke:currentColor; stroke-width:1.7; stroke-opacity:.56; stroke-linecap:round; stroke-linejoin:round; }",
        ".iw-at-edge .flow { fill:none; stroke:currentColor; stroke-width:2.3; stroke-dasharray:5 7; opacity:0; }",
        ".iw-at-edge.trace-on .flow { opacity:.75; animation:iwFlowDash 1.1s linear infinite; }",
        ".iw-at-edge.hl .trace { stroke-opacity:1; stroke-width:2.5; } .iw-at-edge.hl .flow { opacity:1; }",
        ".iw-at-edge .port { fill:var(--at-surface, #ffffff); stroke:currentColor; stroke-width:1.5; }",
        ".iw-at-elbl-bg { fill:var(--at-bg, #f3f3f1); fill-opacity:.94; stroke:var(--at-hair, rgba(0,0,0,.09)); stroke-width:.75; pointer-events:none; }",
        ".iw-at-elbl { font:600 9.5px var(--at-mono, monospace); fill:var(--at-text-2, #4f4f4f); text-anchor:middle; dominant-baseline:middle; pointer-events:none; }",
        ".iw-at-node.dimmed, .iw-at-edge.dimmed, .iw-at-rdim .iw-at-node:not(.hl), .iw-at-rdim .iw-at-edge:not(.hl) { opacity:.16; }",
        ".iw-at-node foreignObject { overflow:visible; }",
        ".iw-at-card { width:100%; height:100%; box-sizing:border-box; border-radius:16px; background:var(--at-surface, #ffffff); border:1px solid var(--at-hair, rgba(0,0,0,.09)); padding:10px 12px; display:flex; flex-direction:column; gap:5px; cursor:pointer; box-shadow:var(--at-shadow-card, 0 1px 2px rgba(0,0,0,.05)); transition:transform .16s ease, box-shadow .16s ease, opacity .16s ease; }",
        ".iw-at-node:hover .iw-at-card { transform:translateY(-2px); background:var(--at-surface-hover, #f9f9f7); }",
        ".iw-at-node.sel .iw-at-card, .iw-at-node.hl .iw-at-card { box-shadow:0 0 0 2px var(--at-on, #141414), var(--at-shadow-card, 0 1px 2px rgba(0,0,0,.05)); }",
        ".iw-at-node[data-lifecycle='DORMANT'] .iw-at-card { opacity:.50; border:1.5px dashed var(--at-hair-2, rgba(0,0,0,.17)); }",
        ".iw-at-card.diff-to-be { border:1.5px dashed var(--at-hair-2, rgba(0,0,0,.17)); }",
        ".iw-at-card.diff-purge { border:1.5px dashed var(--at-err, #c93b3b); }",
        ".iw-at-card.diff-hotspot { border:1.5px solid var(--at-warn, #b4690e); }",
        ".iw-at-node[data-status='CRASH_RISK'] .iw-at-card { opacity:1; box-shadow:0 0 0 2px var(--at-err, #c93b3b), var(--at-shadow-card, 0 1px 2px rgba(0,0,0,.05)); }",
        ".iw-at-chead { display:flex; align-items:center; gap:7px; min-width:0; }",
        ".iw-at-ico { width:28px; height:28px; border-radius:9px; display:inline-flex; align-items:center; justify-content:center; flex:none; color:var(--c,var(--at-k-service, #0b846d)); background:color-mix(in srgb,var(--c,var(--at-k-service, #0b846d)) 14%,transparent); }",
        ".iw-at-ico.k-ui { --c:var(--at-k-ui, #2e6ff2); } .iw-at-ico.k-service, .iw-at-ico.k-api { --c:var(--at-k-service, #0b846d); }",
        ".iw-at-ico.k-worker { --c:var(--at-k-worker, #8a56d6); } .iw-at-ico.k-data, .iw-at-ico.k-db { --c:var(--at-k-data, #0c7b93); }",
        ".iw-at-ico.k-feature { --c:var(--at-k-feature, #b4690e); } .iw-at-ico.k-library { --c:var(--at-k-library, #5c6670); }",
        ".iw-at-ico.k-config { --c:var(--at-k-config, #646a73); } .iw-at-ico.k-infra { --c:var(--at-k-infra, #c93b3b); }",
        ".iw-at-ico.k-external { --c:var(--at-k-external, #27739a); } .iw-at-ico.k-file { --c:var(--at-k-file, #525252); }",
        ".iw-at-ico.k-route { --c:var(--at-k-route, #1a8a5b); } .iw-at-ico.k-script { --c:var(--at-k-script, #6e59a5); }",
        ".iw-at-ctitle { font-size:12px; font-weight:700; letter-spacing:-.01em; color:var(--at-text, #141414); line-height:1.25; white-space:normal; display:-webkit-box; -webkit-line-clamp:2; -webkit-box-orient:vertical; overflow:hidden; flex:1; }",
        ".iw-at-csub { font-size:10.5px; color:var(--at-text-2, #4f4f4f); line-height:1.3; display:-webkit-box; -webkit-line-clamp:2; -webkit-box-orient:vertical; overflow:hidden; }",
        ".iw-at-dchip { font:700 8.8px var(--at-mono, monospace); padding:2px 6px; border-radius:999px; background:rgba(var(--at-ink, 17,17,17),.07); color:var(--at-text-2, #4f4f4f); flex:none; }",
        ".iw-at-dchip.diff-to-be, .iw-at-dchip.diff-hotspot { background:var(--at-warn-bg, rgba(180,105,14,.13)); color:var(--at-warn, #b4690e); }",
        ".iw-at-dchip.diff-purge { background:var(--at-err-bg, rgba(201,59,59,.13)); color:var(--at-err, #c93b3b); }",
        ".iw-at-tags { display:flex; gap:4px; align-items:center; flex-wrap:wrap; }",
        ".iw-at-kchip { font:600 9px var(--at-mono, monospace); padding:1px 6px; border-radius:999px; background:var(--at-raise, #eeeeea); color:var(--at-text-3, #6e6e6e); }",
        ".iw-at-lchip { font:700 9px var(--at-mono, monospace); padding:1px 6px; border-radius:999px; background:var(--at-ok-bg, rgba(26,138,91,.12)); color:var(--at-ok, #1a8a5b); }",
        ".iw-at-lchip.life-dormant { background:rgba(var(--at-ink, 17,17,17),.07); color:var(--at-text-3, #6e6e6e); }",
        ".iw-at-lchip.life-purge { background:var(--at-err-bg, rgba(201,59,59,.13)); color:var(--at-err, #c93b3b); }",
        ".iw-at-meter { display:flex; flex-direction:column; gap:3px; margin-top:1px; }",
        ".iw-at-track { height:4px; border-radius:999px; background:rgba(var(--at-ink, 17,17,17),.09); overflow:hidden; }",
        ".iw-at-fill { height:100%; border-radius:999px; background:var(--at-ok, #1a8a5b); transition:width .2s ease; }",
        ".iw-at-node[data-status='WARNING'] .iw-at-fill, .iw-at-node[data-status='BACKPRESSURE'] .iw-at-fill { background:var(--at-warn, #b4690e); }",
        ".iw-at-node[data-status='CRASH_RISK'] .iw-at-fill, .iw-at-node[data-status='PURGE'] .iw-at-fill { background:var(--at-err, #c93b3b); }",
        ".iw-at-rhorow { display:flex; justify-content:space-between; align-items:center; font:600 10px var(--at-mono, monospace); color:var(--at-text-3, #6e6e6e); }",
        ".iw-at-stchip { font:700 9px var(--at-mono, monospace); padding:1px 5px; border-radius:999px; background:var(--at-ok-bg, rgba(26,138,91,.12)); color:var(--at-ok, #1a8a5b); }",
        ".iw-at-node[data-lifecycle='DORMANT'] .iw-at-stchip { background:rgba(var(--at-ink, 17,17,17),.07); color:var(--at-text-3, #6e6e6e); }",
        ".iw-at-node[data-status='WARNING'] .iw-at-stchip, .iw-at-node[data-status='BACKPRESSURE'] .iw-at-stchip { background:var(--at-warn-bg, rgba(180,105,14,.13)); color:var(--at-warn, #b4690e); }",
        ".iw-at-node[data-status='CRASH_RISK'] .iw-at-stchip, .iw-at-node[data-status='PURGE'] .iw-at-stchip { background:var(--at-err-bg, rgba(201,59,59,.13)); color:var(--at-err, #c93b3b); }",
        ".iw-at-cfoot { margin-top:auto; display:flex; justify-content:space-between; align-items:center; gap:5px; font-size:10px; color:var(--at-text-3, #6e6e6e); }",
        ".iw-at-port { font-family:var(--at-mono, monospace); font-size:9.5px; overflow:hidden; text-overflow:ellipsis; white-space:nowrap; flex:1; min-width:0; }",
        ".iw-at-drill { padding:2px 7px; border-radius:999px; background:rgba(var(--at-ink, 17,17,17),.08); color:var(--at-text, #141414); font-weight:700; white-space:nowrap; flex:none; }",
        ".iw-at-drill:hover { background:var(--at-on, #141414); color:var(--at-on-text, #ffffff); }",
        ".iw-at-dock { position:absolute; left:12px; bottom:12px; width:min(345px, calc(100% - 24px)); border-radius:18px; padding:8px 10px; z-index:6; display:flex; flex-direction:column; gap:5px; }",
        ".iw-at-dock.minimized .iw-at-dock-body { display:none; }",
        ".iw-at-verdict { padding:6px 9px; border-radius:10px; font-size:11px; line-height:1.35; background:var(--at-ok-bg, rgba(26,138,91,.12)); color:var(--at-ok, #1a8a5b); }",
        ".iw-at-verdict[data-status='WARNING'], .iw-at-verdict[data-status='BACKPRESSURE'] { background:var(--at-warn-bg, rgba(180,105,14,.13)); color:var(--at-warn, #b4690e); }",
        ".iw-at-verdict[data-status='CRASH_RISK'] { background:var(--at-err-bg, rgba(201,59,59,.13)); color:var(--at-err, #c93b3b); }",
        ".iw-at-insp { position:absolute; top:12px; right:12px; bottom:54px; width:min(360px, calc(100% - 24px)); border-radius:18px; padding:14px; z-index:8; overflow-y:auto; display:flex; flex-direction:column; gap:10px; }",
        ".iw-at-insp[hidden] { display:none !important; }",
        ".iw-at-kv { display:flex; justify-content:space-between; gap:8px; font-size:11.5px; padding:4px 0; border-bottom:1px solid var(--at-hair, rgba(0,0,0,.09)); }",
        ".iw-at-kv span:first-child { color:var(--at-text-3, #6e6e6e); } .iw-at-kv span:last-child { font-family:var(--at-mono, monospace); text-align:right; word-break:break-word; color:var(--at-text, #141414); }",
        ".iw-at-item { padding:8px 10px; border-radius:11px; background:var(--at-raise, #eeeeea); border:1px solid var(--at-hair, rgba(0,0,0,.09)); display:flex; flex-direction:column; gap:3px; font-size:11px; }",
        ".iw-at-zoompill { position:absolute; right:12px; bottom:12px; border-radius:999px; padding:3px; display:flex; align-items:center; gap:2px; z-index:6; }",
        ".iw-at-overlay { position:absolute; left:50%; transform:translateX(-50%); bottom:12px; border-radius:18px; padding:10px 14px; z-index:7; display:flex; flex-direction:column; gap:6px; width:min(460px, calc(100% - 24px)); }",
        ".iw-at-back { position:absolute; top:12px; left:12px; z-index:7; height:30px; padding:0 11px; border-radius:999px; font-weight:600; font-size:11.5px; color:var(--at-text, #141414); display:inline-flex; align-items:center; gap:5px; }",
        ".iw-at-back[hidden], .iw-at-overlay[hidden], .iw-at-pop[hidden], .iw-at-slist[hidden] { display:none !important; }",
        ".iw-at-slist { position:absolute; top:48px; left:240px; width:330px; max-width:calc(100% - 24px); max-height:310px; overflow:auto; border-radius:14px; padding:6px; z-index:10; }",
        ".iw-at-sitem { display:flex; justify-content:space-between; align-items:center; gap:8px; padding:7px 9px; border-radius:9px; cursor:pointer; font-size:11.5px; }",
        ".iw-at-sitem:hover { background:rgba(var(--at-ink, 17,17,17),.07); }",
        ".iw-at-pop { position:absolute; top:48px; right:120px; width:240px; border-radius:14px; padding:10px 12px; z-index:10; display:flex; flex-direction:column; gap:8px; }",
      ].join("\n");
      doc.head.appendChild(st);
    },

    _ensureDiagramStyles() {
      const doc = global.document;
      if (!doc || !doc.head || doc.getElementById("iwish-diagram-viewport-styles")) return;
      const st = doc.createElement("style");
      st.id = "iwish-diagram-viewport-styles";
      st.textContent = [
        "@keyframes iwFlowDash { to { stroke-dashoffset: -28; } }",
        ".iw-vp-toolbar { display:flex; flex-wrap:wrap; align-items:center; justify-content:space-between; gap:6px; padding:8px 10px; border-bottom:1px solid var(--border-soft, rgba(148,163,184,0.28)); background:var(--bg-soft, rgba(15,23,42,0.04)); border-radius:12px 12px 0 0; }",
        ".iw-vp-btn { padding:4px 9px; font-size:11px; font-weight:700; border-radius:8px; border:1px solid var(--border-soft, rgba(148,163,184,0.35)); background:var(--bg-card, transparent); color:var(--text-main, inherit); cursor:pointer; }",
        ".iw-vp-btn.active { border-color:var(--accent-blue, #2563eb); color:var(--accent-blue, #2563eb); }",
        ".iw-vp-stage { position:relative; overflow:hidden; cursor:grab; min-height:260px; touch-action:none; }",
        ".iw-vp-stage:active { cursor:grabbing; }",
        ".iw-vp-inner { transform-origin:0 0; transition:transform 80ms ease-out; will-change:transform; }",
        ".iw-trace-active .iw-trace-edge { stroke-dasharray:7 5 !important; animation:iwFlowDash 0.9s linear infinite; }",
        "@media (prefers-reduced-motion: reduce) { .iw-trace-active .iw-trace-edge { animation:none !important; } }",
        ".iw-dimmed { opacity:0.22; transition:opacity 120ms ease; }",
      ].join("\n");
      doc.head.appendChild(st);
    },

    DiagramViewport: {
      attach(containerEl, opts) {
        const doc = global.document;
        if (!doc || !containerEl) return { ok: false };
        IWishVizRuntime._ensureDiagramStyles();
        if (containerEl._iwVpAbort && typeof containerEl._iwVpAbort.abort === "function") {
          containerEl._iwVpAbort.abort();
        }
        const ac = typeof AbortController !== "undefined" ? new AbortController() : null;
        containerEl._iwVpAbort = ac;
        const listenerOpts = ac ? { signal: ac.signal } : undefined;
        const options = opts || {};
        const svg = options.svgEl || containerEl.querySelector("svg");
        if (!svg) return { ok: false, error: "No SVG element found" };

        const prevToolbar = containerEl.querySelector(".iw-vp-toolbar");
        if (prevToolbar) prevToolbar.remove();
        let stage = containerEl.querySelector(".iw-vp-stage");
        let inner = containerEl.querySelector(".iw-vp-inner");
        if (!stage) {
          stage = doc.createElement("div");
          stage.className = "iw-vp-stage";
          inner = doc.createElement("div");
          inner.className = "iw-vp-inner";
          svg.parentNode.insertBefore(stage, svg);
          inner.appendChild(svg);
          stage.appendChild(inner);
        }

        const toolbar = doc.createElement("div");
        toolbar.className = "iw-vp-toolbar";
        const filename = String(options.exportName || "iwish-diagram").replace(/[^a-zA-Z0-9._-]+/g, "-");
        toolbar.innerHTML =
          '<div style="display:flex;flex-wrap:wrap;gap:5px;align-items:center;">' +
          '<button type="button" class="iw-vp-btn" data-testid="zoom-in" title="Zoom In">+</button>' +
          '<button type="button" class="iw-vp-btn" data-testid="zoom-out" title="Zoom Out">-</button>' +
          '<button type="button" class="iw-vp-btn" data-testid="zoom-reset" title="Fit / Reset">Fit</button>' +
          '<button type="button" class="iw-vp-btn active" data-testid="trace-toggle" title="Toggle Animated Signal Trace">Trace</button>' +
          '<span class="iw-vp-zoom-readout" style="font-size:11px;opacity:0.75;margin-left:4px;">100%</span>' +
          "</div>" +
          '<div style="display:flex;flex-wrap:wrap;gap:5px;align-items:center;">' +
          '<input type="search" class="iw-vp-btn" data-testid="diagram-search" placeholder="Search node..." style="min-width:130px;font-weight:500;" />' +
          '<button type="button" class="iw-vp-btn" data-testid="export-svg">SVG</button>' +
          '<button type="button" class="iw-vp-btn" data-testid="export-png">PNG</button>' +
          "</div>";
        stage.parentNode.insertBefore(toolbar, stage);

        let scale = 1.0;
        let panX = 0;
        let panY = 0;
        let traceOn = true;
        let dragging = false;
        let dragStartX = 0;
        let dragStartY = 0;
        stage.classList.add("iw-trace-active");

        const readout = toolbar.querySelector(".iw-vp-zoom-readout");
        const applyTransform = () => {
          inner.style.transform = "translate(" + panX + "px," + panY + "px) scale(" + scale.toFixed(2) + ")";
          if (readout) readout.textContent = Math.round(scale * 100) + "%";
        };
        applyTransform();

        const btnZoomIn = toolbar.querySelector('[data-testid="zoom-in"]');
        const btnZoomOut = toolbar.querySelector('[data-testid="zoom-out"]');
        const btnReset = toolbar.querySelector('[data-testid="zoom-reset"]');
        const btnTrace = toolbar.querySelector('[data-testid="trace-toggle"]');
        const inpSearch = toolbar.querySelector('[data-testid="diagram-search"]');
        const btnSvg = toolbar.querySelector('[data-testid="export-svg"]');
        const btnPng = toolbar.querySelector('[data-testid="export-png"]');

        btnZoomIn.addEventListener("click", () => { scale = Math.min(3.0, scale + 0.18); applyTransform(); });
        btnZoomOut.addEventListener("click", () => { scale = Math.max(0.45, scale - 0.18); applyTransform(); });
        btnReset.addEventListener("click", () => { scale = 1.0; panX = 0; panY = 0; applyTransform(); });
        btnTrace.addEventListener("click", () => {
          traceOn = !traceOn;
          btnTrace.classList.toggle("active", traceOn);
          stage.classList.toggle("iw-trace-active", traceOn);
        });

        stage.addEventListener("wheel", (ev) => {
          if (!ev.ctrlKey && !ev.metaKey && Math.abs(ev.deltaY) < 4) return;
          ev.preventDefault();
          const delta = ev.deltaY < 0 ? 0.1 : -0.1;
          scale = Math.max(0.45, Math.min(3.0, scale + delta));
          applyTransform();
        }, { passive: false });

        stage.addEventListener("pointerdown", (ev) => {
          if (ev.target && ev.target.closest && ev.target.closest("[data-node-id]")) return;
          dragging = true;
          dragStartX = ev.clientX - panX;
          dragStartY = ev.clientY - panY;
        });
        global.addEventListener("pointermove", (ev) => {
          if (!dragging) return;
          panX = ev.clientX - dragStartX;
          panY = ev.clientY - dragStartY;
          applyTransform();
        }, listenerOpts);
        global.addEventListener("pointerup", () => { dragging = false; }, listenerOpts);

        inpSearch.addEventListener("input", () => {
          const q = String(inpSearch.value || "").trim().toLowerCase();
          const curSvg = inner.querySelector("svg") || svg;
          const targets = curSvg.querySelectorAll("[data-node-id]");
          targets.forEach((el) => {
            if (!q) {
              el.classList.remove("iw-dimmed");
              return;
            }
            const txt = (el.getAttribute("data-node-id") + " " + (el.textContent || "")).toLowerCase();
            el.classList.toggle("iw-dimmed", txt.indexOf(q) === -1);
          });
        });

        const serializeSvg = () => {
          const curSvg = inner.querySelector("svg") || svg;
          const clone = curSvg.cloneNode(true);
          clone.setAttribute("xmlns", "http://www.w3.org/2000/svg");
          return new XMLSerializer().serializeToString(clone);
        };

        btnSvg.addEventListener("click", () => {
          try {
            const blob = new Blob([serializeSvg()], { type: "image/svg+xml;charset=utf-8" });
            const url = URL.createObjectURL(blob);
            const a = doc.createElement("a");
            a.href = url;
            a.download = filename + ".svg";
            a.click();
            setTimeout(() => URL.revokeObjectURL(url), 1000);
          } catch (e) {}
        });

        btnPng.addEventListener("click", () => {
          try {
            const vb = (svg.getAttribute("viewBox") || "0 0 960 420").split(/\s+/).map(Number);
            const w = (vb[2] || 960) * 2;
            const h = (vb[3] || 420) * 2;
            const svgBlob = new Blob([serializeSvg()], { type: "image/svg+xml;charset=utf-8" });
            const url = URL.createObjectURL(svgBlob);
            const img = new Image();
            img.onload = () => {
              const canvas = doc.createElement("canvas");
              canvas.width = w;
              canvas.height = h;
              const ctx = canvas.getContext("2d");
              if (ctx) {
                ctx.fillStyle = doc.documentElement.classList.contains("dark") ? "#0f172a" : "#ffffff";
                ctx.fillRect(0, 0, w, h);
                ctx.drawImage(img, 0, 0, w, h);
                canvas.toBlob((pngBlob) => {
                  if (!pngBlob) return;
                  const pUrl = URL.createObjectURL(pngBlob);
                  const a = doc.createElement("a");
                  a.href = pUrl;
                  a.download = filename + ".png";
                  a.click();
                  setTimeout(() => URL.revokeObjectURL(pUrl), 1000);
                }, "image/png");
              }
              URL.revokeObjectURL(url);
            };
            img.src = url;
          } catch (e) {}
        });

        return { ok: true, reset: () => btnReset.click() };
      },
    },

    SystemMapCanvas: {
      mount(containerEl, fpData, opts) {
        const doc = global.document;
        if (!doc || !containerEl) return { ok: false };
        const esc = IWishVizRuntime.esc.bind(IWishVizRuntime);
        const fp = fpData && typeof fpData === "object" ? fpData : {};
        const nodes = Array.isArray(fp.nodes) ? fp.nodes : [];
        const edges = Array.isArray(fp.edges) ? fp.edges : [];
        const domains = Array.isArray(fp.domains) ? fp.domains : [];
        const domainEdges = Array.isArray(fp.domain_edges) ? fp.domain_edges : [];
        const alerts = Array.isArray(fp.alerts) ? fp.alerts : [];
        const tourSteps = Array.isArray(fp.tour_steps) ? fp.tour_steps : [];
        const options = opts || {};

        let mode = domains.length ? "domains" : "layers";
        let activeDomain = "all";
        let selectedNodeId = options.selectedNodeId || "";
        let tourIdx = -1;

        const alertsByNode = {};
        alerts.forEach((a) => {
          if (!a || !a.node_id) return;
          alertsByNode[a.node_id] = alertsByNode[a.node_id] || [];
          alertsByNode[a.node_id].push(a);
        });

        const nodeById = {};
        nodes.forEach((n) => { nodeById[n.id] = n; });

        containerEl.innerHTML =
          '<div class="iw-sm-root" style="border:1px solid var(--border-soft, rgba(148,163,184,0.28));border-radius:12px;overflow:hidden;">' +
          '<div class="iw-sm-head" style="display:flex;flex-wrap:wrap;align-items:center;justify-content:space-between;gap:8px;padding:10px 12px;border-bottom:1px solid var(--border-soft, rgba(148,163,184,0.25));">' +
          '<div style="display:flex;flex-wrap:wrap;gap:6px;align-items:center;">' +
          '<button type="button" class="iw-vp-btn" data-sm-mode="domains">Domain Overview (' + domains.length + ")</button>" +
          '<button type="button" class="iw-vp-btn" data-sm-mode="layers">4-Layer Flow (UI &rarr; API &rarr; Service &rarr; DB)</button>' +
          '<select class="iw-vp-btn" data-sm-domain-select><option value="all">All Domains</option>' +
          domains.map((d) => '<option value="' + esc(d.domain) + '">' + esc(d.domain) + " (" + esc(d.node_count) + ")</option>").join("") +
          "</select>" +
          "</div>" +
          '<div style="display:flex;flex-wrap:wrap;gap:6px;align-items:center;">' +
          '<button type="button" class="iw-vp-btn" data-sm-tour="start">' + (tourSteps.length ? "Start Here Tour (" + tourSteps.length + ")" : "Tour N/A") + "</button>" +
          "</div>" +
          "</div>" +
          '<div data-sm-tour-banner style="display:none;padding:8px 12px;font-size:12px;border-bottom:1px solid var(--border-soft, rgba(148,163,184,0.25));background:var(--accent-blue-soft, rgba(37,99,235,0.08));"></div>' +
          '<div data-sm-vp-host></div>' +
          "</div>";

        const modeDomBtn = containerEl.querySelector('[data-sm-mode="domains"]');
        const modeLayerBtn = containerEl.querySelector('[data-sm-mode="layers"]');
        const domSelect = containerEl.querySelector("[data-sm-domain-select]");
        const tourBtn = containerEl.querySelector("[data-sm-tour]");
        const tourBanner = containerEl.querySelector("[data-sm-tour-banner]");
        const vpHost = containerEl.querySelector("[data-sm-vp-host]");

        const renderSvg = () => {
          modeDomBtn.classList.toggle("active", mode === "domains");
          modeLayerBtn.classList.toggle("active", mode === "layers");
          domSelect.value = activeDomain;

          let svgHtml = "";
          if (mode === "domains" && domains.length) {
            const cols = 3;
            const boxW = 240;
            const boxH = 74;
            const gapX = 70;
            const gapY = 46;
            const padX = 48;
            const padY = 36;
            const pos = {};
            const rows = Math.ceil(domains.length / cols);
            const W = padX * 2 + cols * boxW + (cols - 1) * gapX;
            const H = Math.max(300, padY * 2 + rows * boxH + (rows - 1) * gapY);

            domains.forEach((d, i) => {
              const r = Math.floor(i / cols);
              const c = i % cols;
              const x = padX + c * (boxW + gapX);
              const y = padY + r * (boxH + gapY);
              pos[d.domain] = { x, y, cx: x + boxW / 2, cy: y + boxH / 2 };
            });

            const domAlerts = {};
            alerts.forEach((a) => {
              const nd = nodeById[a.node_id];
              const dm = (nd && nd.domain) || a.layer;
              domAlerts[dm] = (domAlerts[dm] || 0) + 1;
            });

            const edgeSvg = domainEdges.slice(0, 28).map((de) => {
              const p1 = pos[de.from_domain];
              const p2 = pos[de.to_domain];
              if (!p1 || !p2) return "";
              const mx = (p1.cx + p2.cx) / 2;
              const my = (p1.cy + p2.cy) / 2 - 22;
              const strokeW = Math.min(4.2, 1.3 + Math.log2(1 + Number(de.count || 1)) * 0.55);
              return (
                '<path class="iw-trace-edge" d="M ' + p1.cx + " " + p1.cy + " Q " + mx + " " + my + " " + p2.cx + " " + p2.cy +
                '" fill="none" stroke="var(--accent-blue, #3b82f6)" stroke-opacity="0.55" stroke-width="' + strokeW.toFixed(1) +
                '" marker-end="url(#iw-arrow-blue)" />' +
                '<text x="' + mx + '" y="' + (my - 3) + '" text-anchor="middle" font-size="10" fill="var(--text-subtle, #64748b)">' +
                esc(de.count) + "</text>"
              );
            }).join("");

            const boxSvg = domains.map((d) => {
              const p = pos[d.domain];
              const ac = domAlerts[d.domain] || 0;
              return (
                '<g class="iw-dom-box" data-node-id="domain:' + esc(d.domain) + '" data-domain="' + esc(d.domain) + '" style="cursor:pointer;">' +
                '<rect x="' + p.x + '" y="' + p.y + '" width="' + boxW + '" height="' + boxH + '" rx="12" fill="var(--bg-card, #1e293b)" stroke="' +
                (ac ? "var(--accent-amber, #f59e0b)" : "var(--border-strong, #64748b)") + '" stroke-width="1.8" />' +
                '<text x="' + (p.x + 14) + '" y="' + (p.y + 28) + '" font-size="14" font-weight="800" fill="var(--text-main, #f8fafc)">' + esc(d.domain) + "</text>" +
                '<text x="' + (p.x + 14) + '" y="' + (p.y + 49) + '" font-size="11.5" fill="var(--text-muted, #94a3b8)">' + esc(d.node_count) + " nodes · Click to drill in</text>" +
                (ac ? '<rect x="' + (p.x + boxW - 58) + '" y="' + (p.y + 12) + '" width="46" height="20" rx="10" fill="var(--accent-rose, #e11d48)" />' +
                  '<text x="' + (p.x + boxW - 35) + '" y="' + (p.y + 26) + '" text-anchor="middle" font-size="10" font-weight="700" fill="#ffffff">' + ac + " alert</text>" : "") +
                "</g>"
              );
            }).join("");

            svgHtml =
              '<svg id="system-map-svg" viewBox="0 0 ' + W + " " + H + '" width="100%" style="display:block;min-height:320px;">' +
              '<defs><marker id="iw-arrow-blue" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="6" markerHeight="6" orient="auto-start-reverse"><path d="M 0 1 L 10 5 L 0 9 z" fill="var(--accent-blue, #3b82f6)" /></marker></defs>' +
              edgeSvg + boxSvg + "</svg>";
          } else {
            const layers = ["ui", "api", "service", "db"];
            const filtered = nodes.filter((n) => activeDomain === "all" || n.domain === activeDomain || n.id === selectedNodeId);
            const perLayer = {};
            const maxPerCol = 10;
            layers.forEach((ly) => {
              const arr = filtered.filter((n) => n.layer === ly);
              arr.sort((a, b) => {
                const aScore = (a.id === selectedNodeId ? 1000 : 0) + ((alertsByNode[a.id] || []).length * 100) + (a.in_degree || 0) + (a.out_degree || 0);
                const bScore = (b.id === selectedNodeId ? 1000 : 0) + ((alertsByNode[b.id] || []).length * 100) + (b.in_degree || 0) + (b.out_degree || 0);
                return bScore - aScore || a.id.localeCompare(b.id);
              });
              perLayer[ly] = arr.slice(0, maxPerCol);
            });
            const colW = 210;
            const colGap = 52;
            const padX = 28;
            const rowH = 54;
            const padY = 44;
            const maxRows = Math.max(3, ...layers.map((ly) => perLayer[ly].length));
            const W = padX * 2 + layers.length * colW + (layers.length - 1) * colGap;
            const H = padY + maxRows * rowH + 36;
            const pos = {};
            layers.forEach((ly, cIdx) => {
              const x = padX + cIdx * (colW + colGap);
              perLayer[ly].forEach((n, rIdx) => {
                const y = padY + rIdx * rowH;
                pos[n.id] = { x, y, w: colW, h: 42, cx: x + colW / 2, cy: y + 21 };
              });
            });

            const upSet = Object.create(null);
            const downSet = Object.create(null);
            edges.forEach((e) => {
              if (selectedNodeId && e.to === selectedNodeId) upSet[e.from] = true;
              if (selectedNodeId && e.from === selectedNodeId) downSet[e.to] = true;
            });

            const visibleEdges = edges.filter((e) => pos[e.from] && pos[e.to]).slice(0, 120);
            const edgeSvg = visibleEdges.map((e) => {
              const p1 = pos[e.from];
              const p2 = pos[e.to];
              const isUp = selectedNodeId && e.to === selectedNodeId;
              const isDown = selectedNodeId && e.from === selectedNodeId;
              const isHit = isUp || isDown;
              const stroke = isUp ? "var(--accent-teal, #0d9488)" : isDown ? "var(--accent-amber, #d97706)" : "var(--border-strong, #64748b)";
              const opacity = selectedNodeId ? (isHit ? "0.95" : "0.14") : "0.38";
              const sw = isHit ? "2.4" : "1.2";
              const sx = p1.x + p1.w;
              const tx = p2.x;
              const cpx = (sx + tx) / 2;
              const dPath = p1.x <= p2.x
                ? "M " + sx + " " + p1.cy + " C " + cpx + " " + p1.cy + " " + cpx + " " + p2.cy + " " + tx + " " + p2.cy
                : "M " + p1.cx + " " + p1.cy + " Q " + ((p1.cx + p2.cx) / 2) + " " + (Math.min(p1.cy, p2.cy) - 24) + " " + p2.cx + " " + p2.cy;
              return '<path class="iw-trace-edge" d="' + dPath + '" fill="none" stroke="' + stroke + '" stroke-opacity="' + opacity + '" stroke-width="' + sw + '" marker-end="url(#iw-arrow-layer)" />';
            }).join("");

            const headersSvg = layers.map((ly, idx) => {
              const hx = padX + idx * (colW + colGap) + colW / 2;
              return '<text x="' + hx + '" y="24" text-anchor="middle" font-size="12" font-weight="800" fill="var(--accent-blue, #3b82f6)">' + ly.toUpperCase() + " (" + filtered.filter((n) => n.layer === ly).length + ")</text>";
            }).join("");

            const nodeSvg = Object.keys(pos).map((nid) => {
              const n = nodeById[nid];
              const p = pos[nid];
              const al = alertsByNode[nid] || [];
              const isSel = nid === selectedNodeId;
              const isRelated = isSel || Boolean(upSet[nid]) || Boolean(downSet[nid]);
              const dim = selectedNodeId && !isRelated ? " iw-dimmed" : "";
              const dashed = n.status === "PLANNED_TO_BE" ? ' stroke-dasharray="5 3"' : "";
              const strokeCol = isSel ? "var(--accent-blue, #2563eb)" : al.length ? "var(--accent-rose, #e11d48)" : upSet[nid] ? "var(--accent-teal, #0d9488)" : downSet[nid] ? "var(--accent-amber, #d97706)" : "var(--border-soft, #64748b)";
              const lbl = String(n.label || n.id).slice(0, 26);
              return (
                '<g class="iw-fp-svg-node' + dim + '" data-node-id="' + esc(nid) + '" style="cursor:pointer;">' +
                '<rect x="' + p.x + '" y="' + p.y + '" width="' + p.w + '" height="' + p.h + '" rx="9" fill="var(--bg-card, #1e293b)" stroke="' + strokeCol + '" stroke-width="' + (isSel ? "2.4" : "1.5") + '"' + dashed + " />" +
                '<text x="' + (p.x + 10) + '" y="' + (p.y + 18) + '" font-size="11.5" font-weight="700" fill="var(--text-main, #f8fafc)">' + esc(lbl) + "</text>" +
                '<text x="' + (p.x + 10) + '" y="' + (p.y + 33) + '" font-size="9.5" fill="var(--text-muted, #94a3b8)">' + esc(n.domain || n.layer) + " · in:" + esc(n.in_degree || 0) + " out:" + esc(n.out_degree || 0) + (al.length ? " · !" + al.length : "") + "</text>" +
                "</g>"
              );
            }).join("");

            svgHtml =
              '<svg id="system-map-svg" viewBox="0 0 ' + W + " " + H + '" width="100%" style="display:block;min-height:320px;">' +
              '<defs><marker id="iw-arrow-layer" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="5" markerHeight="5" orient="auto-start-reverse"><path d="M 0 1 L 10 5 L 0 9 z" fill="var(--border-strong, #64748b)" /></marker></defs>' +
              headersSvg + edgeSvg + nodeSvg + "</svg>";
          }

          vpHost.innerHTML = svgHtml;
          IWishVizRuntime.DiagramViewport.attach(vpHost, { exportName: "iwish-system-map-" + mode });

          vpHost.querySelectorAll(".iw-dom-box").forEach((el) => {
            el.addEventListener("click", () => {
              activeDomain = el.getAttribute("data-domain") || "all";
              mode = "layers";
              renderSvg();
            });
          });
          vpHost.querySelectorAll(".iw-fp-svg-node").forEach((el) => {
            el.addEventListener("click", () => {
              const nid = el.getAttribute("data-node-id") || "";
              selectedNodeId = nid;
              renderSvg();
              if (typeof options.onSelectNode === "function" && nodeById[nid]) {
                options.onSelectNode(nodeById[nid]);
              }
            });
          });
        };

        const renderTour = () => {
          if (tourIdx < 0 || !tourSteps[tourIdx]) {
            tourBanner.style.display = "none";
            return;
          }
          const st = tourSteps[tourIdx];
          tourBanner.style.display = "flex";
          tourBanner.style.flexWrap = "wrap";
          tourBanner.style.alignItems = "center";
          tourBanner.style.justifyContent = "space-between";
          tourBanner.style.gap = "8px";
          tourBanner.innerHTML =
            '<div><strong>Step ' + esc(st.step) + "/" + esc(tourSteps.length) + ": " + esc(st.title) + "</strong> — " + esc(st.why) + "</div>" +
            '<div style="display:flex;gap:6px;">' +
            '<button type="button" class="iw-vp-btn" data-tour-nav="prev">Prev</button>' +
            '<button type="button" class="iw-vp-btn" data-tour-nav="next">' + (tourIdx + 1 < tourSteps.length ? "Next" : "Finish") + "</button>" +
            "</div>";
          selectedNodeId = st.node_id;
          activeDomain = "all";
          mode = "layers";
          renderSvg();
          if (typeof options.onSelectNode === "function" && nodeById[st.node_id]) {
            options.onSelectNode(nodeById[st.node_id]);
          }
          tourBanner.querySelector('[data-tour-nav="prev"]').addEventListener("click", () => {
            tourIdx = Math.max(0, tourIdx - 1);
            renderTour();
          });
          tourBanner.querySelector('[data-tour-nav="next"]').addEventListener("click", () => {
            tourIdx = tourIdx + 1 < tourSteps.length ? tourIdx + 1 : -1;
            renderTour();
          });
        };

        modeDomBtn.addEventListener("click", () => { mode = "domains"; renderSvg(); });
        modeLayerBtn.addEventListener("click", () => { mode = "layers"; renderSvg(); });
        domSelect.addEventListener("change", () => {
          activeDomain = domSelect.value || "all";
          mode = "layers";
          renderSvg();
        });
        tourBtn.addEventListener("click", () => {
          if (!tourSteps.length) return;
          tourIdx = tourIdx >= 0 ? -1 : 0;
          renderTour();
        });

          renderSvg();
        return {
          ok: true,
          selectNode(nid) { selectedNodeId = nid; mode = "layers"; renderSvg(); },
          setMode(m) { mode = m; renderSvg(); },
        };
      },
    },

    SystemAtlasCanvas: {
      mount(containerEl, atlasPayload, options = {}) {
        const doc = global.document;
        const root = typeof containerEl === "string" ? (doc && doc.querySelector(containerEl)) : containerEl;
        if (!doc || !root) return { ok: false, reason: "container-missing" };
        if (root._iwAtlasAbort && typeof root._iwAtlasAbort.abort === "function") {
          root._iwAtlasAbort.abort();
        }
        const mountAc = typeof AbortController !== "undefined" ? new AbortController() : null;
        root._iwAtlasAbort = mountAc;
        const lOpts = mountAc ? { signal: mountAc.signal } : undefined;

        IWishVizRuntime._ensureAtlasStyles();
        const esc = IWishVizRuntime.esc.bind(IWishVizRuntime);
        const cssEsc = (v) =>
          global.CSS && typeof global.CSS.escape === "function"
            ? global.CSS.escape(String(v))
            : String(v).replace(/[^a-zA-Z0-9_-]/g, "\\$&");
        const num = (v, fallback = 0) => {
          const n = Number(v);
          return Number.isFinite(n) ? n : fallback;
        };
        const safeHref = (rawUrl) => {
          const s = String(rawUrl || "").trim();
          if (!s || /[\u0000-\u001f\u007f]/.test(s)) return "";
          const compact = s.replace(/\s+/g, "");
          if (/^https?:\/\//i.test(compact)) return s;
          if (!/^[a-zA-Z][a-zA-Z0-9+.-]*:/.test(compact) && !compact.startsWith("//")) return s;
          return "";
        };

        const raw = atlasPayload && typeof atlasPayload === "object" ? atlasPayload : {};
        const model = raw.model && typeof raw.model === "object" ? raw.model : raw;
        const layouts = raw.layouts && typeof raw.layouts === "object" ? raw.layouts : {};
        const gates = raw.gates && typeof raw.gates === "object" ? raw.gates : {};
        const views = model.views && typeof model.views === "object" ? model.views : {};
        const nodesMeta = model.nodes_meta && typeof model.nodes_meta === "object" ? model.nodes_meta : {};
        const containersMeta = model.containers_meta && typeof model.containers_meta === "object" ? model.containers_meta : {};
        const phasing = model.phasing && typeof model.phasing === "object" ? model.phasing : null;
        const hubFacets = Array.isArray(model.hub_facets) ? model.hub_facets : [];
        const surfaceTabs = Array.isArray(model.surface_tabs) ? model.surface_tabs : [];
        const screens = Array.isArray(model.screens) ? model.screens : [];
        const flows = Array.isArray(model.flows) ? model.flows : [];
        const tour = Array.isArray(model.tour) ? model.tour : [];
        const health = model.health && typeof model.health === "object" ? model.health : { summary: { high: 0, medium: 0, low: 0 }, issues: [] };

        const viewIds = Object.keys(views);
        if (!viewIds.length) {
          root.innerHTML = '<div style="padding:14px;border:1px dashed rgba(148,163,184,0.4);border-radius:12px;font-size:12px;">System Atlas model unavailable for this project.</div>';
          return { ok: false, reason: "empty-views" };
        }

        const KIND_ICONS = {
          ui: '<rect x="3" y="4" width="18" height="14" rx="3"/><line x1="8" y1="20" x2="16" y2="20"/>',
          service: '<rect x="4" y="4" width="16" height="7" rx="2"/><rect x="4" y="13" width="16" height="7" rx="2"/><circle cx="8" cy="7.5" r="1"/><circle cx="8" cy="16.5" r="1"/>',
          api: '<rect x="4" y="4" width="16" height="7" rx="2"/><rect x="4" y="13" width="16" height="7" rx="2"/>',
          worker: '<circle cx="12" cy="12" r="4"/><path d="M12 2v3m0 14v3M2 12h3m14 0h3"/>',
          library: '<path d="M4 19.5A2.5 2.5 0 0 1 6.5 17H20"/><path d="M6.5 2H20v20H6.5A2.5 2.5 0 0 1 4 19.5v-15A2.5 2.5 0 0 1 6.5 2z"/>',
          feature: '<polygon points="12 2 19 7 19 17 12 22 5 17 5 7 12 2"/>',
          data: '<ellipse cx="12" cy="5" rx="8" ry="3"/><path d="M4 5v14c0 1.66 3.58 3 8 3s8-1.34 8-3V5"/>',
          db: '<ellipse cx="12" cy="5" rx="8" ry="3"/><path d="M4 5v14c0 1.66 3.58 3 8 3s8-1.34 8-3V5"/>',
          config: '<line x1="4" y1="7" x2="20" y2="7"/><circle cx="9" cy="7" r="2"/><line x1="4" y1="17" x2="20" y2="17"/><circle cx="15" cy="17" r="2"/>',
          infra: '<rect x="3" y="11" width="18" height="10" rx="2"/><path d="M7 11V7a5 5 0 0 1 10 0v4"/>',
          external: '<circle cx="12" cy="12" r="9"/><line x1="3" y1="12" x2="21" y2="12"/><path d="M12 3a13 13 0 0 1 0 18"/>',
          file: '<path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z"/><polyline points="14 2 14 8 20 8"/>',
          route: '<polyline points="16 18 22 12 16 6"/><polyline points="8 6 2 12 8 18"/>',
          script: '<polyline points="4 17 10 11 4 5"/><line x1="12" y1="19" x2="20" y2="19"/>',
        };

        const profileKeys = phasing && phasing.profiles ? Object.keys(phasing.profiles) : [];
        const initViewReq = options.defaultView && views[options.defaultView] ? options.defaultView : (views[model.initial_view] ? model.initial_view : viewIds[0]);
        const actsList = phasing && Array.isArray(phasing.stress_acts) ? phasing.stress_acts : [];
        const detectHostDark = () => {
          const de = doc.documentElement;
          return de.classList.contains("dark") || de.getAttribute("data-theme") === "dark";
        };

        const st = {
          viewId: initViewReq,
          hub: "all",
          selectedId: (options && options.selectedId) || null,
          plainWords: false,
          diffOnly: false,
          routeProbe: false,
          routeStart: null,
          traceOn: (options && options.traceOn !== undefined) ? Boolean(options.traceOn) : false,
          actIdx: 0,
          phase: (phasing && phasing.default_phase) || profileKeys[0] || "",
          rps: phasing && typeof phasing.default_rps === "number" ? phasing.default_rps : 140,
          vectors: phasing && typeof phasing.default_vectors === "number" ? phasing.default_vectors : 250000,
          tx: 0,
          ty: 0,
          scale: 1,
          themeOverride: null,
          tourIdx: -1,
          flowId: null,
          flowStep: 0,
          dockMin: false,
        };

        const smoothPath = (pts) => {
          if (!pts || !pts.length) return "";
          if (pts.length <= 2) return pts.map((p, i) => (i === 0 ? "M" : "L") + num(p.x) + "," + num(p.y)).join("");
          const out = ["M" + num(pts[0].x) + "," + num(pts[0].y)];
          for (let i = 1; i < pts.length - 1; i++) {
            const a = pts[i - 1], b = pts[i], c = pts[i + 1];
            const d1 = Math.hypot(num(b.x) - num(a.x), num(b.y) - num(a.y)) || 1;
            const d2 = Math.hypot(num(c.x) - num(b.x), num(c.y) - num(b.y)) || 1;
            const r = Math.min(10, d1 / 2, d2 / 2);
            const p1x = num(b.x) + ((num(a.x) - num(b.x)) * r) / d1;
            const p1y = num(b.y) + ((num(a.y) - num(b.y)) * r) / d1;
            const p2x = num(b.x) + ((num(c.x) - num(b.x)) * r) / d2;
            const p2y = num(b.y) + ((num(c.y) - num(b.y)) * r) / d2;
            out.push("L" + p1x.toFixed(1) + "," + p1y.toFixed(1) + "Q" + num(b.x) + "," + num(b.y) + " " + p2x.toFixed(1) + "," + p2y.toFixed(1));
          }
          const last = pts[pts.length - 1];
          out.push("L" + num(last.x) + "," + num(last.y));
          return out.join("");
        };

        const edgeLabelPos = (pts) => {
          if (!pts || !pts.length) return { x: 0, y: 0 };
          if (pts.length === 1) return { x: num(pts[0].x), y: num(pts[0].y) - 10 };
          let bestLen = -1;
          let best = { x: (num(pts[0].x) + num(pts[pts.length - 1].x)) / 2, y: (num(pts[0].y) + num(pts[pts.length - 1].y)) / 2 };
          const pairs = pts.length >= 4 ? pts.slice(1, -2).map((a, idx) => [a, pts[idx + 2]]) : pts.slice(0, -1).map((a, idx) => [a, pts[idx + 1]]);
          pairs.forEach(([a, b]) => {
            const len = Math.hypot(num(b.x) - num(a.x), num(b.y) - num(a.y));
            if (len > bestLen) {
              bestLen = len;
              best = { x: (num(a.x) + num(b.x)) / 2, y: (num(a.y) + num(b.y)) / 2 };
            }
          });
          return { x: best.x, y: best.y - 6 };
        };

        const evalNodeLoad = (nm, tiersCache) => {
          if (!phasing || !phasing.profiles) return { life: "ACTIVE", state: "HEALTHY", rho: null };
          const prof = phasing.profiles[st.phase] || Object.values(phasing.profiles)[0] || {};
          const caps = prof.capacities || prof.caps || {};
          const actList = Array.isArray(nm.active_phases) ? nm.active_phases : [];
          let life = nm.diff === "purge" ? "PURGE" : (actList.length && st.phase && actList.indexOf(st.phase) === -1 ? "DORMANT" : "ACTIVE");
          const ceiling = num(prof.vector_ceiling, 500000);
          const vecCfgEntry = Object.entries(caps).find(([, cfg]) => cfg && (cfg.vector_cluster || num(cfg.c, -1) === 0));
          const vecTid = vecCfgEntry ? vecCfgEntry[0] : "";
          const vecCfg = vecCfgEntry ? vecCfgEntry[1] : null;
          const vecClusterOn = Boolean(vecCfg && num(vecCfg.c, 0) > 0) && st.vectors > 3000000;
          const vecP95 = vecClusterOn ? (42 + (st.vectors / 1e7) * 35) : (st.vectors <= ceiling ? 22 + (st.vectors / Math.max(ceiling, 1)) * 65 : 180 + ((st.vectors - ceiling) / 500000) * 110);
          const vecCrash = st.vectors > 3000000 && vecP95 > 200 && !vecClusterOn;
          const spill = st.vectors > ceiling && !vecClusterOn;
          const th = prof.thresholds || { warning: 0.75, backpressure: 0.80, crash: 0.95 };
          const classify = (r) => r >= num(th.crash, 0.95) ? "CRASH_RISK" : r >= num(th.backpressure, 0.80) ? "BACKPRESSURE" : r >= num(th.warning, 0.75) ? "WARNING" : "HEALTHY";

          if (vecTid && nm.ll_tier === vecTid && !vecClusterOn && !vecCrash) life = "DORMANT";
          if (life !== "ACTIVE" || !nm.ll_tier) {
            return { life, state: life === "PURGE" ? "PURGE" : life === "DORMANT" ? "DORMANT" : "HEALTHY", rho: null, vecP95, vecCrash, prof };
          }
          const cap = caps[nm.ll_tier];
          if (!cap) return { life, state: "HEALTHY", rho: null, vecP95, vecCrash, prof };
          let rho;
          if (nm.ll_tier === vecTid || cap.vector_cluster) {
            rho = vecClusterOn ? ((st.rps * num(cap.mult, 0.35) * num(cap.w, 0.022)) / Math.max(1, num(cap.c, 1))) : (vecCrash ? 0.96 : 0);
          } else {
            let w = num(cap.w, 0.02);
            if (cap.vector_spill_sensitive || nm.ll_tier === "pgbouncer" || nm.ll_tier === "pg18_primary") {
              const vr = Math.min(st.vectors / Math.max(ceiling, 1), 2.5);
              const sp = spill ? 0.45 * (st.vectors - ceiling) / 500000 : 0;
              w = w * (1 + 0.28 * Math.min(vr, 1.2) + sp);
            }
            rho = (st.rps * num(cap.mult, 1) * w) / Math.max(1, num(cap.c, 1));
            if ((cap.vector_spill_sensitive || nm.ll_tier === "pg18_primary") && vecCrash) rho = Math.max(rho, 0.98);
          }
          rho = Math.round(rho * 1000) / 1000;
          if (tiersCache) tiersCache[nm.ll_tier] = Math.max(tiersCache[nm.ll_tier] || 0, rho);
          return { life, state: classify(rho), rho, vecP95, vecCrash, prof };
        };

        const computeOverallMetrics = () => {
          if (!phasing || !phasing.profiles) return { peakRho: 0, vecP95: 0, overall: "HEALTHY", prof: {} };
          const prof = phasing.profiles[st.phase] || Object.values(phasing.profiles)[0] || {};
          const caps = prof.capacities || prof.caps || {};
          let peakRho = 0;
          let vecP95 = 42;
          let vecCrash = false;
          const th = prof.thresholds || { warning: 0.75, backpressure: 0.80, crash: 0.95 };
          const classify = (r) => r >= num(th.crash, 0.95) ? "CRASH_RISK" : r >= num(th.backpressure, 0.80) ? "BACKPRESSURE" : r >= num(th.warning, 0.75) ? "WARNING" : "HEALTHY";
          Object.entries(caps).forEach(([tid, cfg]) => {
            const res = evalNodeLoad({ ll_tier: tid, active_phases: [st.phase] });
            vecP95 = res.vecP95 || vecP95;
            vecCrash = vecCrash || Boolean(res.vecCrash);
            if (res.rho !== null && res.rho > peakRho) peakRho = res.rho;
          });
          const overall = vecCrash ? "CRASH_RISK" : classify(peakRho);
          return { peakRho: Math.round(peakRho * 1000) / 1000, vecP95: Math.round(vecP95), vecCrash, overall, prof };
        };

        const findViewContainingNode = (nid) => {
          for (const [vid, vw] of Object.entries(views)) {
            if ((vw.rooms || []).some((r) => r.id === nid)) return vid;
          }
          return st.viewId;
        };

        const gateKeys = Object.keys(gates);
        const allGatesOk = gateKeys.length ? gateKeys.every((k) => gates[k] && gates[k].passed) : true;
        const gateIssues = gateKeys.reduce((acc, k) => acc + num(gates[k] && gates[k].card_card_overlaps, 0) + num(gates[k] && gates[k].foreign_corridor_hits, 0), 0);

        root.innerHTML = "";
        const shell = doc.createElement("div");
        shell.className = "iw-atlas-shell";
        const syncThemeClass = () => {
          const isDark = st.themeOverride !== null ? st.themeOverride === "dark" : detectHostDark();
          shell.classList.toggle("iw-at-dark", isDark);
        };
        syncThemeClass();

        if (typeof MutationObserver !== "undefined" && doc.documentElement) {
          const mo = new MutationObserver(() => syncThemeClass());
          mo.observe(doc.documentElement, { attributes: true, attributeFilter: ["class", "data-theme"] });
          if (mountAc) mountAc.signal.addEventListener("abort", () => mo.disconnect());
        }

        const hdr = doc.createElement("header");
        hdr.className = "iw-at-hdr";
        const hubsEl = doc.createElement("nav");
        hubsEl.className = "iw-at-hubs";
        const storyEl = doc.createElement("section");
        storyEl.className = "iw-at-story";
        const stage = doc.createElement("div");
        stage.className = "iw-at-stage";
        if (options && Number(options.height) > 0) {
          const hPx = Math.max(240, Math.round(Number(options.height)));
          stage.style.height = hPx + "px";
          stage.style.minHeight = hPx + "px";
        }
        const svg = doc.createElementNS("http://www.w3.org/2000/svg", "svg");
        const preferredSvgId = (options && options.svgId) || (!doc.getElementById("system-atlas-svg") ? "system-atlas-svg" : "");
        if (preferredSvgId) svg.setAttribute("id", preferredSvgId);
        svg.setAttribute("class", "iw-at-svg");
        svg.setAttribute("data-atlas-svg", "1");
        const dockEl = doc.createElement("aside");
        dockEl.className = "iw-at-dock iw-at-glass";
        const inspEl = doc.createElement("aside");
        inspEl.className = "iw-at-insp iw-at-glass";
        inspEl.setAttribute("hidden", "hidden");
        const overlayEl = doc.createElement("div");
        overlayEl.className = "iw-at-overlay iw-at-glass";
        overlayEl.setAttribute("hidden", "hidden");
        const searchListEl = doc.createElement("div");
        searchListEl.className = "iw-at-slist iw-at-glass";
        searchListEl.setAttribute("hidden", "hidden");
        const popEl = doc.createElement("div");
        popEl.className = "iw-at-pop iw-at-glass";
        popEl.setAttribute("hidden", "hidden");
        const zoomPill = doc.createElement("div");
        zoomPill.className = "iw-at-zoompill iw-at-glass";
        zoomPill.setAttribute("title", "Pinch or Ctrl+Scroll to zoom · Drag to pan · Esc Back");
        const backBtn = doc.createElement("button");
        backBtn.type = "button";
        backBtn.className = "iw-at-btn iw-at-glass iw-at-back";
        backBtn.setAttribute("data-at-back", "1");
        backBtn.setAttribute("hidden", "hidden");

        stage.appendChild(svg);
        stage.appendChild(backBtn);
        stage.appendChild(dockEl);
        stage.appendChild(inspEl);
        stage.appendChild(overlayEl);
        stage.appendChild(zoomPill);
        shell.appendChild(hdr);
        shell.appendChild(hubsEl);
        shell.appendChild(storyEl);
        shell.appendChild(stage);
        shell.appendChild(searchListEl);
        shell.appendChild(popEl);
        root.appendChild(shell);

        const applyTransform = () => {
          const vp = svg.querySelector("#at-viewport");
          if (vp) vp.setAttribute("transform", "translate(" + st.tx.toFixed(1) + "," + st.ty.toFixed(1) + ") scale(" + st.scale.toFixed(3) + ")");
          const zTxt = zoomPill.querySelector("[data-at-zval]");
          if (zTxt) zTxt.textContent = Math.round(st.scale * 100) + "%";
        };

        const ensureLayout = (vid) => {
          if (layouts[vid]) return layouts[vid];
          const vw = views[vid];
          if (!vw) return null;
          const rooms = Array.isArray(vw.rooms) ? vw.rooms : [];
          const byCol = Object.create(null);
          rooms.forEach((r, idx) => {
            const col = Number.isFinite(Number(r.tier_hint)) ? Math.max(0, Number(r.tier_hint)) : Math.floor(idx / 3);
            if (!byCol[col]) byCol[col] = [];
            byCol[col].push(r);
          });
          const cols = Object.keys(byCol).map(Number).sort((a, b) => a - b);
          const gridCols = [];
          cols.forEach((c) => {
            const list = byCol[c] || [];
            for (let i = 0; i < list.length; i += 2) {
              gridCols.push(list.slice(i, i + 2));
            }
          });
          const laidRooms = [];
          const posById = Object.create(null);
          let maxRows = 1;
          gridCols.forEach((list, ci) => {
            maxRows = Math.max(maxRows, list.length);
            list.forEach((r, ri) => {
              const x = 44 + ci * 292, y = 40 + ri * 174, w = 254, h = 146;
              laidRooms.push({ id: r.id, x, y, width: w, height: h });
              posById[r.id] = { x, y, w, h };
            });
          });
          const laidEdges = (vw.edges || []).map((e) => {
            const a = posById[e.source], b = posById[e.target];
            if (!a || !b) return null;
            const p0 = { x: a.x + a.w, y: a.y + a.h / 2 };
            const p1 = { x: b.x, y: b.y + b.h / 2 };
            const mx = Math.round((p0.x + p1.x) / 2);
            return { id: e.id, source: e.source, target: e.target, points: [p0, { x: mx, y: p0.y }, { x: mx, y: p1.y }, p1] };
          }).filter(Boolean);
          const layObj = {
            width: Math.max(620, 88 + Math.max(1, gridCols.length) * 292 - 38),
            height: Math.max(380, 84 + maxRows * 174 - 28),
            containers: [],
            rooms: laidRooms,
            edges: laidEdges,
          };
          layouts[vid] = layObj;
          return layObj;
        };

        const fitView = () => {
          const lay = ensureLayout(st.viewId);
          if (!lay) return;
          const sw = stage.clientWidth || 1040;
          const sh = stage.clientHeight || 640;
          const lw = Math.max(400, num(lay.width, 1000));
          const lh = Math.max(260, num(lay.height, 560));
          const hasParent = Boolean(views[st.viewId] && views[st.viewId].parent && views[views[st.viewId].parent]);
          const padTop = hasParent ? 48 : 14;
          const padRight = !inspEl.hasAttribute("hidden") ? 376 : 24;
          const padBottom = dockEl.style.display !== "none" ? (st.dockMin ? 52 : 165) : 26;
          const scale = Math.max(0.32, Math.min(1.0, Math.min((sw - padRight - 24) / lw, (sh - padTop - padBottom - 16) / lh)));
          st.scale = scale;
          st.tx = Math.max(16, (sw - padRight - lw * scale) / 2);
          st.ty = Math.max(padTop, (sh - padBottom - lh * scale) / 2);
          applyTransform();
        };

        const notifyLoad = () => {
          if (typeof options.onLoadChange === "function") {
            const m = computeOverallMetrics();
            options.onLoadChange({ phase: st.phase, rps: st.rps, vectors: st.vectors, peakRho: m.peakRho, vecP95: m.vecP95, overallStatus: m.overall });
          }
        };

        const openInspector = (html) => {
          const wasHidden = inspEl.hasAttribute("hidden");
          inspEl.innerHTML =
            '<div style="display:flex;justify-content:space-between;align-items:center;"><span style="font-size:10px;font-weight:700;letter-spacing:.06em;color:var(--at-text-3, #6e6e6e);">INSPECTOR</span>' +
            '<button type="button" class="iw-at-btn" data-at-close-insp="1">Close</button></div>' + html;
          inspEl.removeAttribute("hidden");
          if (wasHidden) fitView();
          const cl = inspEl.querySelector("[data-at-close-insp]");
          if (cl) cl.addEventListener("click", () => { inspEl.setAttribute("hidden", "hidden"); fitView(); });
        };

        const showNodeDetail = (nid) => {
          const rm = nodesMeta[nid];
          if (!rm) return;
          st.selectedId = nid;
          svg.querySelectorAll(".iw-at-node.sel").forEach((n) => n.classList.remove("sel"));
          const domN = svg.querySelector('.iw-at-node[data-atlas-node="' + cssEsc(nid) + '"]');
          if (domN) domN.classList.add("sel");

          const ev = evalNodeLoad(rm);
          const title = st.plainWords ? (rm.plain_title || rm.title || nid) : (rm.title || nid);
          const sub = st.plainWords ? (rm.plain_subtitle || rm.subtitle || "") : (rm.subtitle || "");
          let html = '<div><h3 style="margin:0 0 3px;font-size:15px;">' + esc(title) + '</h3><div style="font-size:11.5px;color:var(--at-text-2, #4f4f4f);">' + esc(sub) + "</div></div>";
          if (rm.child_view_id && views[rm.child_view_id]) {
            html += '<button type="button" class="iw-at-btn primary" style="width:100%;justify-content:center;" data-atlas-drill="' + esc(rm.child_view_id) + '">Open inside room (' + esc(rm.child_count || 0) + " " + esc(rm.child_unit || "items") + ") ›</button>";
          }
          html += '<div style="display:flex;flex-direction:column;gap:2px;"><h4 style="margin:6px 0 3px;font-size:10px;text-transform:uppercase;color:var(--at-text-3, #6e6e6e);letter-spacing:.06em;">Telemetry &amp; Contract</h4>';
          html += '<div class="iw-at-kv"><span>Kind</span><span>' + esc(st.plainWords ? (rm.plain_kind || rm.kind) : (rm.kind || "")) + "</span></div>";
          html += '<div class="iw-at-kv"><span>Status</span><span>' + esc(ev.life + (ev.rho !== null ? " · rho=" + ev.rho + " (" + ev.state + ")" : "")) + "</span></div>";
          if (rm.port) html += '<div class="iw-at-kv"><span>Port / Items</span><span>' + esc(rm.port) + "</span></div>";
          if (rm.slo) html += '<div class="iw-at-kv"><span>SLO / Spec</span><span>' + esc(rm.slo) + "</span></div>";
          if (Array.isArray(rm.hub_tags) && rm.hub_tags.length) html += '<div class="iw-at-kv"><span>Hub Facets</span><span>' + esc(rm.hub_tags.join(", ")) + "</span></div>";
          html += "</div>";
          if (rm.deep_dive) {
            const href = safeHref(rm.deep_dive.href || rm.deep_dive.path || "");
            const lbl = rm.deep_dive.label || rm.deep_dive.title || "Deep-Dive Diagram";
            if (href) {
              html += '<a class="iw-at-btn soft" style="justify-content:center;text-decoration:none;" href="' + esc(href) + '" target="_blank" rel="noopener noreferrer">' + esc(lbl) + " ↗</a>";
            }
          }
          if (Array.isArray(rm.files) && rm.files.length) {
            html += '<div><h4 style="margin:6px 0 4px;font-size:10px;text-transform:uppercase;color:var(--at-text-3, #6e6e6e);">Files (' + esc(rm.files.length) + ")</h4>";
            rm.files.slice(0, 8).forEach((f) => {
              html += '<div class="iw-at-item" style="margin-bottom:5px;"><strong>' + esc(f.name || f.path) + "</strong><code>" + esc(f.path) + "</code><span>" + esc(f.description || "") + "</span></div>";
            });
            html += "</div>";
          }
          if (Array.isArray(rm.routes) && rm.routes.length) {
            html += '<div><h4 style="margin:6px 0 4px;font-size:10px;text-transform:uppercase;color:var(--at-text-3, #6e6e6e);">Endpoints (' + esc(rm.routes.length) + ")</h4>";
            rm.routes.slice(0, 8).forEach((r) => {
              const sig = r.sig || (String(r.method || "GET") + " " + String(r.path || "/"));
              html += '<div class="iw-at-item" style="margin-bottom:5px;"><strong>' + esc(sig) + "</strong><code>access: " + esc(r.access || "unspecified") + "</code><span>" + esc(r.description || "") + "</span></div>";
            });
            html += "</div>";
          }
          openInspector(html);
          const db = inspEl.querySelector("[data-atlas-drill]");
          if (db) {
            db.addEventListener("click", () => switchView(db.getAttribute("data-atlas-drill")));
          }
        };

        const runRouteProbe = (src, dst) => {
          const lay = layouts[st.viewId];
          if (!lay) return;
          const adj = Object.create(null);
          (lay.edges || []).forEach((e) => {
            adj[e.source] = adj[e.source] || [];
            adj[e.target] = adj[e.target] || [];
            adj[e.source].push({ to: e.target, eid: e.id });
            adj[e.target].push({ to: e.source, eid: e.id });
          });
          const q = [{ id: src, nodes: [src], edges: [] }];
          const seen = new Set([src]);
          let found = null;
          while (q.length) {
            const cur = q.shift();
            if (cur.id === dst) { found = cur; break; }
            (adj[cur.id] || []).forEach((nx) => {
              if (!seen.has(nx.to)) {
                seen.add(nx.to);
                q.push({ id: nx.to, nodes: cur.nodes.concat(nx.to), edges: cur.edges.concat(nx.eid) });
              }
            });
          }
          svg.querySelectorAll(".iw-at-node.hl, .iw-at-edge.hl").forEach((el) => el.classList.remove("hl"));
          if (!found) {
            svg.classList.remove("iw-at-rdim");
            openInspector('<h3 style="margin:0;">No Route Path</h3><p style="font-size:11.5px;color:var(--at-text-2, #4f4f4f);">No connected path between <code>' + esc(src) + "</code> and <code>" + esc(dst) + "</code>.</p>");
            return;
          }
          svg.classList.add("iw-at-rdim");
          found.nodes.forEach((nid) => { const n = svg.querySelector('.iw-at-node[data-atlas-node="' + cssEsc(nid) + '"]'); if (n) n.classList.add("hl"); });
          found.edges.forEach((eid) => { const e = svg.querySelector('.iw-at-edge[data-edge-id="' + cssEsc(eid) + '"]'); if (e) e.classList.add("hl"); });
          openInspector('<h3 style="margin:0;">Route Probe (' + esc(found.edges.length) + ' hops)</h3><div class="iw-at-item"><strong>' + esc(src) + " ↔ " + esc(dst) + "</strong><code>" + esc(found.nodes.join(" -> ")) + "</code></div>");
        };

        const renderHeaderAndBars = () => {
          const chain = [];
          let cur = st.viewId;
          while (cur && views[cur]) {
            chain.unshift({ id: cur, label: views[cur].title || cur });
            cur = views[cur].parent;
          }
          const curVw = views[st.viewId] || {};
          const parVw = curVw.parent && views[curVw.parent] ? views[curVw.parent] : null;
          if (parVw) {
            backBtn.innerHTML =
              '<svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><polyline points="15 18 9 12 15 6"/></svg>' +
              "<span>Back · " + esc(String(parVw.title || curVw.parent).slice(0, 24)) + "</span>";
            backBtn.removeAttribute("hidden");
          } else {
            backBtn.setAttribute("hidden", "hidden");
          }
          const tabs = options.showSurfaceTabs === false
            ? []
            : (surfaceTabs.length ? surfaceTabs : viewIds.slice(0, 3).map((vid) => ({ label: views[vid].title || vid, view_id: vid })));
          const curTop = st.viewId.startsWith("rt_") ? "rt_overview" : "fp_overview";
          const tabBtns = tabs.map((t) => {
            const act = t.view_id === st.viewId || t.view_id === curTop;
            return '<button type="button" class="iw-at-btn ' + (act ? "primary" : "soft") + '" data-atlas-tab="' + esc(t.view_id) + '">' + esc(t.label || t.view_id) + "</button>";
          }).join("");
          const crumbHtml = chain.map((c, idx) =>
            (idx > 0 ? '<span style="color:var(--at-text-3, #6e6e6e);">/</span>' : "") +
            '<button type="button" class="iw-at-crumb ' + (idx === chain.length - 1 ? "cur" : "") + '" data-at-crumb="' + esc(c.id) + '">' + esc(String(c.label).slice(0, 42)) + "</button>"
          ).join("");
          const isDark = st.themeOverride !== null ? st.themeOverride === "dark" : detectHostDark();
          hdr.innerHTML =
            '<div class="iw-at-hl">' + tabBtns + '<nav class="iw-at-crumbs">' + crumbHtml + "</nav></div>" +
            '<div class="iw-at-hr">' +
            '<input type="search" class="iw-at-search" data-at-search="1" placeholder="Search rooms, files..." value="">' +
            (tour.length ? '<button type="button" class="iw-at-btn soft" data-at-tour="1">Start here</button>' : "") +
            (screens.length ? '<button type="button" class="iw-at-btn" data-at-screens="1">Screens <span class="iw-at-pillnum">' + esc(screens.length) + "</span></button>" : "") +
            (flows.length ? '<button type="button" class="iw-at-btn" data-at-flows="1">Flows</button>' : "") +
            '<button type="button" class="iw-at-btn" data-at-health="1">Health <span class="iw-at-pillnum">' + esc((health.summary && health.summary.high) || 0) + "</span></button>" +
            '<button type="button" class="iw-at-btn ' + (st.plainWords ? "active" : "") + '" data-at-filters="1">Filters</button>' +
            '<button type="button" class="iw-at-btn ' + (st.routeProbe ? "active" : "") + '" data-at-rprobe="1">Route Probe</button>' +
            '<button type="button" class="iw-at-btn ' + (st.diffOnly ? "active" : "") + '" data-at-diff="1">As-Is / To-Be</button>' +
            '<span class="iw-at-btn ' + (allGatesOk ? "gate-ok" : "gate-warn") + '">Gate: ' + (allGatesOk ? "0 Overlaps" : esc(gateIssues) + " Issues") + "</span>" +
            '<button type="button" class="iw-at-btn" data-at-svg="1">SVG</button>' +
            '<button type="button" class="iw-at-btn" data-at-png="1">2x PNG</button>' +
            '<button type="button" class="iw-at-btn" data-at-theme="1">' + (isDark ? "Light" : "Dark") + "</button>" +
            '<button type="button" class="iw-at-btn" data-at-fs="1" title="Fullscreen (F)">F</button>' +
            "</div>";

          hdr.querySelectorAll("[data-atlas-tab]").forEach((b) => b.addEventListener("click", () => switchView(b.getAttribute("data-atlas-tab"))));
          hdr.querySelectorAll("[data-at-crumb]").forEach((b) => b.addEventListener("click", () => switchView(b.getAttribute("data-at-crumb"))));
          const sInp = hdr.querySelector("[data-at-search]");
          if (sInp) {
            sInp.addEventListener("input", () => {
              const q = String(sInp.value || "").trim().toLowerCase();
              if (!q) { searchListEl.setAttribute("hidden", "hidden"); return; }
              const hits = Object.values(nodesMeta).filter((n) => (String(n.title || "") + " " + String(n.subtitle || "") + " " + String(n.port || "")).toLowerCase().indexOf(q) !== -1).slice(0, 12);
              if (!hits.length) { searchListEl.setAttribute("hidden", "hidden"); return; }
              searchListEl.innerHTML = hits.map((h) => '<div class="iw-at-sitem" data-at-shit="' + esc(h.id) + '"><strong>' + esc(h.title || h.id) + '</strong><span class="iw-at-kchip">' + esc(h.kind || "node") + "</span></div>").join("");
              searchListEl.removeAttribute("hidden");
              searchListEl.querySelectorAll("[data-at-shit]").forEach((el) => el.addEventListener("click", () => {
                const nid = el.getAttribute("data-at-shit");
                searchListEl.setAttribute("hidden", "hidden");
                switchView(findViewContainingNode(nid));
                showNodeDetail(nid);
              }));
            });
          }
          const tBtn = hdr.querySelector("[data-at-tour]");
          if (tBtn) tBtn.addEventListener("click", () => showTour(0));
          const scBtn = hdr.querySelector("[data-at-screens]");
          if (scBtn) scBtn.addEventListener("click", () => {
            const listHtml = screens.map((s) => '<div class="iw-at-item" style="margin-bottom:6px;"><strong>' + esc(s.name || s.url) + "</strong><code>" + esc(s.url || "") + "</code><span>" + esc(s.description || "") + '</span><button type="button" class="iw-at-btn soft" style="margin-top:4px;" data-at-show="' + esc(s.app || st.viewId) + '">Show on map</button></div>').join("");
            openInspector('<h3 style="margin:0;">Screens (' + esc(screens.length) + ")</h3>" + listHtml);
            inspEl.querySelectorAll("[data-at-show]").forEach((b) => b.addEventListener("click", () => switchView(b.getAttribute("data-at-show"))));
          });
          const flBtn = hdr.querySelector("[data-at-flows]");
          if (flBtn) flBtn.addEventListener("click", () => showFlow(flows[0] && flows[0].id, 0));
          const hBtn = hdr.querySelector("[data-at-health]");
          if (hBtn) hBtn.addEventListener("click", () => {
            const hs = health.summary || { high: 0, medium: 0, low: 0 };
            const rows = (health.issues || []).map((iss) => {
              const tgt = (iss.items && iss.items[0]) || st.viewId;
              return '<div class="iw-at-item" style="margin-bottom:6px;"><strong>[' + esc(String(iss.severity || "med").toUpperCase()) + "] " + esc(iss.title || "") + "</strong><span>" + esc(iss.detail || "") + '</span><button type="button" class="iw-at-btn soft" style="margin-top:4px;" data-at-show="' + esc(tgt) + '">Show on map</button></div>';
            }).join("") || '<div class="iw-at-item">No unresolved issues detected.</div>';
            openInspector('<h3 style="margin:0;">Health Review</h3><div style="font-size:11px;color:var(--at-text-2, #4f4f4f);">High: ' + esc(hs.high ?? 0) + " · Medium: " + esc(hs.medium ?? 0) + " · Low: " + esc(hs.low ?? 0) + "</div>" + rows);
            inspEl.querySelectorAll("[data-at-show]").forEach((b) => b.addEventListener("click", () => {
              const nid = b.getAttribute("data-at-show");
              switchView(findViewContainingNode(nid));
              if (nodesMeta[nid]) showNodeDetail(nid);
            }));
          });
          const fBtn = hdr.querySelector("[data-at-filters]");
          if (fBtn) fBtn.addEventListener("click", () => {
            if (popEl.hasAttribute("hidden")) {
              popEl.innerHTML = '<strong>Display Filters</strong><label style="display:flex;gap:7px;align-items:center;cursor:pointer;"><input type="checkbox" data-at-plain="1"' + (st.plainWords ? " checked" : "") + "> Plain words instead of jargon</label>" +
                '<label style="display:flex;gap:7px;align-items:center;cursor:pointer;"><input type="checkbox" data-at-trace="1"' + (st.traceOn ? " checked" : "") + "> Animated signal trace</label>";
              popEl.removeAttribute("hidden");
              popEl.querySelector("[data-at-plain]").addEventListener("change", (ev) => { st.plainWords = Boolean(ev.target.checked); renderSvg(); });
              popEl.querySelector("[data-at-trace]").addEventListener("change", (ev) => { st.traceOn = Boolean(ev.target.checked); renderSvg(); });
            } else {
              popEl.setAttribute("hidden", "hidden");
            }
          });
          const rpBtn = hdr.querySelector("[data-at-rprobe]");
          if (rpBtn) rpBtn.addEventListener("click", () => {
            st.routeProbe = !st.routeProbe;
            st.routeStart = null;
            svg.classList.remove("iw-at-rdim");
            renderHeaderAndBars();
          });
          const dfBtn = hdr.querySelector("[data-at-diff]");
          if (dfBtn) dfBtn.addEventListener("click", () => {
            st.diffOnly = !st.diffOnly;
            renderHeaderAndBars();
            renderSvg();
          });
          const prepExportClone = () => {
            const clone = svg.cloneNode(true);
            clone.setAttribute("xmlns", "http://www.w3.org/2000/svg");
            const lay = ensureLayout(st.viewId) || { width: 1100, height: 640 };
            const ew = Math.max(480, Math.round(num(lay.width, 1100)));
            const eh = Math.max(320, Math.round(num(lay.height, 640)));
            clone.setAttribute("viewBox", "0 0 " + ew + " " + eh);
            const vpC = clone.querySelector("#at-viewport");
            if (vpC) vpC.setAttribute("transform", "translate(0,0) scale(1)");
            return { clone, ew, eh };
          };
          const expSvgBtn = hdr.querySelector("[data-at-svg]");
          if (expSvgBtn) expSvgBtn.addEventListener("click", () => {
            try {
              const { clone } = prepExportClone();
              const url = "data:image/svg+xml;charset=utf-8," + encodeURIComponent(new XMLSerializer().serializeToString(clone));
              const a = doc.createElement("a");
              a.href = url;
              a.download = "system-atlas-" + st.viewId + ".svg";
              a.click();
            } catch (e) {}
          });
          const expPngBtn = hdr.querySelector("[data-at-png]");
          if (expPngBtn) expPngBtn.addEventListener("click", () => {
            try {
              const { clone, ew, eh } = prepExportClone();
              const w = ew * 2, h = eh * 2;
              const img = new Image();
              img.onload = () => {
                const cv = doc.createElement("canvas");
                cv.width = w; cv.height = h;
                const ctx = cv.getContext("2d");
                if (ctx) {
                  ctx.fillStyle = shell.classList.contains("iw-at-dark") ? "#0f0f0f" : "#f3f3f1";
                  ctx.fillRect(0, 0, w, h);
                  ctx.drawImage(img, 0, 0, w, h);
                  const a = doc.createElement("a");
                  a.href = cv.toDataURL("image/png");
                  a.download = "system-atlas-" + st.viewId + "@2x.png";
                  a.click();
                }
              };
              img.src = "data:image/svg+xml;base64," + btoa(unescape(encodeURIComponent(new XMLSerializer().serializeToString(clone))));
            } catch (e) {}
          });
          const thBtn = hdr.querySelector("[data-at-theme]");
          if (thBtn) thBtn.addEventListener("click", () => {
            const curD = st.themeOverride !== null ? st.themeOverride === "dark" : detectHostDark();
            st.themeOverride = curD ? "light" : "dark";
            syncThemeClass();
            renderHeaderAndBars();
          });
          const fsBtn = hdr.querySelector("[data-at-fs]");
          if (fsBtn) fsBtn.addEventListener("click", () => {
            shell.classList.toggle("iw-at-fs");
            setTimeout(fitView, 40);
          });

          if (options.showHubBar !== false && hubFacets.length && st.viewId.startsWith("rt_")) {
            hubsEl.style.display = "flex";
            hubsEl.innerHTML =
              '<button type="button" class="iw-at-btn ' + (st.hub === "all" ? "active" : "") + '" data-at-hub="all">All Hubs</button>' +
              hubFacets.map((hf) => '<button type="button" class="iw-at-btn ' + (st.hub === hf.id ? "active" : "") + '" data-at-hub="' + esc(hf.id) + '" title="' + esc(hf.summary || hf.title || "") + '">' + esc(hf.badge || hf.id) + "</button>").join("");
            hubsEl.querySelectorAll("[data-at-hub]").forEach((b) => b.addEventListener("click", () => {
              const hid = b.getAttribute("data-at-hub");
              st.hub = st.hub === hid && hid !== "all" ? "all" : hid;
              renderHeaderAndBars();
              renderSvg();
            }));
          } else {
            hubsEl.style.display = "none";
          }

          if (phasing && st.viewId.startsWith("rt_") && options.showStoryBar !== false && actsList.length) {
            storyEl.style.display = "flex";
            const curAct = actsList[st.actIdx] || actsList[0];
            const actPills = actsList.map((a, idx) =>
              '<button type="button" class="iw-at-btn ' + (idx === st.actIdx ? "active" : "") + '" data-at-act="' + esc(idx) + '">' + esc(a.short || a.id) + "</button>"
            ).join("");
            const trigs = Array.isArray(curAct.triggers) ? curAct.triggers.map((t) => '<span class="iw-at-trig">' + esc(t) + "</span>").join("") : "";
            const promoBtn = curAct.promote_to && phasing.profiles[curAct.promote_to]
              ? '<button type="button" class="iw-at-btn primary" data-at-promote="' + esc(curAct.promote_to) + '">Promote → ' + esc(curAct.promote_to) + "</button>"
              : "";
            storyEl.innerHTML =
              '<div style="display:flex;flex-wrap:wrap;gap:4px;align-items:center;">' +
              '<button type="button" class="iw-at-btn" data-at-act-nav="-1">‹ Prev</button>' + actPills +
              '<button type="button" class="iw-at-btn" data-at-act-nav="1">Next ›</button></div>' +
              '<div class="iw-at-story-copy"><div class="iw-at-story-head">' + esc(curAct.title || "") + '</div>' +
              '<div class="iw-at-story-desc">' + esc(curAct.narrative || "") + "</div>" +
              (trigs ? '<div class="iw-at-story-trigs">' + trigs + "</div>" : "") + "</div>" + promoBtn;
            storyEl.querySelectorAll("[data-at-act]").forEach((b) => b.addEventListener("click", () => applyAct(Number(b.getAttribute("data-at-act")))));
            storyEl.querySelectorAll("[data-at-act-nav]").forEach((b) => b.addEventListener("click", () => applyAct((st.actIdx + Number(b.getAttribute("data-at-act-nav")) + actsList.length) % actsList.length)));
            const prBtn = storyEl.querySelector("[data-at-promote]");
            if (prBtn) {
              prBtn.addEventListener("click", () => {
                const tgtPhase = prBtn.getAttribute("data-at-promote");
                const matchIdx = actsList.findIndex((a) => a.phase_id === tgtPhase && a.id !== "act-crash");
                if (matchIdx >= 0) applyAct(matchIdx);
                else {
                  st.phase = tgtPhase;
                  renderHeaderAndBars(); renderDock(); renderSvg(); notifyLoad();
                }
              });
            }
          } else {
            storyEl.style.display = "none";
          }
        };

        const renderDock = () => {
          if (!phasing || !st.viewId.startsWith("rt_") || options.showStressDock === false) {
            dockEl.style.display = "none";
            return;
          }
          dockEl.style.display = "flex";
          dockEl.classList.toggle("minimized", st.dockMin);
          const formatVerdict = (m) => m.vecCrash
            ? "VECTOR THRESHOLD CRASH_RISK: " + (st.vectors / 1e6).toFixed(2) + "M (>3M), p95=" + m.vecP95 + "ms → Promote to " + (m.prof.next_phase || "Next Tier")
            : m.overall + " (" + st.phase + "): Peak rho=" + m.peakRho.toFixed(2) + ", p95=" + m.vecP95 + "ms";

          const updateDockReadout = () => {
            const m = computeOverallMetrics();
            const kEl = dockEl.querySelector('[data-at-dkpi="1"]');
            if (kEl) kEl.textContent = st.phase + " · " + st.rps + " RPS · rho=" + m.peakRho.toFixed(2);
            const rvEl = dockEl.querySelector('[data-at-rval="1"]');
            if (rvEl) rvEl.textContent = st.rps + " RPS";
            const vvEl = dockEl.querySelector('[data-at-vval="1"]');
            if (vvEl) vvEl.textContent = (st.vectors / 1e6).toFixed(2) + "M";
            const vEl = dockEl.querySelector('[data-at-verdict="1"]');
            if (vEl) {
              vEl.setAttribute("data-status", m.overall);
              vEl.textContent = formatVerdict(m);
            }
          };

          const m = computeOverallMetrics();
          const phBtns = profileKeys.map((pk) =>
            '<button type="button" class="iw-at-btn ' + (pk === st.phase ? "active" : "") + '" data-at-phase="' + esc(pk) + '">' + esc(pk) + "</button>"
          ).join("");
          const vMsg = formatVerdict(m);
          dockEl.innerHTML =
            '<div style="display:flex;justify-content:space-between;align-items:center;gap:6px;">' +
            '<span style="font-weight:700;font-size:11.5px;">Little\'s Law Crash Lab</span>' +
            '<span data-at-dkpi="1" style="font:600 10.5px var(--at-mono, monospace);color:var(--at-text-2, #4f4f4f);">' + esc(st.phase) + " · " + esc(st.rps) + " RPS · rho=" + esc(m.peakRho.toFixed(2)) + "</span>" +
            '<button type="button" class="iw-at-btn" data-at-dmin="1">' + (st.dockMin ? "Expand" : "Min") + "</button></div>" +
            '<div class="iw-at-dock-body" style="display:' + (st.dockMin ? "none" : "flex") + ';flex-direction:column;gap:6px;">' +
            '<div style="display:flex;flex-wrap:wrap;gap:4px;">' + phBtns + "</div>" +
            '<label style="display:grid;grid-template-columns:64px 1fr 58px;gap:6px;align-items:center;font-size:11px;">Traffic <input data-atlas-rps="1" type="range" min="0" max="6000" step="10" value="' + esc(st.rps) + '"><span data-at-rval="1" style="font-family:var(--at-mono, monospace);text-align:right;">' + esc(st.rps) + " RPS</span></label>" +
            '<label style="display:grid;grid-template-columns:64px 1fr 58px;gap:6px;align-items:center;font-size:11px;">Vectors <input data-atlas-vec="1" type="range" min="0" max="6000000" step="50000" value="' + esc(st.vectors) + '"><span data-at-vval="1" style="font-family:var(--at-mono, monospace);text-align:right;">' + esc((st.vectors / 1e6).toFixed(2)) + "M</span></label>" +
            '<div class="iw-at-verdict" data-at-verdict="1" data-status="' + esc(m.overall) + '">' + esc(vMsg) + "</div></div>";

          dockEl.querySelector("[data-at-dmin]").addEventListener("click", () => { st.dockMin = !st.dockMin; renderDock(); });
          dockEl.querySelectorAll("[data-at-phase]").forEach((b) => b.addEventListener("click", () => {
            const pk = b.getAttribute("data-at-phase");
            st.phase = pk;
            const pObj = phasing.profiles[pk];
            if (pObj) { st.rps = num(pObj.default_rps, st.rps); st.vectors = num(pObj.default_vectors, st.vectors); }
            renderHeaderAndBars(); renderDock(); renderSvg(); notifyLoad();
          }));
          const rInp = dockEl.querySelector('[data-atlas-rps="1"]');
          const vInp = dockEl.querySelector('[data-atlas-vec="1"]');
          if (rInp) rInp.addEventListener("input", () => { st.rps = num(rInp.value, 40); updateDockReadout(); renderSvg(); notifyLoad(); });
          if (vInp) vInp.addEventListener("input", () => { st.vectors = num(vInp.value, 250000); updateDockReadout(); renderSvg(); notifyLoad(); });
        };

        const renderZoom = () => {
          zoomPill.innerHTML =
            '<button type="button" class="iw-at-btn" style="border:0;" data-at-zout="1">−</button>' +
            '<span data-at-zval="1" style="min-width:42px;text-align:center;font:600 11px var(--at-mono, monospace);">' + Math.round(st.scale * 100) + "%</span>" +
            '<button type="button" class="iw-at-btn" style="border:0;" data-at-zin="1">+</button>' +
            '<button type="button" class="iw-at-btn" style="border:0;" data-at-zfit="1">Fit</button>';
          zoomPill.querySelector("[data-at-zout]").addEventListener("click", () => { st.scale = Math.max(0.32, st.scale / 1.2); applyTransform(); });
          zoomPill.querySelector("[data-at-zin]").addEventListener("click", () => { st.scale = Math.min(2.6, st.scale * 1.2); applyTransform(); });
          zoomPill.querySelector("[data-at-zfit]").addEventListener("click", fitView);
        };

        const renderSvg = () => {
          const lay = ensureLayout(st.viewId);
          const vw = views[st.viewId];
          if (!lay || !vw) return;
          const isRt = st.viewId.startsWith("rt_");
          svg.removeAttribute("viewBox");

          const contSvg = (lay.containers || []).map((c) => {
            const cm = containersMeta[c.id] || { title: c.id, subtitle: "", tone: "zone_a" };
            const isZb = cm.tone === "zone_b";
            const rawSub = String(cm.subtitle || "");
            const subTxt = rawSub.length > 42 ? rawSub.slice(0, 39) + "..." : rawSub;
            return '<g class="' + (isZb ? "iw-at-zone-b" : "") + '"><rect class="iw-at-zone-box" x="' + num(c.x) + '" y="' + num(c.y) + '" width="' + Math.max(0, num(c.width)) + '" height="' + Math.max(0, num(c.height)) + '" rx="20"/>' +
              '<text class="iw-at-zone-title" x="' + (num(c.x) + 16) + '" y="' + (num(c.y) + 21) + '">' + esc((cm.title || c.id).toUpperCase()) + "</text>" +
              (subTxt ? '<text class="iw-at-zone-sub" x="' + (num(c.x) + 16) + '" y="' + (num(c.y) + 34) + '">' + esc(subTxt) + "</text>" : "") + "</g>";
          }).join("");

          const edgeMetaMap = Object.create(null);
          (vw.edges || []).forEach((em) => { edgeMetaMap[em.id] = em; });

          const edgeSvg = (lay.edges || []).map((e) => {
            const pts = Array.isArray(e.points) ? e.points : [];
            if (pts.length < 2) return "";
            const em = edgeMetaMap[e.id] || {};
            const kind = String(em.kind || "rpc");
            const dStr = smoothPath(pts);
            const isSel = st.selectedId && (e.source === st.selectedId || e.target === st.selectedId);
            const dimCls = isRt && st.selectedId && !isSel ? " dimmed" : "";
            const p0 = pts[0], pz = pts[pts.length - 1];
            const lp = edgeLabelPos(pts);
            const lbl = String(em.label || "").trim();
            const lw = Math.max(26, lbl.length * 6.0 + 12);
            return '<g class="iw-at-edge k-' + esc(kind) + (isSel ? " hl" : "") + (st.traceOn ? " trace-on" : "") + dimCls + '" data-edge-id="' + esc(e.id) + '" data-src="' + esc(e.source) + '" data-dst="' + esc(e.target) + '">' +
              '<path class="trace" d="' + dStr + '" marker-end="url(#iw-at-arr)"/><path class="flow" d="' + dStr + '"/>' +
              '<circle class="port" cx="' + num(p0.x) + '" cy="' + num(p0.y) + '" r="3"/><circle class="port" cx="' + num(pz.x) + '" cy="' + num(pz.y) + '" r="3"/>' +
              (lbl ? '<rect class="iw-at-elbl-bg" x="' + (lp.x - lw / 2).toFixed(1) + '" y="' + (lp.y - 8).toFixed(1) + '" width="' + lw.toFixed(1) + '" height="16" rx="8"/><text class="iw-at-elbl" x="' + lp.x.toFixed(1) + '" y="' + lp.y.toFixed(1) + '">' + esc(lbl) + "</text>" : "") + "</g>";
          }).join("");

          const nodeSvg = (lay.rooms || []).map((r) => {
            const rm = nodesMeta[r.id] || {};
            const ev = evalNodeLoad(rm);
            const hubMiss = isRt && st.hub !== "all" && (!Array.isArray(rm.hub_tags) || rm.hub_tags.indexOf(st.hub) === -1);
            const diff = String(rm.diff || "as-is");
            const diffHide = st.diffOnly && diff === "as-is";
            const dimCls = (hubMiss || diffHide) ? " dimmed" : "";
            const selCls = st.selectedId === r.id ? " sel" : "";
            const k = String(rm.kind || "service").toLowerCase();
            const icoSvg = Object.prototype.hasOwnProperty.call(KIND_ICONS, k) ? KIND_ICONS[k] : KIND_ICONS.service;
            const title = st.plainWords ? (rm.plain_title || rm.title || r.id) : (rm.title || r.id);
            const sub = st.plainWords ? (rm.plain_subtitle || rm.subtitle || "") : (rm.subtitle || "");
            const kTxt = st.plainWords ? (rm.plain_kind || k) : k;
            const hasDrill = Boolean(rm.child_view_id && views[rm.child_view_id]);
            const drillHtml = hasDrill
              ? '<span class="iw-at-drill" data-atlas-drill="' + esc(rm.child_view_id) + '">' + esc(rm.child_count || 0) + " " + esc(rm.child_unit || "items") + " ›</span>"
              : "";
            const meterHtml = isRt && rm.ll_tier
              ? '<div class="iw-at-meter"><div class="iw-at-track"><div class="iw-at-fill" style="width:' + Math.min(100, Math.round(num(ev.rho, 0) * 100)) + '%;"></div></div>' +
                '<div class="iw-at-rhorow"><span>' + (ev.life === "DORMANT" ? "dormant" : (ev.rho !== null ? "rho: " + ev.rho.toFixed(2) : "active")) + '</span><span class="iw-at-stchip">' + esc(ev.state) + "</span></div></div>"
              : '<div class="iw-at-tags"><span class="iw-at-kchip">' + esc(kTxt) + "</span>" +
                (isRt ? '<span class="iw-at-lchip life-' + esc(ev.life.toLowerCase()) + '">' + esc(ev.life) + "</span>" : "") + "</div>";

            return '<g class="iw-atlas-node iw-at-node' + selCls + dimCls + '" data-node-id="' + esc(r.id) + '" data-atlas-node="' + esc(r.id) + '" data-lifecycle="' + esc(ev.life) + '" data-status="' + esc(ev.state) + '">' +
              '<foreignObject x="' + num(r.x) + '" y="' + num(r.y) + '" width="' + Math.max(80, num(r.width, 252)) + '" height="' + Math.max(60, num(r.height, 144)) + '">' +
              '<div xmlns="http://www.w3.org/1999/xhtml" class="iw-at-card diff-' + esc(diff) + '">' +
              '<div class="iw-at-chead"><span class="iw-at-ico k-' + esc(k) + '"><svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">' + icoSvg + "</svg></span>" +
              '<span class="iw-at-ctitle">' + esc(title) + '</span><span class="iw-at-dchip diff-' + esc(diff) + '">' + esc(diff.toUpperCase()) + "</span></div>" +
              '<div class="iw-at-csub">' + esc(sub) + "</div>" + meterHtml +
              '<div class="iw-at-cfoot"><span class="iw-at-port">' + esc(rm.port || rm.slo || "") + "</span>" + drillHtml + "</div>" +
              "</div></foreignObject></g>";
          }).join("");

          svg.innerHTML =
            '<defs><marker id="iw-at-arr" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="6" markerHeight="6" orient="auto-start-reverse"><path d="M 0 1 L 10 5 L 0 9 z" fill="currentColor" opacity="0.72"/></marker></defs>' +
            '<g id="at-viewport">' + contSvg + edgeSvg + nodeSvg + "</g>";
          applyTransform();
        };

        const applyAct = (idx) => {
          if (!actsList.length) return;
          st.actIdx = ((idx % actsList.length) + actsList.length) % actsList.length;
          const act = actsList[st.actIdx];
          if (act.phase_id) st.phase = act.phase_id;
          if (typeof act.rps === "number") st.rps = act.rps;
          if (typeof act.vectors === "number") st.vectors = act.vectors;
          renderHeaderAndBars();
          renderDock();
          renderSvg();
          notifyLoad();
        };

        const switchView = (vid) => {
          if (!views[vid]) return;
          st.viewId = vid;
          st.selectedId = null;
          st.routeStart = null;
          svg.classList.remove("iw-at-rdim");
          inspEl.setAttribute("hidden", "hidden");
          renderHeaderAndBars();
          renderDock();
          renderSvg();
          fitView();
        };

        const showTour = (idx) => {
          if (!tour.length) return;
          st.tourIdx = ((idx % tour.length) + tour.length) % tour.length;
          const stop = tour[st.tourIdx];
          const ref = stop.ov_id || stop.node;
          switchView(findViewContainingNode(ref));
          const n = svg.querySelector('.iw-at-node[data-atlas-node="' + cssEsc(ref) + '"]');
          if (n) n.classList.add("hl");
          overlayEl.innerHTML =
            '<div style="display:flex;justify-content:space-between;align-items:center;"><strong>Start here (' + esc(st.tourIdx + 1) + "/" + esc(tour.length) + "): " + esc(stop.title || "") + '</strong><button type="button" class="iw-at-btn" data-at-ovclose="1">Close</button></div>' +
            '<div style="font-size:11.5px;color:var(--at-text-2, #4f4f4f);">' + esc(stop.note || "") + "</div>" +
            '<div style="display:flex;gap:6px;"><button type="button" class="iw-at-btn" data-at-tprev="1">‹ Prev</button><button type="button" class="iw-at-btn primary" data-at-tnext="1">Next ›</button></div>';
          overlayEl.removeAttribute("hidden");
          overlayEl.querySelector("[data-at-ovclose]").addEventListener("click", () => { overlayEl.setAttribute("hidden", "hidden"); renderSvg(); });
          overlayEl.querySelector("[data-at-tprev]").addEventListener("click", () => showTour(st.tourIdx - 1));
          overlayEl.querySelector("[data-at-tnext]").addEventListener("click", () => showTour(st.tourIdx + 1));
        };

        const showFlow = (fid, stepIdx) => {
          const fl = flows.find((f) => f.id === fid) || flows[0];
          if (!fl || !Array.isArray(fl.steps) || !fl.steps.length) return;
          st.flowId = fl.id;
          st.flowStep = ((stepIdx % fl.steps.length) + fl.steps.length) % fl.steps.length;
          const step = fl.steps[st.flowStep];
          const ref = step.ov_id || step.node;
          switchView(findViewContainingNode(ref));
          svg.classList.add("iw-at-rdim");
          const curDom = svg.querySelector('.iw-at-node[data-atlas-node="' + cssEsc(ref) + '"]');
          if (curDom) curDom.classList.add("hl");
          overlayEl.innerHTML =
            '<div style="display:flex;flex-wrap:wrap;gap:4px;">' + flows.map((f) => '<button type="button" class="iw-at-btn ' + (f.id === fl.id ? "active" : "") + '" data-at-pflow="' + esc(f.id) + '">' + esc(f.title) + "</button>").join("") + "</div>" +
            '<div style="display:flex;justify-content:space-between;align-items:center;"><strong>Step ' + esc(st.flowStep + 1) + "/" + esc(fl.steps.length) + ": " + esc(step.title || "") + '</strong><button type="button" class="iw-at-btn" data-at-ovclose="1">Close</button></div>' +
            '<div style="font-size:11.5px;color:var(--at-text-2, #4f4f4f);">' + esc(step.note || "") + "</div>" +
            '<div style="display:flex;gap:6px;"><button type="button" class="iw-at-btn" data-at-fprev="1">‹ Prev</button><button type="button" class="iw-at-btn primary" data-at-fnext="1">Next step ›</button></div>';
          overlayEl.removeAttribute("hidden");
          overlayEl.querySelectorAll("[data-at-pflow]").forEach((b) => b.addEventListener("click", () => showFlow(b.getAttribute("data-at-pflow"), 0)));
          overlayEl.querySelector("[data-at-ovclose]").addEventListener("click", () => { overlayEl.setAttribute("hidden", "hidden"); svg.classList.remove("iw-at-rdim"); renderSvg(); });
          overlayEl.querySelector("[data-at-fprev]").addEventListener("click", () => showFlow(fl.id, st.flowStep - 1));
          overlayEl.querySelector("[data-at-fnext]").addEventListener("click", () => showFlow(fl.id, st.flowStep + 1));
        };

        let drag = null;
        let suppressNextClick = false;
        const activePointers = Object.create(null);
        let pinchState = null;

        backBtn.addEventListener("click", () => {
          const vw = views[st.viewId];
          if (vw && vw.parent && views[vw.parent]) switchView(vw.parent);
        });

        svg.addEventListener("click", (ev) => {
          if (suppressNextClick) {
            suppressNextClick = false;
            ev.stopPropagation();
            return;
          }
          const drillEl = ev.target && ev.target.closest ? ev.target.closest("[data-atlas-drill]") : null;
          if (drillEl) {
            ev.stopPropagation();
            switchView(drillEl.getAttribute("data-atlas-drill"));
            return;
          }
          const nodeEl = ev.target && ev.target.closest ? ev.target.closest(".iw-at-node") : null;
          if (!nodeEl) {
            svg.classList.remove("iw-at-rdim");
            inspEl.setAttribute("hidden", "hidden");
            return;
          }
          const nid = nodeEl.getAttribute("data-atlas-node") || "";
          if (st.routeProbe) {
            if (!st.routeStart) {
              st.routeStart = nid;
              nodeEl.classList.add("hl");
              openInspector('<h3 style="margin:0;">Route Probe</h3><p style="font-size:11.5px;color:var(--at-text-2, #4f4f4f);">Start: <code>' + esc(nid) + "</code>. Click a second room to trace shortest path.</p>");
            } else {
              runRouteProbe(st.routeStart, nid);
              st.routeStart = null;
            }
            return;
          }
          if (!(options && options.hideInspector)) {
            showNodeDetail(nid);
          } else {
            st.selectedId = nid;
            renderSvg();
          }
          const cb = (options && (options.onSelectNode || options.onNodeClick)) || null;
          if (typeof cb === "function") cb(nodesMeta[nid] || { id: nid }, nid);
        });

        const getTouchPair = () => {
          const pts = Object.values(activePointers);
          return pts.length === 2 ? pts : null;
        };

        svg.addEventListener("pointerdown", (ev) => {
          if (ev.pointerType === "touch") {
            activePointers[ev.pointerId] = { x: ev.clientX, y: ev.clientY };
            const pair = getTouchPair();
            if (pair) {
              drag = null;
              const dist = Math.hypot(pair[1].x - pair[0].x, pair[1].y - pair[0].y) || 1;
              pinchState = { dist, mx: (pair[0].x + pair[1].x) / 2, my: (pair[0].y + pair[1].y) / 2, scale: st.scale, tx: st.tx, ty: st.ty };
              return;
            }
          }
          const hitInteractive = ev.target && ev.target.closest && ev.target.closest("button, a, input, [data-atlas-drill]");
          if (hitInteractive || (ev.button !== 0 && ev.button !== 1)) return;
          drag = { pid: ev.pointerId, sx: ev.clientX, sy: ev.clientY, tx: st.tx, ty: st.ty, moved: false };
        });

        global.addEventListener("pointermove", (ev) => {
          if (ev.pointerType === "touch" && activePointers[ev.pointerId]) {
            activePointers[ev.pointerId] = { x: ev.clientX, y: ev.clientY };
            const pair = getTouchPair();
            if (pair && pinchState) {
              const rect = svg.getBoundingClientRect();
              const curDist = Math.hypot(pair[1].x - pair[0].x, pair[1].y - pair[0].y) || 1;
              const cx = (pair[0].x + pair[1].x) / 2 - rect.left;
              const cy = (pair[0].y + pair[1].y) / 2 - rect.top;
              const ox = pinchState.mx - rect.left;
              const oy = pinchState.my - rect.top;
              const next = Math.max(0.32, Math.min(2.6, pinchState.scale * (curDist / pinchState.dist)));
              st.scale = next;
              st.tx = cx - ((ox - pinchState.tx) * next) / pinchState.scale;
              st.ty = cy - ((oy - pinchState.ty) * next) / pinchState.scale;
              applyTransform();
              return;
            }
          }
          if (!drag || ev.pointerId !== drag.pid) return;
          const dx = ev.clientX - drag.sx;
          const dy = ev.clientY - drag.sy;
          if (!drag.moved && Math.hypot(dx, dy) < 5) return;
          if (!drag.moved) {
            drag.moved = true;
            svg.classList.add("panning");
            try { if (typeof svg.setPointerCapture === "function") svg.setPointerCapture(drag.pid); } catch (e) {}
          }
          st.tx = drag.tx + dx;
          st.ty = drag.ty + dy;
          applyTransform();
        }, lOpts);

        const endPointer = (ev) => {
          delete activePointers[ev.pointerId];
          if (Object.keys(activePointers).length < 2) pinchState = null;
          if (!drag || ev.pointerId !== drag.pid) return;
          if (drag.moved) {
            suppressNextClick = true;
            setTimeout(() => { suppressNextClick = false; }, 60);
          }
          drag = null;
          svg.classList.remove("panning");
        };
        global.addEventListener("pointerup", endPointer, lOpts);
        global.addEventListener("pointercancel", endPointer, lOpts);

        svg.addEventListener("wheel", (ev) => {
          if (ev.ctrlKey || ev.metaKey) {
            ev.preventDefault();
            const rect = svg.getBoundingClientRect();
            const px = ev.clientX - rect.left;
            const py = ev.clientY - rect.top;
            const delta = Math.max(-120, Math.min(120, ev.deltaY));
            const factor = Math.exp(-delta * 0.008);
            const next = Math.max(0.32, Math.min(2.6, st.scale * factor));
            st.tx = px - ((px - st.tx) * next) / st.scale;
            st.ty = py - ((py - st.ty) * next) / st.scale;
            st.scale = next;
            applyTransform();
            return;
          }
          const isFs = shell.classList.contains("iw-at-fs") || options.captureWheelPan === true;
          if (isFs || Math.abs(ev.deltaX) > Math.abs(ev.deltaY) || ev.shiftKey) {
            ev.preventDefault();
            const dx = (ev.shiftKey && !ev.deltaX) ? ev.deltaY : ev.deltaX;
            const dy = (ev.shiftKey && !ev.deltaX) ? 0 : ev.deltaY;
            st.tx -= dx;
            st.ty -= dy;
            applyTransform();
          }
        }, { passive: false });

        global.addEventListener("keydown", (ev) => {
          if (ev.key !== "Escape") return;
          const tag = doc.activeElement && doc.activeElement.tagName;
          if (tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT") return;
          if (!overlayEl.hasAttribute("hidden")) { overlayEl.setAttribute("hidden", "hidden"); return; }
          if (!inspEl.hasAttribute("hidden")) { inspEl.setAttribute("hidden", "hidden"); fitView(); return; }
          const vw = views[st.viewId];
          if (vw && vw.parent && views[vw.parent]) switchView(vw.parent);
        }, lOpts);

        renderHeaderAndBars();
        renderDock();
        renderZoom();
        renderSvg();
        fitView();
        notifyLoad();

        return {
          ok: true,
          selectView: switchView,
          selectNode: showNodeDetail,
          setPhase(ph) { st.phase = ph; renderHeaderAndBars(); renderDock(); renderSvg(); notifyLoad(); },
          setLoad(patch) {
            if (!patch || typeof patch !== "object") return;
            if (patch.phase && profiles && profiles[patch.phase]) st.phase = patch.phase;
            if (typeof patch.rps === "number" && Number.isFinite(patch.rps)) st.rps = patch.rps;
            if (typeof patch.vectors === "number" && Number.isFinite(patch.vectors)) st.vectors = patch.vectors;
            renderHeaderAndBars();
            renderDock();
            renderSvg();
          },
          setAct: applyAct,
          fitView,
        };
      },
    },
  };

  global.IWishVizRuntime = IWishVizRuntime;
})(typeof window !== "undefined" ? window : globalThis);
