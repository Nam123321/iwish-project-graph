use crate::ingest::run_ingest;
use crate::safety::{MAX_MCP_PAYLOAD_CHARS, MAX_MCP_SOURCE_PAYLOAD_CHARS};
use crate::McpError;
use pg_core::{
    is_hardlinked_regular_file, is_internal_excluded_dir, is_sensitive_filename,
    read_verified_source_slices, redact_secrets_and_paths, resolve_repo_identity,
    resolve_storage_paths, to_posix_rel, utc_now_rfc3339, AdaptiveSourceBudget,
    ProjectGraphConfig, RepoIdentity, StoragePaths, WorkspaceJail,
};
use pg_extract::{index_files_with_reader, index_workspace};
use pg_store::{classify_edge_props, extract_provenance_from_props, GraphReader};
use pg_vault::{
    append_coordination_event, claim_paths_and_detect_overlaps, create_checkpoint_with_options,
    detect_lease_blast_radius_overlaps, enqueue_handoff, evaluate_freshness, link_vault_to_graph,
    list_pattern_entries, publish_session_capsule, read_artifact_bridge, read_events_since,
    read_handoff_queue, read_recent_events, read_vault_routing_index, read_vault_sessions,
    rebuild_vault_routing_index, release_lease, scan_native_artifacts, search_vault,
    snapshot_code_refs, transition_handoff_with_result, truncate_chars, BlastRadiusWarning,
    CheckpointInput, FreshnessStatus, GraphEventKind, HandoffRecord, HandoffStatus, NewGraphEvent,
    PathClaim, SessionCapsule, VaultPatternKind, VaultSearchFilters, DEFAULT_LEASE_TTL_SECS,
    DEFAULT_ROUTING_INDEX_MAX_BYTES, MAX_COORDINATION_HOPS,
};
use pg_worktree::{
    analyze_overlay_with_repo, classify_layer_hint, compare_overlays, detect_git_delta,
    materialize_delta_overlay_with, open_coordinator_lock, read_manifest, resolve_base_commit, with_coordinator_lock,
    write_manifest, GitDelta, LeidenConfig, OverlayEdge, OverlayNode, OverlayReader,
    WorktreeManifest, WorktreeOverlayEntry,
};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static BASE_TMP_SEQ: AtomicU64 = AtomicU64::new(0);

#[derive(Debug)]
pub struct ToolExecutionOutcome {
    pub payload: Value,
    pub is_error: bool,
    pub max_payload_chars: usize,
}

impl ToolExecutionOutcome {
    fn ok(payload: Value) -> Self {
        Self {
            payload,
            is_error: false,
            max_payload_chars: MAX_MCP_PAYLOAD_CHARS,
        }
    }

    fn ok_with_budget(payload: Value, max_payload_chars: usize) -> Self {
        Self {
            payload,
            is_error: false,
            max_payload_chars,
        }
    }

    fn err(message: impl Into<String>) -> Self {
        Self {
            payload: json!({ "error": message.into() }),
            is_error: true,
            max_payload_chars: MAX_MCP_PAYLOAD_CHARS,
        }
    }
}

struct RepoContext {
    identity: RepoIdentity,
    paths: StoragePaths,
    base_sha: String,
}

fn base_sha_key12(sha: &str) -> &str {
    match sha.char_indices().nth(12) {
        Some((idx, _)) => &sha[..idx],
        None => sha,
    }
}

fn validate_db_override_repo(db_path: &Path, expected_repo_id: &str) -> Result<(), McpError> {
    let meta = match fs::symlink_metadata(db_path) {
        Ok(m) => m,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(McpError::Io(e)),
    };
    if !meta.file_type().is_file() || is_hardlinked_regular_file(&meta) {
        return Err(McpError::Core(pg_core::CoreError::PathEscape(format!(
            "DB override must be a regular non-symlink, non-hardlinked file: {}",
            db_path.display()
        ))));
    }
    let reader = GraphReader::open_immutable_readonly(db_path)?;
    match reader.get_meta("repo_id")? {
        Some(stored) if !stored.is_empty() && stored == expected_repo_id => Ok(()),
        Some(stored) if !stored.is_empty() => Err(McpError::Core(pg_core::CoreError::PathEscape(
            format!("DB override repo_id {stored} does not match active repo {expected_repo_id}"),
        ))),
        _ => Err(McpError::Core(pg_core::CoreError::PathEscape(format!(
            "DB override missing valid repo_id metadata for active repo {expected_repo_id}"
        )))),
    }
}

