use crate::delta::{normalize_rel_posix, parse_status_porcelain_z};
use crate::manifest::run_git_bytes;
use crate::WorktreeError;
use flate2::read::ZlibDecoder;
use pg_core::{
    classify_corpus_file, is_hardlinked_regular_file, sha256_hex, split_identifier_segments,
    walk_workspace, CorpusFileRole, ProjectGraphConfig, StoragePaths, WorkspaceJail,
};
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

/// Grouped reverse `file:line` enclosing symbol match returned by [`OverlayReader::locate_enclosing_symbols`].
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct EnclosingSymbolHit {
    pub file_path: String,
    pub hit_lines: Vec<i64>,
    pub qualified_name: String,
    pub label: String,
    pub start_line: i64,
    pub end_line: i64,
    pub compact_ref: String,
    pub ranges_trustworthy: bool,
    pub callers_count: usize,
    pub callees_count: usize,
}

fn corpus_role_rank(rel_path: &str) -> u8 {
    match classify_corpus_file(rel_path) {
        CorpusFileRole::Code => 0,
        CorpusFileRole::Test => 1,
        CorpusFileRole::Fixture => 2,
        CorpusFileRole::Generated => 3,
    }
}

fn parse_locate_target(raw: &str) -> Option<(String, Vec<i64>)> {
    let trimmed = raw.trim();
    let (file_part, lines_part) = trimmed.rsplit_once(':')?;
    let rel_path = normalize_rel_posix(file_part);
    if rel_path.is_empty() {
        return None;
    }
    let mut lines = Vec::new();
    for seg in lines_part.split(',') {
        let s = seg.trim();
        if s.is_empty() {
            continue;
        }
        let line_no = s.parse::<i64>().ok()?;
        if line_no >= 1 {
            lines.push(line_no);
        }
    }
    if lines.is_empty() {
        return None;
    }
    Some((rel_path, lines))
}

fn short_symbol_name(qualified_name: &str) -> &str {
    qualified_name
        .rsplit(['.', ':', '/'])
        .find(|s| !s.is_empty())
        .unwrap_or(qualified_name)
}

fn open_regular_nofollow(path: &Path) -> Option<fs::File> {
    let mut opts = fs::OpenOptions::new();
    opts.read(true);
    #[cfg(any(target_os = "macos", target_os = "ios", target_os = "freebsd", target_os = "openbsd", target_os = "netbsd"))]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.custom_flags(0x0100);
    }
    #[cfg(target_os = "linux")]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.custom_flags(0x20000);
    }
    let file = opts.open(path).ok()?;
    let meta = file.metadata().ok()?;
    if !meta.is_file() || is_hardlinked_regular_file(&meta) {
        return None;
    }
    Some(file)
}

