use crate::delta::{normalize_rel_posix, parse_status_porcelain_z};
use crate::manifest::run_git_bytes;
use crate::WorktreeError;
use flate2::read::ZlibDecoder;
use pg_core::{sha256_hex, walk_workspace, ProjectGraphConfig, StoragePaths};
use pg_store::{GraphReader, NeighborHit, NodeSearchHit};
use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fs;
use std::io::Read as _;
use std::path::Path;

/// Merged node record returned by [`OverlayReader`], with `props_zstd` decompressed transparently.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct OverlayNode {
    pub label: String,
    pub name: String,
    pub qualified_name: String,
    pub file_path: String,
    pub start_line: i64,
    pub end_line: i64,
    pub props_json: String,
    pub in_delta: bool,
}

/// Merged edge record returned by [`OverlayReader`].
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct OverlayEdge {
    pub source_qn: String,
    pub target_qn: String,
    pub edge_type: String,
    pub url_path: Option<String>,
    pub local_name: String,
    pub props_json: String,
    pub in_delta: bool,
}

/// Merged annotation record returned by [`OverlayReader`].
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct OverlayAnnotation {
    pub namespace: String,
    pub key: String,
    pub file_path: String,
    pub line: i64,
    pub target_qn: Option<String>,
    pub in_delta: bool,
}

/// Aggregated statistics across sealed `base.db` and active `wt-<id>.delta.db`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct OverlayStats {
    pub nodes_count: usize,
    pub edges_count: usize,
    pub base_nodes_count: i64,
    pub delta_nodes_count: i64,
    pub tombstones_count: usize,
    pub base_journal_mode: String,
    pub delta_journal_mode: Option<String>,
    pub has_delta: bool,
}

/// Disk-drift report comparing indexed `file_hashes` against the live working tree.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct StalenessReport {
    pub changed_on_disk: bool,
    pub stale_files_count: usize,
    pub stale_files: Vec<String>,
}

/// Lock-free read-only UNION reader over immutable `base.db` and optional `wt-<id>.delta.db`.
pub struct OverlayReader {
    base: GraphReader,
    delta: Option<GraphReader>,
    tombstones: HashSet<String>,
}

fn decompress_props(
    props_zstd: Option<Vec<u8>>,
    props_inline: String,
) -> Result<String, WorktreeError> {
    if let Some(blob) = props_zstd {
        let mut decoder = ZlibDecoder::new(blob.as_slice());
        let mut raw = String::new();
        decoder.read_to_string(&mut raw)?;
        Ok(raw)
    } else if props_inline.trim().is_empty() {
        Ok("{}".to_string())
    } else {
        Ok(props_inline)
    }
}

fn load_tombstones(delta: Option<&GraphReader>) -> Result<HashSet<String>, WorktreeError> {
    let Some(reader) = delta else {
        return Ok(HashSet::new());
    };
    let mut stmt = reader
        .connection()
        .prepare_cached("SELECT rel_path FROM tombstones")?;
    let rows = stmt
        .query_map([], |r| r.get::<_, String>(0))?
        .collect::<Result<HashSet<String>, _>>()?;
    Ok(rows)
}

fn fetch_single_node(
    reader: &GraphReader,
    qualified_name: &str,
    in_delta: bool,
) -> Result<Option<OverlayNode>, WorktreeError> {
    let mut stmt = reader.connection().prepare_cached(
        "SELECT label, name, qualified_name, file_path, start_line, end_line, props_zstd, props_json
         FROM nodes
         WHERE qualified_name = ?1",
    )?;
    let row = stmt
        .query_row(params![qualified_name], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, i64>(4)?,
                r.get::<_, i64>(5)?,
                r.get::<_, Option<Vec<u8>>>(6)?,
                r.get::<_, String>(7)?,
            ))
        })
        .optional()?;

    match row {
        Some((label, name, qn, file_path, start_line, end_line, props_zstd, props_inline)) => {
            Ok(Some(OverlayNode {
                label,
                name,
                qualified_name: qn,
                file_path,
                start_line,
                end_line,
                props_json: decompress_props(props_zstd, props_inline)?,
                in_delta,
            }))
        }
        None => Ok(None),
    }
}

