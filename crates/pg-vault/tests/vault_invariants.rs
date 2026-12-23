use pg_store::{AnnotationInput, GraphReader, GraphWriter, NodeInput};
use pg_vault::{
    claim_paths, enqueue_handoff, link_vault_to_graph, publish_session_capsule, query_vault_links,
    read_session_capsule, read_timeline, release_paths, search_vault, sync_vault_index,
    transition_handoff, HandoffRecord, HandoffStatus, PathClaim, SessionCapsule, VaultError,
    VaultSearchFilters, MAX_INLINE_TEXT_CHARS,
};
use rusqlite::Connection;
use std::fs;
use std::path::PathBuf;
use tempfile::TempDir;

#[cfg(unix)]
use std::os::unix::fs::symlink;

fn make_capsule(harness_id: &str, session_id: &str, summary: &str, body: &str) -> SessionCapsule {
    SessionCapsule {
        session_id: session_id.to_string(),
        harness_id: harness_id.to_string(),
        branch: "feat/e04-vault".to_string(),
        worktree_id: format!("wt-{harness_id}"),
        story_id: "E04-S01".to_string(),
        touched_files: vec!["crates/pg-vault/src/layer1.rs".to_string()],
        touched_symbols: vec!["pg_vault::layer1::publish_session_capsule".to_string()],
        annotations: vec!["fr:FR-07".to_string()],
        updated_at: "2026-12-08T06:10:00Z".to_string(),
        summary: summary.to_string(),
        body: body.to_string(),
        ..Default::default()
    }
}

#[test]
fn layer1_cross_harness_publish_redaction_and_roundtrip() {
    let dir = TempDir::new().expect("tempdir");
    let vault_root = dir.path().join("project-graph-vault");

    let secret_body = concat!(
        "Investigated /Users/dev/workspace/secrets.txt\n",
        "Authorization: Bearer super_secret_bearer_token_123456\n",
        "token=sk-abcdefghijklmnopqrstuvwxyz123456\n",
        "gh=ghp_1234567890abcdefghij1234567890\n",
        "jwt=eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJzdWIiOiIxMjM0NTY3ODkwIn0.dozjgNryP4J3jVmNHl0w5N_XgL0n3I9PlFUP0THsR8U\n",
        "-----BEGIN PRIVATE KEY-----\nMIIEvQIBADANBgkqhkiG9w0BAQEFAASCBKcwggSjAgEAAoIBAQC\n-----END PRIVATE KEY-----\n",
    );
    let secret_summary =
        "Session at /Users/dev/repo with sk-abcdefghijklmnopqrstuvwxyz123456";

    let cap_a = make_capsule("harness-a", "sess-001", secret_summary, secret_body);
    let cap_b = make_capsule(
        "harness-b",
        "sess-002",
        "Verify handoff integration",
        "Cross-harness validation complete.",
    );

    let path_a = publish_session_capsule(&vault_root, &cap_a).expect("publish A");
    let path_b = publish_session_capsule(&vault_root, &cap_b).expect("publish B");

    assert!(path_a.ends_with("sessions/harness-a/sess-001.md"));
    assert!(path_b.ends_with("sessions/harness-b/sess-002.md"));
    // Layer 1 MUST work 100% without creating SQLite
    assert!(!vault_root.join("vault-index.sqlite").exists());

    let raw_disk = fs::read_to_string(&path_a).expect("read capsule A");
    assert!(!raw_disk.contains("/Users/dev"));
    assert!(!raw_disk.contains("super_secret_bearer_token_123456"));
    assert!(!raw_disk.contains("sk-abcdefghijklmnopqrstuvwxyz123456"));
    assert!(!raw_disk.contains("ghp_1234567890abcdefghij1234567890"));
    assert!(!raw_disk.contains("eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9"));
    assert!(!raw_disk.contains("MIIEvQIBADANBgkqhkiG9w0BAQEFAASCBKcwggSjAgEAAoIBAQC"));
    assert!(raw_disk.contains("/Users/[REDACTED_USER]"));
    assert!(raw_disk.contains("[REDACTED_KEY]"));
    assert!(raw_disk.contains("[REDACTED_JWT]"));
    assert!(raw_disk.contains("[REDACTED_PRIVATE_KEY]"));

    let env = read_session_capsule(&vault_root, "harness-a", "sess-001").expect("read back");
    assert!(env.untrusted_data);
    assert!(!env.provenance.is_empty());
    assert_eq!(env.harness_id, "harness-a");
    assert_eq!(env.session_id, "sess-001");
    assert_eq!(env.worktree_id, "wt-harness-a");
    assert_eq!(env.updated_at, "2026-12-08T06:10:00Z");
    assert_eq!(env.data.story_id, "E04-S01");
    assert_eq!(env.data.touched_files, vec!["crates/pg-vault/src/layer1.rs"]);
}

