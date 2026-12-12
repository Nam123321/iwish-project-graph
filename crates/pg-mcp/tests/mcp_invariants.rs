use pg_mcp::{McpServer, McpServerConfig};
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::fs;
use std::io::Cursor;
use std::path::Path;
use std::process::Command;
use std::sync::Mutex;
use tempfile::TempDir;

static ENV_LOCK: Mutex<()> = Mutex::new(());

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

fn init_sample_repo(root: &Path) {
    fs::create_dir_all(root.join("src")).unwrap();
    fs::create_dir_all(root.join("tests")).unwrap();
    git(root, &["init", "-b", "main"]);
    git(root, &["config", "user.email", "test@example.com"]);
    git(root, &["config", "user.name", "Test User"]);

    fs::write(
        root.join("src/api.rs"),
        "pub fn handle_request() {\n    process_order();\n}\n\npub fn process_order() {\n    save_order();\n}\n\npub fn save_order() {}\n",
    )
    .unwrap();
    fs::write(
        root.join("tests/api_test.rs"),
        "#[test]\nfn test_handle_request() {\n    handle_request();\n}\n",
    )
    .unwrap();

    git(root, &["add", "."]);
    git(root, &["commit", "-m", "initial commit"]);
}

fn send_ndjson(server: &mut McpServer, requests: &[Value]) -> Vec<Value> {
    let mut input = String::new();
    for req in requests {
        input.push_str(&serde_json::to_string(req).unwrap());
        input.push('\n');
    }
    let mut out = Vec::new();
    server
        .serve_streams(Cursor::new(input.as_bytes()), &mut out)
        .expect("serve_streams should succeed");
    let text = String::from_utf8(out).expect("utf8 output");
    text.lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str::<Value>(l).expect("valid json-rpc response line"))
        .collect()
}

fn call_tool(server: &mut McpServer, id: u64, name: &str, args: Value) -> Value {
    let resps = send_ndjson(
        server,
        &[json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": "tools/call",
            "params": {
                "name": name,
                "arguments": args
            }
        })],
    );
    assert_eq!(resps.len(), 1, "expected 1 response for tool {name}");
    resps.into_iter().next().unwrap()
}

fn parse_tool_payload(resp: &Value) -> Value {
    assert!(
        resp.get("error").is_none(),
        "unexpected json-rpc error: {resp}"
    );
    let content = resp["result"]["content"]
        .as_array()
        .expect("result.content array");
    assert_eq!(content.len(), 1);
    let text = content[0]["text"].as_str().expect("text string");
    assert!(
        text.chars().count() <= 5_000,
        "payload exceeded 5000 chars: {}",
        text.chars().count()
    );
    serde_json::from_str(text).expect("tool payload should be valid JSON")
}

