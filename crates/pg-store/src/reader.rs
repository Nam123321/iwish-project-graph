use crate::lsp_surface::{decode_surface, LspSurfacePayload};
use crate::StoreError;
use rusqlite::{params, Connection, OpenFlags};
use std::path::Path;

/// Returned node match from FTS5 / symbol search.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NodeSearchHit {
    pub qualified_name: String,
    pub label: String,
    pub name: String,
    pub file_path: String,
    pub start_line: i64,
    pub end_line: i64,
}

/// Innermost enclosing symbol record returned by reverse `file:line` lookup.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnclosingSymbolRow {
    pub qualified_name: String,
    pub name: String,
    pub label: String,
    pub file_path: String,
    pub start_line: i64,
    pub end_line: i64,
}

/// Returned neighbor record from edge traversal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NeighborHit {
    pub source_qn: String,
    pub target_qn: String,
    pub edge_type: String,
    pub local_name: String,
    pub url_path: Option<String>,
    pub props_json: String,
}

/// Summary counters for DB health checks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoreStats {
    pub nodes_count: i64,
    pub edges_count: i64,
    pub surfaces_count: i64,
    pub coverage_count: i64,
    pub journal_mode: String,
}

/// Lock-free read-only SQLite connection bypassing daemon IPC for `< 15 ms` CLI/agent queries.
pub struct GraphReader {
    conn: Connection,
    has_fts_segments: bool,
}

fn encode_sqlite_uri_path(path: &Path) -> String {
    let raw = path.to_string_lossy();
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        match ch {
            '%' => out.push_str("%25"),
            '?' => out.push_str("%3F"),
            '#' => out.push_str("%23"),
            c => out.push(c),
        }
    }
    out
}

impl GraphReader {
    /// Opens `db_path` strictly read-only (`SQLITE_OPEN_READ_ONLY | SQLITE_OPEN_NO_MUTEX`).
    /// When no sibling `-wal` file is present and the sealed snapshot uses `DELETE` journal mode,
    /// opens with `?immutable=1` so zero lock files or WAL read-locks are ever taken across concurrent readers.
    pub fn open_immutable_readonly(db_path: &Path) -> Result<Self, StoreError> {
        crate::disable_sqlite_memstatus()?;
        let canon = db_path.canonicalize()?;
        let wal_exists = Path::new(&format!("{}-wal", canon.display())).exists();
        let encoded_path = encode_sqlite_uri_path(&canon);
        let flags =
            OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX | OpenFlags::SQLITE_OPEN_URI;

        let conn = if wal_exists {
            let uri = format!("file:{encoded_path}");
            Connection::open_with_flags(uri, flags)?
        } else {
            let uri_imm = format!("file:{encoded_path}?immutable=1");
            let c = Connection::open_with_flags(uri_imm, flags)?;
            let jm: String = c
                .query_row("PRAGMA journal_mode;", [], |r| r.get(0))
                .unwrap_or_default();
            if jm.eq_ignore_ascii_case("delete") {
                c
            } else {
                drop(c);
                let uri = format!("file:{encoded_path}");
                Connection::open_with_flags(uri, flags)?
            }
        };
        conn.execute_batch("PRAGMA busy_timeout = 5000; PRAGMA query_only = ON;")?;
        let has_fts_segments = conn
            .prepare("PRAGMA table_info(nodes_fts)")
            .and_then(|mut stmt| {
                let names = stmt
                    .query_map([], |r| r.get::<_, String>(1))?
                    .collect::<Result<Vec<_>, _>>()?;
                Ok(names.iter().any(|c| c == "segments"))
            })
            .unwrap_or(false);
        Ok(Self {
            conn,
            has_fts_segments,
        })
    }

    /// Returns `true` when `nodes_fts` includes the `segments` column (`schema_version >= 3`).
    /// Strictly read-only: cached at open time so hot queries pay zero PRAGMA overhead.
    pub fn has_fts_segments_column(&self) -> bool {
        self.has_fts_segments
    }

