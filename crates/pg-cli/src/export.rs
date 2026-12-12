//! Deterministic, byte-identical Canonical Graph JSON IR v1, Mermaid, DOT, KPI summary, and HTML exporters.

use crate::CliError;
use pg_core::{RepoIdentity, StoragePaths};
use pg_store::{classify_edge_props, extract_provenance_from_props, GraphReader};
use pg_vault::{
    evaluate_freshness, list_pattern_entries, truncate_chars, FreshnessStatus, VaultPatternKind,
};
use pg_worktree::{
    analyze_graph_with_churn, classify_layer_hint, compute_git_file_churn, CommunitySummary,
    GodNodeSummary, LeidenConfig, OverlayAnnotation, OverlayEdge, OverlayNode, OverlayReader,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fmt::Write as _;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

static KPI_TMP_SEQ: AtomicU64 = AtomicU64::new(0);

/// Default node cap for `Canonical Graph JSON IR v1` slices.
pub const DEFAULT_EXPORT_NODE_LIMIT: usize = 150;

/// Supported graph export formats.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportFormat {
    Json,
    Mermaid,
    Dot,
    Html,
    MarkdownVault,
}

impl ExportFormat {
    pub fn parse(raw: &str) -> Result<Self, CliError> {
        match raw.to_ascii_lowercase().as_str() {
            "json" => Ok(Self::Json),
            "mermaid" | "mmd" => Ok(Self::Mermaid),
            "dot" | "graphviz" => Ok(Self::Dot),
            "html" | "htm" => Ok(Self::Html),
            "markdown-vault" | "md-vault" | "markdown" => Ok(Self::MarkdownVault),
            other => Err(CliError::InvalidArgs(format!(
                "unsupported export format '{other}' (expected json, mermaid, dot, html, or markdown-vault)"
            ))),
        }
    }
}

/// Compact checkpoint descriptor included in `< 30ms` KPI summaries.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RecentCheckpointSummary {
    pub id: String,
    pub harness_id: String,
    pub goal: String,
    pub updated_at: String,
    pub git_sha: String,
}

/// Lightweight KPI summary consumed by Console KPI strips (`status --json` / `export --format json --summary`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct GraphKpiSummary {
    pub summary: bool,
    pub indexed: bool,
    pub repo_id: String,
    pub git_sha: String,
    pub worktree_id: String,
    pub nodes_count: usize,
    pub edges_count: usize,
    pub clusters_count: usize,
    pub god_nodes_count: usize,
    pub stale_artifacts_count: usize,
    pub recent_checkpoints: Vec<RecentCheckpointSummary>,
    pub elapsed_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct IrStaleness {
    pub changed_on_disk: bool,
    pub stale_files_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct IrCoverage {
    pub indexed_files: usize,
    pub parse_partial: usize,
    pub skipped: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct IrNode {
    pub id: String,
    pub label: String,
    pub layer_hint: String,
    pub file: String,
    pub line: i64,
    pub in_delta: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub community_id: Option<String>,
    #[serde(default)]
    pub is_god_node: bool,
    #[serde(default)]
    pub degree: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct IrEdge {
    pub source: String,
    pub target: String,
    #[serde(rename = "type")]
    pub edge_type: String,
    pub provenance: String,
    pub confidence: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct IrAnnotation {
    pub namespace: String,
    pub key: String,
    pub file: String,
    pub line: i64,
    pub target_qn: Option<String>,
}

/// Canonical Graph JSON IR v1 matching `specs/DATA_AND_API.md`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CanonicalGraphIr {
    pub schema_version: String,
    pub repo_id: String,
    pub base_sha: String,
    pub worktree_id: String,
    pub staleness: IrStaleness,
    pub coverage: IrCoverage,
    pub nodes: Vec<IrNode>,
    pub edges: Vec<IrEdge>,
    pub annotations: Vec<IrAnnotation>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub communities: Vec<CommunitySummary>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub god_nodes: Vec<GodNodeSummary>,
}

fn extract_provenance(edge: &OverlayEdge) -> String {
    extract_provenance_from_props(&edge.edge_type, &edge.props_json)
}

fn read_file_hashes(
    reader: &GraphReader,
) -> Result<Vec<String>, CliError> {
    let mut stmt = reader
        .connection()
        .prepare("SELECT rel_path FROM file_hashes")
        .map_err(pg_store::StoreError::Sqlite)?;
    let rows = stmt
        .query_map([], |r| r.get::<_, String>(0))
        .map_err(pg_store::StoreError::Sqlite)?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row.map_err(pg_store::StoreError::Sqlite)?);
    }
    Ok(out)
}

fn read_coverage_rows(
    reader: &GraphReader,
) -> Result<Vec<(String, String)>, CliError> {
    let mut stmt = reader
        .connection()
        .prepare("SELECT rel_path, kind FROM index_coverage")
        .map_err(pg_store::StoreError::Sqlite)?;
    let rows = stmt
        .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))
        .map_err(pg_store::StoreError::Sqlite)?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row.map_err(pg_store::StoreError::Sqlite)?);
    }
    Ok(out)
}

