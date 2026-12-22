//! Redacted, character-bounded `context-pack` synthesis combining graph symbols and Vault memory.

use crate::CliError;
use pg_core::{
    read_verified_source_slices, redact_secrets_and_paths, AdaptiveSourceBudget, RepoIdentity,
    SourceSlice, StoragePaths, WorkspaceJail,
};
use pg_vault::{read_handoff_queue, search_vault, truncate_chars, VaultSearchFilters};
use pg_worktree::OverlayReader;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

/// Default maximum character budget for `context-pack` responses.
pub const DEFAULT_CONTEXT_PACK_MAX_CHARS: usize = 4_000;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ContextSymbol {
    pub qualified_name: String,
    pub label: String,
    pub file_path: String,
    pub start_line: i64,
    pub end_line: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ContextEdge {
    pub source_qn: String,
    pub target_qn: String,
    pub edge_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ContextVaultHit {
    pub doc_id: String,
    pub kind: String,
    pub title: String,
    pub snippet: String,
    pub untrusted_data: bool,
    pub provenance: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ContextHandoff {
    pub handoff_id: String,
    pub status: String,
    pub title: String,
    pub summary: String,
    pub untrusted_data: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ContextPack {
    pub task: String,
    pub repo_id: String,
    pub worktree_id: String,
    pub indexed: bool,
    pub graph_hits: Vec<ContextSymbol>,
    pub neighbors: Vec<ContextEdge>,
    pub annotations: Vec<String>,
    pub vault_hits: Vec<ContextVaultHit>,
    pub handoffs: Vec<ContextHandoff>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub source_slices: Vec<SourceSlice>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_budget: Option<AdaptiveSourceBudget>,
    pub truncated: bool,
}

pub fn build_context_pack(
    identity: &RepoIdentity,
    paths: &StoragePaths,
    task: &str,
) -> Result<ContextPack, CliError> {
    build_context_pack_with_options(identity, paths, task, false, None)
}

pub fn build_context_pack_with_options(
    identity: &RepoIdentity,
    paths: &StoragePaths,
    task: &str,
    include_source: bool,
    max_files_override: Option<usize>,
) -> Result<ContextPack, CliError> {
    let clean_task = redact_secrets_and_paths(task);
    let mut graph_hits = Vec::new();
    let mut neighbors = Vec::new();
    let mut annotations = Vec::new();
    let mut source_slices = Vec::new();
    let mut source_budget = None;
    let mut indexed = false;

    if paths.base_db_path.is_file() {
        indexed = true;
        let overlay = OverlayReader::open(paths)?;
        let hits = overlay.search_nodes_corroborated(task, 10)?;
        let mut top_qns = Vec::new();
        type FileSpansEntry = (Vec<(i64, i64)>, Vec<String>);
        let mut file_spans: BTreeMap<String, FileSpansEntry> = BTreeMap::new();
        let mut file_order: Vec<String> = Vec::new();
        for hit in hits {
            top_qns.push(hit.qualified_name.clone());
            if include_source && !hit.file_path.is_empty() {
                if !file_spans.contains_key(&hit.file_path) {
                    file_order.push(hit.file_path.clone());
                }
                let entry = file_spans
                    .entry(hit.file_path.clone())
                    .or_insert_with(|| (Vec::new(), Vec::new()));
                if hit.start_line >= 1 {
                    entry.0.push((hit.start_line, hit.end_line.max(hit.start_line)));
                }
                entry.1.push(hit.qualified_name.clone());
            }
            graph_hits.push(ContextSymbol {
                qualified_name: redact_secrets_and_paths(&hit.qualified_name),
                label: hit.label,
                file_path: redact_secrets_and_paths(&hit.file_path),
                start_line: hit.start_line,
                end_line: hit.end_line,
            });
        }

        if include_source {
            let budget = AdaptiveSourceBudget::for_indexed_files(overlay.indexed_file_count()?);
            let max_files = max_files_override
                .map(|n| n.clamp(1, 12))
                .unwrap_or(budget.default_max_files);
            source_budget = Some(budget);
            let jail = WorkspaceJail::new(&identity.worktree_root)?;
            for rel_path in file_order.into_iter().take(max_files) {
                let (spans, syms) = file_spans.remove(&rel_path).unwrap_or_default();
                let expected = overlay.get_file_hash(&rel_path)?;
                match read_verified_source_slices(
                    &jail,
                    &rel_path,
                    expected.as_deref(),
                    &spans,
                    &syms,
                    budget.gap_threshold,
                    budget.max_chars_per_file,
                ) {
                    Ok(slices) => source_slices.extend(slices),
                    Err(err) => source_slices.push(SourceSlice {
                        file_path: redact_secrets_and_paths(&rel_path),
                        start_line: 0,
                        end_line: 0,
                        freshness: pg_core::SourceFreshness::Missing,
                        ranges_trustworthy: false,
                        numbered_lines: String::new(),
                        symbols: syms,
                        redacted: true,
                        notice: Some(redact_secrets_and_paths(&err.to_string())),
                    }),
                }
            }
        }

        let mut seen_edges = BTreeSet::new();
        for qn in top_qns.iter().take(3) {
            for outbound in [true, false] {
                for edge in overlay.get_neighbors(qn, None, outbound)? {
                    let key = (
                        edge.source_qn.clone(),
                        edge.target_qn.clone(),
                        edge.edge_type.clone(),
                    );
                    if seen_edges.insert(key) {
                        neighbors.push(ContextEdge {
                            source_qn: redact_secrets_and_paths(&edge.source_qn),
                            target_qn: redact_secrets_and_paths(&edge.target_qn),
                            edge_type: edge.edge_type,
                        });
                    }
                    if neighbors.len() >= 15 {
                        break;
                    }
                }
                if neighbors.len() >= 15 {
                    break;
                }
            }
        }

        let hit_files: BTreeSet<String> =
            graph_hits.iter().map(|g| g.file_path.clone()).collect();
        let hit_qns: BTreeSet<String> = graph_hits
            .iter()
            .map(|g| g.qualified_name.clone())
            .collect();
        for ann in overlay.list_annotations(None)? {
            let matches_hit = ann
                .target_qn
                .as_deref()
                .is_some_and(|qn| hit_qns.contains(qn))
                || hit_files.contains(&ann.file_path);
            if matches_hit {
                annotations.push(redact_secrets_and_paths(&format!(
                    "{}:{} @ {}:{}",
                    ann.namespace, ann.key, ann.file_path, ann.line
                )));
                if annotations.len() >= 10 {
                    break;
                }
            }
        }
    }

    let vault_raw = search_vault(&paths.vault_root, task, &VaultSearchFilters::default(), 5)?;
    let vault_hits: Vec<ContextVaultHit> = vault_raw
        .into_iter()
        .map(|env| ContextVaultHit {
            doc_id: env.data.doc_id,
            kind: env.data.kind,
            title: redact_secrets_and_paths(&env.data.title),
            snippet: truncate_chars(&redact_secrets_and_paths(&env.data.snippet), 240),
            untrusted_data: env.untrusted_data,
            provenance: env.provenance,
        })
        .collect();

    let handoffs: Vec<ContextHandoff> = read_handoff_queue(&paths.vault_root)?
        .into_iter()
        .filter(|h| !matches!(h.status, pg_vault::HandoffStatus::Archived))
        .take(5)
        .map(|h| ContextHandoff {
            handoff_id: h.handoff_id,
            status: h.status.as_str().to_string(),
            title: redact_secrets_and_paths(&h.title),
            summary: truncate_chars(&redact_secrets_and_paths(&h.summary), 200),
            untrusted_data: true,
        })
        .collect();

    Ok(ContextPack {
        task: clean_task,
        repo_id: identity.repo_id.clone(),
        worktree_id: identity.worktree_id.clone(),
        indexed,
        graph_hits,
        neighbors,
        annotations,
        vault_hits,
        handoffs,
        source_slices,
        source_budget,
        truncated: false,
    })
}

pub fn format_context_pack(
    pack: &ContextPack,
    json_mode: bool,
    max_chars: usize,
) -> Result<String, CliError> {
    let cap = max_chars.max(32);

    if json_mode {
        let mut bounded = pack.clone();
        loop {
            let rendered = redact_secrets_and_paths(&serde_json::to_string_pretty(&bounded)?);
            if rendered.chars().count() <= cap {
                return Ok(rendered);
            }
            bounded.truncated = true;
            if !bounded.handoffs.is_empty() {
                bounded.handoffs.pop();
            } else if !bounded.vault_hits.is_empty() {
                bounded.vault_hits.pop();
            } else if !bounded.annotations.is_empty() {
                bounded.annotations.pop();
            } else if !bounded.neighbors.is_empty() {
                bounded.neighbors.pop();
            } else if !bounded.source_slices.is_empty() {
                bounded.source_slices.pop();
            } else if !bounded.graph_hits.is_empty() {
                bounded.graph_hits.pop();
            } else {
                bounded.task = truncate_chars(&bounded.task, 16);
                let minimal = redact_secrets_and_paths(&serde_json::to_string(&bounded)?);
                if minimal.chars().count() <= cap {
                    return Ok(minimal);
                }
                let fallback = r#"{"truncated":true}"#;
                if fallback.len() <= cap {
                    return Ok(fallback.to_string());
                }
                return Ok("{}".to_string());
            }
        }
    }

    let mut out = String::new();
    let _ = writeln!(
        &mut out,
        "# Context Pack ({} / {})\nTask: {}\nIndexed: {}",
        pack.repo_id, pack.worktree_id, pack.task, pack.indexed
    );

    if !pack.graph_hits.is_empty() {
        out.push_str("\n## Graph Symbols\n");
        for sym in &pack.graph_hits {
            let _ = writeln!(
                &mut out,
                "- [{}] {} ({}:{}-{})",
                sym.label, sym.qualified_name, sym.file_path, sym.start_line, sym.end_line
            );
        }
    }

    if !pack.source_slices.is_empty() {
        out.push_str("\n## Source Slices\n");
        for slice in &pack.source_slices {
            let _ = writeln!(
                &mut out,
                "### {}:{}-{} [freshness={:?}, trustworthy={}]",
                slice.file_path, slice.start_line, slice.end_line, slice.freshness, slice.ranges_trustworthy
            );
            if let Some(ref notice) = slice.notice {
                let _ = writeln!(&mut out, "> {notice}");
            }
            if !slice.numbered_lines.is_empty() {
                let _ = writeln!(&mut out, "```\n{}\n```", slice.numbered_lines);
            }
        }
    }

    if !pack.neighbors.is_empty() {
        out.push_str("\n## Relationships\n");
        for edge in &pack.neighbors {
            let _ = writeln!(
                &mut out,
                "- {} --[{}]--> {}",
                edge.source_qn, edge.edge_type, edge.target_qn
            );
        }
    }

    if !pack.annotations.is_empty() {
        out.push_str("\n## Annotations\n");
        for ann in &pack.annotations {
            let _ = writeln!(&mut out, "- {ann}");
        }
    }

    if !pack.vault_hits.is_empty() {
        out.push_str("\n## Vault Notes (untrusted_data=true)\n");
        for hit in &pack.vault_hits {
            let _ = writeln!(
                &mut out,
                "- [{}] {} ({}) :: {}",
                hit.kind, hit.title, hit.doc_id, hit.snippet
            );
        }
    }

    if !pack.handoffs.is_empty() {
        out.push_str("\n## Active Handoffs (untrusted_data=true)\n");
        for ho in &pack.handoffs {
            let _ = writeln!(
                &mut out,
                "- {} [{}] {}: {}",
                ho.handoff_id, ho.status, ho.title, ho.summary
            );
        }
    }

    let scrubbed = redact_secrets_and_paths(&out);
    Ok(truncate_chars(&scrubbed, cap))
}
