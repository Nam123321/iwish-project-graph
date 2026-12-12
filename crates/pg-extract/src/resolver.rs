use crate::annotations::{compile_annotation_rules, extract_annotations};
use crate::model::{
    file_basename, is_test_file_path, module_qn_from_rel_path, CoverageFault, ExtractContext,
    ExtractedNode, FileExtraction, ImportSpec, RefKind,
};
use crate::registry::ExtractorRegistry;
use crate::{ExtractError, IndexReport, SurfaceRepairPlan};
use pg_core::{
    sha256_hex, to_posix_rel, walk_workspace, ProjectGraphConfig, WalkedFile, WorkspaceJail,
};
use pg_store::{
    classify_edge_props, diff_surface, encode_surface, AnnotationInput, CoverageInput, EdgeInput,
    FileHashInput, GraphReader, GraphWriter, LspSurfacePayload, NodeInput,
};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::time::UNIX_EPOCH;

struct ExtractedFileRecord {
    rel_path: String,
    module_qn: String,
    extraction: FileExtraction,
}

/// Walks and indexes the entire workspace in two deterministic passes into `writer`.
pub fn index_workspace(
    root: &Path,
    config: &ProjectGraphConfig,
    writer: &mut GraphWriter,
) -> Result<IndexReport, ExtractError> {
    let walk = walk_workspace(root, config)?;
    let skipped_cov: Vec<CoverageInput> = walk
        .skipped
        .iter()
        .map(|s| CoverageInput {
            rel_path: s.rel_path.clone(),
            kind: s.kind.as_str().to_string(),
            detail: s.detail.clone(),
        })
        .collect();
    if !skipped_cov.is_empty() {
        writer.upsert_coverage(&skipped_cov)?;
    }
    let mut report = run_two_pass(root, &walk.files, config, writer, None)?;
    report.skipped_files = skipped_cov.len();
    Ok(report)
}

/// Incrementally indexes an explicit list of repo-relative paths inside `root` in two passes.
pub fn index_files(
    root: &Path,
    rel_paths: &[String],
    config: &ProjectGraphConfig,
    writer: &mut GraphWriter,
) -> Result<IndexReport, ExtractError> {
    index_files_with_reader(root, rel_paths, config, writer, None)
}

/// Incrementally indexes explicit repo-relative paths, optionally leveraging an existing
/// `GraphReader` for cross-file resolution targets outside the modified slice.
pub fn index_files_with_reader(
    root: &Path,
    rel_paths: &[String],
    config: &ProjectGraphConfig,
    writer: &mut GraphWriter,
    reader: Option<&GraphReader>,
) -> Result<IndexReport, ExtractError> {
    let jail = WorkspaceJail::new(root)?;
    let canon_root = jail.root().to_path_buf();
    let mut files = Vec::with_capacity(rel_paths.len());
    let mut extra_cov = Vec::new();

    for raw_rel in rel_paths {
        let candidate = canon_root.join(raw_rel);
        if let Ok(sym_meta) = fs::symlink_metadata(&candidate) {
            if sym_meta.file_type().is_symlink() {
                extra_cov.push(CoverageInput {
                    rel_path: raw_rel.replace('\\', "/"),
                    kind: "skipped_symlink".to_string(),
                    detail: "symlink skipped during incremental indexing".to_string(),
                });
                continue;
            }
        }
        let resolved = jail.resolve(Path::new(raw_rel))?;
        let rel_path = to_posix_rel(&canon_root, &resolved)?;
        let meta = match fs::metadata(&resolved) {
            Ok(m) => m,
            Err(e) => {
                extra_cov.push(CoverageInput {
                    rel_path,
                    kind: "skipped_read".to_string(),
                    detail: e.to_string(),
                });
                continue;
            }
        };
        if !meta.is_file() {
            continue;
        }
        let ext = resolved
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_ascii_lowercase())
            .unwrap_or_default();
        files.push(WalkedFile {
            rel_path,
            abs_path: resolved,
            size_bytes: meta.len(),
            ext,
        });
    }
    files.sort_by(|a, b| a.rel_path.cmp(&b.rel_path));
    if !extra_cov.is_empty() {
        writer.upsert_coverage(&extra_cov)?;
    }
    let mut report = run_two_pass(&canon_root, &files, config, writer, reader)?;
    report.skipped_files += extra_cov.len();
    Ok(report)
}

