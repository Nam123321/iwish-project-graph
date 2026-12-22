use pg_core::sha256_hex;
use pg_vault::{
    bridge_native_artifacts, create_checkpoint, create_checkpoint_with_options,
    evaluate_freshness, list_pattern_entries, publish_pattern_entry, read_artifact_bridge,
    read_pattern_entry, refresh_bridge_pointer, register_native_artifact_pointer, search_vault,
    snapshot_code_refs, sync_vault_index, BridgeRefreshInput, CheckpointInput, FreshnessStatus,
    VaultError, VaultPatternEntry, VaultPatternKind, VaultSearchFilters,
};
use std::fs;
use std::os::unix::fs::symlink;
use std::path::Path;
use tempfile::TempDir;

fn write_file(root: &Path, rel: &str, content: &str) {
    let p = root.join(rel);
    if let Some(parent) = p.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(p, content).unwrap();
}

#[test]
fn six_vault_patterns_roundtrip_redaction_fts5_and_layer1_fallback() {
    let tmp = TempDir::new().unwrap();
    let repo = tmp.path().join("repo");
    let vault = tmp.path().join("vault");
    write_file(&repo, "src/auth.rs", "pub fn verify_token() -> bool { true }\n");

    let code_refs = snapshot_code_refs(&repo, &["src/auth.rs".to_string()], &["src.auth.verify_token".to_string()]);
    assert_eq!(code_refs.len(), 1);

    for (idx, kind) in VaultPatternKind::all().into_iter().enumerate() {
        let entry = VaultPatternEntry {
            id: format!("pat-{idx}"),
            kind,
            title: format!("Pattern {} title sk-1234567890abcdef1234567890", kind.as_str()),
            harness_id: "codex".to_string(),
            session_id: "sess-1".to_string(),
            repo_id: "repo-test-01".to_string(),
            git_sha: "abc123def456".to_string(),
            branch: "main".to_string(),
            worktree_id: "wt-main".to_string(),
            status: if kind == VaultPatternKind::Garden {
                "seedling".to_string()
            } else {
                "active".to_string()
            },
            valid_from_sha: "abc123def456".to_string(),
            valid_to_sha: None,
            superseded_by: None,
            tags: vec![kind.as_str().to_string(), "auth".to_string()],
            touched_files: vec!["src/auth.rs".to_string()],
            touched_symbols: vec!["src.auth.verify_token".to_string()],
            code_refs: code_refs.clone(),
            native_artifact_refs: Vec::new(),
            updated_at: format!("2026-12-12T00:0{idx}:00Z"),
            summary: format!("Summary for {} pattern at /Users/alice/secret", kind.as_str()),
            body: format!("Body details for {} verify_token workflow.", kind.as_str()),
        };
        let written = publish_pattern_entry(&vault, &entry).unwrap();
        assert!(written.is_file());
    }

    let all = list_pattern_entries(&vault, None).unwrap();
    assert_eq!(all.len(), 6);

    // Verify secret & home path redaction
    let garden = read_pattern_entry(&vault, VaultPatternKind::Garden, None, "pat-5").unwrap();
    assert!(garden.untrusted_data);
    assert!(!garden.data.title.contains("sk-1234567890abcdef1234567890"));
    assert!(!garden.data.summary.contains("/Users/alice"));

    // Sync to SQLite FTS5 and verify search
    let stats = sync_vault_index(&vault).unwrap();
    assert_eq!(stats.total_docs, 6);

    let fts_hits = search_vault(
        &vault,
        "verify_token",
        &VaultSearchFilters {
            kind: Some("runbook".to_string()),
            ..Default::default()
        },
        5,
    )
    .unwrap();
    assert_eq!(fts_hits.len(), 1);
    assert_eq!(fts_hits[0].data.source_layer, "sqlite_fts5");
    assert_eq!(fts_hits[0].data.kind, "runbook");

    // Delete SQLite index and verify Layer-1 fallback still finds Garden entry
    fs::remove_file(vault.join("vault-index.sqlite")).unwrap();
    let l1_hits = search_vault(
        &vault,
        "verify_token",
        &VaultSearchFilters {
            kind: Some("garden".to_string()),
            ..Default::default()
        },
        5,
    )
    .unwrap();
    assert_eq!(l1_hits.len(), 1);
    assert_eq!(l1_hits[0].data.source_layer, "layer1_fallback");
}

