//! Chromeless CLI command parser, `--read-only` PEP guard, and command handlers.

use crate::context_pack::{
    build_context_pack, format_context_pack, DEFAULT_CONTEXT_PACK_MAX_CHARS,
};
use crate::export::{
    build_canonical_ir, render_dot, render_ir_json, render_mermaid, resolve_symbol_qn,
    ExportFormat,
};
use crate::CliError;
use pg_core::{
    resolve_repo_identity, resolve_storage_paths, to_posix_rel, ProjectGraphConfig, RepoIdentity,
    StoragePaths, WorkspaceJail,
};
use pg_extract::{index_files_with_reader, index_workspace};
use pg_mcp::{run_stdio_server, McpServerConfig};
use pg_store::{GraphReader, GraphWriter};
use pg_vault::{
    claim_paths, enqueue_handoff, link_vault_to_graph, publish_session_capsule,
    query_vault_links_filtered, read_handoff_queue, read_timeline_enveloped, read_vault_sessions,
    release_paths, search_vault, sync_vault_index, transition_handoff, validate_safe_id,
    HandoffRecord, HandoffStatus, PathClaim, SessionCapsule, VaultSearchFilters,
};
use pg_worktree::{
    build_swarm_env_descriptor, compare_overlays, detect_git_delta, doctor_overlay,
    materialize_delta_overlay_with, read_manifest, resolve_base_commit, write_manifest, GitDelta,
    OverlayReader, WorktreeError, WorktreeManifest, WorktreeOverlayEntry,
};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fmt::Write as _;
use std::fs::{self, OpenOptions};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static BASE_TMP_SEQ: AtomicU64 = AtomicU64::new(0);
const DEFAULT_TIMESTAMP: &str = "1970-01-01T00:00:00Z";

/// Global CLI flags accepted before or alongside any subcommand.
#[derive(Debug, Clone)]
pub struct GlobalOptions {
    pub root: PathBuf,
    pub read_only: bool,
    pub json: bool,
}

impl Default for GlobalOptions {
    fn default() -> Self {
        Self {
            root: PathBuf::from("."),
            read_only: false,
            json: false,
        }
    }
}

pub fn help_text() -> &'static str {
    concat!(
        "project-graph ",
        env!("CARGO_PKG_VERSION"),
        "\n\n",
        "USAGE:\n",
        "  project-graph [GLOBAL FLAGS] <SUBCOMMAND> [ARGS]\n\n",
        "GLOBAL FLAGS:\n",
        "  --root <path>     Workspace or git worktree root (default: .)\n",
        "  --read-only       Enforce read-only PEP (forbids mutating commands)\n",
        "  --json            Emit structured JSON output\n",
        "  -h, --help        Show help\n",
        "  -V, --version     Show version\n\n",
        "SUBCOMMANDS:\n",
        "  index [--base] [--worktree <id>]\n",
        "  query <symbol> [--limit <n>]\n",
        "  callers <symbol> [--depth <n>]\n",
        "  trace <from> <to> [--max-depth <n>]\n",
        "  impact <symbol> [--depth <n>]\n",
        "  compare <base_wt> <head_wt>\n",
        "  export --format json|mermaid|dot [--limit <n>] [--entry <symbol>]\n",
        "  vault <publish|search|sync|claim|release|handoff-enqueue|handoff-transition|timeline|links>\n",
        "  ingest <calls|sarif|annotations> <file>\n",
        "  context-pack <task> [--max-chars <n>]\n",
        "  doctor [--worktree <id>]\n",
        "  mcp [--read-only]\n"
    )
}

pub fn version_text() -> &'static str {
    concat!("project-graph ", env!("CARGO_PKG_VERSION"))
}

fn next_flag_value<'a>(
    flag: &str,
    rest: &mut std::slice::Iter<'a, String>,
) -> Result<&'a str, CliError> {
    rest.next()
        .map(String::as_str)
        .ok_or_else(|| CliError::InvalidArgs(format!("missing value for {flag}")))
}

fn try_consume_global_flag<'a>(
    arg: &str,
    rest: &mut std::slice::Iter<'a, String>,
    opts: &mut GlobalOptions,
) -> Result<bool, CliError> {
    match arg {
        "--root" => {
            let val = next_flag_value("--root", rest)?;
            opts.root = PathBuf::from(val);
            Ok(true)
        }
        "--read-only" => {
            opts.read_only = true;
            Ok(true)
        }
        "--json" => {
            opts.json = true;
            Ok(true)
        }
        _ => {
            if let Some(val) = arg.strip_prefix("--root=") {
                opts.root = PathBuf::from(val);
                Ok(true)
            } else {
                Ok(false)
            }
        }
    }
}

/// Entrypoint for executing `project-graph` from an argument iterator (excluding argv[0]).
pub fn run_cli_args<I, S>(args: I) -> Result<String, CliError>
where
    I: IntoIterator<Item = S>,
    S: Into<String>,
{
    let raw: Vec<String> = args.into_iter().map(Into::into).collect();
    if raw.is_empty() {
        return Ok(help_text().to_string());
    }

    let mut opts = GlobalOptions::default();
    let mut remaining: Vec<String> = Vec::with_capacity(raw.len());
    let mut iter = raw.iter();
    let mut found_subcommand = false;

    while let Some(arg) = iter.next() {
        if !found_subcommand {
            match arg.as_str() {
                "-h" | "--help" => return Ok(help_text().to_string()),
                "-V" | "--version" => return Ok(version_text().to_string()),
                _ => {
                    if try_consume_global_flag(arg, &mut iter, &mut opts)? {
                        continue;
                    }
                    if arg.starts_with('-') {
                        return Err(CliError::InvalidArgs(format!("unknown global flag: {arg}")));
                    }
                    found_subcommand = true;
                    remaining.push(arg.clone());
                }
            }
        } else {
            remaining.push(arg.clone());
        }
    }

    if remaining.is_empty() {
        return Ok(help_text().to_string());
    }

    if remaining.iter().skip(1).any(|a| a == "--help" || a == "-h") {
        return Ok(help_text().to_string());
    }

    let subcmd = remaining[0].as_str();
    let sub_args = &remaining[1..];

    match subcmd {
        "index" => handle_index(&mut opts, sub_args),
        "query" => handle_query(&mut opts, sub_args),
        "callers" => handle_callers(&mut opts, sub_args),
        "trace" => handle_trace(&mut opts, sub_args),
        "impact" => handle_impact(&mut opts, sub_args),
        "compare" => handle_compare(&mut opts, sub_args),
        "export" => handle_export(&mut opts, sub_args),
        "vault" => handle_vault(&mut opts, sub_args),
        "ingest" => handle_ingest(&mut opts, sub_args),
        "context-pack" => handle_context_pack(&mut opts, sub_args),
        "doctor" => handle_doctor(&mut opts, sub_args),
        "mcp" => handle_mcp(&mut opts, sub_args),
        "help" => Ok(help_text().to_string()),
        other => Err(CliError::InvalidArgs(format!(
            "unknown subcommand '{other}' (run --help for usage)"
        ))),
    }
}

fn require_writable(opts: &GlobalOptions, command_name: &str) -> Result<(), CliError> {
    if opts.read_only {
        return Err(CliError::ReadOnlyForbidden(command_name.to_string()));
    }
    Ok(())
}