/// Re-extracts candidate `rel_paths` in memory, hashes their `lsp_surface` `v:2` payloads,
/// and compares against `GraphReader::get_lsp_surface_sha` using `pg_store::diff_surface`.
pub fn plan_surface_repair(
    root: &Path,
    rel_paths: &[String],
    config: &ProjectGraphConfig,
    reader: &GraphReader,
) -> Result<Vec<SurfaceRepairPlan>, ExtractError> {
    let jail = WorkspaceJail::new(root)?;
    let canon_root = jail.root().to_path_buf();
    let registry = ExtractorRegistry::new();

    let mut normalized: Vec<(String, PathBuf, String)> = Vec::with_capacity(rel_paths.len());
    for raw_rel in rel_paths {
        let raw_p = Path::new(raw_rel);
        let safe_rel = !raw_p.is_absolute()
            && !raw_p
                .components()
                .any(|c| matches!(c, Component::ParentDir | Component::RootDir | Component::Prefix(_)));
        if safe_rel {
            if let Ok(sym_meta) = fs::symlink_metadata(canon_root.join(raw_rel)) {
                if sym_meta.file_type().is_symlink() {
                    continue;
                }
            }
        }
        let resolved = jail.resolve(raw_p)?;
        let rel_path = to_posix_rel(&canon_root, &resolved)?;
        let ext = resolved
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_ascii_lowercase())
            .unwrap_or_default();
        normalized.push((rel_path, resolved, ext));
    }
    let module_qns = assign_unique_module_qns(
        &normalized
            .iter()
            .map(|(r, _, e)| (r.as_str(), e.as_str()))
            .collect::<Vec<_>>(),
    );

    let mut plans = Vec::with_capacity(normalized.len());
    for (idx, (rel_path, abs_path, ext)) in normalized.iter().enumerate() {
        let source = match fs::read_to_string(abs_path) {
            Ok(s) => s,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
            Err(e) => return Err(e.into()),
        };
        let module_qn = &module_qns[idx];
        let extraction = extract_single_file(&registry, rel_path, ext, module_qn, config, &source);
        let (lsp, reg) = extraction.to_surface_defs();
        let payload =
            LspSurfacePayload::canonical(extraction.lang, lsp, reg, extraction.py_namespace_exports);
        let encoded = encode_surface(&payload)?;
        let previous_sha = reader.get_lsp_surface_sha(rel_path)?;
        let diff = diff_surface(previous_sha.as_deref(), &encoded);
        plans.push(SurfaceRepairPlan {
            rel_path: rel_path.clone(),
            diff,
            encoded_surface: encoded,
            previous_sha,
        });
    }
    Ok(plans)
}

fn assign_unique_module_qns(items: &[(&str, &str)]) -> Vec<String> {
    let mut counts: HashMap<String, usize> = HashMap::new();
    let base_qns: Vec<String> = items
        .iter()
        .map(|(rel, _)| {
            let qn = module_qn_from_rel_path(rel);
            *counts.entry(qn.clone()).or_insert(0) += 1;
            qn
        })
        .collect();

    base_qns
        .into_iter()
        .enumerate()
        .map(|(i, qn)| {
            if counts.get(&qn).copied().unwrap_or(0) > 1 && !items[i].1.is_empty() {
                format!("{qn}.{}", items[i].1)
            } else {
                qn
            }
        })
        .collect()
}

fn extract_single_file(
    registry: &ExtractorRegistry,
    rel_path: &str,
    ext: &str,
    module_qn: &str,
    config: &ProjectGraphConfig,
    source: &str,
) -> FileExtraction {
    let ctx = ExtractContext {
        rel_path,
        ext,
        module_qn,
        include_local_variables: config.include_local_variables,
    };
    if let Some(extractor) = registry.extractor_for_ext(ext) {
        extractor.extract(&ctx, source)
    } else {
        let total_lines = source.lines().count().max(1) as i64;
        FileExtraction {
            lang: if ext.is_empty() {
                "text".to_string()
            } else {
                ext.to_string()
            },
            nodes: vec![ExtractedNode {
                label: "File".to_string(),
                name: file_basename(rel_path).to_string(),
                qualified_name: rel_path.to_string(),
                file_path: rel_path.to_string(),
                start_line: 1,
                end_line: total_lines,
                props_json: "{}".to_string(),
                doc_text: String::new(),
                is_exported: false,
                signature: String::new(),
                parent_qn: None,
                aliases: Vec::new(),
            }],
            ..Default::default()
        }
    }
}