    fn execute_fts_query(&self, fts_expr: &str, cap: i64) -> Result<Vec<NodeSearchHit>, StoreError> {
        let mut stmt = self.conn.prepare_cached(
            "SELECT n.qualified_name, n.label, n.name, n.file_path, n.start_line, n.end_line
             FROM nodes_fts f
             JOIN nodes n ON n.qualified_name = f.qualified_name
             WHERE nodes_fts MATCH ?1
             ORDER BY bm25(nodes_fts)
             LIMIT ?2",
        )?;
        let rows = stmt
            .query_map(params![fts_expr, cap], |r| {
                Ok(NodeSearchHit {
                    qualified_name: r.get(0)?,
                    label: r.get(1)?,
                    name: r.get(2)?,
                    file_path: r.get(3)?,
                    start_line: r.get(4)?,
                    end_line: r.get(5)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    /// Searches indexed nodes using FTS5 BM25 first, falling back cleanly to prefix match
    /// when special punctuation is queried. On `schema_version = 3` databases, identifier
    /// segments (`camelCase`, `PascalCase`, acronym runs, folded diacritics) are indexed and
    /// searched automatically; `schema_version = 2` read-only snapshots fall back seamlessly.
    pub fn search_nodes(&self, query: &str, limit: usize) -> Result<Vec<NodeSearchHit>, StoreError> {
        self.search_nodes_raw_limit(query, limit.clamp(1, 50))
    }

    /// Searches indexed nodes with a higher cap (`<= 500`) used internally by overlay merging so
    /// tombstoned base nodes do not prematurely truncate caller results.
    pub fn search_nodes_raw_limit(
        &self,
        query: &str,
        limit: usize,
    ) -> Result<Vec<NodeSearchHit>, StoreError> {
        let cap = limit.clamp(1, 500) as i64;
        let has_segments = self.has_fts_segments;

        let folded = pg_core::fold_latin_diacritics(query);
        let sanitized: String = folded
            .chars()
            .map(|c| if c.is_alphanumeric() || c == '_' { c } else { ' ' })
            .collect();
        let raw_tokens: Vec<String> = sanitized
            .split_whitespace()
            .map(|t| t.to_string())
            .collect();

        if raw_tokens.is_empty() {
            return Ok(Vec::new());
        }

        // Exact sanitized quoted prefix query first preserves surgical lookup precision for
        // identifiers with underscores or digits (e.g. `rust_entry_042`) and prevents FTS5
        // syntax errors on reserved keywords (`AND`, `OR`, `NOT`, `NEAR`).
        let raw_expr = raw_tokens
            .iter()
            .map(|t| format!("\"{t}\"*"))
            .collect::<Vec<_>>()
            .join(" ");
        let mut hits = self.execute_fts_query(&raw_expr, cap)?;
        if !hits.is_empty() || !has_segments {
            return Ok(hits);
        }

        // On `schema_version >= 3`, fall back to AND-matched identifier segments
        // (e.g. `"state machine"` or `"OrderStateMachine"` hitting `order state machine`).
        let seg_tokens = pg_core::split_identifier_segments(query);
        if !seg_tokens.is_empty() && seg_tokens != raw_tokens {
            let seg_expr = seg_tokens
                .iter()
                .map(|t| format!("\"{t}\"*"))
                .collect::<Vec<_>>()
                .join(" ");
            hits = self.execute_fts_query(&seg_expr, cap)?;
        }
        Ok(hits)
    }

    /// Resolves the innermost enclosing symbol covering `(file_path, line)` via `idx_nodes_file`
    /// without re-parsing source ASTs.
    pub fn locate_enclosing_symbol(
        &self,
        file_path: &str,
        line: i64,
    ) -> Result<Option<EnclosingSymbolRow>, StoreError> {
        use rusqlite::OptionalExtension;
        let mut stmt = self.conn.prepare_cached(
            "SELECT qualified_name, name, label, file_path, start_line, end_line
             FROM nodes
             WHERE file_path = ?1 AND start_line <= ?2 AND end_line >= ?2
             ORDER BY (end_line - start_line) ASC, start_line DESC, qualified_name ASC
             LIMIT 1",
        )?;
        stmt.query_row(params![file_path, line], |r| {
            Ok(EnclosingSymbolRow {
                qualified_name: r.get(0)?,
                name: r.get(1)?,
                label: r.get(2)?,
                file_path: r.get(3)?,
                start_line: r.get(4)?,
                end_line: r.get(5)?,
            })
        })
        .optional()
        .map_err(StoreError::from)
    }

    /// Returns the indexed SHA-256 hash for a single repo-relative POSIX file path.
    pub fn get_file_hash(&self, rel_path: &str) -> Result<Option<String>, StoreError> {
        use rusqlite::OptionalExtension;
        let mut stmt = self
            .conn
            .prepare_cached("SELECT sha256 FROM file_hashes WHERE rel_path = ?1")?;
        stmt.query_row(params![rel_path], |r| r.get(0))
            .optional()
            .map_err(StoreError::from)
    }

    /// Returns total count of tracked entries in `file_hashes`.
    pub fn file_hashes_count(&self) -> Result<usize, StoreError> {
        let count: i64 = self
            .conn
            .query_row("SELECT COUNT(*) FROM file_hashes", [], |r| r.get(0))?;
        Ok(count.max(0) as usize)
    }

    /// Lists outbound (`outbound = true`) or inbound (`outbound = false`) edges for a symbol QN.
    pub fn get_neighbors(
        &self,
        qualified_name: &str,
        edge_type: Option<&str>,
        outbound: bool,
    ) -> Result<Vec<NeighborHit>, StoreError> {
        let sql = match (outbound, edge_type.is_some()) {
            (true, true) => {
                "SELECT s.qualified_name, t.qualified_name, e.type, e.local_name_gen, e.url_path, e.props_json
                 FROM edges e
                 JOIN nodes s ON s.id = e.source_id
                 JOIN nodes t ON t.id = e.target_id
                 WHERE s.qualified_name = ?1 AND e.type = ?2
                 ORDER BY t.qualified_name"
            }
            (true, false) => {
                "SELECT s.qualified_name, t.qualified_name, e.type, e.local_name_gen, e.url_path, e.props_json
                 FROM edges e
                 JOIN nodes s ON s.id = e.source_id
                 JOIN nodes t ON t.id = e.target_id
                 WHERE s.qualified_name = ?1
                 ORDER BY e.type, t.qualified_name"
            }
            (false, true) => {
                "SELECT s.qualified_name, t.qualified_name, e.type, e.local_name_gen, e.url_path, e.props_json
                 FROM edges e
                 JOIN nodes s ON s.id = e.source_id
                 JOIN nodes t ON t.id = e.target_id
                 WHERE t.qualified_name = ?1 AND e.type = ?2
                 ORDER BY s.qualified_name"
            }
            (false, false) => {
                "SELECT s.qualified_name, t.qualified_name, e.type, e.local_name_gen, e.url_path, e.props_json
                 FROM edges e
                 JOIN nodes s ON s.id = e.source_id
                 JOIN nodes t ON t.id = e.target_id
                 WHERE t.qualified_name = ?1
                 ORDER BY e.type, s.qualified_name"
            }
        };
        let mut stmt = self.conn.prepare_cached(sql)?;
        let map_row = |r: &rusqlite::Row<'_>| {
            Ok(NeighborHit {
                source_qn: r.get(0)?,
                target_qn: r.get(1)?,
                edge_type: r.get(2)?,
                local_name: r.get(3)?,
                url_path: r.get(4)?,
                props_json: r.get(5)?,
            })
        };
        let rows = if let Some(et) = edge_type {
            stmt.query_map(params![qualified_name, et], map_row)?
                .collect::<Result<Vec<_>, _>>()?
        } else {
            stmt.query_map(params![qualified_name], map_row)?
                .collect::<Result<Vec<_>, _>>()?
        };
        Ok(rows)
    }

    pub fn get_meta(&self, key: &str) -> Result<Option<String>, StoreError> {
        use rusqlite::OptionalExtension;
        self.conn
            .query_row("SELECT v FROM store_meta WHERE k = ?1", params![key], |r| {
                r.get(0)
            })
            .optional()
            .map_err(StoreError::from)
    }

    pub fn get_lsp_surface_sha(&self, rel_path: &str) -> Result<Option<String>, StoreError> {
        let mut stmt = self
            .conn
            .prepare_cached("SELECT surface_sha FROM lsp_surface WHERE rel_path = ?1")?;
        let mut rows = stmt.query(params![rel_path])?;
        if let Some(row) = rows.next()? {
            Ok(Some(row.get(0)?))
        } else {
            Ok(None)
        }
    }

    pub fn read_lsp_surface(
        &self,
        rel_path: &str,
    ) -> Result<Option<LspSurfacePayload>, StoreError> {
        let mut stmt = self.conn.prepare_cached(
            "SELECT codec_version, defs_zstd FROM lsp_surface WHERE rel_path = ?1",
        )?;
        let mut rows = stmt.query(params![rel_path])?;
        if let Some(row) = rows.next()? {
            let ver: i64 = row.get(0)?;
            let blob: Vec<u8> = row.get(1)?;
            let payload = decode_surface(ver as u32, &blob)?;
            Ok(Some(payload))
        } else {
            Ok(None)
        }
    }

    pub fn get_stats(&self) -> Result<StoreStats, StoreError> {
        let nodes_count: i64 =
            self.conn
                .query_row("SELECT COUNT(*) FROM nodes", [], |r| r.get(0))?;
        let edges_count: i64 =
            self.conn
                .query_row("SELECT COUNT(*) FROM edges", [], |r| r.get(0))?;
        let surfaces_count: i64 =
            self.conn
                .query_row("SELECT COUNT(*) FROM lsp_surface", [], |r| r.get(0))?;
        let coverage_count: i64 =
            self.conn
                .query_row("SELECT COUNT(*) FROM index_coverage", [], |r| r.get(0))?;
        let journal_mode: String =
            self.conn
                .query_row("PRAGMA journal_mode", [], |r| r.get(0))?;
        Ok(StoreStats {
            nodes_count,
            edges_count,
            surfaces_count,
            coverage_count,
            journal_mode,
        })
    }

    /// Returns all tracked file hashes in deterministic `rel_path` order.
    pub fn list_file_hashes(&self) -> Result<Vec<(String, String)>, StoreError> {
        let mut stmt = self
            .conn
            .prepare_cached("SELECT rel_path, sha256 FROM file_hashes ORDER BY rel_path")?;
        let mut rows = stmt.query([])?;
        let mut out = Vec::new();
        while let Some(r) = rows.next()? {
            out.push((r.get(0)?, r.get(1)?));
        }
        Ok(out)
    }

    /// Returns all tombstoned relative paths in deterministic order.
    pub fn list_tombstones(&self) -> Result<Vec<String>, StoreError> {
        let mut stmt = self
            .conn
            .prepare_cached("SELECT rel_path FROM tombstones ORDER BY rel_path")?;
        let mut rows = stmt.query([])?;
        let mut out = Vec::new();
        while let Some(r) = rows.next()? {
            out.push(r.get(0)?);
        }
        Ok(out)
    }

    /// Exposes underlying read-only connection strictly for invariant verification queries.
    pub fn connection(&self) -> &Connection {
        &self.conn
    }
}
