use pg_core::{
    format_unix_secs_rfc3339, redact_secrets_and_paths, resolve_repo_identity,
    resolve_storage_paths, walk_workspace, CoreError, CoverageKind, ProjectGraphConfig,
    WorkspaceJail,
};
use std::fs;
use std::os::unix::fs::symlink;
use std::path::Path;
use std::process::Command;
use tempfile::TempDir;

fn git(cwd: &Path, args: &[&str]) {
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
}

#[test]
fn test_linked_worktrees_share_repo_id_with_distinct_worktree_ids() {
    let tmp = TempDir::new().expect("tempdir");
    let main_repo = tmp.path().join("repo-main");
    let wt_repo = tmp.path().join("repo-wtb");
    fs::create_dir_all(&main_repo).unwrap();

    git(&main_repo, &["init", "-b", "main"]);
    git(&main_repo, &["config", "user.email", "test@example.com"]);
    git(&main_repo, &["config", "user.name", "Test User"]);
    fs::write(main_repo.join("lib.rs"), "pub fn hello() {}\n").unwrap();
    git(&main_repo, &["add", "."]);
    git(&main_repo, &["commit", "-m", "init"]);
    git(
        &main_repo,
        &["worktree", "add", "-b", "feat/wtb", wt_repo.to_str().unwrap()],
    );

    let id_main = resolve_repo_identity(&main_repo).expect("main id");
    let id_wtb = resolve_repo_identity(&wt_repo).expect("wtb id");

    assert_eq!(id_main.repo_id, id_wtb.repo_id);
    assert!(!id_main.is_linked_worktree);
    assert!(id_wtb.is_linked_worktree);
    assert_ne!(id_main.worktree_id, id_wtb.worktree_id);

    let custom_cache = tmp.path().join("cache");
    let p_main = resolve_storage_paths(&id_main, "abc123", Some(&custom_cache), None);
    let p_wtb = resolve_storage_paths(&id_wtb, "abc123", Some(&custom_cache), None);
    assert_eq!(p_main.base_db_path, p_wtb.base_db_path);
    assert_ne!(p_main.delta_db_path, p_wtb.delta_db_path);
    assert_eq!(p_main.vault_root, p_wtb.vault_root);
}

#[test]
fn test_nongit_dirs_with_identical_basenames_never_collide() {
    let tmp = TempDir::new().expect("tempdir");
    let app_a = tmp.path().join("work").join("app");
    let app_b = tmp.path().join("personal").join("app");
    fs::create_dir_all(&app_a).unwrap();
    fs::create_dir_all(&app_b).unwrap();

    let id_a = resolve_repo_identity(&app_a).expect("app a");
    let id_b = resolve_repo_identity(&app_b).expect("app b");
    assert_ne!(id_a.repo_id, id_b.repo_id);
}

#[test]
fn test_workspace_jail_blocks_parent_traversal_and_symlink_escapes() {
    let tmp = TempDir::new().expect("tempdir");
    let root = tmp.path().join("sandbox");
    let outside = tmp.path().join("outside-secret.txt");
    fs::create_dir_all(&root).unwrap();
    fs::write(&outside, "secret-data").unwrap();
    symlink(&outside, root.join("escape-link.txt")).unwrap();

    let jail = WorkspaceJail::new(&root).expect("jail");
    let err_trav = jail.resolve(Path::new("../outside-secret.txt")).unwrap_err();
    assert!(matches!(err_trav, CoreError::PathEscape(_)));

    let err_sym = jail.resolve(Path::new("escape-link.txt")).unwrap_err();
    assert!(matches!(err_sym, CoreError::PathEscape(_)));

    fs::write(root.join("ok.rs"), "fn ok() {}").unwrap();
    assert!(jail.resolve(Path::new("ok.rs")).is_ok());
}

