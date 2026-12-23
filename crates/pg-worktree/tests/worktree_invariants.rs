use pg_core::{resolve_repo_identity, resolve_storage_paths, sha256_hex};
use pg_store::{
    AnnotationInput, EdgeInput, FileHashInput, GraphWriter, NodeInput,
};
use pg_worktree::{
    build_swarm_env_descriptor, compare_overlays, detect_git_delta, doctor_overlay,
    materialize_delta_overlay_with, read_manifest, resolve_base_commit, write_manifest, GitDelta,
    OverlayReader, WorktreeManifest,
};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::process::Command;
use std::sync::Arc;
use std::thread;
use std::time::Instant;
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

fn init_sample_repo(root: &Path) {
    fs::create_dir_all(root.join("src")).unwrap();
    git(root, &["init", "-b", "main"]);
    git(root, &["config", "user.email", "test@example.com"]);
    git(root, &["config", "user.name", "Test User"]);

    fs::write(
        root.join("src/base_keep.rs"),
        "pub fn keep_caller() { mod_kept(); del_target(); }\n",
    )
    .unwrap();
    fs::write(
        root.join("src/base_mod.rs"),
        "pub fn mod_kept() {}\npub fn mod_removed() {}\n",
    )
    .unwrap();
    fs::write(
        root.join("src/base_del.rs"),
        "pub fn del_target() {}\n",
    )
    .unwrap();
    fs::write(
        root.join("src/base_rename_old.rs"),
        "pub fn moved_sym() {}\n",
    )
    .unwrap();

    git(root, &["add", "."]);
    git(root, &["commit", "-m", "base commit"]);
}

fn seed_base_db(base_db_path: &Path, repo_root: &Path) {
    let mut writer = GraphWriter::open(base_db_path).expect("open base writer");
    writer
        .upsert_nodes(&[
            NodeInput {
                label: "Function".into(),
                name: "keep_caller".into(),
                qualified_name: "src.base_keep.keep_caller".into(),
                file_path: "src/base_keep.rs".into(),
                start_line: 1,
                end_line: 1,
                props_json: r#"{"signature":"fn()"}"#.into(),
                doc_text: "keep caller stays unchanged".into(),
            },
            NodeInput {
                label: "Function".into(),
                name: "mod_kept".into(),
                qualified_name: "src.base_mod.mod_kept".into(),
                file_path: "src/base_mod.rs".into(),
                start_line: 1,
                end_line: 1,
                props_json: r#"{"signature":"fn() -> i32"}"#.into(),
                doc_text: "modified file surviving symbol".into(),
            },
            NodeInput {
                label: "Function".into(),
                name: "mod_removed".into(),
                qualified_name: "src.base_mod.mod_removed".into(),
                file_path: "src/base_mod.rs".into(),
                start_line: 2,
                end_line: 2,
                props_json: r#"{"signature":"fn()"}"#.into(),
                doc_text: "removed symbol from modified file".into(),
            },
            NodeInput {
                label: "Function".into(),
                name: "del_target".into(),
                qualified_name: "src.base_del.del_target".into(),
                file_path: "src/base_del.rs".into(),
                start_line: 1,
                end_line: 1,
                props_json: r#"{"signature":"fn()"}"#.into(),
                doc_text: "deleted file target symbol".into(),
            },
            NodeInput {
                label: "Function".into(),
                name: "moved_sym".into(),
                qualified_name: "src.base_rename_old.moved_sym".into(),
                file_path: "src/base_rename_old.rs".into(),
                start_line: 1,
                end_line: 1,
                props_json: r#"{"signature":"fn()"}"#.into(),
                doc_text: "renamed file symbol".into(),
            },
        ])
        .unwrap();

    writer
        .upsert_edges(&[
            EdgeInput {
                source_qn: "src.base_keep.keep_caller".into(),
                target_qn: "src.base_mod.mod_kept".into(),
                edge_type: "CALLS".into(),
                url_path: None,
                local_name: None,
                props_json: "{}".into(),
            },
            EdgeInput {
                source_qn: "src.base_keep.keep_caller".into(),
                target_qn: "src.base_del.del_target".into(),
                edge_type: "CALLS".into(),
                url_path: None,
                local_name: None,
                props_json: "{}".into(),
            },
            EdgeInput {
                source_qn: "src.base_mod.mod_removed".into(),
                target_qn: "src.base_keep.keep_caller".into(),
                edge_type: "CALLS".into(),
                url_path: None,
                local_name: None,
                props_json: "{}".into(),
            },
        ])
        .unwrap();

    writer
        .upsert_annotations(&[
            AnnotationInput {
                namespace: "fr".into(),
                key: "FR-KEEP".into(),
                file_path: "src/base_keep.rs".into(),
                line: 1,
                target_qn: Some("src.base_keep.keep_caller".into()),
            },
            AnnotationInput {
                namespace: "fr".into(),
                key: "FR-DEL".into(),
                file_path: "src/base_del.rs".into(),
                line: 1,
                target_qn: Some("src.base_del.del_target".into()),
            },
        ])
        .unwrap();

    let files = [
        "src/base_keep.rs",
        "src/base_mod.rs",
        "src/base_del.rs",
        "src/base_rename_old.rs",
    ];
    let hashes: Vec<FileHashInput> = files
        .iter()
        .map(|rel| {
            let bytes = fs::read(repo_root.join(rel)).unwrap();
            FileHashInput {
                rel_path: (*rel).to_string(),
                sha256: sha256_hex(&bytes),
                mtime_ns: 0,
                size_bytes: bytes.len() as i64,
                lang: "rust".into(),
            }
        })
        .collect();
    writer.upsert_file_hashes(&hashes).unwrap();
    writer.seal_to_delete_mode().expect("seal base.db");
}