fn resolve_context_inner(project_root: &Path, allow_env_db_overrides: bool) -> Result<RepoContext, McpError> {
    let identity = resolve_repo_identity(project_root)?;
    let git_base = resolve_base_commit(&identity.worktree_root).unwrap_or_else(|_| {
        identity.head_sha.clone()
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

    if allow_env_db_overrides {
        if let Some(base_override) = env::var_os("PG_BASE_DB").filter(|v| !v.is_empty()) {
            let p = PathBuf::from(base_override);
            validate_db_override_repo(&p, &identity.repo_id)?;
            paths.base_db_path = p;
        }
        if let Some(delta_override) = env::var_os("PG_DELTA_DB").filter(|v| !v.is_empty()) {
            let p = PathBuf::from(delta_override);
            validate_db_override_repo(&p, &identity.repo_id)?;
            paths.delta_db_path = p;
        }
    }

    Ok(RepoContext {
        identity,
        paths,
        base_sha,
    })
}

fn resolve_context(project_root: &Path) -> Result<RepoContext, McpError> {
    resolve_context_inner(project_root, true)
}

fn glob_match(pattern: &str, text: &str) -> bool {
    let p = pattern.as_bytes();
    let t = text.as_bytes();
    let (mut pi, mut ti) = (0usize, 0usize);
    let (mut star_pi, mut match_ti) = (None, 0usize);

    while ti < t.len() {
        if pi < p.len() && (p[pi] == b'?' || p[pi] == t[ti]) {
            pi += 1;
            ti += 1;
        } else if pi < p.len() && p[pi] == b'*' {
            star_pi = Some(pi);
            match_ti = ti;
            pi += 1;
        } else if let Some(sp) = star_pi {
            pi = sp + 1;
            match_ti += 1;
            ti = match_ti;
        } else {
            return false;
        }
    }
    while pi < p.len() && p[pi] == b'*' {
        pi += 1;
    }
    pi == p.len()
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
    classify_layer_hint(&node.label, &node.file_path)
}

fn sanitize_mermaid_text(raw: &str) -> String {
    raw.replace(['"', '[', ']', '(', ')', '{', '}', '|', '\r', '\n'], " ")
        .trim()
        .to_string()
}

fn edge_provenance(edge: &OverlayEdge) -> String {
    extract_provenance_from_props(&edge.edge_type, &edge.props_json)
}

fn query_coverage_summary(db_path: &Path) -> Result<(i64, i64, i64), McpError> {
    if !db_path.is_file() {
        return Ok((0, 0, 0));
    }
    let reader = GraphReader::open_immutable_readonly(db_path)?;
    let conn = reader.connection();
    let indexed_files: i64 = conn
        .query_row("SELECT COUNT(*) FROM file_hashes", [], |r| r.get(0))
        .map_err(pg_store::StoreError::from)?;
    let parse_partial: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM index_coverage WHERE kind = 'parse_partial'",
            [],
            |r| r.get(0),
        )
        .map_err(pg_store::StoreError::from)?;
    let skipped: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM index_coverage WHERE kind LIKE 'skipped%'",
            [],
            |r| r.get(0),
        )
        .map_err(pg_store::StoreError::from)?;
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
        "pg_context" => handle_pg_context(project_root, args),
        "pg_locate" => handle_pg_locate(project_root, args),
        "pg_search" => handle_pg_search(project_root, args),
        "pg_callers" => handle_pg_callers(project_root, args),
        "pg_trace" => handle_pg_trace(project_root, args),
        "pg_impact" => handle_pg_impact(project_root, args),
        "pg_analyze" => handle_pg_analyze(project_root, args),
        "pg_export" => handle_pg_export(project_root, args),
        "pg_checkpoint" => handle_pg_checkpoint(project_root, args),
        "pg_index" => handle_pg_index(project_root, args),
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

    let format_hit = |source_qn: String,
                      target_qn: String,
                      et: String,
                      url_path: Option<String>,
                      props_json: String| {
        let obs_hits = observed
            .get(&(source_qn.clone(), target_qn.clone()))
            .map(|v| v.iter().map(|(_, c, _)| *c).sum::<i64>())
            .unwrap_or(0);
        let (conf, _) = classify_edge_props(&et, &props_json);
        let base_prov = extract_provenance_from_props(&et, &props_json);
        json!({
            "source_qn": source_qn,
            "target_qn": target_qn,
            "edge_type": et,
            "url_path": url_path,
            "provenance": if obs_hits > 0 { format!("{base_prov}+observed") } else { base_prov },
            "confidence": conf.as_str(),
            "observed_hit_count": obs_hits,
        })
    };

    let inbound = if direction == "inbound" || direction == "both" {
        reader
            .get_neighbors(qn, edge_type, false)?
            .into_iter()
            .take(limit)
            .map(|h| format_hit(h.source_qn, h.target_qn, h.edge_type, h.url_path, h.props_json))
            .collect()
    } else {
        Vec::new()
    };

    let outbound = if direction == "outbound" || direction == "both" {
        reader
            .get_neighbors(qn, edge_type, true)?
            .into_iter()
            .take(limit)
            .map(|h| format_hit(h.source_qn, h.target_qn, h.edge_type, h.url_path, h.props_json))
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

            let (conf, _) = classify_edge_props(&edge.edge_type, &edge.props_json);
            let step = json!({
                "qn": edge.target_qn,
                "via_edge": edge.edge_type,
                "confidence": conf.as_str(),
                "hit_count": obs_hits,
            });
            traversed_edges.push(json!({
                "source": edge.source_qn,
                "target": edge.target_qn,
                "edge_type": edge.edge_type,
                "confidence": conf.as_str(),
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
    let summary_only = args
        .get("summary")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let root_qn = args.get("root_qn").and_then(|v| v.as_str());
    let file_prefix = args.get("file_prefix").and_then(|v| v.as_str());
    let max_nodes = args
        .get("max_nodes")
        .and_then(|v| v.as_u64())
        .unwrap_or(25)
        .clamp(1, 150) as usize;

    let ctx = resolve_context(project_root)?;
    let reader = match open_overlay_or_err(&ctx.paths)? {
        Ok(r) => r,
        Err(outcome) => return Ok(outcome),
    };

    if summary_only && format == "json" {
        let started = std::time::Instant::now();
        let stats = reader.stats()?;
        let analytics =
            analyze_overlay_with_repo(&reader, Some(&ctx.identity.worktree_root), &LeidenConfig::default())?;
        let base_opt = ctx.paths.base_db_path.is_file().then_some(ctx.paths.base_db_path.as_path());
        let delta_opt = ctx.paths.delta_db_path.is_file().then_some(ctx.paths.delta_db_path.as_path());
        let all_patterns = list_pattern_entries(&ctx.paths.vault_root, None)?;
        let superseded_ids: BTreeSet<String> = all_patterns
            .iter()
            .filter(|p| p.superseded_by.is_some() || p.status == "superseded")
            .map(|p| format!("{}:{}", p.kind.as_str(), p.id))
            .collect();
        let freshness = evaluate_freshness(
            &ctx.identity.worktree_root,
            &ctx.paths.vault_root,
            base_opt,
            delta_opt,
        )?;
        let stale_artifacts_count = freshness
            .items
            .iter()
            .filter(|it| {
                matches!(
                    it.status,
                    FreshnessStatus::StaleByCodeChange | FreshnessStatus::StaleByArtifactEdit
                ) && !superseded_ids.contains(&it.item_id)
            })
            .count();
        let recent_checkpoints: Vec<Value> = all_patterns
            .into_iter()
            .filter(|p| {
                p.kind == VaultPatternKind::Checkpoint
                    && p.superseded_by.is_none()
                    && p.status != "superseded"
            })
            .take(5)
            .map(|c| {
                json!({
                    "id": c.id,
                    "harness_id": c.harness_id,
                    "goal": truncate_chars(&c.title, 120),
                    "updated_at": c.updated_at,
                    "git_sha": c.valid_from_sha,
                    "valid_from_sha": c.valid_from_sha,
                })
            })
            .collect();
        return Ok(ToolExecutionOutcome::ok(json!({
            "schema_version": "1.0",
            "summary": true,
            "indexed": true,
            "repo_id": ctx.identity.repo_id,
            "git_sha": ctx.identity.head_sha,
            "worktree_id": ctx.identity.worktree_id,
            "nodes_count": stats.nodes_count,
            "edges_count": stats.edges_count,
            "clusters_count": analytics.community_count,
            "god_nodes_count": analytics.god_nodes.len(),
            "stale_artifacts_count": stale_artifacts_count,
            "recent_checkpoints": recent_checkpoints,
            "elapsed_ms": started.elapsed().as_millis() as u64,
        })));
    }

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
                let label = sanitize_mermaid_text(&n.name);
                out.push_str(&format!("  {id}[\"{label}\"]\n"));
                id_map.insert(n.qualified_name.as_str(), id);
            }
            for e in &edges {
                if let (Some(s), Some(t)) = (
                    id_map.get(e.source_qn.as_str()),
                    id_map.get(e.target_qn.as_str()),
                ) {
                    let et = sanitize_mermaid_text(&e.edge_type);
                    out.push_str(&format!("  {s} -->|{et}| {t}\n"));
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
            let analytics =
                analyze_overlay_with_repo(&reader, Some(&ctx.identity.worktree_root), &LeidenConfig::default())?;
            let god_qns: BTreeSet<&str> = analytics
                .god_nodes
                .iter()
                .map(|g| g.qualified_name.as_str())
                .collect();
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
                        "community_id": analytics.node_community.get(&n.qualified_name),
                        "is_god_node": god_qns.contains(n.qualified_name.as_str()),
                        "degree": analytics.node_degrees.get(&n.qualified_name).copied().unwrap_or(0),
                    })
                })
                .collect();
            let ir_edges: Vec<Value> = edges
                .iter()
                .map(|e| {
                    let (conf, _) = classify_edge_props(&e.edge_type, &e.props_json);
                    json!({
                        "source": e.source_qn,
                        "target": e.target_qn,
                        "type": e.edge_type,
                        "provenance": edge_provenance(e),
                        "confidence": conf.as_str(),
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
                "communities": analytics.communities.into_iter().take(24).collect::<Vec<_>>(),
                "god_nodes": analytics.god_nodes.into_iter().take(24).collect::<Vec<_>>(),
            })))
        }
        other => Ok(ToolExecutionOutcome::err(format!(
            "unsupported export format '{other}' (expected json, mermaid, or dot)"
        ))),
    }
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
                if is_internal_excluded_dir(&rel, &pg_cfg.extra_exclude_dirs)
                    || is_sensitive_filename(&rel)
                {
                    return Err(McpError::Core(pg_core::CoreError::PathEscape(format!(
                        "excluded or sensitive file rejected in pg_index: {rel}"
                    ))));
                }
                let meta = fs::symlink_metadata(&resolved)?;
                if meta.file_type().is_symlink()
                    || !meta.is_file()
                    || is_hardlinked_regular_file(&meta)
                    || meta.len() > pg_cfg.max_file_bytes
                {
                    return Err(McpError::Core(pg_core::CoreError::PathEscape(format!(
                        "symlink, hardlink, or oversized file rejected in pg_index: {rel}"
                    ))));
                }
                validated_files.push(rel);
            }
            GitDelta {
                base_sha: ctx.base_sha.clone(),
                added_or_modified: validated_files,
                deleted: Vec::new(),
                dirty_files: Vec::new(),
            }
        } else if ctx.base_sha.trim().is_empty() {
            pg_worktree::compute_nongit_delta(
                &ctx.paths,
                &ctx.identity.worktree_root,
                &ctx.base_sha,
            )?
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

        with_coordinator_lock(&ctx.paths.cache_root, &ctx.paths.coordinator_lock_path, || {
            if let Some(mut manifest) = read_manifest(&ctx.paths.cache_root)? {
                let delta_filename = ctx
                    .paths
                    .delta_db_path
                    .file_name()
                    .and_then(|s| s.to_str())
                    .map(ToString::to_string)
                    .unwrap_or_else(|| format!("{}.delta.db", ctx.identity.worktree_id));
                manifest.worktrees.insert(
                    ctx.identity.worktree_id.clone(),
                    WorktreeOverlayEntry {
                        worktree_id: ctx.identity.worktree_id.clone(),
                        branch: ctx.identity.branch.clone(),
                        head_sha: ctx.identity.head_sha.clone(),
                        delta_db_filename: delta_filename,
                        tombstones_count: report.tombstones_count,
                        changed_files_count: report.changed_files_count,
                    },
                );
                write_manifest(&ctx.paths.cache_root, &manifest)?;
            }
            Ok(())
        })?;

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

    let _coord_lock = open_coordinator_lock(&ctx.paths.coordinator_lock_path)?;

    let seq = BASE_TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let base_build_id = format!(
        "{}-{}-{}",
        std::process::id(),
        seq,
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
    );
    let tmp_base = ctx.paths.base_db_path.with_extension(format!(
        "db.tmp.{}.{}",
        std::process::id(),
        seq
    ));
    let tmp_lock = PathBuf::from(format!("{}.writer.lock", tmp_base.display()));

    let idx_report = {
        let mut writer = pg_store::GraphWriter::open(&tmp_base)?;
        let rep = index_workspace(&ctx.identity.worktree_root, &pg_cfg, &mut writer)?;
        if ctx.paths.base_db_path.is_file() {
            writer.carry_forward_ingest_state(&ctx.paths.base_db_path)?;
        }
        if ctx.paths.delta_db_path.is_file() {
            writer.carry_forward_ingest_state(&ctx.paths.delta_db_path)?;
        }
        writer
            .connection()
            .execute(
                "INSERT INTO store_meta(k, v) VALUES ('repo_id', ?1)
                 ON CONFLICT(k) DO UPDATE SET v = excluded.v",
                rusqlite::params![ctx.identity.repo_id],
            )
            .map_err(pg_store::StoreError::from)?;
        writer
            .connection()
            .execute(
                "INSERT INTO store_meta(k, v) VALUES ('base_sha', ?1)
                 ON CONFLICT(k) DO UPDATE SET v = excluded.v",
                rusqlite::params![ctx.base_sha],
            )
            .map_err(pg_store::StoreError::from)?;
        writer.set_meta("base_build_id", &base_build_id)?;
        writer.seal_to_delete_mode()?;
        rep
    };
    let _ = fs::remove_file(&tmp_lock);
    fs::rename(&tmp_base, &ctx.paths.base_db_path)?;
    cleanup_wal_sidecars(&ctx.paths.base_db_path);
    let _ = fs::remove_file(&ctx.paths.delta_db_path);
    cleanup_wal_sidecars(&ctx.paths.delta_db_path);

    let reader = GraphReader::open_immutable_readonly(&ctx.paths.base_db_path)?;
    let stats = reader.get_stats()?;
    let prior_manifest = read_manifest(&ctx.paths.cache_root)?;
    let mut worktrees = match prior_manifest {
        Some(m) if m.base_sha == ctx.base_sha => m.worktrees,
        _ => BTreeMap::new(),
    };
    worktrees.remove(&ctx.identity.worktree_id);
    let base_filename = ctx
        .paths
        .base_db_path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("base.db")
        .to_string();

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

fn collect_symbol_neighbor_triples(
    paths: &StoragePaths,
    symbols: &[String],
) -> Vec<(String, String, String)> {
    if symbols.is_empty() || !paths.base_db_path.is_file() {
        return Vec::new();
    }
    let Ok(overlay) = OverlayReader::open(paths) else {
        return Vec::new();
    };
    let mut triples = Vec::new();
    for sym in symbols {
        let trimmed = sym.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Ok(outbound) = overlay.get_neighbors(trimmed, None, true) {
            for hit in outbound {
                triples.push((trimmed.to_string(), hit.target_qn, hit.edge_type));
            }
        }
        if let Ok(inbound) = overlay.get_neighbors(trimmed, None, false) {
            for hit in inbound {
                triples.push((trimmed.to_string(), hit.source_qn, hit.edge_type));
            }
        }
    }
    triples
}

struct SymbolMutationEvent<'a> {
    harness_id: &'a str,
    session_id: &'a str,
    touched_files: &'a [String],
    touched_symbols: &'a [String],
    summary: &'a str,
    related_id: Option<String>,
    now_ts: &'a str,
}

