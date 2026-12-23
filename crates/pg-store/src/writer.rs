use crate::lsp_surface::{compress_blob, EncodedSurface};
use crate::schema::init_schema;
use crate::StoreError;
use rusqlite::{params, Connection};
use std::collections::HashMap;
use std::fs::{self, File, OpenOptions};
use std::path::{Path, PathBuf};

/// Input record for inserting or updating a graph node.
#[derive(Debug, Clone)]
pub struct NodeInput {
    pub label: String,
    pub name: String,
    pub qualified_name: String,
    pub file_path: String,
    pub start_line: i64,
    pub end_line: i64,
    pub props_json: String,
    pub doc_text: String,
}

/// Input record for inserting an edge keyed by `(source_qn, target_qn, edge_type, local_name)`.
#[derive(Debug, Clone)]
pub struct EdgeInput {
    pub source_qn: String,
    pub target_qn: String,
    pub edge_type: String,
    pub url_path: Option<String>,
    pub local_name: Option<String>,
    pub props_json: String,
}

/// Input record for optional compiler-verified SCIP overlay edges.
#[derive(Debug, Clone)]
pub struct ScipEdgeInput {
    pub source_qn: String,
    pub target_qn: String,
    pub edge_type: String,
    pub local_name: String,
    pub props_json: String,
}

/// Input record for `file_hashes`.
#[derive(Debug, Clone)]
pub struct FileHashInput {
    pub rel_path: String,
    pub sha256: String,
    pub mtime_ns: i64,
    pub size_bytes: i64,
    pub lang: String,
}

/// Input record for `index_coverage`.
#[derive(Debug, Clone)]
pub struct CoverageInput {
    pub rel_path: String,
    pub kind: String,
    pub detail: String,
}

/// Input record for `annotations`.
#[derive(Debug, Clone)]
pub struct AnnotationInput {
    pub namespace: String,
    pub key: String,
    pub file_path: String,
    pub line: i64,
    pub target_qn: Option<String>,
}

/// Input record for runtime `observed_calls` keyed by repo-relative QNs.
#[derive(Debug, Clone)]
pub struct ObservedCallInput {
    pub caller_qn: String,
    pub callee_qn: String,
    pub label: String,
    pub hit_count: i64,
    pub last_seen: String,
}

/// Single-writer serialized SQLite store supporting WAL transactions and atomic `DELETE`-mode sealing.
pub struct GraphWriter {
    conn: Connection,
    db_path: PathBuf,
    _lock_file: File,
}

impl GraphWriter {
    /// Acquires an exclusive advisory lock, creates parent dirs, and opens RW WAL SQLite store.
    pub fn open(db_path: &Path) -> Result<Self, StoreError> {
        crate::disable_sqlite_memstatus()?;
        if let Some(parent) = db_path.parent() {
            fs::create_dir_all(parent)?;
        }
        let lock_path = PathBuf::from(format!("{}.writer.lock", db_path.display()));
        let lock_file = OpenOptions::new()
            .create(true)
            .read(true)
            .write(true)
            .truncate(false)
            .open(&lock_path)?;
        lock_file.lock()?;

        let conn = Connection::open(db_path)?;
        conn.execute_batch(
            "PRAGMA foreign_keys = ON;
             PRAGMA busy_timeout = 5000;
             PRAGMA journal_mode = WAL;
             PRAGMA synchronous = NORMAL;",
        )?;
        init_schema(&conn)?;

        Ok(Self {
            conn,
            db_path: db_path.to_path_buf(),
            _lock_file: lock_file,
        })
    }

    pub fn db_path(&self) -> &Path {
        &self.db_path
    }

    /// Mutable access to the underlying locked SQLite connection for atomic extensions.
    pub fn connection_mut(&mut self) -> &mut Connection {
        &mut self.conn
    }

