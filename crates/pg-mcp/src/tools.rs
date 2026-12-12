use crate::ingest::run_ingest;
use crate::safety::wrap_vault_search_payload;
use crate::McpError;
use pg_core::{
    resolve_repo_identity, resolve_storage_paths, to_posix_rel, ProjectGraphConfig, RepoIdentity,
    StoragePaths, WorkspaceJail,
};
use pg_extract::{index_files_with_reader, index_workspace};
use pg_store::GraphReader;
use pg_vault::{
    link_vault_to_graph, search_vault, publish_session_capsule, SessionCapsule, VaultSearchFilters,
};
use pg_worktree::{
    compare_overlays, detect_git_delta, materialize_delta_overlay_with, read_manifest,
    resolve_base_commit, write_manifest, GitDelta, OverlayEdge, OverlayNode, OverlayReader,
    WorktreeManifest, WorktreeOverlayEntry,
};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::env;
use std::fs::{self, OpenOptions};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static BASE_TMP_SEQ: AtomicU64 = AtomicU64::new(0);

#[derive(Debug)]
pub struct ToolExecutionOutcome {
    pub payload: Value,
    pub is_error: bool,
}

impl ToolExecutionOutcome {
    fn ok(payload: Value) -> Self {
        Self {
            payload,
            is_error: false,
        }
    }

    fn err(message: impl Into<String>) -> Self {
        Self {
            payload: json!({ "error": message.into() }),
            is_error: true,
        }
    }
}

struct RepoContext {
    identity: RepoIdentity,
    paths: StoragePaths,
    base_sha: String,
}

fn base_sha_key12(sha: &str) -> &str {
    if sha.len() >= 12 {
        &sha[..12]
    } else {
        sha
    }
}

fn resolve_context(project_root: &Path) -> Result<RepoContext, McpError> {
    let identity = resolve_repo_identity(project_root)?;
    let git_base = resolve_base_commit(&identity.worktree_root).unwrap_or_else(|_| {
        if identity.head_sha.is_empty() {
            "head".to_string()
        } else {
            identity.head_sha.clone()
        }
    });
    let probe_paths = resolve_storage_paths(&identity, base_sha_key12(&git_base), None, None);
    let base_sha = if let Some(manifest) = read_manifest(&probe_paths.cache_root)? {
        let candidate = resolve_storage_paths(&identity, base_sha_key12(&manifest.base_sha), None, None);
        if candidate.base_db_path.is_file() {
            manifest.base_sha
        } else {
            git_base
        }
    } else {
        git_base
    };
    let mut paths = resolve_storage_paths(&identity, base_sha_key12(&base_sha), None, None);

    if let Some(base_override) = env::var_os("PG_BASE_DB").filter(|v| !v.is_empty()) {
        paths.base_db_path = PathBuf::from(base_override);
    }
    if let Some(delta_override) = env::var_os("PG_DELTA_DB").filter(|v| !v.is_empty()) {
        paths.delta_db_path = PathBuf::from(delta_override);
    }

    Ok(RepoContext {
        identity,
        paths,
        base_sha,
    })
}

fn glob_match(pattern: &str, text: &str) -> bool {
    fn rec(p: &[u8], t: &[u8]) -> bool {
        if p.is_empty() {
            return t.is_empty();
        }
        match p[0] {
            b'*' => {
                for i in 0..=t.len() {
                    if rec(&p[1..], &t[i..]) {
                        return true;
                    }
                }
                false
            }
            b'?' => !t.is_empty() && rec(&p[1..], &t[1..]),
            ch => !t.is_empty() && t[0] == ch && rec(&p[1..], &t[1..]),
        }
    }
    rec(pattern.as_bytes(), text.as_bytes())
}

type ObservedEdgeKey = (String, String);
type ObservedHitInfo = (String, i64, String);

fn load_observed_calls_from_db(
    db_path: &Path,
    map: &mut BTreeMap<ObservedEdgeKey, Vec<ObservedHitInfo>>,
) -> Result<(), McpError> {
    if !db_path.is_file() {
        return Ok(());
    }
    let reader = GraphReader::open_immutable_readonly(db_path)?;
    let mut stmt = reader
        .connection()
        .prepare_cached(
            "SELECT caller_qn, callee_qn, label, hit_count, last_seen FROM observed_calls",
        )
        .map_err(pg_store::StoreError::from)?;
    let rows = stmt
        .query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, i64>(3)?,
                r.get::<_, String>(4)?,
            ))
        })
        .map_err(pg_store::StoreError::from)?;
    for row in rows {
        let (caller, callee, label, hit_count, last_seen) =
            row.map_err(pg_store::StoreError::from)?;
        map.entry((caller, callee))
            .or_default()
            .push((label, hit_count, last_seen));
    }
    Ok(())
}

