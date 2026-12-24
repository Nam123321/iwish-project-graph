use crate::layer1::{
    acquire_vault_lock, ensure_no_symlink_child, ensure_vault_root, open_existing_vault_root,
    scan_layer1_docs, ScannedVaultDoc,
};
use crate::provenance::{scrub_and_cap_text, ProvenanceEnvelope, MAX_INLINE_TEXT_CHARS};
use crate::VaultError;
use pg_core::WorkspaceJail;
use rusqlite::{params, Connection, OpenFlags};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

const VAULT_SCHEMA_SQL: &str = r#"
CREATE TABLE IF NOT EXISTS vault_docs (
  doc_id TEXT PRIMARY KEY,
  kind TEXT NOT NULL,
  harness_id TEXT NOT NULL,
  session_id TEXT NOT NULL DEFAULT '',
  branch TEXT NOT NULL DEFAULT '',
  worktree_id TEXT NOT NULL DEFAULT '',
  file_path TEXT NOT NULL,
  sha256 TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  body_md TEXT NOT NULL,
  title TEXT NOT NULL DEFAULT '',
  tags_json TEXT NOT NULL DEFAULT '[]'
);

CREATE TABLE IF NOT EXISTS vault_links (
  doc_id TEXT NOT NULL REFERENCES vault_docs(doc_id) ON DELETE CASCADE,
  link_kind TEXT NOT NULL,
  target_ref TEXT NOT NULL,
  PRIMARY KEY (doc_id, link_kind, target_ref)
);
CREATE INDEX IF NOT EXISTS idx_vault_links_target ON vault_links(link_kind, target_ref);

CREATE VIRTUAL TABLE IF NOT EXISTS vault_fts USING fts5(
  doc_id UNINDEXED, title, body_md, harness_id, branch,
  tokenize='unicode61 remove_diacritics 2'
);
"#;

/// Summary counters returned by [`sync_vault_index`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct VaultSyncStats {
    pub added: usize,
    pub updated: usize,
    pub skipped: usize,
    pub pruned: usize,
    pub total_docs: usize,
}

/// Optional metadata filters for [`search_vault`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct VaultSearchFilters {
    pub harness_id: Option<String>,
    pub kind: Option<String>,
    pub branch: Option<String>,
    pub worktree_id: Option<String>,
    #[serde(default)]
    pub session_id: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
}

/// Search match returned inside a [`ProvenanceEnvelope`] from [`search_vault`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VaultSearchHit {
    pub doc_id: String,
    pub kind: String,
    pub title: String,
    pub snippet: String,
    pub file_path: String,
    pub branch: String,
    pub score: f64,
    pub source_layer: String,
}

pub(crate) fn open_vault_sqlite_rw(jail: &WorkspaceJail) -> Result<(Connection, PathBuf), VaultError> {
    pg_store::disable_sqlite_memstatus()?;
    let db_path = ensure_no_symlink_child(jail, Path::new("vault-index.sqlite"))?;
    let conn = Connection::open(&db_path)?;
    conn.execute_batch(
        "PRAGMA foreign_keys = ON;
         PRAGMA busy_timeout = 5000;
         PRAGMA journal_mode = WAL;
         PRAGMA synchronous = NORMAL;",
    )?;
    conn.execute_batch(VAULT_SCHEMA_SQL)?;
    let cols: HashSet<String> = conn
        .prepare("PRAGMA table_info(vault_docs)")?
        .query_map([], |r| r.get::<_, String>(1))?
        .filter_map(Result::ok)
        .collect();
    if !cols.contains("title") {
        conn.execute_batch("ALTER TABLE vault_docs ADD COLUMN title TEXT NOT NULL DEFAULT '';")?;
    }
    if !cols.contains("tags_json") {
        conn.execute_batch("ALTER TABLE vault_docs ADD COLUMN tags_json TEXT NOT NULL DEFAULT '[]';")?;
    }
    Ok((conn, db_path))
}

/// Synchronizes Layer 1 Markdown/JSONL Vault artifacts into Layer 2 `vault-index.sqlite`,
/// skipping unchanged `sha256_hex` rows, upserting new/modified docs, and pruning deleted docs.
pub fn sync_vault_index(vault_root: &Path) -> Result<VaultSyncStats, VaultError> {
    let jail = ensure_vault_root(vault_root)?;
    let _lock = acquire_vault_lock(&jail)?;

    let docs = scan_layer1_docs(&jail)?;
    let (mut conn, _) = open_vault_sqlite_rw(&jail)?;
    let stats = sync_docs_into_conn(&mut conn, &docs)?;
    Ok(stats)
}

