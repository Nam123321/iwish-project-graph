//! Deterministic single-file offline & live local 3-Tab HTML workbench exporter
//! (`export --format html` & `project-graph ui`).
//!
//! Security & Multi-Mode Architecture invariants:
//! - Zero external CDNs or network deps: pure unified 2D Force / Circle Pack / 3D Galaxy
//!   High-DPI Canvas renderer embedded cleanly via compile-time `include_str!`.
//! - Offline mode enforces `connect-src 'none'`; Live mode (`project-graph ui`) relaxes ONLY
//!   `connect-src 'self'` with per-session CSRF token validation.
//! - Embedded JSON payloads escape `<`, `>`, `&`, `\u2028`, and `\u2029`.
//! - Application script `#pg-app` builds DOM nodes exclusively via `document.createElement` +
//!   `.textContent` (zero raw HTML injection sinks, zero external URLs).

use crate::export::{
    build_canonical_ir, build_kpi_summary, CanonicalGraphIr, GraphKpiSummary, IrCoverage, IrEdge,
    IrNode, IrStaleness,
};
use crate::CliError;
use pg_core::{redact_secrets_and_paths, RepoIdentity, StoragePaths};
use pg_store::{classify_edge_props, extract_provenance_from_props};
use pg_vault::{
    evaluate_freshness, list_pattern_entries, list_session_capsules, read_artifact_bridge,
    read_handoff_queue, read_timeline, read_vault_routing_index, scrub_and_cap_text,
    ArtifactBridgeRecord, CodeRefSnapshot, FreshnessReport, HandoffRecord, SessionCapsule,
    TimelineEvent, VaultPatternEntry, VaultPatternKind,
};
use pg_worktree::{
    analyze_graph_with_churn, classify_layer_hint, compute_git_file_churn, is_trivial_god_symbol,
    CommunitySummary, GodNodeSummary, GraphAnalyticsReport, LeidenConfig, OverlayEdge,
    OverlayNode, OverlayReader,
};
pub use pg_worktree::is_harness_meta_path;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

/// Schema version for v4 embedded HTML workbench bundles.
pub const HTML_WORKBENCH_SCHEMA_VERSION: &str = "4.0";

/// Maximum scrubbed characters of Markdown note body serialized into HTML bundles.
pub const MAX_HTML_VAULT_BODY_CHARS: usize = 8192;

const WORKBENCH_TEMPLATE: &str = include_str!("../assets/workbench.html");

/// Aggregated community node for L0 Architecture Galaxy view.
#[derive(Debug, Clone, Serialize)]
pub struct WorkbenchCommunityNode {
    pub id: String,
    pub label: String,
    pub member_count: usize,
    pub internal_edges: usize,
    pub external_edges: usize,
    pub cohesion: f64,
    pub god_count: usize,
    pub delta_count: usize,
    pub top_members: Vec<String>,
}

/// Aggregated inter-community edge for L0 Architecture Galaxy view.
#[derive(Debug, Clone, Serialize)]
pub struct WorkbenchCommunityLink {
    pub source: String,
    pub target: String,
    pub weight: usize,
    pub extracted_count: usize,
    pub inferred_count: usize,
    pub confidence: String,
    pub edge_type: String,
}

/// Cross-community architectural bridge edge connecting distinct Leiden subsystems.
#[derive(Debug, Clone, Serialize)]
pub struct WorkbenchBridgeEdge {
    pub source: String,
    pub target: String,
    pub source_community: String,
    pub target_community: String,
    pub edge_type: String,
    pub confidence: String,
    pub why: String,
}

/// Multi-resolution UI projection keeping `CanonicalGraphIr` untouched for agents while giving
/// human explorers 2D Force / Circle Pack / 3D Galaxy navigation.
#[derive(Debug, Clone, Default, Serialize)]
pub struct WorkbenchGraphView {
    pub l0_communities: Vec<WorkbenchCommunityNode>,
    pub l0_links: Vec<WorkbenchCommunityLink>,
    pub god_nodes_clean: Vec<GodNodeSummary>,
    pub focus_nodes: Vec<IrNode>,
    pub focus_links: Vec<IrEdge>,
    pub node_corpus_kind: BTreeMap<String, String>,
    pub surprising_bridges: Vec<WorkbenchBridgeEdge>,
}

