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

#[test]
fn test_e10_segments_fts_v3_v2_fallback_locate_speed_and_scip_carry_forward() {
    use pg_store::ScipEdgeInput;

    let tmp = TempDir::new().unwrap();
    let v3_path = tmp.path().join("v3.db");
    let v3_rebuild_path = tmp.path().join("v3_rebuild.db");
    let v2_path = tmp.path().join("v2.db");

    // 1. Build a v3 DB with 1,000+ symbols + nested symbols + camelCase/acronym names + SCIP edge.
    {
        let mut writer = GraphWriter::open(&v3_path).unwrap();
        let mut nodes = vec![
            NodeInput {
                label: "Class".into(),
                name: "OrderStateMachine".into(),
                qualified_name: "src.order.OrderStateMachine".into(),
                file_path: "src/order.rs".into(),
                start_line: 10,
                end_line: 120,
                props_json: "{}".into(),
                doc_text: "tracks order transitions".into(),
            },
            NodeInput {
                label: "Method".into(),
                name: "HTMLParser".into(),
                qualified_name: "src.order.OrderStateMachine.HTMLParser".into(),
                file_path: "src/order.rs".into(),
                start_line: 30,
                end_line: 65,
                props_json: "{}".into(),
                doc_text: "parses html markup".into(),
            },
            NodeInput {
                label: "Function".into(),
                name: "compute_retry_delay".into(),
                qualified_name: "src.retry.compute_retry_delay".into(),
                file_path: "src/retry.rs".into(),
                start_line: 1,
                end_line: 25,
                props_json: "{}".into(),
                doc_text: "exponential backoff".into(),
            },
        ];
        for i in 0..1_000 {
            nodes.push(NodeInput {
                label: "Function".into(),
                name: format!("bulk_sym_{i}"),
                qualified_name: format!("src.bulk.bulk_sym_{i}"),
                file_path: format!("src/bulk_{}.rs", i / 20),
                start_line: (i % 20) * 10 + 1,
                end_line: (i % 20) * 10 + 8,
                props_json: "{}".into(),
                doc_text: "bulk symbol".into(),
            });
        }
        writer.upsert_nodes(&nodes).unwrap();
        let inserted = writer
            .upsert_scip_edges(&[ScipEdgeInput {
                source_qn: "src.order.OrderStateMachine.HTMLParser".into(),
                target_qn: "src.retry.compute_retry_delay".into(),
                edge_type: "CALLS".into(),
                local_name: String::new(),
                props_json: r#"{"confidence":"EXTRACTED","confidence_score":1.0,"provenance":"scip_overlay"}"#.into(),
            }])
            .unwrap();
        assert_eq!(inserted, 1);
        // Re-upserting identical SCIP edge must be a no-op (0 changed).
        let reinserted = writer
            .upsert_scip_edges(&[ScipEdgeInput {
                source_qn: "src.order.OrderStateMachine.HTMLParser".into(),
                target_qn: "src.retry.compute_retry_delay".into(),
                edge_type: "CALLS".into(),
                local_name: String::new(),
                props_json: r#"{"confidence":"EXTRACTED","confidence_score":1.0,"provenance":"scip_overlay"}"#.into(),
            }])
            .unwrap();
        assert_eq!(reinserted, 0);
        writer.seal_to_delete_mode().unwrap();
    }

    let reader = GraphReader::open_immutable_readonly(&v3_path).unwrap();
    assert_eq!(reader.get_meta("schema_version").unwrap().as_deref(), Some("3"));
    assert!(reader.has_fts_segments_column());

    // Segment queries hit camelCase, acronym runs, and snake_case.
    assert!(reader
        .search_nodes("state machine", 10)
        .unwrap()
        .iter()
        .any(|h| h.name == "OrderStateMachine"));
    assert!(reader
        .search_nodes("parser", 10)
        .unwrap()
        .iter()
        .any(|h| h.name == "HTMLParser"));
    assert!(reader
        .search_nodes("retry", 10)
        .unwrap()
        .iter()
        .any(|h| h.name == "compute_retry_delay"));

    // Innermost nested enclosing symbol tie-break + warm p95 < 5ms.
    let nested = reader
        .locate_enclosing_symbol("src/order.rs", 42)
        .unwrap()
        .expect("enclosing method");
    assert_eq!(nested.qualified_name, "src.order.OrderStateMachine.HTMLParser");
    assert_eq!((nested.start_line, nested.end_line), (30, 65));

    let mut samples = Vec::with_capacity(50);
    for _ in 0..50 {
        let t0 = Instant::now();
        let _ = reader.locate_enclosing_symbol("src/order.rs", 42).unwrap();
        samples.push(t0.elapsed().as_secs_f64() * 1000.0);
    }
    samples.sort_by(|a, b| a.total_cmp(b));
    let p95 = samples[(samples.len() * 95) / 100];
    assert!(p95 < 5.0, "expected locate p95 < 5ms, got {p95:.3}ms");

    // 2. Carry-forward preserves SCIP overlay edges across base DB rebuilds.
    {
        let mut rebuilt = GraphWriter::open(&v3_rebuild_path).unwrap();
        rebuilt
            .upsert_nodes(&[
                NodeInput {
                    label: "Method".into(),
                    name: "HTMLParser".into(),
                    qualified_name: "src.order.OrderStateMachine.HTMLParser".into(),
                    file_path: "src/order.rs".into(),
                    start_line: 30,
                    end_line: 65,
                    props_json: "{}".into(),
                    doc_text: "parses html markup".into(),
                },
                NodeInput {
                    label: "Function".into(),
                    name: "compute_retry_delay".into(),
                    qualified_name: "src.retry.compute_retry_delay".into(),
                    file_path: "src/retry.rs".into(),
                    start_line: 1,
                    end_line: 25,
                    props_json: "{}".into(),
                    doc_text: "exponential backoff".into(),
                },
            ])
            .unwrap();
        rebuilt.carry_forward_ingest_state(&v3_path).unwrap();
        rebuilt.seal_to_delete_mode().unwrap();
    }
    let rr = GraphReader::open_immutable_readonly(&v3_rebuild_path).unwrap();
    let carried = rr
        .get_neighbors("src.order.OrderStateMachine.HTMLParser", Some("CALLS"), true)
        .unwrap();
    assert_eq!(carried.len(), 1);
    assert!(carried[0].props_json.contains("scip_overlay"));

    // 3. Simulated schema_version = 2 DB (5-column nodes_fts without `segments`) stays readable read-only.
    {
        let conn = rusqlite::Connection::open(&v2_path).unwrap();
        conn.execute_batch(
            "CREATE TABLE store_meta (k TEXT PRIMARY KEY, v TEXT NOT NULL);
             INSERT INTO store_meta VALUES ('schema_version', '2');
             CREATE TABLE nodes (
               id INTEGER PRIMARY KEY AUTOINCREMENT,
               label TEXT NOT NULL, name TEXT NOT NULL,
               qualified_name TEXT NOT NULL UNIQUE,
               file_path TEXT NOT NULL DEFAULT '',
               start_line INTEGER NOT NULL DEFAULT 0,
               end_line INTEGER NOT NULL DEFAULT 0,
               props_zstd BLOB, props_json TEXT NOT NULL DEFAULT '{}'
             );
             CREATE VIRTUAL TABLE nodes_fts USING fts5(name, qualified_name, label, file_path, doc_text);
             INSERT INTO nodes (label, name, qualified_name, file_path, start_line, end_line)
               VALUES ('Function', 'legacy_fn', 'src.legacy.legacy_fn', 'src/legacy.rs', 1, 10);
             INSERT INTO nodes_fts VALUES ('legacy_fn', 'src.legacy.legacy_fn', 'Function', 'src/legacy.rs', 'legacy doc');",
        )
        .unwrap();
    }
    let v2_reader = GraphReader::open_immutable_readonly(&v2_path).unwrap();
    assert!(!v2_reader.has_fts_segments_column());
    let v2_hits = v2_reader.search_nodes("legacy_fn", 5).unwrap();
    assert_eq!(v2_hits.len(), 1);
    assert_eq!(v2_hits[0].name, "legacy_fn");

    // 4. Reserved FTS5 keywords (`AND`, `OR`, `NOT`, `NEAR`) must not trigger SQLite syntax errors.
    assert!(reader.search_nodes("order OR retry NOT missing NEAR foo", 5).is_ok());

    // 5. Existing non-SCIP edge provenance must NOT be overwritten by SCIP overlay upsert.
    {
        let mut w = GraphWriter::open(&v3_rebuild_path).unwrap();
        w.upsert_nodes(&[
            NodeInput {
                label: "Function".into(),
                name: "ast_a".into(),
                qualified_name: "src.ast.ast_a".into(),
                file_path: "src/ast.rs".into(),
                start_line: 1,
                end_line: 5,
                props_json: "{}".into(),
                doc_text: String::new(),
            },
            NodeInput {
                label: "Function".into(),
                name: "ast_b".into(),
                qualified_name: "src.ast.ast_b".into(),
                file_path: "src/ast.rs".into(),
                start_line: 7,
                end_line: 10,
                props_json: "{}".into(),
                doc_text: String::new(),
            },
        ])
        .unwrap();
        w.upsert_edges(&[EdgeInput {
            source_qn: "src.ast.ast_a".into(),
            target_qn: "src.ast.ast_b".into(),
            edge_type: "CALLS".into(),
            url_path: None,
            local_name: None,
            props_json: r#"{"confidence":"EXTRACTED","provenance":"ast_call"}"#.into(),
        }])
        .unwrap();
        let overwritten = w
            .upsert_scip_edges(&[ScipEdgeInput {
                source_qn: "src.ast.ast_a".into(),
                target_qn: "src.ast.ast_b".into(),
                edge_type: "CALLS".into(),
                local_name: String::new(),
                props_json: r#"{"confidence":"EXTRACTED","provenance":"scip_overlay"}"#.into(),
            }])
            .unwrap();
        assert_eq!(overwritten, 0, "SCIP upsert must preserve existing AST edge provenance");
        w.seal_to_delete_mode().unwrap();
    }
    let check_ast = GraphReader::open_immutable_readonly(&v3_rebuild_path).unwrap();
    let ast_edges = check_ast
        .get_neighbors("src.ast.ast_a", Some("CALLS"), true)
        .unwrap();
    assert!(ast_edges[0].props_json.contains("ast_call"));
}