fn load_observed_calls(
    paths: &StoragePaths,
) -> Result<BTreeMap<ObservedEdgeKey, Vec<ObservedHitInfo>>, McpError> {
    let mut map = BTreeMap::new();
    load_observed_calls_from_db(&paths.base_db_path, &mut map)?;
    load_observed_calls_from_db(&paths.delta_db_path, &mut map)?;
    Ok(map)
}

fn layer_hint_for_node(node: &OverlayNode) -> &'static str {
    let fp = node.file_path.as_str();
    match node.label.as_str() {
        "Route" => "api",
        "Table" => "data",
        "Test" => "test",
        _ if fp.contains("/tests/") || fp.starts_with("tests/") || fp.ends_with("_test.rs") => {
            "test"
        }
        _ if fp.contains("/api/") || fp.contains("routes") => "api",
        _ if fp.contains("/db/") || fp.contains("store") || fp.contains("schema") => "data",
        _ => "core",
    }
}

fn edge_provenance(edge: &OverlayEdge) -> &'static str {
    match edge.edge_type.as_str() {
        "HTTP_CALLS" => "http_match",
        "READS_TABLE" | "WRITES" => "schema_ref",
        "MENTIONS" | "SUPERSEDES" => "doc_ref",
        _ => "static_ast",
    }
}

fn query_coverage_summary(db_path: &Path) -> Result<(i64, i64, i64), McpError> {
    if !db_path.is_file() {
        return Ok((0, 0, 0));
    }
    let reader = GraphReader::open_immutable_readonly(db_path)?;
    let conn = reader.connection();
    let indexed_files: i64 = conn
        .query_row("SELECT COUNT(*) FROM file_hashes", [], |r| r.get(0))
        .unwrap_or(0);
    let parse_partial: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM index_coverage WHERE kind = 'parse_partial'",
            [],
            |r| r.get(0),
        )
        .unwrap_or(0);
    let skipped: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM index_coverage WHERE kind LIKE 'skipped%'",
            [],
            |r| r.get(0),
        )
        .unwrap_or(0);
    Ok((indexed_files, parse_partial, skipped))
}

fn open_overlay_or_err(paths: &StoragePaths) -> Result<Result<OverlayReader, ToolExecutionOutcome>, McpError> {
    if !paths.base_db_path.is_file() {
        return Ok(Err(ToolExecutionOutcome::err(
            "graph index not found; run pg_index first",
        )));
    }
    Ok(Ok(OverlayReader::open(paths)?))
}

pub fn execute_tool(
    project_root: &Path,
    name: &str,
    args: &Value,
) -> Result<ToolExecutionOutcome, McpError> {
    match name {
        "pg_search" => handle_pg_search(project_root, args),
        "pg_callers" => handle_pg_callers(project_root, args),
        "pg_trace" => handle_pg_trace(project_root, args),
        "pg_impact" => handle_pg_impact(project_root, args),
        "pg_compare" => handle_pg_compare(project_root, args),
        "pg_export" => handle_pg_export(project_root, args),
        "pg_vault_search" => handle_pg_vault_search(project_root, args),
        "pg_index" => handle_pg_index(project_root, args),
        "pg_vault_publish" => handle_pg_vault_publish(project_root, args),
        "pg_ingest" => handle_pg_ingest(project_root, args),
        _ => Ok(ToolExecutionOutcome::err(format!("unknown tool: {name}"))),
    }
}

fn handle_pg_search(project_root: &Path, args: &Value) -> Result<ToolExecutionOutcome, McpError> {
    let query = match args.get("query").and_then(|v| v.as_str()) {
        Some(q) if !q.trim().is_empty() => q.trim(),
        _ => return Ok(ToolExecutionOutcome::err("missing required string 'query'")),
    };
    let limit = args
        .get("limit")
        .and_then(|v| v.as_u64())
        .unwrap_or(20)
        .clamp(1, 50) as usize;
    let label_filter = args.get("label").and_then(|v| v.as_str());
    let file_glob = args.get("file_glob").and_then(|v| v.as_str());

    let ctx = resolve_context(project_root)?;
    let reader = match open_overlay_or_err(&ctx.paths)? {
        Ok(r) => r,
        Err(outcome) => return Ok(outcome),
    };

    let staleness = reader.check_staleness(&ctx.identity.worktree_root)?;
    let stale_set: BTreeSet<&str> = staleness.stale_files.iter().map(String::as_str).collect();

    let raw_hits = reader.search_nodes(query, 50)?;
    let mut hits_json = Vec::new();
    for hit in raw_hits {
        if let Some(lbl) = label_filter {
            if !hit.label.eq_ignore_ascii_case(lbl) {
                continue;
            }
        }
        if let Some(glob) = file_glob {
            if !glob_match(glob, &hit.file_path) {
                continue;
            }
        }
        let in_delta = reader
            .get_node_by_qn(&hit.qualified_name)?
            .map(|n| n.in_delta)
            .unwrap_or(false);
        let changed_on_disk = stale_set.contains(hit.file_path.as_str());
        hits_json.push(json!({
            "qualified_name": hit.qualified_name,
            "label": hit.label,
            "name": hit.name,
            "file_path": hit.file_path,
            "start_line": hit.start_line,
            "end_line": hit.end_line,
            "in_delta": in_delta,
            "changedOnDisk": changed_on_disk,
        }));
        if hits_json.len() >= limit {
            break;
        }
    }

    Ok(ToolExecutionOutcome::ok(json!({
        "query": query,
        "count": hits_json.len(),
        "changedOnDisk": staleness.changed_on_disk,
        "hits": hits_json,
    })))
}