#[test]
fn initialize_ping_tools_list_and_content_length_framing() {
    let repo = TempDir::new().unwrap();
    init_sample_repo(repo.path());

    let cfg = McpServerConfig::new(repo.path().to_path_buf(), false);
    assert_eq!(cfg.watchdog_interval_ms, 500);
    let mut server = McpServer::new(cfg);

    let resps = send_ndjson(
        &mut server,
        &[
            json!({
                "jsonrpc": "2.0",
                "id": 1,
                "method": "initialize",
                "params": {
                    "protocolVersion": "2025-11-25",
                    "capabilities": {},
                    "clientInfo": { "name": "test-client", "version": "1.0" }
                }
            }),
            json!({
                "jsonrpc": "2.0",
                "method": "notifications/initialized"
            }),
            json!({
                "jsonrpc": "2.0",
                "id": 2,
                "method": "ping"
            }),
            json!({
                "jsonrpc": "2.0",
                "id": 3,
                "method": "tools/list"
            }),
        ],
    );

    // notifications/initialized must not emit a response
    assert_eq!(resps.len(), 3);
    assert_eq!(resps[0]["id"], 1);
    assert!(resps[0]["result"]["protocolVersion"].as_str().is_some());
    assert!(resps[0]["result"]["capabilities"]["tools"].is_object());
    assert_eq!(
        resps[0]["result"]["serverInfo"]["toolCatalogSha256"],
        json!(pg_mcp::catalog::catalog_sha256())
    );
    assert_eq!(resps[1]["id"], 2);
    assert!(resps[1]["result"].is_object());

    let tools = resps[2]["result"]["tools"].as_array().unwrap();
    assert_eq!(tools.len(), 10, "must expose exact streamlined 10-tool catalog");

    let expected_ro: BTreeSet<&str> = [
        "pg_context",
        "pg_search",
        "pg_callers",
        "pg_trace",
        "pg_impact",
        "pg_analyze",
        "pg_export",
    ]
    .into_iter()
    .collect();
    let expected_rw: BTreeSet<&str> = ["pg_checkpoint", "pg_index", "pg_ingest"]
        .into_iter()
        .collect();

    let mut seen = BTreeSet::new();
    for tool in tools {
        let name = tool["name"].as_str().unwrap();
        seen.insert(name.to_string());
        let ann = &tool["annotations"];
        assert!(ann["readOnlyHint"].is_boolean());
        assert_eq!(ann["destructiveHint"], json!(false));
        assert!(ann["idempotentHint"].is_boolean());
        assert_eq!(ann["openWorldHint"], json!(false));
        if expected_ro.contains(name) {
            assert_eq!(ann["readOnlyHint"], json!(true), "{name} should be RO");
            assert_eq!(ann["idempotentHint"], json!(true), "{name} should be idempotent");
        } else if expected_rw.contains(name) {
            assert_eq!(ann["readOnlyHint"], json!(false), "{name} should be RW");
            let expected_idem = name != "pg_checkpoint";
            assert_eq!(ann["idempotentHint"], json!(expected_idem));
        } else {
            panic!("unexpected tool in catalog: {name}");
        }
    }
    assert_eq!(seen.len(), 10);

    // Removed legacy aliases must return JSON-RPC invalid params (-32602)
    for removed in ["pg_vault_search", "pg_vault_publish", "pg_compare"] {
        let err_resp = call_tool(&mut server, 80, removed, json!({}));
        assert_eq!(err_resp["error"]["code"], json!(-32602));
    }

    // Verify Content-Length framing support
    let req_body = serde_json::to_string(&json!({
        "jsonrpc": "2.0",
        "id": 99,
        "method": "ping"
    }))
    .unwrap();
    let framed = format!("Content-Length: {}\r\n\r\n{}", req_body.len(), req_body);
    let mut out = Vec::new();
    server
        .serve_streams(Cursor::new(framed.as_bytes()), &mut out)
        .unwrap();
    let out_str = String::from_utf8(out).unwrap();
    assert!(out_str.starts_with("Content-Length: "));
    let (_, json_part) = out_str.split_once("\r\n\r\n").unwrap();
    let parsed: Value = serde_json::from_str(json_part).unwrap();
    assert_eq!(parsed["id"], 99);
}

#[test]
fn read_only_pep_rejects_mutating_tools_without_touching_files() {
    let _env_guard = ENV_LOCK.lock().unwrap();
    let repo = TempDir::new().unwrap();
    init_sample_repo(repo.path());
    let cache_dir = TempDir::new().unwrap();
    let vault_dir = TempDir::new().unwrap();
    std::env::set_var("PG_CACHE_DIR", cache_dir.path());
    std::env::set_var("PG_VAULT_DIR", vault_dir.path());

    let cfg = McpServerConfig::new(repo.path().to_path_buf(), true);
    let mut server = McpServer::new(cfg);

    let list_resps = send_ndjson(
        &mut server,
        &[json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "tools/list"
        })],
    );
    let tools = list_resps[0]["result"]["tools"].as_array().unwrap();
    assert_eq!(tools.len(), 7, "read-only mode must strip 3 mutating tools");
    for tool in tools {
        let name = tool["name"].as_str().unwrap();
        assert!(!matches!(
            name,
            "pg_checkpoint" | "pg_index" | "pg_ingest"
        ));
    }

    for (id, (tool_name, args)) in [
        ("pg_index", json!({})),
        (
            "pg_checkpoint",
            json!({
                "harness_id": "test-harness",
                "session_id": "s1",
                "goal": "should not write"
            }),
        ),
        (
            "pg_ingest",
            json!({
                "observed_calls": [{
                    "caller_qn": "a",
                    "callee_qn": "b",
                    "hit_count": 1
                }]
            }),
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let resp = call_tool(&mut server, (id + 10) as u64, tool_name, args);
        assert_eq!(resp["error"]["code"], json!(-32003));
        assert!(
            resp["error"]["message"]
                .as_str()
                .unwrap()
                .contains("READ_ONLY_SESSION_FORBIDDEN"),
            "missing READ_ONLY_SESSION_FORBIDDEN in {:?}",
            resp["error"]
        );
    }

    assert_eq!(
        fs::read_dir(cache_dir.path()).unwrap().count(),
        0,
        "read-only PEP must not create cache files"
    );
    assert_eq!(
        fs::read_dir(vault_dir.path()).unwrap().count(),
        0,
        "read-only PEP must not create vault files"
    );
}