#[test]
fn test_resolve_base_commit_and_manifest_atomic_roundtrip() {
    let tmp = TempDir::new().unwrap();
    let main_repo = tmp.path().join("main-checkout");
    let wtb_repo = tmp.path().join("wtb-checkout");
    init_sample_repo(&main_repo);
    let base_sha = git(&main_repo, &["rev-parse", "HEAD"]);

    git(
        &main_repo,
        &["worktree", "add", "-b", "feat/wtb", wtb_repo.to_str().unwrap()],
    );

    // Advance both main and wtb independently; merge-base must still resolve to base_sha.
    fs::write(main_repo.join("src/main_only.rs"), "pub fn m() {}\n").unwrap();
    git(&main_repo, &["add", "."]);
    git(&main_repo, &["commit", "-m", "main ahead"]);

    fs::write(wtb_repo.join("src/wtb_only.rs"), "pub fn w() {}\n").unwrap();
    git(&wtb_repo, &["add", "."]);
    git(&wtb_repo, &["commit", "-m", "wtb ahead"]);

    let resolved = resolve_base_commit(&wtb_repo).expect("resolve base commit");
    assert_eq!(resolved, base_sha);

    // Repo with non-main branch falls back to HEAD.
    let dev_repo = tmp.path().join("dev-only");
    fs::create_dir_all(&dev_repo).unwrap();
    git(&dev_repo, &["init", "-b", "dev"]);
    git(&dev_repo, &["config", "user.email", "test@example.com"]);
    git(&dev_repo, &["config", "user.name", "Test User"]);
    fs::write(dev_repo.join("lib.rs"), "pub fn dev() {}\n").unwrap();
    git(&dev_repo, &["add", "."]);
    git(&dev_repo, &["commit", "-m", "dev init"]);
    let dev_head = git(&dev_repo, &["rev-parse", "HEAD"]);
    assert_eq!(resolve_base_commit(&dev_repo).unwrap(), dev_head);

    // Manifest atomic write/read roundtrip
    let cache_root = tmp.path().join("cache").join("abc123def456");
    let manifest = WorktreeManifest {
        schema_version: 1,
        repo_id: "abc123def456".into(),
        base_sha: base_sha.clone(),
        base_db_filename: format!("merge-base-{}.db", &base_sha[..12]),
        sealed: true,
        nodes_count: 5,
        edges_count: 3,
        worktrees: BTreeMap::new(),
    };
    let manifest_path = write_manifest(&cache_root, &manifest).expect("write manifest");
    assert!(manifest_path.ends_with("base/manifest.json"));
    let loaded = read_manifest(&cache_root)
        .expect("read manifest")
        .expect("manifest exists");
    assert_eq!(loaded, manifest);

    // Verify no leftover temp files in base/
    let base_entries: Vec<_> = fs::read_dir(cache_root.join("base"))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().to_string())
        .collect();
    assert_eq!(base_entries, vec!["manifest.json"]);
}