fn resolve_context(
    root: &Path,
    worktree_override: Option<&str>,
    prefer_manifest_base: bool,
) -> Result<(RepoIdentity, String, StoragePaths), CliError> {
    let mut identity = resolve_repo_identity(root)?;
    if let Some(wt_id) = worktree_override {
        validate_safe_id("worktree_id", wt_id)?;
        identity.worktree_id = wt_id.to_string();
    }

    let git_base = if identity.git_common_dir.is_some() && !identity.head_sha.is_empty() {
        resolve_base_commit(&identity.worktree_root)
            .unwrap_or_else(|_| identity.head_sha.clone())
    } else {
        identity.head_sha.clone()
    };

    let probe_key = if git_base.len() >= 12 {
        &git_base[..12]
    } else {
        git_base.as_str()
    };
    let probe_paths = resolve_storage_paths(&identity, probe_key, None, None);

    let base_sha = if prefer_manifest_base {
        if let Some(manifest) = read_manifest(&probe_paths.cache_root)? {
            let m_key = if manifest.base_sha.len() >= 12 {
                &manifest.base_sha[..12]
            } else {
                manifest.base_sha.as_str()
            };
            let candidate_paths = resolve_storage_paths(&identity, m_key, None, None);
            if candidate_paths.base_db_path.is_file() {
                manifest.base_sha
            } else {
                git_base
            }
        } else {
            git_base
        }
    } else {
        git_base
    };

    let base_key = if base_sha.len() >= 12 {
        &base_sha[..12]
    } else {
        base_sha.as_str()
    };
    let paths = resolve_storage_paths(&identity, base_key, None, None);
    Ok((identity, base_sha, paths))
}

fn handle_index(opts: &mut GlobalOptions, args: &[String]) -> Result<String, CliError> {
    let mut force_base = false;
    let mut worktree_override: Option<String> = None;

    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        if try_consume_global_flag(arg, &mut iter, opts)? {
            continue;
        }
        match arg.as_str() {
            "--base" => force_base = true,
            "--worktree" => {
                let val = next_flag_value("--worktree", &mut iter)?;
                worktree_override = Some(val.to_string());
            }
            other => {
                return Err(CliError::InvalidArgs(format!(
                    "unexpected argument for index: {other}"
                )))
            }
        }
    }

    require_writable(opts, "index")?;

    let (identity, base_sha, paths) =
        resolve_context(&opts.root, worktree_override.as_deref(), !force_base)?;
    let config = ProjectGraphConfig::load_from_root(&identity.worktree_root)?;

    if force_base || !paths.base_db_path.is_file() {
        fs::create_dir_all(&paths.cache_root)?;
        if let Some(parent) = paths.base_db_path.parent() {
            fs::create_dir_all(parent)?;
        }
        let lock_file = OpenOptions::new()
            .create(true)
            .read(true)
            .write(true)
            .truncate(false)
            .open(&paths.coordinator_lock_path)?;
        lock_file.lock()?;

        let seq = BASE_TMP_SEQ.fetch_add(1, Ordering::Relaxed);
        let tmp_name = format!(
            "{}.tmp.{}.{seq}",
            paths
                .base_db_path
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("base.db"),
            std::process::id()
        );
        let tmp_base_path = paths
            .base_db_path
            .parent()
            .unwrap_or(&paths.cache_root)
            .join(tmp_name);
        let tmp_lock = tmp_base_path.with_extension("writer.lock");

        let report_res = (|| -> Result<pg_extract::IndexReport, CliError> {
            let mut writer = GraphWriter::open(&tmp_base_path)?;
            let rep = index_workspace(&identity.worktree_root, &config, &mut writer)?;
            writer.seal_to_delete_mode()?;
            drop(writer);
            Ok(rep)
        })();
        let _ = fs::remove_file(&tmp_lock);

        let report = match report_res {
            Ok(r) => r,
            Err(err) => {
                let _ = fs::remove_file(&tmp_base_path);
                let _ = fs::remove_file(format!("{}-wal", tmp_base_path.display()));
                let _ = fs::remove_file(format!("{}-shm", tmp_base_path.display()));
                return Err(err);
            }
        };

        fs::rename(&tmp_base_path, &paths.base_db_path)?;
        let _ = fs::remove_file(format!("{}-wal", paths.base_db_path.display()));
        let _ = fs::remove_file(format!("{}-shm", paths.base_db_path.display()));

        let reader = GraphReader::open_immutable_readonly(&paths.base_db_path)?;
        let stats = reader.get_stats()?;
        let existing_worktrees = read_manifest(&paths.cache_root)?
            .map(|m| m.worktrees)
            .unwrap_or_default();
        let base_db_filename = paths
            .base_db_path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("base.db")
            .to_string();

        write_manifest(
            &paths.cache_root,
            &WorktreeManifest {
                schema_version: 1,
                repo_id: identity.repo_id.clone(),
                base_sha: base_sha.clone(),
                base_db_filename,
                sealed: true,
                nodes_count: stats.nodes_count,
                edges_count: stats.edges_count,
                worktrees: existing_worktrees,
            },
        )?;

        if opts.json {
            let payload = serde_json::json!({
                "mode": "base",
                "repo_id": identity.repo_id,
                "worktree_id": identity.worktree_id,
                "base_sha": base_sha,
                "indexed_files": report.indexed_files,
                "nodes_upserted": report.nodes_upserted,
                "edges_upserted": report.edges_upserted,
                "annotations_upserted": report.annotations_upserted,
                "parse_partial": report.parse_partial,
                "parse_unusable": report.parse_unusable,
                "skipped_files": report.skipped_files,
            });
            Ok(serde_json::to_string_pretty(&payload)?)
        } else {
            Ok(format!(
                "indexed base snapshot ({} files, {} nodes, {} edges)",
                report.indexed_files, report.nodes_upserted, report.edges_upserted
            ))
        }
    } else {
        let delta = if identity.git_common_dir.is_some() && !base_sha.is_empty() {
            detect_git_delta(&identity.worktree_root, &base_sha)?
        } else {
            let reader = OverlayReader::open(&paths)?;
            let stale = reader.check_staleness(&identity.worktree_root)?;
            let jail = WorkspaceJail::new(&identity.worktree_root)?;
            let mut added_or_modified = Vec::new();
            let mut deleted = Vec::new();
            for rel in stale.stale_files {
                let resolved = jail.resolve(Path::new(&rel))?;
                if resolved.is_file() {
                    added_or_modified.push(rel);
                } else {
                    deleted.push(rel);
                }
            }
            GitDelta {
                base_sha: if base_sha.is_empty() {
                    "head".to_string()
                } else {
                    base_sha.clone()
                },
                dirty_files: added_or_modified.clone(),
                added_or_modified,
                deleted,
            }
        };

        let base_reader = GraphReader::open_immutable_readonly(&paths.base_db_path)?;
        let mat = materialize_delta_overlay_with(
            &paths,
            &identity.worktree_root,
            &delta,
            |canon_root, changed, writer| {
                let jail = WorkspaceJail::new(canon_root)?;
                let mut valid_files = Vec::with_capacity(changed.len());
                for rel in changed {
                    let resolved = jail.resolve(Path::new(rel))?;
                    if resolved.is_file() {
                        valid_files.push(to_posix_rel(jail.root(), &resolved)?);
                    }
                }
                if valid_files.is_empty() {
                    return Ok(0);
                }
                let rep = index_files_with_reader(
                    canon_root,
                    &valid_files,
                    &config,
                    writer,
                    Some(&base_reader),
                )
                .map_err(|e| WorktreeError::GitFailed(e.to_string()))?;
                Ok(rep.nodes_upserted)
            },
        )?;

        if let Some(mut manifest) = read_manifest(&paths.cache_root)? {
            let delta_db_filename = paths
                .delta_db_path
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("overlay.delta.db")
                .to_string();
            manifest.worktrees.insert(
                identity.worktree_id.clone(),
                WorktreeOverlayEntry {
                    worktree_id: identity.worktree_id.clone(),
                    branch: identity.branch.clone(),
                    head_sha: identity.head_sha.clone(),
                    delta_db_filename,
                    tombstones_count: mat.tombstones_count,
                    changed_files_count: mat.changed_files_count,
                },
            );
            write_manifest(&paths.cache_root, &manifest)?;
        }

        if opts.json {
            let payload = serde_json::json!({
                "mode": "delta",
                "repo_id": identity.repo_id,
                "worktree_id": identity.worktree_id,
                "base_sha": mat.base_sha,
                "changed_files_count": mat.changed_files_count,
                "deleted_files_count": mat.deleted_files_count,
                "tombstones_count": mat.tombstones_count,
                "indexed_records": mat.indexed_records,
                "delta_size_bytes": mat.delta_size_bytes,
            });
            Ok(serde_json::to_string_pretty(&payload)?)
        } else {
            Ok(format!(
                "materialized delta overlay for {} ({} changed, {} deleted, {} tombstones, {} bytes)",
                identity.worktree_id,
                mat.changed_files_count,
                mat.deleted_files_count,
                mat.tombstones_count,
                mat.delta_size_bytes
            ))
        }
    }
}