fn compute_coverage(paths: &StoragePaths, tombstones: &std::collections::HashSet<String>) -> Result<IrCoverage, CliError> {
    let base = GraphReader::open_immutable_readonly(&paths.base_db_path)?;
    let delta = if paths.delta_db_path.is_file() {
        Some(GraphReader::open_immutable_readonly(&paths.delta_db_path)?)
    } else {
        None
    };

    let mut files: BTreeSet<String> = BTreeSet::new();
    for rel in read_file_hashes(&base)? {
        if !tombstones.contains(&rel) {
            files.insert(rel);
        }
    }
    if let Some(ref d) = delta {
        for rel in read_file_hashes(d)? {
            files.insert(rel);
        }
    }

    let mut cov: BTreeSet<(String, String)> = BTreeSet::new();
    for (rel, kind) in read_coverage_rows(&base)? {
        if !tombstones.contains(&rel) {
            cov.insert((rel, kind));
        }
    }
    if let Some(ref d) = delta {
        for pair in read_coverage_rows(d)? {
            cov.insert(pair);
        }
    }

    let mut parse_partial = 0usize;
    let mut skipped = 0usize;
    for (_, kind) in cov {
        if kind == "parse_partial" {
            parse_partial += 1;
        } else {
            skipped += 1;
        }
    }

    Ok(IrCoverage {
        indexed_files: files.len(),
        parse_partial,
        skipped,
    })
}

/// Resolves a user-supplied symbol name or qualified_name to a canonical node QN.
pub fn resolve_symbol_qn(overlay: &OverlayReader, symbol: &str) -> Result<String, CliError> {
    if let Some(node) = overlay.get_node_by_qn(symbol)? {
        return Ok(node.qualified_name);
    }
    let hits = overlay.search_nodes(symbol, 10)?;
    if let Some(exact_name) = hits.iter().find(|h| h.name == symbol) {
        return Ok(exact_name.qualified_name.clone());
    }
    if let Some(first) = hits.first() {
        return Ok(first.qualified_name.clone());
    }
    Err(CliError::InvalidArgs(format!(
        "symbol not found in graph: {symbol}"
    )))
}

fn select_entry_neighborhood(
    overlay: &OverlayReader,
    entry_qn: &str,
    cap: usize,
) -> Result<BTreeSet<String>, CliError> {
    let mut selected = BTreeSet::new();
    let mut queue = VecDeque::new();
    selected.insert(entry_qn.to_string());
    queue.push_back(entry_qn.to_string());

    while let Some(cur) = queue.pop_front() {
        if selected.len() >= cap {
            break;
        }
        let mut neighbors = BTreeSet::new();
        for hit in overlay.get_neighbors(&cur, None, true)? {
            neighbors.insert(hit.target_qn);
        }
        for hit in overlay.get_neighbors(&cur, None, false)? {
            neighbors.insert(hit.source_qn);
        }
        for next in neighbors {
            if selected.len() >= cap {
                break;
            }
            if selected.insert(next.clone()) {
                queue.push_back(next);
            }
        }
    }

    Ok(selected)
}