fn emit_symbol_mutation_and_check_overlaps(
    ctx: &RepoContext,
    req: &SymbolMutationEvent<'_>,
) -> Result<Vec<BlastRadiusWarning>, McpError> {
    if req.touched_symbols.is_empty() {
        return Ok(Vec::new());
    }
    let neighbor_map = collect_symbol_neighbor_triples(&ctx.paths, req.touched_symbols);
    let active_claims = read_vault_sessions(&ctx.paths.vault_root)?.claims;
    let warnings = detect_lease_blast_radius_overlaps(
        &active_claims,
        req.harness_id,
        req.session_id,
        req.touched_symbols,
        &neighbor_map,
    );
    let impacted_sessions: Vec<String> = warnings
        .iter()
        .map(|w| format!("{}/{}", w.other_harness, w.other_session))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let corr = format!("sym:{}:{}", req.harness_id, req.session_id);
    append_coordination_event(
        &ctx.paths.vault_root,
        &NewGraphEvent {
            kind: GraphEventKind::SymbolMutated,
            repo_id: ctx.identity.repo_id.clone(),
            harness_id: req.harness_id.to_string(),
            session_id: req.session_id.to_string(),
            worktree_id: ctx.identity.worktree_id.clone(),
            branch: ctx.identity.branch.clone(),
            git_sha: ctx.identity.head_sha.clone(),
            correlation_id: corr.clone(),
            hop_count: 0,
            idempotency_key: None,
            summary: req.summary.to_string(),
            touched_files: req.touched_files.to_vec(),
            touched_symbols: req.touched_symbols.to_vec(),
            impacted_sessions: impacted_sessions.clone(),
            related_id: req.related_id.clone(),
            created_at: req.now_ts.to_string(),
        },
    )?;
    if !warnings.is_empty() {
        append_coordination_event(
            &ctx.paths.vault_root,
            &NewGraphEvent {
                kind: GraphEventKind::BlastRadiusHit,
                repo_id: ctx.identity.repo_id.clone(),
                harness_id: req.harness_id.to_string(),
                session_id: req.session_id.to_string(),
                worktree_id: ctx.identity.worktree_id.clone(),
                branch: ctx.identity.branch.clone(),
                git_sha: ctx.identity.head_sha.clone(),
                correlation_id: corr,
                hop_count: 1,
                idempotency_key: None,
                summary: warnings[0].summary.clone(),
                touched_files: req.touched_files.to_vec(),
                touched_symbols: req.touched_symbols.to_vec(),
                impacted_sessions,
                related_id: req.related_id.clone(),
                created_at: req.now_ts.to_string(),
            },
        )?;
    }
    Ok(warnings)
}