#[test]
fn layer1_path_claims_conflict_and_release() {
    let dir = TempDir::new().expect("tempdir");
    let vault_root = dir.path().join("vault");

    let claim_a = PathClaim {
        harness_id: "harness-a".to_string(),
        session_id: "sess-a".to_string(),
        worktree_id: "wt-a".to_string(),
        paths: vec![
            "crates/pg-vault/src/layer1.rs".to_string(),
            "crates/pg-vault/src/index.rs".to_string(),
        ],
        symbols: Vec::new(),
        ttl_secs: 1800,
        expires_at: "2099-01-01T00:00:00Z".to_string(),
        owner_pid: None,
        claimed_at: "2026-12-08T06:11:00Z".to_string(),
    };
    let state = claim_paths(&vault_root, &claim_a).expect("claim A");
    assert_eq!(state.claims.len(), 1);

    // Overlapping claim by harness-b must fail with Conflict
    let claim_b_conflict = PathClaim {
        harness_id: "harness-b".to_string(),
        session_id: "sess-b".to_string(),
        worktree_id: "wt-b".to_string(),
        paths: vec!["crates/pg-vault/src/layer1.rs".to_string()],
        symbols: Vec::new(),
        ttl_secs: 1800,
        expires_at: "2099-01-01T00:00:00Z".to_string(),
        owner_pid: None,
        claimed_at: "2026-12-08T06:11:10Z".to_string(),
    };
    let err = claim_paths(&vault_root, &claim_b_conflict).unwrap_err();
    assert!(matches!(err, VaultError::Conflict(_)), "got {err:?}");

    // Disjoint claim by harness-b succeeds
    let claim_b_ok = PathClaim {
        harness_id: "harness-b".to_string(),
        session_id: "sess-b".to_string(),
        worktree_id: "wt-b".to_string(),
        paths: vec!["crates/pg-vault/src/links.rs".to_string()],
        symbols: Vec::new(),
        ttl_secs: 1800,
        expires_at: "2099-01-01T00:00:00Z".to_string(),
        owner_pid: None,
        claimed_at: "2026-12-08T06:11:20Z".to_string(),
    };
    let state = claim_paths(&vault_root, &claim_b_ok).expect("claim B disjoint");
    assert_eq!(state.claims.len(), 2);

    // Release one path from A, then B can claim it
    let partial = vec!["crates/pg-vault/src/layer1.rs".to_string()];
    release_paths(&vault_root, "harness-a", "sess-a", Some(&partial)).expect("partial release");
    claim_paths(&vault_root, &claim_b_conflict).expect("B claims released path");

    // Release all remaining paths for A
    let final_state =
        release_paths(&vault_root, "harness-a", "sess-a", None).expect("full release A");
    assert_eq!(final_state.claims.len(), 1);
    assert_eq!(final_state.claims[0].harness_id, "harness-b");
}