#[test]
fn four_layer_bridge_zero_split_brain_and_stale_by_code_change_non_iwish_repo() {
    let tmp = TempDir::new().unwrap();
    // Plain non-Iwish repository (ZERO .iwish/ and ZERO specs/)
    let repo = tmp.path().join("plain-repo");
    let vault = tmp.path().join("vault");
    let brain = tmp.path().join("antigravity-brain");

    write_file(&repo, "src/app.py", "def run():\n    return 1\n");
    write_file(&repo, "src/util.py", "def helper():\n    return 2\n");
    write_file(
        &repo,
        "CLAUDE.md",
        "# Claude Guide\nPrimary entrypoint is `src/app.py` (`run`).\n",
    );
    write_file(
        &repo,
        "MEMORY.md",
        "# Claude Memory\nRemember `src/util.py` invariant.\n",
    );
    write_file(
        &repo,
        "AGENTS.md",
        "# Agents\nHelper module at `src/util.py`.\n",
    );
    write_file(
        &repo,
        ".omp/notes.md",
        "# OMP Notes\nTracks `src/app.py`.\n",
    );
    write_file(
        &repo,
        "README.md",
        "# Plain App\nSee `src/app.py` and [docs](docs/arch.md).\n",
    );
    write_file(&repo, "docs/arch.md", "# Arch\nCalls `src/util.py`.\n");
    write_file(
        &brain,
        "implementation_plan.md",
        "# Plan\nTouches `src/app.py`.\n",
    );

    let claude_sha_before = sha256_hex(&fs::read(repo.join("CLAUDE.md")).unwrap());
    let agents_sha_before = sha256_hex(&fs::read(repo.join("AGENTS.md")).unwrap());
    let brain_sha_before = sha256_hex(&fs::read(brain.join("implementation_plan.md")).unwrap());

    let rep = bridge_native_artifacts(
        &repo,
        &vault,
        std::slice::from_ref(&brain),
        "2026-12-12T00:00:00Z",
    )
    .unwrap();
    assert!(rep.scanned_native_artifacts >= 5);
    assert_eq!(rep.pointers_total, rep.scanned_native_artifacts);

    // Zero split-brain: native files untouched and NOT copied into vault/
    assert_eq!(
        sha256_hex(&fs::read(repo.join("CLAUDE.md")).unwrap()),
        claude_sha_before
    );
    assert_eq!(
        sha256_hex(&fs::read(repo.join("AGENTS.md")).unwrap()),
        agents_sha_before
    );
    assert_eq!(
        sha256_hex(&fs::read(brain.join("implementation_plan.md")).unwrap()),
        brain_sha_before
    );
    assert!(!vault.join("CLAUDE.md").exists());
    assert!(!vault.join("AGENTS.md").exists());

    let pointers = read_artifact_bridge(&vault).unwrap();
    assert!(pointers.iter().any(|p| p.harness_id == "claude_code" && p.source_path == "CLAUDE.md"));
    assert!(pointers.iter().any(|p| p.harness_id == "claude_code" && p.source_path == "MEMORY.md"));
    assert!(pointers.iter().any(|p| p.harness_id == "codex" && p.source_path == "AGENTS.md"));
    assert!(pointers.iter().any(|p| p.harness_id == "omp" && p.source_path == ".omp/notes.md"));
    assert!(pointers.iter().any(|p| p.harness_id == "antigravity"));

    // Create checkpoint referencing src/app.py & CLAUDE.md
    let cp = create_checkpoint(
        &repo,
        &vault,
        None,
        &CheckpointInput {
            checkpoint_id: Some("cp-plain-1".to_string()),
            pattern: None,
            title: None,
            status: None,
            tags: Vec::new(),
            repo_id: "repo-plain".to_string(),
            git_sha: "sha111".to_string(),
            supersedes: None,
            harness_id: "claude_code".to_string(),
            session_id: "s-plain".to_string(),
            goal: "Refactor run() cleanly".to_string(),
            completed_steps: vec!["Read CLAUDE.md".to_string()],
            next_steps: vec!["Update src/app.py".to_string()],
            blockers: Vec::new(),
            touched_files: vec!["src/app.py".to_string()],
            touched_symbols: vec!["src.app.run".to_string()],
            native_artifact_path: Some("CLAUDE.md".to_string()),
            branch: "main".to_string(),
            worktree_id: "wt-main".to_string(),
            updated_at: "2026-12-12T00:01:00Z".to_string(),
        },
    )
    .unwrap();
    assert_eq!(cp.code_refs_count, 1);

    // Bi-temporal supersede: cp-plain-2 supersedes cp-plain-1
    let cp2 = create_checkpoint(
        &repo,
        &vault,
        None,
        &CheckpointInput {
            checkpoint_id: Some("cp-plain-2".to_string()),
            pattern: None,
            title: None,
            status: None,
            tags: Vec::new(),
            repo_id: "repo-plain".to_string(),
            git_sha: "sha222".to_string(),
            supersedes: Some("cp-plain-1".to_string()),
            harness_id: "claude_code".to_string(),
            session_id: "s-plain-2".to_string(),
            goal: "Finalize run() v2".to_string(),
            completed_steps: Vec::new(),
            next_steps: Vec::new(),
            blockers: Vec::new(),
            touched_files: vec!["src/app.py".to_string()],
            touched_symbols: vec!["src.app.run".to_string()],
            native_artifact_path: None,
            branch: "main".to_string(),
            worktree_id: "wt-main".to_string(),
            updated_at: "2026-12-12T00:02:00Z".to_string(),
        },
    )
    .unwrap();
    assert_eq!(cp2.superseded_id.as_deref(), Some("cp-plain-1"));
    let old_cp = read_pattern_entry(&vault, VaultPatternKind::Checkpoint, Some("claude_code"), "cp-plain-1").unwrap();
    assert_eq!(old_cp.data.status, "superseded");
    assert_eq!(old_cp.data.superseded_by.as_deref(), Some("cp-plain-2"));
    assert_eq!(old_cp.data.valid_to_sha.as_deref(), Some("sha222"));

    // Freshness before code edit -> FRESH
    let fresh_before = evaluate_freshness(&repo, &vault, None, None).unwrap();
    assert_eq!(fresh_before.stale_by_code_change_count, 0);
    assert!(fresh_before
        .items
        .iter()
        .any(|i| i.item_id == "checkpoint:claude_code:cp-plain-1" && i.status == FreshnessStatus::Fresh));

    // Edit src/app.py on disk -> STALE_BY_CODE_CHANGE triggers deterministically!
    write_file(&repo, "src/app.py", "def run():\n    return 42\n");
    let fresh_after = evaluate_freshness(&repo, &vault, None, None).unwrap();
    assert!(fresh_after.stale_by_code_change_count >= 2);
    let cp_item = fresh_after
        .items
        .iter()
        .find(|i| i.item_id == "checkpoint:claude_code:cp-plain-1")
        .unwrap();
    assert_eq!(cp_item.status, FreshnessStatus::StaleByCodeChange);
    assert_eq!(cp_item.stale_files, vec!["src/app.py".to_string()]);
}