fn fetch_node_file_path(
    reader: &GraphReader,
    qualified_name: &str,
) -> Result<Option<String>, WorktreeError> {
    let mut stmt = reader
        .connection()
        .prepare_cached("SELECT file_path FROM nodes WHERE qualified_name = ?1")?;
    Ok(stmt
        .query_row(params![qualified_name], |r| r.get::<_, String>(0))
        .optional()?)
}

fn load_all_nodes_from(
    reader: &GraphReader,
    in_delta: bool,
) -> Result<Vec<OverlayNode>, WorktreeError> {
    let mut stmt = reader.connection().prepare_cached(
        "SELECT label, name, qualified_name, file_path, start_line, end_line, props_zstd, props_json
         FROM nodes
         ORDER BY qualified_name",
    )?;
    let raw_rows = stmt
        .query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, i64>(4)?,
                r.get::<_, i64>(5)?,
                r.get::<_, Option<Vec<u8>>>(6)?,
                r.get::<_, String>(7)?,
            ))
        })?
        .collect::<Result<Vec<_>, _>>()?;

    let mut out = Vec::with_capacity(raw_rows.len());
    for (label, name, qn, file_path, start_line, end_line, props_zstd, props_inline) in raw_rows {
        out.push(OverlayNode {
            label,
            name,
            qualified_name: qn,
            file_path,
            start_line,
            end_line,
            props_json: decompress_props(props_zstd, props_inline)?,
            in_delta,
        });
    }
    Ok(out)
}

fn load_all_edges_from(
    reader: &GraphReader,
    in_delta: bool,
) -> Result<Vec<(String, OverlayEdge)>, WorktreeError> {
    let mut stmt = reader.connection().prepare_cached(
        "SELECT s.file_path, s.qualified_name, t.qualified_name, e.type, e.url_path, e.local_name_gen, e.props_json
         FROM edges e
         JOIN nodes s ON s.id = e.source_id
         JOIN nodes t ON t.id = e.target_id
         ORDER BY s.qualified_name, t.qualified_name, e.type, e.local_name_gen",
    )?;
    let rows = stmt
        .query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                OverlayEdge {
                    source_qn: r.get(1)?,
                    target_qn: r.get(2)?,
                    edge_type: r.get(3)?,
                    url_path: r.get(4)?,
                    local_name: r.get(5)?,
                    props_json: r.get(6)?,
                    in_delta,
                },
            ))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

fn load_annotations_from(
    reader: &GraphReader,
    namespace: Option<&str>,
    in_delta: bool,
) -> Result<Vec<OverlayAnnotation>, WorktreeError> {
    let map_row = |r: &rusqlite::Row<'_>| {
        Ok(OverlayAnnotation {
            namespace: r.get(0)?,
            key: r.get(1)?,
            file_path: r.get(2)?,
            line: r.get(3)?,
            target_qn: r.get(4)?,
            in_delta,
        })
    };

    if let Some(ns) = namespace {
        let mut stmt = reader.connection().prepare_cached(
            "SELECT namespace, key, file_path, line, target_qn
             FROM annotations
             WHERE namespace = ?1
             ORDER BY namespace, key, file_path, line",
        )?;
        let rows = stmt
            .query_map(params![ns], map_row)?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    } else {
        let mut stmt = reader.connection().prepare_cached(
            "SELECT namespace, key, file_path, line, target_qn
             FROM annotations
             ORDER BY namespace, key, file_path, line",
        )?;
        let rows = stmt
            .query_map([], map_row)?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }
}

fn load_file_hashes_from(reader: &GraphReader) -> Result<BTreeMap<String, String>, WorktreeError> {
    let mut stmt = reader
        .connection()
        .prepare_cached("SELECT rel_path, sha256 FROM file_hashes")?;
    let rows = stmt
        .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows.into_iter().collect())
}

impl OverlayReader {
    /// Opens immutable read-only handles over `base.db` and optional `wt-<id>.delta.db`.
    pub fn open(paths: &StoragePaths) -> Result<Self, WorktreeError> {
        let delta_opt = if paths.delta_db_path.is_file() {
            Some(paths.delta_db_path.as_path())
        } else {
            None
        };
        Self::open_dbs(&paths.base_db_path, delta_opt)
    }