fn run_two_pass(
    _root: &Path,
    files: &[WalkedFile],
    config: &ProjectGraphConfig,
    writer: &mut GraphWriter,
    reader: Option<&GraphReader>,
) -> Result<IndexReport, ExtractError> {
    let registry = ExtractorRegistry::new();
    let compiled_rules = compile_annotation_rules(&config.annotations)?;
    let config_ctx = format!("locals={}", config.include_local_variables);

    let pairs: Vec<(&str, &str)> = files
        .iter()
        .map(|f| (f.rel_path.as_str(), f.ext.as_str()))
        .collect();
    let module_qns = assign_unique_module_qns(&pairs);

    let mut records: Vec<ExtractedFileRecord> = Vec::with_capacity(files.len());
    let mut file_hashes: Vec<FileHashInput> = Vec::with_capacity(files.len());
    let mut coverage_rows: Vec<CoverageInput> = Vec::new();
    let mut all_nodes: Vec<NodeInput> = Vec::new();
    let mut all_annotations: Vec<AnnotationInput> = Vec::new();
    let mut contains_edges: Vec<EdgeInput> = Vec::new();
    let mut parse_partial_count = 0usize;
    let mut parse_unusable_count = 0usize;

    // ========================= PASS 1: Extract & Surface =========================
    for (idx, wf) in files.iter().enumerate() {
        let bytes = match fs::read(&wf.abs_path) {
            Ok(b) => b,
            Err(e) => {
                coverage_rows.push(CoverageInput {
                    rel_path: wf.rel_path.clone(),
                    kind: "skipped_read".to_string(),
                    detail: e.to_string(),
                });
                continue;
            }
        };
        let sha256 = sha256_hex(&bytes);
        let mtime_ns = fs::metadata(&wf.abs_path)
            .ok()
            .and_then(|m| m.modified().ok())
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_nanos() as i64)
            .unwrap_or(0);

        let module_qn = &module_qns[idx];
        let extraction = match std::str::from_utf8(&bytes) {
            Ok(source) => {
                let ext_res = extract_single_file(
                    &registry,
                    &wf.rel_path,
                    &wf.ext,
                    module_qn,
                    config,
                    source,
                );
                let anns =
                    extract_annotations(&wf.rel_path, source, &ext_res.nodes, &compiled_rules);
                all_annotations.extend(anns);
                ext_res
            }
            Err(_) => {
                let mut fe = FileExtraction {
                    lang: wf.ext.clone(),
                    nodes: vec![ExtractedNode {
                        label: "File".to_string(),
                        name: file_basename(&wf.rel_path).to_string(),
                        qualified_name: wf.rel_path.clone(),
                        file_path: wf.rel_path.clone(),
                        start_line: 1,
                        end_line: 1,
                        props_json: r#"{"binary":true}"#.to_string(),
                        doc_text: String::new(),
                        is_exported: false,
                        signature: String::new(),
                        parent_qn: None,
                        aliases: Vec::new(),
                    }],
                    ..Default::default()
                };
                fe.fault = Some(CoverageFault::ParseUnusable {
                    detail: "non-UTF8 binary content".to_string(),
                });
                fe
            }
        };

        if let Some(ref fault) = extraction.fault {
            match fault {
                CoverageFault::ParsePartial { .. } => parse_partial_count += 1,
                CoverageFault::ParseUnusable { .. } => parse_unusable_count += 1,
            }
            coverage_rows.push(CoverageInput {
                rel_path: wf.rel_path.clone(),
                kind: fault.kind().to_string(),
                detail: fault.detail().to_string(),
            });
        }

        // Always persist explicit lsp_surface v:2 row (including 0-def files!)
        let (lsp, reg) = extraction.to_surface_defs();
        let payload = LspSurfacePayload::canonical(
            extraction.lang.clone(),
            lsp,
            reg,
            extraction.py_namespace_exports.clone(),
        );
        let encoded = encode_surface(&payload)?;
        writer.upsert_lsp_surface(&wf.rel_path, &encoded, &config_ctx)?;

        file_hashes.push(FileHashInput {
            rel_path: wf.rel_path.clone(),
            sha256,
            mtime_ns,
            size_bytes: wf.size_bytes as i64,
            lang: extraction.lang.clone(),
        });

        for node in &extraction.nodes {
            all_nodes.push(NodeInput {
                label: node.label.clone(),
                name: node.name.clone(),
                qualified_name: node.qualified_name.clone(),
                file_path: node.file_path.clone(),
                start_line: node.start_line,
                end_line: node.end_line,
                props_json: node.props_json.clone(),
                doc_text: node.doc_text.clone(),
            });
            if let Some(ref parent) = node.parent_qn {
                if parent != &node.qualified_name {
                    contains_edges.push(EdgeInput {
                        source_qn: parent.clone(),
                        target_qn: node.qualified_name.clone(),
                        edge_type: "CONTAINS".to_string(),
                        url_path: None,
                        local_name: None,
                        props_json: r#"{"provenance":"ast_containment"}"#.to_string(),
                    });
                }
            }
        }

        records.push(ExtractedFileRecord {
            rel_path: wf.rel_path.clone(),
            module_qn: module_qn.clone(),
            extraction,
        });
    }

    // Deduplicate nodes by qualified_name (keep first occurrence if e.g. shared Table/EnvVar)
    let mut seen_node_qns: HashSet<String> = HashSet::new();
    let deduped_nodes: Vec<NodeInput> = all_nodes
        .into_iter()
        .filter(|n| seen_node_qns.insert(n.qualified_name.clone()))
        .collect();

    // Track QNs materialized into this DB writer so Pass-2 edges targeting unmodified
    // base.db symbols (resolved via `reader`) receive `file_path = ""` FK stub rows.
    let upserted_qns: HashSet<String> = deduped_nodes
        .iter()
        .map(|n| n.qualified_name.clone())
        .collect();

    if !file_hashes.is_empty() {
        writer.upsert_file_hashes(&file_hashes)?;
    }
    if !deduped_nodes.is_empty() {
        writer.upsert_nodes(&deduped_nodes)?;
    }
    if !coverage_rows.is_empty() {
        writer.upsert_coverage(&coverage_rows)?;
    }
    if !all_annotations.is_empty() {
        writer.upsert_annotations(&all_annotations)?;
    }

    // ========================= PASS 2: Cross-File Resolution =========================
    let sym_index = SymbolIndex::build(&records, reader)?;
    let mut resolved_edges: Vec<EdgeInput> = Vec::new();
    let mut valid_contains: Vec<EdgeInput> = Vec::new();
    for ce in contains_edges {
        if sym_index.known_qns.contains(&ce.source_qn)
            && sym_index.known_qns.contains(&ce.target_qn)
        {
            valid_contains.push(ce);
        }
    }
    resolved_edges.extend(valid_contains);

    // Track per-file imported local symbols: rel_path -> local_name -> (target_module_qn, imported_sym)
    let mut import_bindings: HashMap<String, HashMap<String, (String, Option<String>)>> =
        HashMap::new();
    // Track non-test production targets touched by test callers for TESTS edges
    let mut candidate_test_targets: Vec<(String, String)> = Vec::new();

    // 2A. Resolve IMPORTS (preserving #768 local_name_gen per imported symbol!)
    for rec in &records {
        let mut file_bindings = HashMap::new();
        for imp in &rec.extraction.imports {
            if let Some(target_mod_qn) = sym_index.resolve_module_spec(&rec.rel_path, imp) {
                file_bindings.insert(
                    imp.local_name.clone(),
                    (target_mod_qn.clone(), imp.imported_symbol.clone()),
                );
                resolved_edges.push(EdgeInput {
                    source_qn: imp.source_qn.clone(),
                    target_qn: target_mod_qn.clone(),
                    edge_type: "IMPORTS".to_string(),
                    url_path: None,
                    local_name: Some(imp.local_name.clone()),
                    props_json: serde_json::json!({
                        "provenance": "static_import",
                        "line": imp.line,
                        "module_spec": imp.module_specifier,
                    })
                    .to_string(),
                });
                if rec.extraction.test_symbols.contains(&rec.module_qn)
                    && !is_test_module_qn(&target_mod_qn, &sym_index)
                {
                    candidate_test_targets.push((rec.module_qn.clone(), target_mod_qn));
                }
            }
        }
        import_bindings.insert(rec.rel_path.clone(), file_bindings);
    }

    // 2B. Resolve CALLS, RouteHandler, HTTP_CALLS, READS_TABLE, WRITES, MENTIONS, SUPERSEDES
    for rec in &records {
        let bindings = import_bindings.get(&rec.rel_path);
        for uref in &rec.extraction.refs {
            if !sym_index.known_qns.contains(&uref.source_qn) {
                continue;
            }
            match &uref.kind {
                RefKind::RouteHandler {
                    route_qn,
                    handler_hint,
                } => {
                    if let Some(target_qn) =
                        sym_index.resolve_callable(rec, handler_hint, bindings, &uref.source_qn)
                    {
                        resolved_edges.push(EdgeInput {
                            source_qn: route_qn.clone(),
                            target_qn,
                            edge_type: "CALLS".to_string(),
                            url_path: None,
                            local_name: None,
                            props_json: serde_json::json!({
                                "provenance": uref.provenance,
                                "line": uref.line,
                            })
                            .to_string(),
                        });
                    }
                }
                RefKind::Calls { callee_expr } => {
                    if let Some((target_qn, prov)) = sym_index.resolve_call(
                        rec,
                        callee_expr,
                        bindings,
                        &uref.source_qn,
                        &uref.provenance,
                    ) {
                        if target_qn != uref.source_qn {
                            resolved_edges.push(EdgeInput {
                                source_qn: uref.source_qn.clone(),
                                target_qn: target_qn.clone(),
                                edge_type: "CALLS".to_string(),
                                url_path: None,
                                local_name: None,
                                props_json: serde_json::json!({
                                    "provenance": prov,
                                    "line": uref.line,
                                })
                                .to_string(),
                            });
                            let is_caller_test = rec.extraction.test_symbols.contains(&uref.source_qn)
                                || is_test_file_path(&rec.rel_path);
                            if is_caller_test && !is_test_target(&target_qn, &sym_index) {
                                candidate_test_targets
                                    .push((uref.source_qn.clone(), target_qn));
                            }
                        }
                    }
                }
                RefKind::HttpCalls { method, url_path } => {
                    if let Some(route_qn) = sym_index.resolve_route(method.as_deref(), url_path) {
                        resolved_edges.push(EdgeInput {
                            source_qn: uref.source_qn.clone(),
                            target_qn: route_qn,
                            edge_type: "HTTP_CALLS".to_string(),
                            url_path: Some(url_path.clone()),
                            local_name: None,
                            props_json: serde_json::json!({
                                "provenance": uref.provenance,
                                "line": uref.line,
                            })
                            .to_string(),
                        });
                    }
                }
                RefKind::ReadsTable { table_name } => {
                    if let Some(table_qn) = sym_index.resolve_table(table_name) {
                        resolved_edges.push(EdgeInput {
                            source_qn: uref.source_qn.clone(),
                            target_qn: table_qn,
                            edge_type: "READS_TABLE".to_string(),
                            url_path: None,
                            local_name: None,
                            props_json: serde_json::json!({
                                "provenance": uref.provenance,
                                "line": uref.line,
                            })
                            .to_string(),
                        });
                    }
                }
                RefKind::WritesTable { table_name } => {
                    if let Some(table_qn) = sym_index.resolve_table(table_name) {
                        resolved_edges.push(EdgeInput {
                            source_qn: uref.source_qn.clone(),
                            target_qn: table_qn,
                            edge_type: "WRITES".to_string(),
                            url_path: None,
                            local_name: None,
                            props_json: serde_json::json!({
                                "provenance": uref.provenance,
                                "line": uref.line,
                            })
                            .to_string(),
                        });
                    }
                }
                RefKind::Mentions { target_hint } => {
                    if let Some(target_qn) = sym_index.resolve_mention(&rec.rel_path, target_hint) {
                        if target_qn != uref.source_qn {
                            resolved_edges.push(EdgeInput {
                                source_qn: uref.source_qn.clone(),
                                target_qn,
                                edge_type: "MENTIONS".to_string(),
                                url_path: None,
                                local_name: None,
                                props_json: serde_json::json!({
                                    "provenance": uref.provenance,
                                    "line": uref.line,
                                })
                                .to_string(),
                            });
                        }
                    }
                }
                RefKind::Supersedes { target_adr_hint } => {
                    if let Some(target_qn) = sym_index.resolve_adr(target_adr_hint) {
                        if target_qn != uref.source_qn {
                            resolved_edges.push(EdgeInput {
                                source_qn: uref.source_qn.clone(),
                                target_qn,
                                edge_type: "SUPERSEDES".to_string(),
                                url_path: None,
                                local_name: None,
                                props_json: serde_json::json!({
                                    "provenance": uref.provenance,
                                    "line": uref.line,
                                })
                                .to_string(),
                            });
                        }
                    }
                }
            }
        }
    }

    // 2C. Emit TESTS edges from test functions/modules to production symbols
    for (test_qn, prod_qn) in candidate_test_targets {
        if sym_index.known_qns.contains(&test_qn) && sym_index.known_qns.contains(&prod_qn) {
            resolved_edges.push(EdgeInput {
                source_qn: test_qn,
                target_qn: prod_qn,
                edge_type: "TESTS".to_string(),
                url_path: None,
                local_name: None,
                props_json: r#"{"provenance":"test_call_graph"}"#.to_string(),
            });
        }
    }

    // Insert `file_path = ""` FK stub rows for any base-only endpoint resolved via `reader`
    // so delta-only `GraphWriter::upsert_edges` never fails with QueryReturnedNoRows.
    if !resolved_edges.is_empty() {
        let mut stub_seen: HashSet<String> = HashSet::new();
        let mut stub_nodes: Vec<NodeInput> = Vec::new();
        for edge in &resolved_edges {
            for endpoint in [&edge.source_qn, &edge.target_qn] {
                if !upserted_qns.contains(endpoint) && stub_seen.insert(endpoint.clone()) {
                    let label = sym_index
                        .qn_labels
                        .get(endpoint)
                        .cloned()
                        .unwrap_or_else(|| "Symbol".to_string());
                    let name = endpoint.rsplit('.').next().unwrap_or(endpoint).to_string();
                    stub_nodes.push(NodeInput {
                        label,
                        name,
                        qualified_name: endpoint.clone(),
                        file_path: String::new(),
                        start_line: 0,
                        end_line: 0,
                        props_json: r#"{"fk_stub":true}"#.to_string(),
                        doc_text: String::new(),
                    });
                }
            }
        }
        if !stub_nodes.is_empty() {
            writer.upsert_nodes(&stub_nodes)?;
        }
    }

    for edge in &mut resolved_edges {
        let (conf, score) = classify_edge_props(&edge.edge_type, &edge.props_json);
        let mut obj = serde_json::from_str::<serde_json::Value>(&edge.props_json)
            .ok()
            .and_then(|v| v.as_object().cloned())
            .unwrap_or_default();
        obj.insert(
            "confidence".to_string(),
            serde_json::Value::String(conf.as_str().to_string()),
        );
        if let Some(num) = serde_json::Number::from_f64((score * 100.0).round() / 100.0) {
            obj.insert("confidence_score".to_string(), serde_json::Value::Number(num));
        }
        edge.props_json = serde_json::Value::Object(obj).to_string();
    }

    let edges_count = if !resolved_edges.is_empty() {
        writer.upsert_edges(&resolved_edges)?
    } else {
        0
    };

    Ok(IndexReport {
        indexed_files: records.len(),
        nodes_upserted: deduped_nodes.len(),
        edges_upserted: edges_count,
        annotations_upserted: all_annotations.len(),
        parse_partial: parse_partial_count,
        parse_unusable: parse_unusable_count,
        skipped_files: 0,
    })
}