fn handle_pg_checkpoint(project_root: &Path, args: &Value) -> Result<ToolExecutionOutcome, McpError> {
    let harness_id = match args.get("harness_id").and_then(|v| v.as_str()) {
        Some(s) if !s.trim().is_empty() => s.trim().to_string(),
        _ => return Ok(ToolExecutionOutcome::err("missing required string 'harness_id'")),
    };
    let session_id = match args.get("session_id").and_then(|v| v.as_str()) {
        Some(s) if !s.trim().is_empty() => s.trim().to_string(),
        _ => return Ok(ToolExecutionOutcome::err("missing required string 'session_id'")),
    };
    let now_ts = utc_now_rfc3339();
    let pattern_arg = args
        .get("pattern")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .unwrap_or("checkpoint");

    if pattern_arg.eq_ignore_ascii_case("lease") {
        let ctx = resolve_context(project_root)?;
        let lease_action = args
            .get("lease_action")
            .and_then(|v| v.as_str())
            .map(str::trim)
            .unwrap_or("claim");
        let touched_files = string_vec_arg(args, "touched_files");
        let touched_symbols = string_vec_arg(args, "touched_symbols");
        if lease_action.eq_ignore_ascii_case("release") {
            let explicit_filter_keys =
                args.get("touched_files").is_some() || args.get("touched_symbols").is_some();
            if explicit_filter_keys && touched_files.is_empty() && touched_symbols.is_empty() {
                return Ok(ToolExecutionOutcome::err(
                    "lease release with explicit empty filters refused; omit both touched_files and touched_symbols to release all leases",
                ));
            }
            let paths_filter = if touched_files.is_empty() {
                None
            } else {
                Some(touched_files.as_slice())
            };
            let symbols_filter = if touched_symbols.is_empty() {
                None
            } else {
                Some(touched_symbols.as_slice())
            };
            let state = release_lease(
                &ctx.paths.vault_root,
                &harness_id,
                &session_id,
                paths_filter,
                symbols_filter,
            )?;
            return Ok(ToolExecutionOutcome::ok(json!({
                "ok": true,
                "pattern": "lease",
                "action": "release",
                "remaining_claims_count": state.claims.len(),
                "untrusted_data": true,
            })));
        }
        if !lease_action.eq_ignore_ascii_case("claim") {
            return Ok(ToolExecutionOutcome::err(format!(
                "invalid lease_action '{lease_action}'; expected 'claim' or 'release'"
            )));
        }
        if touched_files.is_empty() && touched_symbols.is_empty() {
            return Ok(ToolExecutionOutcome::err(
                "lease claim requires non-empty 'touched_files' or 'touched_symbols'",
            ));
        }
        let ttl_secs = args
            .get("ttl_secs")
            .and_then(|v| v.as_u64())
            .unwrap_or(DEFAULT_LEASE_TTL_SECS);
        let neighbor_map = collect_symbol_neighbor_triples(&ctx.paths, &touched_symbols);
        let (state, warnings) = claim_paths_and_detect_overlaps(
            &ctx.paths.vault_root,
            &PathClaim {
                harness_id: harness_id.clone(),
                session_id: session_id.clone(),
                worktree_id: args
                    .get("worktree_id")
                    .and_then(|v| v.as_str())
                    .map(ToString::to_string)
                    .unwrap_or_else(|| ctx.identity.worktree_id.clone()),
                paths: touched_files,
                symbols: touched_symbols,
                ttl_secs,
                expires_at: String::new(),
                owner_pid: None,
                claimed_at: now_ts,
            },
            &neighbor_map,
            &ctx.identity.repo_id,
            &ctx.identity.branch,
            &ctx.identity.head_sha,
        )?;
        return Ok(ToolExecutionOutcome::ok(json!({
            "ok": true,
            "pattern": "lease",
            "action": "claim",
            "active_claims_count": state.claims.len(),
            "blast_radius_warnings": warnings,
            "untrusted_data": true,
        })));
    }

    if pattern_arg.eq_ignore_ascii_case("handoff") {
        let ctx = resolve_context(project_root)?;
        let action = args
            .get("handoff_action")
            .and_then(|v| v.as_str())
            .map(str::trim)
            .unwrap_or("enqueue");
        let hop_count: u8 = match args.get("hop_count") {
            None => 0,
            Some(v) => match v.as_u64() {
                Some(n) if n <= u64::from(MAX_COORDINATION_HOPS) => n as u8,
                Some(n) => {
                    return Ok(ToolExecutionOutcome::err(format!(
                        "LOOP_BREAKER_EXCEEDED: hop_count {n} exceeds MAX_COORDINATION_HOPS ({MAX_COORDINATION_HOPS})"
                    )));
                }
                None => {
                    return Ok(ToolExecutionOutcome::err(format!(
                        "LOOP_BREAKER_EXCEEDED: hop_count must be an integer in 0..={MAX_COORDINATION_HOPS}"
                    )));
                }
            },
        };
        if action.eq_ignore_ascii_case("enqueue") {
            let title = args
                .get("title")
                .or_else(|| args.get("goal"))
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or("Cross-session handoff")
                .to_string();
            let summary = args
                .get("summary")
                .or_else(|| args.get("body"))
                .or_else(|| args.get("goal"))
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or(&title)
                .to_string();
            let hid = args
                .get("handoff_id")
                .or_else(|| args.get("id"))
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(ToString::to_string)
                .unwrap_or_else(|| {
                    let ts_ms = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map(|d| d.as_millis())
                        .unwrap_or(0);
                    let seq = BASE_TMP_SEQ.fetch_add(1, Ordering::Relaxed);
                    format!("HO-{ts_ms}-{}-{seq}", std::process::id())
                });
            let rec = enqueue_handoff(
                &ctx.paths.vault_root,
                &HandoffRecord {
                    handoff_id: hid,
                    from_harness: harness_id,
                    from_session: session_id,
                    to_harness: args
                        .get("to_harness")
                        .and_then(|v| v.as_str())
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .map(ToString::to_string),
                    to_session: args
                        .get("to_session")
                        .and_then(|v| v.as_str())
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .map(ToString::to_string),
                    correlation_id: args
                        .get("correlation_id")
                        .and_then(|v| v.as_str())
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .map(ToString::to_string),
                    hop_count,
                    idempotency_key: args
                        .get("idempotency_key")
                        .and_then(|v| v.as_str())
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .map(ToString::to_string),
                    result_capsule_id: None,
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
                    title,
                    summary,
                    status: HandoffStatus::Open,
                    touched_files: string_vec_arg(args, "touched_files"),
                    touched_symbols: string_vec_arg(args, "touched_symbols"),
                    annotations: string_vec_arg(args, "annotations"),
                    created_at: now_ts.clone(),
                    updated_at: now_ts,
                },
            )?;
            return Ok(ToolExecutionOutcome::ok(json!({
                "ok": true,
                "pattern": "handoff",
                "action": "enqueue",
                "handoff": rec,
                "untrusted_data": true,
            })));
        }

        let next_status = match action.to_ascii_lowercase().as_str() {
            "accept" | "accepted" => HandoffStatus::Accepted,
            "complete" | "completed" => HandoffStatus::Completed,
            "archive" | "archived" => HandoffStatus::Archived,
            other => {
                return Ok(ToolExecutionOutcome::err(format!(
                    "unsupported handoff_action: {other}"
                )));
            }
        };
        let Some(hid) = args
            .get("handoff_id")
            .or_else(|| args.get("id"))
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
        else {
            return Ok(ToolExecutionOutcome::err(
                "handoff transition requires 'handoff_id' (or 'id')",
            ));
        };
        let rcid = args
            .get("result_capsule_id")
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty());
        let updated = transition_handoff_with_result(
            &ctx.paths.vault_root,
            hid,
            next_status,
            &harness_id,
            &session_id,
            &now_ts,
            rcid,
        )?;
        return Ok(ToolExecutionOutcome::ok(json!({
            "ok": true,
            "pattern": "handoff",
            "action": action,
            "handoff": updated,
            "untrusted_data": true,
        })));
    }

    let goal = args
        .get("goal")
        .or_else(|| args.get("summary"))
        .or_else(|| args.get("title"))
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string);
    let Some(goal) = goal else {
        return Ok(ToolExecutionOutcome::err(
            "missing required non-empty string 'goal' (or 'summary'/'title')",
        ));
    };
    let summary_opt = args
        .get("summary")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string);

    let ctx = resolve_context(project_root)?;
    let graph_reader = if ctx.paths.delta_db_path.is_file() {
        Some(GraphReader::open_immutable_readonly(&ctx.paths.delta_db_path)?)
    } else if ctx.paths.base_db_path.is_file() {
        Some(GraphReader::open_immutable_readonly(&ctx.paths.base_db_path)?)
    } else {
        None
    };

    if pattern_arg.eq_ignore_ascii_case("session") {
        let touched_files = string_vec_arg(args, "touched_files");
        let touched_symbols = string_vec_arg(args, "touched_symbols");
        let code_refs = snapshot_code_refs(
            &ctx.identity.worktree_root,
            &touched_files,
            &touched_symbols,
        );
        let capsule = SessionCapsule {
            schema_version: 2,
            session_id: session_id.clone(),
            harness_id: harness_id.clone(),
            repo_id: ctx.identity.repo_id.clone(),
            git_sha: ctx.identity.head_sha.clone(),
            valid_from_sha: ctx.identity.head_sha.clone(),
            superseded_by: None,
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
            tags: string_vec_arg(args, "tags"),
            touched_files,
            touched_symbols,
            annotations: string_vec_arg(args, "annotations"),
            code_refs,
            truncated: false,
            untrusted_data: true,
            updated_at: args
                .get("updated_at")
                .and_then(|v| v.as_str())
                .filter(|s| !s.trim().is_empty())
                .map(ToString::to_string)
                .unwrap_or_else(|| now_ts.clone()),
            summary: goal,
            body: args
                .get("body")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string(),
        };
        let capsule_path = publish_session_capsule(&ctx.paths.vault_root, &capsule)?;
        let _ = rebuild_vault_routing_index(
            &ctx.identity.worktree_root,
            &ctx.paths.vault_root,
            &ctx.identity.repo_id,
            DEFAULT_ROUTING_INDEX_MAX_BYTES,
        );
        let sync_index = args
            .get("sync_index")
            .and_then(|v| v.as_bool())
            .unwrap_or(true);
        let link_stats = if sync_index {
            Some(link_vault_to_graph(
                &ctx.paths.vault_root,
                graph_reader.as_ref(),
            )?)
        } else {
            None
        };
        let blast_radius_warnings = emit_symbol_mutation_and_check_overlaps(
            &ctx,
            &SymbolMutationEvent {
                harness_id: &capsule.harness_id,
                session_id: &capsule.session_id,
                touched_files: &capsule.touched_files,
                touched_symbols: &capsule.touched_symbols,
                summary: &capsule.summary,
                related_id: Some(format!("session:{}:{}", capsule.harness_id, capsule.session_id)),
                now_ts: &capsule.updated_at,
            },
        )?;
        let mut resp = json!({
            "published": true,
            "kind": "session_capsule",
            "harness_id": harness_id,
            "session_id": session_id,
            "repo_id": ctx.identity.repo_id,
            "git_sha": ctx.identity.head_sha,
            "capsule_path": capsule_path.to_string_lossy().replace('\\', "/"),
            "link_stats": link_stats,
        });
        if let Some(obj) = resp.as_object_mut() {
            if !blast_radius_warnings.is_empty() {
                obj.insert("blast_radius_warnings".to_string(), json!(blast_radius_warnings));
                obj.insert("untrusted_data".to_string(), json!(true));
            }
        }
        return Ok(ToolExecutionOutcome::ok(resp));
    }

    let mut completed_steps = string_vec_arg(args, "completed_steps");
    if let Some(body) = args.get("body").and_then(|v| v.as_str()).filter(|b| !b.trim().is_empty()) {
        completed_steps.push(body.trim().to_string());
    }

    let mut tags = string_vec_arg(args, "tags");
    for ann in string_vec_arg(args, "annotations") {
        if !ann.trim().is_empty() && !tags.contains(&ann) {
            tags.push(ann);
        }
    }
    let input = CheckpointInput {
        checkpoint_id: args
            .get("checkpoint_id")
            .or_else(|| args.get("id"))
            .and_then(|v| v.as_str())
            .map(ToString::to_string),
        pattern: Some(pattern_arg.to_string()),
        title: args
            .get("title")
            .and_then(|v| v.as_str())
            .map(ToString::to_string),
        status: args
            .get("status")
            .and_then(|v| v.as_str())
            .map(ToString::to_string),
        tags,
        repo_id: ctx.identity.repo_id.clone(),
        git_sha: ctx.identity.head_sha.clone(),
        supersedes: args
            .get("supersedes")
            .and_then(|v| v.as_str())
            .map(ToString::to_string),
        harness_id,
        session_id,
        goal,
        completed_steps,
        next_steps: string_vec_arg(args, "next_steps"),
        blockers: string_vec_arg(args, "blockers"),
        touched_files: string_vec_arg(args, "touched_files"),
        touched_symbols: string_vec_arg(args, "touched_symbols"),
        native_artifact_path: args
            .get("native_artifact_path")
            .and_then(|v| v.as_str())
            .map(ToString::to_string),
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
        updated_at: args
            .get("updated_at")
            .and_then(|v| v.as_str())
            .filter(|s| !s.trim().is_empty())
            .map(ToString::to_string)
            .unwrap_or(now_ts),
    };

    let outcome = create_checkpoint_with_options(
        &ctx.identity.worktree_root,
        &ctx.paths.vault_root,
        graph_reader.as_ref(),
        &input,
        None,
        summary_opt.as_deref(),
    )?;
    let _ = rebuild_vault_routing_index(
        &ctx.identity.worktree_root,
        &ctx.paths.vault_root,
        &ctx.identity.repo_id,
        DEFAULT_ROUTING_INDEX_MAX_BYTES,
    );
    let blast_radius_warnings = emit_symbol_mutation_and_check_overlaps(
        &ctx,
        &SymbolMutationEvent {
            harness_id: &input.harness_id,
            session_id: &input.session_id,
            touched_files: &input.touched_files,
            touched_symbols: &input.touched_symbols,
            summary: &input.goal,
            related_id: Some(outcome.checkpoint_id.clone()),
            now_ts: &input.updated_at,
        },
    )?;
    let mut payload = json!(outcome);
    if let Some(obj) = payload.as_object_mut() {
        if !blast_radius_warnings.is_empty() {
            obj.insert("blast_radius_warnings".to_string(), json!(blast_radius_warnings));
            obj.insert("untrusted_data".to_string(), json!(true));
        }
    }
    Ok(ToolExecutionOutcome::ok(payload))
}

