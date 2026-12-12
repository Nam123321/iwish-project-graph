//! Deterministic, byte-identical Canonical Graph JSON IR v1, Mermaid, and DOT exporters.

use crate::CliError;
use pg_core::{RepoIdentity, StoragePaths};
use pg_store::GraphReader;
use pg_worktree::{OverlayAnnotation, OverlayEdge, OverlayNode, OverlayReader};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fmt::Write as _;

/// Default node cap for `Canonical Graph JSON IR v1` slices.
pub const DEFAULT_EXPORT_NODE_LIMIT: usize = 150;

/// Supported graph export formats.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportFormat {
    Json,
    Mermaid,
    Dot,
}

impl ExportFormat {
    pub fn parse(raw: &str) -> Result<Self, CliError> {
        match raw.to_ascii_lowercase().as_str() {
            "json" => Ok(Self::Json),
            "mermaid" | "mmd" => Ok(Self::Mermaid),
            "dot" | "graphviz" => Ok(Self::Dot),
            other => Err(CliError::InvalidArgs(format!(
                "unsupported export format '{other}' (expected json, mermaid, or dot)"
            ))),
        }
    }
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
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct IrEdge {
    pub source: String,
    pub target: String,
    #[serde(rename = "type")]
    pub edge_type: String,
    pub provenance: String,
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
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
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
}

fn infer_layer_hint(node: &OverlayNode) -> &'static str {
    let fp = node.file_path.to_ascii_lowercase();
    if node.label == "Route"
        || fp.contains("/api/")
        || fp.contains("/routes/")
        || fp.contains("routes.")
        || fp.contains("router.")
        || fp.contains("handler")
    {
        "api"
    } else if node.label == "Table"
        || fp.contains("/db/")
        || fp.contains("/store/")
        || fp.contains("/models/")
        || fp.ends_with(".sql")
        || fp.ends_with(".prisma")
    {
        "data"
    } else if node.label == "ADR"
        || node.label == "Section"
        || fp.ends_with(".md")
        || fp.starts_with("specs/")
        || fp.starts_with("docs/")
    {
        "docs"
    } else if fp.contains("/test")
        || fp.contains("tests/")
        || fp.contains("_test.")
        || fp.contains(".test.")
        || fp.contains(".spec.")
    {
        "test"
    } else if fp.contains("/ui/")
        || fp.contains("/components/")
        || fp.ends_with(".tsx")
        || fp.ends_with(".jsx")
        || fp.ends_with(".vue")
        || fp.ends_with(".svelte")
    {
        "ui"
    } else if fp.contains("/service/") || fp.contains("/services/") {
        "service"
    } else {
        "core"
    }
}

fn extract_provenance(edge: &OverlayEdge) -> String {
    if let Ok(val) = serde_json::from_str::<serde_json::Value>(&edge.props_json) {
        if let Some(p) = val.get("provenance").and_then(|v| v.as_str()) {
            if !p.trim().is_empty() {
                return p.to_string();
            }
        }
    }
    if edge.edge_type == "CONTAINS" {
        "ast_containment".to_string()
    } else {
        "static_ast".to_string()
    }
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
            let layer_hint = infer_layer_hint(&n).to_string();
            IrNode {
                id: n.qualified_name,
                label: n.label,
                layer_hint,
                file: n.file_path,
                line: n.start_line,
                in_delta: n.in_delta,
            }
        })
        .collect();
    nodes.sort_by(|a, b| a.id.cmp(&b.id));

    let selected_ids: BTreeSet<&str> = nodes.iter().map(|n| n.id.as_str()).collect();
    let selected_files: BTreeSet<&str> = nodes.iter().map(|n| n.file.as_str()).collect();

    let mut edges: Vec<IrEdge> = overlay
        .list_all_edges()?
        .into_iter()
        .filter(|e| {
            selected_ids.contains(e.source_qn.as_str())
                && selected_ids.contains(e.target_qn.as_str())
        })
        .map(|e| {
            let provenance = extract_provenance(&e);
            IrEdge {
                source: e.source_qn,
                target: e.target_qn,
                edge_type: e.edge_type,
                provenance,
            }
        })
        .collect();
    edges.sort_by(|a, b| {
        (&a.source, &a.target, &a.edge_type, &a.provenance).cmp(&(
            &b.source,
            &b.target,
            &b.edge_type,
            &b.provenance,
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
