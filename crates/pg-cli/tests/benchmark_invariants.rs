use pg_cli::export::CanonicalGraphIr;
use pg_cli::run_cli_args;
use pg_core::{resolve_repo_identity, resolve_storage_paths, ProjectGraphConfig, StoragePaths};
use pg_extract::{index_files_with_reader, index_workspace, IndexReport};
use pg_store::{GraphReader, GraphWriter};
use pg_worktree::{
    materialize_delta_overlay_with, GitDelta, OverlayReader, WorktreeError, DELTA_BUDGET_BYTES,
};
use serde_yaml::Value as YamlValue;
use std::fs;
use std::path::Path;
use std::sync::{Arc, Barrier};
use std::time::{Duration, Instant};
use tempfile::TempDir;

const BINARY_SIZE_CEILING_BYTES: u64 = 30 * 1024 * 1024; // 31,457,280 bytes (30 MiB)

struct BenchCorpus {
    _tmp: TempDir,
    repo_root: std::path::PathBuf,
    base_paths: StoragePaths,
    config: ProjectGraphConfig,
    file_count: usize,
    index_report: IndexReport,
    index_elapsed: Duration,
}

fn write_corpus_file(root: &Path, rel: &str, content: &str) {
    let path = root.join(rel);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(path, content).unwrap();
}

/// Generates a deterministic synthetic polyglot project (84 Rust + 83 TypeScript + 83 Python = 250 files,
/// 7 nodes per file = 1,750 nodes) and seals `base.db` via `index_workspace`.
fn build_medium_polyglot_corpus() -> BenchCorpus {
    let tmp = TempDir::new().unwrap();
    let repo_root = tmp.path().join("medium-polyglot");
    fs::create_dir_all(&repo_root).unwrap();

    write_corpus_file(
        &repo_root,
        ".project-graph.yaml",
        "annotations:\n  - namespace: fr\n    regex: \"FR-[0-9]+\"\n",
    );

    let mut file_count = 0usize;

    // 84 Rust modules (each: File + Module + 5 Functions = 7 nodes -> 588 nodes)
    for i in 0..84 {
        let rel = format!("src/rust/mod_{i:03}.rs");
        let content = format!(
            "// FR-01\npub fn rust_entry_{i:03}() -> i32 {{\n    rust_step_{i:03}(1)\n}}\n\npub fn rust_step_{i:03}(v: i32) -> i32 {{\n    rust_leaf_{i:03}(v + 1)\n}}\n\npub fn rust_leaf_{i:03}(v: i32) -> i32 {{\n    rust_aux_{i:03}(v)\n}}\n\npub fn rust_aux_{i:03}(v: i32) -> i32 {{\n    v * 2\n}}\n\npub fn rust_legacy_{i:03}() -> i32 {{\n    0\n}}\n"
        );
        write_corpus_file(&repo_root, &rel, &content);
        file_count += 1;
    }

    // 83 TypeScript modules (each: File + Module + 5 Functions = 7 nodes -> 581 nodes)
    for i in 0..83 {
        let rel = format!("src/ts/mod_{i:03}.ts");
        let content = format!(
            "// FR-02\nexport function tsEntry{i:03}(x: number): number {{\n  return tsStep{i:03}(x);\n}}\n\nexport function tsStep{i:03}(x: number): number {{\n  return tsLeaf{i:03}(x + 1);\n}}\n\nexport function tsLeaf{i:03}(x: number): number {{\n  return tsAux{i:03}(x);\n}}\n\nexport function tsAux{i:03}(x: number): number {{\n  return x * 2;\n}}\n\nexport function tsLegacy{i:03}(): number {{\n  return 0;\n}}\n"
        );
        write_corpus_file(&repo_root, &rel, &content);
        file_count += 1;
    }

    // 83 Python modules (each: File + Module + 5 Functions = 7 nodes -> 581 nodes)
    for i in 0..83 {
        let rel = format!("src/py/mod_{i:03}.py");
        let content = format!(
            "# FR-03\ndef py_entry_{i:03}(x):\n    return py_step_{i:03}(x)\n\ndef py_step_{i:03}(x):\n    return py_leaf_{i:03}(x + 1)\n\ndef py_leaf_{i:03}(x):\n    return py_aux_{i:03}(x)\n\ndef py_aux_{i:03}(x):\n    return x * 2\n\ndef py_legacy_{i:03}():\n    return 0\n"
        );
        write_corpus_file(&repo_root, &rel, &content);
        file_count += 1;
    }

    let identity = resolve_repo_identity(&repo_root).unwrap();
    let base_paths = resolve_storage_paths(&identity, "head", None, None);
    let config = ProjectGraphConfig::load_from_root(&repo_root).unwrap();

    if let Some(parent) = base_paths.base_db_path.parent() {
        fs::create_dir_all(parent).unwrap();
    }

    let index_start = Instant::now();
    let mut writer = GraphWriter::open(&base_paths.base_db_path).unwrap();
    let index_report = index_workspace(&repo_root, &config, &mut writer).unwrap();
    writer.seal_to_delete_mode().unwrap();
    drop(writer);
    let index_elapsed = index_start.elapsed();

    BenchCorpus {
        _tmp: tmp,
        repo_root,
        base_paths,
        config,
        file_count,
        index_report,
        index_elapsed,
    }
}