#[test]
fn end_to_end_index_query_trace_impact_export_compare_vault_ingest_and_cap() {
    let _env_guard = ENV_LOCK.lock().unwrap();
    let repo = TempDir::new().unwrap();
    init_sample_repo(repo.path());
    let cache_dir = TempDir::new().unwrap();
    let vault_dir = TempDir::new().unwrap();
    std::env::set_var("PG_CACHE_DIR", cache_dir.path());
    std::env::set_var("PG_VAULT_DIR", vault_dir.path());

    let mut server = McpServer::new(McpServerConfig::new(repo.path().to_path_buf(), false));

    // 1. Full pg_index
    let idx_payload = parse_tool_payload(&call_tool(&mut server, 1, "pg_index", json!({})));
    assert_eq!(idx_payload["mode"], json!("base"));
    assert!(idx_payload["indexed_files"].as_u64().unwrap() >= 2);
    let base_db_path = Path::new(idx_payload["db_path"].as_str().unwrap()).to_path_buf();
    assert!(base_db_path.is_file());

    // 2. pg_search
    let search_payload = parse_tool_payload(&call_tool(
        &mut server,
        2,
        "pg_search",
        json!({ "query": "handle_request", "limit": 10 }),
    ));
    let hits = search_payload["hits"].as_array().unwrap();
    assert!(!hits.is_empty());
    let handle_qn = hits[0]["qualified_name"].as_str().unwrap().to_string();

    // 3. pg_callers
    let callers_payload = parse_tool_payload(&call_tool(
        &mut server,
        3,
        "pg_callers",
        json!({ "qualified_name": handle_qn, "direction": "both" }),
    ));
    assert!(
        !callers_payload["outbound"].as_array().unwrap().is_empty(),
        "expected outbound CALLS from handle_request: {callers_payload}"
    );

    // 4. pg_ingest (idempotent: observed_calls + SARIF 2.1.0 + annotations)
    let ingest_args = json!({
        "observed_calls": [
            {
                "caller_qn": "src.api.handle_request",
                "callee_qn": "src.api.process_order",
                "label": "runtime_trace",
                "hit_count": 7,
                "last_seen": "2026-12-08T00:00:00Z"
            }
        ],
        "sarif": {
            "version": "2.1.0",
            "runs": [{
                "tool": { "driver": { "name": "clippy" } },
                "results": [{
                    "ruleId": "clippy::test_rule",
                    "level": "warning",
                    "message": { "text": "Bearer sk-1234567890abcdef1234567890 at /Users/alice/work" },
                    "locations": [{
                        "physicalLocation": {
                            "artifactLocation": { "uri": "src/api.rs" },
                            "region": { "startLine": 5 }
                        },
                        "logicalLocations": [{
                            "fullyQualifiedName": "src.api.process_order"
                        }]
                    }]
                }]
            }]
        },
        "annotations": [
            {
                "namespace": "rfc",
                "key": "RFC-0042",
                "file_path": "src/api.rs",
                "line": 1,
                "target_qn": "src.api.handle_request"
            }
        ]
    });

    let ing1 = parse_tool_payload(&call_tool(&mut server, 4, "pg_ingest", ingest_args.clone()));
    let ing2 = parse_tool_payload(&call_tool(&mut server, 5, "pg_ingest", ingest_args));
    assert_eq!(ing1["observed_calls_upserted"], json!(1));
    assert_eq!(ing1["diagnostics_inserted"], json!(1));
    assert_eq!(ing2["observed_calls_upserted"], json!(0));
    assert_eq!(ing2["diagnostics_inserted"], json!(0));
    assert_eq!(ing2["deduplicated"], json!(true));

    // 5. pg_trace overlays observed_calls hit count (must be 7, not 14!)
    let trace_payload = parse_tool_payload(&call_tool(
        &mut server,
        6,
        "pg_trace",
        json!({ "from": "src.api.handle_request", "to": "src.api.save_order", "max_depth": 4 }),
    ));
    let trace_text = serde_json::to_string(&trace_payload).unwrap();
    assert!(trace_text.contains("save_order"));
    assert!(trace_text.contains("\"hit_count\":7"));

    // 6. pg_impact
    let impact_payload = parse_tool_payload(&call_tool(
        &mut server,
        7,
        "pg_impact",
        json!({ "symbols": ["src.api.save_order"], "max_depth": 4 }),
    ));
    let impact_text = serde_json::to_string(&impact_payload).unwrap();
    assert!(impact_text.contains("handle_request"));
    assert!(impact_text.contains("RFC-0042"));

    // 7. pg_export (json, mermaid, dot)
    let export_json = parse_tool_payload(&call_tool(
        &mut server,
        8,
        "pg_export",
        json!({ "format": "json", "max_nodes": 50 }),
    ));
    assert_eq!(export_json["schema_version"], json!("1.0"));
    assert!(!export_json["nodes"].as_array().unwrap().is_empty());
    assert!(export_json["edges"]
        .as_array()
        .unwrap()
        .iter()
        .all(|e| e["confidence"] == "EXTRACTED" || e["confidence"] == "INFERRED"));

    // 7b. pg_analyze (Leiden communities, God Nodes, edge confidence counts)
    let analyze_payload = parse_tool_payload(&call_tool(
        &mut server,
        108,
        "pg_analyze",
        json!({ "mode": "full", "min_degree": 1, "top": 10 }),
    ));
    assert!(analyze_payload["community_count"].as_u64().unwrap() >= 1);
    assert!(!analyze_payload["communities"].as_array().unwrap().is_empty());
    assert!(!analyze_payload["god_nodes"].as_array().unwrap().is_empty());
    assert!(analyze_payload["edge_confidence_counts"]["EXTRACTED"].is_number());

    let export_mermaid = parse_tool_payload(&call_tool(
        &mut server,
        9,
        "pg_export",
        json!({ "format": "mermaid" }),
    ));
    assert!(export_mermaid["output"].as_str().unwrap().contains("flowchart LR"));

    let export_dot = parse_tool_payload(&call_tool(
        &mut server,
        10,
        "pg_export",
        json!({ "format": "dot" }),
    ));
    assert!(export_dot["output"].as_str().unwrap().contains("digraph project_graph"));

    // 8. Worktree delta indexing into delta.db without overwriting base.db + pg_compare
    let base_bytes_before_delta = fs::read(&base_db_path).unwrap();
    fs::write(
        repo.path().join("src/api.rs"),
        "pub fn handle_request() {\n    process_order();\n}\n\npub fn process_order() {\n    save_order();\n    notify_audit();\n}\n\npub fn save_order() {}\npub fn notify_audit() {}\n",
    )
    .unwrap();

    let delta_idx = parse_tool_payload(&call_tool(
        &mut server,
        11,
        "pg_index",
        json!({ "only_delta": true, "files": ["src/api.rs"] }),
    ));
    assert_eq!(delta_idx["mode"], json!("delta"));
    assert_eq!(
        fs::read(&base_db_path).unwrap(),
        base_bytes_before_delta,
        "delta indexing must NEVER overwrite base.db in place"
    );

    let compare_payload = parse_tool_payload(&call_tool(
        &mut server,
        12,
        "pg_analyze",
        json!({ "mode": "compare" }),
    ));
    let compare_text = serde_json::to_string(&compare_payload).unwrap();
    assert!(compare_text.contains("notify_audit"));

    // Path traversal inside pg_index delta must fail safely
    let escape_resp = call_tool(
        &mut server,
        13,
        "pg_index",
        json!({ "only_delta": true, "files": ["../outside.rs"] }),
    );
    assert!(
        escape_resp.get("error").is_some()
            || escape_resp["result"]["isError"] == json!(true)
    );

    // 9. pg_checkpoint(pattern="session") -> pg_context(mode="vault") (provenance + redaction + 5000-char cap)
    let huge_body = format!(
        "Token sk-secretvalue1234567890abcd in /Users/developer/repo {}",
        "x".repeat(7_500)
    );
    let pub_payload = parse_tool_payload(&call_tool(
        &mut server,
        14,
        "pg_checkpoint",
        json!({
            "pattern": "session",
            "harness_id": "claude-code",
            "session_id": "sess-001",
            "summary": "Investigated handle_request Authorization: Bearer supersecrettoken123456",
            "body": huge_body,
            "touched_files": ["src/api.rs"],
            "touched_symbols": ["src.api.handle_request"]
        }),
    ));
    assert_eq!(pub_payload["published"], json!(true));

    let vault_resp = call_tool(
        &mut server,
        15,
        "pg_context",
        json!({ "task": "handle_request", "mode": "vault", "limit": 5 }),
    );
    let vault_payload = parse_tool_payload(&vault_resp);
    let vault_raw = serde_json::to_string(&vault_payload).unwrap();
    assert!(!vault_raw.contains("sk-secretvalue"));
    assert!(!vault_raw.contains("supersecrettoken"));
    assert!(!vault_raw.contains("/Users/developer"));
    let v_hits = vault_payload["vault_hits"].as_array().unwrap();
    assert!(!v_hits.is_empty());
    assert_eq!(v_hits[0]["untrusted_data"], json!(true));

    // 10. Relative symlink escape inside pg_ingest MUST fail safely
    #[cfg(unix)]
    {
        let outside = TempDir::new().unwrap();
        let outside_file = outside.path().join("leak.rs");
        fs::write(&outside_file, "fn leak() {}").unwrap();
        std::os::unix::fs::symlink(&outside_file, repo.path().join("src/escape_link.rs")).unwrap();
        let sym_resp = call_tool(
            &mut server,
            16,
            "pg_ingest",
            json!({
                "annotations": [{
                    "namespace": "test",
                    "key": "SYM-1",
                    "file_path": "src/escape_link.rs",
                    "line": 1
                }]
            }),
        );
        assert!(
            sym_resp.get("error").is_some() || sym_resp["result"]["isError"] == json!(true),
            "symlink escape must be rejected: {sym_resp}"
        );
    }
}