#[test]
fn test_detect_git_delta_and_materialize_overlay_tombstones() {
    let tmp = TempDir::new().unwrap();
    let main_repo = tmp.path().join("repo-main");
    let wtb_repo = tmp.path().join("repo-wtb");
    let cache_override = tmp.path().join("pg-cache");
    init_sample_repo(&main_repo);
    let base_sha = resolve_base_commit(&main_repo).unwrap();

    git(
        &main_repo,
        &["worktree", "add", "-b", "feat/wtb", wtb_repo.to_str().unwrap()],
    );

    let id_main = resolve_repo_identity(&main_repo).unwrap();
    let id_wtb = resolve_repo_identity(&wtb_repo).unwrap();
    let paths_main = resolve_storage_paths(&id_main, &base_sha[..12], Some(&cache_override), None);
    let paths_wtb = resolve_storage_paths(&id_wtb, &base_sha[..12], Some(&cache_override), None);
    assert_eq!(paths_main.base_db_path, paths_wtb.base_db_path);

    seed_base_db(&paths_main.base_db_path, &main_repo);

    // In wtb: commit modifications, deletion, rename, plus dirty untracked file
    fs::write(
        wtb_repo.join("src/base_mod.rs"),
        "pub fn mod_kept(x: i32) -> i64 { x as i64 }\npub fn mod_added() {}\n",
    )
    .unwrap();
    fs::remove_file(wtb_repo.join("src/base_del.rs")).unwrap();
    git(&wtb_repo, &["rm", "src/base_del.rs"]);
    git(
        &wtb_repo,
        &["mv", "src/base_rename_old.rs", "src/base_rename_new.rs"],
    );
    git(&wtb_repo, &["add", "src/base_mod.rs"]);
    git(&wtb_repo, &["commit", "-m", "wtb structural delta"]);

    // Untracked dirty file in working tree
    fs::create_dir_all(wtb_repo.join("src/nested")).unwrap();
    fs::write(
        wtb_repo.join("src/nested/dirty_new.rs"),
        "pub fn dirty_fn() {}\n",
    )
    .unwrap();

    let delta = detect_git_delta(&wtb_repo, &base_sha).expect("detect delta");
    assert_eq!(
        delta.added_or_modified,
        vec![
            "src/base_mod.rs",
            "src/base_rename_new.rs",
            "src/nested/dirty_new.rs"
        ]
    );
    assert_eq!(
        delta.deleted,
        vec!["src/base_del.rs", "src/base_rename_old.rs"]
    );

    let long_sig_props = format!(
        r#"{{"signature":"fn(x: i32) -> i64","doc":"{}"}}"#,
        "x".repeat(300)
    );
    let report = materialize_delta_overlay_with(&paths_wtb, &wtb_repo, &delta, |root, changed, w| {
        assert_eq!(changed.len(), 3);
        w.upsert_nodes(&[
            NodeInput {
                label: "Function".into(),
                name: "mod_kept".into(),
                qualified_name: "src.base_mod.mod_kept".into(),
                file_path: "src/base_mod.rs".into(),
                start_line: 1,
                end_line: 1,
                props_json: long_sig_props.clone(),
                doc_text: "updated signature in wtb".into(),
            },
            NodeInput {
                label: "Function".into(),
                name: "mod_added".into(),
                qualified_name: "src.base_mod.mod_added".into(),
                file_path: "src/base_mod.rs".into(),
                start_line: 2,
                end_line: 2,
                props_json: r#"{"signature":"fn()"}"#.into(),
                doc_text: "added inside modified file".into(),
            },
            NodeInput {
                label: "Function".into(),
                name: "moved_sym".into(),
                qualified_name: "src.base_rename_new.moved_sym".into(),
                file_path: "src/base_rename_new.rs".into(),
                start_line: 1,
                end_line: 1,
                props_json: r#"{"signature":"fn()"}"#.into(),
                doc_text: "renamed file symbol".into(),
            },
            NodeInput {
                label: "Function".into(),
                name: "dirty_fn".into(),
                qualified_name: "src.nested.dirty_new.dirty_fn".into(),
                file_path: "src/nested/dirty_new.rs".into(),
                start_line: 1,
                end_line: 1,
                props_json: r#"{"signature":"fn()"}"#.into(),
                doc_text: "dirty untracked function".into(),
            },
        ])?;
        w.upsert_edges(&[EdgeInput {
            source_qn: "src.nested.dirty_new.dirty_fn".into(),
            target_qn: "src.base_mod.mod_added".into(),
            edge_type: "CALLS".into(),
            url_path: None,
            local_name: None,
            props_json: "{}".into(),
        }])?;
        w.upsert_annotations(&[AnnotationInput {
            namespace: "fr".into(),
            key: "FR-DELTA".into(),
            file_path: "src/nested/dirty_new.rs".into(),
            line: 1,
            target_qn: Some("src.nested.dirty_new.dirty_fn".into()),
        }])?;
        let hashes: Vec<FileHashInput> = changed
            .iter()
            .map(|rel| {
                let bytes = fs::read(root.join(rel)).unwrap();
                FileHashInput {
                    rel_path: rel.clone(),
                    sha256: sha256_hex(&bytes),
                    mtime_ns: 0,
                    size_bytes: bytes.len() as i64,
                    lang: "rust".into(),
                }
            })
            .collect();
        w.upsert_file_hashes(&hashes)?;
        Ok(4)
    })
    .expect("materialize delta");

    assert_eq!(report.tombstones_count, 5);
    assert!(
        report.delta_size_bytes < 2 * 1024 * 1024,
        "delta DB must be < 2 MiB, got {} B",
        report.delta_size_bytes
    );
    assert!(!Path::new(&format!("{}-wal", paths_wtb.delta_db_path.display())).exists());
    assert!(!Path::new(&format!("{}-shm", paths_wtb.delta_db_path.display())).exists());

    // Query main overlay (no delta) vs wtb overlay (with delta + tombstones)
    let reader_main = OverlayReader::open(&paths_main).expect("open main overlay");
    let reader_wtb = OverlayReader::open(&paths_wtb).expect("open wtb overlay");

    assert!(reader_main
        .get_node_by_qn("src.base_del.del_target")
        .unwrap()
        .is_some());
    assert!(reader_main
        .get_node_by_qn("src.nested.dirty_new.dirty_fn")
        .unwrap()
        .is_none());

    // Tombstoned deleted & removed symbols MUST NOT leak in wtb
    assert!(reader_wtb
        .get_node_by_qn("src.base_del.del_target")
        .unwrap()
        .is_none());
    assert!(reader_wtb
        .get_node_by_qn("src.base_mod.mod_removed")
        .unwrap()
        .is_none());
    assert!(reader_wtb
        .get_node_by_qn("src.base_rename_old.moved_sym")
        .unwrap()
        .is_none());

    assert!(reader_wtb
        .search_nodes("del_target", 10)
        .unwrap()
        .is_empty());
    assert!(reader_wtb
        .search_nodes("mod_removed", 10)
        .unwrap()
        .is_empty());
    assert!(!reader_wtb
        .search_nodes("dirty_fn", 10)
        .unwrap()
        .is_empty());

    // Modified symbol shadows base entry and preserves decompressed >256B props_json
    let mod_kept = reader_wtb
        .get_node_by_qn("src.base_mod.mod_kept")
        .unwrap()
        .expect("mod_kept in wtb");
    assert!(mod_kept.in_delta);
    assert!(mod_kept.props_json.contains("fn(x: i32) -> i64"));

    // Outbound neighbors of keep_caller in wtb: del_target edge pruned, mod_kept edge preserved
    let keep_out = reader_wtb
        .get_neighbors("src.base_keep.keep_caller", Some("CALLS"), true)
        .unwrap();
    assert_eq!(keep_out.len(), 1);
    assert_eq!(keep_out[0].target_qn, "src.base_mod.mod_kept");

    // Inbound neighbors of keep_caller: stale edge from mod_removed MUST NOT leak
    let keep_in = reader_wtb
        .get_neighbors("src.base_keep.keep_caller", None, false)
        .unwrap();
    assert!(keep_in.is_empty());

    // Annotations honor tombstones
    let anns = reader_wtb.list_annotations(Some("fr")).unwrap();
    let keys: Vec<&str> = anns.iter().map(|a| a.key.as_str()).collect();
    assert_eq!(keys, vec!["FR-DELTA", "FR-KEEP"]);

    // Stats & staleness check
    let stats = reader_wtb.stats().unwrap();
    assert_eq!(stats.nodes_count, 5);
    assert_eq!(stats.edges_count, 2);
    assert_eq!(stats.tombstones_count, 5);
    assert_eq!(stats.base_journal_mode.to_ascii_lowercase(), "delete");
    assert_eq!(
        stats.delta_journal_mode.as_deref().map(|s| s.to_ascii_lowercase()),
        Some("delete".to_string())
    );

    let fresh = reader_wtb.check_staleness(&wtb_repo).unwrap();
    assert!(!fresh.changed_on_disk);
    assert_eq!(fresh.stale_files_count, 0);

    // Edit file on disk -> staleness detects it
    fs::write(
        wtb_repo.join("src/nested/dirty_new.rs"),
        "pub fn dirty_fn() { let _ = 1; }\n",
    )
    .unwrap();
    let stale = reader_wtb.check_staleness(&wtb_repo).unwrap();
    assert!(stale.changed_on_disk);
    assert!(stale
        .stale_files
        .contains(&"src/nested/dirty_new.rs".to_string()));
}