struct SymbolIndex {
    known_qns: HashSet<String>,
    qn_labels: HashMap<String, String>,
    qn_files: HashMap<String, String>,
    file_to_module: HashMap<String, String>,
    module_by_stem: HashMap<String, String>,
    by_name: HashMap<String, Vec<(String, String)>>,
    routes: Vec<(String, Option<String>, String)>,
    tables: HashMap<String, String>,
    adrs: HashMap<String, String>,
}

impl SymbolIndex {
    fn build(records: &[ExtractedFileRecord], reader: Option<&GraphReader>) -> Result<Self, ExtractError> {
        let mut idx = Self {
            known_qns: HashSet::new(),
            qn_labels: HashMap::new(),
            qn_files: HashMap::new(),
            file_to_module: HashMap::new(),
            module_by_stem: HashMap::new(),
            by_name: HashMap::new(),
            routes: Vec::new(),
            tables: HashMap::new(),
            adrs: HashMap::new(),
        };

        if let Some(r) = reader {
            let mut stmt = r
                .connection()
                .prepare("SELECT qualified_name, label, name, file_path FROM nodes")
                .map_err(pg_store::StoreError::from)?;
            let rows = stmt
                .query_map([], |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, String>(2)?,
                        row.get::<_, String>(3)?,
                    ))
                })
                .map_err(pg_store::StoreError::from)?;
            for row_res in rows {
                let row = row_res.map_err(pg_store::StoreError::from)?;
                idx.index_raw_node(&row.0, &row.1, &row.2, &row.3, &[]);
            }
        }

        for rec in records {
            idx.file_to_module
                .insert(rec.rel_path.clone(), rec.module_qn.clone());
            let no_ext = strip_ext(&rec.rel_path);
            idx.module_by_stem
                .insert(no_ext.to_string(), rec.module_qn.clone());
            idx.module_by_stem
                .insert(rec.module_qn.clone(), rec.module_qn.clone());
            if let Some(dir_mod) = no_ext.strip_suffix("/index").or_else(|| no_ext.strip_suffix("/__init__")) {
                idx.module_by_stem
                    .insert(dir_mod.to_string(), rec.module_qn.clone());
            }
            if let Some(dir_mod) = no_ext.strip_suffix("/mod") {
                idx.module_by_stem
                    .insert(dir_mod.to_string(), rec.module_qn.clone());
            }

            for n in &rec.extraction.nodes {
                idx.index_raw_node(
                    &n.qualified_name,
                    &n.label,
                    &n.name,
                    &n.file_path,
                    &n.aliases,
                );
            }
        }
        Ok(idx)
    }

    fn index_raw_node(
        &mut self,
        qn: &str,
        label: &str,
        name: &str,
        file_path: &str,
        aliases: &[String],
    ) {
        self.known_qns.insert(qn.to_string());
        self.qn_labels.insert(qn.to_string(), label.to_string());
        self.qn_files.insert(qn.to_string(), file_path.to_string());
        self.by_name
            .entry(name.to_string())
            .or_default()
            .push((qn.to_string(), label.to_string()));

        if label == "Module" {
            self.file_to_module
                .entry(file_path.to_string())
                .or_insert_with(|| qn.to_string());
            let no_ext = strip_ext(file_path);
            self.module_by_stem
                .entry(no_ext.to_string())
                .or_insert_with(|| qn.to_string());
        } else if label == "Route" {
            // QN format: route:METHOD:/path
            let mut parts = qn.splitn(3, ':');
            let _prefix = parts.next();
            let method = parts.next().map(str::to_string);
            let url_path = parts.next().unwrap_or(name).to_string();
            self.routes.push((qn.to_string(), method, url_path));
        } else if label == "Table" {
            self.tables
                .insert(name.to_ascii_lowercase(), qn.to_string());
            if let Some(short) = qn.strip_prefix("table:") {
                self.tables
                    .insert(short.to_ascii_lowercase(), qn.to_string());
            }
            for alias in aliases {
                self.tables
                    .insert(alias.to_ascii_lowercase(), qn.to_string());
            }
        } else if label == "ADR" {
            self.adrs.insert(qn.to_ascii_lowercase(), qn.to_string());
            self.adrs
                .insert(name.to_ascii_lowercase(), qn.to_string());
            for alias in aliases {
                self.adrs
                    .insert(alias.to_ascii_lowercase(), qn.to_string());
            }
        }
    }

    fn resolve_module_spec(&self, source_rel_path: &str, imp: &ImportSpec) -> Option<String> {
        let spec = imp.module_specifier.trim();
        if spec.is_empty() {
            return None;
        }

        // 1. Relative JS/TS/Shell import (`./foo`, `../bar`)
        if spec.starts_with("./") || spec.starts_with("../") {
            let base_dir = Path::new(source_rel_path)
                .parent()
                .unwrap_or_else(|| Path::new(""));
            if let Some(joined) = normalize_rel_posix(&base_dir.join(spec)) {
                if let Some(m) = self.file_to_module.get(&joined) {
                    return Some(m.clone());
                }
                let stem = strip_ext(&joined);
                if let Some(m) = self.module_by_stem.get(stem) {
                    return Some(m.clone());
                }
            }
        }

        // 2. Python relative import (`from .utils import x`, `from ..services.orders import y`)
        if spec.starts_with('.') {
            let dots = spec.chars().take_while(|&c| c == '.').count();
            let rest = &spec[dots..];
            let mut dir = Path::new(source_rel_path)
                .parent()
                .unwrap_or_else(|| Path::new(""))
                .to_path_buf();
            for _ in 1..dots {
                if let Some(p) = dir.parent() {
                    dir = p.to_path_buf();
                }
            }
            let candidate = if rest.is_empty() {
                dir
            } else {
                dir.join(rest.replace('.', "/"))
            };
            if let Some(norm) = normalize_rel_posix(&candidate) {
                if let Some(m) = self.module_by_stem.get(&norm) {
                    return Some(m.clone());
                }
            }
        }

        // 3. Rust `crate::...` / `super::...` / `self::...`
        if spec.contains("::") {
            let cleaned = spec
                .trim_start_matches("crate::")
                .trim_start_matches("self::")
                .trim_start_matches("super::")
                .trim_start_matches("mod::")
                .replace("::", "/");
            if let Some(m) = self.module_by_stem.get(&cleaned) {
                return Some(m.clone());
            }
            let with_src = format!("src/{cleaned}");
            if let Some(m) = self.module_by_stem.get(&with_src) {
                return Some(m.clone());
            }
            // Suffix match across indexed modules
            let dot_pat = cleaned.replace('/', ".");
            if let Some(m) = self.find_unique_module_suffix(&dot_pat) {
                return Some(m);
            }
        }

        // 4. Dotted Python/Java/TS module (`app.services.orders`, `services.orders`)
        let slash_form = spec.replace('.', "/");
        if let Some(m) = self.module_by_stem.get(&slash_form) {
            return Some(m.clone());
        }
        if let Some(m) = self.module_by_stem.get(spec) {
            return Some(m.clone());
        }
        if let Some(m) = self.find_unique_module_suffix(spec) {
            return Some(m);
        }

        None
    }

    fn find_unique_module_suffix(&self, dot_suffix: &str) -> Option<String> {
        let dot_needle = format!(".{dot_suffix}");
        let mut hits: Vec<&String> = self
            .file_to_module
            .values()
            .filter(|m| m.as_str() == dot_suffix || m.ends_with(&dot_needle))
            .collect();
        hits.sort();
        hits.dedup();
        if hits.len() == 1 {
            Some(hits[0].clone())
        } else {
            None
        }
    }

    fn resolve_callable(
        &self,
        rec: &ExtractedFileRecord,
        hint: &str,
        bindings: Option<&HashMap<String, (String, Option<String>)>>,
        source_qn: &str,
    ) -> Option<String> {
        self.resolve_call(rec, hint, bindings, source_qn, "hint")
            .map(|(qn, _)| qn)
    }

    fn resolve_call(
        &self,
        rec: &ExtractedFileRecord,
        callee_expr: &str,
        bindings: Option<&HashMap<String, (String, Option<String>)>>,
        source_qn: &str,
        default_prov: &str,
    ) -> Option<(String, &'static str)> {
        if is_builtin_noise(callee_expr) {
            return None;
        }
        let normalized = callee_expr.replace("::", ".");

        // 1. Exact QN match
        if self.known_qns.contains(&normalized) {
            return Some((normalized, "static_ast_exact"));
        }

        // 2. `this.foo` / `self.foo` -> enclosing class method
        if let Some(member) = normalized
            .strip_prefix("this.")
            .or_else(|| normalized.strip_prefix("self."))
        {
            if let Some((class_qn, _)) = source_qn.rsplit_once('.') {
                let candidate = format!("{class_qn}.{member}");
                if self.known_qns.contains(&candidate) {
                    return Some((candidate, "static_ast_self"));
                }
            }
        }

        // 3. Imported symbol binding (`import { foo } from './bar'` -> `foo()`)
        if let Some(map) = bindings {
            let head = normalized.split('.').next().unwrap_or(&normalized);
            if let Some((target_mod, sym_opt)) = map.get(head) {
                if normalized == head {
                    if let Some(sym) = sym_opt {
                        let candidate = format!("{target_mod}.{sym}");
                        if self.known_qns.contains(&candidate) {
                            return Some((candidate, "static_ast_import"));
                        }
                    }
                } else if let Some(rest) = normalized.strip_prefix(&format!("{head}.")) {
                    let candidate = format!("{target_mod}.{rest}");
                    if self.known_qns.contains(&candidate) {
                        return Some((candidate, "static_ast_import"));
                    }
                }
            }
        }

        // 4. Same-file symbol
        let same_file = format!("{}.{normalized}", rec.module_qn);
        if self.known_qns.contains(&same_file) {
            return Some((same_file, "static_ast_local"));
        }

        // 5. Unique suffix match for qualified calls (`mod.func`)
        if normalized.contains('.') {
            let suffix = format!(".{normalized}");
            let matches: Vec<&String> = self
                .known_qns
                .iter()
                .filter(|q| q.ends_with(&suffix))
                .collect();
            if matches.len() == 1 {
                return Some((matches[0].clone(), "static_ast_qualified"));
            }
        }

        // 6. Unique workspace-wide Function/Method/Class name match
        let leaf = normalized.rsplit('.').next().unwrap_or(&normalized);
        if let Some(candidates) = self.by_name.get(leaf) {
            let callables: Vec<&String> = candidates
                .iter()
                .filter(|(_, lbl)| matches!(lbl.as_str(), "Function" | "Method" | "Class"))
                .map(|(q, _)| q)
                .collect();
            if callables.len() == 1 {
                let _ = default_prov;
                return Some((callables[0].clone(), "static_ast_unique"));
            }
        }

        None
    }

    fn resolve_route(&self, method: Option<&str>, url_path: &str) -> Option<String> {
        let mut best: Option<&String> = None;
        for (route_qn, route_method, route_path) in &self.routes {
            if !url_paths_match(route_path, url_path) {
                continue;
            }
            let method_matches = match (method, route_method.as_deref()) {
                (Some(m), Some(rm)) => rm == "ANY" || m.eq_ignore_ascii_case(rm),
                _ => true,
            };
            if method_matches {
                return Some(route_qn.clone());
            }
            if best.is_none() {
                best = Some(route_qn);
            }
        }
        best.cloned()
    }

    fn resolve_table(&self, table_name: &str) -> Option<String> {
        let low = table_name.to_ascii_lowercase();
        if let Some(qn) = self.tables.get(&low) {
            return Some(qn.clone());
        }
        let plural = format!("{low}s");
        if let Some(qn) = self.tables.get(&plural) {
            return Some(qn.clone());
        }
        if let Some(singular) = low.strip_suffix('s') {
            if let Some(qn) = self.tables.get(singular) {
                return Some(qn.clone());
            }
        }
        None
    }

    fn resolve_mention(&self, source_rel_path: &str, hint: &str) -> Option<String> {
        let clean = hint.trim();
        if clean.is_empty() {
            return None;
        }
        if self.known_qns.contains(clean) {
            return Some(clean.to_string());
        }

        // Link to file or file#anchor
        let (path_part, anchor_part) = match clean.split_once('#') {
            Some((p, a)) => (p, Some(a)),
            None => (clean, None),
        };
        if !path_part.is_empty() {
            let base_dir = Path::new(source_rel_path)
                .parent()
                .unwrap_or_else(|| Path::new(""));
            let mut candidates: Vec<&str> = Vec::with_capacity(2);
            let rel_candidate = normalize_rel_posix(&base_dir.join(path_part));
            if let Some(ref rc) = rel_candidate {
                candidates.push(rc.as_str());
            }
            candidates.push(path_part);
            for candidate_file in candidates {
                if let Some(a) = anchor_part {
                    let sec_qn = format!("{candidate_file}#{a}");
                    if self.known_qns.contains(&sec_qn) {
                        return Some(sec_qn);
                    }
                }
                if self.known_qns.contains(candidate_file) {
                    return Some(candidate_file.to_string());
                }
            }
        }

        // Symbol name or suffix lookup
        if let Some(candidates) = self.by_name.get(clean) {
            let preferred: Vec<&String> = candidates
                .iter()
                .filter(|(_, lbl)| !matches!(lbl.as_str(), "Variable"))
                .map(|(q, _)| q)
                .collect();
            if preferred.len() == 1 {
                return Some(preferred[0].clone());
            }
            if candidates.len() == 1 {
                return Some(candidates[0].0.clone());
            }
        }

        None
    }

    fn resolve_adr(&self, hint: &str) -> Option<String> {
        let low = hint.trim().to_ascii_lowercase();
        if let Some(qn) = self.adrs.get(&low) {
            return Some(qn.clone());
        }
        let stem = strip_ext(&low);
        if let Some(qn) = self.adrs.get(stem) {
            return Some(qn.clone());
        }
        let base = file_basename(&low);
        if let Some(qn) = self.adrs.get(base) {
            return Some(qn.clone());
        }
        None
    }
}