#[test]
fn manifests_exist_and_satisfy_standalone_purity() {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let repo_root = manifest_dir.parent().unwrap().parent().unwrap();

    let server_json_path = repo_root.join("server.json");
    let plugin_json_path = repo_root.join(".claude-plugin/plugin.json");

    let server_raw = fs::read_to_string(&server_json_path).expect("server.json must exist");
    let plugin_raw =
        fs::read_to_string(&plugin_json_path).expect(".claude-plugin/plugin.json must exist");

    let server_val: Value = serde_json::from_str(&server_raw).expect("valid server.json");
    let plugin_val: Value = serde_json::from_str(&plugin_raw).expect("valid plugin.json");

    assert!(server_val.get("$schema").is_some());
    assert!(server_val.get("name").is_some());
    assert!(plugin_val.get("name").is_some());

    let expected_sha = pg_mcp::catalog::catalog_sha256();
    assert_eq!(
        server_val["security"]["toolCatalogSha256"],
        json!(expected_sha),
        "server.json toolCatalogSha256 must match compiled catalog"
    );
    assert_eq!(
        plugin_val["capabilities"]["toolCatalogSha256"],
        json!(expected_sha),
        "plugin.json toolCatalogSha256 must match compiled catalog"
    );

    let forbidden = [
        "Iwish-2.0",
        "Cowok-ai",
        "FalkorDB",
        "iwish-vault",
        "VaultCoordinator",
        "Console Tab",
        "/Users/",
    ];
    for text in [&server_raw, &plugin_raw] {
        for bad in forbidden {
            assert!(
                !text.contains(bad),
                "manifest violated standalone purity with forbidden term: {bad}"
            );
        }
    }
}