#[test]
fn layer1_handoff_lifecycle_and_timeline_redaction() {
    let dir = TempDir::new().expect("tempdir");
    let vault_root = dir.path().join("vault");

    let handoff = HandoffRecord {
        handoff_id: "HO-001".to_string(),
        from_harness: "harness-a".to_string(),
        from_session: "sess-a".to_string(),
        to_harness: Some("harness-b".to_string()),
        to_session: None,
        correlation_id: None,
        hop_count: 0,
        idempotency_key: None,
        result_capsule_id: None,
        branch: "feat/e04".to_string(),
        worktree_id: "wt-a".to_string(),
        story_id: "E04-S01".to_string(),
        title: "Handoff index task".to_string(),
        summary: "Read /Users/dev/keys with ghp_1234567890abcdefghij1234567890".to_string(),
        status: HandoffStatus::Open,
        touched_files: vec!["crates/pg-vault/src/index.rs".to_string()],
        touched_symbols: vec!["pg_vault::index::sync_vault_index".to_string()],
        annotations: vec!["fr:FR-07".to_string()],
        created_at: "2026-12-08T06:12:00Z".to_string(),
        updated_at: "2026-12-08T06:12:00Z".to_string(),
    };

    let saved = enqueue_handoff(&vault_root, &handoff).expect("enqueue");
    assert!(!saved.summary.contains("/Users/dev"));
    assert!(!saved.summary.contains("ghp_1234567890abcdefghij1234567890"));

    // Invalid direct open -> completed transition must fail
    let bad = transition_handoff(
        &vault_root,
        "HO-001",
        HandoffStatus::Completed,
        "harness-b",
        "sess-b",
        "2026-12-08T06:12:10Z",
    );
    assert!(matches!(bad, Err(VaultError::InvalidTransition { .. })));

    // Valid: open -> accepted -> completed -> archived
    let acc = transition_handoff(
        &vault_root,
        "HO-001",
        HandoffStatus::Accepted,
        "harness-b",
        "sess-b",
        "2026-12-08T06:12:20Z",
    )
    .expect("open -> accepted");
    assert_eq!(acc.status, HandoffStatus::Accepted);

    let comp = transition_handoff(
        &vault_root,
        "HO-001",
        HandoffStatus::Completed,
        "harness-b",
        "sess-b",
        "2026-12-08T06:12:30Z",
    )
    .expect("accepted -> completed");
    assert_eq!(comp.status, HandoffStatus::Completed);

    let arch = transition_handoff(
        &vault_root,
        "HO-001",
        HandoffStatus::Archived,
        "harness-b",
        "sess-b",
        "2026-12-08T06:12:40Z",
    )
    .expect("completed -> archived");
    assert_eq!(arch.status, HandoffStatus::Archived);

    // Further transitions out of Archived must fail
    let after_arch = transition_handoff(
        &vault_root,
        "HO-001",
        HandoffStatus::Accepted,
        "harness-a",
        "sess-a",
        "2026-12-08T06:12:50Z",
    );
    assert!(matches!(
        after_arch,
        Err(VaultError::InvalidTransition { .. })
    ));

    let raw_timeline =
        fs::read_to_string(vault_root.join("timeline.jsonl")).expect("read timeline");
    assert!(!raw_timeline.contains("/Users/dev"));
    assert!(!raw_timeline.contains("ghp_1234567890abcdefghij1234567890"));
    let events = read_timeline(&vault_root).expect("parse timeline");
    assert_eq!(events.len(), 4);

    // Second handoff: open -> accepted -> archived directly
    let mut ho2 = handoff;
    ho2.handoff_id = "HO-002".to_string();
    enqueue_handoff(&vault_root, &ho2).expect("enqueue HO-002");
    transition_handoff(
        &vault_root,
        "HO-002",
        HandoffStatus::Accepted,
        "harness-b",
        "sess-b",
        "2026-12-08T06:13:00Z",
    )
    .expect("HO-002 open -> accepted");
    let ho2_arch = transition_handoff(
        &vault_root,
        "HO-002",
        HandoffStatus::Archived,
        "harness-b",
        "sess-b",
        "2026-12-08T06:13:10Z",
    )
    .expect("HO-002 accepted -> archived");
    assert_eq!(ho2_arch.status, HandoffStatus::Archived);
}

#[test]
fn concurrent_cross_harness_writes_under_lock() {
    let dir = TempDir::new().expect("tempdir");
    let vault_root = dir.path().join("vault");

    std::thread::scope(|scope| {
        for idx in 0..8 {
            let root = vault_root.clone();
            scope.spawn(move || {
                let harness = if idx % 2 == 0 { "harness-a" } else { "harness-b" };
                let sid = format!("sess-{idx}");
                let cap = make_capsule(
                    harness,
                    &sid,
                    &format!("Concurrent summary {idx}"),
                    &format!("Concurrent body {idx}"),
                );
                publish_session_capsule(&root, &cap).expect("concurrent publish");
                let claim = PathClaim {
                    harness_id: harness.to_string(),
                    session_id: sid.clone(),
                    worktree_id: format!("wt-{idx}"),
                    paths: vec![format!("src/mod_{idx}.rs")],
                    symbols: Vec::new(),
                    ttl_secs: 1800,
                    expires_at: "2099-01-01T00:00:00Z".to_string(),
                    owner_pid: None,
                    claimed_at: "2026-12-08T06:30:00Z".to_string(),
                };
                claim_paths(&root, &claim).expect("concurrent disjoint claim");
            });
        }
    });

    let stats = sync_vault_index(&vault_root).expect("sync concurrent");
    assert_eq!(stats.added, 8);
    assert_eq!(stats.total_docs, 8);
}