/// Scrubbed Vault Pattern payload for Tab 3 (`3. Vault`) including full Markdown body.
#[derive(Debug, Clone, Serialize)]
pub struct WorkbenchVaultPattern {
    pub id: String,
    pub kind: VaultPatternKind,
    pub title: String,
    pub harness_id: String,
    pub session_id: String,
    pub repo_id: String,
    pub git_sha: String,
    pub branch: String,
    pub worktree_id: String,
    pub status: String,
    pub valid_from_sha: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub valid_to_sha: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub superseded_by: Option<String>,
    pub tags: Vec<String>,
    pub touched_files: Vec<String>,
    pub touched_symbols: Vec<String>,
    pub code_refs: Vec<CodeRefSnapshot>,
    pub native_artifact_refs: Vec<String>,
    pub updated_at: String,
    pub summary: String,
    pub body_md: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub portable_path: Option<String>,
}

/// Scrubbed portable SessionCapsule payload for Tab 3 (`3. Vault`) Context Picker.
#[derive(Debug, Clone, Serialize)]
pub struct WorkbenchSessionCapsule {
    pub session_id: String,
    pub harness_id: String,
    pub title: String,
    pub summary: String,
    pub body_md: String,
    pub repo_id: String,
    pub git_sha: String,
    pub branch: String,
    pub worktree_id: String,
    pub valid_from_sha: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub superseded_by: Option<String>,
    pub tags: Vec<String>,
    pub touched_files: Vec<String>,
    pub touched_symbols: Vec<String>,
    pub code_refs: Vec<CodeRefSnapshot>,
    pub status: String,
    pub freshness: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub portable_path: Option<String>,
    pub updated_at: String,
}

impl WorkbenchSessionCapsule {
    fn from_capsule(
        c: SessionCapsule,
        freshness: String,
        portable_path: Option<String>,
    ) -> Self {
        let title = if c.summary.trim().is_empty() {
            format!("{}/{}", c.harness_id, c.session_id)
        } else {
            c.summary
                .lines()
                .map(str::trim)
                .find(|l| !l.is_empty())
                .unwrap_or(&c.session_id)
                .to_string()
        };
        let status = if c.superseded_by.is_some() {
            "superseded".to_string()
        } else {
            "active".to_string()
        };
        let redact_list = |xs: Vec<String>| -> Vec<String> {
            xs.into_iter().map(|s| redact_secrets_and_paths(&s)).collect()
        };
        let redacted_refs = c
            .code_refs
            .into_iter()
            .map(|r| CodeRefSnapshot {
                file_path: redact_secrets_and_paths(&r.file_path),
                symbol_qn: r.symbol_qn.map(|s| redact_secrets_and_paths(&s)),
                file_sha256: r.file_sha256,
            })
            .collect();
        Self {
            session_id: c.session_id,
            harness_id: c.harness_id,
            title: scrub_and_cap_text(&title, 180),
            summary: scrub_and_cap_text(&c.summary, 400),
            body_md: scrub_and_cap_text(&c.body, MAX_HTML_VAULT_BODY_CHARS),
            repo_id: redact_secrets_and_paths(&c.repo_id),
            git_sha: redact_secrets_and_paths(&c.git_sha),
            branch: redact_secrets_and_paths(&c.branch),
            worktree_id: redact_secrets_and_paths(&c.worktree_id),
            valid_from_sha: redact_secrets_and_paths(&c.valid_from_sha),
            superseded_by: c.superseded_by.map(|s| redact_secrets_and_paths(&s)),
            tags: redact_list(c.tags),
            touched_files: redact_list(c.touched_files),
            touched_symbols: redact_list(c.touched_symbols),
            code_refs: redacted_refs,
            status,
            freshness,
            portable_path,
            updated_at: redact_secrets_and_paths(&c.updated_at),
        }
    }
}

impl WorkbenchVaultPattern {
    fn from_entry(entry: VaultPatternEntry, portable_path: Option<String>) -> Self {
        let body_md = scrub_and_cap_text(&entry.body, MAX_HTML_VAULT_BODY_CHARS);
        Self {
            id: entry.id,
            kind: entry.kind,
            title: entry.title,
            harness_id: entry.harness_id,
            session_id: entry.session_id,
            repo_id: entry.repo_id,
            git_sha: entry.git_sha,
            branch: entry.branch,
            worktree_id: entry.worktree_id,
            status: entry.status,
            valid_from_sha: entry.valid_from_sha,
            valid_to_sha: entry.valid_to_sha,
            superseded_by: entry.superseded_by,
            tags: entry.tags,
            touched_files: entry.touched_files,
            touched_symbols: entry.touched_symbols,
            code_refs: entry.code_refs,
            native_artifact_refs: entry.native_artifact_refs,
            updated_at: entry.updated_at,
            summary: entry.summary,
            body_md,
            portable_path,
        }
    }
}