fn build_living_implicit_spec(
    worktree_root: &Path,
    indexed: bool,
    communities: &[Value],
    god_nodes: &[Value],
    native_artifacts: &[Value],
) -> Value {
    let has_explicit_specs =
        worktree_root.join("specs").is_dir() || worktree_root.join(".iwish").is_dir();
    json!({
        "mode": if has_explicit_specs { "explicit_specs_detected" } else { "living_implicit_spec" },
        "has_explicit_specs": has_explicit_specs,
        "graph_indexed": indexed,
        "inferred_modules_count": communities.len(),
        "architectural_hubs_count": god_nodes.len(),
        "native_docs_detected": native_artifacts.len(),
    })
}

fn handle_pg_context(project_root: &Path, args: &Value) -> Result<ToolExecutionOutcome, McpError> {
    let task = match args.get("task").and_then(|v| v.as_str()) {
        Some(s) if !s.trim().is_empty() => s.trim(),
        _ => return Ok(ToolExecutionOutcome::err("missing required string 'task'")),
    };
    let mode = args
        .get("mode")
        .and_then(|v| v.as_str())
        .unwrap_or("full");
    let limit = args
        .get("limit")
        .and_then(|v| v.as_u64())
        .unwrap_or(6)
        .clamp(1, 20) as usize;
    let include_source = args
        .get("include_source")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let max_files_override = args
        .get("max_files")
        .and_then(|v| v.as_u64())
        .map(|n| (n as usize).clamp(1, 12));
    let requested_max_chars = args.get("max_chars").and_then(|v| v.as_u64()).map(|n| n as usize);
    let harness_filter = args.get("harness_id").and_then(|v| v.as_str());
    let kind_filter = args.get("kind").and_then(|v| v.as_str());
    let branch_filter = args.get("branch").and_then(|v| v.as_str());
    let worktree_filter = args.get("worktree_id").and_then(|v| v.as_str());
    let session_filter = args.get("session_id").and_then(|v| v.as_str());
    let tags_filter = string_vec_arg(args, "tags");
    let since_seq_opt = args.get("since_seq").and_then(|v| v.as_u64());
    let include_coordination = args
        .get("include_coordination")
        .and_then(|v| v.as_bool())
        .unwrap_or(false)
        || since_seq_opt.is_some();
    let focus_files = string_vec_arg(args, "files");

    let ctx = resolve_context(project_root)?;
    let clean_task = redact_secrets_and_paths(task);

    // Layer 1: Code Graph + Leiden/God-Node context (skipped cleanly if mode == "vault" or unindexed)
    let mut graph_indexed = false;
    let mut graph_hits: Vec<Value> = Vec::new();
    let mut neighbors: Vec<Value> = Vec::new();
    let mut communities: Vec<Value> = Vec::new();
    let mut god_nodes: Vec<Value> = Vec::new();
    let mut source_slices: Vec<Value> = Vec::new();
    let mut source_budget_opt: Option<AdaptiveSourceBudget> = None;
    let mut effective_max_chars = requested_max_chars
        .unwrap_or(4_000)
        .clamp(500, MAX_MCP_PAYLOAD_CHARS);

    if mode != "vault" && mode != "bridge" && ctx.paths.base_db_path.is_file() {
        graph_indexed = true;
        let overlay = OverlayReader::open(&ctx.paths)?;
        let analytics =
            analyze_overlay_with_repo(&overlay, Some(&ctx.identity.worktree_root), &LeidenConfig::default())?;
        let god_set: BTreeSet<&str> = analytics
            .god_nodes
            .iter()
            .map(|g| g.qualified_name.as_str())
            .collect();

        let search_query = if focus_files.is_empty() {
            task.to_string()
        } else {
            format!("{task} {}", focus_files.join(" "))
        };
        let hits = overlay.search_nodes_corroborated(&search_query, 8)?;
        let mut top_qns = Vec::new();
        type FileSpansEntry = (Vec<(i64, i64)>, Vec<String>);
        let mut file_spans: BTreeMap<String, FileSpansEntry> = BTreeMap::new();
        let mut file_order: Vec<String> = Vec::new();
        for hit in hits {
            top_qns.push(hit.qualified_name.clone());
            if !hit.file_path.is_empty() {
                if !file_spans.contains_key(&hit.file_path) {
                    file_order.push(hit.file_path.clone());
                }
                let entry = file_spans
                    .entry(hit.file_path.clone())
                    .or_insert_with(|| (Vec::new(), Vec::new()));
                if hit.start_line >= 1 {
                    let end_line = hit.end_line.max(hit.start_line);
                    entry.0.push((hit.start_line, end_line));
                }
                entry.1.push(hit.qualified_name.clone());
            }
            graph_hits.push(json!({
                "qualified_name": redact_secrets_and_paths(&hit.qualified_name),
                "label": hit.label,
                "file_path": redact_secrets_and_paths(&hit.file_path),
                "start_line": hit.start_line,
                "end_line": hit.end_line,
                "community_id": analytics.node_community.get(&hit.qualified_name),
                "is_god_node": god_set.contains(hit.qualified_name.as_str()),
            }));
        }

        if include_source {
            let indexed_files = overlay.indexed_file_count()?;
            let budget = AdaptiveSourceBudget::for_indexed_files(indexed_files);
            let max_files = max_files_override.unwrap_or(budget.default_max_files);
            effective_max_chars = requested_max_chars
                .unwrap_or(budget.max_output_chars)
                .clamp(500, budget.max_output_chars.min(MAX_MCP_SOURCE_PAYLOAD_CHARS));
            source_budget_opt = Some(budget);

            for focus in &focus_files {
                let norm: String = focus
                    .trim()
                    .replace('\\', "/")
                    .split('/')
                    .filter(|seg| !seg.is_empty() && *seg != ".")
                    .collect::<Vec<_>>()
                    .join("/");
                if !norm.is_empty() && !file_spans.contains_key(&norm) {
                    file_order.push(norm.clone());
                    file_spans.insert(norm, (Vec::new(), Vec::new()));
                }
            }

            let jail = WorkspaceJail::new(&ctx.identity.worktree_root)?;
            for rel_path in file_order.into_iter().take(max_files) {
                let (spans, syms) = file_spans.remove(&rel_path).unwrap_or_default();
                let expected_sha = overlay.get_file_hash(&rel_path)?;
                match read_verified_source_slices(
                    &jail,
                    &rel_path,
                    expected_sha.as_deref(),
                    &spans,
                    &syms,
                    budget.gap_threshold,
                    budget.max_chars_per_file,
                ) {
                    Ok(slices) => {
                        for slice in slices {
                            source_slices.push(serde_json::to_value(slice)?);
                        }
                    }
                    Err(err) => {
                        source_slices.push(json!({
                            "file_path": redact_secrets_and_paths(&rel_path),
                            "start_line": 0,
                            "end_line": 0,
                            "freshness": "missing",
                            "ranges_trustworthy": false,
                            "numbered_lines": "",
                            "symbols": syms,
                            "redacted": true,
                            "notice": redact_secrets_and_paths(&err.to_string()),
                        }));
                    }
                }
            }
        }

        let mut seen_edges = BTreeSet::new();
        for qn in top_qns.iter().take(3) {
            for outbound in [true, false] {
                for edge in overlay.get_neighbors(qn, None, outbound)? {
                    if seen_edges.insert((
                        edge.source_qn.clone(),
                        edge.target_qn.clone(),
                        edge.edge_type.clone(),
                    )) {
                        let (conf, _) = classify_edge_props(&edge.edge_type, &edge.props_json);
                        neighbors.push(json!({
                            "source_qn": redact_secrets_and_paths(&edge.source_qn),
                            "target_qn": redact_secrets_and_paths(&edge.target_qn),
                            "edge_type": edge.edge_type,
                            "confidence": conf.as_str(),
                        }));
                    }
                    if neighbors.len() >= 10 {
                        break;
                    }
                }
                if neighbors.len() >= 10 {
                    break;
                }
            }
        }

        for c in analytics.communities.into_iter().take(4) {
            communities.push(json!({
                "id": c.id,
                "label": c.label,
                "member_count": c.member_count,
            }));
        }
        for g in analytics.god_nodes.into_iter().take(4) {
            god_nodes.push(json!({
                "qualified_name": g.qualified_name,
                "community_id": g.community_id,
                "loc": g.loc,
                "churn": g.churn,
                "total_degree": g.total_degree,
                "risk_tier": g.risk_tier,
            }));
        }
    }

    // Layer 2: Cross-App Native Artifact Bridge + STALE_BY_CODE_CHANGE
    let bridged = read_artifact_bridge(&ctx.paths.vault_root)?;
    let native_pointers: Vec<Value> = if !bridged.is_empty() {
        bridged
            .into_iter()
            .take(6)
            .map(|r| {
                json!({
                    "harness_id": r.harness_id,
                    "source_path": r.source_path,
                    "linked_files": r.linked_files,
                    "untrusted_data": true,
                })
            })
            .collect()
    } else {
        scan_native_artifacts(&ctx.identity.worktree_root, &[])?
            .into_iter()
            .take(6)
            .map(|p| {
                json!({
                    "harness_id": p.harness_id,
                    "source_path": p.source_path,
                    "linked_files": p.linked_files,
                    "untrusted_data": true,
                })
            })
            .collect()
    };

    let delta_opt = ctx.paths.delta_db_path.is_file().then_some(ctx.paths.delta_db_path.as_path());
    let base_opt = ctx.paths.base_db_path.is_file().then_some(ctx.paths.base_db_path.as_path());
    let all_patterns_ctx = list_pattern_entries(&ctx.paths.vault_root, None)?;
    let all_sessions_ctx = pg_vault::list_session_capsules(&ctx.paths.vault_root)?;
    let mut superseded_ids: BTreeSet<String> = BTreeSet::new();
    let mut superseded_doc_ids: BTreeSet<String> = BTreeSet::new();
    for p in &all_patterns_ctx {
        if p.superseded_by.is_some() || p.status == "superseded" {
            let doc_id = match p.kind {
                VaultPatternKind::Checkpoint => {
                    format!("checkpoint:{}:{}", p.harness_id, p.id)
                }
                other => format!("{}:{}", other.as_str(), p.id),
            };
            superseded_ids.insert(doc_id.clone());
            superseded_ids.insert(format!("{}:{}", p.kind.as_str(), p.id));
            superseded_doc_ids.insert(doc_id);
        }
    }
    for s in &all_sessions_ctx {
        if s.superseded_by.is_some() {
            let doc_id = format!("session:{}:{}", s.harness_id, s.session_id);
            superseded_ids.insert(doc_id.clone());
            superseded_doc_ids.insert(doc_id);
        }
    }
    let freshness = evaluate_freshness(
        &ctx.identity.worktree_root,
        &ctx.paths.vault_root,
        base_opt,
        delta_opt,
    )?;
    let freshness_by_id: BTreeMap<String, String> = freshness
        .items
        .iter()
        .map(|i| (i.item_id.clone(), i.status.as_str().to_string()))
        .collect();
    let portable_by_id: BTreeMap<String, String> = read_vault_routing_index(&ctx.paths.vault_root)
        .ok()
        .flatten()
        .map(|idx| {
            idx.capsules
                .into_iter()
                .filter_map(|c| c.portable_path.map(|pp| (c.capsule_id, pp)))
                .collect()
        })
        .unwrap_or_default();
    let stale_alerts: Vec<Value> = freshness
        .items
        .into_iter()
        .filter(|i| i.status != FreshnessStatus::Fresh && !superseded_ids.contains(&i.item_id))
        .take(6)
        .map(|i| {
            json!({
                "item_id": i.item_id,
                "item_kind": i.item_kind,
                "status": i.status.as_str(),
                "stale_files": i.stale_files,
                "reason": truncate_chars(&i.reason, 180),
            })
        })
        .collect();

    // Layer 3: Bi-Temporal Sessions, Decisions & 6 Vault Patterns
    let filters = VaultSearchFilters {
        harness_id: harness_filter.map(ToString::to_string),
        kind: kind_filter.map(ToString::to_string),
        branch: branch_filter.map(ToString::to_string),
        worktree_id: worktree_filter.map(ToString::to_string),
        session_id: session_filter.map(ToString::to_string),
        tags: tags_filter.clone(),
    };
    let mut vault_hits: Vec<Value> = search_vault(
        &ctx.paths.vault_root,
        task,
        &filters,
        limit.saturating_mul(3).max(limit),
    )?
    .into_iter()
    .filter(|env| !superseded_doc_ids.contains(&env.data.doc_id))
    .take(limit)
    .map(|env| {
        let doc_id = env.data.doc_id;
        let fresh_status = freshness_by_id
            .get(&doc_id)
            .map(String::as_str)
            .unwrap_or("FRESH");
        let portable_path = portable_by_id.get(&doc_id).cloned();
        let mut item = json!({
            "doc_id": doc_id,
            "kind": env.data.kind,
            "title": truncate_chars(&env.data.title, 120),
            "snippet": truncate_chars(&env.data.snippet, 180),
            "freshness": fresh_status,
            "untrusted_data": true,
            "provenance": env.provenance,
        });
        if let (Some(obj), Some(pp)) = (item.as_object_mut(), portable_path) {
            obj.insert("portable_path".to_string(), json!(pp));
        }
        item
    })
    .collect();

    if vault_hits.is_empty() {
        for pat in all_patterns_ctx
            .into_iter()
            .filter(|p| {
                let tags_ok = tags_filter.is_empty()
                    || tags_filter.iter().all(|req| {
                        let rl = req.trim().to_ascii_lowercase();
                        p.tags.iter().any(|t| t.to_ascii_lowercase() == rl)
                    });
                p.superseded_by.is_none()
                    && p.status != "superseded"
                    && harness_filter.is_none_or(|h| p.harness_id == h)
                    && kind_filter.is_none_or(|k| p.kind.as_str() == k)
                    && branch_filter.is_none_or(|b| p.branch == b)
                    && worktree_filter.is_none_or(|w| p.worktree_id == w)
                    && session_filter.is_none_or(|s| p.session_id == s)
                    && tags_ok
            })
            .take(4)
        {
            let doc_id = match pat.kind {
                VaultPatternKind::Checkpoint => {
                    format!("checkpoint:{}:{}", pat.harness_id, pat.id)
                }
                other => format!("{}:{}", other.as_str(), pat.id),
            };
            let fresh_status = freshness_by_id
                .get(&doc_id)
                .map(String::as_str)
                .unwrap_or("FRESH");
            let mut item = json!({
                "doc_id": doc_id,
                "kind": pat.kind.as_str(),
                "title": truncate_chars(&pat.title, 120),
                "snippet": truncate_chars(&pat.summary, 180),
                "freshness": fresh_status,
                "valid_from_sha": pat.valid_from_sha,
                "superseded_by": pat.superseded_by,
                "untrusted_data": true,
                "provenance": format!("vault:pattern:{}", pat.kind.as_str()),
            });
            if let (Some(obj), Some(pp)) = (item.as_object_mut(), portable_by_id.get(&doc_id)) {
                obj.insert("portable_path".to_string(), json!(pp));
            }
            vault_hits.push(item);
        }
        if vault_hits.len() < 4 && kind_filter.is_none_or(|k| k == "session") {
            for sess in all_sessions_ctx
                .into_iter()
                .filter(|s| {
                    let tags_ok = tags_filter.is_empty()
                        || tags_filter.iter().all(|req| {
                            let rl = req.trim().to_ascii_lowercase();
                            s.tags.iter().any(|t| t.to_ascii_lowercase() == rl)
                        });
                    s.superseded_by.is_none()
                        && harness_filter.is_none_or(|h| s.harness_id == h)
                        && branch_filter.is_none_or(|b| s.branch == b)
                        && worktree_filter.is_none_or(|w| s.worktree_id == w)
                        && session_filter.is_none_or(|sid| s.session_id == sid)
                        && tags_ok
                })
                .take(4usize.saturating_sub(vault_hits.len()))
            {
                let doc_id = format!("session:{}:{}", sess.harness_id, sess.session_id);
                let fresh_status = freshness_by_id
                    .get(&doc_id)
                    .map(String::as_str)
                    .unwrap_or("FRESH");
                let mut item = json!({
                    "doc_id": doc_id,
                    "kind": "session",
                    "title": truncate_chars(&sess.summary, 120),
                    "snippet": truncate_chars(&sess.body, 180),
                    "freshness": fresh_status,
                    "valid_from_sha": sess.valid_from_sha,
                    "superseded_by": sess.superseded_by,
                    "untrusted_data": true,
                    "provenance": "vault:session",
                });
                if let (Some(obj), Some(pp)) = (item.as_object_mut(), portable_by_id.get(&doc_id)) {
                    obj.insert("portable_path".to_string(), json!(pp));
                }
                vault_hits.push(item);
            }
        }
    }

    let open_handoffs: Vec<Value> = read_handoff_queue(&ctx.paths.vault_root)?
        .into_iter()
        .filter(|h| matches!(h.status, pg_vault::HandoffStatus::Open | pg_vault::HandoffStatus::Accepted))
        .take(if include_coordination { 5 } else { 3 })
        .map(|h| {
            let mut item = json!({
                "handoff_id": h.handoff_id,
                "status": h.status.as_str(),
                "title": truncate_chars(&h.title, 120),
                "untrusted_data": true,
            });
            if include_coordination {
                if let Some(obj) = item.as_object_mut() {
                    obj.insert("from_harness".to_string(), json!(h.from_harness));
                    obj.insert("from_session".to_string(), json!(h.from_session));
                    obj.insert("to_harness".to_string(), json!(h.to_harness));
                    obj.insert("to_session".to_string(), json!(h.to_session));
                    obj.insert("touched_files".to_string(), json!(h.touched_files));
                    obj.insert("touched_symbols".to_string(), json!(h.touched_symbols));
                    obj.insert("correlation_id".to_string(), json!(h.correlation_id));
                    obj.insert("hop_count".to_string(), json!(h.hop_count));
                    obj.insert("summary".to_string(), json!(truncate_chars(&h.summary, 160)));
                }
            }
            item
        })
        .collect();

    let (active_leases, coordination_events, events_next_seq): (Option<Vec<Value>>, Option<Vec<Value>>, Option<u64>) =
        if include_coordination {
            let leases: Vec<Value> = read_vault_sessions(&ctx.paths.vault_root)?
                .claims
                .into_iter()
                .take(10)
                .map(|c| {
                    json!({
                        "harness_id": c.harness_id,
                        "session_id": c.session_id,
                        "worktree_id": c.worktree_id,
                        "paths": c.paths,
                        "symbols": c.symbols,
                        "ttl_secs": c.ttl_secs,
                        "expires_at": c.expires_at,
                        "untrusted_data": true,
                    })
                })
                .collect();
            let polled = match since_seq_opt {
                Some(seq) => read_events_since(&ctx.paths.vault_root, seq, None, 10)?,
                None => read_recent_events(&ctx.paths.vault_root, 10)?,
            };
            let ev_vals: Vec<Value> = polled
                .occurrences
                .into_iter()
                .map(|ev| json!(ev))
                .collect();
            (Some(leases), Some(ev_vals), Some(polled.next_seq))
        } else {
            (None, None, None)
        };

    // Layer 4: Project & User Profile + Living Implicit Spec (for non-Iwish repos)
    let profiles: Vec<Value> = list_pattern_entries(&ctx.paths.vault_root, Some(VaultPatternKind::Profile))?
        .into_iter()
        .take(3)
        .map(|p| {
            json!({
                "id": p.id,
                "title": truncate_chars(&p.title, 120),
                "summary": truncate_chars(&p.summary, 180),
                "untrusted_data": true,
            })
        })
        .collect();
    let living_implicit_spec = build_living_implicit_spec(
        &ctx.identity.worktree_root,
        graph_indexed,
        &communities,
        &god_nodes,
        &native_pointers,
    );

    let mut payload = json!({
        "task": clean_task,
        "mode": mode,
        "repo_id": ctx.identity.repo_id,
        "git_sha": ctx.identity.head_sha,
        "worktree_id": ctx.identity.worktree_id,
        "indexed": graph_indexed,
        "graph_hits": graph_hits,
        "neighbors": neighbors,
        "communities": communities,
        "god_nodes": god_nodes,
        "vault_hits": vault_hits,
        "open_handoffs": open_handoffs,
        "native_artifacts": native_pointers,
        "stale_alerts": stale_alerts,
        "profiles": profiles,
        "living_implicit_spec": living_implicit_spec,
    });
    if include_source {
        if let Some(obj) = payload.as_object_mut() {
            obj.insert("source_slices".to_string(), json!(source_slices));
            if let Some(b) = source_budget_opt {
                obj.insert("source_budget".to_string(), serde_json::to_value(b)?);
            }
        }
    }
    if let Some(obj) = payload.as_object_mut() {
        if let Some(leases) = active_leases {
            obj.insert("active_leases".to_string(), json!(leases));
        }
        if let Some(events) = coordination_events {
            obj.insert("coordination_events".to_string(), json!(events));
        }
        if let Some(next_seq) = events_next_seq {
            obj.insert("events_next_seq".to_string(), json!(next_seq));
        }
    }

    let payload_cap = if include_source {
        effective_max_chars.min(MAX_MCP_SOURCE_PAYLOAD_CHARS)
    } else {
        effective_max_chars.min(MAX_MCP_PAYLOAD_CHARS)
    };

    // Enforce caller's `max_chars` budget deterministically across all payload arrays.
    let fits_budget = |v: &Value| -> Result<bool, McpError> {
        Ok(serde_json::to_string(v)?.chars().count() <= payload_cap)
    };
    if !fits_budget(&payload)? {
        if let Some(obj) = payload.as_object_mut() {
            for clear_key in ["neighbors", "communities", "god_nodes", "profiles"] {
                obj.insert(clear_key.to_string(), json!([]));
                if fits_budget(&Value::Object(obj.clone()))? {
                    return Ok(ToolExecutionOutcome::ok_with_budget(
                        Value::Object(obj.clone()),
                        payload_cap,
                    ));
                }
            }
            for arr_key in [
                "graph_hits",
                "vault_hits",
                "open_handoffs",
                "active_leases",
                "coordination_events",
                "native_artifacts",
                "stale_alerts",
                "source_slices",
            ] {
                if !obj.contains_key(arr_key) {
                    continue;
                }
                loop {
                    let popped = obj
                        .get_mut(arr_key)
                        .and_then(|v| v.as_array_mut())
                        .and_then(|a| a.pop())
                        .is_some();
                    if !popped {
                        break;
                    }
                    if arr_key == "coordination_events" {
                        let retained_cursor = obj
                            .get("coordination_events")
                            .and_then(|v| v.as_array())
                            .and_then(|a| a.last())
                            .and_then(|ev| ev.get("seq"))
                            .and_then(|s| s.as_u64())
                            .unwrap_or_else(|| since_seq_opt.unwrap_or(0));
                        obj.insert("events_next_seq".to_string(), json!(retained_cursor));
                    }
                    if fits_budget(&Value::Object(obj.clone()))? {
                        return Ok(ToolExecutionOutcome::ok_with_budget(
                            Value::Object(obj.clone()),
                            payload_cap,
                        ));
                    }
                }
            }
            if !fits_budget(&Value::Object(obj.clone()))? {
                let empty_task: String = clean_task.chars().take(64).collect();
                obj.insert("task".to_string(), json!(empty_task));
                obj.insert("living_implicit_spec".to_string(), json!({}));
            }
        }
    }

    Ok(ToolExecutionOutcome::ok_with_budget(payload, payload_cap))
}