#[test]
fn layer2_incremental_fts5_sync_prune_and_layer1_fallback() {
    let dir = TempDir::new().expect("tempdir");
    let vault_root = dir.path().join("vault");

    let cap_a = make_capsule(
        "harness-a",
        "sess-a1",
        "Implement incremental FTS5 tokenizer",
        "Added unicode61 remove_diacritics 2 indexing for vault_docs.",
    );
    let cap_b = make_capsule(
        "harness-b",
        "sess-b1",
        "Legacy telemetry cleanup",
        "Removed zephyr_obsolete_marker from pipeline.",
    );
    publish_session_capsule(&vault_root, &cap_a).expect("publish A");
    let path_b = publish_session_capsule(&vault_root, &cap_b).expect("publish B");

    let ho = HandoffRecord {
        handoff_id: "HO-100".to_string(),
        from_harness: "harness-a".to_string(),
        from_session: "sess-a1".to_string(),
        to_harness: Some("harness-b".to_string()),
        to_session: None,
        correlation_id: None,
        hop_count: 0,
        idempotency_key: None,
        result_capsule_id: None,
        branch: "feat/e04-vault".to_string(),
        worktree_id: "wt-harness-a".to_string(),
        story_id: "E04-S02".to_string(),
        title: "Review FTS5 BM25 ranking".to_string(),
        summary: "Ensure BM25 orders vault_fts matches cleanly.".to_string(),
        status: HandoffStatus::Open,
        touched_files: vec!["crates/pg-vault/src/index.rs".to_string()],
        touched_symbols: vec![],
        annotations: vec![],
        created_at: "2026-12-08T06:15:00Z".to_string(),
        updated_at: "2026-12-08T06:15:00Z".to_string(),
    };
    enqueue_handoff(&vault_root, &ho).expect("enqueue handoff");

    let stats1 = sync_vault_index(&vault_root).expect("first sync");
    assert_eq!(stats1.added, 3);
    assert_eq!(stats1.updated, 0);
    assert_eq!(stats1.skipped, 0);
    assert_eq!(stats1.pruned, 0);
    assert_eq!(stats1.total_docs, 3);

    // Verify WAL mode on vault-index.sqlite
    let db_path = vault_root.join("vault-index.sqlite");
    let conn = Connection::open(&db_path).expect("open sqlite");
    let mode: String = conn
        .query_row("PRAGMA journal_mode;", [], |r| r.get(0))
        .expect("pragma");
    assert_eq!(mode.to_lowercase(), "wal");
    drop(conn);

    // Second sync with zero changes must skip all 3
    let stats2 = sync_vault_index(&vault_root).expect("second sync");
    assert_eq!(stats2.added, 0);
    assert_eq!(stats2.updated, 0);
    assert_eq!(stats2.skipped, 3);
    assert_eq!(stats2.pruned, 0);

    // Update cap_a and delete cap_b from Layer 1
    let cap_a_v2 = make_capsule(
        "harness-a",
        "sess-a1",
        "Implement incremental FTS5 tokenizer v2",
        "Added aurora_signal_keyword and unicode61 remove_diacritics 2.",
    );
    publish_session_capsule(&vault_root, &cap_a_v2).expect("republish A");
    fs::remove_file(&path_b).expect("delete B");

    let stats3 = sync_vault_index(&vault_root).expect("third sync");
    assert_eq!(stats3.added, 0);
    assert_eq!(stats3.updated, 1);
    assert_eq!(stats3.skipped, 1);
    assert_eq!(stats3.pruned, 1);
    assert_eq!(stats3.total_docs, 2);

    // Deleted B doc must not appear in FTS5 search
    let gone = search_vault(
        &vault_root,
        "zephyr_obsolete_marker",
        &VaultSearchFilters::default(),
        10,
    )
    .expect("search gone");
    assert!(gone.is_empty());

    // Updated A doc appears via SQLite FTS5 with IDPI provenance
    let hits = search_vault(
        &vault_root,
        "aurora_signal_keyword",
        &VaultSearchFilters {
            harness_id: Some("harness-a".to_string()),
            ..Default::default()
        },
        10,
    )
    .expect("search fts5");
    assert_eq!(hits.len(), 1);
    assert!(hits[0].untrusted_data);
    assert_eq!(hits[0].harness_id, "harness-a");
    assert_eq!(hits[0].session_id, "sess-a1");
    assert_eq!(hits[0].data.source_layer, "sqlite_fts5");

    // Empty SQLite DB must fall back gracefully to Layer 1
    {
        let conn = Connection::open(&db_path).expect("open sqlite");
        conn.execute_batch("DELETE FROM vault_fts; DELETE FROM vault_docs;")
            .expect("wipe sqlite rows");
    }
    let empty_db_hits = search_vault(
        &vault_root,
        "aurora_signal_keyword",
        &VaultSearchFilters::default(),
        10,
    )
    .expect("search empty db fallback");
    assert_eq!(empty_db_hits.len(), 1);
    assert_eq!(empty_db_hits[0].data.source_layer, "layer1_fallback");
    assert!(empty_db_hits[0].untrusted_data);

    // Absent SQLite DB must also fall back gracefully to Layer 1
    for suffix in ["", "-wal", "-shm"] {
        let p = PathBuf::from(format!("{}{}", db_path.display(), suffix));
        if p.exists() {
            fs::remove_file(p).expect("remove sqlite file");
        }
    }
    let no_db_hits = search_vault(
        &vault_root,
        "aurora_signal_keyword",
        &VaultSearchFilters::default(),
        10,
    )
    .expect("search layer1 fallback");
    assert_eq!(no_db_hits.len(), 1);
    assert_eq!(no_db_hits[0].data.source_layer, "layer1_fallback");
    assert!(no_db_hits[0].untrusted_data);
}