/// Complete deterministic bundle serialized into `#pg-workbench-data`.
#[derive(Debug, Clone, Serialize)]
pub struct HtmlWorkbenchBundle {
    pub schema_version: String,
    pub embed: bool,
    pub repo_id: String,
    pub git_sha: String,
    pub worktree_id: String,
    pub kpi: GraphKpiSummary,
    pub graph: CanonicalGraphIr,
    pub workbench_view: WorkbenchGraphView,
    pub timeline: Vec<TimelineEvent>,
    pub handoffs: Vec<HandoffRecord>,
    pub freshness: FreshnessReport,
    pub bridge_records: Vec<ArtifactBridgeRecord>,
    pub patterns: BTreeMap<String, Vec<WorkbenchVaultPattern>>,
    #[serde(default)]
    pub sessions: Vec<WorkbenchSessionCapsule>,
}

/// Classifies a repo-relative file path into `"code"`, `"docs"`, or `"meta"` for clean graph layering.
pub fn classify_corpus_kind(file_path: &str) -> &'static str {
    if file_path.is_empty() || is_harness_meta_path(file_path) {
        return "meta";
    }
    let ext = file_path
        .rsplit('.')
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    if matches!(
        ext.as_str(),
        "md" | "txt" | "rst" | "adoc" | "yaml" | "yml" | "toml" | "json" | "lock" | "ini"
    ) {
        "docs"
    } else {
        "code"
    }
}

fn top_level_dir(path: &str) -> &str {
    path.split('/').next().unwrap_or(path)
}