fn handle_pg_callers(project_root: &Path, args: &Value) -> Result<ToolExecutionOutcome, McpError> {
    let qn = match args.get("qualified_name").and_then(|v| v.as_str()) {
        Some(s) if !s.trim().is_empty() => s.trim(),
        _ => {
            return Ok(ToolExecutionOutcome::err(
                "missing required string 'qualified_name'",
            ))
        }
    };
    let direction = args
        .get("direction")
        .and_then(|v| v.as_str())
        .unwrap_or("both");
    let edge_type = args.get("edge_type").and_then(|v| v.as_str());
    let limit = args
        .get("limit")
        .and_then(|v| v.as_u64())
        .unwrap_or(50)
        .clamp(1, 100) as usize;

    let ctx = resolve_context(project_root)?;
    let reader = match open_overlay_or_err(&ctx.paths)? {
        Ok(r) => r,
        Err(outcome) => return Ok(outcome),
    };
    let observed = load_observed_calls(&ctx.paths)?;
    let node = reader.get_node_by_qn(qn)?;

    let format_hit = |source_qn: String, target_qn: String, et: String, url_path: Option<String>| {
        let obs_hits = observed
            .get(&(source_qn.clone(), target_qn.clone()))
            .map(|v| v.iter().map(|(_, c, _)| *c).sum::<i64>())
            .unwrap_or(0);
        json!({
            "source_qn": source_qn,
            "target_qn": target_qn,
            "edge_type": et,
            "url_path": url_path,
            "provenance": if obs_hits > 0 { "static_ast+observed" } else { "static_ast" },
            "observed_hit_count": obs_hits,
        })
    };

    let inbound = if direction == "inbound" || direction == "both" {
        reader
            .get_neighbors(qn, edge_type, false)?
            .into_iter()
            .take(limit)
            .map(|h| format_hit(h.source_qn, h.target_qn, h.edge_type, h.url_path))
            .collect()
    } else {
        Vec::new()
    };

    let outbound = if direction == "outbound" || direction == "both" {
        reader
            .get_neighbors(qn, edge_type, true)?
            .into_iter()
            .take(limit)
            .map(|h| format_hit(h.source_qn, h.target_qn, h.edge_type, h.url_path))
            .collect()
    } else {
        Vec::new()
    };

    Ok(ToolExecutionOutcome::ok(json!({
        "qualified_name": qn,
        "found": node.is_some(),
        "node": node,
        "inbound": inbound,
        "outbound": outbound,
    })))
}