#[test]
fn non_iwish_repo_mcp_context_checkpoint_and_stale_by_code_change() {
    let _env_guard = ENV_LOCK.lock().unwrap();
    let tmp = TempDir::new().unwrap();
    let repo = tmp.path().join("plain-mcp-repo");
    fs::create_dir_all(repo.join("src")).unwrap();
    git(&repo, &["init", "-b", "main"]);
    git(&repo, &["config", "user.email", "test@example.com"]);
    git(&repo, &["config", "user.name", "Test User"]);
    fs::write(repo.join("src/app.py"), "def process_order():\n    return 1\n").unwrap();
    fs::write(repo.join("README.md"), "# Plain App\nMain: `src/app.py`\n").unwrap();
    fs::write(repo.join("CLAUDE.md"), "# Claude\nEntry: `src/app.py`\n").unwrap();
    fs::write(repo.join("MEMORY.md"), "# Memory\nKeep `src/app.py` pure\n").unwrap();
    fs::create_dir_all(repo.join(".omp")).unwrap();
    fs::write(repo.join(".omp/session.md"), "# OMP\nTracks `src/app.py`\n").unwrap();
    git(&repo, &["add", "."]);
    git(&repo, &["commit", "-m", "init"]);

    let cache_dir = TempDir::new().unwrap();
    let vault_dir = TempDir::new().unwrap();
    std::env::set_var("PG_CACHE_DIR", cache_dir.path());
    std::env::set_var("PG_VAULT_DIR", vault_dir.path());

    let cfg = McpServerConfig::new(repo.clone(), false);
    let mut server = McpServer::new(cfg);

    let idx = parse_tool_payload(&call_tool(&mut server, 1, "pg_index", json!({})));
    assert_eq!(idx["mode"], json!("base"));

    let pub_garden = parse_tool_payload(&call_tool(
        &mut server,
        2,
        "pg_checkpoint",
        json!({
            "pattern": "garden",
            "id": "g-order",
            "title": "Order processing seedling",
            "harness_id": "claude_code",
            "session_id": "s1",
            "goal": "Notes on process_order invariants",
            "touched_files": ["src/app.py"]
        }),
    ));
    assert_eq!(pub_garden["kind"], json!("garden"));

    let cp1 = parse_tool_payload(&call_tool(
        &mut server,
        3,
        "pg_checkpoint",
        json!({
            "checkpoint_id": "cp-v1",
            "harness_id": "claude_code",
            "session_id": "s1",
            "goal": "Harden process_order v1",
            "touched_files": ["src/app.py"],
            "native_artifact_path": "CLAUDE.md"
        }),
    ));
    assert_eq!(cp1["code_refs_count"], json!(1));

    let cp2 = parse_tool_payload(&call_tool(
        &mut server,
        30,
        "pg_checkpoint",
        json!({
            "checkpoint_id": "cp-v2",
            "supersedes": "cp-v1",
            "harness_id": "claude_code",
            "session_id": "s2",
            "goal": "Harden process_order v2",
            "touched_files": ["src/app.py"]
        }),
    ));
    assert_eq!(cp2["superseded_id"], json!("cp-v1"));

    let ctx_before = parse_tool_payload(&call_tool(
        &mut server,
        4,
        "pg_context",
        json!({ "task": "process_order", "max_chars": 4500 }),
    ));
    assert_eq!(ctx_before["indexed"], json!(true));
    assert_eq!(
        ctx_before["living_implicit_spec"]["mode"],
        json!("living_implicit_spec")
    );
    assert!(ctx_before["stale_alerts"].as_array().unwrap().is_empty());
    assert!(!ctx_before["native_artifacts"].as_array().unwrap().is_empty());

    // Edit src/app.py -> pg_context must surface STALE_BY_CODE_CHANGE
    fs::write(repo.join("src/app.py"), "def process_order():\n    return 99\n").unwrap();
    let ctx_after = parse_tool_payload(&call_tool(
        &mut server,
        5,
        "pg_context",
        json!({ "task": "process_order", "max_chars": 4500 }),
    ));
    let alerts = ctx_after["stale_alerts"].as_array().unwrap();
    assert!(!alerts.is_empty(), "expected stale_alerts after code edit");
    assert!(alerts
        .iter()
        .any(|a| a["status"] == json!("STALE_BY_CODE_CHANGE")));
}