#[test]
fn layer3_vault_links_graph_reader_join_and_cascade_prune() {
    let dir = TempDir::new().expect("tempdir");
    let vault_root = dir.path().join("vault");
    let graph_db_path = dir.path().join("base.db");

    {
        let mut writer = GraphWriter::open(&graph_db_path).expect("open graph writer");
        writer
            .upsert_nodes(&[
                NodeInput {
                    label: "Function".to_string(),
                    name: "publish_capsule".to_string(),
                    qualified_name: "src.vault.codec.publish_capsule".to_string(),
                    file_path: "crates/pg-vault/src/layer1.rs".to_string(),
                    start_line: 10,
                    end_line: 40,
                    props_json: "{}".to_string(),
                    doc_text: "Publishes session capsule".to_string(),
                },
                NodeInput {
                    label: "Function".to_string(),
                    name: "create_order".to_string(),
                    qualified_name: "src.api.orders.create_order".to_string(),
                    file_path: "src/api/orders.rs".to_string(),
                    start_line: 1,
                    end_line: 25,
                    props_json: "{}".to_string(),
                    doc_text: "Creates an order".to_string(),
                },
            ])
            .expect("upsert nodes");
        writer
            .upsert_annotations(&[AnnotationInput {
                namespace: "fr".to_string(),
                key: "FR-07".to_string(),
                file_path: "specs/PRODUCT.md".to_string(),
                line: 50,
                target_qn: Some("src.vault.codec.publish_capsule".to_string()),
            }])
            .expect("upsert annotations");
        writer.seal_to_delete_mode().expect("seal graph");
    }

    let reader = GraphReader::open_immutable_readonly(&graph_db_path).expect("open graph reader");

    let cap = SessionCapsule {
        session_id: "sess-link-1".to_string(),
        harness_id: "harness-a".to_string(),
        branch: "feat/e04-links".to_string(),
        worktree_id: "wt-main".to_string(),
        story_id: "E04-S03".to_string(),
        touched_files: vec!["crates/pg-vault/src/layer1.rs".to_string()],
        touched_symbols: vec![
            "src.vault.codec.publish_capsule".to_string(),
            "create_order".to_string(),
            "unresolved_custom_symbol".to_string(),
        ],
        annotations: vec!["fr:FR-07".to_string()],
        updated_at: "2026-12-08T06:20:00Z".to_string(),
        summary: "Cross-link vault session to graph nodes".to_string(),
        body: "Verified graph enrichment for publish_capsule and create_order.".to_string(),
        ..Default::default()
    };
    let cap_path = publish_session_capsule(&vault_root, &cap).expect("publish");

    let link_stats = link_vault_to_graph(&vault_root, Some(&reader)).expect("link vault");
    assert!(link_stats.validated_symbols >= 2);
    assert_eq!(link_stats.unresolved_symbols, 1);
    assert!(link_stats.validated_annotations >= 1);
    assert!(link_stats.enriched_links >= 1);

    // Query by file
    let by_file =
        query_vault_links(&vault_root, "crates/pg-vault/src/layer1.rs").expect("query file");
    assert_eq!(by_file.len(), 1);
    assert!(by_file[0].untrusted_data);
    assert_eq!(by_file[0].data.link_kind, "file");

    // Query by enriched canonical symbol QN (resolved from short name "create_order")
    let by_enriched_sym =
        query_vault_links(&vault_root, "src.api.orders.create_order").expect("query enriched");
    assert_eq!(by_enriched_sym.len(), 1);
    assert_eq!(by_enriched_sym[0].data.link_kind, "symbol");
    assert_eq!(by_enriched_sym[0].harness_id, "harness-a");
    assert_eq!(by_enriched_sym[0].session_id, "sess-link-1");

    // Query by enriched file path from resolved node
    let by_enriched_file =
        query_vault_links(&vault_root, "src/api/orders.rs").expect("query enriched file");
    assert_eq!(by_enriched_file.len(), 1);
    assert_eq!(by_enriched_file[0].data.link_kind, "file");

    // Query by annotation
    let by_ann = query_vault_links(&vault_root, "fr:FR-07").expect("query annotation");
    assert_eq!(by_ann.len(), 1);
    assert_eq!(by_ann[0].data.link_kind, "annotation");

    // Query by branch
    let by_branch = query_vault_links(&vault_root, "feat/e04-links").expect("query branch");
    assert_eq!(by_branch.len(), 1);
    assert_eq!(by_branch[0].data.link_kind, "branch");

    // Delete capsule from Layer 1 and sync -> vault_links must be pruned via ON DELETE CASCADE
    fs::remove_file(&cap_path).expect("remove capsule");
    let sync_after = sync_vault_index(&vault_root).expect("sync after delete");
    assert_eq!(sync_after.pruned, 1);

    let pruned_links =
        query_vault_links(&vault_root, "src.vault.codec.publish_capsule").expect("query pruned");
    assert!(pruned_links.is_empty());
}