fn handle_pg_trace(project_root: &Path, args: &Value) -> Result<ToolExecutionOutcome, McpError> {
    let from = match args.get("from").and_then(|v| v.as_str()) {
        Some(s) if !s.trim().is_empty() => s.trim(),
        _ => return Ok(ToolExecutionOutcome::err("missing required string 'from'")),
    };
    let to = args
        .get("to")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let max_depth = args
        .get("max_depth")
        .and_then(|v| v.as_u64())
        .unwrap_or(4)
        .clamp(1, 6) as usize;
    let allowed_types: Option<BTreeSet<String>> = args
        .get("edge_types")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|x| x.as_str().map(ToString::to_string))
                .collect()
        });

    let ctx = resolve_context(project_root)?;
    let reader = match open_overlay_or_err(&ctx.paths)? {
        Ok(r) => r,
        Err(outcome) => return Ok(outcome),
    };
    let observed = load_observed_calls(&ctx.paths)?;

    let mut queue: VecDeque<Vec<Value>> = VecDeque::new();
    let mut visited: BTreeSet<String> = BTreeSet::new();
    let mut paths_found: Vec<Vec<Value>> = Vec::new();
    let mut traversed_edges: Vec<Value> = Vec::new();

    visited.insert(from.to_string());
    queue.push_back(vec![json!({ "qn": from })]);

    while let Some(path) = queue.pop_front() {
        let depth = path.len().saturating_sub(1);
        if depth >= max_depth {
            continue;
        }
        let current = path.last().and_then(|v| v["qn"].as_str()).unwrap_or("");
        let neighbors = reader.get_neighbors(current, None, true)?;
        for edge in neighbors {
            if let Some(ref allowed) = allowed_types {
                if !allowed.contains(&edge.edge_type) {
                    continue;
                }
            }
            let obs_hits = observed
                .get(&(edge.source_qn.clone(), edge.target_qn.clone()))
                .map(|v| v.iter().map(|(_, c, _)| *c).sum::<i64>())
                .unwrap_or(0);

            let step = json!({
                "qn": edge.target_qn,
                "via_edge": edge.edge_type,
                "hit_count": obs_hits,
            });
            traversed_edges.push(json!({
                "source": edge.source_qn,
                "target": edge.target_qn,
                "edge_type": edge.edge_type,
                "hit_count": obs_hits,
            }));

            let mut next_path = path.clone();
            next_path.push(step);

            if let Some(target) = to {
                if edge.target_qn == target {
                    paths_found.push(next_path);
                    if paths_found.len() >= 10 {
                        break;
                    }
                    continue;
                }
            }
            if visited.len() < 200 && visited.insert(edge.target_qn.clone()) {
                queue.push_back(next_path);
            }
        }
        if paths_found.len() >= 10 {
            break;
        }
    }

    Ok(ToolExecutionOutcome::ok(json!({
        "from": from,
        "to": to,
        "max_depth": max_depth,
        "paths_count": paths_found.len(),
        "paths": paths_found,
        "edges": traversed_edges,
    })))
}

fn handle_pg_impact(project_root: &Path, args: &Value) -> Result<ToolExecutionOutcome, McpError> {
    let max_depth = args
        .get("max_depth")
        .and_then(|v| v.as_u64())
        .unwrap_or(4)
        .clamp(1, 6) as usize;

    let ctx = resolve_context(project_root)?;
    let reader = match open_overlay_or_err(&ctx.paths)? {
        Ok(r) => r,
        Err(outcome) => return Ok(outcome),
    };

    let mut seed_symbols: BTreeSet<String> = args
        .get("symbols")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|x| x.as_str().map(ToString::to_string))
                .collect()
        })
        .unwrap_or_default();

    let mut seed_files: BTreeSet<String> = args
        .get("files")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|x| x.as_str().map(ToString::to_string))
                .collect()
        })
        .unwrap_or_default();

    if seed_symbols.is_empty() && seed_files.is_empty() {
        if let Ok(delta) = detect_git_delta(&ctx.identity.worktree_root, &ctx.base_sha) {
            seed_files.extend(delta.added_or_modified);
            seed_files.extend(delta.deleted);
        }
    }

    let all_nodes = reader.list_all_nodes()?;
    let mut node_map: BTreeMap<String, OverlayNode> = BTreeMap::new();
    for node in all_nodes {
        if seed_files.contains(&node.file_path) {
            seed_symbols.insert(node.qualified_name.clone());
        }
        node_map.insert(node.qualified_name.clone(), node);
    }

    let mut visited: BTreeSet<String> = seed_symbols.clone();
    let mut queue: VecDeque<(String, usize)> =
        seed_symbols.iter().map(|s| (s.clone(), 0)).collect();

    while let Some((qn, depth)) = queue.pop_front() {
        if depth >= max_depth {
            continue;
        }
        for edge in reader.get_neighbors(&qn, None, false)? {
            if visited.len() < 200 && visited.insert(edge.source_qn.clone()) {
                queue.push_back((edge.source_qn, depth + 1));
            }
        }
    }

    let mut impacted_symbols = Vec::new();
    let mut impacted_tests = Vec::new();
    let mut impacted_routes = Vec::new();

    for qn in &visited {
        if let Some(node) = node_map.get(qn) {
            let entry = json!({
                "qualified_name": node.qualified_name,
                "label": node.label,
                "file_path": node.file_path,
                "start_line": node.start_line,
            });
            let hint = layer_hint_for_node(node);
            if hint == "test" {
                impacted_tests.push(entry.clone());
            } else if hint == "api" {
                impacted_routes.push(entry.clone());
            }
            impacted_symbols.push(entry);
        } else {
            impacted_symbols.push(json!({ "qualified_name": qn }));
        }
    }

    let impacted_files: BTreeSet<String> = visited
        .iter()
        .filter_map(|qn| node_map.get(qn).map(|n| n.file_path.clone()))
        .chain(seed_files.iter().cloned())
        .collect();

    let linked_annotations: Vec<Value> = reader
        .list_annotations(None)?
        .into_iter()
        .filter(|ann| {
            impacted_files.contains(&ann.file_path)
                || ann
                    .target_qn
                    .as_ref()
                    .map(|t| visited.contains(t))
                    .unwrap_or(false)
        })
        .map(|ann| {
            json!({
                "namespace": ann.namespace,
                "key": ann.key,
                "file_path": ann.file_path,
                "line": ann.line,
                "target_qn": ann.target_qn,
            })
        })
        .collect();

    Ok(ToolExecutionOutcome::ok(json!({
        "seeds": seed_symbols.into_iter().collect::<Vec<_>>(),
        "max_depth": max_depth,
        "impacted_count": impacted_symbols.len(),
        "impacted_symbols": impacted_symbols,
        "impacted_tests": impacted_tests,
        "impacted_routes": impacted_routes,
        "annotations": linked_annotations,
    })))
}