#[test]
fn test_compare_overlays_zero_false_positives_and_accurate_diff() {
    let tmp = TempDir::new().unwrap();
    let main_repo = tmp.path().join("checkout-alpha");
    let wtb_repo = tmp.path().join("checkout-beta");
    let cache_override = tmp.path().join("pg-cache");
    init_sample_repo(&main_repo);
    let base_sha = resolve_base_commit(&main_repo).unwrap();

    git(
        &main_repo,
        &["worktree", "add", "-b", "feat/cmp", wtb_repo.to_str().unwrap()],
    );

    let id_main = resolve_repo_identity(&main_repo).unwrap();
    let id_wtb = resolve_repo_identity(&wtb_repo).unwrap();
    let paths_main = resolve_storage_paths(&id_main, &base_sha[..12], Some(&cache_override), None);
    let paths_wtb = resolve_storage_paths(&id_wtb, &base_sha[..12], Some(&cache_override), None);

    seed_base_db(&paths_main.base_db_path, &main_repo);

    // Identical state across two distinct checkout paths -> 0 diff!
    let r_main = OverlayReader::open(&paths_main).unwrap();
    let r_wtb_clean = OverlayReader::open(&paths_wtb).unwrap();
    let zero_diff = compare_overlays(&r_main, &r_wtb_clean).unwrap();
    assert!(zero_diff.is_empty(), "expected 0 diff, got {zero_diff:?}");

    // Now mutate wtb: +1 added node, 1 modified signature, 1 deleted file, +1 added edge
    fs::write(
        wtb_repo.join("src/base_mod.rs"),
        "pub fn mod_kept(v: usize) -> usize { v }\npub fn mod_removed() {}\n",
    )
    .unwrap();
    fs::write(wtb_repo.join("src/wtb_extra.rs"), "pub fn extra_fn() {}\n").unwrap();
    fs::remove_file(wtb_repo.join("src/base_del.rs")).unwrap();

    let delta = detect_git_delta(&wtb_repo, &base_sha).unwrap();
    materialize_delta_overlay_with(&paths_wtb, &wtb_repo, &delta, |_, _, w| {
        w.upsert_nodes(&[
            NodeInput {
                label: "Function".into(),
                name: "mod_kept".into(),
                qualified_name: "src.base_mod.mod_kept".into(),
                file_path: "src/base_mod.rs".into(),
                start_line: 1,
                end_line: 1,
                props_json: r#"{"signature":"fn(v: usize) -> usize"}"#.into(),
                doc_text: "modified sig".into(),
            },
            NodeInput {
                label: "Function".into(),
                name: "mod_removed".into(),
                qualified_name: "src.base_mod.mod_removed".into(),
                file_path: "src/base_mod.rs".into(),
                start_line: 2,
                end_line: 2,
                props_json: r#"{"signature":"fn()"}"#.into(),
                doc_text: "unchanged removed_fn".into(),
            },
            NodeInput {
                label: "Function".into(),
                name: "extra_fn".into(),
                qualified_name: "src.wtb_extra.extra_fn".into(),
                file_path: "src/wtb_extra.rs".into(),
                start_line: 1,
                end_line: 1,
                props_json: r#"{"signature":"fn()"}"#.into(),
                doc_text: "new wtb function".into(),
            },
        ])?;
        w.upsert_edges(&[
            EdgeInput {
                source_qn: "src.base_mod.mod_removed".into(),
                target_qn: "src.base_mod.mod_kept".into(),
                edge_type: "CALLS".into(),
                url_path: None,
                local_name: None,
                props_json: "{}".into(),
            },
            EdgeInput {
                source_qn: "src.wtb_extra.extra_fn".into(),
                target_qn: "src.base_mod.mod_kept".into(),
                edge_type: "CALLS".into(),
                url_path: None,
                local_name: None,
                props_json: "{}".into(),
            },
        ])?;
        Ok(3)
    })
    .unwrap();

    let r_wtb = OverlayReader::open(&paths_wtb).unwrap();
    let diff = compare_overlays(&r_main, &r_wtb).unwrap();

    assert_eq!(diff.added_nodes.len(), 1);
    assert_eq!(diff.added_nodes[0].qualified_name, "src.wtb_extra.extra_fn");

    assert_eq!(diff.removed_nodes.len(), 1);
    assert_eq!(
        diff.removed_nodes[0].qualified_name,
        "src.base_del.del_target"
    );

    assert_eq!(diff.modified_nodes.len(), 1);
    assert_eq!(diff.modified_nodes[0].qualified_name, "src.base_mod.mod_kept");
    assert_eq!(
        diff.modified_nodes[0].old_signature.as_deref(),
        Some("fn() -> i32")
    );
    assert_eq!(
        diff.modified_nodes[0].new_signature.as_deref(),
        Some("fn(v: usize) -> usize")
    );

    assert_eq!(diff.added_edges.len(), 2);
    assert_eq!(diff.removed_edges.len(), 2);
}

