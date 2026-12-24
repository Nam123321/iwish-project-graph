use crate::index::{open_vault_sqlite_rw, sync_docs_into_conn};
use crate::layer1::{
    acquire_vault_lock, ensure_no_symlink_child, ensure_vault_root, open_existing_vault_root,
    scan_layer1_docs,
};
use crate::provenance::ProvenanceEnvelope;
use crate::VaultError;
use pg_core::WorkspaceJail;
use pg_store::GraphReader;
use rusqlite::{params, Connection, OpenFlags};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::path::Path;

/// Summary counters returned by [`link_vault_to_graph`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct VaultLinkStats {
    pub docs_linked: usize,
    pub links_written: usize,
    pub validated_symbols: usize,
    pub unresolved_symbols: usize,
    pub validated_annotations: usize,
    pub enriched_links: usize,
}

/// Cross-link hit returned inside a [`ProvenanceEnvelope`] from [`query_vault_links`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VaultLinkHit {
    pub doc_id: String,
    pub kind: String,
    pub link_kind: String,
    pub target_ref: String,
    pub file_path: String,
    pub branch: String,
}

fn insert_link(
    links: &mut BTreeSet<(String, String)>,
    kind: &str,
    target_ref: &str,
) -> bool {
    let trimmed = target_ref.trim();
    if trimmed.is_empty() {
        return false;
    }
    links.insert((kind.to_string(), trimmed.to_string()))
}