    /// Opens explicit `base.db` and optional `delta.db` paths strictly read-only.
    pub fn open_dbs(base_db_path: &Path, delta_db_path: Option<&Path>) -> Result<Self, WorktreeError> {
        let base = GraphReader::open_immutable_readonly(base_db_path)?;
        let delta = match delta_db_path {
            Some(p) if p.is_file() => {
                let dr = GraphReader::open_immutable_readonly(p)?;
                let base_sha = base.get_meta("base_sha")?.unwrap_or_default();
                let delta_sha = dr.get_meta("base_sha")?.unwrap_or_default();
                let base_bid = base.get_meta("base_build_id")?.unwrap_or_default();
                let delta_bid = dr.get_meta("base_build_id")?.unwrap_or_default();
                let sha_mismatch = !base_sha.is_empty() && !delta_sha.is_empty() && base_sha != delta_sha;
                let build_mismatch = !base_bid.is_empty() && base_bid != delta_bid;
                if sha_mismatch || build_mismatch {
                    None
                } else {
                    Some(dr)
                }
            }
            _ => None,
        };
        let tombstones = load_tombstones(delta.as_ref())?;
        Ok(Self {
            base,
            delta,
            tombstones,
        })
    }

    /// Returns the tombstoned repo-relative file paths loaded from `wt-<id>.delta.db`.
    pub fn tombstones(&self) -> &HashSet<String> {
        &self.tombstones
    }

    /// Performs lock-free FTS5 symbol search across delta + non-tombstoned base nodes.
    pub fn search_nodes(
        &self,
        query: &str,
        limit: usize,
    ) -> Result<Vec<NodeSearchHit>, WorktreeError> {
        if limit == 0 {
            return Ok(Vec::new());
        }
        let cap = limit.min(50);
        let mut results: Vec<NodeSearchHit> = Vec::new();
        let mut seen_qns: HashSet<String> = HashSet::new();

        if let Some(ref delta) = self.delta {
            for hit in delta.search_nodes(query, cap)? {
                // Never surface `file_path = ""` FK stub rows directly; non-tombstoned
                // base nodes are returned below by querying `self.base`.
                if hit.file_path.is_empty() {
                    continue;
                }
                if seen_qns.insert(hit.qualified_name.clone()) {
                    results.push(hit);
                }
            }
        }

        let remaining = cap.saturating_sub(results.len());
        if remaining > 0 {
            let fetch_cap = if self.tombstones.is_empty() {
                remaining
            } else {
                remaining.saturating_add(self.tombstones.len().saturating_mul(4)).clamp(50, 500)
            };
            let base_hits = self.base.search_nodes_raw_limit(query, fetch_cap)?;
            for hit in base_hits {
                if self.tombstones.contains(&hit.file_path) {
                    continue;
                }
                if seen_qns.insert(hit.qualified_name.clone()) {
                    results.push(hit);
                    if results.len() >= cap {
                        break;
                    }
                }
            }
        }

        results.truncate(cap);
        Ok(results)
    }

    /// Resolves a single node by repo-relative `qualified_name`, honoring tombstones and delta shadowing.
    pub fn get_node_by_qn(&self, qualified_name: &str) -> Result<Option<OverlayNode>, WorktreeError> {
        let base_live = match fetch_single_node(&self.base, qualified_name, false)? {
            Some(node) if !self.tombstones.contains(&node.file_path) => Some(node),
            _ => None,
        };

        if let Some(ref delta) = self.delta {
            if let Some(delta_node) = fetch_single_node(delta, qualified_name, true)? {
                if delta_node.file_path.is_empty() {
                    return Ok(base_live);
                }
                return Ok(Some(delta_node));
            }
        }

        Ok(base_live)
    }