fn build_workbench_view(
    analytics: &GraphAnalyticsReport,
    all_nodes: &[OverlayNode],
    all_edges: &[OverlayEdge],
) -> WorkbenchGraphView {
    const MAX_L0_COMMUNITIES: usize = 36;
    const MAX_FOCUS_NODES: usize = 260;
    const MAX_BRIDGES: usize = 15;

    let mut node_kind_by_qn: BTreeMap<&str, &'static str> = BTreeMap::new();
    let mut node_file_by_qn: BTreeMap<&str, &str> = BTreeMap::new();
    let mut comm_has_code: BTreeMap<&str, bool> = BTreeMap::new();
    let mut comm_non_meta_members: BTreeMap<&str, usize> = BTreeMap::new();

    for n in all_nodes {
        let kind = classify_corpus_kind(&n.file_path);
        node_kind_by_qn.insert(n.qualified_name.as_str(), kind);
        node_file_by_qn.insert(n.qualified_name.as_str(), n.file_path.as_str());
        if let Some(cid) = analytics.node_community.get(&n.qualified_name) {
            if kind == "code" {
                comm_has_code.insert(cid.as_str(), true);
            }
            if kind != "meta" {
                *comm_non_meta_members.entry(cid.as_str()).or_insert(0) += 1;
            }
        }
    }

    let non_meta_non_trivial: Vec<GodNodeSummary> = analytics
        .god_nodes
        .iter()
        .filter(|g| !is_harness_meta_path(&g.file_path) && !is_trivial_god_symbol(&g.name, g.loc))
        .cloned()
        .collect();

    let pure_code_gods: Vec<GodNodeSummary> = non_meta_non_trivial
        .iter()
        .filter(|g| classify_corpus_kind(&g.file_path) == "code")
        .cloned()
        .collect();

    let god_nodes_clean = if !pure_code_gods.is_empty() {
        pure_code_gods
    } else if !non_meta_non_trivial.is_empty() {
        non_meta_non_trivial
    } else {
        analytics
            .god_nodes
            .iter()
            .filter(|g| !is_harness_meta_path(&g.file_path))
            .cloned()
            .collect()
    };

    let god_set: BTreeSet<&str> = god_nodes_clean
        .iter()
        .map(|g| g.qualified_name.as_str())
        .collect();

    let mut god_per_comm: BTreeMap<&str, usize> = BTreeMap::new();
    for g in &god_nodes_clean {
        *god_per_comm.entry(g.community_id.as_str()).or_insert(0) += 1;
    }

    let mut delta_per_comm: BTreeMap<&str, usize> = BTreeMap::new();
    for n in all_nodes {
        if n.in_delta {
            if let Some(cid) = analytics.node_community.get(&n.qualified_name) {
                *delta_per_comm.entry(cid.as_str()).or_insert(0) += 1;
            }
        }
    }

    let any_code_comm = comm_has_code.values().any(|&v| v);
    let any_non_meta_comm = comm_non_meta_members.values().any(|&v| v > 0);
    let mut comm_candidates: Vec<&CommunitySummary> = analytics
        .communities
        .iter()
        .filter(|c| {
            if any_code_comm {
                comm_has_code.get(c.id.as_str()).copied().unwrap_or(false)
                    || god_per_comm.get(c.id.as_str()).copied().unwrap_or(0) > 0
            } else if any_non_meta_comm {
                comm_non_meta_members
                    .get(c.id.as_str())
                    .copied()
                    .unwrap_or(0)
                    > 0
            } else {
                true
            }
        })
        .collect();

    if comm_candidates.is_empty() {
        comm_candidates = analytics.communities.iter().collect();
    }

    comm_candidates.sort_by(|a, b| {
        let ga = god_per_comm.get(a.id.as_str()).copied().unwrap_or(0);
        let gb = god_per_comm.get(b.id.as_str()).copied().unwrap_or(0);
        let conn_a = usize::from(a.external_edges > 0 || ga > 0);
        let conn_b = usize::from(b.external_edges > 0 || gb > 0);
        let sa = ga * 100 + a.external_edges * 4 + a.member_count;
        let sb = gb * 100 + b.external_edges * 4 + b.member_count;
        conn_b
            .cmp(&conn_a)
            .then_with(|| sb.cmp(&sa))
            .then_with(|| {
                b.cohesion
                    .partial_cmp(&a.cohesion)
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .then_with(|| a.id.cmp(&b.id))
    });

    let selected_comms: Vec<&CommunitySummary> =
        comm_candidates.into_iter().take(MAX_L0_COMMUNITIES).collect();
    let selected_comm_ids: BTreeSet<&str> = selected_comms.iter().map(|c| c.id.as_str()).collect();

    let l0_communities: Vec<WorkbenchCommunityNode> = selected_comms
        .into_iter()
        .map(|c| WorkbenchCommunityNode {
            id: c.id.clone(),
            label: c.label.clone(),
            member_count: c.member_count,
            internal_edges: c.internal_edges,
            external_edges: c.external_edges,
            cohesion: c.cohesion,
            god_count: god_per_comm.get(c.id.as_str()).copied().unwrap_or(0),
            delta_count: delta_per_comm.get(c.id.as_str()).copied().unwrap_or(0),
            top_members: c.top_members.clone(),
        })
        .collect();

    #[derive(Default)]
    struct CommEdgeAgg {
        extracted: usize,
        inferred: usize,
        edge_types: BTreeMap<String, usize>,
    }
    let mut comm_agg: BTreeMap<(String, String), CommEdgeAgg> = BTreeMap::new();
    for e in all_edges {
        if node_kind_by_qn.get(e.source_qn.as_str()).copied() == Some("meta")
            || node_kind_by_qn.get(e.target_qn.as_str()).copied() == Some("meta")
        {
            continue;
        }
        let Some(cs) = analytics.node_community.get(&e.source_qn) else {
            continue;
        };
        let Some(ct) = analytics.node_community.get(&e.target_qn) else {
            continue;
        };
        if cs == ct
            || !selected_comm_ids.contains(cs.as_str())
            || !selected_comm_ids.contains(ct.as_str())
        {
            continue;
        }
        let key = if cs <= ct {
            (cs.clone(), ct.clone())
        } else {
            (ct.clone(), cs.clone())
        };
        let entry = comm_agg.entry(key).or_default();
        let (conf, _) = classify_edge_props(&e.edge_type, &e.props_json);
        if conf.as_str() == "INFERRED" {
            entry.inferred += 1;
        } else {
            entry.extracted += 1;
        }
        *entry.edge_types.entry(e.edge_type.clone()).or_insert(0) += 1;
    }

    let mut l0_links: Vec<WorkbenchCommunityLink> = comm_agg
        .into_iter()
        .map(|((source, target), agg)| {
            let weight = agg.extracted + agg.inferred;
            let confidence = if agg.extracted > 0 {
                "EXTRACTED"
            } else {
                "INFERRED"
            }
            .to_string();
            let edge_type = agg
                .edge_types
                .into_iter()
                .max_by(|a, b| a.1.cmp(&b.1).then_with(|| b.0.cmp(&a.0)))
                .map(|(k, _)| k)
                .unwrap_or_else(|| "LINKS".to_string());
            WorkbenchCommunityLink {
                source,
                target,
                weight,
                extracted_count: agg.extracted,
                inferred_count: agg.inferred,
                confidence,
                edge_type,
            }
        })
        .collect();
    l0_links.sort_by(|a, b| {
        b.weight
            .cmp(&a.weight)
            .then_with(|| a.source.cmp(&b.source))
            .then_with(|| a.target.cmp(&b.target))
    });
    l0_links.truncate(160);

    let mut focus_qns: BTreeSet<String> = BTreeSet::new();
    for g in &god_nodes_clean {
        if focus_qns.len() < MAX_FOCUS_NODES {
            focus_qns.insert(g.qualified_name.clone());
        }
    }
    let mut delta_added = 0usize;
    for n in all_nodes {
        let kind = node_kind_by_qn
            .get(n.qualified_name.as_str())
            .copied()
            .unwrap_or("code");
        if n.in_delta
            && kind != "meta"
            && delta_added < 60
            && focus_qns.len() < MAX_FOCUS_NODES
            && focus_qns.insert(n.qualified_name.clone())
        {
            delta_added += 1;
        }
    }

    let top_god_seeds: BTreeSet<&str> = god_nodes_clean
        .iter()
        .take(12)
        .map(|g| g.qualified_name.as_str())
        .collect();
    for e in all_edges {
        if focus_qns.len() >= MAX_FOCUS_NODES {
            break;
        }
        let sk = node_kind_by_qn
            .get(e.source_qn.as_str())
            .copied()
            .unwrap_or("code");
        let tk = node_kind_by_qn
            .get(e.target_qn.as_str())
            .copied()
            .unwrap_or("code");
        if top_god_seeds.contains(e.source_qn.as_str()) && tk != "meta" {
            focus_qns.insert(e.target_qn.clone());
        } else if top_god_seeds.contains(e.target_qn.as_str()) && sk != "meta" {
            focus_qns.insert(e.source_qn.clone());
        }
    }

    let mut ranked_non_meta: Vec<&OverlayNode> = all_nodes
        .iter()
        .filter(|n| !is_harness_meta_path(&n.file_path))
        .collect();
    ranked_non_meta.sort_by(|a, b| {
        let ka = usize::from(classify_corpus_kind(&a.file_path) == "code");
        let kb = usize::from(classify_corpus_kind(&b.file_path) == "code");
        let da = analytics
            .node_degrees
            .get(&a.qualified_name)
            .copied()
            .unwrap_or(0);
        let db = analytics
            .node_degrees
            .get(&b.qualified_name)
            .copied()
            .unwrap_or(0);
        kb.cmp(&ka)
            .then_with(|| db.cmp(&da))
            .then_with(|| a.file_path.cmp(&b.file_path))
            .then_with(|| a.qualified_name.cmp(&b.qualified_name))
    });
    for n in ranked_non_meta {
        if focus_qns.len() >= MAX_FOCUS_NODES {
            break;
        }
        focus_qns.insert(n.qualified_name.clone());
    }
    if focus_qns.is_empty() {
        for n in all_nodes {
            if focus_qns.len() >= MAX_FOCUS_NODES {
                break;
            }
            focus_qns.insert(n.qualified_name.clone());
        }
    }

    let mut node_corpus_kind: BTreeMap<String, String> = BTreeMap::new();
    let mut focus_nodes: Vec<IrNode> = all_nodes
        .iter()
        .filter(|n| focus_qns.contains(&n.qualified_name))
        .map(|n| {
            node_corpus_kind.insert(
                n.qualified_name.clone(),
                classify_corpus_kind(&n.file_path).to_string(),
            );
            IrNode {
                id: n.qualified_name.clone(),
                label: n.label.clone(),
                layer_hint: classify_layer_hint(&n.label, &n.file_path).to_string(),
                file: n.file_path.clone(),
                line: n.start_line,
                in_delta: n.in_delta,
                community_id: analytics.node_community.get(&n.qualified_name).cloned(),
                is_god_node: god_set.contains(n.qualified_name.as_str()),
                degree: analytics
                    .node_degrees
                    .get(&n.qualified_name)
                    .copied()
                    .unwrap_or(0),
            }
        })
        .collect();
    focus_nodes.sort_by(|a, b| a.id.cmp(&b.id));

    let mut focus_links: Vec<IrEdge> = all_edges
        .iter()
        .filter(|e| {
            focus_qns.contains(e.source_qn.as_str()) && focus_qns.contains(e.target_qn.as_str())
        })
        .map(|e| {
            let (conf, _) = classify_edge_props(&e.edge_type, &e.props_json);
            let prov = extract_provenance_from_props(&e.edge_type, &e.props_json);
            IrEdge {
                source: e.source_qn.clone(),
                target: e.target_qn.clone(),
                edge_type: e.edge_type.clone(),
                provenance: prov,
                confidence: conf.as_str().to_string(),
            }
        })
        .collect();
    focus_links.sort_by(|a, b| {
        (&a.source, &a.target, &a.edge_type, &a.confidence).cmp(&(
            &b.source,
            &b.target,
            &b.edge_type,
            &b.confidence,
        ))
    });
    focus_links.dedup();

    let mut bridge_candidates: Vec<(i32, WorkbenchBridgeEdge)> = Vec::new();
    for e in all_edges {
        if e.edge_type == "CONTAINS" || e.edge_type == "IMPORTS" {
            continue;
        }
        let sk = node_kind_by_qn
            .get(e.source_qn.as_str())
            .copied()
            .unwrap_or("meta");
        let tk = node_kind_by_qn
            .get(e.target_qn.as_str())
            .copied()
            .unwrap_or("meta");
        if sk == "meta" || tk == "meta" {
            continue;
        }
        let Some(cs) = analytics.node_community.get(&e.source_qn) else {
            continue;
        };
        let Some(ct) = analytics.node_community.get(&e.target_qn) else {
            continue;
        };
        if cs == ct {
            continue;
        }
        if !focus_qns.contains(&e.source_qn) || !focus_qns.contains(&e.target_qn) {
            continue;
        }

        let (conf, _) = classify_edge_props(&e.edge_type, &e.props_json);
        let mut score: i32 = 1;
        let mut reasons: Vec<String> = vec!["bridges communities".to_string()];

        if conf.as_str() == "INFERRED" {
            score += 3;
            reasons.push("inferred architectural coupling".to_string());
        }
        if sk != tk {
            score += 2;
            reasons.push(format!("crosses {sk} <-> {tk}"));
        }
        let sf = node_file_by_qn
            .get(e.source_qn.as_str())
            .copied()
            .unwrap_or("");
        let tf = node_file_by_qn
            .get(e.target_qn.as_str())
            .copied()
            .unwrap_or("");
        if top_level_dir(sf) != top_level_dir(tf) {
            score += 2;
            reasons.push("cross-crate/module boundary".to_string());
        }
        let ds = analytics
            .node_degrees
            .get(&e.source_qn)
            .copied()
            .unwrap_or(0);
        let dt = analytics
            .node_degrees
            .get(&e.target_qn)
            .copied()
            .unwrap_or(0);
        if ds.min(dt) <= 3 && ds.max(dt) >= 6 {
            score += 1;
            reasons.push("peripheral -> hub".to_string());
        }

        bridge_candidates.push((
            score,
            WorkbenchBridgeEdge {
                source: e.source_qn.clone(),
                target: e.target_qn.clone(),
                source_community: cs.clone(),
                target_community: ct.clone(),
                edge_type: e.edge_type.clone(),
                confidence: conf.as_str().to_string(),
                why: reasons.join("; "),
            },
        ));
    }
    bridge_candidates.sort_by(|a, b| {
        b.0.cmp(&a.0)
            .then_with(|| a.1.source.cmp(&b.1.source))
            .then_with(|| a.1.target.cmp(&b.1.target))
    });
    let mut seen_comm_pairs: BTreeSet<(String, String)> = BTreeSet::new();
    let mut surprising_bridges: Vec<WorkbenchBridgeEdge> = Vec::new();
    for (_score, edge) in bridge_candidates {
        let pair = if edge.source_community <= edge.target_community {
            (edge.source_community.clone(), edge.target_community.clone())
        } else {
            (edge.target_community.clone(), edge.source_community.clone())
        };
        if seen_comm_pairs.insert(pair) {
            surprising_bridges.push(edge);
            if surprising_bridges.len() >= MAX_BRIDGES {
                break;
            }
        }
    }

    WorkbenchGraphView {
        l0_communities,
        l0_links,
        god_nodes_clean,
        focus_nodes,
        focus_links,
        node_corpus_kind,
        surprising_bridges,
    }
}

/// Collects 4-layer graph + vault + artifact-bridge state into a deterministic `HtmlWorkbenchBundle`.
pub fn build_html_bundle(
    identity: &RepoIdentity,
    base_sha: &str,
    paths: &StoragePaths,
    limit: Option<usize>,
    entry: Option<&str>,
    embed: bool,
) -> Result<HtmlWorkbenchBundle, CliError> {
    let base_opt = paths
        .base_db_path
        .is_file()
        .then_some(paths.base_db_path.as_path());
    let delta_opt = paths
        .delta_db_path
        .is_file()
        .then_some(paths.delta_db_path.as_path());

    let mut kpi = build_kpi_summary(identity, base_sha, paths, false)?;
    // Zero volatile timer inside HTML so repeated exports remain byte-identical.
    kpi.elapsed_ms = 0;

    let (graph, workbench_view) = if base_opt.is_some() {
        let ir = build_canonical_ir(identity, base_sha, paths, limit, entry)?;
        let overlay = OverlayReader::open(paths)?;
        let all_nodes = overlay.list_all_nodes()?;
        let all_edges = overlay.list_all_edges()?;
        let file_churn = compute_git_file_churn(&identity.worktree_root, 200);
        let analytics = analyze_graph_with_churn(
            &all_nodes,
            &all_edges,
            &LeidenConfig::default(),
            &file_churn,
        );
        let view = build_workbench_view(&analytics, &all_nodes, &all_edges);
        (ir, view)
    } else {
        (
            CanonicalGraphIr {
                schema_version: "1.0".to_string(),
                repo_id: identity.repo_id.clone(),
                base_sha: base_sha.to_string(),
                worktree_id: identity.worktree_id.clone(),
                staleness: IrStaleness {
                    changed_on_disk: false,
                    stale_files_count: 0,
                },
                coverage: IrCoverage {
                    indexed_files: 0,
                    parse_partial: 0,
                    skipped: 0,
                },
                nodes: Vec::new(),
                edges: Vec::new(),
                annotations: Vec::new(),
                communities: Vec::new(),
                god_nodes: Vec::new(),
            },
            WorkbenchGraphView::default(),
        )
    };

    let timeline = read_timeline(&paths.vault_root)?;
    let handoffs = read_handoff_queue(&paths.vault_root)?;

    let mut freshness = evaluate_freshness(
        &identity.worktree_root,
        &paths.vault_root,
        base_opt,
        delta_opt,
    )?;
    for item in &mut freshness.items {
        item.stale_files.sort();
    }
    freshness
        .items
        .sort_by(|a, b| a.item_id.cmp(&b.item_id).then(a.item_kind.cmp(&b.item_kind)));

    let mut bridge_records = read_artifact_bridge(&paths.vault_root)?;
    bridge_records.sort_by(|a, b| a.pointer_id.cmp(&b.pointer_id));

    let portable_by_id: BTreeMap<String, String> = read_vault_routing_index(&paths.vault_root)
        .ok()
        .flatten()
        .map(|idx| {
            idx.capsules
                .into_iter()
                .filter_map(|c| c.portable_path.map(|pp| (c.capsule_id, pp)))
                .collect()
        })
        .unwrap_or_default();
    let freshness_by_id: BTreeMap<String, String> = freshness
        .items
        .iter()
        .map(|i| (i.item_id.clone(), i.status.as_str().to_string()))
        .collect();

    let mut patterns = BTreeMap::new();
    for kind in VaultPatternKind::all() {
        let mut entries = list_pattern_entries(&paths.vault_root, Some(kind))?;
        entries.sort_by(|a, b| a.id.cmp(&b.id).then(a.updated_at.cmp(&b.updated_at)));
        let wrapped = entries
            .into_iter()
            .map(|e| {
                let cid = match e.kind {
                    VaultPatternKind::Checkpoint => {
                        format!("checkpoint:{}:{}", e.harness_id, e.id)
                    }
                    other => format!("{}:{}", other.as_str(), e.id),
                };
                let pp = portable_by_id.get(&cid).cloned();
                WorkbenchVaultPattern::from_entry(e, pp)
            })
            .collect();
        patterns.insert(kind.dir_name().to_string(), wrapped);
    }

    let mut raw_sessions = list_session_capsules(&paths.vault_root)?;
    raw_sessions.sort_by(|a, b| {
        a.harness_id
            .cmp(&b.harness_id)
            .then_with(|| a.session_id.cmp(&b.session_id))
    });
    let sessions = raw_sessions
        .into_iter()
        .map(|s| {
            let cid = format!("session:{}:{}", s.harness_id, s.session_id);
            let fresh = freshness_by_id
                .get(&cid)
                .cloned()
                .unwrap_or_else(|| "FRESH".to_string());
            let pp = portable_by_id.get(&cid).cloned();
            WorkbenchSessionCapsule::from_capsule(s, fresh, pp)
        })
        .collect();

    Ok(HtmlWorkbenchBundle {
        schema_version: HTML_WORKBENCH_SCHEMA_VERSION.to_string(),
        embed,
        repo_id: identity.repo_id.clone(),
        git_sha: identity.head_sha.clone(),
        worktree_id: identity.worktree_id.clone(),
        kpi,
        graph,
        workbench_view,
        timeline,
        handoffs,
        freshness,
        bridge_records,
        patterns,
        sessions,
    })
}

/// Escapes characters capable of breaking out of HTML `<script type="application/json">` blocks.
pub fn escape_json_for_html_script(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len() + 32);
    for ch in raw.chars() {
        match ch {
            '&' => out.push_str("\\u0026"),
            '<' => out.push_str("\\u003c"),
            '>' => out.push_str("\\u003e"),
            '\u{2028}' => out.push_str("\\u2028"),
            '\u{2029}' => out.push_str("\\u2029"),
            c => out.push(c),
        }
    }
    out
}

fn escape_html_attr(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            c => out.push(c),
        }
    }
    out
}