fn handle_pg_locate(project_root: &Path, args: &Value) -> Result<ToolExecutionOutcome, McpError> {
    let targets = string_vec_arg(args, "targets");
    if targets.is_empty() {
        return Ok(ToolExecutionOutcome::err(
            "missing required non-empty array 'targets'",
        ));
    }
    if targets.len() > 50 {
        return Ok(ToolExecutionOutcome::err("targets exceeds maximum of 50"));
    }
    let include_neighbors = args
        .get("include_neighbors")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let compact = args
        .get("compact")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);

    let ctx = resolve_context(project_root)?;
    let reader = match open_overlay_or_err(&ctx.paths)? {
        Ok(r) => r,
        Err(outcome) => return Ok(outcome),
    };
    let hits = reader.locate_enclosing_symbols(
        &ctx.identity.worktree_root,
        &targets,
        include_neighbors,
    )?;
    let compact_lines: Vec<String> = hits.iter().map(|h| h.compact_ref.clone()).collect();
    if compact {
        Ok(ToolExecutionOutcome::ok(json!({
            "count": compact_lines.len(),
            "compact_lines": compact_lines,
        })))
    } else {
        Ok(ToolExecutionOutcome::ok(json!({
            "count": hits.len(),
            "hits": hits,
            "compact_lines": compact_lines,
        })))
    }
}