#[test]
fn test_swarm_env_descriptor_and_doctor_overlay() {
    let tmp = TempDir::new().unwrap();
    let main_repo = tmp.path().join("repo-main");
    let cache_override = tmp.path().join("pg-cache");
    let vault_override = tmp.path().join("pg-vault");
    init_sample_repo(&main_repo);
    let base_sha = resolve_base_commit(&main_repo).unwrap();

    let identity = resolve_repo_identity(&main_repo).unwrap();
    let paths = resolve_storage_paths(
        &identity,
        &base_sha[..12],
        Some(&cache_override),
        Some(&vault_override),
    );
    seed_base_db(&paths.base_db_path, &main_repo);

    let manifest = WorktreeManifest {
        schema_version: 1,
        repo_id: identity.repo_id.clone(),
        base_sha: base_sha.clone(),
        base_db_filename: format!("merge-base-{}.db", &base_sha[..12]),
        sealed: true,
        nodes_count: 5,
        edges_count: 3,
        worktrees: BTreeMap::new(),
    };
    write_manifest(&paths.cache_root, &manifest).unwrap();

    let desc_ro = build_swarm_env_descriptor(&identity, &paths, true);
    assert_eq!(desc_ro.env.get("PG_REPO_ID"), Some(&identity.repo_id));
    assert_eq!(
        desc_ro.env.get("PG_WORKTREE_ID"),
        Some(&identity.worktree_id)
    );
    assert_eq!(desc_ro.env.get("PG_BASE_SHA"), Some(&base_sha));
    assert_eq!(desc_ro.env.get("PG_READ_ONLY").map(String::as_str), Some("1"));
    assert_eq!(
        desc_ro.env.get("PG_CACHE_DIR").map(String::as_str),
        Some(cache_override.to_string_lossy().as_ref())
    );
    assert_eq!(
        desc_ro.env.get("PG_VAULT_DIR").map(String::as_str),
        Some(vault_override.to_string_lossy().as_ref())
    );

    let desc_rw = build_swarm_env_descriptor(&identity, &paths, false);
    assert_eq!(desc_rw.env.get("PG_READ_ONLY").map(String::as_str), Some("0"));

    let doctor = doctor_overlay(&identity, &paths).expect("doctor overlay");
    assert!(doctor.healthy, "expected healthy overlay: {doctor:?}");
    assert!(doctor.base_db_exists);
    assert!(doctor.base_db_sealed_delete);
    assert!(!doctor.delta_db_exists);
    assert!(doctor.delta_within_budget);
    assert!(doctor.manifest_present);
    assert_eq!(doctor.manifest_base_sha.as_deref(), Some(base_sha.as_str()));
    assert!(!doctor.staleness.changed_on_disk);
}