pub(crate) fn sync_docs_into_conn(
    conn: &mut Connection,
    docs: &[ScannedVaultDoc],
) -> Result<VaultSyncStats, VaultError> {
    let tx = conn.transaction()?;
    let mut existing: HashMap<String, String> = HashMap::new();
    {
        let mut stmt = tx.prepare("SELECT doc_id, sha256 FROM vault_docs")?;
        let mut rows = stmt.query([])?;
        while let Some(row) = rows.next()? {
            existing.insert(row.get(0)?, row.get(1)?);
        }
    }

    let mut stats = VaultSyncStats::default();
    let mut seen_ids = HashSet::with_capacity(docs.len());

    {
        let mut upsert_doc = tx.prepare_cached(
            "INSERT INTO vault_docs (
                doc_id, kind, harness_id, session_id, branch, worktree_id,
                file_path, sha256, updated_at, body_md, title, tags_json
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)
             ON CONFLICT(doc_id) DO UPDATE SET
               kind = excluded.kind,
               harness_id = excluded.harness_id,
               session_id = excluded.session_id,
               branch = excluded.branch,
               worktree_id = excluded.worktree_id,
               file_path = excluded.file_path,
               sha256 = excluded.sha256,
               updated_at = excluded.updated_at,
               body_md = excluded.body_md,
               title = excluded.title,
               tags_json = excluded.tags_json",
        )?;
        let mut del_fts = tx.prepare_cached("DELETE FROM vault_fts WHERE doc_id = ?1")?;
        let mut ins_fts = tx.prepare_cached(
            "INSERT INTO vault_fts (doc_id, title, body_md, harness_id, branch)
             VALUES (?1, ?2, ?3, ?4, ?5)",
        )?;

        for doc in docs {
            seen_ids.insert(doc.doc_id.clone());
            if existing.get(&doc.doc_id).map(String::as_str) == Some(doc.sha256.as_str()) {
                stats.skipped += 1;
                continue;
            }
            if existing.contains_key(&doc.doc_id) {
                stats.updated += 1;
            } else {
                stats.added += 1;
            }
            let tags_json = serde_json::to_string(&doc.tags).unwrap_or_else(|_| "[]".to_string());
            upsert_doc.execute(params![
                doc.doc_id,
                doc.kind,
                doc.harness_id,
                doc.session_id,
                doc.branch,
                doc.worktree_id,
                doc.file_path,
                doc.sha256,
                doc.updated_at,
                doc.body_md,
                doc.title,
                tags_json,
            ])?;
            del_fts.execute(params![doc.doc_id])?;
            ins_fts.execute(params![
                doc.doc_id,
                doc.title,
                doc.body_md,
                doc.harness_id,
                doc.branch,
            ])?;
        }
    }

    {
        let mut del_fts = tx.prepare_cached("DELETE FROM vault_fts WHERE doc_id = ?1")?;
        let mut del_doc = tx.prepare_cached("DELETE FROM vault_docs WHERE doc_id = ?1")?;
        for old_id in existing.keys() {
            if !seen_ids.contains(old_id) {
                del_fts.execute(params![old_id])?;
                del_doc.execute(params![old_id])?;
                stats.pruned += 1;
            }
        }
    }

    stats.total_docs = docs.len();
    tx.commit()?;
    Ok(stats)
}

fn tokenize_query(query: &str) -> Vec<String> {
    let sanitized: String = query
        .chars()
        .map(|c| if c.is_alphanumeric() || c == '_' { c } else { ' ' })
        .collect();
    sanitized
        .split_whitespace()
        .map(|t| t.to_lowercase())
        .collect()
}

/// Searches the Vault using Layer 2 `vault-index.sqlite` FTS5 BM25 when populated,
/// automatically falling back to Layer 1 plain-file lexical search if SQLite is absent or empty.
pub fn search_vault(
    vault_root: &Path,
    query: &str,
    filters: &VaultSearchFilters,
    limit: usize,
) -> Result<Vec<ProvenanceEnvelope<VaultSearchHit>>, VaultError> {
    let tokens = tokenize_query(query);
    if tokens.is_empty() || limit == 0 {
        return Ok(Vec::new());
    }
    let cap = limit.clamp(1, 100);

    let Some(jail) = open_existing_vault_root(vault_root)? else {
        return Ok(Vec::new());
    };

    let db_path = ensure_no_symlink_child(&jail, Path::new("vault-index.sqlite"))?;
    if db_path.is_file() {
        if let Some(hits) = try_search_sqlite(&db_path, &tokens, filters, cap)? {
            return Ok(hits);
        }
    }

    search_layer1_fallback(&jail, &tokens, filters, cap)
}