fn materialize_three_file_delta(corpus: &BenchCorpus, worktree_id: &str) -> (StoragePaths, u64) {
    write_corpus_file(
        &corpus.repo_root,
        "src/rust/mod_000.rs",
        "// FR-01\npub fn rust_entry_000() -> i32 {\n    canary_delta_rust_omega(1)\n}\n\npub fn canary_delta_rust_omega(v: i32) -> i32 {\n    rust_leaf_000(v + 1)\n}\n\npub fn rust_leaf_000(v: i32) -> i32 {\n    v * 3\n}\n",
    );
    write_corpus_file(
        &corpus.repo_root,
        "src/ts/mod_000.ts",
        "// FR-02\nexport function tsEntry000(x: number): number {\n  return canaryDeltaTsOmega(x);\n}\n\nexport function canaryDeltaTsOmega(x: number): number {\n  return x + 42;\n}\n",
    );
    write_corpus_file(
        &corpus.repo_root,
        "src/py/mod_000.py",
        "# FR-03\ndef py_entry_000(x):\n    return canary_delta_py_omega(x)\n\ndef canary_delta_py_omega(x):\n    return x + 99\n",
    );

    let mut delta_paths = corpus.base_paths.clone();
    delta_paths.delta_db_path = corpus
        .base_paths
        .cache_root
        .join("overlays")
        .join(format!("{worktree_id}.delta.db"));

    let delta = GitDelta {
        base_sha: "head".to_string(),
        added_or_modified: vec![
            "src/rust/mod_000.rs".to_string(),
            "src/ts/mod_000.ts".to_string(),
            "src/py/mod_000.py".to_string(),
        ],
        deleted: Vec::new(),
        dirty_files: vec![
            "src/rust/mod_000.rs".to_string(),
            "src/ts/mod_000.ts".to_string(),
            "src/py/mod_000.py".to_string(),
        ],
    };

    let base_reader =
        GraphReader::open_immutable_readonly(&corpus.base_paths.base_db_path).unwrap();
    let mat_report = materialize_delta_overlay_with(
        &delta_paths,
        &corpus.repo_root,
        &delta,
        |canon_root, changed, writer| {
            let rep = index_files_with_reader(
                canon_root,
                changed,
                &corpus.config,
                writer,
                Some(&base_reader),
            )
            .map_err(|e| WorktreeError::GitFailed(e.to_string()))?;
            Ok(rep.nodes_upserted)
        },
    )
    .unwrap();

    (delta_paths, mat_report.delta_size_bytes)
}

fn percentile_ms(samples_us: &[u128], pct: usize) -> f64 {
    if samples_us.is_empty() {
        return 0.0;
    }
    let mut sorted = samples_us.to_vec();
    sorted.sort_unstable();
    let idx = ((sorted.len() * pct).div_ceil(100))
        .saturating_sub(1)
        .min(sorted.len() - 1);
    sorted[idx] as f64 / 1000.0
}