#[test]
fn test_16_concurrent_overlay_readers_sub_15ms_zero_busy() {
    let tmp = TempDir::new().unwrap();
    let main_repo = tmp.path().join("repo-stress");
    let cache_override = tmp.path().join("pg-cache");
    init_sample_repo(&main_repo);
    let base_sha = resolve_base_commit(&main_repo).unwrap();

    let identity = resolve_repo_identity(&main_repo).unwrap();
    let paths = Arc::new(resolve_storage_paths(
        &identity,
        &base_sha[..12],
        Some(&cache_override),
        None,
    ));

    {
        let mut writer = GraphWriter::open(&paths.base_db_path).unwrap();
        let nodes: Vec<NodeInput> = (0..200)
            .map(|i| {
                let is_dispatch = i < 20;
                NodeInput {
                    label: "Function".into(),
                    name: if is_dispatch {
                        format!("handle_dispatch_{i}")
                    } else {
                        format!("helper_worker_{i}")
                    },
                    qualified_name: if is_dispatch {
                        format!("src.dispatch.handle_dispatch_{i}")
                    } else {
                        format!("src.worker.helper_worker_{i}")
                    },
                    file_path: if i < 10 {
                        "src/base_mod.rs".into()
                    } else {
                        "src/base_keep.rs".into()
                    },
                    start_line: i + 1,
                    end_line: i + 3,
                    props_json: "{}".into(),
                    doc_text: if is_dispatch {
                        "parallel dispatch worker handler".into()
                    } else {
                        "background helper utility".into()
                    },
                }
            })
            .collect();
        writer.upsert_nodes(&nodes).unwrap();
        writer.seal_to_delete_mode().unwrap();
    }

    fs::write(
        main_repo.join("src/base_mod.rs"),
        "pub fn delta_dispatch() {}\n",
    )
    .unwrap();
    let delta = detect_git_delta(&main_repo, &base_sha).unwrap();
    materialize_delta_overlay_with(&paths, &main_repo, &delta, |_, _, w| {
        w.upsert_nodes(&[NodeInput {
            label: "Function".into(),
            name: "delta_dispatch".into(),
            qualified_name: "src.base_mod.delta_dispatch".into(),
            file_path: "src/base_mod.rs".into(),
            start_line: 1,
            end_line: 1,
            props_json: "{}".into(),
            doc_text: "delta dispatch handler".into(),
        }])?;
        Ok(1)
    })
    .unwrap();

    let t_cold = Instant::now();
    let cold_reader = OverlayReader::open(&paths).expect("cold open");
    let cold_hits = cold_reader.search_nodes("dispatch", 10).expect("cold search");
    let cold_ms = t_cold.elapsed().as_secs_f64() * 1000.0;
    assert_eq!(cold_hits.len(), 10);
    assert!(cold_hits.iter().any(|h| h.name == "delta_dispatch"));
    assert!(!cold_hits.iter().any(|h| h.name == "handle_dispatch_0"));
    assert!(
        cold_ms < 15.0,
        "expected < 15 ms cold overlay open+search, got {cold_ms:.2} ms"
    );

    let mut handles = Vec::new();
    for tid in 0..16 {
        let p = Arc::clone(&paths);
        handles.push(thread::spawn(move || {
            let reader = OverlayReader::open(&p)
                .unwrap_or_else(|e| panic!("thread {tid} open failed: {e}"));
            // Warm connection schema parse (persistent MCP/CLI reader path), then measure query latency.
            let _ = reader
                .get_node_by_qn("src.base_mod.delta_dispatch")
                .unwrap_or_else(|e| panic!("thread {tid} warm lookup failed: {e}"));
            let t0 = Instant::now();
            let hits = reader
                .search_nodes("dispatch", 10)
                .unwrap_or_else(|e| panic!("thread {tid} search failed: {e}"));
            let elapsed_ms = t0.elapsed().as_secs_f64() * 1000.0;
            assert_eq!(hits.len(), 10);
            assert!(hits.iter().any(|h| h.name == "delta_dispatch"));
            assert!(!hits.iter().any(|h| h.name == "handle_dispatch_0"));
            elapsed_ms
        }));
    }

    let mut latencies = Vec::with_capacity(16);
    for h in handles {
        latencies.push(h.join().expect("reader thread panicked"));
    }
    latencies.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let median_ms = latencies[latencies.len() / 2];
    assert!(
        median_ms < 15.0,
        "expected < 15 ms median read latency, got {median_ms:.2} ms (all: {latencies:?})"
    );
}