/// Builds a deterministic `CanonicalGraphIr` slice over the active Base+Delta overlay.
pub fn build_canonical_ir(
    identity: &RepoIdentity,
    base_sha: &str,
    paths: &StoragePaths,
    limit: Option<usize>,
    entry: Option<&str>,
) -> Result<CanonicalGraphIr, CliError> {
    let overlay = OverlayReader::open(paths)?;
    let staleness = overlay.check_staleness(&identity.worktree_root)?;
    let coverage = compute_coverage(paths, overlay.tombstones())?;
    let cap = limit.unwrap_or(DEFAULT_EXPORT_NODE_LIMIT).max(1);

    let all_nodes = overlay.list_all_nodes()?;
    let all_edges = overlay.list_all_edges()?;
    let file_churn = compute_git_file_churn(&identity.worktree_root, 200);
    let analytics = analyze_graph_with_churn(
        &all_nodes,
        &all_edges,
        &LeidenConfig::default(),
        &file_churn,
    );
    let god_set: BTreeSet<&str> = analytics
        .god_nodes
        .iter()
        .map(|g| g.qualified_name.as_str())
        .collect();

    let selected_nodes: Vec<OverlayNode> = if let Some(sym) = entry {
        let entry_qn = resolve_symbol_qn(&overlay, sym)?;
        let allowed = select_entry_neighborhood(&overlay, &entry_qn, cap)?;
        all_nodes
            .into_iter()
            .filter(|n| allowed.contains(&n.qualified_name))
            .collect()
    } else {
        all_nodes.into_iter().take(cap).collect()
    };

    let mut nodes: Vec<IrNode> = selected_nodes
        .into_iter()
        .map(|n| {
            let layer_hint = classify_layer_hint(&n.label, &n.file_path).to_string();
            let community_id = analytics.node_community.get(&n.qualified_name).cloned();
            let is_god_node = god_set.contains(n.qualified_name.as_str());
            let degree = analytics
                .node_degrees
                .get(&n.qualified_name)
                .copied()
                .unwrap_or(0);
            IrNode {
                id: n.qualified_name,
                label: n.label,
                layer_hint,
                file: n.file_path,
                line: n.start_line,
                in_delta: n.in_delta,
                community_id,
                is_god_node,
                degree,
            }
        })
        .collect();
    nodes.sort_by(|a, b| a.id.cmp(&b.id));

    let selected_ids: BTreeSet<&str> = nodes.iter().map(|n| n.id.as_str()).collect();
    let selected_files: BTreeSet<&str> = nodes.iter().map(|n| n.file.as_str()).collect();

    let mut edges: Vec<IrEdge> = all_edges
        .into_iter()
        .filter(|e| {
            selected_ids.contains(e.source_qn.as_str())
                && selected_ids.contains(e.target_qn.as_str())
        })
        .map(|e| {
            let provenance = extract_provenance(&e);
            let (conf, _) = classify_edge_props(&e.edge_type, &e.props_json);
            IrEdge {
                source: e.source_qn,
                target: e.target_qn,
                edge_type: e.edge_type,
                provenance,
                confidence: conf.as_str().to_string(),
            }
        })
        .collect();
    edges.sort_by(|a, b| {
        (&a.source, &a.target, &a.edge_type, &a.provenance, &a.confidence).cmp(&(
            &b.source,
            &b.target,
            &b.edge_type,
            &b.provenance,
            &b.confidence,
        ))
    });
    edges.dedup();

    let raw_anns: Vec<OverlayAnnotation> = overlay.list_annotations(None)?;
    let mut annotations: Vec<IrAnnotation> = raw_anns
        .into_iter()
        .filter(|a| {
            if entry.is_some() {
                a.target_qn
                    .as_deref()
                    .is_some_and(|qn| selected_ids.contains(qn))
                    || selected_files.contains(a.file_path.as_str())
            } else {
                true
            }
        })
        .map(|a| IrAnnotation {
            namespace: a.namespace,
            key: a.key,
            file: a.file_path,
            line: a.line,
            target_qn: a.target_qn,
        })
        .collect();
    annotations.sort_by(|a, b| {
        (&a.namespace, &a.key, &a.file, a.line, &a.target_qn).cmp(&(
            &b.namespace,
            &b.key,
            &b.file,
            b.line,
            &b.target_qn,
        ))
    });

    Ok(CanonicalGraphIr {
        schema_version: "1.0".to_string(),
        repo_id: identity.repo_id.clone(),
        base_sha: base_sha.to_string(),
        worktree_id: identity.worktree_id.clone(),
        staleness: IrStaleness {
            changed_on_disk: staleness.changed_on_disk,
            stale_files_count: staleness.stale_files_count,
        },
        coverage,
        nodes,
        edges,
        annotations,
        communities: analytics.communities,
        god_nodes: analytics.god_nodes,
    })
}

/// Renders `CanonicalGraphIr` as deterministic pretty JSON.
pub fn render_ir_json(ir: &CanonicalGraphIr) -> Result<String, CliError> {
    Ok(serde_json::to_string_pretty(ir)?)
}