fn handle_pg_compare(project_root: &Path, args: &Value) -> Result<ToolExecutionOutcome, McpError> {
    let ctx = resolve_context(project_root)?;
    let current_reader = match open_overlay_or_err(&ctx.paths)? {
        Ok(r) => r,
        Err(outcome) => return Ok(outcome),
    };

    let other_reader = if let Some(other_str) = args.get("other_worktree_root").and_then(|v| v.as_str()) {
        let other_root = Path::new(other_str);
        if !other_root.is_dir() {
            return Ok(ToolExecutionOutcome::err(format!(
                "other_worktree_root is not a directory: {other_str}"
            )));
        }
        let other_ctx = resolve_context(other_root)?;
        match open_overlay_or_err(&other_ctx.paths)? {
            Ok(r) => r,
            Err(outcome) => return Ok(outcome),
        }
    } else {
        OverlayReader::open_dbs(&ctx.paths.base_db_path, None)?
    };

    let diff = compare_overlays(&other_reader, &current_reader)?;
    Ok(ToolExecutionOutcome::ok(json!({
        "is_empty": diff.is_empty(),
        "added_nodes": diff.added_nodes,
        "removed_nodes": diff.removed_nodes,
        "modified_nodes": diff.modified_nodes,
        "added_edges": diff.added_edges,
        "removed_edges": diff.removed_edges,
    })))
}

fn escape_dot_str(raw: &str) -> String {
    raw.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "")
}