#[test]
fn bridge_rejects_arbitrary_external_file_and_checkpoint_supersedes_cross_harness() {
    let tmp = TempDir::new().unwrap();
    let repo = tmp.path().join("repo");
    let vault = tmp.path().join("vault");
    let outside = tmp.path().join("outside_secret.txt");
    write_file(&repo, "src/lib.rs", "pub fn alpha() {}\n");
    fs::write(&outside, "PRIVATE KEY MATERIAL").unwrap();

    // Arbitrary out-of-repo file outside allowed native app dirs must be rejected.
    let res = register_native_artifact_pointer(
        &repo,
        &vault,
        "custom_app",
        outside.to_str().unwrap(),
        &[],
        &[],
        "2026-12-12T00:00:00Z",
    );
    assert!(
        matches!(res, Err(VaultError::PathEscape(_))),
        "expected PathEscape for arbitrary outside file, got: {res:?}"
    );

    // Cross-harness Decision supersession via create_checkpoint_with_options + supersedes_harness.
    let code_refs = snapshot_code_refs(&repo, &["src/lib.rs".to_string()], &[]);
    publish_pattern_entry(
        &vault,
        &VaultPatternEntry {
            id: "dec-cross-1".to_string(),
            kind: VaultPatternKind::Decision,
            title: "Original CLI decision".to_string(),
            harness_id: "cli".to_string(),
            session_id: "s0".to_string(),
            repo_id: "repo-sec".to_string(),
            git_sha: "sha001".to_string(),
            branch: "main".to_string(),
            worktree_id: "wt-main".to_string(),
            status: "active".to_string(),
            valid_from_sha: "sha001".to_string(),
            valid_to_sha: None,
            superseded_by: None,
            tags: vec!["arch".to_string()],
            touched_files: vec!["src/lib.rs".to_string()],
            touched_symbols: Vec::new(),
            code_refs,
            native_artifact_refs: Vec::new(),
            updated_at: "2026-12-12T00:00:00Z".to_string(),
            summary: "CLI decision".to_string(),
            body: "Initial choice".to_string(),
        },
    )
    .unwrap();

    let cp = create_checkpoint_with_options(
        &repo,
        &vault,
        None,
        &CheckpointInput {
            checkpoint_id: Some("cp-reconcile-1".to_string()),
            pattern: Some("decision".to_string()),
            title: None,
            status: None,
            tags: Vec::new(),
            repo_id: "repo-sec".to_string(),
            git_sha: "sha002".to_string(),
            supersedes: Some("dec-cross-1".to_string()),
            harness_id: "live_ui".to_string(),
            session_id: "sync-ui".to_string(),
            goal: "Reconcile stale dec-cross-1".to_string(),
            completed_steps: Vec::new(),
            next_steps: Vec::new(),
            blockers: Vec::new(),
            touched_files: vec!["src/lib.rs".to_string()],
            touched_symbols: Vec::new(),
            native_artifact_path: None,
            branch: "main".to_string(),
            worktree_id: "wt-main".to_string(),
            updated_at: "2026-12-12T00:05:00Z".to_string(),
        },
        Some("cli"),
        Some("Reconciled after edit"),
    )
    .unwrap();
    assert_eq!(cp.superseded_id.as_deref(), Some("dec-cross-1"));
    let updated =
        read_pattern_entry(&vault, VaultPatternKind::Decision, Some("cli"), "dec-cross-1").unwrap();
    assert_eq!(updated.data.status, "superseded");
    assert_eq!(updated.data.superseded_by.as_deref(), Some("cp-reconcile-1"));
}