fn verify_file_fresh_in_jail(jail: &WorkspaceJail, rel_path: &str, expected_sha: Option<&str>) -> bool {
    let Some(expected) = expected_sha else {
        return false;
    };
    if rel_path.contains("..") || rel_path.starts_with('/') {
        return false;
    }
    let mut probe = jail.root().to_path_buf();
    for seg in rel_path.split('/') {
        if seg.is_empty() {
            continue;
        }
        probe.push(seg);
        match fs::symlink_metadata(&probe) {
            Ok(meta) if meta.file_type().is_symlink() => return false,
            Ok(_) => {}
            Err(_) => return false,
        }
    }
    let Ok(resolved) = jail.resolve(Path::new(rel_path)) else {
        return false;
    };
    let Some(mut file) = open_regular_nofollow(&resolved) else {
        return false;
    };
    let mut bytes = Vec::new();
    if file.read_to_end(&mut bytes).is_err() {
        return false;
    }
    sha256_hex(&bytes) == expected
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

    /// Performs lock-free FTS5 symbol search across delta + non-tombstoned base nodes,
    /// down-ranking fixture and generated files strictly below hand-written implementations.
    pub fn search_nodes(
        &self,
        query: &str,
        limit: usize,
    ) -> Result<Vec<NodeSearchHit>, WorktreeError> {
        if limit == 0 {
            return Ok(Vec::new());
        }
        let cap = limit.min(50);
        let pool_cap = cap.saturating_mul(3).clamp(30, 500);
        let mut results: Vec<NodeSearchHit> = Vec::new();
        let mut seen_qns: HashSet<String> = HashSet::new();

        if let Some(ref delta) = self.delta {
            for hit in delta.search_nodes_raw_limit(query, pool_cap)? {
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

        let remaining = pool_cap.saturating_sub(results.len());
        if remaining > 0 {
            let mut fetch_cap = if self.tombstones.is_empty() {
                remaining
            } else {
                remaining
                    .saturating_add(self.tombstones.len().saturating_mul(8))
                    .clamp(50, 500)
            };
            loop {
                let base_hits = self.base.search_nodes_raw_limit(query, fetch_cap)?;
                let exhausted = base_hits.len() < fetch_cap;
                results.truncate(results.len().min(pool_cap));
                for hit in base_hits {
                    if self.tombstones.contains(&hit.file_path) {
                        continue;
                    }
                    if seen_qns.insert(hit.qualified_name.clone()) {
                        results.push(hit);
                        if results.len() >= pool_cap {
                            break;
                        }
                    }
                }
                if results.len() >= pool_cap || exhausted || fetch_cap >= 500 {
                    break;
                }
                fetch_cap = fetch_cap.saturating_mul(2).min(500);
            }
        }

        // Preserve relative FTS ordering inside each role tier while ensuring
        // hand-written implementations strictly outrank fixture and generated stubs.
        results.sort_by_key(|h| corpus_role_rank(&h.file_path));
        results.truncate(cap);
        Ok(results)
    }

    /// Multi-term corroborated symbol search: gathers candidates across the full query
    /// and individual terms, promoting real-code hits matching `>= 2` distinct terms above
    /// single-term dense clusters.
    pub fn search_nodes_corroborated(
        &self,
        query: &str,
        limit: usize,
    ) -> Result<Vec<NodeSearchHit>, WorktreeError> {
        if limit == 0 {
            return Ok(Vec::new());
        }
        let terms = split_identifier_segments(query);
        if terms.len() < 2 {
            return self.search_nodes(query, limit);
        }

        let pool_cap = limit.saturating_mul(4).clamp(32, 120);
        let mut by_qn: BTreeMap<String, (usize, NodeSearchHit)> = BTreeMap::new();
        let mut order: Vec<String> = Vec::new();
        let mut push_hit = |hit: NodeSearchHit| {
            let qn = hit.qualified_name.clone();
            if let std::collections::btree_map::Entry::Vacant(e) = by_qn.entry(qn.clone()) {
                let idx = order.len();
                order.push(qn);
                e.insert((idx, hit));
            }
        };

        for hit in self.search_nodes(query, pool_cap)? {
            push_hit(hit);
        }
        for term in terms.iter().take(6) {
            for hit in self.search_nodes(term, 16)? {
                push_hit(hit);
            }
        }

        let mut scored: Vec<(u8, u8, u8, usize, NodeSearchHit)> = by_qn
            .into_values()
            .map(|(idx, hit)| {
                let haystack = format!("{} {} {}", hit.name, hit.qualified_name, hit.file_path);
                let hay_segs: HashSet<String> =
                    split_identifier_segments(&haystack).into_iter().collect();
                let hay_lower = pg_core::fold_latin_diacritics(&haystack);
                let matched_terms = terms
                    .iter()
                    .filter(|t| {
                        hay_segs.iter().any(|s| s == *t || s.starts_with(t.as_str()))
                            || hay_lower.contains(t.as_str())
                    })
                    .count();
                let role = corpus_role_rank(&hit.file_path);
                // Tier 0: real code/test matching >= 2 distinct terms (higher match count first, then role).
                // Tier 1: remaining hits (strict role priority Code < Test < Fixture < Generated, then match count).
                let corroborated_tier = if role <= 1 && matched_terms >= 2 {
                    0u8
                } else {
                    1u8
                };
                let term_rank = u8::MAX.saturating_sub(matched_terms.min(u8::MAX as usize) as u8);
                let (primary, secondary) = if corroborated_tier == 0 {
                    (term_rank, role)
                } else {
                    (role, term_rank)
                };
                (corroborated_tier, primary, secondary, idx, hit)
            })
            .collect();

        scored.sort_by_key(|(corr, p, s, idx, _)| (*corr, *p, *s, *idx));
        Ok(scored
            .into_iter()
            .take(limit)
            .map(|(_, _, _, _, h)| h)
            .collect())
    }

    /// Returns the indexed SHA-256 hash for `rel_path`, honoring delta overrides and tombstones.
    pub fn get_file_hash(&self, rel_path: &str) -> Result<Option<String>, WorktreeError> {
        let norm = normalize_rel_posix(rel_path);
        if let Some(ref delta) = self.delta {
            if let Some(sha) = delta.get_file_hash(&norm)? {
                return Ok(Some(sha));
            }
        }
        if self.tombstones.contains(&norm) {
            return Ok(None);
        }
        Ok(self.base.get_file_hash(&norm)?)
    }

    /// Returns exact count of tracked files across base (minus tombstoned base files) and delta.
    pub fn indexed_file_count(&self) -> Result<usize, WorktreeError> {
        let base_count = self.base.file_hashes_count()?;
        let mut base_tombstoned = 0usize;
        for path in &self.tombstones {
            if self.base.get_file_hash(path)?.is_some() {
                base_tombstoned = base_tombstoned.saturating_add(1);
            }
        }
        let delta_count = match self.delta {
            Some(ref d) => d.file_hashes_count()?,
            None => 0,
        };
        Ok(base_count
            .saturating_sub(base_tombstoned)
            .saturating_add(delta_count))
    }

    /// Resolves one or more `<file>:<line>` / `<file>:<line1>,<line2>` targets to their
    /// innermost enclosing symbols, honoring Base+Delta tombstones and verifying disk SHA-256.
    pub fn locate_enclosing_symbols(
        &self,
        worktree_root: &Path,
        targets: &[String],
        include_neighbors: bool,
    ) -> Result<Vec<EnclosingSymbolHit>, WorktreeError> {
        let jail = WorkspaceJail::new(worktree_root)?;
        type LocateGroupKey = (String, String, i64, i64);
        type LocateGroupVal = (String, BTreeSet<i64>);
        let mut grouped: BTreeMap<LocateGroupKey, LocateGroupVal> = BTreeMap::new();
        let mut trust_cache: BTreeMap<String, bool> = BTreeMap::new();

        for raw in targets {
            let Some((rel_path, lines)) = parse_locate_target(raw) else {
                continue;
            };
            for line_no in lines {
                let delta_match = match self.delta {
                    Some(ref d) => d.locate_enclosing_symbol(&rel_path, line_no)?,
                    None => None,
                };
                let resolved = if let Some(hit) = delta_match {
                    Some(hit)
                } else if !self.tombstones.contains(&rel_path) {
                    self.base.locate_enclosing_symbol(&rel_path, line_no)?
                } else {
                    None
                };
                let Some(sym) = resolved else {
                    continue;
                };
                let key = (
                    sym.file_path.clone(),
                    sym.qualified_name.clone(),
                    sym.start_line,
                    sym.end_line,
                );
                grouped
                    .entry(key)
                    .or_insert_with(|| (sym.label, BTreeSet::new()))
                    .1
                    .insert(line_no);
            }
        }

        let mut out = Vec::with_capacity(grouped.len());
        for ((file_path, qualified_name, start_line, end_line), (label, lines_set)) in grouped {
            let ranges_trustworthy = if let Some(&cached) = trust_cache.get(&file_path) {
                cached
            } else {
                let expected = self.get_file_hash(&file_path)?;
                let ok = verify_file_fresh_in_jail(&jail, &file_path, expected.as_deref());
                trust_cache.insert(file_path.clone(), ok);
                ok
            };
            let hit_lines: Vec<i64> = lines_set.into_iter().collect();
            let lines_csv = hit_lines
                .iter()
                .map(|l| l.to_string())
                .collect::<Vec<_>>()
                .join(",");
            let short_sym = short_symbol_name(&qualified_name);
            let compact_ref = format!("{file_path}:{start_line}-{end_line} {short_sym} <- {lines_csv}");

            let (callers_count, callees_count) = if include_neighbors {
                let inbound = self.get_neighbors(&qualified_name, None, false)?.len();
                let outbound = self.get_neighbors(&qualified_name, None, true)?.len();
                (inbound, outbound)
            } else {
                (0, 0)
            };

            out.push(EnclosingSymbolHit {
                file_path,
                hit_lines,
                qualified_name,
                label,
                start_line,
                end_line,
                compact_ref,
                ranges_trustworthy,
                callers_count,
                callees_count,
            });
        }
        Ok(out)
    }

    /// Resolves a single node by repo-relative `qualified_name`, honoring tombstones and delta shadowing.
    pub fn get_node_by_qn(&self, qualified_name: &str) -> Result<Option<OverlayNode>, WorktreeError> {
        if let Some(ref delta) = self.delta {
            if let Some(delta_node) = fetch_single_node(delta, qualified_name, true)? {
                if !delta_node.file_path.is_empty() {
                    return Ok(Some(delta_node));
                }
            }
        }

        let base_live = match fetch_single_node(&self.base, qualified_name, false)? {
            Some(node) if !self.tombstones.contains(&node.file_path) => Some(node),
            _ => None,
        };
        Ok(base_live)
    }

    fn delta_shadows_qn(&self, qualified_name: &str) -> Result<bool, WorktreeError> {
        if let Some(ref delta) = self.delta {
            if let Some(delta_fp) = fetch_node_file_path(delta, qualified_name)? {
                if !delta_fp.is_empty() {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    fn node_exists_by_qn(&self, qualified_name: &str) -> Result<bool, WorktreeError> {
        if self.delta_shadows_qn(qualified_name)? {
            return Ok(true);
        }
        match fetch_node_file_path(&self.base, qualified_name)? {
            Some(base_fp) => Ok(!self.tombstones.contains(&base_fp)),
            None => Ok(false),
        }
    }

    /// Lists merged outbound (`outbound = true`) or inbound (`outbound = false`) edges for `qualified_name`,
    /// suppressing tombstoned source files and dangling edges into deleted symbols.
    pub fn get_neighbors(
        &self,
        qualified_name: &str,
        edge_type: Option<&str>,
        outbound: bool,
    ) -> Result<Vec<NeighborHit>, WorktreeError> {
        let source_in_delta = self.delta_shadows_qn(qualified_name)?;
        let source_in_base = if source_in_delta {
            false
        } else {
            match fetch_node_file_path(&self.base, qualified_name)? {
                Some(fp) => !self.tombstones.contains(&fp),
                None => false,
            }
        };
        if !source_in_delta && !source_in_base {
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
                if self.node_exists_by_qn(other_qn)? {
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

        let base_source_allowed = if outbound { source_in_base } else { true };

        if base_source_allowed {
            for hit in self.base.get_neighbors(qualified_name, edge_type, outbound)? {
                if !outbound {
                    if self.delta_shadows_qn(&hit.source_qn)? {
                        continue;
                    }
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
                if !self.node_exists_by_qn(other_qn)? {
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
        let delta_shadowed_qns: HashSet<String> = live_nodes
            .iter()
            .filter(|(_, node)| node.in_delta)
            .map(|(qn, _)| qn.clone())
            .collect();
        let mut merged: BTreeMap<(String, String, String, String), OverlayEdge> = BTreeMap::new();

        for (src_file, edge) in load_all_edges_from(&self.base, false)? {
            if self.tombstones.contains(&src_file) {
                continue;
            }
            if delta_shadowed_qns.contains(&edge.source_qn) {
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