fn handle_pg_export(project_root: &Path, args: &Value) -> Result<ToolExecutionOutcome, McpError> {
    let format = args
        .get("format")
        .and_then(|v| v.as_str())
        .unwrap_or("json");
    let root_qn = args.get("root_qn").and_then(|v| v.as_str());
    let file_prefix = args.get("file_prefix").and_then(|v| v.as_str());
    let max_nodes = args
        .get("max_nodes")
        .and_then(|v| v.as_u64())
        .unwrap_or(100)
        .clamp(1, 150) as usize;

    let ctx = resolve_context(project_root)?;
    let reader = match open_overlay_or_err(&ctx.paths)? {
        Ok(r) => r,
        Err(outcome) => return Ok(outcome),
    };

    let staleness = reader.check_staleness(&ctx.identity.worktree_root)?;
    let (indexed_files, parse_partial, skipped) = query_coverage_summary(&ctx.paths.base_db_path)?;

    let all_nodes = reader.list_all_nodes()?;
    let all_edges = reader.list_all_edges()?;

    let mut selected_qns: BTreeSet<String> = BTreeSet::new();
    if let Some(root) = root_qn {
        let mut queue = VecDeque::new();
        selected_qns.insert(root.to_string());
        queue.push_back(root.to_string());
        while let Some(curr) = queue.pop_front() {
            if selected_qns.len() >= max_nodes {
                break;
            }
            for edge in reader.get_neighbors(&curr, None, true)? {
                if selected_qns.len() >= max_nodes {
                    break;
                }
                if selected_qns.insert(edge.target_qn.clone()) {
                    queue.push_back(edge.target_qn);
                }
            }
        }
    }

    let nodes: Vec<OverlayNode> = all_nodes
        .into_iter()
        .filter(|n| {
            if !selected_qns.is_empty() && !selected_qns.contains(&n.qualified_name) {
                return false;
            }
            if let Some(prefix) = file_prefix {
                if !n.file_path.starts_with(prefix) {
                    return false;
                }
            }
            true
        })
        .take(max_nodes)
        .collect();

    let kept_qns: BTreeSet<&str> = nodes.iter().map(|n| n.qualified_name.as_str()).collect();
    let edges: Vec<OverlayEdge> = all_edges
        .into_iter()
        .filter(|e| kept_qns.contains(e.source_qn.as_str()) && kept_qns.contains(e.target_qn.as_str()))
        .collect();

    match format {
        "mermaid" => {
            let mut out = String::from("flowchart LR\n");
            let mut id_map = std::collections::BTreeMap::new();
            for (idx, n) in nodes.iter().enumerate() {
                let id = format!("n{idx}");
                let label = n.name.replace('"', "'");
                out.push_str(&format!("  {id}[\"{label}\"]\n"));
                id_map.insert(n.qualified_name.as_str(), id);
            }
            for e in &edges {
                if let (Some(s), Some(t)) = (
                    id_map.get(e.source_qn.as_str()),
                    id_map.get(e.target_qn.as_str()),
                ) {
                    out.push_str(&format!("  {s} -->|{}| {t}\n", e.edge_type));
                }
            }
            Ok(ToolExecutionOutcome::ok(json!({
                "format": "mermaid",
                "node_count": nodes.len(),
                "edge_count": edges.len(),
                "output": out,
            })))
        }
        "dot" => {
            let mut out = String::from("digraph project_graph {\n");
            for n in &nodes {
                let id = escape_dot_str(&n.qualified_name);
                let label = escape_dot_str(&n.qualified_name);
                out.push_str(&format!("  \"{id}\" [label=\"{label}\"];\n"));
            }
            for e in &edges {
                let s = escape_dot_str(&e.source_qn);
                let t = escape_dot_str(&e.target_qn);
                let et = escape_dot_str(&e.edge_type);
                out.push_str(&format!("  \"{s}\" -> \"{t}\" [label=\"{et}\"];\n"));
            }
            out.push_str("}\n");
            Ok(ToolExecutionOutcome::ok(json!({
                "format": "dot",
                "node_count": nodes.len(),
                "edge_count": edges.len(),
                "output": out,
            })))
        }
        "json" => {
            let ir_nodes: Vec<Value> = nodes
                .iter()
                .map(|n| {
                    json!({
                        "id": n.qualified_name,
                        "label": n.label,
                        "layer_hint": layer_hint_for_node(n),
                        "file": n.file_path,
                        "line": n.start_line,
                        "in_delta": n.in_delta,
                    })
                })
                .collect();
            let ir_edges: Vec<Value> = edges
                .iter()
                .map(|e| {
                    json!({
                        "source": e.source_qn,
                        "target": e.target_qn,
                        "type": e.edge_type,
                        "provenance": edge_provenance(e),
                    })
                })
                .collect();
            let ir_annotations: Vec<Value> = reader
                .list_annotations(None)?
                .into_iter()
                .filter(|a| {
                    a.target_qn
                        .as_deref()
                        .map(|t| kept_qns.contains(t))
                        .unwrap_or(false)
                })
                .map(|a| {
                    json!({
                        "namespace": a.namespace,
                        "key": a.key,
                        "file": a.file_path,
                        "line": a.line,
                        "target_qn": a.target_qn,
                    })
                })
                .collect();

            Ok(ToolExecutionOutcome::ok(json!({
                "schema_version": "1.0",
                "repo_id": ctx.identity.repo_id,
                "base_sha": ctx.base_sha,
                "worktree_id": ctx.identity.worktree_id,
                "staleness": {
                    "changed_on_disk": staleness.changed_on_disk,
                    "stale_files_count": staleness.stale_files_count,
                },
                "coverage": {
                    "indexed_files": indexed_files,
                    "parse_partial": parse_partial,
                    "skipped": skipped,
                },
                "nodes": ir_nodes,
                "edges": ir_edges,
                "annotations": ir_annotations,
            })))
        }
        other => Ok(ToolExecutionOutcome::err(format!(
            "unsupported export format '{other}' (expected json, mermaid, or dot)"
        ))),
    }
}

fn handle_pg_vault_search(project_root: &Path, args: &Value) -> Result<ToolExecutionOutcome, McpError> {
    let query = match args.get("query").and_then(|v| v.as_str()) {
        Some(q) if !q.trim().is_empty() => q.trim(),
        _ => return Ok(ToolExecutionOutcome::err("missing required string 'query'")),
    };
    let limit = args
        .get("limit")
        .and_then(|v| v.as_u64())
        .unwrap_or(10)
        .clamp(1, 20) as usize;
    let filters = VaultSearchFilters {
        harness_id: args
            .get("harness_id")
            .and_then(|v| v.as_str())
            .map(ToString::to_string),
        kind: args
            .get("kind")
            .and_then(|v| v.as_str())
            .map(ToString::to_string),
        branch: args
            .get("branch")
            .and_then(|v| v.as_str())
            .map(ToString::to_string),
        worktree_id: args
            .get("worktree_id")
            .and_then(|v| v.as_str())
            .map(ToString::to_string),
    };

    let ctx = resolve_context(project_root)?;
    let hits = search_vault(&ctx.paths.vault_root, query, &filters, limit)?;
    Ok(ToolExecutionOutcome::ok(wrap_vault_search_payload(hits)))
}

fn cleanup_wal_sidecars(db_path: &Path) {
    let _ = fs::remove_file(format!("{}-wal", db_path.display()));
    let _ = fs::remove_file(format!("{}-shm", db_path.display()));
}

