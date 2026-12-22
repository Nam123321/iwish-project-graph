use pg_cli::html_export::escape_json_for_html_script;
use pg_cli::ui_server::{start_ui_server_in_background, UiServerConfig};
use pg_cli::{run_cli_args, CliError};
use serde_json::Value;
use std::fs;
use std::io::{Read as _, Write as _};
use std::net::TcpStream;
use std::path::Path;
use std::process::Command;
use tempfile::TempDir;

fn git(cwd: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(cwd)
        .args(args)
        .output()
        .expect("git execution failed");
    assert!(
        out.status.success(),
        "git {:?} failed: {}",
        args,
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

fn write_file(root: &Path, rel: &str, content: &str) {
    let p = root.join(rel);
    if let Some(parent) = p.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(p, content).unwrap();
}

fn setup_e09_fixture_repo() -> TempDir {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path();
    fs::create_dir_all(root).unwrap();
    git(root, &["init", "-b", "main"]);
    git(root, &["config", "user.email", "dev@example.com"]);
    git(root, &["config", "user.name", "Dev"]);

    // Intentionally include an XSS script breakout sequence inside docstring and notes.
    write_file(
        root,
        "src/core.ts",
        r#"export function computeScore(x: number): number {
  // </script><script>alert(1)</script> & \u2028
  return x + 1;
}
export function helperA(x: number): number {
  return computeScore(x);
}
export function helperB(x: number): number {
  return helperA(x) + computeScore(x);
}
"#,
    );
    write_file(
        root,
        "src/api.ts",
        r#"import { computeScore, helperB } from "./core";
export function routeHandler(n: number): number {
  return helperB(n) + computeScore(n);
}
"#,
    );
    // Native artifact for Cross-App Bridge + STALE_BY_CODE_CHANGE detection.
    write_file(
        root,
        "MEMORY.md",
        "# Session Memory\nTouching `src/core.ts` and `computeScore` </script><script>alert(1)</script>.\n",
    );

    git(root, &["add", "."]);
    git(root, &["commit", "-m", "initial fixture"]);
    tmp
}

fn run_pg(root: &Path, extra: &[&str]) -> Result<String, CliError> {
    let root_s = root.to_string_lossy().to_string();
    let mut args = vec!["--root", &root_s];
    args.extend_from_slice(extra);
    run_cli_args(args)
}

#[test]
fn html_export_3tabs_csp_determinism_xss_and_embed_contract() {
    let tmp = setup_e09_fixture_repo();
    let root = tmp.path();

    // 1. Index repo + create checkpoint & scan bridge
    run_pg(root, &["index", "--base"]).unwrap();
    run_pg(
        root,
        &[
            "checkpoint",
            "--harness",
            "antigravity",
            "--session",
            "sess-e09-01",
            "--goal",
            "Verify 3-tab HTML </script><script>alert(1)</script>",
            "--files",
            "src/core.ts",
        ],
    )
    .unwrap();
    // Also seed a Vault decision pattern with XSS payload in Markdown body
    run_pg(
        root,
        &[
            "vault",
            "pattern",
            "decision",
            "--harness",
            "antigravity",
            "--id",
            "dec-v3-ui",
            "--title",
            "Adopt 2D Canvas Engine",
            "--tags",
            "arch,ui",
            "--files",
            "src/core.ts",
            "--symbols",
            "src.core.computeScore",
            "--summary",
            "Use 2D force zoom </script><script>alert(1)</script>",
            "--body",
            "# Decision\nRefs `src.core.computeScore` </script><script>alert(1)</script>",
        ],
    )
    .unwrap();
    run_pg(root, &["vault", "bridge", "--scan"]).unwrap();

    // Trigger STALE_BY_CODE_CHANGE by editing src/core.ts after checkpoint/bridge
    write_file(
        root,
        "src/core.ts",
        r#"export function computeScore(x: number): number {
  // </script><script>alert(1)</script>
  return x + 42;
}
export function helperA(x: number): number {
  return computeScore(x);
}
export function helperB(x: number): number {
  return helperA(x) + computeScore(x);
}
"#,
    );

    // 2. Two consecutive exports must be byte-identical and lightweight (< 350 KB, no 3D vendor bloat).
    let html_1 = run_pg(root, &["export", "--format", "html"]).unwrap();
    let html_2 = run_pg(root, &["export", "--format", "html"]).unwrap();
    assert_eq!(html_1, html_2, "HTML export must be deterministic byte-identical");
    assert!(
        html_1.len() < 400_000,
        "v4 pure Canvas HTML must stay compact (< 400 KB), got {} bytes",
        html_1.len()
    );

    // 3. Strict CSP & zero external URLs & zero vendored 3d-force-graph
    assert!(html_1.contains("<!DOCTYPE html>"));
    assert!(html_1.contains("default-src 'none'; style-src 'unsafe-inline'; script-src 'unsafe-inline'; img-src data:; connect-src 'none';"));
    assert!(!html_1.contains("<script src"), "must not reference external script src");
    assert!(!html_1.contains("<link href"), "must not reference external link href");
    assert!(!html_1.contains("pg-3d-vendor"), "must not bundle 3d-force-graph");
    let lower_html = html_1.to_ascii_lowercase();
    assert!(!lower_html.contains("obsidian"), "HTML must use clean-room content naming");
    assert!(!lower_html.contains("graphify"), "HTML must use clean-room content naming");
    assert!(!lower_html.contains("codegraph"), "HTML must use clean-room content naming");
    assert!(!lower_html.contains("roboto"), "HTML must not reference Roboto font");
    assert!(!lower_html.contains("#f59e0b"), "HTML must not contain amber #F59E0B");
    assert!(
        !lower_html.contains("rgba(255, 138, 0"),
        "HTML must not use amber/orange tinted background wash"
    );
    assert!(html_1.contains("--primary: #FF8A00"), "Dark theme hairline primary missing");
    assert!(html_1.contains("--primary: #0057FF"), "Light theme hairline primary missing");

    let app_js_start = html_1.find(r#"<script id="pg-app">"#).expect("missing #pg-app script");
    let app_js = &html_1[app_js_start..];
    assert!(!app_js.contains("http://"), "#pg-app must not contain external http:// URLs");
    assert!(!app_js.contains("https://"), "#pg-app must not contain external https:// URLs");
    assert!(!app_js.contains(".innerHTML"), "#pg-app must use .textContent only");

    // 4. 3 interactive tabs + 3 graph modes + simplified Vault UX + SIM-F02 schema parity
    assert!(html_1.contains(r#"data-tab="map""#));
    assert!(html_1.contains(r#"data-tab="timeline""#));
    assert!(html_1.contains(r#"data-tab="garden""#));
    assert!(html_1.contains("Circle Pack"));
    assert!(html_1.contains("3D Galaxy"));
    assert!(html_1.contains("STALE_BY_CODE_CHANGE"));
    assert!(html_1.contains("Needs Sync (Code Changed)"));
    assert!(html_1.contains("Context Basket"));
    assert!(html_1.contains("text-overflow: ellipsis"));
    assert!(html_1.contains("min-width: 0"));
    assert!(html_1.contains("map-forces-drawer"));
    assert!(html_1.contains("map-layer-filter"));
    assert!(html_1.contains("vault-feed"));
    assert!(html_1.contains("vault-reader-drawer"));
    assert!(html_1.contains("vault-capture-drawer"));
    assert!(html_1.contains("pg-live-config"));
    assert!(html_1.contains(r#""body_md""#), "Vault markdown body must be serialized into HTML");
    assert!(app_js.contains("member_count") && app_js.contains("ev.timestamp") && app_js.contains("ev.event_type") && app_js.contains("to_harness"));
    assert!(!app_js.contains("c.community_id") && !app_js.contains("c.size") && !app_js.contains("ev.ts") && !app_js.contains("ev.event_kind") && !app_js.contains("h.target_agent"));
    assert!(html_1.contains(r#""workbench_view""#) && html_1.contains(r#""l0_communities""#) && html_1.contains(r#""focus_nodes""#) && html_1.contains(r#""surprising_bridges""#));

    // 5. XSS safety: raw </script><script>alert(1)</script> must NEVER appear in HTML; escaped form MUST appear
    assert!(
        !html_1.contains("</script><script>alert(1)</script>"),
        "raw XSS payload must be escaped"
    );
    assert!(
        html_1.contains(r"\u003c/script\u003e\u003cscript\u003ealert(1)\u003c/script\u003e"),
        "escaped XSS payload must be present inside embedded JSON"
    );

    // Helper unit check for line separators \u2028/\u2029
    let escaped = escape_json_for_html_script("a&b<c>d\u{2028}\u{2029}");
    assert_eq!(escaped, r"a\u0026b\u003cc\u003ed\u2028\u2029");

    // 6. Embed + theme contract + --output jailed write
    let embed_stdout = run_pg(root, &["export", "--format", "html", "--embed"]).unwrap();
    assert!(embed_stdout.contains(r#"data-embed="true""#));
    assert!(embed_stdout.contains("iwish-theme"));
    assert!(embed_stdout.contains(r#"params.get("theme")"#));

    let write_res = run_pg(
        root,
        &[
            "--json",
            "export",
            "--format",
            "html",
            "--embed",
            "--output",
            "out/workbench.html",
        ],
    )
    .unwrap();
    let write_json: Value = serde_json::from_str(&write_res).unwrap();
    assert_eq!(write_json["status"], "ok");
    assert_eq!(write_json["embed"], true);
    assert!(root.join("out/workbench.html").is_file());

    // 7. Read-only PEP & path jail checks
    let ro_err = run_pg(
        root,
        &[
            "--read-only",
            "export",
            "--format",
            "html",
            "--output",
            "out/blocked.html",
        ],
    )
    .unwrap_err();
    assert_eq!(ro_err.exit_code(), 3, "--read-only + --output must fail with exit code 3");

    // Stdout HTML export remains allowed under --read-only
    let ro_stdout = run_pg(root, &["--read-only", "export", "--format", "html"]).unwrap();
    assert!(ro_stdout.contains("<!DOCTYPE html>"));

    // Path escape rejection
    let esc_err = run_pg(
        root,
        &["export", "--format", "html", "--output", "../escape.html"],
    )
    .unwrap_err();
    assert_eq!(esc_err.exit_code(), 4, "path escape must fail with exit code 4");
}

#[test]
fn kpi_status_and_iwish2_bridge_backward_compatibility() {
    let tmp = setup_e09_fixture_repo();
    let root = tmp.path();

    run_pg(root, &["index", "--base"]).unwrap();
    run_pg(
        root,
        &[
            "checkpoint",
            "--harness",
            "codex",
            "--session",
            "sess-kpi-1",
            "--goal",
            "Console KPI strip integration check",
            "--files",
            "src/core.ts",
        ],
    )
    .unwrap();
    run_pg(root, &["vault", "bridge", "--scan"]).unwrap();

    // 1. --read-only status --json must NOT write kpi-cache-<wt>.json
    let identity = pg_core::resolve_repo_identity(root).unwrap();
    let base_sha = pg_worktree::resolve_base_commit(root).unwrap();
    let short_sha = if base_sha.len() >= 12 {
        &base_sha[..12]
    } else {
        base_sha.as_str()
    };
    let paths = pg_core::resolve_storage_paths(&identity, short_sha, None, None);
    let cache_file = paths
        .cache_root
        .join(format!("kpi-cache-{}.json", identity.worktree_id));
    let ro_status_out = run_pg(root, &["--read-only", "--json", "status"]).unwrap();
    let ro_status_json: Value = serde_json::from_str(&ro_status_out).unwrap();
    assert_eq!(ro_status_json["summary"], true);
    assert!(
        !cache_file.exists(),
        "--read-only status must not write kpi-cache file"
    );

    // Writable status --json warms kpi-cache and subsequent warm call stays < 30ms
    let status_out = run_pg(root, &["--json", "status"]).unwrap();
    let status_json: Value = serde_json::from_str(&status_out).unwrap();
    assert!(cache_file.is_file(), "writable status must populate kpi-cache");
    let warm_out = run_pg(root, &["--json", "status"]).unwrap();
    let warm_json: Value = serde_json::from_str(&warm_out).unwrap();
    assert!(
        warm_json["elapsed_ms"].as_u64().unwrap() < 30,
        "warm status --json exceeded 30ms: {}",
        warm_json["elapsed_ms"]
    );
    assert_eq!(status_json["summary"], true);
    assert_eq!(status_json["indexed"], true);
    assert!(status_json["nodes_count"].as_u64().unwrap() >= 3);
    assert!(status_json["edges_count"].as_u64().unwrap() >= 1);
    assert!(status_json.get("clusters_count").is_some());
    assert!(status_json.get("god_nodes_count").is_some());
    assert!(status_json.get("stale_artifacts_count").is_some());
    assert_eq!(status_json["recent_checkpoints"].as_array().unwrap().len(), 1);
    assert!(status_json.get("elapsed_ms").is_some());

    // 2. export --format json --summary returns equivalent KPI shape
    let summary_out = run_pg(root, &["export", "--format", "json", "--summary"]).unwrap();
    let summary_json: Value = serde_json::from_str(&summary_out).unwrap();
    assert_eq!(summary_json["summary"], true);
    assert_eq!(summary_json["nodes_count"], status_json["nodes_count"]);
    assert_eq!(summary_json["edges_count"], status_json["edges_count"]);
    assert_eq!(
        summary_json["stale_artifacts_count"],
        status_json["stale_artifacts_count"]
    );

    // Non-json --summary must fail with InvalidArgs (exit code 2)
    let bad_summary = run_pg(root, &["export", "--format", "html", "--summary"]).unwrap_err();
    assert_eq!(bad_summary.exit_code(), 2);

    // 3. 100% backward compatibility with Iwish-2.0 project_graph_bridge.py:
    //    - `project-graph --json impact computeScore --depth 2`
    let impact_out = run_pg(root, &["--json", "impact", "computeScore", "--depth", "2"]).unwrap();
    let impact_json: Value = serde_json::from_str(&impact_out).unwrap();
    assert!(impact_json["affected_files"].as_array().is_some());
    assert!(impact_json["impacted_nodes"].as_array().is_some());
    assert!(impact_json["affected_files"]
        .as_array()
        .unwrap()
        .iter()
        .any(|f| f.as_str() == Some("src/api.ts")));

    //    - `project-graph export --format json` returns Canonical Graph JSON IR v1
    let ir_out = run_pg(root, &["export", "--format", "json"]).unwrap();
    let ir_json: Value = serde_json::from_str(&ir_out).unwrap();
    assert_eq!(ir_json["schema_version"], "1.0");
    assert!(!ir_json["nodes"].as_array().unwrap().is_empty());
    assert!(!ir_json["edges"].as_array().unwrap().is_empty());
}

#[test]
fn markdown_vault_export_creates_portable_vault_with_wikilinks_and_no_collisions() {
    let tmp = setup_e09_fixture_repo();
    let root = tmp.path();

    run_pg(root, &["index", "--base"]).unwrap();
    // Seed both a decision and a lesson with the SAME id (`shared-id-01`) to verify zero key collisions.
    run_pg(
        root,
        &[
            "vault",
            "pattern",
            "decision",
            "--harness",
            "antigravity",
            "--id",
            "shared-id-01",
            "--title",
            "Markdown Link Architecture",
            "--files",
            "src/core.ts",
            "--summary",
            "Ensure wikilinks connect code and vault decisions",
        ],
    )
    .unwrap();
    run_pg(
        root,
        &[
            "vault",
            "pattern",
            "lesson",
            "--harness",
            "cli",
            "--id",
            "shared-id-01",
            "--title",
            "Avoid Shared Stem Clobbering",
            "--files",
            "src/api.ts",
            "--summary",
            "Keep cross-kind pattern notes distinct on export",
        ],
    )
    .unwrap();
    run_pg(root, &["vault", "bridge", "--scan"]).unwrap();

    // Missing --output must fail cleanly with InvalidArgs (exit code 2)
    let missing_out = run_pg(root, &["export", "--format", "markdown-vault"]).unwrap_err();
    assert_eq!(missing_out.exit_code(), 2);

    // --read-only must reject --output with exit code 3
    let ro_err = run_pg(
        root,
        &["--read-only", "export", "--format", "markdown-vault", "--output", "out/ro-vault"],
    )
    .unwrap_err();
    assert_eq!(ro_err.exit_code(), 3);

    // Path escape must fail with exit code 4
    let esc_err = run_pg(
        root,
        &["export", "--format", "markdown-vault", "--output", "../vault-escape"],
    )
    .unwrap_err();
    assert_eq!(esc_err.exit_code(), 4);

    // Valid jailed Markdown vault export
    let mv_json_raw = run_pg(
        root,
        &["--json", "export", "--format", "markdown-vault", "--output", "out/md-vault"],
    )
    .unwrap();
    let mv_json: Value = serde_json::from_str(&mv_json_raw).unwrap();
    assert_eq!(mv_json["status"], "ok");
    assert_eq!(mv_json["format"], "markdown-vault");
    assert!(mv_json["symbol_notes"].as_u64().unwrap() >= 3);
    assert!(mv_json["vault_notes"].as_u64().unwrap() >= 2);
    assert!(mv_json["bridge_notes"].as_u64().unwrap() >= 1);

    let mv_dir = root.join("out/md-vault");
    assert!(mv_dir.join("00-Index.md").is_file());
    assert!(mv_dir.join("communities").is_dir());
    assert!(mv_dir.join("symbols").is_dir());
    assert!(mv_dir.join("vault/decisions/decisions_shared-id-01.md").is_file());
    assert!(mv_dir.join("vault/lessons/lessons_shared-id-01.md").is_file());
    assert!(mv_dir.join("vault/bridges").is_dir());
    assert!(!mv_dir.join(".obsidian").exists(), "must not emit third-party .obsidian directory");

    let index_md = fs::read_to_string(mv_dir.join("00-Index.md")).unwrap();
    assert!(index_md.contains("[[decisions_shared-id-01]]"));
    assert!(index_md.contains("[[lessons_shared-id-01]]"));

    let graph_cfg_raw = fs::read_to_string(mv_dir.join("graph-config.json")).unwrap();
    let graph_cfg: Value = serde_json::from_str(&graph_cfg_raw).unwrap();
    assert!(!graph_cfg["colorGroups"].as_array().unwrap().is_empty());
    assert_eq!(graph_cfg["showArrow"], true);

    // Edit MEMORY.md on disk (leaving src/core.ts intact) -> STALE_BY_ARTIFACT_EDIT emits warning callout
    write_file(
        root,
        "MEMORY.md",
        "# Session Memory\nUpdated native note after bridge scan.\n",
    );
    // Edit src/core.ts on disk -> flags decision as STALE_BY_CODE_CHANGE
    write_file(
        root,
        "src/core.ts",
        "export function computeScore(x: number): number { return x * 10; }\n",
    );
    run_pg(
        root,
        &["--json", "export", "--format", "markdown-vault", "--output", "out/md-stale"],
    )
    .unwrap();
    let stale_dec_md = fs::read_to_string(
        root.join("out/md-stale/vault/decisions/decisions_shared-id-01.md"),
    )
    .unwrap();
    assert!(
        stale_dec_md.contains("freshness: \"STALE_BY_CODE_CHANGE\""),
        "expected STALE_BY_CODE_CHANGE frontmatter in markdown export: {stale_dec_md}"
    );
    assert!(stale_dec_md.contains("> [!WARNING]"));

    let bridge_entries: Vec<_> = fs::read_dir(root.join("out/md-stale/vault/bridges"))
        .unwrap()
        .filter_map(|e| e.ok())
        .collect();
    assert!(!bridge_entries.is_empty());
    let any_bridge_warning = bridge_entries.iter().any(|ent| {
        let content = fs::read_to_string(ent.path()).unwrap_or_default();
        content.contains("> [!WARNING]")
    });
    assert!(
        any_bridge_warning,
        "expected stale bridged artifact note to include > [!WARNING] callout"
    );
}

fn raw_http(port: u16, method: &str, path: &str, headers: &[(&str, &str)], body: Option<&str>) -> (u16, String) {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).expect("connect loopback ui server");
    let body_bytes = body.map(|b| b.as_bytes()).unwrap_or(&[]);
    let mut req = format!(
        "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\nContent-Length: {}\r\n",
        body_bytes.len()
    );
    for (k, v) in headers {
        req.push_str(&format!("{k}: {v}\r\n"));
    }
    req.push_str("\r\n");
    stream.write_all(req.as_bytes()).unwrap();
    if !body_bytes.is_empty() {
        stream.write_all(body_bytes).unwrap();
    }
    let mut raw = Vec::new();
    stream.read_to_end(&mut raw).unwrap();
    let text = String::from_utf8_lossy(&raw).to_string();
    let (head, resp_body) = text.split_once("\r\n\r\n").unwrap_or((&text, ""));
    let status: u16 = head
        .lines()
        .next()
        .and_then(|l| l.split_whitespace().nth(1))
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    (status, resp_body.to_string())
}

#[test]
fn ui_server_live_vault_crud_csrf_readonly_and_port_guard() {
    let tmp = setup_e09_fixture_repo();
    let root = tmp.path();
    run_pg(root, &["index", "--base"]).unwrap();

    // 1. Prohibited port rejection
    for bad_port in ["8080", "5000", "6379"] {
        let err = run_pg(root, &["ui", "--port", bad_port, "--no-open"]).unwrap_err();
        assert_eq!(err.exit_code(), 2, "prohibited port {bad_port} must return InvalidArgs (2)");
    }

    // 2. Start read-write loopback server
    let mut srv = start_ui_server_in_background(UiServerConfig {
        root: root.to_path_buf(),
        port: 0,
        read_only: false,
        open_browser: false,
    })
    .unwrap();

    let (st_root, body_root) = raw_http(srv.port, "GET", "/", &[], None);
    assert_eq!(st_root, 200);
    assert!(body_root.contains(r#"data-live="true""#));
    assert!(body_root.contains("connect-src 'self';"));

    let (st_bundle, body_bundle) = raw_http(srv.port, "GET", "/api/bundle", &[], None);
    assert_eq!(st_bundle, 200);
    let b_json: Value = serde_json::from_str(&body_bundle).unwrap();
    assert_eq!(b_json["schema_version"], "4.0");

    // 3. Missing CSRF token rejected with 403
    let post_payload = r#"{"kind":"decision","title":"Live Server ADR","summary":"Saved via ui_server","body":"Body line","files":["src/core.ts"],"tags":["live"]}"#;
    let (st_nocsrf, _) = raw_http(
        srv.port,
        "POST",
        "/api/vault/publish",
        &[("Content-Type", "application/json")],
        Some(post_payload),
    );
    assert_eq!(st_nocsrf, 403);

    // 4. Valid CSRF token writes decision & immediately surfaces in /api/bundle
    let (st_pub, body_pub) = raw_http(
        srv.port,
        "POST",
        "/api/vault/publish",
        &[
            ("Content-Type", "application/json"),
            ("X-PG-Token", srv.csrf_token.as_str()),
        ],
        Some(post_payload),
    );
    assert_eq!(st_pub, 200, "publish failed: {body_pub}");

    let (st_bundle2, body_bundle2) = raw_http(srv.port, "GET", "/api/bundle", &[], None);
    assert_eq!(st_bundle2, 200);
    assert!(body_bundle2.contains("Live Server ADR"));
    srv.stop();

    // 5. Read-only mode blocks POST mutations even with valid CSRF token
    let mut ro_srv = start_ui_server_in_background(UiServerConfig {
        root: root.to_path_buf(),
        port: 0,
        read_only: true,
        open_browser: false,
    })
    .unwrap();
    let (st_ro_post, _) = raw_http(
        ro_srv.port,
        "POST",
        "/api/vault/publish",
        &[
            ("Content-Type", "application/json"),
            ("X-PG-Token", ro_srv.csrf_token.as_str()),
        ],
        Some(post_payload),
    );
    assert_eq!(st_ro_post, 403);
    ro_srv.stop();
}

fn raw_http_full(port: u16, raw_request: &str) -> (u16, String, String) {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).expect("connect loopback ui server");
    stream.write_all(raw_request.as_bytes()).unwrap();
    let mut raw = Vec::new();
    stream.read_to_end(&mut raw).unwrap();
    let text = String::from_utf8_lossy(&raw).to_string();
    let (head, resp_body) = text.split_once("\r\n\r\n").unwrap_or((&text, ""));
    let status: u16 = head
        .lines()
        .next()
        .and_then(|l| l.split_whitespace().nth(1))
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    (status, head.to_string(), resp_body.to_string())
}

#[test]
fn single_pass_template_minimalist_tokens_and_http_protocol_hardening() {
    let tmp = setup_e09_fixture_repo();
    let root = tmp.path();
    run_pg(root, &["index", "--base"]).unwrap();

    // Publish a note whose literal body contains `__LIVE_CONFIG_JSON__` to verify single-pass expansion
    run_pg(
        root,
        &[
            "vault",
            "pattern",
            "decision",
            "--id",
            "dec-template-literal",
            "--title",
            "Literal Placeholder Safety",
            "--body",
            "Must stay literal: __LIVE_CONFIG_JSON__",
            "--files",
            "src/core.ts",
        ],
    )
    .unwrap();

    let html = run_pg(root, &["export", "--format", "html"]).unwrap();
    assert!(!html.contains("Roboto"), "minimalist theme must not specify banned Roboto font");
    assert!(html.contains("--primary: #FF8A00;"));
    assert!(html.contains("--primary: #0057FF;"));
    // Exactly 1 live-config script tag and the literal in #pg-workbench-data was NOT re-expanded into token JSON
    let matches_cfg_marker = html.matches(r#""live":false"#).count();
    assert_eq!(matches_cfg_marker, 1, "expected exactly 1 live-config expansion");
    assert!(
        html.contains("__LIVE_CONFIG_JSON__"),
        "single-pass template replacement must preserve literal placeholder strings in data payload"
    );

    let mut srv = start_ui_server_in_background(UiServerConfig {
        root: root.to_path_buf(),
        port: 0,
        read_only: false,
        open_browser: false,
    })
    .unwrap();

    // 1. HEAD / returns 200 OK with X-Frame-Options: DENY and empty body
    let (st_head, head_hdrs, head_body) = raw_http_full(
        srv.port,
        &format!("HEAD / HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nConnection: close\r\n\r\n", srv.port),
    );
    assert_eq!(st_head, 200);
    assert!(head_hdrs.to_ascii_lowercase().contains("x-frame-options: deny"));
    assert!(head_body.is_empty(), "HEAD / must not send body bytes");

    // 2. Non-loopback Host header rejected with 403 Forbidden (DNS rebinding protection)
    let (st_bad_host, _, _) = raw_http_full(
        srv.port,
        "GET / HTTP/1.1\r\nHost: evil.example:17636\r\nConnection: close\r\n\r\n",
    );
    assert_eq!(st_bad_host, 403);

    // 3. Duplicate Content-Length rejected with 400 Bad Request
    let (st_dup_cl, _, _) = raw_http_full(
        srv.port,
        &format!(
            "POST /api/vault/publish HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nContent-Length: 2\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{{}}",
            srv.port
        ),
    );
    assert_eq!(st_dup_cl, 400);

    // 4. Transfer-Encoding rejected with 501 Not Implemented
    let (st_te, _, _) = raw_http_full(
        srv.port,
        &format!(
            "POST /api/vault/publish HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n0\r\n\r\n",
            srv.port
        ),
    );
    assert_eq!(st_te, 501);

    srv.stop();
}

#[test]
fn live_mark_synced_reconciles_bridge_cross_harness_and_rejects_self_supersede() {
    let tmp = setup_e09_fixture_repo();
    let root = tmp.path();
    run_pg(root, &["index", "--base"]).unwrap();
    run_pg(
        root,
        &[
            "vault",
            "pattern",
            "decision",
            "--harness",
            "cli",
            "--id",
            "dec-cli-stale",
            "--title",
            "CLI Decision to Reconcile",
            "--files",
            "src/core.ts",
        ],
    )
    .unwrap();
    run_pg(root, &["vault", "bridge", "--scan"]).unwrap();

    // Modify linked code -> both decision + CLAUDE.md bridge become stale
    write_file(root, "src/core.ts", "export function compute(x: number): number { return x * 4; }\n");
    let st_before: Value = serde_json::from_str(&run_pg(root, &["--json", "status"]).unwrap()).unwrap();
    assert_eq!(st_before["stale_artifacts_count"], 2);

    let mut srv = start_ui_server_in_background(UiServerConfig {
        root: root.to_path_buf(),
        port: 0,
        read_only: false,
        open_browser: false,
    })
    .unwrap();

    // 1. Self-supersede rejected cleanly with 400
    let self_sup_payload = r#"{"kind":"decision","id":"dec-same","supersedes":"dec-same","title":"Same ID","files":["src/core.ts"]}"#;
    let (st_self, _) = raw_http(
        srv.port,
        "POST",
        "/api/vault/publish",
        &[
            ("Content-Type", "application/json"),
            ("X-PG-Token", srv.csrf_token.as_str()),
        ],
        Some(self_sup_payload),
    );
    assert_eq!(st_self, 400);

    // 2. Reconcile stale CLI decision via live_ui + supersedes_harness="cli"
    let rec_dec = r#"{"harness":"live_ui","session":"sync-1","pattern":"decision","goal":"Reconcile dec-cli-stale","files":["src/core.ts"],"supersedes":"dec-cli-stale","supersedes_harness":"cli","summary":"Synced"}"#;
    let (st_dec, body_dec) = raw_http(
        srv.port,
        "POST",
        "/api/vault/checkpoint",
        &[
            ("Content-Type", "application/json"),
            ("X-PG-Token", srv.csrf_token.as_str()),
        ],
        Some(rec_dec),
    );
    assert_eq!(st_dec, 200, "decision sync failed: {body_dec}");
    let dec_resp: Value = serde_json::from_str(&body_dec).unwrap();
    assert_eq!(dec_resp["checkpoint"]["superseded_id"], "dec-cli-stale");

    // 3. Reconcile bridged pointer via bridge_pointer_id
    let (_, bundle_raw) = raw_http(srv.port, "GET", "/api/bundle", &[], None);
    let bundle_json: Value = serde_json::from_str(&bundle_raw).unwrap();
    let claude_ptr = bundle_json["bridge_records"]
        .as_array()
        .unwrap()
        .iter()
        .find(|b| b["source_path"] == "MEMORY.md")
        .unwrap()["pointer_id"]
        .as_str()
        .unwrap()
        .to_string();
    let rec_bridge = serde_json::json!({
        "harness": "claude_code",
        "session": "sync-2",
        "bridge_pointer_id": claude_ptr,
        "goal": "Reconcile CLAUDE.md bridge",
        "files": ["src/core.ts"]
    })
    .to_string();
    let (st_br, body_br) = raw_http(
        srv.port,
        "POST",
        "/api/vault/checkpoint",
        &[
            ("Content-Type", "application/json"),
            ("X-PG-Token", srv.csrf_token.as_str()),
        ],
        Some(&rec_bridge),
    );
    assert_eq!(st_br, 200, "bridge sync failed: {body_br}");
    srv.stop();

    // Both reconciled -> status --json stale_artifacts_count must drop to 0
    let st_after: Value = serde_json::from_str(&run_pg(root, &["--json", "status"]).unwrap()).unwrap();
    assert_eq!(st_after["stale_artifacts_count"], 0);
}

#[test]
fn e11_tab3_vault_picker_and_live_pack_endpoint_security() {
    let tmp = setup_e09_fixture_repo();
    let root = tmp.path();
    run_pg(root, &["index", "--base"]).unwrap();
    run_pg(
        root,
        &[
            "vault",
            "publish",
            "--harness",
            "codex",
            "--session",
            "sess-ui-pack",
            "--summary",
            "UI picker capsule",
            "--body",
            "Distilled UI notes",
            "--file",
            "src/core.ts",
            "--tag",
            "ui,picker",
        ],
    )
    .unwrap();

    // 1. Offline exported HTML includes Tab 3 Context Picker controls, zero amber, zero innerHTML, no Copy MCP URI.
    let html = run_pg(root, &["export", "--format", "html"]).unwrap();
    assert!(html.len() < 400_000, "HTML bundle must remain < 400 KB, got {}", html.len());
    for marker in [
        "vault-picker-bar",
        "btn-copy-prompt-block",
        "btn-copy-at-path",
        "btn-vault-select-visible",
        "btn-vault-view-table",
        "btn-vault-view-lanes",
        "vault-table-wrap",
        "vault-preview-box",
        "pg-vault-col-filter",
        "btn-vault-type-guide",
        "vault-type-guide-drawer",
        "UNTRUSTED_VAULT_CONTEXT",
        "sess-ui-pack",
    ] {
        assert!(html.contains(marker), "missing E11 Tab 3 Picker marker: {marker}");
    }
    assert!(!html.contains("Copy MCP URI"), "Copy MCP URI must stay deferred to V2");
    assert!(!html.contains("innerHTML"), "workbench HTML must not use innerHTML");
    assert!(!html.to_ascii_lowercase().contains("#f59e0b"));
    assert!(!html.to_ascii_lowercase().contains("rgba(255, 138, 0"));

    // 2. Live UI POST /api/vault/pack requires CSRF token and rejects .git/ output paths.
    let mut srv = start_ui_server_in_background(UiServerConfig {
        root: root.to_path_buf(),
        port: 0,
        read_only: false,
        open_browser: false,
    })
    .unwrap();
    let (st_nocsrf, _) = raw_http(
        srv.port,
        "POST",
        "/api/vault/pack",
        &[("Content-Type", "application/json")],
        Some(r#"{"ids":["sess-ui-pack"]}"#),
    );
    assert_eq!(st_nocsrf, 403);

    let (st_git, _) = raw_http(
        srv.port,
        "POST",
        "/api/vault/pack",
        &[
            ("Content-Type", "application/json"),
            ("X-PG-Token", srv.csrf_token.as_str()),
        ],
        Some(r#"{"ids":["sess-ui-pack"],"output_dir":".git/hooks"}"#),
    );
    assert_eq!(st_git, 403);

    let (st_ok, body_ok) = raw_http(
        srv.port,
        "POST",
        "/api/vault/pack",
        &[
            ("Content-Type", "application/json"),
            ("X-PG-Token", srv.csrf_token.as_str()),
        ],
        Some(r#"{"ids":["sess-ui-pack"]}"#),
    );
    assert_eq!(st_ok, 200, "POST /api/vault/pack failed: {body_ok}");
    let resp: Value = serde_json::from_str(&body_ok).unwrap();
    let packed_rel = resp["items"][0]["portable_path"].as_str().unwrap();
    assert!(packed_rel.starts_with(".project-graph/portable/"));
    assert!(root.join(packed_rel).is_file());
    srv.stop();

    // 3. --read-only server rejects POST /api/vault/pack with 403.
    let mut ro_srv = start_ui_server_in_background(UiServerConfig {
        root: root.to_path_buf(),
        port: 0,
        read_only: true,
        open_browser: false,
    })
    .unwrap();
    let (st_ro, _) = raw_http(
        ro_srv.port,
        "POST",
        "/api/vault/pack",
        &[
            ("Content-Type", "application/json"),
            ("X-PG-Token", ro_srv.csrf_token.as_str()),
        ],
        Some(r#"{"ids":["sess-ui-pack"]}"#),
    );
    assert_eq!(st_ro, 403);
    ro_srv.stop();
}