fn resolve_symbol_in_graph(
    reader: &GraphReader,
    sym: &str,
) -> Result<Vec<(String, String)>, VaultError> {
    let conn = reader.connection();
    let mut exact = conn.prepare_cached(
        "SELECT qualified_name, file_path FROM nodes WHERE qualified_name = ?1",
    )?;
    let exact_rows = exact
        .query_map(params![sym], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?
        .collect::<Result<Vec<_>, _>>()?;
    if !exact_rows.is_empty() {
        return Ok(exact_rows);
    }

    let mut by_name = conn.prepare_cached(
        "SELECT qualified_name, file_path FROM nodes WHERE name = ?1 ORDER BY qualified_name LIMIT 5",
    )?;
    let name_rows = by_name
        .query_map(params![sym], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?
        .collect::<Result<Vec<_>, _>>()?;
    if !name_rows.is_empty() {
        return Ok(name_rows);
    }

    Ok(Vec::new())
}

fn resolve_annotation_in_graph(
    reader: &GraphReader,
    ann: &str,
) -> Result<(bool, Vec<String>), VaultError> {
    let conn = reader.connection();
    let rows: Vec<Option<String>> = if let Some((ns, key)) = ann.split_once(':') {
        let mut stmt = conn.prepare_cached(
            "SELECT target_qn FROM annotations WHERE namespace = ?1 AND key = ?2",
        )?;
        let collected = stmt
            .query_map(params![ns, key], |r| r.get::<_, Option<String>>(0))?
            .collect::<Result<Vec<_>, _>>()?;
        collected
    } else {
        let mut stmt = conn.prepare_cached(
            "SELECT target_qn FROM annotations WHERE key = ?1",
        )?;
        let collected = stmt
            .query_map(params![ann], |r| r.get::<_, Option<String>>(0))?
            .collect::<Result<Vec<_>, _>>()?;
        collected
    };

    let matched = !rows.is_empty();
    let target_qns = rows.into_iter().flatten().collect();
    Ok((matched, target_qns))
}

/// Synchronizes Layer 1 Vault docs into `vault-index.sqlite`, populates `vault_links`
/// (`file`, `symbol`, `annotation`, `branch`), and validates/enriches targets against `GraphReader`
/// when supplied.
pub fn link_vault_to_graph(
    vault_root: &Path,
    graph_reader: Option<&GraphReader>,
) -> Result<VaultLinkStats, VaultError> {
    let jail = ensure_vault_root(vault_root)?;
    let _lock = acquire_vault_lock(&jail)?;

    let docs = scan_layer1_docs(&jail)?;
    let (mut conn, _) = open_vault_sqlite_rw(&jail)?;
    sync_docs_into_conn(&mut conn, &docs)?;

    let mut stats = VaultLinkStats::default();
    let tx = conn.transaction()?;
    tx.execute("DELETE FROM vault_links", [])?;

    {
        let mut ins = tx.prepare_cached(
            "INSERT OR IGNORE INTO vault_links (doc_id, link_kind, target_ref)
             VALUES (?1, ?2, ?3)",
        )?;

        for doc in &docs {
            let mut links: BTreeSet<(String, String)> = BTreeSet::new();

            insert_link(&mut links, "branch", &doc.branch);
            for file in &doc.touched_files {
                insert_link(&mut links, "file", file);
            }

            for sym in &doc.touched_symbols {
                let trimmed = sym.trim();
                if trimmed.is_empty() {
                    continue;
                }
                insert_link(&mut links, "symbol", trimmed);

                if let Some(reader) = graph_reader {
                    let matches = resolve_symbol_in_graph(reader, trimmed)?;
                    if matches.is_empty() {
                        stats.unresolved_symbols += 1;
                    } else {
                        stats.validated_symbols += 1;
                        for (qn, file_path) in matches {
                            if insert_link(&mut links, "symbol", &qn) {
                                stats.enriched_links += 1;
                            }
                            if insert_link(&mut links, "file", &file_path) {
                                stats.enriched_links += 1;
                            }
                        }
                    }
                }
            }

            for ann in &doc.annotations {
                let trimmed = ann.trim();
                if trimmed.is_empty() {
                    continue;
                }
                insert_link(&mut links, "annotation", trimmed);

                if let Some(reader) = graph_reader {
                    let (matched, target_qns) = resolve_annotation_in_graph(reader, trimmed)?;
                    if matched {
                        stats.validated_annotations += 1;
                        for qn in target_qns {
                            if insert_link(&mut links, "symbol", &qn) {
                                stats.enriched_links += 1;
                            }
                        }
                    }
                }
            }

            if !links.is_empty() {
                stats.docs_linked += 1;
            }
            for (kind, target) in links {
                ins.execute(params![doc.doc_id, kind, target])?;
                stats.links_written += 1;
            }
        }
    }

    tx.commit()?;
    Ok(stats)
}

/// Queries `vault_links` by `target_ref` (file, symbol QN, annotation, or branch),
/// wrapping every hit in an IDPI [`ProvenanceEnvelope`].
pub fn query_vault_links(
    vault_root: &Path,
    target_ref: &str,
) -> Result<Vec<ProvenanceEnvelope<VaultLinkHit>>, VaultError> {
    query_vault_links_filtered(vault_root, target_ref, None)
}

/// Queries `vault_links` filtered by optional `link_kind` (`file | symbol | annotation | branch`).
pub fn query_vault_links_filtered(
    vault_root: &Path,
    target_ref: &str,
    link_kind: Option<&str>,
) -> Result<Vec<ProvenanceEnvelope<VaultLinkHit>>, VaultError> {
    let trimmed = target_ref.trim();
    if trimmed.is_empty() {
        return Ok(Vec::new());
    }

    let Some(jail) = open_existing_vault_root(vault_root)? else {
        return Ok(Vec::new());
    };

    let db_path = ensure_no_symlink_child(&jail, Path::new("vault-index.sqlite"))?;
    if db_path.is_file() {
        if let Some(hits) = query_links_sqlite(&db_path, trimmed, link_kind)? {
            return Ok(hits);
        }
    }

    query_links_layer1_fallback(&jail, trimmed, link_kind)
}

fn query_links_sqlite(
    db_path: &Path,
    target_ref: &str,
    link_kind: Option<&str>,
) -> Result<Option<Vec<ProvenanceEnvelope<VaultLinkHit>>>, VaultError> {
    pg_store::disable_sqlite_memstatus()?;
    let conn = Connection::open_with_flags(
        db_path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )?;
    conn.execute_batch(
        "PRAGMA busy_timeout = 5000;
         PRAGMA query_only = ON;",
    )?;

    let table_exists: bool = conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='vault_links')",
        [],
        |r| r.get(0),
    )?;
    if !table_exists {
        return Ok(None);
    }

    let doc_count: i64 = conn.query_row("SELECT COUNT(*) FROM vault_docs", [], |r| r.get(0))?;
    if doc_count == 0 {
        return Ok(None);
    }

    let mut stmt = conn.prepare(
        "SELECT d.doc_id, d.kind, l.link_kind, l.target_ref,
                d.harness_id, d.session_id, d.worktree_id, d.file_path, d.branch, d.updated_at
         FROM vault_links l
         JOIN vault_docs d ON d.doc_id = l.doc_id
         WHERE l.target_ref = ?1
           AND (?2 IS NULL OR l.link_kind = ?2)
         ORDER BY d.updated_at DESC, d.doc_id ASC",
    )?;

    let rows = stmt.query_map(params![target_ref, link_kind], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, String>(2)?,
            r.get::<_, String>(3)?,
            r.get::<_, String>(4)?,
            r.get::<_, String>(5)?,
            r.get::<_, String>(6)?,
            r.get::<_, String>(7)?,
            r.get::<_, String>(8)?,
            r.get::<_, String>(9)?,
        ))
    })?;

    let mut results = Vec::new();
    for row in rows {
        let (
            doc_id,
            kind,
            matched_link_kind,
            matched_target,
            harness_id,
            session_id,
            worktree_id,
            file_path,
            branch,
            updated_at,
        ) = row?;

        let provenance = format!("vault:link:{kind}:{matched_link_kind}:{file_path}");
        let hit = VaultLinkHit {
            doc_id,
            kind,
            link_kind: matched_link_kind,
            target_ref: matched_target,
            file_path,
            branch,
        };
        results.push(ProvenanceEnvelope::wrap(
            provenance,
            harness_id,
            session_id,
            worktree_id,
            updated_at,
            hit,
        ));
    }

    Ok(Some(results))
}

