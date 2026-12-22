use crate::StoreError;
use rusqlite::Connection;

const SCHEMA_SQL: &str = r#"
CREATE TABLE IF NOT EXISTS store_meta (
  k TEXT PRIMARY KEY,
  v TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS file_hashes (
  rel_path TEXT PRIMARY KEY,
  sha256 TEXT NOT NULL,
  mtime_ns INTEGER NOT NULL DEFAULT 0,
  size_bytes INTEGER NOT NULL DEFAULT 0,
  lang TEXT NOT NULL DEFAULT ''
);

CREATE TABLE IF NOT EXISTS nodes (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  label TEXT NOT NULL,
  name TEXT NOT NULL,
  qualified_name TEXT NOT NULL UNIQUE,
  file_path TEXT NOT NULL DEFAULT '',
  start_line INTEGER NOT NULL DEFAULT 0,
  end_line INTEGER NOT NULL DEFAULT 0,
  props_zstd BLOB,
  props_json TEXT NOT NULL DEFAULT '{}'
);
CREATE INDEX IF NOT EXISTS idx_nodes_file ON nodes(file_path);
CREATE INDEX IF NOT EXISTS idx_nodes_label_name ON nodes(label, name);

CREATE TABLE IF NOT EXISTS edges (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  source_id INTEGER NOT NULL REFERENCES nodes(id) ON DELETE CASCADE,
  target_id INTEGER NOT NULL REFERENCES nodes(id) ON DELETE CASCADE,
  type TEXT NOT NULL,
  url_path TEXT DEFAULT NULL,
  local_name_gen TEXT NOT NULL DEFAULT '',
  props_json TEXT NOT NULL DEFAULT '{}',
  UNIQUE(source_id, target_id, type, local_name_gen)
);
CREATE INDEX IF NOT EXISTS idx_edges_src_type ON edges(source_id, type);
CREATE INDEX IF NOT EXISTS idx_edges_tgt_type ON edges(target_id, type);
CREATE INDEX IF NOT EXISTS idx_edges_type_src ON edges(type, source_id);
CREATE INDEX IF NOT EXISTS idx_edges_url_path ON edges(url_path) WHERE url_path IS NOT NULL;

CREATE TABLE IF NOT EXISTS lsp_surface (
  rel_path TEXT PRIMARY KEY,
  surface_sha TEXT NOT NULL,
  codec_version INTEGER NOT NULL DEFAULT 2,
  defs_zstd BLOB NOT NULL,
  ref_bloom BLOB DEFAULT NULL,
  config_ctx TEXT NOT NULL DEFAULT ''
);

CREATE TABLE IF NOT EXISTS index_coverage (
  rel_path TEXT NOT NULL,
  kind TEXT NOT NULL,
  detail TEXT NOT NULL DEFAULT '',
  PRIMARY KEY (rel_path, kind)
);

CREATE TABLE IF NOT EXISTS annotations (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  namespace TEXT NOT NULL,
  key TEXT NOT NULL,
  file_path TEXT NOT NULL,
  line INTEGER NOT NULL DEFAULT 0,
  target_qn TEXT DEFAULT NULL,
  UNIQUE(namespace, key, file_path, line)
);
CREATE INDEX IF NOT EXISTS idx_annotations_ns_key ON annotations(namespace, key);

CREATE TABLE IF NOT EXISTS observed_calls (
  caller_qn TEXT NOT NULL,
  callee_qn TEXT NOT NULL,
  label TEXT NOT NULL DEFAULT '',
  hit_count INTEGER NOT NULL DEFAULT 1,
  last_seen TEXT NOT NULL,
  PRIMARY KEY (caller_qn, callee_qn, label)
);

CREATE TABLE IF NOT EXISTS diagnostics (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  tool TEXT NOT NULL,
  rule_id TEXT NOT NULL,
  severity TEXT NOT NULL,
  file_path TEXT NOT NULL,
  line INTEGER NOT NULL DEFAULT 0,
  target_qn TEXT DEFAULT NULL,
  message TEXT NOT NULL
);

CREATE VIRTUAL TABLE IF NOT EXISTS nodes_fts USING fts5(
  name, qualified_name, label, file_path, doc_text, segments,
  tokenize='unicode61 remove_diacritics 2'
);

CREATE TABLE IF NOT EXISTS tombstones (
  rel_path TEXT PRIMARY KEY,
  reason TEXT NOT NULL DEFAULT 'deleted_or_modified'
);
"#;

/// Initializes all `pg-store` tables, covering indexes, partial `url_path` index,
/// FTS5 virtual table, and initial `store_meta` counters.
pub fn init_schema(conn: &Connection) -> Result<(), StoreError> {
    conn.execute_batch(SCHEMA_SQL)?;
    conn.execute(
        "INSERT OR IGNORE INTO store_meta(k, v) VALUES ('schema_version', '3')",
        [],
    )?;
    conn.execute(
        "INSERT OR IGNORE INTO store_meta(k, v) VALUES ('mutation_gen', '0')",
        [],
    )?;
    Ok(())
}