    /// Upserts nodes (compressing `props` via Zstd if > 256 bytes) and updates `nodes_fts`.
    pub fn upsert_nodes(&mut self, nodes: &[NodeInput]) -> Result<usize, StoreError> {
        let has_segments = self
            .conn
            .prepare("PRAGMA table_info(nodes_fts)")?
            .query_map([], |r| r.get::<_, String>(1))?
            .filter_map(Result::ok)
            .any(|col| col == "segments");
        let tx = self.conn.transaction()?;
        {
            let mut stmt = tx.prepare_cached(
                "INSERT INTO nodes (label, name, qualified_name, file_path, start_line, end_line, props_zstd, props_json)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
                 ON CONFLICT(qualified_name) DO UPDATE SET
                   label=excluded.label,
                   name=excluded.name,
                   file_path=excluded.file_path,
                   start_line=excluded.start_line,
                   end_line=excluded.end_line,
                   props_zstd=excluded.props_zstd,
                   props_json=excluded.props_json",
            )?;
            let mut del_fts =
                tx.prepare_cached("DELETE FROM nodes_fts WHERE qualified_name = ?1")?;
            let ins_fts_sql = if has_segments {
                "INSERT INTO nodes_fts (name, qualified_name, label, file_path, doc_text, segments)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)"
            } else {
                "INSERT INTO nodes_fts (name, qualified_name, label, file_path, doc_text)
                 VALUES (?1, ?2, ?3, ?4, ?5)"
            };
            let mut ins_fts = tx.prepare_cached(ins_fts_sql)?;

            for n in nodes {
                let (props_zstd, props_inline): (Option<Vec<u8>>, &str) =
                    if n.props_json.len() > 256 {
                        let compressed = compress_blob(n.props_json.as_bytes())?;
                        (Some(compressed), "{}")
                    } else if n.props_json.trim().is_empty() {
                        (None, "{}")
                    } else {
                        (None, n.props_json.as_str())
                    };
                stmt.execute(params![
                    n.label,
                    n.name,
                    n.qualified_name,
                    n.file_path,
                    n.start_line,
                    n.end_line,
                    props_zstd,
                    props_inline,
                ])?;
                del_fts.execute(params![n.qualified_name])?;
                if has_segments {
                    let segments = pg_core::build_node_segments(
                        &n.name,
                        &n.qualified_name,
                        &n.file_path,
                    );
                    ins_fts.execute(params![
                        n.name,
                        n.qualified_name,
                        n.label,
                        n.file_path,
                        n.doc_text,
                        segments,
                    ])?;
                } else {
                    ins_fts.execute(params![
                        n.name,
                        n.qualified_name,
                        n.label,
                        n.file_path,
                        n.doc_text,
                    ])?;
                }
            }
        }
        Self::bump_mutation_gen(&tx)?;
        tx.commit()?;
        Ok(nodes.len())
    }

    /// Idempotently upserts compiler-verified SCIP overlay edges inside an existing transaction.
    /// Returns `(changed_rows, skipped_missing_endpoints)`.
    pub fn upsert_scip_edges_in_tx(
        tx: &rusqlite::Transaction<'_>,
        edges: &[ScipEdgeInput],
    ) -> Result<(usize, usize), StoreError> {
        if edges.is_empty() {
            return Ok((0, 0));
        }
        let mut qn_cache: HashMap<&str, Option<i64>> = HashMap::new();
        let mut changed = 0usize;
        let mut skipped_missing = 0usize;
        {
            let mut lookup =
                tx.prepare_cached("SELECT id FROM nodes WHERE qualified_name = ?1")?;
            let mut find_existing = tx.prepare_cached(
                "SELECT props_json FROM edges
                 WHERE source_id = ?1 AND target_id = ?2 AND type = ?3 AND local_name_gen = ?4",
            )?;
            let mut ins = tx.prepare_cached(
                "INSERT INTO edges (source_id, target_id, type, url_path, local_name_gen, props_json)
                 VALUES (?1, ?2, ?3, NULL, ?4, ?5)
                 ON CONFLICT(source_id, target_id, type, local_name_gen) DO UPDATE SET
                   props_json = excluded.props_json",
            )?;

            for e in edges {
                let src_id = if let Some(&cached) = qn_cache.get(e.source_qn.as_str()) {
                    cached
                } else {
                    let found: Option<i64> = lookup
                        .query_row(params![e.source_qn], |r| r.get(0))
                        .ok();
                    qn_cache.insert(e.source_qn.as_str(), found);
                    found
                };
                let tgt_id = if let Some(&cached) = qn_cache.get(e.target_qn.as_str()) {
                    cached
                } else {
                    let found: Option<i64> = lookup
                        .query_row(params![e.target_qn], |r| r.get(0))
                        .ok();
                    qn_cache.insert(e.target_qn.as_str(), found);
                    found
                };
                let (Some(src), Some(tgt)) = (src_id, tgt_id) else {
                    skipped_missing += 1;
                    continue;
                };
                let local_gen = if e.edge_type == "IMPORTS" {
                    e.local_name.as_str()
                } else {
                    ""
                };
                let props = if e.props_json.trim().is_empty() {
                    "{}"
                } else {
                    e.props_json.as_str()
                };
                let existing: Option<String> = find_existing
                    .query_row(params![src, tgt, e.edge_type, local_gen], |r| r.get(0))
                    .ok();
                if let Some(ref prev_props) = existing {
                    // Never overwrite existing AST/non-SCIP edge provenance on key collision;
                    // only update rows already owned by `scip_overlay` when content changed.
                    if prev_props == props || !prev_props.contains("\"provenance\":\"scip_overlay\"") {
                        continue;
                    }
                }
                ins.execute(params![src, tgt, e.edge_type, local_gen, props])?;
                changed += 1;
            }
        }
        Ok((changed, skipped_missing))
    }