fn render_template_with_mode(
    bundle: &HtmlWorkbenchBundle,
    csp_connect: &str,
    live_attr: &str,
    live_config_json: &str,
) -> Result<String, CliError> {
    let raw_json = serde_json::to_string(bundle)?;
    let safe_json = escape_json_for_html_script(&raw_json);
    let safe_live = escape_json_for_html_script(live_config_json);
    let embed_attr = if bundle.embed { "true" } else { "false" };
    let title_repo = escape_html_attr(&bundle.repo_id);

    // Single-pass placeholder expansion ensures substituted JSON can never be re-scanned
    // for other `__...__` placeholders.
    let extra_cap = safe_json.len() + safe_live.len() + title_repo.len() + 64;
    let mut out = String::with_capacity(WORKBENCH_TEMPLATE.len() + extra_cap);
    let mut cursor = 0usize;
    while let Some(rel) = WORKBENCH_TEMPLATE[cursor..].find("__") {
        let start = cursor + rel;
        out.push_str(&WORKBENCH_TEMPLATE[cursor..start]);
        let rest = &WORKBENCH_TEMPLATE[start..];
        let matched = if rest.starts_with("__EMBED_ATTR__") {
            Some(("__EMBED_ATTR__", embed_attr))
        } else if rest.starts_with("__LIVE_ATTR__") {
            Some(("__LIVE_ATTR__", live_attr))
        } else if rest.starts_with("__CSP_CONNECT__") {
            Some(("__CSP_CONNECT__", csp_connect))
        } else if rest.starts_with("__TITLE_REPO__") {
            Some(("__TITLE_REPO__", title_repo.as_str()))
        } else if rest.starts_with("__WORKBENCH_JSON__") {
            Some(("__WORKBENCH_JSON__", safe_json.as_str()))
        } else if rest.starts_with("__LIVE_CONFIG_JSON__") {
            Some(("__LIVE_CONFIG_JSON__", safe_live.as_str()))
        } else {
            None
        };
        if let Some((token, val)) = matched {
            out.push_str(val);
            cursor = start + token.len();
        } else {
            out.push_str("__");
            cursor = start + 2;
        }
    }
    out.push_str(&WORKBENCH_TEMPLATE[cursor..]);
    Ok(out)
}

/// Renders a deterministic, CSP-locked (`connect-src 'none'`) single-file 3-tab HTML workbench
/// with unified 2D Force / Circle Pack / 3D Galaxy modes and simplified Dual-User Vault UX.
pub fn render_standalone_html(bundle: &HtmlWorkbenchBundle) -> Result<String, CliError> {
    let offline_cfg = r#"{"live":false,"read_only":false}"#;
    render_template_with_mode(bundle, "'none'", "false", offline_cfg)
}

/// Renders the live local-server HTML document (`project-graph ui`) enabling `connect-src 'self'`
/// API saves protected by a per-session CSRF token and optional `--read-only` mode.
pub fn render_live_html(
    bundle: &HtmlWorkbenchBundle,
    csrf_token: &str,
    read_only: bool,
) -> Result<String, CliError> {
    let cfg = serde_json::to_string(&serde_json::json!({
        "live": true,
        "token": csrf_token,
        "read_only": read_only
    }))?;
    render_template_with_mode(bundle, "'self'", "true", &cfg)
}