fn query_links_layer1_fallback(
    jail: &WorkspaceJail,
    target_ref: &str,
    link_kind: Option<&str>,
) -> Result<Vec<ProvenanceEnvelope<VaultLinkHit>>, VaultError> {
    let docs = scan_layer1_docs(jail)?;
    let mut results = Vec::new();

    for doc in docs {
        let mut candidates: BTreeSet<(String, String)> = BTreeSet::new();
        insert_link(&mut candidates, "branch", &doc.branch);
        for f in &doc.touched_files {
            insert_link(&mut candidates, "file", f);
        }
        for s in &doc.touched_symbols {
            insert_link(&mut candidates, "symbol", s);
        }
        for a in &doc.annotations {
            insert_link(&mut candidates, "annotation", a);
        }

        for (kind, target) in candidates {
            if target != target_ref {
                continue;
            }
            if let Some(filter_kind) = link_kind {
                if kind != filter_kind {
                    continue;
                }
            }
            let provenance = format!("vault:layer1_link:{}:{kind}:{}", doc.kind, doc.file_path);
            let hit = VaultLinkHit {
                doc_id: doc.doc_id.clone(),
                kind: doc.kind.clone(),
                link_kind: kind,
                target_ref: target,
                file_path: doc.file_path.clone(),
                branch: doc.branch.clone(),
            };
            results.push(ProvenanceEnvelope::wrap(
                provenance,
                doc.harness_id.clone(),
                doc.session_id.clone(),
                doc.worktree_id.clone(),
                doc.updated_at.clone(),
                hit,
            ));
        }
    }

    results.sort_by(|a, b| {
        b.updated_at
            .cmp(&a.updated_at)
            .then_with(|| a.data.doc_id.cmp(&b.data.doc_id))
    });
    Ok(results)
}
