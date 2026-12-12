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