fn sanitize_mermaid_label(raw: &str) -> String {
    raw.chars()
        .map(|c| match c {
            '"' | '[' | ']' | '(' | ')' | '{' | '}' | '|' | '<' | '>' | '\n' | '\r' => ' ',
            _ => c,
        })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn sanitize_mermaid_edge_label(raw: &str) -> String {
    let cleaned: String = raw
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
        .collect();
    if cleaned.is_empty() {
        "EDGE".to_string()
    } else {
        cleaned
    }
}

/// Renders `CanonicalGraphIr` as deterministic Mermaid `flowchart LR`.
pub fn render_mermaid(ir: &CanonicalGraphIr) -> String {
    let mut out = String::from("flowchart LR\n");
    let mut id_map: BTreeMap<&str, String> = BTreeMap::new();

    for (idx, node) in ir.nodes.iter().enumerate() {
        let mmd_id = format!("n{idx}");
        let short_name = node.id.rsplit('.').next().unwrap_or(&node.id);
        let label = sanitize_mermaid_label(&format!(
            "{}: {} ({}:{})",
            node.label, short_name, node.file, node.line
        ));
        let _ = writeln!(&mut out, "  {mmd_id}[\"{label}\"]");
        id_map.insert(node.id.as_str(), mmd_id);
    }

    for edge in &ir.edges {
        if let (Some(src), Some(tgt)) = (
            id_map.get(edge.source.as_str()),
            id_map.get(edge.target.as_str()),
        ) {
            let et = sanitize_mermaid_edge_label(&edge.edge_type);
            let _ = writeln!(&mut out, "  {src} -->|{et}| {tgt}");
        }
    }

    out
}

fn escape_dot_str(raw: &str) -> String {
    raw.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "")
}