#[derive(Debug, Clone, Serialize)]
struct QueryHitJson {
    qualified_name: String,
    label: String,
    name: String,
    file_path: String,
    start_line: i64,
    end_line: i64,
}

fn handle_query(opts: &mut GlobalOptions, args: &[String]) -> Result<String, CliError> {
    let mut symbol: Option<String> = None;
    let mut limit: usize = 20;

    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        if try_consume_global_flag(arg, &mut iter, opts)? {
            continue;
        }
        if arg == "--limit" {
            let v = next_flag_value("--limit", &mut iter)?;
            limit = v
                .parse::<usize>()
                .map_err(|_| CliError::InvalidArgs(format!("invalid --limit: {v}")))?;
        } else if arg.starts_with('-') {
            return Err(CliError::InvalidArgs(format!(
                "unexpected flag for query: {arg}"
            )));
        } else if symbol.is_none() {
            symbol = Some(arg.clone());
        } else {
            return Err(CliError::InvalidArgs(format!(
                "unexpected extra positional arg for query: {arg}"
            )));
        }
    }

    let query = symbol.ok_or_else(|| CliError::InvalidArgs("query requires <symbol>".into()))?;
    let (identity, _, paths) = resolve_context(&opts.root, None, true)?;
    let overlay = OverlayReader::open(&paths)?;

    let mut hits: Vec<QueryHitJson> = Vec::new();
    let mut seen = BTreeSet::new();
    if let Some(exact) = overlay.get_node_by_qn(&query)? {
        seen.insert(exact.qualified_name.clone());
        hits.push(QueryHitJson {
            qualified_name: exact.qualified_name,
            label: exact.label,
            name: exact.name,
            file_path: exact.file_path,
            start_line: exact.start_line,
            end_line: exact.end_line,
        });
    }
    for hit in overlay.search_nodes(&query, limit.clamp(1, 50))? {
        if seen.insert(hit.qualified_name.clone()) {
            hits.push(QueryHitJson {
                qualified_name: hit.qualified_name,
                label: hit.label,
                name: hit.name,
                file_path: hit.file_path,
                start_line: hit.start_line,
                end_line: hit.end_line,
            });
        }
    }
    hits.truncate(limit.clamp(1, 50));

    if opts.json {
        let payload = serde_json::json!({
            "query": query,
            "repo_id": identity.repo_id,
            "worktree_id": identity.worktree_id,
            "hits": hits,
        });
        Ok(serde_json::to_string_pretty(&payload)?)
    } else if hits.is_empty() {
        Ok(format!("no symbols matching '{query}'"))
    } else {
        let mut out = String::new();
        for h in hits {
            let _ = writeln!(
                &mut out,
                "[{}] {} ({}:{}-{})",
                h.label, h.qualified_name, h.file_path, h.start_line, h.end_line
            );
        }
        Ok(out.trim_end().to_string())
    }
}

#[derive(Debug, Clone, Serialize)]
struct CallerEntry {
    qualified_name: String,
    edge_type: String,
    target_qn: String,
    depth: usize,
    file_path: String,
    start_line: i64,
}

fn handle_callers(opts: &mut GlobalOptions, args: &[String]) -> Result<String, CliError> {
    let mut symbol: Option<String> = None;
    let mut max_depth: usize = 3;

    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        if try_consume_global_flag(arg, &mut iter, opts)? {
            continue;
        }
        if arg == "--depth" {
            let v = next_flag_value("--depth", &mut iter)?;
            max_depth = v
                .parse::<usize>()
                .map_err(|_| CliError::InvalidArgs(format!("invalid --depth: {v}")))?;
        } else if arg.starts_with('-') {
            return Err(CliError::InvalidArgs(format!(
                "unexpected flag for callers: {arg}"
            )));
        } else if symbol.is_none() {
            symbol = Some(arg.clone());
        } else {
            return Err(CliError::InvalidArgs(format!(
                "unexpected positional arg for callers: {arg}"
            )));
        }
    }

    let sym = symbol.ok_or_else(|| CliError::InvalidArgs("callers requires <symbol>".into()))?;
    let (_, _, paths) = resolve_context(&opts.root, None, true)?;
    let overlay = OverlayReader::open(&paths)?;
    let root_qn = resolve_symbol_qn(&overlay, &sym)?;

    let depth_cap = max_depth.clamp(1, 16);
    let mut visited: BTreeSet<String> = BTreeSet::new();
    let mut queue: VecDeque<(String, usize)> = VecDeque::new();
    let mut callers: Vec<CallerEntry> = Vec::new();

    visited.insert(root_qn.clone());
    queue.push_back((root_qn.clone(), 0));

    while let Some((cur, depth)) = queue.pop_front() {
        if depth >= depth_cap {
            continue;
        }
        let mut inbound = overlay.get_neighbors(&cur, None, false)?;
        inbound.sort_by(|a, b| (&a.source_qn, &a.edge_type).cmp(&(&b.source_qn, &b.edge_type)));
        for hit in inbound {
            if !matches!(
                hit.edge_type.as_str(),
                "CALLS" | "HTTP_CALLS" | "TESTS"
            ) {
                continue;
            }
            if visited.insert(hit.source_qn.clone()) {
                let (file_path, start_line) = overlay
                    .get_node_by_qn(&hit.source_qn)?
                    .map(|n| (n.file_path, n.start_line))
                    .unwrap_or_default();
                callers.push(CallerEntry {
                    qualified_name: hit.source_qn.clone(),
                    edge_type: hit.edge_type,
                    target_qn: hit.target_qn,
                    depth: depth + 1,
                    file_path,
                    start_line,
                });
                queue.push_back((hit.source_qn, depth + 1));
            }
        }
    }

    callers.sort_by(|a, b| {
        (a.depth, &a.qualified_name, &a.edge_type).cmp(&(
            b.depth,
            &b.qualified_name,
            &b.edge_type,
        ))
    });

    if opts.json {
        let payload = serde_json::json!({
            "symbol": root_qn,
            "depth": depth_cap,
            "callers": callers,
        });
        Ok(serde_json::to_string_pretty(&payload)?)
    } else if callers.is_empty() {
        Ok(format!("no callers found for {root_qn}"))
    } else {
        let mut out = format!("callers of {root_qn}:\n");
        for c in callers {
            let _ = writeln!(
                &mut out,
                "  [d={}] {} --[{}]--> {} ({}:{})",
                c.depth, c.qualified_name, c.edge_type, c.target_qn, c.file_path, c.start_line
            );
        }
        Ok(out.trim_end().to_string())
    }
}

#[derive(Debug, Clone, Serialize)]
struct TraceStep {
    source_qn: String,
    target_qn: String,
    edge_type: String,
}