fn strip_ext(p: &str) -> &str {
    match p.rsplit_once('.') {
        Some((stem, ext)) if !stem.is_empty() && !ext.contains('/') => stem,
        _ => p,
    }
}

fn normalize_rel_posix(path: &Path) -> Option<String> {
    let mut stack: Vec<String> = Vec::new();
    for comp in path.components() {
        match comp {
            Component::Normal(s) => stack.push(s.to_string_lossy().to_string()),
            Component::ParentDir => {
                stack.pop()?;
            }
            Component::CurDir | Component::RootDir | Component::Prefix(_) => {}
        }
    }
    Some(stack.join("/"))
}

fn url_paths_match(route_path: &str, call_path: &str) -> bool {
    if route_path == call_path {
        return true;
    }
    let r_segs: Vec<&str> = route_path.trim_matches('/').split('/').collect();
    let c_segs: Vec<&str> = call_path.trim_matches('/').split('/').collect();
    if r_segs.len() != c_segs.len() {
        return false;
    }
    r_segs.iter().zip(c_segs.iter()).all(|(r, c)| {
        r == c || is_param_seg(r) || is_param_seg(c)
    })
}

fn is_param_seg(seg: &str) -> bool {
    seg.starts_with(':')
        || (seg.starts_with('{') && seg.ends_with('}'))
        || (seg.starts_with('<') && seg.ends_with('>'))
}

fn is_test_module_qn(qn: &str, sym_index: &SymbolIndex) -> bool {
    sym_index
        .qn_files
        .get(qn)
        .is_some_and(|fp| is_test_file_path(fp))
}

fn is_test_target(qn: &str, sym_index: &SymbolIndex) -> bool {
    is_test_module_qn(qn, sym_index)
        || qn
            .rsplit('.')
            .next()
            .is_some_and(|s| s.starts_with("test_") || s.starts_with("Test"))
}

fn is_builtin_noise(callee: &str) -> bool {
    matches!(
        callee,
        "console.log"
            | "console.error"
            | "console.warn"
            | "JSON.stringify"
            | "JSON.parse"
            | "Object.keys"
            | "Object.values"
            | "Object.entries"
            | "Promise.all"
            | "Array.isArray"
            | "Math.max"
            | "Math.min"
            | "require"
            | "Ok"
            | "Err"
            | "Some"
            | "None"
            | "println"
            | "format"
            | "vec"
            | "to_string"
            | "clone"
            | "unwrap"
            | "expect"
            | "into"
            | "from"
            | "len"
            | "is_empty"
            | "push"
            | "iter"
            | "collect"
            | "map"
            | "filter"
    )
}