#[test]
fn benchmark_medium_corpus_index_query_and_ir_export() {
    let corpus = build_medium_polyglot_corpus();
    assert_eq!(corpus.file_count, 250);
    assert!(
        corpus.index_report.nodes_upserted >= 1_500,
        "expected >= 1,500 nodes indexed, got {}",
        corpus.index_report.nodes_upserted
    );

    let reader = GraphReader::open_immutable_readonly(&corpus.base_paths.base_db_path).unwrap();
    let stats = reader.get_stats().unwrap();
    assert!(
        stats.nodes_count >= 1_500,
        "expected >= 1,500 stored nodes, got {}",
        stats.nodes_count
    );
    drop(reader);

    // Cold read: OverlayReader::open + FTS5 search + outbound neighbor lookup
    let cold_start = Instant::now();
    let overlay = OverlayReader::open(&corpus.base_paths).unwrap();
    let hits = overlay.search_nodes("rust_entry_042", 10).unwrap();
    let first_qn = hits
        .iter()
        .find(|h| h.name == "rust_entry_042")
        .expect("rust_entry_042 must be indexed")
        .qualified_name
        .clone();
    let outbound = overlay.get_neighbors(&first_qn, None, true).unwrap();
    let cold_query_elapsed = cold_start.elapsed();
    let cold_query_ms = cold_query_elapsed.as_secs_f64() * 1000.0;

    assert!(
        !outbound.is_empty(),
        "expected outbound CALLS edge from {first_qn}"
    );
    assert!(
        cold_query_ms < 50.0,
        "cold query latency exceeded 50 ms debug budget: {cold_query_ms:.2} ms"
    );

    // Canonical Graph JSON IR v1 export (<= 150 node slice) via run_cli_args
    let export_start = Instant::now();
    let ir_raw = run_cli_args([
        "--root",
        corpus.repo_root.to_str().unwrap(),
        "export",
        "--format",
        "json",
        "--limit",
        "150",
    ])
    .unwrap();
    let export_elapsed = export_start.elapsed();

    let ir: CanonicalGraphIr = serde_json::from_str(&ir_raw).expect("valid CanonicalGraphIr JSON");
    assert_eq!(ir.schema_version, "1.0");
    assert!(!ir.repo_id.is_empty());
    assert!(!ir.worktree_id.is_empty());
    assert!(!ir.nodes.is_empty());
    assert!(
        ir.nodes.len() <= 150,
        "IR export slice exceeded 150 nodes: {}",
        ir.nodes.len()
    );
    assert!(!ir.edges.is_empty(), "expected edges inside IR slice");
    assert!(
        ir.coverage.indexed_files >= 250,
        "expected >= 250 indexed files in coverage, got {}",
        ir.coverage.indexed_files
    );

    println!(
        "[bench:medium] files={} nodes={} edges={} index_ms={:.2} cold_query_ms={:.2} export_ms={:.2} ir_nodes={} ir_edges={}",
        corpus.file_count,
        stats.nodes_count,
        stats.edges_count,
        corpus.index_elapsed.as_secs_f64() * 1000.0,
        cold_query_ms,
        export_elapsed.as_secs_f64() * 1000.0,
        ir.nodes.len(),
        ir.edges.len(),
    );
}

