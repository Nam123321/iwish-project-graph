use pg_cli::{run_cli_args, CliError};
use pg_core::{resolve_repo_identity, resolve_storage_paths, sha256_hex};
use pg_store::GraphReader;
use pg_worktree::resolve_base_commit;
use serde_json::Value;
use std::fs;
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

fn init_polyglot_git_repo(root: &Path) {
    fs::create_dir_all(root).unwrap();
    git(root, &["init", "-b", "main"]);
    git(root, &["config", "user.email", "dev@example.com"]);
    git(root, &["config", "user.name", "Dev"]);

    write_file(
        root,
        ".project-graph.yaml",
        "annotations:\n  - namespace: fr\n    regex: \"FR-[0-9]+\"\n",
    );

    // Cyclic + multi-hop call chain in Rust:
    // entry_api -> service_step -> cycle_a <-> cycle_b -> db_persist
    write_file(
        root,
        "src/api/handler.rs",
        r#"
// FR-01
pub fn entry_api() {
    crate::service::flow::service_step();
}
"#,
    );
    write_file(
        root,
        "src/service/flow.rs",
        r#"
pub fn service_step() {
    cycle_a();
}

pub fn cycle_a() {
    cycle_b();
}

pub fn cycle_b() {
    cycle_a();
    db_persist();
}

pub fn db_persist() {}
"#,
    );

    git(root, &["add", "."]);
    git(root, &["commit", "-m", "initial commit"]);
}

fn bin_cmd(cache_dir: &Path, vault_dir: &Path) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_project-graph"));
    cmd.env("PG_CACHE_DIR", cache_dir);
    cmd.env("PG_VAULT_DIR", vault_dir);
    cmd
}

