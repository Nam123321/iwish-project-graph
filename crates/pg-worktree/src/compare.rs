use crate::overlay::{OverlayEdge, OverlayNode, OverlayReader};
use crate::WorktreeError;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

/// Semantic difference for a symbol present in both overlays with altered metadata or signature.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ModifiedNode {
    pub qualified_name: String,
    pub old_label: String,
    pub new_label: String,
    pub old_file_path: String,
    pub new_file_path: String,
    pub old_signature: Option<String>,
    pub new_signature: Option<String>,
    pub old_props_json: String,
    pub new_props_json: String,
}

/// Deterministic repo-relative graph diff between two [`OverlayReader`] instances (`A -> B`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct GraphDiff {
    pub added_nodes: Vec<OverlayNode>,
    pub removed_nodes: Vec<OverlayNode>,
    pub modified_nodes: Vec<ModifiedNode>,
    pub added_edges: Vec<OverlayEdge>,
    pub removed_edges: Vec<OverlayEdge>,
}

impl GraphDiff {
    /// Returns `true` when both overlays have identical repo-relative nodes, signatures, and edges.
    pub fn is_empty(&self) -> bool {
        self.added_nodes.is_empty()
            && self.removed_nodes.is_empty()
            && self.modified_nodes.is_empty()
            && self.added_edges.is_empty()
            && self.removed_edges.is_empty()
    }
}

fn parse_canonical_props(raw: &str) -> (Option<Value>, Option<String>) {
    let trimmed = raw.trim();
    let val = if trimmed.is_empty() {
        serde_json::from_str::<Value>("{}").ok()
    } else {
        serde_json::from_str::<Value>(trimmed).ok()
    };
    let sig = val
        .as_ref()
        .and_then(|v| v.get("signature"))
        .and_then(|s| s.as_str())
        .map(ToString::to_string);
    (val, sig)
}

fn props_semantically_equal(raw_a: &str, val_a: &Option<Value>, raw_b: &str, val_b: &Option<Value>) -> bool {
    match (val_a, val_b) {
        (Some(a), Some(b)) => a == b,
        _ => raw_a.trim() == raw_b.trim(),
    }
}

type EdgeKey = (String, String, String, String, Option<String>);

fn edge_key(edge: &OverlayEdge) -> EdgeKey {
    (
        edge.source_qn.clone(),
        edge.target_qn.clone(),
        edge.edge_type.clone(),
        edge.local_name.clone(),
        edge.url_path.clone(),
    )
}

/// Compares two worktree overlays (`reader_a -> reader_b`) strictly by repo-relative
/// `qualified_name`, semantic signatures/properties, and edges (`0` checkout-path churn).
pub fn compare_overlays(
    reader_a: &OverlayReader,
    reader_b: &OverlayReader,
) -> Result<GraphDiff, WorktreeError> {
    let nodes_a: BTreeMap<String, OverlayNode> = reader_a
        .list_all_nodes()?
        .into_iter()
        .map(|n| (n.qualified_name.clone(), n))
        .collect();
    let nodes_b: BTreeMap<String, OverlayNode> = reader_b
        .list_all_nodes()?
        .into_iter()
        .map(|n| (n.qualified_name.clone(), n))
        .collect();

    let mut added_nodes = Vec::new();
    let mut removed_nodes = Vec::new();
    let mut modified_nodes = Vec::new();

    for (qn, node_b) in &nodes_b {
        match nodes_a.get(qn) {
            None => added_nodes.push(node_b.clone()),
            Some(node_a) => {
                let (val_a, sig_a) = parse_canonical_props(&node_a.props_json);
                let (val_b, sig_b) = parse_canonical_props(&node_b.props_json);
                let changed = node_a.label != node_b.label
                    || node_a.name != node_b.name
                    || node_a.file_path != node_b.file_path
                    || sig_a != sig_b
                    || !props_semantically_equal(
                        &node_a.props_json,
                        &val_a,
                        &node_b.props_json,
                        &val_b,
                    );
                if changed {
                    modified_nodes.push(ModifiedNode {
                        qualified_name: qn.clone(),
                        old_label: node_a.label.clone(),
                        new_label: node_b.label.clone(),
                        old_file_path: node_a.file_path.clone(),
                        new_file_path: node_b.file_path.clone(),
                        old_signature: sig_a,
                        new_signature: sig_b,
                        old_props_json: node_a.props_json.clone(),
                        new_props_json: node_b.props_json.clone(),
                    });
                }
            }
        }
    }

    for (qn, node_a) in &nodes_a {
        if !nodes_b.contains_key(qn) {
            removed_nodes.push(node_a.clone());
        }
    }

    let edges_a: BTreeMap<EdgeKey, OverlayEdge> = reader_a
        .list_all_edges()?
        .into_iter()
        .map(|e| (edge_key(&e), e))
        .collect();
    let edges_b: BTreeMap<EdgeKey, OverlayEdge> = reader_b
        .list_all_edges()?
        .into_iter()
        .map(|e| (edge_key(&e), e))
        .collect();

    let mut added_edges = Vec::new();
    let mut removed_edges = Vec::new();

    for (k, edge_b) in &edges_b {
        if !edges_a.contains_key(k) {
            added_edges.push(edge_b.clone());
        }
    }
    for (k, edge_a) in &edges_a {
        if !edges_b.contains_key(k) {
            removed_edges.push(edge_a.clone());
        }
    }

    Ok(GraphDiff {
        added_nodes,
        removed_nodes,
        modified_nodes,
        added_edges,
        removed_edges,
    })
}
