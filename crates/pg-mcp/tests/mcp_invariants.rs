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
    assert_eq!(tools.len(), 10, "must expose exact 10-tool catalog");

    let expected_ro: BTreeSet<&str> = [
        "pg_search",
        "pg_callers",
        "pg_trace",
        "pg_impact",
        "pg_compare",
        "pg_export",
        "pg_vault_search",
    ]
    .into_iter()
    .collect();
    let expected_rw: BTreeSet<&str> = ["pg_index", "pg_vault_publish", "pg_ingest"]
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
            let expected_idem = name != "pg_vault_publish";
            assert_eq!(ann["idempotentHint"], json!(expected_idem));
        } else {
            panic!("unexpected tool in catalog: {name}");
        }
    }
    assert_eq!(seen.len(), 10);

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
            "pg_index" | "pg_vault_publish" | "pg_ingest"
        ));
    }

    for (id, (tool_name, args)) in [
        ("pg_index", json!({})),
        (
            "pg_vault_publish",
            json!({
                "harness_id": "test-harness",
                "session_id": "s1",
                "summary": "should not write"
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

    let compare_payload = parse_tool_payload(&call_tool(&mut server, 12, "pg_compare", json!({})));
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

    // 9. pg_vault_publish -> pg_vault_search (provenance + redaction + 5000-char cap)
    let huge_body = format!(
        "Token sk-secretvalue1234567890abcd in /Users/developer/repo {}",
        "x".repeat(7_500)
    );
    let pub_payload = parse_tool_payload(&call_tool(
        &mut server,
        14,
        "pg_vault_publish",
        json!({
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
        "pg_vault_search",
        json!({ "query": "handle_request", "limit": 5 }),
    );
    let vault_payload = parse_tool_payload(&vault_resp);
    let vault_raw = serde_json::to_string(&vault_payload).unwrap();
    assert!(!vault_raw.contains("sk-secretvalue"));
    assert!(!vault_raw.contains("supersecrettoken"));
    assert!(!vault_raw.contains("/Users/developer"));
    assert_eq!(vault_payload["untrusted_data"], json!(true));
    assert_eq!(vault_payload["source_tier"], json!("vault_note"));
    let v_hits = vault_payload["hits"].as_array().unwrap();
    assert!(!v_hits.is_empty());
    assert_eq!(v_hits[0]["untrusted_data"], json!(true));
    assert_eq!(v_hits[0]["source_tier"], json!("vault_note"));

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