fn handle_pg_index(project_root: &Path, args: &Value) -> Result<ToolExecutionOutcome, McpError> {
    let ctx = resolve_context(project_root)?;
    let pg_cfg = ProjectGraphConfig::load_from_root(&ctx.identity.worktree_root)?;
    let only_delta_arg = args.get("only_delta").and_then(|v| v.as_bool());
    let explicit_files: Option<Vec<String>> = args.get("files").and_then(|v| v.as_array()).map(|arr| {
        arr.iter()
            .filter_map(|x| x.as_str().map(ToString::to_string))
            .collect()
    });

    let use_delta = match only_delta_arg {
        Some(true) => true,
        Some(false) => false,
        None => (ctx.identity.is_linked_worktree || explicit_files.is_some())
            && ctx.paths.base_db_path.is_file(),
    };

    if use_delta {
        let jail = WorkspaceJail::new(&ctx.identity.worktree_root)?;
        let delta = if let Some(raw_files) = explicit_files {
            let mut validated_files = Vec::with_capacity(raw_files.len());
            for raw in raw_files {
                let resolved = jail.resolve(Path::new(&raw))?;
                let rel = to_posix_rel(jail.root(), &resolved)?;
                validated_files.push(rel);
            }
            GitDelta {
                base_sha: ctx.base_sha.clone(),
                added_or_modified: validated_files,
                deleted: Vec::new(),
                dirty_files: Vec::new(),
            }
        } else {
            detect_git_delta(&ctx.identity.worktree_root, &ctx.base_sha)?
        };

        let base_reader = if ctx.paths.base_db_path.is_file() {
            Some(GraphReader::open_immutable_readonly(&ctx.paths.base_db_path)?)
        } else {
            None
        };

        let report = materialize_delta_overlay_with(
            &ctx.paths,
            &ctx.identity.worktree_root,
            &delta,
            |root, rels, writer| {
                let inner_jail = WorkspaceJail::new(root)?;
                let mut safe_rels = Vec::with_capacity(rels.len());
                for r in rels {
                    let resolved = inner_jail.resolve(Path::new(r))?;
                    safe_rels.push(to_posix_rel(inner_jail.root(), &resolved)?);
                }
                let idx_report = index_files_with_reader(
                    root,
                    &safe_rels,
                    &pg_cfg,
                    writer,
                    base_reader.as_ref(),
                )
                .map_err(|e| pg_worktree::WorktreeError::GitFailed(e.to_string()))?;
                Ok(idx_report.nodes_upserted + idx_report.edges_upserted)
            },
        )?;

        return Ok(ToolExecutionOutcome::ok(json!({
            "mode": "delta",
            "db_path": report.delta_db_path.to_string_lossy().replace('\\', "/"),
            "base_sha": report.base_sha,
            "changed_files_count": report.changed_files_count,
            "deleted_files_count": report.deleted_files_count,
            "tombstones_count": report.tombstones_count,
            "indexed_records": report.indexed_records,
            "delta_size_bytes": report.delta_size_bytes,
        })));
    }

    // Full sealed base.db build under coordinator lock + atomic rename.
    fs::create_dir_all(&ctx.paths.cache_root)?;
    if let Some(parent) = ctx.paths.base_db_path.parent() {
        fs::create_dir_all(parent)?;
    }

    let _coord_lock = {
        let f = OpenOptions::new()
            .create(true)
            .read(true)
            .write(true)
            .truncate(false)
            .open(&ctx.paths.coordinator_lock_path)?;
        f.lock()?;
        f
    };

    let seq = BASE_TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp_base = ctx.paths.base_db_path.with_extension(format!(
        "db.tmp.{}.{}",
        std::process::id(),
        seq
    ));
    let tmp_lock = tmp_base.with_extension("writer.lock");

    let idx_report = {
        let mut writer = pg_store::GraphWriter::open(&tmp_base)?;
        let rep = index_workspace(&ctx.identity.worktree_root, &pg_cfg, &mut writer)?;
        writer.seal_to_delete_mode()?;
        rep
    };
    let _ = fs::remove_file(&tmp_lock);
    fs::rename(&tmp_base, &ctx.paths.base_db_path)?;
    cleanup_wal_sidecars(&ctx.paths.base_db_path);

    let reader = GraphReader::open_immutable_readonly(&ctx.paths.base_db_path)?;
    let stats = reader.get_stats()?;
    let existing_worktrees = read_manifest(&ctx.paths.cache_root)?
        .map(|m| m.worktrees)
        .unwrap_or_default();
    let base_filename = ctx
        .paths
        .base_db_path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("base.db")
        .to_string();

    let mut worktrees = existing_worktrees;
    worktrees
        .entry(ctx.identity.worktree_id.clone())
        .or_insert_with(|| WorktreeOverlayEntry {
            worktree_id: ctx.identity.worktree_id.clone(),
            branch: ctx.identity.branch.clone(),
            head_sha: ctx.identity.head_sha.clone(),
            delta_db_filename: format!("{}.delta.db", ctx.identity.worktree_id),
            tombstones_count: 0,
            changed_files_count: 0,
        });

    let manifest = WorktreeManifest {
        schema_version: 1,
        repo_id: ctx.identity.repo_id.clone(),
        base_sha: ctx.base_sha.clone(),
        base_db_filename: base_filename,
        sealed: stats.journal_mode.eq_ignore_ascii_case("delete"),
        nodes_count: stats.nodes_count,
        edges_count: stats.edges_count,
        worktrees,
    };
    write_manifest(&ctx.paths.cache_root, &manifest)?;

    Ok(ToolExecutionOutcome::ok(json!({
        "mode": "base",
        "db_path": ctx.paths.base_db_path.to_string_lossy().replace('\\', "/"),
        "base_sha": ctx.base_sha,
        "indexed_files": idx_report.indexed_files,
        "nodes_upserted": idx_report.nodes_upserted,
        "edges_upserted": idx_report.edges_upserted,
        "annotations_upserted": idx_report.annotations_upserted,
        "skipped_files": idx_report.skipped_files,
    })))
}