#[test]
fn framing_header_order_duplicate_length_and_cross_repo_compare_rejected() {
    let _env_guard = ENV_LOCK.lock().unwrap();
    let cache_dir = TempDir::new().unwrap();
    let vault_dir = TempDir::new().unwrap();
    std::env::set_var("PG_CACHE_DIR", cache_dir.path());
    std::env::set_var("PG_VAULT_DIR", vault_dir.path());

    let repo_a = TempDir::new().unwrap();
    let repo_b = TempDir::new().unwrap();
    init_sample_repo(repo_a.path());
    init_sample_repo(repo_b.path());

    // 1. Cross-repo pg_analyze(mode="compare") must reject other_worktree_root from a different repo.
    let mut server = McpServer::new(McpServerConfig::new(repo_a.path().to_path_buf(), false));
    let _ = parse_tool_payload(&call_tool(&mut server, 1, "pg_index", json!({ "base": true })));
    let cmp_resp = call_tool(
        &mut server,
        2,
        "pg_analyze",
        json!({
            "mode": "compare",
            "other_worktree_root": repo_b.path().to_str().unwrap()
        }),
    );
    assert_eq!(cmp_resp["result"]["isError"], json!(true));
    assert!(cmp_resp["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or("")
        .contains("cross-repo"));

    // 2. pg_impact schema anyOf advertises valid parameters (`symbols` or `files`).
    let tools_resp = send_ndjson(
        &mut server,
        &[json!({ "jsonrpc": "2.0", "id": 3, "method": "tools/list", "params": {} })],
    );
    let tools = tools_resp[0]["result"]["tools"].as_array().unwrap();
    let impact_tool = tools.iter().find(|t| t["name"] == "pg_impact").unwrap();
    let any_of = impact_tool["inputSchema"]["anyOf"].as_array().unwrap();
    assert_eq!(
        any_of,
        &vec![json!({ "required": ["symbols"] }), json!({ "required": ["files"] })]
    );

    // 3. MIME Content-Type before Content-Length succeeds; duplicate Content-Length is rejected.
    let ping_body = r#"{"jsonrpc":"2.0","id":10,"method":"ping","params":{}}"#;
    let valid_framed = format!(
        "Content-Type: application/vscode-jsonrpc; charset=utf-8\r\nContent-Length: {}\r\n\r\n{}",
        ping_body.len(),
        ping_body
    );
    let mut out_valid = Vec::new();
    server
        .serve_streams(Cursor::new(valid_framed.as_bytes()), &mut out_valid)
        .unwrap();
    let valid_text = String::from_utf8(out_valid).unwrap();
    assert!(valid_text.contains(r#""id":10"#), "expected ping reply: {valid_text}");

    let dup_len_framed = format!(
        "Content-Length: {}\r\nContent-Length: {}\r\n\r\n{}",
        ping_body.len(),
        ping_body.len(),
        ping_body
    );
    let mut out_dup = Vec::new();
    let dup_res = server.serve_streams(Cursor::new(dup_len_framed.as_bytes()), &mut out_dup);
    assert!(dup_res.is_err(), "duplicate Content-Length must fail framing");

    // 4. pg_context strictly respects caller `max_chars` (500..5000) budget
    let ctx_budget_resp = call_tool(
        &mut server,
        11,
        "pg_context",
        json!({ "task": "handle_request process_order save_order", "max_chars": 500 }),
    );
    let raw_budget_text = ctx_budget_resp["result"]["content"][0]["text"]
        .as_str()
        .unwrap();
    assert!(
        raw_budget_text.chars().count() <= 500,
        "pg_context exceeded max_chars=500: got {} chars",
        raw_budget_text.chars().count()
    );

    // 5. Superseded patterns must not appear in pg_context vault_hits or stale_alerts
    let _ = parse_tool_payload(&call_tool(
        &mut server,
        12,
        "pg_checkpoint",
        json!({
            "checkpoint_id": "dec-auth-old",
            "pattern": "decision",
            "harness_id": "cli",
            "session_id": "s-old",
            "goal": "Use legacy HS256 shared token",
            "touched_files": ["src/api.rs"]
        }),
    ));
    let _ = parse_tool_payload(&call_tool(
        &mut server,
        13,
        "pg_checkpoint",
        json!({
            "checkpoint_id": "dec-auth-new",
            "pattern": "decision",
            "harness_id": "cli",
            "session_id": "s-new",
            "supersedes": "dec-auth-old",
            "goal": "Use RS256 asymmetric token",
            "touched_files": ["src/api.rs"]
        }),
    ));
    let ctx_sup = parse_tool_payload(&call_tool(
        &mut server,
        14,
        "pg_context",
        json!({ "task": "HS256", "kind": "decision", "max_chars": 4500 }),
    ));
    let v_hits = ctx_sup["vault_hits"].as_array().unwrap();
    assert!(
        !v_hits
            .iter()
            .any(|h| h["doc_id"].as_str().unwrap_or("").contains("dec-auth-old")),
        "superseded decision leaked into vault_hits: {v_hits:?}"
    );

    // 6. Non-git workspace MCP pg_index(only_delta: true) must detect modified & deleted files
    let nongit = TempDir::new().unwrap();
    fs::create_dir_all(nongit.path().join("src")).unwrap();
    fs::write(nongit.path().join("src/a.rs"), "pub fn ng_alpha_v1() {}\n").unwrap();
    fs::write(nongit.path().join("src/b.rs"), "pub fn ng_beta_v1() {}\n").unwrap();
    let mut ng_srv = McpServer::new(McpServerConfig::new(nongit.path().to_path_buf(), false));
    let _ = parse_tool_payload(&call_tool(&mut ng_srv, 1, "pg_index", json!({ "base": true })));
    fs::write(nongit.path().join("src/a.rs"), "pub fn ng_alpha_v2() {}\n").unwrap();
    let delta1 = parse_tool_payload(&call_tool(
        &mut ng_srv,
        2,
        "pg_index",
        json!({ "only_delta": true, "files": ["src/a.rs"] }),
    ));
    assert_eq!(delta1["changed_files_count"], json!(1));
    fs::remove_file(nongit.path().join("src/b.rs")).unwrap();
    let delta2 = parse_tool_payload(&call_tool(
        &mut ng_srv,
        3,
        "pg_index",
        json!({ "only_delta": true }),
    ));
    assert_eq!(delta2["changed_files_count"], json!(1));
    assert_eq!(delta2["deleted_files_count"], json!(1));
    let search_b = parse_tool_payload(&call_tool(
        &mut ng_srv,
        4,
        "pg_search",
        json!({ "query": "ng_beta_v1" }),
    ));
    assert!(
        search_b["hits"].as_array().unwrap().is_empty(),
        "deleted non-git file b.rs should be tombstoned after MCP only_delta: {search_b}"
    );

    // 7. Rebuilding base via MCP `pg_index(base: true)` in non-git repo clears stale delta shadowing
    fs::write(
        nongit.path().join("src/a.rs"),
        "pub fn ng_gamma_v3() {}\n",
    )
    .unwrap();
    let _ = parse_tool_payload(&call_tool(&mut ng_srv, 5, "pg_index", json!({ "base": true })));
    let search_gamma = parse_tool_payload(&call_tool(
        &mut ng_srv,
        6,
        "pg_search",
        json!({ "query": "ng_gamma_v3" }),
    ));
    assert!(
        !search_gamma["hits"].as_array().unwrap().is_empty(),
        "ng_gamma_v3 must not be shadowed by stale delta after pg_index(base: true): {search_gamma}"
    );

    // 8. `pg_context` empty-search fallback must respect `kind`, `harness_id`, `branch`, and `worktree_id`
    let _ = parse_tool_payload(&call_tool(
        &mut ng_srv,
        7,
        "pg_checkpoint",
        json!({
            "checkpoint_id": "dec-only-claude",
            "pattern": "decision",
            "harness_id": "claude_code",
            "session_id": "s-filt-1",
            "goal": "Claude only architectural choice"
        }),
    ));
    let _ = parse_tool_payload(&call_tool(
        &mut ng_srv,
        8,
        "pg_checkpoint",
        json!({
            "checkpoint_id": "les-only-cli",
            "pattern": "lesson",
            "harness_id": "cli",
            "session_id": "s-filt-2",
            "goal": "CLI only pitfall note"
        }),
    ));
    let filt_ctx = parse_tool_payload(&call_tool(
        &mut ng_srv,
        9,
        "pg_context",
        json!({
            "task": "zzzznonexistentquerytokenzzzz",
            "kind": "lesson",
            "harness_id": "cli"
        }),
    ));
    let filt_hits = filt_ctx["vault_hits"].as_array().unwrap();
    assert_eq!(filt_hits.len(), 1, "expected only filtered lesson fallback hit: {filt_hits:?}");
    assert_eq!(filt_hits[0]["kind"], "lesson");
    assert!(
        filt_hits[0]["doc_id"].as_str().unwrap_or("").contains("les-only-cli"),
        "expected les-only-cli hit, got: {filt_hits:?}"
    );
}