#[test]
fn test_fk_stub_never_leaks_and_delta_guards_and_swarm_env_default_layout() {
    let tmp = TempDir::new().unwrap();
    let repo_root = tmp.path().join("guard_repo");
    init_sample_repo(&repo_root);
    let base_sha = resolve_base_commit(&repo_root).unwrap();
    let ident = resolve_repo_identity(&repo_root).unwrap();

    // Verify default cache_override=None omits PG_CACHE_DIR so child processes don't double-nest repo_id
    let default_paths = resolve_storage_paths(&ident, &base_sha[..12], None, None);
    let default_desc = build_swarm_env_descriptor(&ident, &default_paths, true);
    assert!(
        !default_desc.env.contains_key("PG_CACHE_DIR"),
        "default layout must omit PG_CACHE_DIR to avoid double-nesting <repo_id>, got {:?}",
        default_desc.env
    );

    // Reject CLI flag injection in base_sha and traversal paths in GitDelta
    assert!(detect_git_delta(&repo_root, "--output=/tmp/pwn").is_err());
    assert!(detect_git_delta(&repo_root, "-HEAD").is_err());

    let custom_cache = tmp.path().join("cache");
    let custom_paths =
        resolve_storage_paths(&ident, &base_sha[..12], Some(&custom_cache), None);
    let bad_delta = GitDelta {
        base_sha: base_sha.clone(),
        added_or_modified: vec!["../escape.rs".to_string()],
        deleted: vec![],
        dirty_files: vec![],
    };
    assert!(
        materialize_delta_overlay_with(&custom_paths, &repo_root, &bad_delta, |_, _, _| Ok(0))
            .is_err()
    );

    // FK stub row in delta.db for a tombstoned base symbol must NEVER leak through OverlayReader
    {
        let mut bw = GraphWriter::open(&custom_paths.base_db_path).unwrap();
        bw.upsert_nodes(&[NodeInput {
            label: "Function".into(),
            name: "ghost_target".into(),
            qualified_name: "src.ghost.ghost_target".into(),
            file_path: "src/ghost.rs".into(),
            start_line: 1,
            end_line: 3,
            props_json: "{}".into(),
            doc_text: "ghost_target doc".into(),
        }])
        .unwrap();
        bw.seal_to_delete_mode().unwrap();
    }
    let delta_with_tomb = GitDelta {
        base_sha,
        added_or_modified: vec![],
        deleted: vec!["src/ghost.rs".to_string()],
        dirty_files: vec![],
    };
    materialize_delta_overlay_with(&custom_paths, &repo_root, &delta_with_tomb, |_, _, w| {
        // Simulate an FK stub row left in delta.db
        w.upsert_nodes(&[NodeInput {
            label: "Function".into(),
            name: "ghost_target".into(),
            qualified_name: "src.ghost.ghost_target".into(),
            file_path: String::new(),
            start_line: 0,
            end_line: 0,
            props_json: r#"{"fk_stub":true}"#.into(),
            doc_text: String::new(),
        }])?;
        Ok(1)
    })
    .unwrap();

    let overlay = OverlayReader::open(&custom_paths).unwrap();
    assert!(
        overlay.get_node_by_qn("src.ghost.ghost_target").unwrap().is_none(),
        "FK stub for tombstoned base node must not leak via get_node_by_qn"
    );
    assert!(
        overlay.search_nodes("ghost_target", 10).unwrap().is_empty(),
        "FK stub must not leak via search_nodes"
    );
    assert!(
        !overlay
            .list_all_nodes()
            .unwrap()
            .iter()
            .any(|n| n.qualified_name == "src.ghost.ghost_target"),
        "FK stub must not leak via list_all_nodes"
    );
}

#[test]
fn test_overlay_indexed_file_count_and_tombstone_search_no_starvation() {
    let tmp = TempDir::new().unwrap();
    let repo = tmp.path().join("repo");
    let cache = tmp.path().join("cache");
    fs::create_dir_all(repo.join("src")).unwrap();
    git(&repo, &["init", "-b", "main"]);
    git(&repo, &["config", "user.email", "test@example.com"]);
    git(&repo, &["config", "user.name", "Test"]);
    fs::write(repo.join("src/dense_del.rs"), "pub fn parse_root() {}\n").unwrap();
    fs::write(repo.join("src/live_keep.rs"), "pub fn parse_live() {}\n").unwrap();
    git(&repo, &["add", "."]);
    git(&repo, &["commit", "-m", "init"]);

    let base_sha = resolve_base_commit(&repo).unwrap();
    let id = resolve_repo_identity(&repo).unwrap();
    let paths = resolve_storage_paths(&id, &base_sha[..12], Some(&cache), None);
    fs::create_dir_all(paths.base_db_path.parent().unwrap()).unwrap();

    // Seed base.db with 1 dense deleted file (60 symbols matching "parse") + 1 live file (2 symbols).
    let mut writer = GraphWriter::open(&paths.base_db_path).unwrap();
    let mut nodes: Vec<NodeInput> = (0..60)
        .map(|i| NodeInput {
            label: "Function".into(),
            name: format!("parse_dead_{i}"),
            qualified_name: format!("src.dense_del.parse_dead_{i}"),
            file_path: "src/dense_del.rs".into(),
            start_line: i + 1,
            end_line: i + 1,
            props_json: "{}".into(),
            doc_text: String::new(),
        })
        .collect();
    nodes.push(NodeInput {
        label: "Function".into(),
        name: "parse_live_ok".into(),
        qualified_name: "src.live_keep.parse_live_ok".into(),
        file_path: "src/live_keep.rs".into(),
        start_line: 1,
        end_line: 1,
        props_json: "{}".into(),
        doc_text: String::new(),
    });
    writer.upsert_nodes(&nodes).unwrap();
    writer
        .upsert_file_hashes(&[
            pg_store::FileHashInput {
                rel_path: "src/dense_del.rs".into(),
                sha256: "aaa".into(),
                mtime_ns: 0,
                size_bytes: 10,
                lang: "rust".into(),
            },
            pg_store::FileHashInput {
                rel_path: "src/live_keep.rs".into(),
                sha256: "bbb".into(),
                mtime_ns: 0,
                size_bytes: 10,
                lang: "rust".into(),
            },
        ])
        .unwrap();
    writer.set_meta("repo_id", &id.repo_id).unwrap();
    writer.set_meta("base_sha", &base_sha).unwrap();
    writer.set_meta("base_build_id", "b-1").unwrap();
    drop(writer);

    // Delete dense_del.rs and add brand-new src/added.rs.
    fs::remove_file(repo.join("src/dense_del.rs")).unwrap();
    fs::write(repo.join("src/added.rs"), "pub fn parse_added() {}\n").unwrap();
    let delta = detect_git_delta(&repo, &base_sha).unwrap();
    materialize_delta_overlay_with(&paths, &repo, &delta, |_, _, w| {
        w.upsert_nodes(&[NodeInput {
            label: "Function".into(),
            name: "parse_added".into(),
            qualified_name: "src.added.parse_added".into(),
            file_path: "src/added.rs".into(),
            start_line: 1,
            end_line: 1,
            props_json: "{}".into(),
            doc_text: String::new(),
        }])?;
        w.upsert_file_hashes(&[pg_store::FileHashInput {
            rel_path: "src/added.rs".into(),
            sha256: "ccc".into(),
            mtime_ns: 0,
            size_bytes: 10,
            lang: "rust".into(),
        }])?;
        Ok(1)
    })
    .unwrap();

    let overlay = OverlayReader::open(&paths).unwrap();
    // 2 base files - 1 deleted base file + 1 added delta file = 2 live files (not 1!).
    assert_eq!(overlay.indexed_file_count().unwrap(), 2);

    // Search must still find src.live_keep.parse_live_ok even though 60 tombstoned hits exist.
    let hits = overlay.search_nodes("parse", 10).unwrap();
    assert!(
        hits.iter().any(|h| h.qualified_name == "src.live_keep.parse_live_ok"),
        "tombstoned dense file must not starve live base hits: {hits:?}"
    );
    assert!(hits.iter().all(|h| h.file_path != "src/dense_del.rs"));
}