fn handle_trace(opts: &mut GlobalOptions, args: &[String]) -> Result<String, CliError> {
    let mut from_arg: Option<String> = None;
    let mut to_arg: Option<String> = None;
    let mut max_depth: usize = 8;

    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        if try_consume_global_flag(arg, &mut iter, opts)? {
            continue;
        }
        if arg == "--max-depth" || arg == "--depth" {
            let v = next_flag_value(arg, &mut iter)?;
            max_depth = v
                .parse::<usize>()
                .map_err(|_| CliError::InvalidArgs(format!("invalid depth: {v}")))?;
        } else if arg.starts_with('-') {
            return Err(CliError::InvalidArgs(format!(
                "unexpected flag for trace: {arg}"
            )));
        } else if from_arg.is_none() {
            from_arg = Some(arg.clone());
        } else if to_arg.is_none() {
            to_arg = Some(arg.clone());
        } else {
            return Err(CliError::InvalidArgs(format!(
                "unexpected positional arg for trace: {arg}"
            )));
        }
    }

    let from_sym =
        from_arg.ok_or_else(|| CliError::InvalidArgs("trace requires <from> <to>".into()))?;
    let to_sym =
        to_arg.ok_or_else(|| CliError::InvalidArgs("trace requires <from> <to>".into()))?;

    let (_, _, paths) = resolve_context(&opts.root, None, true)?;
    let overlay = OverlayReader::open(&paths)?;
    let from_qn = resolve_symbol_qn(&overlay, &from_sym)?;
    let to_qn = resolve_symbol_qn(&overlay, &to_sym)?;

    let depth_cap = max_depth.clamp(1, 32);
    let mut visited: BTreeSet<String> = BTreeSet::new();
    let mut parent: BTreeMap<String, TraceStep> = BTreeMap::new();
    let mut queue: VecDeque<(String, usize)> = VecDeque::new();

    visited.insert(from_qn.clone());
    queue.push_back((from_qn.clone(), 0));
    let mut found = from_qn == to_qn;

    while let Some((cur, depth)) = queue.pop_front() {
        if cur == to_qn {
            found = true;
            break;
        }
        if depth >= depth_cap {
            continue;
        }
        let mut outbound = overlay.get_neighbors(&cur, None, true)?;
        outbound.sort_by(|a, b| (&a.target_qn, &a.edge_type).cmp(&(&b.target_qn, &b.edge_type)));
        for hit in outbound {
            if hit.edge_type == "CONTAINS" {
                continue;
            }
            if visited.insert(hit.target_qn.clone()) {
                parent.insert(
                    hit.target_qn.clone(),
                    TraceStep {
                        source_qn: hit.source_qn,
                        target_qn: hit.target_qn.clone(),
                        edge_type: hit.edge_type,
                    },
                );
                if hit.target_qn == to_qn {
                    found = true;
                    break;
                }
                queue.push_back((hit.target_qn, depth + 1));
            }
        }
        if found {
            break;
        }
    }

    let mut path_steps = Vec::new();
    if found && from_qn != to_qn {
        let mut cur = to_qn.clone();
        while cur != from_qn {
            if let Some(step) = parent.get(&cur) {
                path_steps.push(step.clone());
                cur = step.source_qn.clone();
            } else {
                break;
            }
        }
        path_steps.reverse();
    }

    if opts.json {
        let payload = serde_json::json!({
            "from": from_qn,
            "to": to_qn,
            "found": found,
            "hops": path_steps.len(),
            "path": path_steps,
        });
        Ok(serde_json::to_string_pretty(&payload)?)
    } else if !found {
        Ok(format!("no path from {from_qn} to {to_qn} within depth {depth_cap}"))
    } else {
        let mut out = format!("trace {from_qn} -> {to_qn} ({} hops):\n", path_steps.len());
        for s in path_steps {
            let _ = writeln!(&mut out, "  {} --[{}]--> {}", s.source_qn, s.edge_type, s.target_qn);
        }
        Ok(out.trim_end().to_string())
    }
}

#[derive(Debug, Clone, Serialize)]
struct ImpactedNode {
    qualified_name: String,
    edge_type: String,
    depth: usize,
    file_path: String,
}

fn handle_impact(opts: &mut GlobalOptions, args: &[String]) -> Result<String, CliError> {
    let mut symbol: Option<String> = None;
    let mut max_depth: usize = 4;

    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        if try_consume_global_flag(arg, &mut iter, opts)? {
            continue;
        }
        if arg == "--depth" {
            let v = next_flag_value("--depth", &mut iter)?;
            max_depth = v
                .parse::<usize>()
                .map_err(|_| CliError::InvalidArgs(format!("invalid --depth: {v}")))?;
        } else if arg.starts_with('-') {
            return Err(CliError::InvalidArgs(format!(
                "unexpected flag for impact: {arg}"
            )));
        } else if symbol.is_none() {
            symbol = Some(arg.clone());
        } else {
            return Err(CliError::InvalidArgs(format!(
                "unexpected positional arg for impact: {arg}"
            )));
        }
    }

    let sym = symbol.ok_or_else(|| CliError::InvalidArgs("impact requires <symbol>".into()))?;
    let (_, _, paths) = resolve_context(&opts.root, None, true)?;
    let overlay = OverlayReader::open(&paths)?;
    let root_qn = resolve_symbol_qn(&overlay, &sym)?;

    let depth_cap = max_depth.clamp(1, 16);
    let mut visited: BTreeSet<String> = BTreeSet::new();
    let mut queue: VecDeque<(String, usize)> = VecDeque::new();
    let mut impacted: Vec<ImpactedNode> = Vec::new();
    let mut affected_files: BTreeSet<String> = BTreeSet::new();

    if let Some(root_node) = overlay.get_node_by_qn(&root_qn)? {
        if !root_node.file_path.is_empty() {
            affected_files.insert(root_node.file_path);
        }
    }

    visited.insert(root_qn.clone());
    queue.push_back((root_qn.clone(), 0));

    while let Some((cur, depth)) = queue.pop_front() {
        if depth >= depth_cap {
            continue;
        }
        let mut inbound = overlay.get_neighbors(&cur, None, false)?;
        inbound.sort_by(|a, b| (&a.source_qn, &a.edge_type).cmp(&(&b.source_qn, &b.edge_type)));
        for hit in inbound {
            if hit.edge_type == "CONTAINS" {
                continue;
            }
            if visited.insert(hit.source_qn.clone()) {
                let file_path = overlay
                    .get_node_by_qn(&hit.source_qn)?
                    .map(|n| n.file_path)
                    .unwrap_or_default();
                if !file_path.is_empty() {
                    affected_files.insert(file_path.clone());
                }
                impacted.push(ImpactedNode {
                    qualified_name: hit.source_qn.clone(),
                    edge_type: hit.edge_type,
                    depth: depth + 1,
                    file_path,
                });
                queue.push_back((hit.source_qn, depth + 1));
            }
        }
    }

    impacted.sort_by(|a, b| (a.depth, &a.qualified_name).cmp(&(b.depth, &b.qualified_name)));

    if opts.json {
        let payload = serde_json::json!({
            "symbol": root_qn,
            "depth": depth_cap,
            "impacted_count": impacted.len(),
            "affected_files": affected_files.into_iter().collect::<Vec<_>>(),
            "impacted_nodes": impacted,
        });
        Ok(serde_json::to_string_pretty(&payload)?)
    } else {
        let mut out = format!(
            "impact of {root_qn}: {} dependent symbols across {} files\n",
            impacted.len(),
            affected_files.len()
        );
        for item in impacted {
            let _ = writeln!(
                &mut out,
                "  [d={}] {} ({}) [{}]",
                item.depth, item.qualified_name, item.file_path, item.edge_type
            );
        }
        Ok(out.trim_end().to_string())
    }
}