fn handle_pg_analyze(project_root: &Path, args: &Value) -> Result<ToolExecutionOutcome, McpError> {
    let mode = args
        .get("mode")
        .and_then(|v| v.as_str())
        .unwrap_or("full");
    let resolution = args
        .get("resolution")
        .and_then(|v| v.as_f64())
        .unwrap_or(1.0)
        .clamp(0.1, 5.0);
    let top = args
        .get("top")
        .and_then(|v| v.as_u64())
        .unwrap_or(15)
        .clamp(1, 50) as usize;
    let min_degree = args
        .get("min_degree")
        .and_then(|v| v.as_u64())
        .map(|v| v.max(1) as usize);

    let ctx = resolve_context(project_root)?;
    let reader = match open_overlay_or_err(&ctx.paths)? {
        Ok(r) => r,
        Err(outcome) => return Ok(outcome),
    };

    if mode == "compare" {
        let other_reader =
            if let Some(other_str) = args.get("other_worktree_root").and_then(|v| v.as_str()) {
                let other_root = Path::new(other_str);
                if !other_root.is_dir() {
                    return Ok(ToolExecutionOutcome::err(format!(
                        "other_worktree_root is not a directory: {other_str}"
                    )));
                }
                let other_ctx = resolve_context_inner(other_root, false)?;
                if other_ctx.identity.repo_id != ctx.identity.repo_id
                    || other_ctx.identity.git_common_dir != ctx.identity.git_common_dir
                {
                    return Err(McpError::Core(pg_core::CoreError::PathEscape(format!(
                        "cross-repo compare rejected: {} belongs to repo {} (expected {})",
                        redact_secrets_and_paths(other_str),
                        other_ctx.identity.repo_id,
                        ctx.identity.repo_id
                    ))));
                }
                match open_overlay_or_err(&other_ctx.paths)? {
                    Ok(r) => r,
                    Err(outcome) => return Ok(outcome),
                }
            } else {
                OverlayReader::open_dbs(&ctx.paths.base_db_path, None)?
            };
        let diff = compare_overlays(&other_reader, &reader)?;
        return Ok(ToolExecutionOutcome::ok(json!({
            "mode": "compare",
            "is_empty": diff.is_empty(),
            "added_nodes": diff.added_nodes,
            "removed_nodes": diff.removed_nodes,
            "modified_nodes": diff.modified_nodes,
            "added_edges": diff.added_edges,
            "removed_edges": diff.removed_edges,
        })));
    }

    let cfg = LeidenConfig {
        resolution,
        max_iterations: 20,
        include_files: false,
        min_god_degree: min_degree,
        max_god_nodes: top,
    };
    let report = analyze_overlay_with_repo(&reader, Some(&ctx.identity.worktree_root), &cfg)?;

    let communities = if mode == "god_nodes" {
        Vec::new()
    } else {
        report.communities.into_iter().take(top).collect()
    };
    let god_nodes = if mode == "communities" {
        Vec::new()
    } else {
        report.god_nodes
    };

    Ok(ToolExecutionOutcome::ok(json!({
        "mode": mode,
        "modularity_q": report.modularity_q,
        "community_count": report.community_count,
        "edge_confidence_counts": report.edge_confidence_counts,
        "communities": communities,
        "god_nodes": god_nodes,
    })))
}

fn handle_pg_ingest(project_root: &Path, args: &Value) -> Result<ToolExecutionOutcome, McpError> {
    let ctx = resolve_context(project_root)?;
    let report = run_ingest(&ctx.identity, &ctx.paths, args)?;
    Ok(ToolExecutionOutcome::ok(json!(report)))
}