fn string_vec_arg(args: &Value, key: &str) -> Vec<String> {
    args.get(key)
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|x| x.as_str().map(ToString::to_string))
                .collect()
        })
        .unwrap_or_default()
}

fn handle_pg_vault_publish(
    project_root: &Path,
    args: &Value,
) -> Result<ToolExecutionOutcome, McpError> {
    let harness_id = match args.get("harness_id").and_then(|v| v.as_str()) {
        Some(s) if !s.trim().is_empty() => s.trim().to_string(),
        _ => return Ok(ToolExecutionOutcome::err("missing required string 'harness_id'")),
    };
    let session_id = match args.get("session_id").and_then(|v| v.as_str()) {
        Some(s) if !s.trim().is_empty() => s.trim().to_string(),
        _ => return Ok(ToolExecutionOutcome::err("missing required string 'session_id'")),
    };
    let summary = match args.get("summary").and_then(|v| v.as_str()) {
        Some(s) => s.to_string(),
        _ => return Ok(ToolExecutionOutcome::err("missing required string 'summary'")),
    };

    let ctx = resolve_context(project_root)?;
    let capsule = SessionCapsule {
        session_id: session_id.clone(),
        harness_id: harness_id.clone(),
        branch: args
            .get("branch")
            .and_then(|v| v.as_str())
            .map(ToString::to_string)
            .unwrap_or_else(|| ctx.identity.branch.clone()),
        worktree_id: args
            .get("worktree_id")
            .and_then(|v| v.as_str())
            .map(ToString::to_string)
            .unwrap_or_else(|| ctx.identity.worktree_id.clone()),
        story_id: args
            .get("story_id")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
        touched_files: string_vec_arg(args, "touched_files"),
        touched_symbols: string_vec_arg(args, "touched_symbols"),
        annotations: string_vec_arg(args, "annotations"),
        updated_at: args
            .get("updated_at")
            .and_then(|v| v.as_str())
            .unwrap_or("2026-12-08T00:00:00Z")
            .to_string(),
        summary,
        body: args
            .get("body")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
    };

    let capsule_path = publish_session_capsule(&ctx.paths.vault_root, &capsule)?;
    let sync_index = args
        .get("sync_index")
        .and_then(|v| v.as_bool())
        .unwrap_or(true);

    let link_stats = if sync_index {
        let graph_reader = if ctx.paths.delta_db_path.is_file() {
            Some(GraphReader::open_immutable_readonly(&ctx.paths.delta_db_path)?)
        } else if ctx.paths.base_db_path.is_file() {
            Some(GraphReader::open_immutable_readonly(&ctx.paths.base_db_path)?)
        } else {
            None
        };
        Some(link_vault_to_graph(
            &ctx.paths.vault_root,
            graph_reader.as_ref(),
        )?)
    } else {
        None
    };

    Ok(ToolExecutionOutcome::ok(json!({
        "published": true,
        "harness_id": harness_id,
        "session_id": session_id,
        "capsule_path": capsule_path.to_string_lossy().replace('\\', "/"),
        "link_stats": link_stats,
    })))
}

fn handle_pg_ingest(project_root: &Path, args: &Value) -> Result<ToolExecutionOutcome, McpError> {
    let ctx = resolve_context(project_root)?;
    let report = run_ingest(&ctx.identity, &ctx.paths, args)?;
    Ok(ToolExecutionOutcome::ok(json!(report)))
}