fn try_search_sqlite(
    db_path: &Path,
    tokens: &[String],
    filters: &VaultSearchFilters,
    cap: usize,
) -> Result<Option<Vec<ProvenanceEnvelope<VaultSearchHit>>>, VaultError> {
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
        "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='vault_docs')",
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

    let fts_expr = tokens
        .iter()
        .map(|t| format!("\"{t}\"*"))
        .collect::<Vec<_>>()
        .join(" ");

    let has_tags_col: bool = conn
        .prepare("PRAGMA table_info(vault_docs)")?
        .query_map([], |r| r.get::<_, String>(1))?
        .filter_map(Result::ok)
        .any(|c| c == "tags_json");
    let tags_select = if has_tags_col {
        "d.tags_json"
    } else {
        "'[]'"
    };
    let req_tags: Vec<String> = filters
        .tags
        .iter()
        .map(|t| t.trim().to_ascii_lowercase())
        .filter(|t| !t.is_empty())
        .collect();
    if !req_tags.is_empty() && !has_tags_col {
        return Ok(None);
    }
    let mut tag_clauses = String::new();
    for idx in 0..req_tags.len() {
        let param_num = 8 + idx;
        tag_clauses.push_str(&format!(
            " AND EXISTS (SELECT 1 FROM json_each(d.tags_json) AS jt WHERE lower(jt.value) = ?{param_num})"
        ));
    }
    let sql = format!(
        "SELECT d.doc_id, d.kind, d.harness_id, d.session_id, d.branch, d.worktree_id,
                d.file_path, d.updated_at, f.title,
                snippet(vault_fts, -1, '[', ']', '...', 32) AS snip,
                d.body_md, bm25(vault_fts) AS rank, {tags_select}
         FROM vault_fts f
         JOIN vault_docs d ON d.doc_id = f.doc_id
         WHERE vault_fts MATCH ?1
           AND (?2 IS NULL OR d.harness_id = ?2)
           AND (?3 IS NULL OR d.kind = ?3)
           AND (?4 IS NULL OR d.branch = ?4)
           AND (?5 IS NULL OR d.worktree_id = ?5)
           AND (?6 IS NULL OR d.session_id = ?6){tag_clauses}
         ORDER BY rank ASC, d.updated_at DESC
         LIMIT ?7"
    );
    let mut stmt = conn.prepare(&sql)?;
    let fetch_limit = cap as i64;
    let mut bind_vals: Vec<rusqlite::types::Value> = vec![
        rusqlite::types::Value::Text(fts_expr),
        filters
            .harness_id
            .clone()
            .map(rusqlite::types::Value::Text)
            .unwrap_or(rusqlite::types::Value::Null),
        filters
            .kind
            .clone()
            .map(rusqlite::types::Value::Text)
            .unwrap_or(rusqlite::types::Value::Null),
        filters
            .branch
            .clone()
            .map(rusqlite::types::Value::Text)
            .unwrap_or(rusqlite::types::Value::Null),
        filters
            .worktree_id
            .clone()
            .map(rusqlite::types::Value::Text)
            .unwrap_or(rusqlite::types::Value::Null),
        filters
            .session_id
            .clone()
            .map(rusqlite::types::Value::Text)
            .unwrap_or(rusqlite::types::Value::Null),
        rusqlite::types::Value::Integer(fetch_limit),
    ];
    for t in &req_tags {
        bind_vals.push(rusqlite::types::Value::Text(t.clone()));
    }

    let rows = stmt.query_map(rusqlite::params_from_iter(bind_vals), |r| {
        let doc_id: String = r.get(0)?;
        let kind: String = r.get(1)?;
        let harness_id: String = r.get(2)?;
        let session_id: String = r.get(3)?;
        let branch: String = r.get(4)?;
        let worktree_id: String = r.get(5)?;
        let file_path: String = r.get(6)?;
        let updated_at: String = r.get(7)?;
        let title: String = r.get(8)?;
        let snip: String = r.get(9)?;
        let body_md: String = r.get(10)?;
        let bm25_rank: f64 = r.get(11)?;
        let tags_json: String = r.get(12)?;
        Ok((
            doc_id,
            kind,
            harness_id,
            session_id,
            branch,
            worktree_id,
            file_path,
            updated_at,
            title,
            snip,
            body_md,
            bm25_rank,
            tags_json,
        ))
    })?;

    let mut results = Vec::new();
    for row in rows {
        let (
            doc_id,
            kind,
            harness_id,
            session_id,
            branch,
            worktree_id,
            file_path,
            updated_at,
            title,
            snip,
            body_md,
            bm25_rank,
            _tags_json,
        ) = row?;

        let raw_snippet = if snip.trim().is_empty() {
            &body_md
        } else {
            &snip
        };
        let snippet = scrub_and_cap_text(raw_snippet, MAX_INLINE_TEXT_CHARS);
        let clean_title = scrub_and_cap_text(&title, MAX_INLINE_TEXT_CHARS);
        let provenance = format!("vault:fts5:{kind}:{file_path}");
        let hit = VaultSearchHit {
            doc_id,
            kind,
            title: clean_title,
            snippet,
            file_path,
            branch,
            score: -bm25_rank,
            source_layer: "sqlite_fts5".to_string(),
        };
        results.push(ProvenanceEnvelope::wrap(
            provenance,
            harness_id,
            session_id,
            worktree_id,
            updated_at,
            hit,
        ));
        if results.len() >= cap {
            break;
        }
    }

    Ok(Some(results))
}