#[test]
fn relative_escaping_symlink_rejected_and_bridge_pointer_refreshes() {
    let tmp = TempDir::new().unwrap();
    let repo = tmp.path().join("repo");
    let vault = tmp.path().join("vault");
    let outside = tmp.path().join("outside_target.md");
    write_file(&repo, "src/lib.rs", "pub fn alpha() {}\n");
    write_file(&repo, "CLAUDE.md", "# Notes\nUses `src/lib.rs`.\n");
    fs::write(&outside, "# Secret outside\n").unwrap();
    symlink(&outside, repo.join("escape_link.md")).unwrap();

    // Escaping relative symlink inside repo must fail with PathEscape regardless of CWD
    let esc = register_native_artifact_pointer(
        &repo,
        &vault,
        "claude_code",
        "escape_link.md",
        &[],
        &[],
        "2026-12-12T00:00:00Z",
    );
    assert!(
        matches!(
            esc,
            Err(VaultError::PathEscape(_) | VaultError::Core(pg_core::CoreError::PathEscape(_)))
        ),
        "got: {esc:?}"
    );

    // Register in-repo bridge pointer, modify linked code -> STALE, then refresh in place -> FRESH
    let bridge = register_native_artifact_pointer(
        &repo,
        &vault,
        "claude_code",
        "CLAUDE.md",
        &["src/lib.rs".to_string()],
        &[],
        "2026-12-12T00:00:00Z",
    )
    .unwrap();

    write_file(&repo, "src/lib.rs", "pub fn alpha() -> i32 { 7 }\n");
    let before = evaluate_freshness(&repo, &vault, None, None).unwrap();
    assert_eq!(before.stale_by_code_change_count, 1);

    let linked = vec!["src/lib.rs".to_string()];
    let refreshed = refresh_bridge_pointer(
        &repo,
        &vault,
        &BridgeRefreshInput {
            pointer_id: &bridge.pointer_id,
            linked_files: &linked,
            linked_symbols: &[],
            repo_id: "repo-b",
            git_sha: "sha002",
            captured_at: "2026-12-12T00:05:00Z",
        },
    )
    .unwrap()
    .expect("bridge pointer should exist");
    assert_eq!(refreshed.pointer_id, bridge.pointer_id);

    let after = evaluate_freshness(&repo, &vault, None, None).unwrap();
    assert_eq!(after.stale_by_code_change_count, 0);
    assert_eq!(read_artifact_bridge(&vault).unwrap().len(), 1);
}