#[test]
fn benchmark_multi_worktree_delta_overlay_under_2mib_canary() {
    let corpus = build_medium_polyglot_corpus();
    let delta_start = Instant::now();
    let (delta_paths, delta_size_bytes) = materialize_three_file_delta(&corpus, "wt-canary");
    let delta_elapsed = delta_start.elapsed();

    assert!(delta_size_bytes > 0, "delta.db should be non-empty");
    assert!(
        delta_size_bytes < DELTA_BUDGET_BYTES,
        "delta.db size ({delta_size_bytes} bytes) exceeded 2 MiB budget ({DELTA_BUDGET_BYTES} bytes)"
    );
    let on_disk_bytes = fs::metadata(&delta_paths.delta_db_path).unwrap().len();
    assert_eq!(on_disk_bytes, delta_size_bytes);

    // Base snapshot remains isolated and does not contain delta-only symbols
    let base_overlay = OverlayReader::open_dbs(&corpus.base_paths.base_db_path, None).unwrap();
    assert!(base_overlay
        .search_nodes("canary_delta_rust_omega", 10)
        .unwrap()
        .is_empty());
    assert!(base_overlay
        .search_nodes("canaryDeltaTsOmega", 10)
        .unwrap()
        .is_empty());
    assert!(base_overlay
        .search_nodes("canary_delta_py_omega", 10)
        .unwrap()
        .is_empty());
    assert!(
        !base_overlay
            .search_nodes("rust_legacy_000", 10)
            .unwrap()
            .is_empty(),
        "base.db still contains original rust_legacy_000"
    );

    // OverlayReader on delta.db surfaces all 3 modified-file symbols and suppresses tombstoned legacy symbol
    let lookup_start = Instant::now();
    let wt_overlay = OverlayReader::open(&delta_paths).unwrap();
    let rust_hits = wt_overlay
        .search_nodes("canary_delta_rust_omega", 10)
        .unwrap();
    let ts_hits = wt_overlay.search_nodes("canaryDeltaTsOmega", 10).unwrap();
    let py_hits = wt_overlay
        .search_nodes("canary_delta_py_omega", 10)
        .unwrap();
    let legacy_hits = wt_overlay.search_nodes("rust_legacy_000", 10).unwrap();
    let lookup_elapsed = lookup_start.elapsed();

    assert_eq!(rust_hits.len(), 1);
    assert_eq!(ts_hits.len(), 1);
    assert_eq!(py_hits.len(), 1);
    assert!(
        legacy_hits.is_empty(),
        "tombstoned rust_legacy_000 must be suppressed by delta overlay"
    );

    let rust_node = wt_overlay
        .get_node_by_qn(&rust_hits[0].qualified_name)
        .unwrap()
        .expect("delta rust node must resolve");
    assert!(rust_node.in_delta, "modified node must report in_delta=true");

    let outbound = wt_overlay
        .get_neighbors("src.rust.mod_000.rust_entry_000", None, true)
        .unwrap();
    assert!(
        outbound
            .iter()
            .any(|e| e.target_qn == rust_hits[0].qualified_name),
        "expected CALLS edge from rust_entry_000 to canary_delta_rust_omega"
    );

    println!(
        "[bench:canary] delta_bytes={} budget_bytes={} materialize_ms={:.2} delta_lookup_ms={:.2}",
        delta_size_bytes,
        DELTA_BUDGET_BYTES,
        delta_elapsed.as_secs_f64() * 1000.0,
        lookup_elapsed.as_secs_f64() * 1000.0,
    );
}