fn open_overlay_for_compare_target(
    base_paths: &StoragePaths,
    target: &str,
) -> Result<OverlayReader, CliError> {
    let as_path = Path::new(target);
    if as_path.is_dir() {
        let (_, _, target_paths) = resolve_context(as_path, None, true)?;
        return Ok(OverlayReader::open(&target_paths)?);
    }

    validate_safe_id("worktree_id", target)?;
    if target == "base" {
        return Ok(OverlayReader::open_dbs(&base_paths.base_db_path, None)?);
    }
    let delta_path = base_paths
        .cache_root
        .join("overlays")
        .join(format!("{target}.delta.db"));
    let delta_opt = if delta_path.is_file() {
        Some(delta_path.as_path())
    } else {
        None
    };
    Ok(OverlayReader::open_dbs(&base_paths.base_db_path, delta_opt)?)
}

fn handle_compare(opts: &mut GlobalOptions, args: &[String]) -> Result<String, CliError> {
    let mut positional = Vec::new();
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        if try_consume_global_flag(arg, &mut iter, opts)? {
            continue;
        }
        if arg.starts_with('-') {
            return Err(CliError::InvalidArgs(format!(
                "unexpected flag for compare: {arg}"
            )));
        }
        positional.push(arg.clone());
    }
    if positional.len() != 2 {
        return Err(CliError::InvalidArgs(
            "compare requires <base_wt> <head_wt>".into(),
        ));
    }

    let (_, _, base_paths) = resolve_context(&opts.root, None, true)?;
    let reader_a = open_overlay_for_compare_target(&base_paths, &positional[0])?;
    let reader_b = open_overlay_for_compare_target(&base_paths, &positional[1])?;
    let diff = compare_overlays(&reader_a, &reader_b)?;

    if opts.json {
        Ok(serde_json::to_string_pretty(&diff)?)
    } else {
        Ok(format!(
            "compare {} -> {}: +{} nodes, -{} nodes, ~{} modified, +{} edges, -{} edges",
            positional[0],
            positional[1],
            diff.added_nodes.len(),
            diff.removed_nodes.len(),
            diff.modified_nodes.len(),
            diff.added_edges.len(),
            diff.removed_edges.len(),
        ))
    }
}

fn handle_export(opts: &mut GlobalOptions, args: &[String]) -> Result<String, CliError> {
    let mut format = ExportFormat::Json;
    let mut limit: Option<usize> = None;
    let mut entry: Option<String> = None;

    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        if try_consume_global_flag(arg, &mut iter, opts)? {
            continue;
        }
        match arg.as_str() {
            "--format" => {
                let val = next_flag_value("--format", &mut iter)?;
                format = ExportFormat::parse(val)?;
            }
            "--limit" => {
                let val = next_flag_value("--limit", &mut iter)?;
                limit = Some(
                    val.parse::<usize>()
                        .map_err(|_| CliError::InvalidArgs(format!("invalid --limit: {val}")))?,
                );
            }
            "--entry" => {
                let val = next_flag_value("--entry", &mut iter)?;
                entry = Some(val.to_string());
            }
            other => {
                return Err(CliError::InvalidArgs(format!(
                    "unexpected argument for export: {other}"
                )))
            }
        }
    }

    let (identity, base_sha, paths) = resolve_context(&opts.root, None, true)?;
    let ir = build_canonical_ir(&identity, &base_sha, &paths, limit, entry.as_deref())?;
    match format {
        ExportFormat::Json => render_ir_json(&ir),
        ExportFormat::Mermaid => Ok(render_mermaid(&ir).trim_end().to_string()),
        ExportFormat::Dot => Ok(render_dot(&ir).trim_end().to_string()),
    }
}

fn parse_handoff_status(raw: &str) -> Result<HandoffStatus, CliError> {
    match raw.to_ascii_lowercase().as_str() {
        "open" => Ok(HandoffStatus::Open),
        "accepted" => Ok(HandoffStatus::Accepted),
        "completed" => Ok(HandoffStatus::Completed),
        "archived" => Ok(HandoffStatus::Archived),
        other => Err(CliError::InvalidArgs(format!(
            "invalid handoff status '{other}' (expected open|accepted|completed|archived)"
        ))),
    }
}