    /// Idempotently upserts compiler-verified SCIP overlay edges when both endpoints exist.
    /// Returns the number of newly inserted or updated rows.
    pub fn upsert_scip_edges(&mut self, edges: &[ScipEdgeInput]) -> Result<usize, StoreError> {
        if edges.is_empty() {
            return Ok(0);
        }
        let tx = self.conn.transaction()?;
        let (changed, _) = Self::upsert_scip_edges_in_tx(&tx, edges)?;
        if changed > 0 {
            Self::bump_mutation_gen(&tx)?;
        }
        tx.commit()?;
        Ok(changed)
    }

    /// Upserts edges enforcing `local_name_gen` uniqueness (`#768`) for `IMPORTS` edges.
    pub fn upsert_edges(&mut self, edges: &[EdgeInput]) -> Result<usize, StoreError> {
        let tx = self.conn.transaction()?;
        let mut qn_cache: HashMap<&str, i64> = HashMap::new();
        let mut inserted = 0usize;

        {
            let mut lookup =
                tx.prepare_cached("SELECT id FROM nodes WHERE qualified_name = ?1")?;
            let mut ins = tx.prepare_cached(
                "INSERT INTO edges (source_id, target_id, type, url_path, local_name_gen, props_json)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)
                 ON CONFLICT(source_id, target_id, type, local_name_gen) DO UPDATE SET
                   url_path=excluded.url_path,
                   props_json=excluded.props_json",
            )?;

            for e in edges {
                let src_id = if let Some(&id) = qn_cache.get(e.source_qn.as_str()) {
                    id
                } else {
                    let id: i64 = lookup.query_row(params![e.source_qn], |r| r.get(0))?;
                    qn_cache.insert(e.source_qn.as_str(), id);
                    id
                };
                let tgt_id = if let Some(&id) = qn_cache.get(e.target_qn.as_str()) {
                    id
                } else {
                    let id: i64 = lookup.query_row(params![e.target_qn], |r| r.get(0))?;
                    qn_cache.insert(e.target_qn.as_str(), id);
                    id
                };

                let local_gen = if e.edge_type == "IMPORTS" {
                    e.local_name.as_deref().unwrap_or("")
                } else {
                    ""
                };
                let props = if e.props_json.trim().is_empty() {
                    "{}"
                } else {
                    e.props_json.as_str()
                };
                ins.execute(params![
                    src_id,
                    tgt_id,
                    e.edge_type,
                    e.url_path,
                    local_gen,
                    props,
                ])?;
                inserted += 1;
            }
        }
        Self::bump_mutation_gen(&tx)?;
        tx.commit()?;
        Ok(inserted)
    }

    pub fn upsert_lsp_surface(
        &mut self,
        rel_path: &str,
        surface: &EncodedSurface,
        config_ctx: &str,
    ) -> Result<(), StoreError> {
        let tx = self.conn.transaction()?;
        tx.execute(
            "INSERT INTO lsp_surface (rel_path, surface_sha, codec_version, defs_zstd, ref_bloom, config_ctx)
             VALUES (?1, ?2, ?3, ?4, NULL, ?5)
             ON CONFLICT(rel_path) DO UPDATE SET
               surface_sha=excluded.surface_sha,
               codec_version=excluded.codec_version,
               defs_zstd=excluded.defs_zstd,
               config_ctx=excluded.config_ctx",
            params![
                rel_path,
                surface.surface_sha,
                surface.codec_version as i64,
                surface.defs_zstd,
                config_ctx,
            ],
        )?;
        Self::bump_mutation_gen(&tx)?;
        tx.commit()?;
        Ok(())
    }