    /// Lists merged outbound (`outbound = true`) or inbound (`outbound = false`) edges for `qualified_name`,
    /// suppressing tombstoned source files and dangling edges into deleted symbols.
    pub fn get_neighbors(
        &self,
        qualified_name: &str,
        edge_type: Option<&str>,
        outbound: bool,
    ) -> Result<Vec<NeighborHit>, WorktreeError> {
        if self.get_node_by_qn(qualified_name)?.is_none() {
            return Ok(Vec::new());
        }

        let mut dedup: BTreeMap<(String, String, String, String), NeighborHit> = BTreeMap::new();

        if let Some(ref delta) = self.delta {
            for hit in delta.get_neighbors(qualified_name, edge_type, outbound)? {
                let other_qn = if outbound {
                    &hit.target_qn
                } else {
                    &hit.source_qn
                };
                if self.get_node_by_qn(other_qn)?.is_some() {
                    let key = (
                        hit.source_qn.clone(),
                        hit.target_qn.clone(),
                        hit.edge_type.clone(),
                        hit.local_name.clone(),
                    );
                    dedup.insert(key, hit);
                }
            }
        }

        let base_source_allowed = if outbound {
            match fetch_node_file_path(&self.base, qualified_name)? {
                Some(fp) => !self.tombstones.contains(&fp),
                None => false,
            }
        } else {
            true
        };

        if base_source_allowed {
            for hit in self.base.get_neighbors(qualified_name, edge_type, outbound)? {
                if !outbound {
                    match fetch_node_file_path(&self.base, &hit.source_qn)? {
                        Some(src_fp) if !self.tombstones.contains(&src_fp) => {}
                        _ => continue,
                    }
                }
                let other_qn = if outbound {
                    &hit.target_qn
                } else {
                    &hit.source_qn
                };
                if self.get_node_by_qn(other_qn)?.is_none() {
                    continue;
                }
                let key = (
                    hit.source_qn.clone(),
                    hit.target_qn.clone(),
                    hit.edge_type.clone(),
                    hit.local_name.clone(),
                );
                dedup.entry(key).or_insert(hit);
            }
        }

        Ok(dedup.into_values().collect())
    }

    /// Lists merged annotations (optionally filtered by `namespace`), suppressing tombstoned files.
    pub fn list_annotations(
        &self,
        namespace: Option<&str>,
    ) -> Result<Vec<OverlayAnnotation>, WorktreeError> {
        let mut merged: BTreeMap<(String, String, String, i64), OverlayAnnotation> =
            BTreeMap::new();

        for ann in load_annotations_from(&self.base, namespace, false)? {
            if self.tombstones.contains(&ann.file_path) {
                continue;
            }
            let key = (
                ann.namespace.clone(),
                ann.key.clone(),
                ann.file_path.clone(),
                ann.line,
            );
            merged.insert(key, ann);
        }

        if let Some(ref delta) = self.delta {
            for ann in load_annotations_from(delta, namespace, true)? {
                let key = (
                    ann.namespace.clone(),
                    ann.key.clone(),
                    ann.file_path.clone(),
                    ann.line,
                );
                merged.insert(key, ann);
            }
        }

        Ok(merged.into_values().collect())
    }

    fn merged_nodes_map(&self) -> Result<BTreeMap<String, OverlayNode>, WorktreeError> {
        let mut map: BTreeMap<String, OverlayNode> = BTreeMap::new();

        for node in load_all_nodes_from(&self.base, false)? {
            if self.tombstones.contains(&node.file_path) {
                continue;
            }
            map.insert(node.qualified_name.clone(), node);
        }

        if let Some(ref delta) = self.delta {
            for node in load_all_nodes_from(delta, true)? {
                if node.file_path.is_empty() {
                    continue;
                }
                map.insert(node.qualified_name.clone(), node);
            }
        }

        Ok(map)
    }

    /// Returns all live nodes in canonical `qualified_name` order after applying tombstones & delta overrides.
    pub fn list_all_nodes(&self) -> Result<Vec<OverlayNode>, WorktreeError> {
        Ok(self.merged_nodes_map()?.into_values().collect())
    }

    /// Returns all live edges in canonical deterministic order after applying tombstones & delta overrides.
    pub fn list_all_edges(&self) -> Result<Vec<OverlayEdge>, WorktreeError> {
        let live_nodes = self.merged_nodes_map()?;
        let mut merged: BTreeMap<(String, String, String, String), OverlayEdge> = BTreeMap::new();

        for (src_file, edge) in load_all_edges_from(&self.base, false)? {
            if self.tombstones.contains(&src_file) {
                continue;
            }
            if !live_nodes.contains_key(&edge.source_qn)
                || !live_nodes.contains_key(&edge.target_qn)
            {
                continue;
            }
            let key = (
                edge.source_qn.clone(),
                edge.target_qn.clone(),
                edge.edge_type.clone(),
                edge.local_name.clone(),
            );
            merged.insert(key, edge);
        }

        if let Some(ref delta) = self.delta {
            for (_, edge) in load_all_edges_from(delta, true)? {
                if !live_nodes.contains_key(&edge.source_qn)
                    || !live_nodes.contains_key(&edge.target_qn)
                {
                    continue;
                }
                let key = (
                    edge.source_qn.clone(),
                    edge.target_qn.clone(),
                    edge.edge_type.clone(),
                    edge.local_name.clone(),
                );
                merged.insert(key, edge);
            }
        }

        Ok(merged.into_values().collect())
    }

