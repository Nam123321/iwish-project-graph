// Auto-generated CORS-Free Live Visual SSOT Bundle (I-Wish 2.0)
(function() {
  const bundle = {
  "project_name": "iwish-project-graph",
  "mission": "Standalone-first headless Rust polyglot code graph, multi-worktree Base+Delta overlay, and federated cross-harness knowledge vault MCP/CLI plugin.",
  "provenance_role": "derived_visual_artifact",
  "no_code_tab": true,
  "styling_system": "none",
  "token_mode": "CSS_CUSTOM_PROPERTIES_ACTIVE",
  "brand_maturity": "L1_TOKENS_DETECTED",
  "token_fallback_pattern": null,
  "brand_fonts_css": null,
  "screens_bundle_js": null,
  "screen_capsules": [],
  "tokens": {
    "bg_canvas_dark": "#18181B",
    "bg_panel_dark": "#202024",
    "bg_card_dark": "#27272A",
    "text_main_dark": "#FAFAFA",
    "text_muted_dark": "#A1A1AA",
    "border_dark": "#3F3F46",
    "bg_canvas_light": "#FAFAFA",
    "bg_panel_light": "#FFFFFF",
    "bg_card_light": "#F4F4F5",
    "text_main_light": "#18181B",
    "text_muted_light": "#52525B",
    "border_light": "#D4D4D8",
    "accent_primary": "#71717A",
    "accent_ai": "#71717A",
    "accent_cta": "#52525B",
    "status_ok": "#10B981",
    "status_warn": "#F59E0B",
    "status_danger": "#EF4444"
  },
  "dtcg_tokens": [
    {
      "path": "bg.canvas",
      "value": "Tier 1 Root background canvas",
      "type": "token",
      "css_var": "--bg-canvas"
    },
    {
      "path": "bg.panel",
      "value": "Tier 2 Navigation & shell chrome",
      "type": "token",
      "css_var": "--bg-panel"
    },
    {
      "path": "bg.card",
      "value": "Tier 3 Interactive card & table surface",
      "type": "token",
      "css_var": "--bg-card"
    },
    {
      "path": "accent.primary",
      "value": "Primary interactive CTA & focus ring",
      "type": "token",
      "css_var": "--accent-primary"
    }
  ],
  "extracted_css_variables": {
    "root": {
      "--bg-canvas": "Tier 1 Root background canvas",
      "--bg-panel": "Tier 2 Navigation & shell chrome",
      "--bg-card": "Tier 3 Interactive card & table surface",
      "--accent-primary": "Primary interactive CTA & focus ring"
    },
    "dark": {},
    "light": {},
    "all": {
      "--bg-canvas": "Tier 1 Root background canvas",
      "--bg-panel": "Tier 2 Navigation & shell chrome",
      "--bg-card": "Tier 3 Interactive card & table surface",
      "--accent-primary": "Primary interactive CTA & focus ring"
    }
  },
  "design_tokens": {
    "colors": {},
    "typography": {},
    "layout": {
      "--bg-panel": "Tier 2 Navigation & shell chrome"
    },
    "custom_properties": {
      "--bg-canvas": "Tier 1 Root background canvas",
      "--bg-panel": "Tier 2 Navigation & shell chrome",
      "--bg-card": "Tier 3 Interactive card & table surface",
      "--accent-primary": "Primary interactive CTA & focus ring"
    },
    "markdown_sources": [
      "specs/design/tokens-and-brand.md"
    ]
  },
  "portals": [
    {
      "id": "cli",
      "name": "Self-Contained CLI (`project-graph index|query|trace|impact|vault|compare|export|mcp`)",
      "base_route": "/cli",
      "shell": "AppShell",
      "shell_mode": "chromeless",
      "router_file": "crates/pg-cli/src/main.rs",
      "nav": [
        "Overview",
        "Feature Map"
      ]
    },
    {
      "id": "mcp",
      "name": "2026 Headless MCP Server (`STDIO` Only Default)",
      "base_route": "/mcp",
      "shell": "AppShell",
      "shell_mode": "chromeless",
      "router_file": "crates/pg-mcp/src/server.rs",
      "nav": [
        "Overview",
        "Feature Map"
      ]
    }
  ],
  "patterns": [
    {
      "id": "[5.1]",
      "name": "PrimaryDataView",
      "category": "Data Display",
      "usage": "Sortable and filterable data surface with density toggle and keyboard navigation."
    },
    {
      "id": "[5.2]",
      "name": "ContextualInspectorDrawer",
      "category": "Overlay & Shell",
      "usage": "Slide-over right inspector drawer preserving parent route state and URL deep-link."
    },
    {
      "id": "[5.3]",
      "name": "ActionFeedbackToast",
      "category": "Feedback",
      "usage": "Non-blocking status notification with correlation ID and undo/retry action."
    }
  ],
  "mounted_stories": [],
  "component_catalog": [],
  "feature_map": [
    {
      "portal_id": "cli",
      "portal_name": "Self-Contained CLI (`project-graph index|query|trace|impact|vault|compare|export|mcp`)",
      "shell": "AppShell",
      "shell_mode": "chromeless",
      "routes": [
        {
          "route": "/cli",
          "label": "Self-Contained CLI (`project-graph index|query|trace|impact|vault|compare|export|mcp`) Root Surface",
          "story_id": "",
          "status": "READY",
          "implementation_status": "PLANNED_WIREFRAME",
          "patterns": []
        }
      ]
    },
    {
      "portal_id": "mcp",
      "portal_name": "2026 Headless MCP Server (`STDIO` Only Default)",
      "shell": "AppShell",
      "shell_mode": "chromeless",
      "routes": [
        {
          "route": "/mcp",
          "label": "2026 Headless MCP Server (`STDIO` Only Default) Root Surface",
          "story_id": "",
          "status": "READY",
          "implementation_status": "PLANNED_WIREFRAME",
          "patterns": []
        }
      ]
    }
  ],
  "design_constraints": {
    "breakpoints": [
      "375px",
      "768px",
      "1280px",
      "1920px"
    ],
    "default_viewport": "1920px",
    "ultrawide_breakpoint": "1920px",
    "container_queries": [],
    "states": [
      "populated",
      "loading",
      "empty",
      "error",
      "permission"
    ],
    "constraints": []
  },
  "frontend_sources": [],
  "as_built_ui_blueprint": {
    "has_as_built_fe": false,
    "activity_bar_menus": [],
    "nav_items": [],
    "shell_structure": {
      "shell_files": [],
      "layout_components": [],
      "css_entry_files": [],
      "css_root_vars_count": 4,
      "has_live_captures": false
    },
    "svg_sprite_symbols": [],
    "svg_sprite_count": 0,
    "svg_sprite_markup": "",
    "entry_hero_headings": [],
    "detected_fonts": []
  },
  "as_built_captures": [],
  "fe_audit_summary": {
    "styling_system": "none",
    "testid_attribute": "none",
    "scanned_component_files": 0,
    "hardcoded_hex_count": 0,
    "missing_testid_count": 0,
    "orphan_route_count": 0,
    "findings": []
  },
  "src_merkle_sha256": "",
  "source_merkle_sha256": "af5cd55056c7bd3e3197b8e5b007cd1d8cd7928650d43c89553ea332c1695cbe",
  "workbench_status": "NOT_GENERATED"
};
  if (typeof window !== 'undefined') {
    window.__IWISH_SSOT__ = Object.freeze(bundle);
    if (bundle && Array.isArray(bundle.portals)) {
      window.__IWISH_FE_WORKBENCH__ = window.__IWISH_SSOT__;
    }
    try {
      window.dispatchEvent(new CustomEvent('iwish:ssot-ready', { detail: { bundle: window.__IWISH_SSOT__ } }));
    } catch (e) {}
  }
  if (typeof module !== 'undefined' && module.exports) {
    module.exports = bundle;
  }
})();