#[test]
fn test_walker_skips_sensitive_files_and_large_json_catalogs_with_coverage() {
    let tmp = TempDir::new().expect("tempdir");
    let root = tmp.path().join("ws");
    fs::create_dir_all(root.join("src")).unwrap();
    fs::create_dir_all(root.join("data")).unwrap();

    fs::write(root.join("src/main.rs"), "fn main() {}\n").unwrap();
    fs::write(root.join(".env"), "API_KEY=secret\n").unwrap();
    let big_json = format!("{{\"items\":[{}]}}", "\"x\",".repeat(60_000));
    fs::write(root.join("data/catalog.json"), big_json).unwrap();
    fs::write(root.join("data/small.json"), "{\"ok\":true}\n").unwrap();

    let res = walk_workspace(&root, &ProjectGraphConfig::default()).expect("walk");
    let rels: Vec<&str> = res.files.iter().map(|f| f.rel_path.as_str()).collect();
    assert_eq!(rels, vec!["data/small.json", "src/main.rs"]);

    assert!(res
        .skipped
        .iter()
        .any(|s| s.rel_path == ".env" && s.kind == CoverageKind::SkippedSensitive));
    assert!(res
        .skipped
        .iter()
        .any(|s| s.rel_path == "data/catalog.json" && s.kind == CoverageKind::SkippedCatalog));
}

#[test]
fn test_redactor_scrubs_secrets_and_workstation_home_paths() {
    let raw = "Authorization: Bearer super_secret_token_999 path=/Users/alice/dev/repo sk-proj-1234567890abcdefghij";
    let clean = redact_secrets_and_paths(raw);
    assert!(!clean.contains("super_secret_token_999"));
    assert!(!clean.contains("alice"));
    assert!(!clean.contains("sk-proj-1234567890"));
    assert!(clean.contains("/Users/[REDACTED_USER]/dev/repo"));
}

#[test]
fn test_redactor_scrubs_high_entropy_secret_but_keeps_sha256_and_symbols() {
    let secret = "Z9xQ7mKp3vLw8RtY2bNc6HdF4sGj0AeU";
    let sha = "a1b2c3d4e5f60718293a4b5c6d7e8f90a1b2c3d4e5f60718293a4b5c6d7e8f90";
    let sym = "OrderRepositoryServiceHandler";
    let raw = format!("key={secret} commit={sha} fn={sym}");
    let clean = redact_secrets_and_paths(&raw);
    assert!(!clean.contains(secret), "high-entropy token leaked: {clean}");
    assert!(clean.contains("[REDACTED_HIGH_ENTROPY]"));
    assert!(clean.contains(sha), "hex SHA should not be scrubbed: {clean}");
    assert!(clean.contains(sym), "code symbol should not be scrubbed: {clean}");
}

#[test]
fn test_hardlinks_dangling_symlink_and_rfc3339_formatting() {
    assert_eq!(format_unix_secs_rfc3339(0), "1970-01-01T00:00:00Z");
    assert_eq!(format_unix_secs_rfc3339(1_709_164_800), "2024-02-29T00:00:00Z");

    let tmp = TempDir::new().expect("tempdir");
    let root = tmp.path().join("repo");
    fs::create_dir_all(root.join("src")).unwrap();
    fs::write(root.join("src/orig.rs"), "pub fn orig() {}\n").unwrap();
    fs::hard_link(root.join("src/orig.rs"), root.join("src/linked.rs")).unwrap();

    // Dangling symlink pointing outside the workspace root must be rejected cleanly.
    symlink("/nonexistent/secret.rs", root.join("src/dangling.rs")).unwrap();
    let jail = WorkspaceJail::new(&root).unwrap();
    assert!(matches!(
        jail.resolve(Path::new("src/dangling.rs")),
        Err(CoreError::PathEscape(_))
    ));

    let res = walk_workspace(&root, &ProjectGraphConfig::default()).expect("walk");
    assert!(
        res.skipped
            .iter()
            .any(|s| s.kind == CoverageKind::SkippedHardlink),
        "hardlinked regular files must be recorded as SkippedHardlink: {:?}",
        res.skipped
    );
}