    /// Computes merged live node/edge counters alongside base & delta journal modes.
    pub fn stats(&self) -> Result<OverlayStats, WorktreeError> {
        let base_stats = self.base.get_stats()?;
        let (delta_nodes_count, delta_journal_mode) = match self.delta {
            Some(ref d) => {
                let st = d.get_stats()?;
                (st.nodes_count, Some(st.journal_mode))
            }
            None => (0, None),
        };
        let nodes = self.list_all_nodes()?;
        let edges = self.list_all_edges()?;

        Ok(OverlayStats {
            nodes_count: nodes.len(),
            edges_count: edges.len(),
            base_nodes_count: base_stats.nodes_count,
            delta_nodes_count,
            tombstones_count: self.tombstones.len(),
            base_journal_mode: base_stats.journal_mode,
            delta_journal_mode,
            has_delta: self.delta.is_some(),
        })
    }

    /// Checks whether files inside `worktree_root` have drifted from the indexed `file_hashes`
    /// (falling back to node file-existence + dirty git status if `file_hashes` is unpopulated).
    pub fn check_staleness(&self, worktree_root: &Path) -> Result<StalenessReport, WorktreeError> {
        let mut expected_hashes = load_file_hashes_from(&self.base)?;
        for tomb in &self.tombstones {
            expected_hashes.remove(tomb);
        }
        if let Some(ref delta) = self.delta {
            for (rel, sha) in load_file_hashes_from(delta)? {
                expected_hashes.insert(rel, sha);
            }
        }

        let mut stale: BTreeSet<String> = BTreeSet::new();

        if !expected_hashes.is_empty() {
            let config = ProjectGraphConfig::load_from_root(worktree_root)?;
            let walked = walk_workspace(worktree_root, &config)?;
            let mut seen_on_disk: HashSet<String> = HashSet::new();

            for wf in walked.files {
                let rel = normalize_rel_posix(&wf.rel_path);
                seen_on_disk.insert(rel.clone());
                match expected_hashes.get(&rel) {
                    Some(expected_sha) => {
                        let bytes = fs::read(&wf.abs_path)?;
                        let actual_sha = sha256_hex(&bytes);
                        if &actual_sha != expected_sha {
                            stale.insert(rel);
                        }
                    }
                    None => {
                        stale.insert(rel);
                    }
                }
            }

            for expected_rel in expected_hashes.keys() {
                if !seen_on_disk.contains(expected_rel) {
                    stale.insert(expected_rel.clone());
                }
            }
        } else {
            // Fallback when a caller populated nodes without `file_hashes`:
            for node in self.list_all_nodes()? {
                if !node.file_path.is_empty() && !worktree_root.join(&node.file_path).exists() {
                    stale.insert(node.file_path);
                }
            }
            if let Ok(status_bytes) = run_git_bytes(
                worktree_root,
                &["status", "--porcelain=v1", "-z", "--untracked-files=all"],
            ) {
                let mut changed = BTreeSet::new();
                let mut deleted = BTreeSet::new();
                let mut dirty = BTreeSet::new();
                if parse_status_porcelain_z(&status_bytes, &mut changed, &mut deleted, &mut dirty)
                    .is_ok()
                {
                    for rel in dirty {
                        if !self.tombstones.contains(&rel) {
                            stale.insert(rel);
                        }
                    }
                }
            }
        }

        let stale_files: Vec<String> = stale.into_iter().collect();
        Ok(StalenessReport {
            changed_on_disk: !stale_files.is_empty(),
            stale_files_count: stale_files.len(),
            stale_files,
        })
    }
}