#[test]
fn security_symlink_traversal_and_inline_cap_enforced() {
    let dir = TempDir::new().expect("tempdir");
    let outside = dir.path().join("outside");
    fs::create_dir_all(&outside).expect("mkdir outside");

    // Symlinked vault_root must be rejected
    #[cfg(unix)]
    {
        let symlink_vault = dir.path().join("vault-symlink");
        symlink(&outside, &symlink_vault).expect("symlink vault_root");
        let cap = make_capsule("harness-a", "sess-1", "Summary", "Body");
        let err = publish_session_capsule(&symlink_vault, &cap).unwrap_err();
        assert!(matches!(err, VaultError::PathEscape(_)), "got {err:?}");
    }

    // Symlinked subdirectory inside vault_root must be rejected by both Layer 1 and Layer 2
    let real_vault = dir.path().join("real-vault");
    fs::create_dir_all(real_vault.join("sessions")).expect("mkdir sessions");
    #[cfg(unix)]
    {
        symlink(&outside, real_vault.join("sessions/harness-evil")).expect("symlink sub");
        let cap = make_capsule("harness-evil", "sess-1", "Summary", "Body");
        let err = publish_session_capsule(&real_vault, &cap).unwrap_err();
        assert!(matches!(err, VaultError::PathEscape(_)), "got {err:?}");
        let sync_err = sync_vault_index(&real_vault).unwrap_err();
        assert!(matches!(sync_err, VaultError::PathEscape(_)), "got {sync_err:?}");
    }

    // Traversal IDs must be rejected
    let cap_vault = dir.path().join("cap-vault");
    for bad_id in ["", ".", "..", "../escape", "a/b", "a\\b", ".hidden"] {
        let cap = make_capsule(bad_id, "sess-1", "Summary", "Body");
        let err = publish_session_capsule(&cap_vault, &cap).unwrap_err();
        assert!(
            matches!(err, VaultError::InvalidId(_) | VaultError::PathEscape(_)),
            "expected id/escape error for {bad_id:?}, got {err:?}"
        );
    }

    // Over-long capsule body must be capped to <= 5,000 chars on read/search responses
    let long_body = "x".repeat(MAX_INLINE_TEXT_CHARS + 1_500);
    let long_cap = make_capsule(
        "harness-a",
        "sess-long",
        "Long body test",
        &format!("unique_cap_marker {long_body}"),
    );
    publish_session_capsule(&cap_vault, &long_cap).expect("publish long");
    let read_env = read_session_capsule(&cap_vault, "harness-a", "sess-long").expect("read long");
    assert!(read_env.data.body.chars().count() <= MAX_INLINE_TEXT_CHARS);

    sync_vault_index(&cap_vault).expect("sync long");
    let search_hits = search_vault(
        &cap_vault,
        "unique_cap_marker",
        &VaultSearchFilters::default(),
        5,
    )
    .expect("search long");
    assert_eq!(search_hits.len(), 1);
    assert!(search_hits[0].data.snippet.chars().count() <= MAX_INLINE_TEXT_CHARS);
}

#[test]
fn layer1_claim_path_normalization_malformed_tolerance_and_envelopes() {
    use pg_vault::{
        read_handoff_queue_enveloped, read_timeline_enveloped, read_vault_sessions_enveloped,
    };

    let dir = TempDir::new().expect("tempdir");
    let vault_root = dir.path().join("vault");

    // Claiming "./src//a.rs" vs "src/a.rs" across harnesses MUST conflict after normalization
    claim_paths(
        &vault_root,
        &PathClaim {
            harness_id: "harness-a".to_string(),
            session_id: "sess-a".to_string(),
            worktree_id: "wt-a".to_string(),
            paths: vec!["src/a.rs".to_string()],
            symbols: Vec::new(),
            ttl_secs: 1800,
            expires_at: "2099-01-01T00:00:00Z".to_string(),
            owner_pid: None,
            claimed_at: "2026-12-08T06:20:00Z".to_string(),
        },
    )
    .expect("claim A");
    let conflict = claim_paths(
        &vault_root,
        &PathClaim {
            harness_id: "harness-b".to_string(),
            session_id: "sess-b".to_string(),
            worktree_id: "wt-b".to_string(),
            paths: vec!["./src//a.rs".to_string()],
            symbols: Vec::new(),
            ttl_secs: 1800,
            expires_at: "2099-01-01T00:00:00Z".to_string(),
            owner_pid: None,
            claimed_at: "2026-12-08T06:21:00Z".to_string(),
        },
    )
    .unwrap_err();
    assert!(
        matches!(conflict, VaultError::Conflict(_)),
        "normalized claim path must conflict, got {conflict:?}"
    );

    // Malformed .md file in sessions dir must NOT abort sync_vault_index of valid capsules
    let good = make_capsule(
        "harness-a",
        "sess-good",
        "Good capsule",
        "Healthy vault entry resilient_sync_ok",
    );
    publish_session_capsule(&vault_root, &good).expect("publish good");
    let bad_md_dir = vault_root.join("sessions").join("harness-a");
    fs::write(bad_md_dir.join("broken.md"), "not valid yaml frontmatter").expect("write broken");

    let stats = sync_vault_index(&vault_root).expect("sync tolerates broken md");
    assert_eq!(stats.added, 1);

    // Enveloped handoff, timeline, and session readers carry untrusted_data = true
    enqueue_handoff(
        &vault_root,
        &HandoffRecord {
            handoff_id: "HO-900".to_string(),
            from_harness: "harness-a".to_string(),
            from_session: "sess-good".to_string(),
            to_harness: None,
            to_session: None,
            correlation_id: None,
            hop_count: 0,
            idempotency_key: None,
            result_capsule_id: None,
            branch: "main".to_string(),
            worktree_id: "wt-a".to_string(),
            story_id: "E04-S01".to_string(),
            title: "Check envelope".to_string(),
            summary: "Body".to_string(),
            status: HandoffStatus::Open,
            touched_files: vec!["src/a.rs".to_string()],
            touched_symbols: vec![],
            annotations: vec![],
            created_at: "2026-12-08T06:22:00Z".to_string(),
            updated_at: "2026-12-08T06:22:00Z".to_string(),
        },
    )
    .expect("enqueue");

    let sess_env = read_vault_sessions_enveloped(&vault_root).expect("sess env");
    assert!(sess_env.untrusted_data);
    let ho_envs = read_handoff_queue_enveloped(&vault_root).expect("ho env");
    assert_eq!(ho_envs.len(), 1);
    assert!(ho_envs[0].untrusted_data);
    let tl_envs = read_timeline_enveloped(&vault_root).expect("tl env");
    assert_eq!(tl_envs.len(), 1);
    assert!(tl_envs[0].untrusted_data);
}