fn handle_vault(opts: &mut GlobalOptions, args: &[String]) -> Result<String, CliError> {
    if args.is_empty() {
        return Err(CliError::InvalidArgs(
            "vault requires a subcommand: publish|search|sync|claim|release|handoff-enqueue|handoff-transition|timeline|links".into(),
        ));
    }

    let sub = args[0].as_str();
    let rest = &args[1..];

    match sub {
        "publish" => {
            let mut harness_id: Option<String> = None;
            let mut session_id: Option<String> = None;
            let mut branch: Option<String> = None;
            let mut worktree_id: Option<String> = None;
            let mut story_id = String::new();
            let mut summary = String::new();
            let mut body = String::new();
            let mut updated_at = DEFAULT_TIMESTAMP.to_string();
            let mut touched_files = Vec::new();
            let mut touched_symbols = Vec::new();
            let mut annotations = Vec::new();

            let mut iter = rest.iter();
            while let Some(arg) = iter.next() {
                if try_consume_global_flag(arg, &mut iter, opts)? {
                    continue;
                }
                match arg.as_str() {
                    "--harness" => harness_id = Some(next_flag_value("--harness", &mut iter)?.into()),
                    "--session" => session_id = Some(next_flag_value("--session", &mut iter)?.into()),
                    "--branch" => branch = Some(next_flag_value("--branch", &mut iter)?.into()),
                    "--worktree" => worktree_id = Some(next_flag_value("--worktree", &mut iter)?.into()),
                    "--story" => story_id = next_flag_value("--story", &mut iter)?.into(),
                    "--summary" => summary = next_flag_value("--summary", &mut iter)?.into(),
                    "--body" => body = next_flag_value("--body", &mut iter)?.into(),
                    "--updated-at" => updated_at = next_flag_value("--updated-at", &mut iter)?.into(),
                    "--file" => touched_files.push(next_flag_value("--file", &mut iter)?.into()),
                    "--symbol" => touched_symbols.push(next_flag_value("--symbol", &mut iter)?.into()),
                    "--annotation" => annotations.push(next_flag_value("--annotation", &mut iter)?.into()),
                    other => {
                        return Err(CliError::InvalidArgs(format!(
                            "unexpected argument for vault publish: {other}"
                        )))
                    }
                }
            }

            require_writable(opts, "vault publish")?;
            let (identity, _, paths) = resolve_context(&opts.root, None, true)?;
            let capsule = SessionCapsule {
                session_id: session_id
                    .ok_or_else(|| CliError::InvalidArgs("vault publish requires --session".into()))?,
                harness_id: harness_id
                    .ok_or_else(|| CliError::InvalidArgs("vault publish requires --harness".into()))?,
                branch: branch.unwrap_or_else(|| identity.branch.clone()),
                worktree_id: worktree_id.unwrap_or_else(|| identity.worktree_id.clone()),
                story_id,
                touched_files,
                touched_symbols,
                annotations,
                updated_at,
                summary,
                body,
            };
            let written = publish_session_capsule(&paths.vault_root, &capsule)?;
            if opts.json {
                Ok(serde_json::to_string_pretty(&serde_json::json!({
                    "published": true,
                    "path": written.to_string_lossy(),
                    "harness_id": capsule.harness_id,
                    "session_id": capsule.session_id,
                }))?)
            } else {
                Ok(format!("published session capsule {}/{}", capsule.harness_id, capsule.session_id))
            }
        }
        "search" => {
            let mut query: Option<String> = None;
            let mut filters = VaultSearchFilters::default();
            let mut limit: usize = 10;

            let mut iter = rest.iter();
            while let Some(arg) = iter.next() {
                if try_consume_global_flag(arg, &mut iter, opts)? {
                    continue;
                }
                match arg.as_str() {
                    "--harness" => filters.harness_id = Some(next_flag_value("--harness", &mut iter)?.into()),
                    "--kind" => filters.kind = Some(next_flag_value("--kind", &mut iter)?.into()),
                    "--branch" => filters.branch = Some(next_flag_value("--branch", &mut iter)?.into()),
                    "--worktree" => filters.worktree_id = Some(next_flag_value("--worktree", &mut iter)?.into()),
                    "--limit" => {
                        let v = next_flag_value("--limit", &mut iter)?;
                        limit = v
                            .parse::<usize>()
                            .map_err(|_| CliError::InvalidArgs(format!("invalid --limit: {v}")))?;
                    }
                    other if other.starts_with('-') => {
                        return Err(CliError::InvalidArgs(format!(
                            "unexpected flag for vault search: {other}"
                        )))
                    }
                    other => {
                        if query.is_none() {
                            query = Some(other.to_string());
                        } else {
                            return Err(CliError::InvalidArgs(format!(
                                "unexpected extra arg for vault search: {other}"
                            )));
                        }
                    }
                }
            }

            let q = query.ok_or_else(|| CliError::InvalidArgs("vault search requires <query>".into()))?;
            let (_, _, paths) = resolve_context(&opts.root, None, true)?;
            let hits = search_vault(&paths.vault_root, &q, &filters, limit)?;
            if opts.json {
                Ok(serde_json::to_string_pretty(&serde_json::json!({
                    "query": q,
                    "hits": hits,
                }))?)
            } else if hits.is_empty() {
                Ok(format!("no vault results for '{q}'"))
            } else {
                let mut out = String::new();
                for env in hits {
                    let _ = writeln!(
                        &mut out,
                        "[{}|{}] {} (untrusted_data={}): {}",
                        env.data.source_layer,
                        env.data.doc_id,
                        env.data.title,
                        env.untrusted_data,
                        env.data.snippet
                    );
                }
                Ok(out.trim_end().to_string())
            }
        }
        "sync" => {
            let mut iter = rest.iter();
            while let Some(arg) = iter.next() {
                if try_consume_global_flag(arg, &mut iter, opts)? {
                    continue;
                }
                return Err(CliError::InvalidArgs(format!(
                    "unexpected argument for vault sync: {arg}"
                )));
            }
            require_writable(opts, "vault sync")?;
            let (_, _, paths) = resolve_context(&opts.root, None, true)?;
            let sync_stats = sync_vault_index(&paths.vault_root)?;
            let graph_reader = if paths.base_db_path.is_file() {
                Some(GraphReader::open_immutable_readonly(&paths.base_db_path)?)
            } else {
                None
            };
            let link_stats = link_vault_to_graph(&paths.vault_root, graph_reader.as_ref())?;
            if opts.json {
                Ok(serde_json::to_string_pretty(&serde_json::json!({
                    "sync": sync_stats,
                    "links": link_stats,
                }))?)
            } else {
                Ok(format!(
                    "synced {} vault docs ({} added, {} updated, {} pruned, {} links)",
                    sync_stats.total_docs,
                    sync_stats.added,
                    sync_stats.updated,
                    sync_stats.pruned,
                    link_stats.links_written
                ))
            }
        }
        "claim" => {
            let mut harness_id: Option<String> = None;
            let mut session_id: Option<String> = None;
            let mut worktree_id: Option<String> = None;
            let mut claimed_at = DEFAULT_TIMESTAMP.to_string();
            let mut claim_list = Vec::new();

            let mut iter = rest.iter();
            while let Some(arg) = iter.next() {
                if try_consume_global_flag(arg, &mut iter, opts)? {
                    continue;
                }
                match arg.as_str() {
                    "--harness" => harness_id = Some(next_flag_value("--harness", &mut iter)?.into()),
                    "--session" => session_id = Some(next_flag_value("--session", &mut iter)?.into()),
                    "--worktree" => worktree_id = Some(next_flag_value("--worktree", &mut iter)?.into()),
                    "--at" => claimed_at = next_flag_value("--at", &mut iter)?.into(),
                    "--path" => claim_list.push(next_flag_value("--path", &mut iter)?.into()),
                    other if other.starts_with('-') => {
                        return Err(CliError::InvalidArgs(format!(
                            "unexpected flag for vault claim: {other}"
                        )))
                    }
                    other => claim_list.push(other.to_string()),
                }
            }

            require_writable(opts, "vault claim")?;
            if claim_list.is_empty() {
                return Err(CliError::InvalidArgs(
                    "vault claim requires at least one path".into(),
                ));
            }
            let (identity, _, paths) = resolve_context(&opts.root, None, true)?;
            let state = claim_paths(
                &paths.vault_root,
                &PathClaim {
                    harness_id: harness_id
                        .ok_or_else(|| CliError::InvalidArgs("vault claim requires --harness".into()))?,
                    session_id: session_id
                        .ok_or_else(|| CliError::InvalidArgs("vault claim requires --session".into()))?,
                    worktree_id: worktree_id.unwrap_or_else(|| identity.worktree_id.clone()),
                    paths: claim_list,
                    claimed_at,
                },
            )?;
            if opts.json {
                Ok(serde_json::to_string_pretty(&state)?)
            } else {
                Ok(format!("active claims: {}", state.claims.len()))
            }
        }
        "release" => {
            let mut harness_id: Option<String> = None;
            let mut session_id: Option<String> = None;
            let mut release_list = Vec::new();

            let mut iter = rest.iter();
            while let Some(arg) = iter.next() {
                if try_consume_global_flag(arg, &mut iter, opts)? {
                    continue;
                }
                match arg.as_str() {
                    "--harness" => harness_id = Some(next_flag_value("--harness", &mut iter)?.into()),
                    "--session" => session_id = Some(next_flag_value("--session", &mut iter)?.into()),
                    "--path" => release_list.push(next_flag_value("--path", &mut iter)?.into()),
                    other if other.starts_with('-') => {
                        return Err(CliError::InvalidArgs(format!(
                            "unexpected flag for vault release: {other}"
                        )))
                    }
                    other => release_list.push(other.to_string()),
                }
            }

            require_writable(opts, "vault release")?;
            let (_, _, paths) = resolve_context(&opts.root, None, true)?;
            let h = harness_id
                .ok_or_else(|| CliError::InvalidArgs("vault release requires --harness".into()))?;
            let s = session_id
                .ok_or_else(|| CliError::InvalidArgs("vault release requires --session".into()))?;
            let filter = if release_list.is_empty() {
                None
            } else {
                Some(release_list.as_slice())
            };
            let state = release_paths(&paths.vault_root, &h, &s, filter)?;
            if opts.json {
                Ok(serde_json::to_string_pretty(&state)?)
            } else {
                Ok(format!("remaining claims: {}", state.claims.len()))
            }
        }
        "handoff-enqueue" => {
            let mut handoff_id: Option<String> = None;
            let mut from_harness: Option<String> = None;
            let mut from_session: Option<String> = None;
            let mut to_harness: Option<String> = None;
            let mut branch: Option<String> = None;
            let mut worktree_id: Option<String> = None;
            let mut story_id = String::new();
            let mut title: Option<String> = None;
            let mut summary: Option<String> = None;
            let mut touched_files = Vec::new();
            let mut touched_symbols = Vec::new();
            let mut annotations = Vec::new();
            let mut timestamp = DEFAULT_TIMESTAMP.to_string();

            let mut iter = rest.iter();
            while let Some(arg) = iter.next() {
                if try_consume_global_flag(arg, &mut iter, opts)? {
                    continue;
                }
                match arg.as_str() {
                    "--id" => handoff_id = Some(next_flag_value("--id", &mut iter)?.into()),
                    "--from-harness" => {
                        from_harness = Some(next_flag_value("--from-harness", &mut iter)?.into())
                    }
                    "--from-session" => {
                        from_session = Some(next_flag_value("--from-session", &mut iter)?.into())
                    }
                    "--to-harness" => {
                        to_harness = Some(next_flag_value("--to-harness", &mut iter)?.into())
                    }
                    "--branch" => branch = Some(next_flag_value("--branch", &mut iter)?.into()),
                    "--worktree" => worktree_id = Some(next_flag_value("--worktree", &mut iter)?.into()),
                    "--story" => story_id = next_flag_value("--story", &mut iter)?.into(),
                    "--title" => title = Some(next_flag_value("--title", &mut iter)?.into()),
                    "--summary" => summary = Some(next_flag_value("--summary", &mut iter)?.into()),
                    "--file" => touched_files.push(next_flag_value("--file", &mut iter)?.into()),
                    "--symbol" => touched_symbols.push(next_flag_value("--symbol", &mut iter)?.into()),
                    "--annotation" => annotations.push(next_flag_value("--annotation", &mut iter)?.into()),
                    "--at" => timestamp = next_flag_value("--at", &mut iter)?.into(),
                    other => {
                        return Err(CliError::InvalidArgs(format!(
                            "unexpected arg for vault handoff-enqueue: {other}"
                        )))
                    }
                }
            }

            require_writable(opts, "vault handoff-enqueue")?;
            let (identity, _, paths) = resolve_context(&opts.root, None, true)?;
            let rec = enqueue_handoff(
                &paths.vault_root,
                &HandoffRecord {
                    handoff_id: handoff_id.ok_or_else(|| {
                        CliError::InvalidArgs("vault handoff-enqueue requires --id".into())
                    })?,
                    from_harness: from_harness.ok_or_else(|| {
                        CliError::InvalidArgs(
                            "vault handoff-enqueue requires --from-harness".into(),
                        )
                    })?,
                    from_session: from_session.ok_or_else(|| {
                        CliError::InvalidArgs(
                            "vault handoff-enqueue requires --from-session".into(),
                        )
                    })?,
                    to_harness,
                    branch: branch.unwrap_or_else(|| identity.branch.clone()),
                    worktree_id: worktree_id.unwrap_or_else(|| identity.worktree_id.clone()),
                    story_id,
                    title: title.ok_or_else(|| {
                        CliError::InvalidArgs("vault handoff-enqueue requires --title".into())
                    })?,
                    summary: summary.ok_or_else(|| {
                        CliError::InvalidArgs("vault handoff-enqueue requires --summary".into())
                    })?,
                    status: HandoffStatus::Open,
                    touched_files,
                    touched_symbols,
                    annotations,
                    created_at: timestamp.clone(),
                    updated_at: timestamp,
                },
            )?;
            if opts.json {
                Ok(serde_json::to_string_pretty(&rec)?)
            } else {
                Ok(format!("enqueued handoff {} ({})", rec.handoff_id, rec.status.as_str()))
            }
        }
        "handoff-transition" => {
            let mut handoff_id: Option<String> = None;
            let mut status: Option<HandoffStatus> = None;
            let mut harness: Option<String> = None;
            let mut session: Option<String> = None;
            let mut updated_at = DEFAULT_TIMESTAMP.to_string();

            let mut iter = rest.iter();
            while let Some(arg) = iter.next() {
                if try_consume_global_flag(arg, &mut iter, opts)? {
                    continue;
                }
                match arg.as_str() {
                    "--id" => handoff_id = Some(next_flag_value("--id", &mut iter)?.into()),
                    "--status" => {
                        status = Some(parse_handoff_status(next_flag_value("--status", &mut iter)?)?)
                    }
                    "--harness" => harness = Some(next_flag_value("--harness", &mut iter)?.into()),
                    "--session" => session = Some(next_flag_value("--session", &mut iter)?.into()),
                    "--at" => updated_at = next_flag_value("--at", &mut iter)?.into(),
                    other => {
                        return Err(CliError::InvalidArgs(format!(
                            "unexpected arg for vault handoff-transition: {other}"
                        )))
                    }
                }
            }

            require_writable(opts, "vault handoff-transition")?;
            let (_, _, paths) = resolve_context(&opts.root, None, true)?;
            let updated = transition_handoff(
                &paths.vault_root,
                &handoff_id.ok_or_else(|| {
                    CliError::InvalidArgs("vault handoff-transition requires --id".into())
                })?,
                status.ok_or_else(|| {
                    CliError::InvalidArgs("vault handoff-transition requires --status".into())
                })?,
                &harness.ok_or_else(|| {
                    CliError::InvalidArgs("vault handoff-transition requires --harness".into())
                })?,
                &session.ok_or_else(|| {
                    CliError::InvalidArgs("vault handoff-transition requires --session".into())
                })?,
                &updated_at,
            )?;
            if opts.json {
                Ok(serde_json::to_string_pretty(&updated)?)
            } else {
                Ok(format!(
                    "transitioned handoff {} -> {}",
                    updated.handoff_id,
                    updated.status.as_str()
                ))
            }
        }
        "timeline" => {
            let mut limit: Option<usize> = None;
            let mut iter = rest.iter();
            while let Some(arg) = iter.next() {
                if try_consume_global_flag(arg, &mut iter, opts)? {
                    continue;
                }
                if arg == "--limit" {
                    let v = next_flag_value("--limit", &mut iter)?;
                    limit = Some(
                        v.parse::<usize>()
                            .map_err(|_| CliError::InvalidArgs(format!("invalid --limit: {v}")))?,
                    );
                } else {
                    return Err(CliError::InvalidArgs(format!(
                        "unexpected arg for vault timeline: {arg}"
                    )));
                }
            }
            let (_, _, paths) = resolve_context(&opts.root, None, true)?;
            let mut events = read_timeline_enveloped(&paths.vault_root)?;
            if let Some(cap) = limit {
                if events.len() > cap {
                    events = events.split_off(events.len() - cap);
                }
            }
            if opts.json {
                Ok(serde_json::to_string_pretty(&serde_json::json!({
                    "events": events,
                }))?)
            } else if events.is_empty() {
                Ok("vault timeline is empty".to_string())
            } else {
                let mut out = String::new();
                for env in events {
                    let _ = writeln!(
                        &mut out,
                        "[{}] {} ({}/{}) :: {}",
                        env.data.timestamp,
                        env.data.event_type,
                        env.harness_id,
                        env.session_id,
                        env.data.summary
                    );
                }
                Ok(out.trim_end().to_string())
            }
        }
        "links" => {
            let mut target_ref: Option<String> = None;
            let mut link_kind: Option<String> = None;

            let mut iter = rest.iter();
            while let Some(arg) = iter.next() {
                if try_consume_global_flag(arg, &mut iter, opts)? {
                    continue;
                }
                if arg == "--kind" {
                    link_kind = Some(next_flag_value("--kind", &mut iter)?.into());
                } else if arg.starts_with('-') {
                    return Err(CliError::InvalidArgs(format!(
                        "unexpected flag for vault links: {arg}"
                    )));
                } else if target_ref.is_none() {
                    target_ref = Some(arg.clone());
                } else {
                    return Err(CliError::InvalidArgs(format!(
                        "unexpected extra arg for vault links: {arg}"
                    )));
                }
            }

            let target = target_ref
                .ok_or_else(|| CliError::InvalidArgs("vault links requires <target_ref>".into()))?;
            let (_, _, paths) = resolve_context(&opts.root, None, true)?;
            let links = query_vault_links_filtered(&paths.vault_root, &target, link_kind.as_deref())?;
            if opts.json {
                Ok(serde_json::to_string_pretty(&serde_json::json!({
                    "target": target,
                    "links": links,
                }))?)
            } else if links.is_empty() {
                Ok(format!("no vault links for '{target}'"))
            } else {
                let mut out = String::new();
                for env in links {
                    let _ = writeln!(
                        &mut out,
                        "{} [{}] -> {} ({})",
                        env.data.doc_id, env.data.link_kind, env.data.target_ref, env.data.file_path
                    );
                }
                Ok(out.trim_end().to_string())
            }
        }
        other => Err(CliError::InvalidArgs(format!(
            "unknown vault subcommand '{other}'"
        ))),
    }
}