#[test]
fn test_cli_index_query_callers_trace_impact_cycle_safe_and_doctor() {
    let tmp = TempDir::new().unwrap();
    let repo = tmp.path().join("repo");
    let cache = tmp.path().join("cache");
    let vault = tmp.path().join("vault");
    init_polyglot_git_repo(&repo);

    // 1. Hydrate and seal base.db
    let out = bin_cmd(&cache, &vault)
        .args(["--root", repo.to_str().unwrap(), "--json", "index", "--base"])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "index --base failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let idx_json: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(idx_json["mode"], "base");

    let id = resolve_repo_identity(&repo).unwrap();
    let base_sha = resolve_base_commit(&repo).unwrap();
    let paths = resolve_storage_paths(&id, &base_sha[..12], Some(&cache), Some(&vault));
    let base_bytes_before = fs::read(&paths.base_db_path).unwrap();
    let base_sha_before = sha256_hex(&base_bytes_before);

    // 2. Query
    let q_out = bin_cmd(&cache, &vault)
        .args(["--root", repo.to_str().unwrap(), "--json", "query", "db_persist"])
        .output()
        .unwrap();
    assert!(q_out.status.success());
    let q_json: Value = serde_json::from_slice(&q_out.stdout).unwrap();
    let hits = q_json["hits"].as_array().unwrap();
    assert!(
        hits.iter().any(|h| h["name"] == "db_persist"),
        "expected db_persist in hits: {q_json}"
    );
    let db_persist_qn = hits
        .iter()
        .find(|h| h["name"] == "db_persist")
        .unwrap()["qualified_name"]
        .as_str()
        .unwrap()
        .to_string();

    let entry_q: Value = serde_json::from_slice(
        &bin_cmd(&cache, &vault)
            .args(["--root", repo.to_str().unwrap(), "--json", "query", "entry_api"])
            .output()
            .unwrap()
            .stdout,
    )
    .unwrap();
    let entry_qn = entry_q["hits"][0]["qualified_name"]
        .as_str()
        .unwrap()
        .to_string();

    // 3. Callers (must terminate cleanly despite cycle_a <-> cycle_b)
    let callers_out = bin_cmd(&cache, &vault)
        .args([
            "--root",
            repo.to_str().unwrap(),
            "--json",
            "callers",
            &db_persist_qn,
            "--depth",
            "5",
        ])
        .output()
        .unwrap();
    assert!(callers_out.status.success());
    let callers_json: Value = serde_json::from_slice(&callers_out.stdout).unwrap();
    let caller_qns: Vec<&str> = callers_json["callers"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["qualified_name"].as_str().unwrap())
        .collect();
    assert!(
        caller_qns.iter().any(|q| q.ends_with("cycle_b")),
        "expected cycle_b caller, got {caller_qns:?}"
    );
    assert!(
        caller_qns.iter().any(|q| q.ends_with("cycle_a")),
        "expected transitive cycle_a caller, got {caller_qns:?}"
    );

    // 4. Trace (cycle-safe shortest path entry_api -> db_persist)
    let trace_out = bin_cmd(&cache, &vault)
        .args([
            "--root",
            repo.to_str().unwrap(),
            "--json",
            "trace",
            &entry_qn,
            &db_persist_qn,
        ])
        .output()
        .unwrap();
    assert!(trace_out.status.success());
    let trace_json: Value = serde_json::from_slice(&trace_out.stdout).unwrap();
    assert_eq!(trace_json["found"], true, "trace failed: {trace_json}");
    assert!(!trace_json["path"].as_array().unwrap().is_empty());

    // 5. Impact (reverse BFS blast radius)
    let impact_out = bin_cmd(&cache, &vault)
        .args([
            "--root",
            repo.to_str().unwrap(),
            "--json",
            "impact",
            &db_persist_qn,
        ])
        .output()
        .unwrap();
    assert!(impact_out.status.success());
    let impact_json: Value = serde_json::from_slice(&impact_out.stdout).unwrap();
    let affected_files: Vec<&str> = impact_json["affected_files"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    assert!(affected_files.contains(&"src/service/flow.rs"));

    // 6. Modify a file & run delta index (must NOT mutate base.db in place!)
    write_file(
        &repo,
        "src/api/new_route.rs",
        "pub fn extra_delta_route() { crate::service::flow::db_persist(); }\n",
    );
    let delta_out = bin_cmd(&cache, &vault)
        .args(["--root", repo.to_str().unwrap(), "--json", "index"])
        .output()
        .unwrap();
    assert!(
        delta_out.status.success(),
        "delta index failed: {}",
        String::from_utf8_lossy(&delta_out.stderr)
    );
    let delta_json: Value = serde_json::from_slice(&delta_out.stdout).unwrap();
    assert_eq!(delta_json["mode"], "delta");

    // Verify base.db bytes are untouched
    let base_sha_after = sha256_hex(&fs::read(&paths.base_db_path).unwrap());
    assert_eq!(
        base_sha_before, base_sha_after,
        "delta materialization must NEVER mutate base.db in place"
    );

    // 7. Doctor reports healthy sealed base + delta
    let doc_out = bin_cmd(&cache, &vault)
        .args(["--root", repo.to_str().unwrap(), "--json", "doctor"])
        .output()
        .unwrap();
    assert!(doc_out.status.success());
    let doc_json: Value = serde_json::from_slice(&doc_out.stdout).unwrap();
    assert_eq!(doc_json["overlay"]["healthy"], true, "doctor: {doc_json}");
    assert_eq!(doc_json["overlay"]["base_db_sealed_delete"], true);
    assert_eq!(doc_json["overlay"]["delta_db_sealed_delete"], true);
}

#[test]
fn test_cli_compare_two_worktrees() {
    let tmp = TempDir::new().unwrap();
    let main_repo = tmp.path().join("wt-main");
    let feat_repo = tmp.path().join("wt-feat");
    let cache = tmp.path().join("cache");
    let vault = tmp.path().join("vault");
    init_polyglot_git_repo(&main_repo);

    git(
        &main_repo,
        &[
            "worktree",
            "add",
            "-b",
            "feat/extra",
            feat_repo.to_str().unwrap(),
        ],
    );

    // Index base on main
    let base_res = bin_cmd(&cache, &vault)
        .args([
            "--root",
            main_repo.to_str().unwrap(),
            "--json",
            "index",
            "--base",
        ])
        .output()
        .unwrap();
    assert!(base_res.status.success());

    // Add a new function in feat worktree and index delta
    write_file(
        &feat_repo,
        "src/feat_mod.rs",
        "pub fn new_feature_fn() {}\n",
    );
    let wt_res = bin_cmd(&cache, &vault)
        .args(["--root", feat_repo.to_str().unwrap(), "--json", "index"])
        .output()
        .unwrap();
    assert!(wt_res.status.success());

    let feat_id = resolve_repo_identity(&feat_repo).unwrap();
    let cmp_out = bin_cmd(&cache, &vault)
        .args([
            "--root",
            main_repo.to_str().unwrap(),
            "--json",
            "compare",
            "wt-main",
            &feat_id.worktree_id,
        ])
        .output()
        .unwrap();
    assert!(
        cmp_out.status.success(),
        "compare failed: {}",
        String::from_utf8_lossy(&cmp_out.stderr)
    );
    let cmp_json: Value = serde_json::from_slice(&cmp_out.stdout).unwrap();
    let added_nodes = cmp_json["added_nodes"].as_array().unwrap();
    assert!(
        added_nodes.iter().any(|n| n["name"] == "new_feature_fn"),
        "expected new_feature_fn in added_nodes: {cmp_json}"
    );
}

#[test]
fn test_cli_export_byte_identical_ir_mermaid_dot_and_150_node_slice() {
    let tmp = TempDir::new().unwrap();
    let repo = tmp.path().join("large-repo");
    let cache = tmp.path().join("cache");
    let vault = tmp.path().join("vault");
    fs::create_dir_all(&repo).unwrap();

    // Generate > 180 functions across modules so default <= 150 node IR slice is exercised
    let mut big_src = String::from("// FR-99\n");
    for i in 0..180 {
        big_src.push_str(&format!("pub fn generated_fn_{i:03}() {{}}\n"));
    }
    write_file(&repo, "src/api/bulk.rs", &big_src);
    write_file(
        &repo,
        ".project-graph.yaml",
        "annotations:\n  - namespace: fr\n    regex: \"FR-[0-9]+\"\n",
    );

    let idx = bin_cmd(&cache, &vault)
        .args(["--root", repo.to_str().unwrap(), "index", "--base"])
        .output()
        .unwrap();
    assert!(idx.status.success());

    // JSON IR v1: two invocations must be byte-for-byte identical
    let json_a = bin_cmd(&cache, &vault)
        .args(["--root", repo.to_str().unwrap(), "export", "--format", "json"])
        .output()
        .unwrap();
    let json_b = bin_cmd(&cache, &vault)
        .args(["--root", repo.to_str().unwrap(), "export", "--format", "json"])
        .output()
        .unwrap();
    assert!(json_a.status.success());
    assert_eq!(json_a.stdout, json_b.stdout, "JSON IR must be byte-identical");

    let ir: Value = serde_json::from_slice(&json_a.stdout).unwrap();
    assert_eq!(ir["schema_version"], "1.0");
    assert!(ir["repo_id"].as_str().unwrap().len() == 12);
    assert!(ir["worktree_id"].is_string());
    assert!(ir["staleness"]["changed_on_disk"].is_boolean());
    assert!(ir["coverage"]["indexed_files"].as_u64().unwrap() >= 1);
    let nodes = ir["nodes"].as_array().unwrap();
    assert!(
        nodes.len() <= 150,
        "default IR slice must cap at <= 150 nodes, got {}",
        nodes.len()
    );
    assert!(!nodes.is_empty());
    assert!(nodes[0]["id"].is_string());
    assert!(nodes[0]["label"].is_string());
    assert!(nodes[0]["layer_hint"].is_string());
    assert!(nodes[0]["file"].is_string());
    assert!(nodes[0]["line"].is_number());
    assert!(nodes[0]["in_delta"].is_boolean());
    assert!(ir["annotations"].as_array().unwrap().iter().any(|a| a["key"] == "FR-99"));

    // Mermaid: byte-identical + starts with flowchart LR
    let mmd_a = bin_cmd(&cache, &vault)
        .args([
            "--root",
            repo.to_str().unwrap(),
            "export",
            "--format",
            "mermaid",
            "--limit",
            "15",
        ])
        .output()
        .unwrap();
    let mmd_b = bin_cmd(&cache, &vault)
        .args([
            "--root",
            repo.to_str().unwrap(),
            "export",
            "--format",
            "mermaid",
            "--limit",
            "15",
        ])
        .output()
        .unwrap();
    assert!(mmd_a.status.success());
    assert_eq!(mmd_a.stdout, mmd_b.stdout, "Mermaid must be byte-identical");
    let mmd_text = String::from_utf8(mmd_a.stdout).unwrap();
    assert!(mmd_text.starts_with("flowchart LR\n"));

    // DOT: byte-identical + starts with digraph project_graph
    let dot_a = bin_cmd(&cache, &vault)
        .args([
            "--root",
            repo.to_str().unwrap(),
            "export",
            "--format",
            "dot",
            "--limit",
            "15",
        ])
        .output()
        .unwrap();
    let dot_b = bin_cmd(&cache, &vault)
        .args([
            "--root",
            repo.to_str().unwrap(),
            "export",
            "--format",
            "dot",
            "--limit",
            "15",
        ])
        .output()
        .unwrap();
    assert!(dot_a.status.success());
    assert_eq!(dot_a.stdout, dot_b.stdout, "DOT must be byte-identical");
    let dot_text = String::from_utf8(dot_a.stdout).unwrap();
    assert!(dot_text.starts_with("digraph project_graph {\n"));
}

#[test]
fn test_cli_vault_ingest_context_pack_and_read_only_pep() {
    let tmp = TempDir::new().unwrap();
    let repo = tmp.path().join("repo");
    let cache = tmp.path().join("cache");
    let vault = tmp.path().join("vault");
    init_polyglot_git_repo(&repo);

    assert!(bin_cmd(&cache, &vault)
        .args(["--root", repo.to_str().unwrap(), "index", "--base"])
        .output()
        .unwrap()
        .status
        .success());

    // 1. Vault publish, claim, release, handoff-enqueue, handoff-transition, sync, search, timeline, links
    assert!(bin_cmd(&cache, &vault)
        .args([
            "--root",
            repo.to_str().unwrap(),
            "vault",
            "publish",
            "--harness",
            "agent-a",
            "--session",
            "sess-1",
            "--summary",
            "Investigated cycle_a with token sk-secretkey1234567890abcdef at /Users/alice/work",
            "--body",
            "Notes on db_persist",
            "--file",
            "src/service/flow.rs",
            "--symbol",
            "src.service.flow.db_persist",
            "--annotation",
            "fr:FR-01",
        ])
        .output()
        .unwrap()
        .status
        .success());

    assert!(bin_cmd(&cache, &vault)
        .args([
            "--root",
            repo.to_str().unwrap(),
            "vault",
            "claim",
            "--harness",
            "agent-a",
            "--session",
            "sess-1",
            "src/service/flow.rs",
        ])
        .output()
        .unwrap()
        .status
        .success());

    assert!(bin_cmd(&cache, &vault)
        .args([
            "--root",
            repo.to_str().unwrap(),
            "vault",
            "release",
            "--harness",
            "agent-a",
            "--session",
            "sess-1",
            "src/service/flow.rs",
        ])
        .output()
        .unwrap()
        .status
        .success());

    assert!(bin_cmd(&cache, &vault)
        .args([
            "--root",
            repo.to_str().unwrap(),
            "vault",
            "handoff-enqueue",
            "--id",
            "HO-100",
            "--from-harness",
            "agent-a",
            "--from-session",
            "sess-1",
            "--title",
            "Review db_persist",
            "--summary",
            "Check callers of db_persist",
        ])
        .output()
        .unwrap()
        .status
        .success());

    assert!(bin_cmd(&cache, &vault)
        .args([
            "--root",
            repo.to_str().unwrap(),
            "vault",
            "handoff-transition",
            "--id",
            "HO-100",
            "--status",
            "accepted",
            "--harness",
            "agent-b",
            "--session",
            "sess-2",
        ])
        .output()
        .unwrap()
        .status
        .success());

    assert!(bin_cmd(&cache, &vault)
        .args(["--root", repo.to_str().unwrap(), "vault", "sync"])
        .output()
        .unwrap()
        .status
        .success());

    let vs_out = bin_cmd(&cache, &vault)
        .args([
            "--root",
            repo.to_str().unwrap(),
            "--json",
            "vault",
            "search",
            "db_persist",
        ])
        .output()
        .unwrap();
    assert!(vs_out.status.success());
    let vs_text = String::from_utf8(vs_out.stdout).unwrap();
    assert!(!vs_text.contains("sk-secretkey1234567890abcdef"));
    assert!(!vs_text.contains("/Users/alice"));

    let tl_out = bin_cmd(&cache, &vault)
        .args(["--root", repo.to_str().unwrap(), "--json", "vault", "timeline"])
        .output()
        .unwrap();
    assert!(tl_out.status.success());
    let tl_json: Value = serde_json::from_slice(&tl_out.stdout).unwrap();
    assert!(tl_json["events"].as_array().unwrap().len() >= 2);

    let lk_out = bin_cmd(&cache, &vault)
        .args([
            "--root",
            repo.to_str().unwrap(),
            "--json",
            "vault",
            "links",
            "src/service/flow.rs",
        ])
        .output()
        .unwrap();
    assert!(lk_out.status.success());
    let lk_json: Value = serde_json::from_slice(&lk_out.stdout).unwrap();
    assert!(!lk_json["links"].as_array().unwrap().is_empty());

    // 2. Ingest calls, annotations, and SARIF idempotently + reject path escape
    write_file(
        &repo,
        "ingest_calls.json",
        r#"[{"caller_qn":"src.service.flow.cycle_a","callee_qn":"src.service.flow.db_persist","label":"runtime","hit_count":2,"last_seen":"2026-12-08T00:00:00Z"}]"#,
    );
    write_file(
        &repo,
        "ingest_ann.json",
        r#"[{"namespace":"rfc","key":"RFC-42","file_path":"src/service/flow.rs","line":2,"target_qn":"src.service.flow.service_step"}]"#,
    );
    write_file(
        &repo,
        "ingest_sarif.json",
        r#"{"version":"2.1.0","runs":[{"tool":{"driver":{"name":"clippy"}},"results":[{"ruleId":"SEC001","level":"warning","message":{"text":"check input"},"locations":[{"physicalLocation":{"artifactLocation":{"uri":"src/api/handler.rs"},"region":{"startLine":3}}}]}]}]}"#,
    );

    for (kind, file) in [
        ("calls", "ingest_calls.json"),
        ("annotations", "ingest_ann.json"),
        ("sarif", "ingest_sarif.json"),
    ] {
        let res = bin_cmd(&cache, &vault)
            .args(["--root", repo.to_str().unwrap(), "--json", "ingest", kind, file])
            .output()
            .unwrap();
        assert!(
            res.status.success(),
            "ingest {kind} failed: {}",
            String::from_utf8_lossy(&res.stderr)
        );
    }

    // Re-ingest calls and annotations idempotently (no double hit_count increment or duplicate error)
    let calls2 = bin_cmd(&cache, &vault)
        .args([
            "--root",
            repo.to_str().unwrap(),
            "--json",
            "ingest",
            "calls",
            "ingest_calls.json",
        ])
        .output()
        .unwrap();
    assert!(calls2.status.success());
    let calls2_json: Value = serde_json::from_slice(&calls2.stdout).unwrap();
    assert_eq!(calls2_json["deduplicated"], true);

    let ann2 = bin_cmd(&cache, &vault)
        .args([
            "--root",
            repo.to_str().unwrap(),
            "--json",
            "ingest",
            "annotations",
            "ingest_ann.json",
        ])
        .output()
        .unwrap();
    assert!(ann2.status.success());

    // Verify observed_calls persisted idempotently & sarif diagnostics written to diagnostics table
    let id = resolve_repo_identity(&repo).unwrap();
    let base_sha = resolve_base_commit(&repo).unwrap();
    let paths = resolve_storage_paths(&id, &base_sha[..12], Some(&cache), Some(&vault));
    let delta_reader = GraphReader::open_immutable_readonly(&paths.delta_db_path).unwrap();
    let (obs_count, hit_count): (i64, i64) = delta_reader
        .connection()
        .query_row(
            "SELECT COUNT(*), COALESCE(SUM(hit_count), 0) FROM observed_calls",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    assert_eq!(obs_count, 1);
    assert_eq!(hit_count, 2, "re-ingesting calls must not double hit_count");
    let diag_count: i64 = delta_reader
        .connection()
        .query_row("SELECT COUNT(*) FROM diagnostics", [], |r| r.get(0))
        .unwrap();
    assert_eq!(diag_count, 1, "ingest sarif must populate diagnostics table");

    // Path escape in ingest MUST fail with exit code 4
    let escape_res = bin_cmd(&cache, &vault)
        .args([
            "--root",
            repo.to_str().unwrap(),
            "ingest",
            "calls",
            "../outside.json",
        ])
        .output()
        .unwrap();
    assert_eq!(escape_res.status.code(), Some(4));

    // 3. Context-pack (redacted + bounded)
    let cp_out = bin_cmd(&cache, &vault)
        .args([
            "--root",
            repo.to_str().unwrap(),
            "context-pack",
            "db_persist",
            "--max-chars",
            "300",
        ])
        .output()
        .unwrap();
    assert!(cp_out.status.success());
    let cp_text = String::from_utf8(cp_out.stdout).unwrap();
    assert!(cp_text.chars().count() <= 300);
    assert!(!cp_text.contains("sk-secretkey1234567890abcdef"));
    assert!(!cp_text.contains("/Users/alice"));

    // 4. --read-only PEP enforcement (exit code 3 on all mutating commands)
    let mutating_invocations: Vec<Vec<&str>> = vec![
        vec!["index"],
        vec!["ingest", "calls", "ingest_calls.json"],
        vec!["vault", "publish", "--harness", "h", "--session", "s"],
        vec!["vault", "sync"],
        vec!["vault", "claim", "--harness", "h", "--session", "s", "src/api/handler.rs"],
        vec!["vault", "release", "--harness", "h", "--session", "s"],
        vec![
            "vault",
            "handoff-enqueue",
            "--id",
            "HO-999",
            "--from-harness",
            "h",
            "--from-session",
            "s",
            "--title",
            "t",
            "--summary",
            "sum",
        ],
        vec![
            "vault",
            "handoff-transition",
            "--id",
            "HO-100",
            "--status",
            "completed",
            "--harness",
            "h",
            "--session",
            "s",
        ],
    ];

    for inv in mutating_invocations {
        let mut full_args = vec!["--root", repo.to_str().unwrap(), "--read-only"];
        full_args.extend(inv.iter().copied());
        let out = bin_cmd(&cache, &vault).args(&full_args).output().unwrap();
        assert_eq!(
            out.status.code(),
            Some(3),
            "expected exit code 3 for --read-only {:?}, got {:?}: {}",
            inv,
            out.status.code(),
            String::from_utf8_lossy(&out.stderr)
        );

        let lib_err = run_cli_args(full_args.iter().map(|s| s.to_string())).unwrap_err();
        assert!(
            matches!(lib_err, CliError::ReadOnlyForbidden(_)),
            "expected ReadOnlyForbidden, got {lib_err:?}"
        );
    }

    // Read-only commands MUST still succeed with --read-only
    for ro_inv in [
        vec!["query", "db_persist"],
        vec!["export", "--format", "json"],
        vec!["doctor"],
        vec!["context-pack", "db_persist"],
        vec!["vault", "search", "db_persist"],
        vec!["vault", "timeline"],
        vec!["vault", "links", "src/service/flow.rs"],
        vec!["communities", "--json"],
        vec!["god-nodes", "--json"],
    ] {
        let mut full_args = vec!["--root", repo.to_str().unwrap(), "--read-only"];
        full_args.extend(ro_inv.iter().copied());
        let out = bin_cmd(&cache, &vault).args(&full_args).output().unwrap();
        assert!(
            out.status.success(),
            "read-only command {:?} failed under --read-only: {}",
            ro_inv,
            String::from_utf8_lossy(&out.stderr)
        );
    }
}

#[test]
fn test_cli_help_version_export_entry_mcp_and_standalone_purity() {
    let tmp = TempDir::new().unwrap();
    let repo = tmp.path().join("non-git-repo");
    let cache = tmp.path().join("cache");
    let vault = tmp.path().join("vault");
    write_file(&repo, "src/main.rs", "fn helper() {}\nfn entry() { helper(); }\n");

    let help_out = bin_cmd(&cache, &vault).args(["--help"]).output().unwrap();
    assert!(help_out.status.success());
    assert!(String::from_utf8(help_out.stdout)
        .unwrap()
        .contains("SUBCOMMANDS:"));

    let ver_out = bin_cmd(&cache, &vault).args(["--version"]).output().unwrap();
    assert!(ver_out.status.success());
    assert!(String::from_utf8(ver_out.stdout)
        .unwrap()
        .starts_with("project-graph "));

    assert!(bin_cmd(&cache, &vault)
        .args(["--root", repo.to_str().unwrap(), "index", "--base"])
        .output()
        .unwrap()
        .status
        .success());

    let entry_export = bin_cmd(&cache, &vault)
        .args([
            "--root",
            repo.to_str().unwrap(),
            "export",
            "--format",
            "json",
            "--entry",
            "entry",
            "--limit",
            "4",
        ])
        .output()
        .unwrap();
    assert!(entry_export.status.success());
    let ir: Value = serde_json::from_slice(&entry_export.stdout).unwrap();
    assert!(ir["nodes"].as_array().unwrap().len() <= 4);

    use std::io::Write as _;
    use std::process::Stdio;
    let mut mcp_child = bin_cmd(&cache, &vault)
        .args(["--root", repo.to_str().unwrap(), "mcp", "--read-only"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    {
        let stdin = mcp_child.stdin.as_mut().unwrap();
        stdin
            .write_all(
                b"{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"tools/call\",\"params\":{\"name\":\"pg_search\",\"arguments\":{\"query\":\"entry\",\"limit\":5}}}\n",
            )
            .unwrap();
    }
    let mcp_out = mcp_child.wait_with_output().unwrap();
    assert!(mcp_out.status.success());
    let mcp_stdout = String::from_utf8(mcp_out.stdout).unwrap();
    let mcp_resp: Value = serde_json::from_str(mcp_stdout.trim()).unwrap();
    let mcp_payload_str = mcp_resp["result"]["content"][0]["text"].as_str().unwrap();
    let mcp_payload: Value = serde_json::from_str(mcp_payload_str).unwrap();
    assert!(
        !mcp_payload["hits"].as_array().unwrap().is_empty(),
        "MCP pg_search must read CLI-indexed merge-base-<12hex>.db cleanly: {mcp_payload}"
    );

    // E07: Verify communities, god-nodes, and EXTRACTED|INFERRED confidence in IR & callers
    let comm_out = bin_cmd(&cache, &vault)
        .args(["--root", repo.to_str().unwrap(), "--json", "communities"])
        .output()
        .unwrap();
    assert!(comm_out.status.success());
    let comm_json: Value = serde_json::from_slice(&comm_out.stdout).unwrap();
    assert!(comm_json["community_count"].as_u64().unwrap() >= 1);
    assert!(comm_json["edge_confidence_counts"]["EXTRACTED"].is_number());

    let god_out = bin_cmd(&cache, &vault)
        .args(["--root", repo.to_str().unwrap(), "--json", "god-nodes", "--min-degree", "1"])
        .output()
        .unwrap();
    assert!(god_out.status.success());
    let god_json: Value = serde_json::from_slice(&god_out.stdout).unwrap();
    assert!(!god_json["god_nodes"].as_array().unwrap().is_empty());

    let full_ir_out = bin_cmd(&cache, &vault)
        .args(["--root", repo.to_str().unwrap(), "export", "--format", "json"])
        .output()
        .unwrap();
    assert!(full_ir_out.status.success());
    let full_ir: Value = serde_json::from_slice(&full_ir_out.stdout).unwrap();
    assert!(full_ir["edges"]
        .as_array()
        .unwrap()
        .iter()
        .all(|e| e["confidence"] == "EXTRACTED" || e["confidence"] == "INFERRED"));

    // E08: Non-Iwish repo E2E CLI test (0 .iwish/, 0 specs/)
    let plain_repo = tmp.path().join("plain-cli-repo");
    let plain_cache = tmp.path().join("plain-cache");
    let plain_vault = tmp.path().join("plain-vault");
    write_file(&plain_repo, "src/app.py", "def run_task():\n    return 1\n");
    write_file(&plain_repo, "README.md", "# Plain Repo\nUses `src/app.py`.\n");
    write_file(&plain_repo, "CLAUDE.md", "# Claude\nTarget: `src/app.py`.\n");

    assert!(bin_cmd(&plain_cache, &plain_vault)
        .args(["--root", plain_repo.to_str().unwrap(), "index", "--base"])
        .output()
        .unwrap()
        .status
        .success());

    assert!(bin_cmd(&plain_cache, &plain_vault)
        .args([
            "--root",
            plain_repo.to_str().unwrap(),
            "vault",
            "pattern",
            "decision",
            "--id",
            "dec-plain-1",
            "--title",
            "Use pure python",
            "--body",
            "Keep run_task simple",
            "--files",
            "src/app.py",
        ])
        .output()
        .unwrap()
        .status
        .success());

    assert!(bin_cmd(&plain_cache, &plain_vault)
        .args([
            "--root",
            plain_repo.to_str().unwrap(),
            "vault",
            "bridge",
            "--scan",
            "--check-stale",
        ])
        .output()
        .unwrap()
        .status
        .success());

    assert!(bin_cmd(&plain_cache, &plain_vault)
        .args([
            "--root",
            plain_repo.to_str().unwrap(),
            "checkpoint",
            "--harness",
            "codex",
            "--session",
            "s-plain",
            "--goal",
            "Verify run_task",
            "--files",
            "src/app.py",
            "--native-artifact",
            "CLAUDE.md",
        ])
        .output()
        .unwrap()
        .status
        .success());

    // Edit src/app.py and check context surfaces STALE_BY_CODE_CHANGE
    write_file(&plain_repo, "src/app.py", "def run_task():\n    return 2\n");
    let ctx_out = bin_cmd(&plain_cache, &plain_vault)
        .args([
            "--root",
            plain_repo.to_str().unwrap(),
            "--json",
            "context",
            "run_task",
        ])
        .output()
        .unwrap();
    assert!(ctx_out.status.success());
    let ctx_json: Value = serde_json::from_slice(&ctx_out.stdout).unwrap();
    assert!(ctx_json["stale_alerts"]
        .as_array()
        .unwrap()
        .iter()
        .any(|a| a["status"] == "STALE_BY_CODE_CHANGE"));

    // Read-only PEP rejects checkpoint, vault pattern, and vault bridge --scan
    for rw_inv in [
        vec![
            "checkpoint",
            "--harness",
            "codex",
            "--session",
            "s1",
            "--goal",
            "blocked",
        ],
        vec![
            "vault",
            "pattern",
            "lesson",
            "--id",
            "l1",
            "--title",
            "blocked",
        ],
        vec!["vault", "bridge", "--scan"],
    ] {
        let mut full_args = vec!["--root", plain_repo.to_str().unwrap(), "--read-only"];
        full_args.extend(rw_inv.iter().copied());
        let out = bin_cmd(&plain_cache, &plain_vault)
            .args(&full_args)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(3), "expected PEP exit 3 for {rw_inv:?}");
    }

    // Standalone purity: zero forbidden coupling strings in pg-cli/src
    let src_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let forbidden = [
        "Iwish-2.0",
        "Cowok-ai",
        "FalkorDB",
        "iwish-vault",
        "VaultCoordinator",
        "Console Tab",
    ];
    for entry in fs::read_dir(&src_dir).unwrap() {
        let p = entry.unwrap().path();
        if p.extension().and_then(|s| s.to_str()) == Some("rs") {
            let content = fs::read_to_string(&p).unwrap();
            for term in forbidden {
                assert!(
                    !content.contains(term),
                    "forbidden term '{term}' found in {}",
                    p.display()
                );
            }
        }
    }
}

#[test]
fn test_nongit_two_step_incremental_delta_and_custom_ingest_carry_forward() {
    let tmp = TempDir::new().unwrap();
    let repo = tmp.path().join("nongit");
    let cache = tmp.path().join("cache");
    let vault = tmp.path().join("vault");
    fs::create_dir_all(&cache).unwrap();
    fs::create_dir_all(&vault).unwrap();

    write_file(&repo, "src/a.rs", "pub fn alpha_v1() {}\n");
    write_file(&repo, "src/b.rs", "pub fn beta_v1() {}\n");
    write_file(&repo, "src/c.rs", "pub fn doomed_c() {}\n");
    write_file(
        &repo,
        "ann_custom.json",
        r#"[{"namespace":"rfc","key":"RFC-99","file_path":"src/b.rs","line":1,"target_qn":"src.b.beta_v1"}]"#,
    );

    // 1. Base index on non-git repo + ingest custom "rfc" annotation into delta/base
    assert!(bin_cmd(&cache, &vault)
        .args(["--root", repo.to_str().unwrap(), "index", "--base"])
        .status()
        .unwrap()
        .success());
    assert!(bin_cmd(&cache, &vault)
        .args(["--root", repo.to_str().unwrap(), "ingest", "annotations", "ann_custom.json"])
        .status()
        .unwrap()
        .success());

    // 2. Delta #1: edit a.rs and delete c.rs
    write_file(&repo, "src/a.rs", "pub fn alpha_v2() {}\n");
    fs::remove_file(repo.join("src/c.rs")).unwrap();
    assert!(bin_cmd(&cache, &vault)
        .args(["--root", repo.to_str().unwrap(), "index"])
        .status()
        .unwrap()
        .success());

    // 3. Delta #2: edit only b.rs -> a_v2, doomed_c tombstone, and custom "rfc" annotation must all survive!
    write_file(&repo, "src/b.rs", "pub fn beta_v2() {}\n");
    assert!(bin_cmd(&cache, &vault)
        .args(["--root", repo.to_str().unwrap(), "index"])
        .status()
        .unwrap()
        .success());

    let q_alpha = bin_cmd(&cache, &vault)
        .args(["--root", repo.to_str().unwrap(), "--json", "query", "alpha_v2"])
        .output()
        .unwrap();
    let qa_json: Value = serde_json::from_slice(&q_alpha.stdout).unwrap();
    assert!(
        !qa_json["hits"].as_array().unwrap().is_empty(),
        "alpha_v2 from delta #1 must survive delta #2: {qa_json}"
    );

    let q_beta = bin_cmd(&cache, &vault)
        .args(["--root", repo.to_str().unwrap(), "--json", "query", "beta_v2"])
        .output()
        .unwrap();
    let qb_json: Value = serde_json::from_slice(&q_beta.stdout).unwrap();
    assert!(!qb_json["hits"].as_array().unwrap().is_empty());

    let q_c = bin_cmd(&cache, &vault)
        .args(["--root", repo.to_str().unwrap(), "--json", "query", "doomed_c"])
        .output()
        .unwrap();
    let qc_json: Value = serde_json::from_slice(&q_c.stdout).unwrap();
    assert!(
        qc_json["hits"].as_array().unwrap().is_empty(),
        "deleted c.rs tombstone must survive delta #2: {qc_json}"
    );

    let id = resolve_repo_identity(&repo).unwrap();
    let sha_key: String = id.head_sha.chars().take(12).collect();
    let paths = resolve_storage_paths(&id, &sha_key, Some(&cache), Some(&vault));
    let delta_reader = GraphReader::open_immutable_readonly(&paths.delta_db_path).unwrap();
    let rfc_count_delta: i64 = delta_reader
        .connection()
        .query_row(
            "SELECT COUNT(*) FROM annotations WHERE namespace = 'rfc' AND key = 'RFC-99'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(rfc_count_delta, 1, "custom rfc annotation must survive delta rebuild");

    // Verify re-running index --base also preserves prior custom annotations in base.db
    assert!(bin_cmd(&cache, &vault)
        .args(["--root", repo.to_str().unwrap(), "ingest", "annotations", "ann_custom.json"])
        .status()
        .unwrap()
        .success());
    // Wait: ingest went into delta.db; test base carry-forward via direct base ingest + base rebuild
    let rfc_in_delta: i64 = GraphReader::open_immutable_readonly(&paths.delta_db_path)
        .unwrap()
        .connection()
        .query_row(
            "SELECT COUNT(*) FROM annotations WHERE namespace = 'rfc' AND key = 'RFC-99'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(rfc_in_delta, 1);

    // Re-running `index --base` after delta must remove stale delta.db so newly added symbols are visible
    // and previous delta annotations are carried forward into base.db.
    write_file(&repo, "src/a.rs", "pub fn alpha_v3() {}\n");
    assert!(bin_cmd(&cache, &vault)
        .args(["--root", repo.to_str().unwrap(), "index", "--base"])
        .status()
        .unwrap()
        .success());
    assert!(
        !paths.delta_db_path.exists(),
        "stale delta_db_path must be removed after index --base rebuild"
    );
    let q_alpha_v3 = bin_cmd(&cache, &vault)
        .args(["--root", repo.to_str().unwrap(), "--json", "query", "alpha_v3"])
        .output()
        .unwrap();
    let qa3_json: Value = serde_json::from_slice(&q_alpha_v3.stdout).unwrap();
    assert!(
        !qa3_json["hits"].as_array().unwrap().is_empty(),
        "alpha_v3 must be visible immediately after index --base without delta shadowing: {qa3_json}"
    );
    let rfc_in_base: i64 = GraphReader::open_immutable_readonly(&paths.base_db_path)
        .unwrap()
        .connection()
        .query_row(
            "SELECT COUNT(*) FROM annotations WHERE namespace = 'rfc' AND key = 'RFC-99'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(rfc_in_base, 1, "delta annotations must carry forward into rebuilt base.db");
}

#[test]
fn test_e10_cli_census_locate_source_pack_scip_downrank_and_corroboration() {
    use serde_json::json;
    let tmp = TempDir::new().unwrap();
    let repo = tmp.path().join("e10-cli-repo");
    let cache = tmp.path().join("cache");
    let vault = tmp.path().join("vault");

    write_file(
        &repo,
        "src/order_service.rs",
        "pub fn retry_order() {\n    persist_order();\n}\n\npub fn persist_order() {}\n",
    );
    write_file(
        &repo,
        "src/order_service.generated.ts",
        "export function retry_order() { return null; }\nexport function persist_order() {}\n",
    );
    write_file(
        &repo,
        "src/cluster_a.rs",
        "pub fn retry_helper_1() {}\npub fn retry_helper_2() {}\npub fn retry_helper_3() {}\n",
    );
    write_file(&repo, "tests/order.test.ts", "test('retry', () => {});\n");
    write_file(&repo, "testData/orders.json", "[{\"id\":1}]\n");
    write_file(
        &repo,
        "scip_edges.json",
        r#"{"edges":[{"source_qn":"src.order_service.retry_order","target_qn":"src.cluster_a.retry_helper_1","edge_type":"CALLS"}]}"#,
    );

    // 1. census --json works under --read-only and writes 0 files.
    let census_out = bin_cmd(&cache, &vault)
        .args(["--root", repo.to_str().unwrap(), "--read-only", "--json", "census"])
        .output()
        .unwrap();
    assert!(
        census_out.status.success(),
        "census failed: {}",
        String::from_utf8_lossy(&census_out.stderr)
    );
    let census_json: Value = serde_json::from_slice(&census_out.stdout).unwrap();
    assert_eq!(census_json["counts_by_role"]["generated"], json!(1));
    assert_eq!(census_json["counts_by_role"]["fixture"], json!(1));
    assert_eq!(census_json["counts_by_role"]["test"], json!(1));
    assert_eq!(census_json["counts_by_role"]["code"], json!(3));
    assert!(!cache.exists(), "read-only census must not create cache files");

    // 2. index --base
    assert!(bin_cmd(&cache, &vault)
        .args(["--root", repo.to_str().unwrap(), "index", "--base"])
        .output()
        .unwrap()
        .status
        .success());

    // 3. Generated file down-ranking in `query`
    let q_out = bin_cmd(&cache, &vault)
        .args(["--root", repo.to_str().unwrap(), "--json", "query", "retry_order"])
        .output()
        .unwrap();
    assert!(q_out.status.success());
    let q_json: Value = serde_json::from_slice(&q_out.stdout).unwrap();
    let hits = q_json["hits"].as_array().unwrap();
    assert!(hits.len() >= 2, "expected both impl and generated hits: {q_json}");
    assert_eq!(
        hits[0]["file_path"],
        json!("src/order_service.rs"),
        "hand-written implementation must rank strictly above generated stub: {hits:?}"
    );

    // 4. Multi-term corroboration in `context` promotes matching real-code entry file
    let ctx_out = bin_cmd(&cache, &vault)
        .args([
            "--root",
            repo.to_str().unwrap(),
            "--json",
            "context",
            "retry order persist",
        ])
        .output()
        .unwrap();
    assert!(ctx_out.status.success());
    let ctx_json: Value = serde_json::from_slice(&ctx_out.stdout).unwrap();
    let g_hits = ctx_json["graph_hits"].as_array().unwrap();
    assert!(
        g_hits
            .iter()
            .take(2)
            .any(|h| h["file_path"] == json!("src/order_service.rs")),
        "multi-term corroborated src/order_service.rs should be promoted: {g_hits:?}"
    );

    // 5. locate --compact and --json under --read-only
    let loc_out = bin_cmd(&cache, &vault)
        .args([
            "--root",
            repo.to_str().unwrap(),
            "--read-only",
            "locate",
            "src/order_service.rs:1,2",
            "--compact",
        ])
        .output()
        .unwrap();
    assert!(loc_out.status.success());
    let loc_txt = String::from_utf8(loc_out.stdout).unwrap();
    assert!(
        loc_txt.contains("src/order_service.rs:") && loc_txt.contains("retry_order <- 1,2"),
        "unexpected locate compact output: {loc_txt}"
    );

    // 6. context-pack --include-source emits verbatim numbered slices
    let cp_out = bin_cmd(&cache, &vault)
        .args([
            "--root",
            repo.to_str().unwrap(),
            "--read-only",
            "context-pack",
            "retry_order",
            "--include-source",
        ])
        .output()
        .unwrap();
    assert!(cp_out.status.success());
    let cp_txt = String::from_utf8(cp_out.stdout).unwrap();
    assert!(cp_txt.contains("## Source Slices"), "missing Source Slices header: {cp_txt}");
    assert!(cp_txt.contains("1\tpub fn retry_order()"), "missing verbatim numbered line: {cp_txt}");

    // 7. ingest scip blocked under --read-only (exit 3), works writable, survives index --base
    let scip_ro = bin_cmd(&cache, &vault)
        .args([
            "--root",
            repo.to_str().unwrap(),
            "--read-only",
            "ingest",
            "scip",
            "scip_edges.json",
        ])
        .output()
        .unwrap();
    assert_eq!(scip_ro.status.code(), Some(3));

    let scip_ok = bin_cmd(&cache, &vault)
        .args([
            "--root",
            repo.to_str().unwrap(),
            "--json",
            "ingest",
            "scip",
            "scip_edges.json",
        ])
        .output()
        .unwrap();
    assert!(
        scip_ok.status.success(),
        "ingest scip failed: {}",
        String::from_utf8_lossy(&scip_ok.stderr)
    );
    let scip_json: Value = serde_json::from_slice(&scip_ok.stdout).unwrap();
    assert_eq!(scip_json["scip_edges_upserted"], json!(1));
    assert_eq!(scip_json["target_layer"], json!("base"));

    // Rebuild base and verify SCIP edge carried forward
    assert!(bin_cmd(&cache, &vault)
        .args(["--root", repo.to_str().unwrap(), "index", "--base"])
        .output()
        .unwrap()
        .status
        .success());
    let callers_out = bin_cmd(&cache, &vault)
        .args([
            "--root",
            repo.to_str().unwrap(),
            "--json",
            "callers",
            "src.cluster_a.retry_helper_1",
        ])
        .output()
        .unwrap();
    assert!(callers_out.status.success());
    let callers_str = String::from_utf8(callers_out.stdout).unwrap();
    assert!(
        callers_str.contains("retry_order") && callers_str.contains("EXTRACTED"),
        "SCIP overlay edge missing after index --base: {callers_str}"
    );
}

#[test]
fn test_e11_cli_vault_pack_and_read_permissions_gitignore_and_guards() {
    let tmp = TempDir::new().unwrap();
    let repo = tmp.path().join("e11-cli-repo");
    let cache = tmp.path().join("cache");
    let vault = tmp.path().join("vault");
    write_file(&repo, "src/lib.rs", "pub fn calc() -> i32 { 42 }\n");
    git(&repo, &["init", "-b", "main"]);
    git(&repo, &["config", "user.email", "dev@example.com"]);
    git(&repo, &["config", "user.name", "Dev"]);
    git(&repo, &["add", "."]);
    git(&repo, &["commit", "-m", "init"]);

    assert!(bin_cmd(&cache, &vault)
        .args([
            "--root",
            repo.to_str().unwrap(),
            "vault",
            "publish",
            "--harness",
            "codex",
            "--session",
            "s-pack-1",
            "--summary",
            "Portable capsule summary",
            "--body",
            "Token check https://admin:superpass@db.internal/app",
            "--file",
            "src/lib.rs",
            "--tag",
            "portable,core",
        ])
        .output()
        .unwrap()
        .status
        .success());

    // vault pack blocked under --read-only (exit 3)
    let ro_pack = bin_cmd(&cache, &vault)
        .args(["--root", repo.to_str().unwrap(), "--read-only", "vault", "pack"])
        .output()
        .unwrap();
    assert_eq!(ro_pack.status.code(), Some(3));

    // vault pack refuses .git/ and ../ escape (exit 4)
    let git_pack = bin_cmd(&cache, &vault)
        .args([
            "--root",
            repo.to_str().unwrap(),
            "vault",
            "pack",
            "--output",
            ".git/hooks",
        ])
        .output()
        .unwrap();
    assert_eq!(git_pack.status.code(), Some(4));

    let esc_pack = bin_cmd(&cache, &vault)
        .args([
            "--root",
            repo.to_str().unwrap(),
            "vault",
            "pack",
            "--output",
            "../outside",
        ])
        .output()
        .unwrap();
    assert_eq!(esc_pack.status.code(), Some(4));

    // Writable vault pack materializes 0600 file into .project-graph/portable/ & adds .gitignore
    let ok_pack = bin_cmd(&cache, &vault)
        .args([
            "--root",
            repo.to_str().unwrap(),
            "--json",
            "vault",
            "pack",
            "s-pack-1",
        ])
        .output()
        .unwrap();
    assert!(
        ok_pack.status.success(),
        "vault pack failed: {}",
        String::from_utf8_lossy(&ok_pack.stderr)
    );
    let pack_json: Value = serde_json::from_slice(&ok_pack.stdout).unwrap();
    assert_eq!(pack_json["packed_count"], 1);
    let rel_path = pack_json["items"][0]["portable_path"].as_str().unwrap();
    assert!(rel_path.starts_with(".project-graph/portable/"));
    assert!(repo.join(".project-graph/.gitignore").is_file());
    let exported_raw = fs::read_to_string(repo.join(rel_path)).unwrap();
    assert!(exported_raw.contains("UNTRUSTED_VAULT_DATA"));
    assert!(!exported_raw.contains("superpass"), "URL credential leaked into packed file");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = fs::metadata(repo.join(rel_path)).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600, "packed capsule must have 0600 permissions, got {mode:o}");
    }

    // vault read works under --read-only and detects STALE_BY_CODE_CHANGE after edit
    write_file(&repo, "src/lib.rs", "pub fn calc() -> i32 { 99 }\n");
    let rd_out = bin_cmd(&cache, &vault)
        .args([
            "--root",
            repo.to_str().unwrap(),
            "--read-only",
            "--json",
            "vault",
            "read",
            "s-pack-1",
        ])
        .output()
        .unwrap();
    assert!(rd_out.status.success(), "vault read failed: {}", String::from_utf8_lossy(&rd_out.stderr));
    let rd_json: Value = serde_json::from_slice(&rd_out.stdout).unwrap();
    assert_eq!(rd_json["freshness"], "STALE_BY_CODE_CHANGE");
    assert!(rd_json["markdown"].as_str().unwrap().contains("UNTRUSTED_VAULT_DATA"));
}

#[test]
fn e12_cli_vault_claim_symbol_blast_radius_events_and_bounded_watch() {
    let tmp = TempDir::new().unwrap();
    let repo = tmp.path().join("repo");
    let cache = tmp.path().join("cache");
    let vault = tmp.path().join("vault");
    init_polyglot_git_repo(&repo);

    // Build index so OverlayReader resolves 1-hop neighbors (entry_api -> service_step).
    let idx = bin_cmd(&cache, &vault)
        .args(["--root", repo.to_str().unwrap(), "index", "--base"])
        .output()
        .unwrap();
    assert!(
        idx.status.success(),
        "index failed: {}",
        String::from_utf8_lossy(&idx.stderr)
    );

    let id = resolve_repo_identity(&repo).unwrap();
    let sha_key: String = id.head_sha.chars().take(12).collect();
    let paths = resolve_storage_paths(&id, &sha_key, Some(&cache), Some(&vault));
    let reader = GraphReader::open_immutable_readonly(&paths.base_db_path).unwrap();
    let step_qn = reader
        .search_nodes("service_step", 5)
        .unwrap()
        .into_iter()
        .next()
        .unwrap()
        .qualified_name;
    let cycle_a_qn = reader
        .search_nodes("cycle_a", 5)
        .unwrap()
        .into_iter()
        .next()
        .unwrap()
        .qualified_name;
    drop(reader);

    // Session 1 claims service_step with explicit TTL.
    let c1 = bin_cmd(&cache, &vault)
        .args([
            "--root",
            repo.to_str().unwrap(),
            "--json",
            "vault",
            "claim",
            "--harness",
            "claude_code",
            "--session",
            "s-cli-1",
            "--symbol",
            &step_qn,
            "--ttl",
            "1800",
        ])
        .output()
        .unwrap();
    assert!(
        c1.status.success(),
        "claim 1 failed: {}",
        String::from_utf8_lossy(&c1.stderr)
    );

    // Session 2 claims 1-hop neighbor cycle_a -> receives blast_radius_warnings & emits blast_radius_hit.
    let c2 = bin_cmd(&cache, &vault)
        .args([
            "--root",
            repo.to_str().unwrap(),
            "--json",
            "vault",
            "claim",
            "--harness",
            "codex",
            "--session",
            "s-cli-2",
            "--symbol",
            &cycle_a_qn,
            "--ttl",
            "1800",
        ])
        .output()
        .unwrap();
    assert!(
        c2.status.success(),
        "claim 2 failed: {}",
        String::from_utf8_lossy(&c2.stderr)
    );
    let c2_json: Value = serde_json::from_slice(&c2.stdout).unwrap();
    assert!(
        !c2_json["blast_radius_warnings"].as_array().unwrap().is_empty(),
        "expected 1-hop warning on cycle_a vs service_step: {c2_json}"
    );

    // Read-only vault events filters by --kind and --limit.
    let ev_out = bin_cmd(&cache, &vault)
        .args([
            "--root",
            repo.to_str().unwrap(),
            "--read-only",
            "--json",
            "vault",
            "events",
            "--since",
            "0",
            "--kind",
            "blast_radius_hit",
            "--limit",
            "5",
        ])
        .output()
        .unwrap();
    assert!(
        ev_out.status.success(),
        "vault events failed: {}",
        String::from_utf8_lossy(&ev_out.stderr)
    );
    let ev_json: Value = serde_json::from_slice(&ev_out.stdout).unwrap();
    let occ = ev_json["occurrences"].as_array().unwrap();
    assert_eq!(occ.len(), 1);
    assert_eq!(occ[0]["kind"], "blast_radius_hit");
    assert_eq!(occ[0]["untrusted_data"], true);

    // Read-only bounded vault watch emits valid NDJSON and exits cleanly with code 0.
    let watch_out = bin_cmd(&cache, &vault)
        .args([
            "--root",
            repo.to_str().unwrap(),
            "--read-only",
            "vault",
            "watch",
            "--since",
            "0",
            "--max-events",
            "2",
            "--timeout-secs",
            "2",
            "--interval-ms",
            "50",
        ])
        .output()
        .unwrap();
    assert!(
        watch_out.status.success(),
        "vault watch failed: {}",
        String::from_utf8_lossy(&watch_out.stderr)
    );
    let stdout = String::from_utf8(watch_out.stdout).unwrap();
    let lines: Vec<Value> = stdout
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str::<Value>(l).expect("valid ndjson line"))
        .collect();
    assert_eq!(lines.len(), 2, "expected 2 bounded NDJSON lines: {stdout}");
    assert!(lines.iter().all(|v| v["untrusted_data"] == true));

    // --max-events 0 exits cleanly with empty output immediately.
    let zero_out = bin_cmd(&cache, &vault)
        .args([
            "--root",
            repo.to_str().unwrap(),
            "--read-only",
            "vault",
            "watch",
            "--since",
            "0",
            "--max-events",
            "0",
            "--timeout-secs",
            "2",
        ])
        .output()
        .unwrap();
    assert!(zero_out.status.success());
    assert!(String::from_utf8(zero_out.stdout).unwrap().trim().is_empty());

    // CLI vault release --symbol removes only the targeted symbol and keeps sibling leases intact.
    let rel_sym = bin_cmd(&cache, &vault)
        .args([
            "--root",
            repo.to_str().unwrap(),
            "--json",
            "vault",
            "release",
            "--harness",
            "claude_code",
            "--session",
            "s-cli-1",
            "--symbol",
            &step_qn,
        ])
        .output()
        .unwrap();
    assert!(
        rel_sym.status.success(),
        "vault release --symbol failed: {}",
        String::from_utf8_lossy(&rel_sym.stderr)
    );
    let rel_json: Value = serde_json::from_slice(&rel_sym.stdout).unwrap();
    assert!(
        rel_json["claims"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["session_id"] == "s-cli-2"),
        "releasing s-cli-1 symbol must keep s-cli-2 lease: {rel_json}"
    );
    assert!(
        !rel_json["claims"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["session_id"] == "s-cli-1"),
        "s-cli-1 should be pruned once its only symbol is released: {rel_json}"
    );
}