#[test]
fn test_e10_source_slice_and_census_invariants() {
    use pg_core::{
        classify_corpus_file, read_verified_source_slices, run_corpus_census, sha256_hex,
        AdaptiveSourceBudget, CorpusFileRole, SourceFreshness,
    };

    let tmp = TempDir::new().expect("tempdir");
    let root = tmp.path().join("repo");
    fs::create_dir_all(root.join("src")).unwrap();
    fs::create_dir_all(root.join("tests")).unwrap();
    fs::create_dir_all(root.join("testData")).unwrap();

    let secret_tok = format!("{}-secretvalue1234567890abcd", "sk");
    let home_lit = format!("/{}/alice/work/repo", "Users");
    let body = format!(
        "pub fn alpha() {{\n    let _k = \"{secret_tok}\";\n    let _p = \"{home_lit}\";\n}}\n"
    );
    fs::write(root.join("src/app.rs"), &body).unwrap();
    fs::write(root.join("src/api.generated.ts"), "export const x = 1;\n").unwrap();
    fs::write(root.join("tests/app.test.ts"), "it('ok', () => {});\n").unwrap();
    fs::write(root.join("testData/sample.json"), "{\"a\":1}\n").unwrap();

    // Census must classify all 4 roles read-only with 0 writes.
    assert_eq!(classify_corpus_file("src/app.rs"), CorpusFileRole::Code);
    assert_eq!(classify_corpus_file("tests/app.test.ts"), CorpusFileRole::Test);
    assert_eq!(classify_corpus_file("testData/sample.json"), CorpusFileRole::Fixture);
    assert_eq!(classify_corpus_file("src/api.generated.ts"), CorpusFileRole::Generated);

    let report = run_corpus_census(&root, &ProjectGraphConfig::default()).expect("census");
    assert_eq!(report.total_files, 4);
    assert_eq!(report.counts_by_role.get("code"), Some(&1));
    assert_eq!(report.counts_by_role.get("test"), Some(&1));
    assert_eq!(report.counts_by_role.get("fixture"), Some(&1));
    assert_eq!(report.counts_by_role.get("generated"), Some(&1));
    assert!(report.bloat_warning, "50% fixture+generated must trigger bloat_warning");
    assert!(!report.recommended_pgignore.is_empty());
    assert!(!root.join(".project-graph").exists(), "census must write 0 files");

    // Adaptive inline source budget tiers are monotonic.
    let small = AdaptiveSourceBudget::for_indexed_files(50);
    let med = AdaptiveSourceBudget::for_indexed_files(250);
    let large = AdaptiveSourceBudget::for_indexed_files(1_200);
    let huge = AdaptiveSourceBudget::for_indexed_files(6_000);
    assert_eq!(small.max_output_chars, 13_000);
    assert_eq!(med.max_output_chars, 18_000);
    assert_eq!(large.max_output_chars, 24_000);
    assert_eq!(huge.gap_threshold, 15);
    assert!(small.gap_threshold <= med.gap_threshold && med.gap_threshold <= large.gap_threshold);

    // Fresh source slice returns redacted verbatim line-numbered text.
    let jail = WorkspaceJail::new(&root).unwrap();
    let expected_sha = sha256_hex(body.as_bytes());
    let fresh = read_verified_source_slices(
        &jail,
        "src/app.rs",
        Some(&expected_sha),
        &[(1, 4)],
        &["src.app.alpha".to_string()],
        7,
        3_800,
    )
    .expect("fresh slice");
    assert_eq!(fresh.len(), 1);
    assert_eq!(fresh[0].freshness, SourceFreshness::Fresh);
    assert!(fresh[0].ranges_trustworthy);
    assert!(fresh[0].redacted);
    assert!(fresh[0].numbered_lines.contains("1\tpub fn alpha()"));
    assert!(!fresh[0].numbered_lines.contains(&secret_tok));
    assert!(!fresh[0].numbered_lines.contains("/alice/"));

    // Drifted file suppresses slicing and flags ranges_trustworthy = false.
    let drifted = read_verified_source_slices(
        &jail,
        "src/app.rs",
        Some("0000000000000000000000000000000000000000000000000000000000000000"),
        &[(1, 4)],
        &[],
        7,
        3_800,
    )
    .expect("drifted slice");
    assert_eq!(drifted[0].freshness, SourceFreshness::Drifted);
    assert!(!drifted[0].ranges_trustworthy);
    assert!(drifted[0].numbered_lines.is_empty());
    assert!(drifted[0].notice.is_some());

    // Symlink & hardlink rejected cleanly.
    fs::hard_link(root.join("src/app.rs"), root.join("src/app_hard.rs")).unwrap();
    assert!(matches!(
        read_verified_source_slices(&jail, "src/app_hard.rs", Some(&expected_sha), &[(1, 2)], &[], 7, 3_800),
        Err(CoreError::PathEscape(_))
    ));
}