#[test]
fn benchmark_16_agent_concurrent_lock_free_reads() {
    let corpus = build_medium_polyglot_corpus();
    let (delta_paths, _) = materialize_three_file_delta(&corpus, "wt-stress16");

    let threads = 16usize;
    let iters_per_thread = 25usize;
    let barrier = Arc::new(Barrier::new(threads));

    let mut cold_open_us_all: Vec<u128> = Vec::with_capacity(threads);
    let mut query_iter_us_all: Vec<u128> = Vec::with_capacity(threads * iters_per_thread);
    let mut errors: Vec<String> = Vec::new();

    let total_start = Instant::now();
    std::thread::scope(|scope| {
        let mut handles = Vec::with_capacity(threads);
        for tid in 0..threads {
            let barrier = Arc::clone(&barrier);
            let paths = &delta_paths;
            handles.push(scope.spawn(move || {
                barrier.wait();

                // 1. Cold open + initial query against base.db + delta.db simultaneously
                let cold_start = Instant::now();
                let reader = match OverlayReader::open(paths) {
                    Ok(r) => r,
                    Err(e) => return Err(format!("thread {tid} open error: {e}")),
                };
                let cold_hits = match reader.search_nodes("canary_delta_rust_omega", 10) {
                    Ok(h) => h,
                    Err(e) => return Err(format!("thread {tid} cold search error: {e}")),
                };
                if cold_hits.is_empty() {
                    return Err(format!("thread {tid} cold search returned empty"));
                }
                let cold_neighbors =
                    match reader.get_neighbors("src.rust.mod_000.rust_entry_000", None, true) {
                        Ok(n) => n,
                        Err(e) => return Err(format!("thread {tid} cold neighbors error: {e}")),
                    };
                if cold_neighbors.is_empty() {
                    return Err(format!("thread {tid} cold neighbors returned empty"));
                }
                let cold_us = cold_start.elapsed().as_micros();

                // 2. Repeated search_nodes + outbound get_neighbors loop on open handle
                let mut iter_us = Vec::with_capacity(iters_per_thread);
                for step in 0..iters_per_thread {
                    let mod_idx = (tid * 5 + step) % 84;
                    let sym = if mod_idx == 0 {
                        "canary_delta_rust_omega".to_string()
                    } else {
                        format!("rust_entry_{mod_idx:03}")
                    };
                    let target_qn = if mod_idx == 0 {
                        "src.rust.mod_000.rust_entry_000".to_string()
                    } else {
                        format!("src.rust.mod_{mod_idx:03}.rust_entry_{mod_idx:03}")
                    };

                    let q_start = Instant::now();
                    let hits = match reader.search_nodes(&sym, 10) {
                        Ok(h) => h,
                        Err(e) => return Err(format!("thread {tid} step {step} search error: {e}")),
                    };
                    if hits.is_empty() {
                        return Err(format!("thread {tid} step {step} empty search for {sym}"));
                    }
                    let neighbors = match reader.get_neighbors(&target_qn, None, true) {
                        Ok(n) => n,
                        Err(e) => {
                            return Err(format!("thread {tid} step {step} neighbors error: {e}"))
                        }
                    };
                    if neighbors.is_empty() {
                        return Err(format!(
                            "thread {tid} step {step} empty neighbors for {target_qn}"
                        ));
                    }
                    iter_us.push(q_start.elapsed().as_micros());
                }

                Ok((cold_us, iter_us))
            }));
        }

        for h in handles {
            match h.join().expect("reader thread panicked") {
                Ok((cold_us, iter_us)) => {
                    cold_open_us_all.push(cold_us);
                    query_iter_us_all.extend(iter_us);
                }
                Err(err) => errors.push(err),
            }
        }
    });
    let total_elapsed = total_start.elapsed();

    assert!(
        errors.is_empty(),
        "expected 0 errors (0 SQLITE_BUSY) across 16 concurrent readers, got: {errors:?}"
    );
    assert_eq!(cold_open_us_all.len(), threads);
    assert_eq!(query_iter_us_all.len(), threads * iters_per_thread);

    let query_p50_ms = percentile_ms(&query_iter_us_all, 50);
    let query_p95_ms = percentile_ms(&query_iter_us_all, 95);
    let query_max_ms = percentile_ms(&query_iter_us_all, 100);
    let cold_p95_ms = percentile_ms(&cold_open_us_all, 95);
    let cold_max_ms = percentile_ms(&cold_open_us_all, 100);

    println!(
        "[bench:16-agent] threads={threads} total_reads={} total_ms={:.2} query_p50_ms={query_p50_ms:.3} query_p95_ms={query_p95_ms:.3} query_max_ms={query_max_ms:.3} cold_open_p95_ms={cold_p95_ms:.3} cold_open_max_ms={cold_max_ms:.3}",
        query_iter_us_all.len(),
        total_elapsed.as_secs_f64() * 1000.0,
    );

    assert!(
        query_p95_ms < 15.0,
        "16-agent concurrent query p95 ({query_p95_ms:.3} ms) exceeded 15.0 ms SLO"
    );
    assert!(
        cold_p95_ms < 150.0,
        "16-agent cold-open+query p95 ({cold_p95_ms:.3} ms) exceeded 150.0 ms debug ceiling"
    );
}

