//! Redacted, character-bounded `context-pack` synthesis combining graph symbols and Vault memory.

use crate::CliError;
use pg_core::{redact_secrets_and_paths, RepoIdentity, StoragePaths};
use pg_vault::{read_handoff_queue, search_vault, truncate_chars, VaultSearchFilters};
use pg_worktree::OverlayReader;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::fmt::Write as _;

/// Default maximum character budget for `context-pack` responses.
pub const DEFAULT_CONTEXT_PACK_MAX_CHARS: usize = 4_000;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ContextSymbol {
    pub qualified_name: String,
    pub label: String,
    pub file_path: String,
    pub start_line: i64,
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
    pub truncated: bool,
}

pub fn build_context_pack(
    identity: &RepoIdentity,
    paths: &StoragePaths,
    task: &str,
) -> Result<ContextPack, CliError> {
    let clean_task = redact_secrets_and_paths(task);
    let mut graph_hits = Vec::new();
    let mut neighbors = Vec::new();
    let mut annotations = Vec::new();
    let mut indexed = false;

    if paths.base_db_path.is_file() {
        indexed = true;
        let overlay = OverlayReader::open(paths)?;
        let hits = overlay.search_nodes(task, 10)?;
        let mut top_qns = Vec::new();
        for hit in hits {
            top_qns.push(hit.qualified_name.clone());
            graph_hits.push(ContextSymbol {
                qualified_name: redact_secrets_and_paths(&hit.qualified_name),
                label: hit.label,
                file_path: redact_secrets_and_paths(&hit.file_path),
                start_line: hit.start_line,
            });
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
            } else if !bounded.graph_hits.is_empty() {
                bounded.graph_hits.pop();
            } else {
                bounded.task = truncate_chars(&bounded.task, 32);
                let minimal = redact_secrets_and_paths(&serde_json::to_string(&bounded)?);
                return Ok(truncate_chars(&minimal, cap));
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
                "- [{}] {} ({}:{})",
                sym.label, sym.qualified_name, sym.file_path, sym.start_line
            );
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