#[test]
fn e11_session_capsule_idpi_cap_mode_freshness_routing_index_and_filters() {
    use pg_core::sha256_hex;
    use pg_vault::{
        evaluate_freshness, read_vault_routing_index, rebuild_vault_routing_index,
        CodeRefSnapshot, FreshnessStatus, DEFAULT_ROUTING_INDEX_MAX_BYTES, IDPI_FENCE_HEADER,
    };

    let dir = TempDir::new().expect("tempdir");
    let repo_root = dir.path().join("repo");
    fs::create_dir_all(repo_root.join("src")).expect("mkdir src");
    let target_file = repo_root.join("src/auth.rs");
    let initial_bytes = b"pub fn verify() -> bool { true }\n";
    fs::write(&target_file, initial_bytes).expect("write target");
    let initial_sha = sha256_hex(initial_bytes);

    let vault_root = repo_root.join(".project-graph/vault");

    // 1. Over-long session body (> 8,000 chars) gets write-time capped, IDPI-fenced, and chmod 0600
    let long_body = format!("e11_unique_marker {}", "z".repeat(9_500));
    let cap = SessionCapsule {
        session_id: "sess-e11-alpha".to_string(),
        harness_id: "harness-a".to_string(),
        repo_id: "repo-e11".to_string(),
        git_sha: "abc1234567890".to_string(),
        valid_from_sha: "abc1234567890".to_string(),
        branch: "feat/e11".to_string(),
        worktree_id: "wt-main".to_string(),
        story_id: "E11-S02".to_string(),
        tags: vec!["auth".to_string(), "portable".to_string()],
        code_refs: vec![CodeRefSnapshot {
            file_path: "src/auth.rs".to_string(),
            symbol_qn: Some("verify".to_string()),
            file_sha256: initial_sha.clone(),
        }],
        touched_files: vec!["src/auth.rs".to_string()],
        touched_symbols: vec!["verify".to_string()],
        annotations: vec!["fr:FR-11".to_string()],
        updated_at: "2026-12-22T07:00:00Z".to_string(),
        summary: "Auth verification handoff".to_string(),
        body: long_body,
        ..Default::default()
    };

    let cap_path = publish_session_capsule(&vault_root, &cap).expect("publish e11 cap");
    let raw_disk = fs::read_to_string(&cap_path).expect("read disk");
    assert!(
        raw_disk.contains(IDPI_FENCE_HEADER),
        "session capsule on disk must carry IDPI fence"
    );
    assert!(
        raw_disk.contains("truncated: true"),
        "over-long capsule must set truncated: true"
    );
    assert!(
        raw_disk.len() < 9_200,
        "write-time cap must bound body before writing to disk, got {} bytes",
        raw_disk.len()
    );

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = fs::metadata(&cap_path).expect("stat").permissions().mode() & 0o777;
        assert_eq!(mode, 0o600, "session capsule must be written with mode 0600");
    }

    // 2. Second capsule with different session_id and tags for filter tests
    let cap_other = SessionCapsule {
        session_id: "sess-e11-beta".to_string(),
        harness_id: "harness-b".to_string(),
        branch: "feat/e11".to_string(),
        worktree_id: "wt-main".to_string(),
        story_id: "E11-S03".to_string(),
        tags: vec!["ui".to_string()],
        updated_at: "2026-12-22T07:01:00Z".to_string(),
        summary: "UI picker note".to_string(),
        body: "e11_unique_marker unrelated ui note".to_string(),
        ..Default::default()
    };
    publish_session_capsule(&vault_root, &cap_other).expect("publish beta");

    // 3. Legacy SessionCapsule YAML without code_refs/tags parses cleanly
    let legacy_dir = vault_root.join("sessions/harness-legacy");
    fs::create_dir_all(&legacy_dir).expect("mkdir legacy");
    let legacy_md = concat!(
        "---\n",
        "session_id: \"sess-legacy\"\n",
        "harness_id: \"harness-legacy\"\n",
        "branch: \"main\"\n",
        "worktree_id: \"wt-main\"\n",
        "story_id: \"E04-S01\"\n",
        "touched_files: []\n",
        "touched_symbols: []\n",
        "annotations: []\n",
        "updated_at: \"2026-12-01T00:00:00Z\"\n",
        "summary: \"Legacy summary\"\n",
        "---\n\n",
        "Legacy body content\n",
    );
    fs::write(legacy_dir.join("sess-legacy.md"), legacy_md).expect("write legacy");
    let legacy_env =
        read_session_capsule(&vault_root, "harness-legacy", "sess-legacy").expect("read legacy");
    assert_eq!(legacy_env.data.session_id, "sess-legacy");
    assert!(legacy_env.data.tags.is_empty());
    assert!(legacy_env.data.code_refs.is_empty());
    assert!(legacy_env.data.untrusted_data);

    // 4. code_refs freshness lifecycle: FRESH -> STALE_BY_CODE_CHANGE -> MISSING_TARGET
    let fresh_report =
        evaluate_freshness(&repo_root, &vault_root, None, None).expect("fresh");
    let sess_row = fresh_report
        .items
        .iter()
        .find(|r| {
            r.item_kind == "session_capsule" && r.item_id == "session:harness-a:sess-e11-alpha"
        })
        .expect("session freshness row");
    assert_eq!(sess_row.status, FreshnessStatus::Fresh);

    fs::write(&target_file, b"pub fn verify() -> bool { false }\n").expect("modify target");
    let stale_report =
        evaluate_freshness(&repo_root, &vault_root, None, None).expect("stale");
    let stale_row = stale_report
        .items
        .iter()
        .find(|r| {
            r.item_kind == "session_capsule" && r.item_id == "session:harness-a:sess-e11-alpha"
        })
        .expect("stale row");
    assert_eq!(stale_row.status, FreshnessStatus::StaleByCodeChange);

    fs::remove_file(&target_file).expect("delete target");
    let missing_report =
        evaluate_freshness(&repo_root, &vault_root, None, None).expect("missing");
    let missing_row = missing_report
        .items
        .iter()
        .find(|r| {
            r.item_kind == "session_capsule" && r.item_id == "session:harness-a:sess-e11-alpha"
        })
        .expect("missing row");
    assert_eq!(missing_row.status, FreshnessStatus::MissingTarget);

    // 5. Routing index bounded <= 2,048 bytes
    rebuild_vault_routing_index(
        &repo_root,
        &vault_root,
        "repo-e11",
        DEFAULT_ROUTING_INDEX_MAX_BYTES,
    )
    .expect("rebuild index");
    let idx_bytes = fs::read(vault_root.join("vault-index.yaml")).expect("read index bytes");
    assert!(
        idx_bytes.len() <= DEFAULT_ROUTING_INDEX_MAX_BYTES,
        "vault-index.yaml must be <= 2048 bytes, got {}",
        idx_bytes.len()
    );
    let idx_doc = read_vault_routing_index(&vault_root)
        .expect("parse routing index")
        .expect("routing index exists");
    assert!(idx_doc.capsules.len() >= 3);

    // 6. search_vault filtering by session_id + tags works BOTH with SQLite FTS5 AND Layer-1 fallback
    sync_vault_index(&vault_root).expect("sync sqlite");
    let filters = VaultSearchFilters {
        session_id: Some("sess-e11-alpha".to_string()),
        tags: vec!["auth".to_string()],
        ..Default::default()
    };
    let hits_sqlite =
        search_vault(&vault_root, "e11_unique_marker", &filters, 10).expect("search sqlite");
    assert_eq!(hits_sqlite.len(), 1);
    assert_eq!(hits_sqlite[0].session_id, "sess-e11-alpha");

    fs::remove_file(vault_root.join("vault-index.sqlite")).expect("remove sqlite");
    let hits_fallback =
        search_vault(&vault_root, "e11_unique_marker", &filters, 10).expect("search fallback");
    assert_eq!(hits_fallback.len(), 1);
    assert_eq!(hits_fallback[0].session_id, "sess-e11-alpha");
}