fn handle_ingest(opts: &mut GlobalOptions, args: &[String]) -> Result<String, CliError> {
    let mut positional = Vec::new();
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        if try_consume_global_flag(arg, &mut iter, opts)? {
            continue;
        }
        if arg.starts_with('-') {
            return Err(CliError::InvalidArgs(format!(
                "unexpected flag for ingest: {arg}"
            )));
        }
        positional.push(arg.clone());
    }
    if positional.len() != 2 {
        return Err(CliError::InvalidArgs(
            "ingest requires <calls|sarif|annotations> <file>".into(),
        ));
    }

    let kind = positional[0].as_str();
    let file_arg = positional[1].as_str();
    if !matches!(kind, "calls" | "sarif" | "annotations") {
        return Err(CliError::InvalidArgs(format!(
            "unsupported ingest kind '{kind}' (expected calls, sarif, or annotations)"
        )));
    }

    require_writable(opts, "ingest")?;

    let (identity, _, paths) = resolve_context(&opts.root, None, true)?;
    let jail = WorkspaceJail::new(&identity.worktree_root)?;
    let resolved_file = jail.resolve(Path::new(file_arg))?;
    let raw_json = fs::read_to_string(&resolved_file)?;

    let target_layer = if paths.base_db_path.is_file() {
        "delta"
    } else {
        "base"
    };
    let val: serde_json::Value = serde_json::from_str(&raw_json)?;
    let mut payload = serde_json::Map::new();
    payload.insert(
        "target_db".to_string(),
        serde_json::Value::String(target_layer.to_string()),
    );

    match kind {
        "calls" => {
            let items = if val.is_array() {
                val
            } else if let Some(arr) = val.get("calls").cloned() {
                arr
            } else if let Some(arr) = val.get("observed_calls").cloned() {
                arr
            } else {
                return Err(CliError::InvalidArgs(
                    "calls payload must be a JSON array or {\"calls\": [...]}".into(),
                ));
            };
            payload.insert("observed_calls".to_string(), items);
        }
        "annotations" => {
            let items = if val.is_array() {
                val
            } else if let Some(arr) = val.get("annotations").cloned() {
                arr
            } else {
                return Err(CliError::InvalidArgs(
                    "annotations payload must be a JSON array or {\"annotations\": [...]}".into(),
                ));
            };
            payload.insert("annotations".to_string(), items);
        }
        "sarif" => {
            if val.get("runs").and_then(|r| r.as_array()).is_none() {
                return Err(CliError::InvalidArgs("SARIF payload missing 'runs' array".into()));
            }
            payload.insert("sarif".to_string(), val);
        }
        _ => unreachable!(),
    }

    let report = pg_mcp::ingest::run_ingest(
        &identity,
        &paths,
        &serde_json::Value::Object(payload),
    )?;
    let ingested_count = match kind {
        "calls" => report.observed_calls_upserted,
        "annotations" => report.annotations_upserted,
        "sarif" => report.diagnostics_inserted,
        _ => 0,
    };

    if opts.json {
        Ok(serde_json::to_string_pretty(&serde_json::json!({
            "kind": kind,
            "target_layer": target_layer,
            "deduplicated": report.deduplicated,
            "ingested_count": ingested_count,
            "observed_calls_upserted": report.observed_calls_upserted,
            "diagnostics_inserted": report.diagnostics_inserted,
            "annotations_upserted": report.annotations_upserted,
        }))?)
    } else {
        Ok(format!(
            "ingested {ingested_count} {kind} records into {target_layer} DB (deduplicated={})",
            report.deduplicated
        ))
    }
}