fn matches_filters(doc: &ScannedVaultDoc, filters: &VaultSearchFilters) -> bool {
    if let Some(ref h) = filters.harness_id {
        if &doc.harness_id != h {
            return false;
        }
    }
    if let Some(ref k) = filters.kind {
        if &doc.kind != k {
            return false;
        }
    }
    if let Some(ref b) = filters.branch {
        if &doc.branch != b {
            return false;
        }
    }
    if let Some(ref w) = filters.worktree_id {
        if &doc.worktree_id != w {
            return false;
        }
    }
    if let Some(ref s) = filters.session_id {
        if &doc.session_id != s {
            return false;
        }
    }
    if !filters.tags.is_empty() {
        let all_match = filters.tags.iter().all(|req| {
            let req_l = req.trim().to_ascii_lowercase();
            doc.tags.iter().any(|t| t.to_ascii_lowercase() == req_l)
        });
        if !all_match {
            return false;
        }
    }
    true
}

fn search_layer1_fallback(
    jail: &WorkspaceJail,
    tokens: &[String],
    filters: &VaultSearchFilters,
    cap: usize,
) -> Result<Vec<ProvenanceEnvelope<VaultSearchHit>>, VaultError> {
    let docs = scan_layer1_docs(jail)?;
    let mut scored: Vec<(f64, ScannedVaultDoc)> = Vec::new();

    for doc in docs {
        if !matches_filters(&doc, filters) {
            continue;
        }
        let haystack = format!(
            "{}\n{}\n{}\n{}\n{}\n{}\n{}",
            doc.title,
            doc.harness_id,
            doc.branch,
            doc.story_id,
            doc.touched_files.join(" "),
            doc.touched_symbols.join(" "),
            doc.body_md
        )
        .to_lowercase();

        let title_lower = doc.title.to_lowercase();
        let mut total_score = 0.0_f64;
        let mut matched_all = true;

        for tok in tokens {
            let body_hits = haystack.matches(tok.as_str()).count();
            if body_hits == 0 {
                matched_all = false;
                break;
            }
            let title_hits = title_lower.matches(tok.as_str()).count();
            total_score += (body_hits as f64) + (title_hits as f64) * 2.0;
        }

        if matched_all {
            scored.push((total_score, doc));
        }
    }

    scored.sort_by(|a, b| {
        b.0.partial_cmp(&a.0)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| b.1.updated_at.cmp(&a.1.updated_at))
    });
    scored.truncate(cap);

    let results = scored
        .into_iter()
        .map(|(score, doc)| {
            let snippet = scrub_and_cap_text(&doc.body_md, MAX_INLINE_TEXT_CHARS);
            let title = scrub_and_cap_text(&doc.title, MAX_INLINE_TEXT_CHARS);
            let provenance = format!("vault:layer1:{}:{}", doc.kind, doc.file_path);
            let hit = VaultSearchHit {
                doc_id: doc.doc_id,
                kind: doc.kind,
                title,
                snippet,
                file_path: doc.file_path,
                branch: doc.branch,
                score,
                source_layer: "layer1_fallback".to_string(),
            };
            ProvenanceEnvelope::wrap(
                provenance,
                doc.harness_id,
                doc.session_id,
                doc.worktree_id,
                doc.updated_at,
                hit,
            )
        })
        .collect();

    Ok(results)
}
