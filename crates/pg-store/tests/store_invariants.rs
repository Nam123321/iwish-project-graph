use pg_store::{
    decode_surface, diff_surface, encode_surface, EdgeInput, GraphReader, GraphWriter,
    LspSurfacePayload, NodeInput, StoreError, SurfaceDef, SurfaceDiff,
};
use std::path::Path;
use std::sync::Arc;
use std::thread;
use std::time::Instant;
use tempfile::TempDir;

#[test]
fn test_imports_local_name_gen_dedup_and_seal_to_delete_mode() {
    let tmp = TempDir::new().unwrap();
    let db_path = tmp.path().join("base.db");

    {
        let mut writer = GraphWriter::open(&db_path).expect("open writer");
        writer
            .upsert_nodes(&[
                NodeInput {
                    label: "Module".into(),
                    name: "mod_a".into(),
                    qualified_name: "src.mod_a".into(),
                    file_path: "src/mod_a.py".into(),
                    start_line: 1,
                    end_line: 20,
                    props_json: "{}".into(),
                    doc_text: "caller module".into(),
                },
                NodeInput {
                    label: "Module".into(),
                    name: "mod_b".into(),
                    qualified_name: "src.mod_b".into(),
                    file_path: "src/mod_b.py".into(),
                    start_line: 1,
                    end_line: 40,
                    props_json: "{}".into(),
                    doc_text: "target module".into(),
                },
            ])
            .unwrap();

        // Two distinct named IMPORTS between identical (src, tgt) plus one exact duplicate
        writer
            .upsert_edges(&[
                EdgeInput {
                    source_qn: "src.mod_a".into(),
                    target_qn: "src.mod_b".into(),
                    edge_type: "IMPORTS".into(),
                    url_path: None,
                    local_name: Some("sym_alpha".into()),
                    props_json: "{}".into(),
                },
                EdgeInput {
                    source_qn: "src.mod_a".into(),
                    target_qn: "src.mod_b".into(),
                    edge_type: "IMPORTS".into(),
                    url_path: None,
                    local_name: Some("sym_beta".into()),
                    props_json: "{}".into(),
                },
                EdgeInput {
                    source_qn: "src.mod_a".into(),
                    target_qn: "src.mod_b".into(),
                    edge_type: "IMPORTS".into(),
                    url_path: None,
                    local_name: Some("sym_alpha".into()),
                    props_json: "{}".into(),
                },
                EdgeInput {
                    source_qn: "src.mod_a".into(),
                    target_qn: "src.mod_b".into(),
                    edge_type: "HTTP_CALLS".into(),
                    url_path: Some("/api/orders".into()),
                    local_name: None,
                    props_json: "{}".into(),
                },
            ])
            .unwrap();

        writer.seal_to_delete_mode().expect("seal delete mode");
    }

    assert!(!Path::new(&format!("{}-wal", db_path.display())).exists());
    assert!(!Path::new(&format!("{}-shm", db_path.display())).exists());

    let reader = GraphReader::open_immutable_readonly(&db_path).expect("open reader");
    let stats = reader.get_stats().unwrap();
    assert_eq!(stats.nodes_count, 2);
    assert_eq!(stats.edges_count, 3);
    assert_eq!(stats.journal_mode.to_ascii_lowercase(), "delete");

    let imports = reader
        .get_neighbors("src.mod_a", Some("IMPORTS"), true)
        .unwrap();
    assert_eq!(imports.len(), 2);
    assert_eq!(imports[0].local_name, "sym_alpha");
    assert_eq!(imports[1].local_name, "sym_beta");

    // Verify partial index idx_edges_url_path DDL definition
    let idx_sql: String = reader
        .connection()
        .query_row(
            "SELECT sql FROM sqlite_master WHERE type='index' AND name='idx_edges_url_path'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert!(idx_sql.contains("WHERE url_path IS NOT NULL"));
}

#[test]
fn test_lsp_surface_zstd_closure_repair_and_empty_vs_missing_distinction() {
    let tmp = TempDir::new().unwrap();
    let db_path = tmp.path().join("surface.db");

    let surface_non_empty = LspSurfacePayload::canonical(
        "rust",
        vec![SurfaceDef {
            name: "resolve".into(),
            qualified_name: "src.resolver.resolve".into(),
            label: "Function".into(),
            signature: "fn(&str) -> bool".into(),
        }],
        vec![],
        None,
    );
    let surface_empty = LspSurfacePayload::canonical("rust", vec![], vec![], None);

    let enc_a = encode_surface(&surface_non_empty).unwrap();
    let enc_empty = encode_surface(&surface_empty).unwrap();

    {
        let mut writer = GraphWriter::open(&db_path).unwrap();
        writer
            .upsert_lsp_surface("src/resolver.rs", &enc_a, "")
            .unwrap();
        writer
            .upsert_lsp_surface("src/empty_mod.rs", &enc_empty, "")
            .unwrap();
        writer.seal_to_delete_mode().unwrap();
    }

    let reader = GraphReader::open_immutable_readonly(&db_path).unwrap();

    // Unchanged body edit -> identical surface_sha
    let stored_a = reader.get_lsp_surface_sha("src/resolver.rs").unwrap();
    assert_eq!(
        diff_surface(stored_a.as_deref(), &enc_a),
        SurfaceDiff::UnchangedBodyOnly
    );

    // Explicit empty-export file is distinguishable from unindexed file
    let stored_empty = reader.get_lsp_surface_sha("src/empty_mod.rs").unwrap();
    assert!(stored_empty.is_some());
    assert_eq!(
        diff_surface(stored_empty.as_deref(), &enc_empty),
        SurfaceDiff::UnchangedBodyOnly
    );

    let stored_missing = reader.get_lsp_surface_sha("src/unindexed.rs").unwrap();
    assert!(stored_missing.is_none());
    assert_eq!(
        diff_surface(stored_missing.as_deref(), &enc_empty),
        SurfaceDiff::MissingRow
    );

    let decoded = reader
        .read_lsp_surface("src/resolver.rs")
        .unwrap()
        .expect("surface");
    assert_eq!(decoded, surface_non_empty);

    // Codec version mismatch must fail closed
    let mismatch = decode_surface(1, &enc_a.defs_zstd).unwrap_err();
    assert!(matches!(mismatch, StoreError::SurfaceVersionMismatch(_)));
}

#[test]
fn test_16_concurrent_immutable_readers_sub_15ms_zero_busy() {
    let tmp = TempDir::new().unwrap();
    let db_path = Arc::new(tmp.path().join("concurrent.db"));

    {
        let mut writer = GraphWriter::open(&db_path).unwrap();
        let nodes: Vec<NodeInput> = (0..250)
            .map(|i| NodeInput {
                label: "Function".into(),
                name: format!("handle_token_refresh_{i}"),
                qualified_name: format!("src.auth.handle_token_refresh_{i}"),
                file_path: "src/auth.rs".into(),
                start_line: i * 5 + 1,
                end_line: i * 5 + 4,
                props_json: "{}".into(),
                doc_text: "refresh oauth jwt session token".into(),
            })
            .collect();
        writer.upsert_nodes(&nodes).unwrap();
        writer.seal_to_delete_mode().unwrap();
    }

    let t0 = Instant::now();
    let single = GraphReader::open_immutable_readonly(&db_path).unwrap();
    let hits = single.search_nodes("token_refresh", 10).unwrap();
    let single_ms = t0.elapsed().as_secs_f64() * 1000.0;
    assert_eq!(hits.len(), 10);
    assert!(
        single_ms < 15.0,
        "expected < 15 ms immutable read, got {single_ms:.2} ms"
    );

    let mut handles = Vec::new();
    for tid in 0..16 {
        let p = Arc::clone(&db_path);
        handles.push(thread::spawn(move || {
            let r = GraphReader::open_immutable_readonly(&p)
                .unwrap_or_else(|e| panic!("thread {tid} open failed: {e}"));
            let res = r
                .search_nodes("refresh", 10)
                .unwrap_or_else(|e| panic!("thread {tid} search failed: {e}"));
            assert_eq!(res.len(), 10);
        }));
    }
    for h in handles {
        h.join().expect("reader thread panicked");
    }
}