/// Renders `CanonicalGraphIr` as deterministic Graphviz `digraph project_graph`.
pub fn render_dot(ir: &CanonicalGraphIr) -> String {
    let mut out = String::from("digraph project_graph {\n  rankdir=LR;\n");

    for node in &ir.nodes {
        let id = escape_dot_str(&node.id);
        let short_name = node.id.rsplit('.').next().unwrap_or(&node.id);
        let label = escape_dot_str(&format!(
            "{}: {}\\n{}:{}",
            node.label, short_name, node.file, node.line
        ));
        let _ = writeln!(&mut out, "  \"{id}\" [label=\"{label}\"];");
    }

    for edge in &ir.edges {
        let src = escape_dot_str(&edge.source);
        let tgt = escape_dot_str(&edge.target);
        let et = escape_dot_str(&edge.edge_type);
        let _ = writeln!(&mut out, "  \"{src}\" -> \"{tgt}\" [label=\"{et}\"];");
    }

    out.push_str("}\n");
    out
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
struct KpiCacheStamp {
    base_len: u64,
    base_mtime_ns: u128,
    base_wal_len: u64,
    base_wal_mtime_ns: u128,
    delta_len: u64,
    delta_mtime_ns: u128,
    delta_wal_len: u64,
    delta_wal_mtime_ns: u128,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
struct KpiCacheEntry {
    stamp: KpiCacheStamp,
    nodes_count: usize,
    edges_count: usize,
    clusters_count: usize,
    god_nodes_count: usize,
}

fn stamp_optional_file(path: Option<&std::path::Path>) -> (u64, u128) {
    let Some(p) = path else {
        return (0, 0);
    };
    let Ok(meta) = std::fs::metadata(p) else {
        return (0, 0);
    };
    let mtime_ns = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    (meta.len(), mtime_ns)
}

fn compute_kpi_stamp(
    base_opt: Option<&std::path::Path>,
    delta_opt: Option<&std::path::Path>,
) -> KpiCacheStamp {
    let (base_len, base_mtime_ns) = stamp_optional_file(base_opt);
    let base_wal = base_opt.map(|p| std::path::PathBuf::from(format!("{}-wal", p.display())));
    let (base_wal_len, base_wal_mtime_ns) = stamp_optional_file(base_wal.as_deref());
    let (delta_len, delta_mtime_ns) = stamp_optional_file(delta_opt);
    let delta_wal = delta_opt.map(|p| std::path::PathBuf::from(format!("{}-wal", p.display())));
    let (delta_wal_len, delta_wal_mtime_ns) = stamp_optional_file(delta_wal.as_deref());
    KpiCacheStamp {
        base_len,
        base_mtime_ns,
        base_wal_len,
        base_wal_mtime_ns,
        delta_len,
        delta_mtime_ns,
        delta_wal_len,
        delta_wal_mtime_ns,
    }
}

/// Computes a fast `< 30ms`-target KPI summary using a worktree-scoped `kpi-cache-<wt>.json` fast-path.
pub fn build_kpi_summary(
    identity: &RepoIdentity,
    _base_sha: &str,
    paths: &StoragePaths,
    allow_cache_write: bool,
) -> Result<GraphKpiSummary, CliError> {
    let started = Instant::now();
    let base_opt = paths
        .base_db_path
        .is_file()
        .then_some(paths.base_db_path.as_path());
    let delta_opt = paths
        .delta_db_path
        .is_file()
        .then_some(paths.delta_db_path.as_path());

    let cache_path = paths
        .cache_root
        .join(format!("kpi-cache-{}.json", identity.worktree_id));

    let (indexed, nodes_count, edges_count, clusters_count, god_nodes_count) =
        if base_opt.is_some() {
            let live_stamp = compute_kpi_stamp(base_opt, delta_opt);
            let cached = std::fs::read(&cache_path)
                .ok()
                .and_then(|bytes| serde_json::from_slice::<KpiCacheEntry>(&bytes).ok())
                .filter(|entry| entry.stamp == live_stamp);

            if let Some(hit) = cached {
                (
                    true,
                    hit.nodes_count,
                    hit.edges_count,
                    hit.clusters_count,
                    hit.god_nodes_count,
                )
            } else {
                let overlay = OverlayReader::open(paths)?;
                let all_nodes = overlay.list_all_nodes()?;
                let all_edges = overlay.list_all_edges()?;
                let empty_churn = BTreeMap::new();
                let analytics = analyze_graph_with_churn(
                    &all_nodes,
                    &all_edges,
                    &LeidenConfig::default(),
                    &empty_churn,
                );
                let nc = all_nodes.len();
                let ec = all_edges.len();
                let cc = analytics.community_count;
                let gc = analytics.god_nodes.len();

                if allow_cache_write && std::fs::create_dir_all(&paths.cache_root).is_ok() {
                    let entry = KpiCacheEntry {
                        stamp: live_stamp,
                        nodes_count: nc,
                        edges_count: ec,
                        clusters_count: cc,
                        god_nodes_count: gc,
                    };
                    if let Ok(payload) = serde_json::to_vec(&entry) {
                        let seq = KPI_TMP_SEQ.fetch_add(1, Ordering::Relaxed);
                        let tmp_path = paths.cache_root.join(format!(
                            ".kpi-cache-{}.{}.{}.tmp",
                            identity.worktree_id,
                            std::process::id(),
                            seq
                        ));
                        if std::fs::write(&tmp_path, payload).is_ok()
                            && std::fs::rename(&tmp_path, &cache_path).is_err()
                        {
                            let _ = std::fs::remove_file(&tmp_path);
                        }
                    }
                }

                (true, nc, ec, cc, gc)
            }
        } else {
            (false, 0, 0, 0, 0)
        };

    let all_patterns = list_pattern_entries(&paths.vault_root, None)?;
    let superseded_ids: BTreeSet<String> = all_patterns
        .iter()
        .filter(|p| p.superseded_by.is_some() || p.status == "superseded")
        .map(|p| format!("{}:{}", p.kind.as_str(), p.id))
        .collect();

    let freshness = evaluate_freshness(
        &identity.worktree_root,
        &paths.vault_root,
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

    let recent_checkpoints = all_patterns
        .into_iter()
        .filter(|p| {
            p.kind == VaultPatternKind::Checkpoint
                && p.superseded_by.is_none()
                && p.status != "superseded"
        })
        .take(5)
        .map(|c| RecentCheckpointSummary {
            id: c.id,
            harness_id: c.harness_id,
            goal: truncate_chars(&c.title, 120),
            updated_at: c.updated_at,
            git_sha: c.git_sha,
        })
        .collect();

    Ok(GraphKpiSummary {
        summary: true,
        indexed,
        repo_id: identity.repo_id.clone(),
        git_sha: identity.head_sha.clone(),
        worktree_id: identity.worktree_id.clone(),
        nodes_count,
        edges_count,
        clusters_count,
        god_nodes_count,
        stale_artifacts_count,
        recent_checkpoints,
        elapsed_ms: started.elapsed().as_millis() as u64,
    })
}

/// Serializes `GraphKpiSummary` as formatted JSON.
pub fn render_kpi_summary_json(summary: &GraphKpiSummary) -> Result<String, CliError> {
    Ok(serde_json::to_string_pretty(summary)?)
}