#[test]
fn test_delta_node_replacement_shadows_stale_base_outbound_and_inbound_edges() {
    let tmp = TempDir::new().unwrap();
    let base_db = tmp.path().join("base.db");
    let delta_db = tmp.path().join("wt-shadow.delta.db");

    let mut base_writer = GraphWriter::open(&base_db).unwrap();
    base_writer
        .upsert_nodes(&[
            NodeInput {
                label: "Function".into(),
                name: "caller".into(),
                qualified_name: "src.a.caller".into(),
                file_path: "src/a.rs".into(),
                start_line: 1,
                end_line: 5,
                props_json: "{}".into(),
                doc_text: String::new(),
            },
            NodeInput {
                label: "Function".into(),
                name: "old_target".into(),
                qualified_name: "src.b.old_target".into(),
                file_path: "src/b.rs".into(),
                start_line: 1,
                end_line: 3,
                props_json: "{}".into(),
                doc_text: String::new(),
            },
            NodeInput {
                label: "Function".into(),
                name: "kept_target".into(),
                qualified_name: "src.b.kept_target".into(),
                file_path: "src/b.rs".into(),
                start_line: 5,
                end_line: 8,
                props_json: "{}".into(),
                doc_text: String::new(),
            },
        ])
        .unwrap();
    base_writer
        .upsert_edges(&[
            EdgeInput {
                source_qn: "src.a.caller".into(),
                target_qn: "src.b.old_target".into(),
                edge_type: "CALLS".into(),
                url_path: None,
                local_name: None,
                props_json: "{}".into(),
            },
            EdgeInput {
                source_qn: "src.a.caller".into(),
                target_qn: "src.b.kept_target".into(),
                edge_type: "CALLS".into(),
                url_path: None,
                local_name: None,
                props_json: "{}".into(),
            },
        ])
        .unwrap();
    base_writer.set_meta("base_sha", "abc123").unwrap();
    base_writer.set_meta("base_build_id", "b-1").unwrap();
    base_writer.seal_to_delete_mode().unwrap();
    drop(base_writer);

    // Shadow `src.a.caller` in delta DB with zero tombstones and a new outbound target.
    let mut delta_writer = GraphWriter::open(&delta_db).unwrap();
    delta_writer
        .upsert_nodes(&[
            NodeInput {
                label: "Function".into(),
                name: "caller".into(),
                qualified_name: "src.a.caller".into(),
                file_path: "src/a.rs".into(),
                start_line: 1,
                end_line: 6,
                props_json: "{}".into(),
                doc_text: String::new(),
            },
            NodeInput {
                label: "Function".into(),
                name: "new_target".into(),
                qualified_name: "src.c.new_target".into(),
                file_path: "src/c.rs".into(),
                start_line: 1,
                end_line: 3,
                props_json: "{}".into(),
                doc_text: String::new(),
            },
        ])
        .unwrap();
    delta_writer
        .upsert_edges(&[EdgeInput {
            source_qn: "src.a.caller".into(),
            target_qn: "src.c.new_target".into(),
            edge_type: "CALLS".into(),
            url_path: None,
            local_name: None,
            props_json: "{}".into(),
        }])
        .unwrap();
    delta_writer.set_meta("base_sha", "abc123").unwrap();
    delta_writer.set_meta("base_build_id", "b-1").unwrap();
    delta_writer.seal_to_delete_mode().unwrap();
    drop(delta_writer);

    let overlay = OverlayReader::open_dbs(&base_db, Some(&delta_db)).unwrap();
    let outbound = overlay.get_neighbors("src.a.caller", None, true).unwrap();
    assert_eq!(outbound.len(), 1);
    assert_eq!(outbound[0].target_qn, "src.c.new_target");

    let stale_inbound = overlay
        .get_neighbors("src.b.old_target", None, false)
        .unwrap();
    assert!(
        stale_inbound.is_empty(),
        "shadowed base caller must not leak stale inbound edges: {stale_inbound:?}"
    );

    let all_edges = overlay.list_all_edges().unwrap();
    assert_eq!(all_edges.len(), 1, "expected only delta edge: {all_edges:?}");
    assert_eq!(all_edges[0].source_qn, "src.a.caller");
    assert_eq!(all_edges[0].target_qn, "src.c.new_target");
    assert!(all_edges[0].in_delta);
}