    pub fn upsert_file_hashes(&mut self, rows: &[FileHashInput]) -> Result<(), StoreError> {
        let tx = self.conn.transaction()?;
        {
            let mut stmt = tx.prepare_cached(
                "INSERT INTO file_hashes (rel_path, sha256, mtime_ns, size_bytes, lang)
                 VALUES (?1, ?2, ?3, ?4, ?5)
                 ON CONFLICT(rel_path) DO UPDATE SET
                   sha256=excluded.sha256,
                   mtime_ns=excluded.mtime_ns,
                   size_bytes=excluded.size_bytes,
                   lang=excluded.lang",
            )?;
            for r in rows {
                stmt.execute(params![r.rel_path, r.sha256, r.mtime_ns, r.size_bytes, r.lang])?;
            }
        }
        Self::bump_mutation_gen(&tx)?;
        tx.commit()?;
        Ok(())
    }

    pub fn upsert_coverage(&mut self, rows: &[CoverageInput]) -> Result<(), StoreError> {
        let tx = self.conn.transaction()?;
        {
            let mut stmt = tx.prepare_cached(
                "INSERT INTO index_coverage (rel_path, kind, detail)
                 VALUES (?1, ?2, ?3)
                 ON CONFLICT(rel_path, kind) DO UPDATE SET detail=excluded.detail",
            )?;
            for r in rows {
                stmt.execute(params![r.rel_path, r.kind, r.detail])?;
            }
        }
        Self::bump_mutation_gen(&tx)?;
        tx.commit()?;
        Ok(())
    }

    pub fn upsert_annotations(&mut self, rows: &[AnnotationInput]) -> Result<usize, StoreError> {
        let tx = self.conn.transaction()?;
        {
            let mut stmt = tx.prepare_cached(
                "INSERT INTO annotations (namespace, key, file_path, line, target_qn)
                 VALUES (?1, ?2, ?3, ?4, ?5)
                 ON CONFLICT(namespace, key, file_path, line) DO UPDATE SET
                   target_qn=COALESCE(excluded.target_qn, annotations.target_qn)",
            )?;
            for r in rows {
                stmt.execute(params![r.namespace, r.key, r.file_path, r.line, r.target_qn])?;
            }
        }
        Self::bump_mutation_gen(&tx)?;
        tx.commit()?;
        Ok(rows.len())
    }

    pub fn upsert_observed_calls(&mut self, rows: &[ObservedCallInput]) -> Result<(), StoreError> {
        let tx = self.conn.transaction()?;
        {
            let mut stmt = tx.prepare_cached(
                "INSERT INTO observed_calls (caller_qn, callee_qn, label, hit_count, last_seen)
                 VALUES (?1, ?2, ?3, ?4, ?5)
                 ON CONFLICT(caller_qn, callee_qn, label) DO UPDATE SET
                   hit_count = observed_calls.hit_count + excluded.hit_count,
                   last_seen = excluded.last_seen",
            )?;
            for r in rows {
                stmt.execute(params![
                    r.caller_qn,
                    r.callee_qn,
                    r.label,
                    r.hit_count,
                    r.last_seen,
                ])?;
            }
        }
        Self::bump_mutation_gen(&tx)?;
        tx.commit()?;
        Ok(())
    }

    pub fn upsert_tombstones(&mut self, rel_paths: &[(&str, &str)]) -> Result<(), StoreError> {
        let tx = self.conn.transaction()?;
        {
            let mut stmt = tx.prepare_cached(
                "INSERT INTO tombstones (rel_path, reason)
                 VALUES (?1, ?2)
                 ON CONFLICT(rel_path) DO UPDATE SET reason=excluded.reason",
            )?;
            for (rel_path, reason) in rel_paths {
                stmt.execute(params![rel_path, reason])?;
            }
        }
        Self::bump_mutation_gen(&tx)?;
        tx.commit()?;
        Ok(())
    }