fn collect_uses_refs(val: &YamlValue, out: &mut Vec<String>) {
    match val {
        YamlValue::Mapping(map) => {
            for (k, v) in map {
                if k.as_str() == Some("uses") {
                    if let Some(s) = v.as_str() {
                        out.push(s.to_string());
                    }
                }
                collect_uses_refs(v, out);
            }
        }
        YamlValue::Sequence(seq) => {
            for item in seq {
                collect_uses_refs(item, out);
            }
        }
        _ => {}
    }
}

fn is_valid_sha_pinned_uses(spec: &str) -> bool {
    let Some((action, rev)) = spec.split_once('@') else {
        return false;
    };
    !action.is_empty()
        && rev.len() == 40
        && rev
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

#[test]
fn verify_release_workflow_and_standalone_purity() {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let repo_root = manifest_dir.parent().unwrap().parent().unwrap();
    let release_yml_path = repo_root.join(".github/workflows/release.yml");
    let release_raw =
        fs::read_to_string(&release_yml_path).expect(".github/workflows/release.yml must exist");

    let doc: YamlValue =
        serde_yaml::from_str(&release_raw).expect("release.yml must be valid YAML");

    let on_block = doc
        .get("on")
        .or_else(|| doc.get(YamlValue::Bool(true)))
        .expect("release.yml must define `on:` trigger");
    let tags = on_block
        .get("push")
        .and_then(|p| p.get("tags"))
        .and_then(|t| t.as_sequence())
        .expect("release.yml must trigger on push.tags");
    assert!(
        tags.iter().any(|t| t.as_str() == Some("v*")),
        "release.yml push.tags must include 'v*'"
    );
    assert!(
        on_block.get("workflow_dispatch").is_some(),
        "release.yml must support workflow_dispatch"
    );

    let mut uses_refs = Vec::new();
    collect_uses_refs(&doc, &mut uses_refs);
    assert!(
        !uses_refs.is_empty(),
        "release.yml must reference pinned GitHub Actions"
    );
    for spec in &uses_refs {
        assert!(
            is_valid_sha_pinned_uses(spec),
            "GitHub Action '{spec}' must be pinned to a full 40-char lowercase hex commit SHA"
        );
    }

    for required_target in [
        "x86_64-unknown-linux-gnu",
        "aarch64-apple-darwin",
        "x86_64-apple-darwin",
    ] {
        assert!(
            release_raw.contains(required_target),
            "release.yml missing required target '{required_target}'"
        );
    }

    assert!(
        release_raw.contains("cargo test --workspace"),
        "release.yml must run cargo test --workspace"
    );
    assert!(
        release_raw.contains("cargo clippy") && release_raw.contains("-D warnings"),
        "release.yml must run cargo clippy with -D warnings"
    );
    assert!(
        release_raw.contains("--offline") && release_raw.contains("--locked"),
        "release.yml must enforce --offline and --locked builds"
    );
    assert!(
        release_raw.contains(&BINARY_SIZE_CEILING_BYTES.to_string()),
        "release.yml must enforce 30 MiB ({BINARY_SIZE_CEILING_BYTES} bytes) binary ceiling"
    );
    assert!(
        release_raw.contains("SHA256SUMS"),
        "release.yml must generate SHA256SUMS"
    );

    // Standalone purity check across release workflow and root manifests
    let forbidden = [
        "Iwish-2.0",
        "Cowok-ai",
        "FalkorDB",
        "iwish-vault",
        "VaultCoordinator",
        "Console Tab",
        "/Users/",
    ];
    for rel in [
        ".github/workflows/release.yml",
        "server.json",
        ".claude-plugin/plugin.json",
    ] {
        let p = repo_root.join(rel);
        let content = fs::read_to_string(&p)
            .unwrap_or_else(|e| panic!("failed to read {}: {e}", p.display()));
        for term in forbidden {
            assert!(
                !content.contains(term),
                "standalone purity violation: '{term}' found in {rel}"
            );
        }
    }
}