fn handle_context_pack(opts: &mut GlobalOptions, args: &[String]) -> Result<String, CliError> {
    let mut task: Option<String> = None;
    let mut max_chars: usize = DEFAULT_CONTEXT_PACK_MAX_CHARS;

    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        if try_consume_global_flag(arg, &mut iter, opts)? {
            continue;
        }
        if arg == "--max-chars" {
            let v = next_flag_value("--max-chars", &mut iter)?;
            max_chars = v
                .parse::<usize>()
                .map_err(|_| CliError::InvalidArgs(format!("invalid --max-chars: {v}")))?;
        } else if arg.starts_with('-') {
            return Err(CliError::InvalidArgs(format!(
                "unexpected flag for context-pack: {arg}"
            )));
        } else if task.is_none() {
            task = Some(arg.clone());
        } else {
            return Err(CliError::InvalidArgs(format!(
                "unexpected extra arg for context-pack: {arg}"
            )));
        }
    }

    let task_str =
        task.ok_or_else(|| CliError::InvalidArgs("context-pack requires <task>".into()))?;
    let (identity, _, paths) = resolve_context(&opts.root, None, true)?;
    let pack = build_context_pack(&identity, &paths, &task_str)?;
    let bounded_cap = if max_chars > 1 { max_chars - 1 } else { max_chars };
    format_context_pack(&pack, opts.json, bounded_cap)
}

fn handle_doctor(opts: &mut GlobalOptions, args: &[String]) -> Result<String, CliError> {
    let mut worktree_override: Option<String> = None;
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        if try_consume_global_flag(arg, &mut iter, opts)? {
            continue;
        }
        if arg == "--worktree" {
            worktree_override = Some(next_flag_value("--worktree", &mut iter)?.into());
        } else {
            return Err(CliError::InvalidArgs(format!(
                "unexpected arg for doctor: {arg}"
            )));
        }
    }

    let (identity, _, paths) =
        resolve_context(&opts.root, worktree_override.as_deref(), true)?;
    let overlay = doctor_overlay(&identity, &paths)?;
    let swarm_env = build_swarm_env_descriptor(&identity, &paths, opts.read_only);
    let vault_root_exists = paths.vault_root.is_dir();
    let vault_sqlite_exists = paths.vault_root.join("vault-index.sqlite").is_file();
    let handoffs_count = read_handoff_queue(&paths.vault_root)?.len();
    let active_claims_count = read_vault_sessions(&paths.vault_root)?.claims.len();

    if opts.json {
        Ok(serde_json::to_string_pretty(&serde_json::json!({
            "overlay": overlay,
            "swarm_env": swarm_env,
            "vault": {
                "vault_root_exists": vault_root_exists,
                "vault_sqlite_exists": vault_sqlite_exists,
                "handoffs_count": handoffs_count,
                "active_claims_count": active_claims_count,
            }
        }))?)
    } else {
        Ok(format!(
            "doctor {}: healthy={}, nodes={}, edges={}, base_sealed={}, delta_sealed={}, stale_files={}, vault_handoffs={}",
            overlay.worktree_id,
            overlay.healthy,
            overlay.merged_nodes_count,
            overlay.merged_edges_count,
            overlay.base_db_sealed_delete,
            overlay.delta_db_sealed_delete,
            overlay.staleness.stale_files_count,
            handoffs_count
        ))
    }
}

fn handle_mcp(opts: &mut GlobalOptions, args: &[String]) -> Result<String, CliError> {
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        if try_consume_global_flag(arg, &mut iter, opts)? {
            continue;
        }
        return Err(CliError::InvalidArgs(format!(
            "unexpected argument for mcp: {arg}"
        )));
    }

    let identity = resolve_repo_identity(&opts.root)?;
    let cfg = McpServerConfig::new(identity.worktree_root, opts.read_only);
    run_stdio_server(cfg)?;
    Ok(String::new())
}