    /// Truncates the WAL checkpoint under `synchronous = FULL`, switches `journal_mode`
    /// cleanly to `DELETE`, verifies the resulting mode, and removes orphaned WAL sidecars.
    pub fn seal_to_delete_mode(&self) -> Result<(), StoreError> {
        self.conn.execute_batch("PRAGMA synchronous = FULL;")?;
        self.conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);")?;
        let mode: String = self
            .conn
            .query_row("PRAGMA journal_mode = DELETE;", [], |r| r.get(0))?;
        if !mode.eq_ignore_ascii_case("delete") {
            return Err(StoreError::SealFailed(mode));
        }
        self.conn.execute_batch("PRAGMA optimize;")?;
        Ok(())
    }

    pub fn connection(&self) -> &Connection {
        &self.conn
    }

    /// Carries forward persisted runtime ingestion state (`observed_calls`, `diagnostics`,
    /// external non-AST annotations such as `ingest` / SARIF, and `ingest_*` idempotency keys)
    /// from an existing database snapshot into this writer inside a single transaction.
    pub fn carry_forward_ingest_state(&mut self, prev_db_path: &Path) -> Result<(), StoreError> {
        if !prev_db_path.is_file() {
            return Ok(());
        }
        let prev = crate::GraphReader::open_immutable_readonly(prev_db_path)?;
        let prev_conn = prev.connection();

        let mut obs_stmt = prev_conn.prepare(
            "SELECT caller_qn, callee_qn, label, hit_count, last_seen FROM observed_calls",
        )?;
        let obs_rows: Vec<(String, String, String, i64, String)> = obs_stmt
            .query_map([], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))
            })?
            .collect::<Result<Vec<_>, _>>()?;

        struct CarriedDiagRow {
            tool: String,
            rule_id: String,
            severity: String,
            file_path: String,
            line: i64,
            target_qn: Option<String>,
            message: String,
        }
        let mut diag_stmt = prev_conn.prepare(
            "SELECT tool, rule_id, severity, file_path, line, target_qn, message FROM diagnostics",
        )?;
        let diag_rows: Vec<CarriedDiagRow> = diag_stmt
            .query_map([], |r| {
                Ok(CarriedDiagRow {
                    tool: r.get(0)?,
                    rule_id: r.get(1)?,
                    severity: r.get(2)?,
                    file_path: r.get(3)?,
                    line: r.get(4)?,
                    target_qn: r.get(5)?,
                    message: r.get(6)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;

        let mut ann_stmt = prev_conn.prepare(
            "SELECT namespace, key, file_path, line, target_qn
             FROM annotations
             WHERE namespace LIKE 'ingest%'
                OR namespace = 'sarif'
                OR namespace = 'runtime'
                OR EXISTS (
                    SELECT 1 FROM store_meta m
                    WHERE m.k = ('ingest_ns:' || annotations.namespace)
                )",
        )?;
        let ann_rows: Vec<(String, String, String, i64, Option<String>)> = ann_stmt
            .query_map([], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))
            })?
            .collect::<Result<Vec<_>, _>>()?;

        let mut meta_stmt = prev_conn.prepare(
            "SELECT k, v FROM store_meta WHERE k LIKE 'ingest_%'",
        )?;
        let meta_rows: Vec<(String, String)> = meta_stmt
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<Result<Vec<_>, _>>()?;

        let mut scip_stmt = prev_conn.prepare(
            "SELECT s.qualified_name, t.qualified_name, e.type, e.local_name_gen, e.props_json
             FROM edges e
             JOIN nodes s ON s.id = e.source_id
             JOIN nodes t ON t.id = e.target_id
             WHERE e.props_json LIKE '%\"provenance\":\"scip_overlay\"%'",
        )?;
        let scip_rows: Vec<ScipEdgeInput> = scip_stmt
            .query_map([], |r| {
                Ok(ScipEdgeInput {
                    source_qn: r.get(0)?,
                    target_qn: r.get(1)?,
                    edge_type: r.get(2)?,
                    local_name: r.get(3)?,
                    props_json: r.get(4)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;

        drop(obs_stmt);
        drop(diag_stmt);
        drop(ann_stmt);
        drop(meta_stmt);
        drop(scip_stmt);
        drop(prev);

        if obs_rows.is_empty()
            && diag_rows.is_empty()
            && ann_rows.is_empty()
            && meta_rows.is_empty()
            && scip_rows.is_empty()
        {
            return Ok(());
        }

        if !scip_rows.is_empty() {
            let _ = self.upsert_scip_edges(&scip_rows)?;
        }

        if obs_rows.is_empty()
            && diag_rows.is_empty()
            && ann_rows.is_empty()
            && meta_rows.is_empty()
        {
            return Ok(());
        }

        let tx = self.conn.transaction()?;
        {
            let mut ins_obs = tx.prepare_cached(
                "INSERT INTO observed_calls (caller_qn, callee_qn, label, hit_count, last_seen)
                 VALUES (?1, ?2, ?3, ?4, ?5)
                 ON CONFLICT(caller_qn, callee_qn, label) DO UPDATE SET
                   hit_count = MAX(observed_calls.hit_count, excluded.hit_count),
                   last_seen = excluded.last_seen",
            )?;
            for (c1, c2, lbl, hc, ls) in obs_rows {
                ins_obs.execute(params![c1, c2, lbl, hc, ls])?;
            }

            let mut exists_diag = tx.prepare_cached(
                "SELECT COUNT(*) FROM diagnostics
                 WHERE tool = ?1 AND rule_id = ?2 AND severity = ?3
                   AND file_path = ?4 AND line = ?5 AND message = ?6",
            )?;
            let mut ins_diag = tx.prepare_cached(
                "INSERT INTO diagnostics (tool, rule_id, severity, file_path, line, target_qn, message)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            )?;
            for row in diag_rows {
                let count: i64 = exists_diag.query_row(
                    params![row.tool, row.rule_id, row.severity, row.file_path, row.line, row.message],
                    |r| r.get(0),
                )?;
                if count == 0 {
                    ins_diag.execute(params![
                        row.tool,
                        row.rule_id,
                        row.severity,
                        row.file_path,
                        row.line,
                        row.target_qn,
                        row.message
                    ])?;
                }
            }

            let mut ins_ann = tx.prepare_cached(
                "INSERT INTO annotations (namespace, key, file_path, line, target_qn)
                 VALUES (?1, ?2, ?3, ?4, ?5)
                 ON CONFLICT(namespace, key, file_path, line) DO UPDATE SET
                   target_qn = COALESCE(excluded.target_qn, annotations.target_qn)",
            )?;
            for (ns, k, fp, ln, tqn) in ann_rows {
                ins_ann.execute(params![ns, k, fp, ln, tqn])?;
            }

            let mut ins_meta = tx.prepare_cached(
                "INSERT INTO store_meta(k, v) VALUES (?1, ?2)
                 ON CONFLICT(k) DO UPDATE SET v = excluded.v",
            )?;
            for (k, v) in meta_rows {
                ins_meta.execute(params![k, v])?;
            }
        }
        Self::bump_mutation_gen(&tx)?;
        tx.commit()?;
        Ok(())
    }

    pub fn bump_mutation_gen(conn: &Connection) -> Result<(), StoreError> {
        use rusqlite::OptionalExtension;
        let cur: Option<String> = conn
            .query_row(
                "SELECT v FROM store_meta WHERE k = 'mutation_gen'",
                [],
                |r| r.get(0),
            )
            .optional()?;
        let next = cur
            .as_deref()
            .and_then(|s| s.parse::<u64>().ok())
            .unwrap_or(0)
            .saturating_add(1);
        conn.execute(
            "INSERT INTO store_meta(k, v) VALUES ('mutation_gen', ?1)
             ON CONFLICT(k) DO UPDATE SET v = excluded.v",
            params![next.to_string()],
        )?;
        Ok(())
    }

    pub fn set_meta(&mut self, key: &str, value: &str) -> Result<(), StoreError> {
        let tx = self.conn.transaction()?;
        tx.execute(
            "INSERT INTO store_meta(k, v) VALUES (?1, ?2)
             ON CONFLICT(k) DO UPDATE SET v = excluded.v",
            params![key, value],
        )?;
        Self::bump_mutation_gen(&tx)?;
        tx.commit()?;
        Ok(())
    }
}
