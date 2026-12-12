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

/// Returned neighbor record from edge traversal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NeighborHit {
    pub source_qn: String,
    pub target_qn: String,
    pub edge_type: String,
    pub local_name: String,
    pub url_path: Option<String>,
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
}

impl GraphReader {
    /// Opens `db_path` strictly read-only (`SQLITE_OPEN_READ_ONLY | SQLITE_OPEN_NO_MUTEX`).
    /// When no sibling `-wal` file is present (sealed snapshot), attaches `?immutable=1`
    /// so zero lock files or WAL read-locks are ever taken across concurrent readers.
    pub fn open_immutable_readonly(db_path: &Path) -> Result<Self, StoreError> {
        let canon = db_path.canonicalize()?;
        let wal_exists = Path::new(&format!("{}-wal", canon.display())).exists();
        let flags =
            OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX | OpenFlags::SQLITE_OPEN_URI;

        let conn = if wal_exists {
            let uri = format!("file:{}", canon.display());
            Connection::open_with_flags(uri, flags)?
        } else {
            let uri = format!("file:{}?immutable=1", canon.display());
            Connection::open_with_flags(uri, flags)?
        };
        conn.execute_batch("PRAGMA query_only = ON;")?;
        Ok(Self { conn })
    }

    /// Searches indexed nodes using FTS5 BM25 first, falling back cleanly to prefix match
    /// when special punctuation is queried.
    pub fn search_nodes(&self, query: &str, limit: usize) -> Result<Vec<NodeSearchHit>, StoreError> {
        let cap = limit.clamp(1, 50) as i64;
        let sanitized: String = query
            .chars()
            .map(|c| if c.is_alphanumeric() || c == '_' { c } else { ' ' })
            .collect();
        let tokens: Vec<&str> = sanitized.split_whitespace().collect();

        if tokens.is_empty() {
            return Ok(Vec::new());
        }

        let fts_expr = tokens
            .iter()
            .map(|t| format!("{t}*"))
            .collect::<Vec<_>>()
            .join(" ");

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

    /// Lists outbound (`outbound = true`) or inbound (`outbound = false`) edges for a symbol QN.
    pub fn get_neighbors(
        &self,
        qualified_name: &str,
        edge_type: Option<&str>,
        outbound: bool,
    ) -> Result<Vec<NeighborHit>, StoreError> {
        let sql = match (outbound, edge_type.is_some()) {
            (true, true) => {
                "SELECT s.qualified_name, t.qualified_name, e.type, e.local_name_gen, e.url_path
                 FROM edges e
                 JOIN nodes s ON s.id = e.source_id
                 JOIN nodes t ON t.id = e.target_id
                 WHERE s.qualified_name = ?1 AND e.type = ?2
                 ORDER BY t.qualified_name"
            }
            (true, false) => {
                "SELECT s.qualified_name, t.qualified_name, e.type, e.local_name_gen, e.url_path
                 FROM edges e
                 JOIN nodes s ON s.id = e.source_id
                 JOIN nodes t ON t.id = e.target_id
                 WHERE s.qualified_name = ?1
                 ORDER BY e.type, t.qualified_name"
            }
            (false, true) => {
                "SELECT s.qualified_name, t.qualified_name, e.type, e.local_name_gen, e.url_path
                 FROM edges e
                 JOIN nodes s ON s.id = e.source_id
                 JOIN nodes t ON t.id = e.target_id
                 WHERE t.qualified_name = ?1 AND e.type = ?2
                 ORDER BY s.qualified_name"
            }
            (false, false) => {
                "SELECT s.qualified_name, t.qualified_name, e.type, e.local_name_gen, e.url_path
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

    /// Exposes underlying read-only connection strictly for invariant verification queries.
    pub fn connection(&self) -> &Connection {
        &self.conn
    }
}
