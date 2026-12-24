//! Chromeless CLI command parser, `--read-only` PEP guard, and command handlers.

use crate::context_pack::{
    build_context_pack_with_options, format_context_pack, DEFAULT_CONTEXT_PACK_MAX_CHARS,
};
use crate::export::{
    build_canonical_ir, build_kpi_summary, render_dot, render_ir_json, render_kpi_summary_json,
    render_mermaid, resolve_symbol_qn, ExportFormat,
};
use crate::html_export::{build_html_bundle, render_standalone_html};
use crate::markdown_vault_export::export_markdown_vault;
use crate::ui_server::{is_prohibited_port, run_ui_server, UiServerConfig};
use crate::CliError;
use pg_core::{
    resolve_repo_identity, resolve_storage_paths, run_corpus_census, to_posix_rel, utc_now_rfc3339,
    ProjectGraphConfig, RepoIdentity, StoragePaths, WorkspaceJail,
};
use pg_extract::{index_files_with_reader, index_workspace};
use pg_mcp::{run_stdio_server, tools::execute_tool, McpServerConfig};
use pg_store::{classify_edge_props, GraphReader, GraphWriter};
use pg_vault::{
    bridge_native_artifacts_with_axis, claim_paths_and_detect_overlaps,
    create_checkpoint_with_options, enqueue_handoff, evaluate_freshness, link_vault_to_graph,
    list_pattern_entries, pack_portable_capsules, publish_pattern_entry, publish_session_capsule,
    query_vault_links_filtered, read_artifact_bridge, read_events_since, read_handoff_queue,
    read_portable_capsule, read_timeline_enveloped, read_vault_sessions,
    rebuild_vault_routing_index, release_lease, scan_native_artifacts, search_vault,
    snapshot_code_refs, supersede_pattern_entry, sync_vault_index,
    transition_handoff_with_result, validate_safe_id, CheckpointInput, GraphEventKind,
    HandoffRecord, HandoffStatus, PathClaim, SessionCapsule, VaultPatternEntry, VaultPatternKind,
    VaultSearchFilters, DEFAULT_LEASE_TTL_SECS, DEFAULT_ROUTING_INDEX_MAX_BYTES,
    MAX_COORDINATION_HOPS,
};
use pg_worktree::{
    analyze_overlay_with_repo, build_swarm_env_descriptor, compare_overlays, compute_nongit_delta,
    detect_git_delta, doctor_overlay, materialize_delta_overlay_with, read_manifest,
    resolve_base_commit, with_coordinator_lock, write_manifest, LeidenConfig,
    OverlayReader, WorktreeError, WorktreeManifest, WorktreeOverlayEntry,
};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static BASE_TMP_SEQ: AtomicU64 = AtomicU64::new(0);

fn sha_key12(raw: &str) -> String {
    raw.chars().take(12).collect()
}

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

impl GlobalOptions {
    pub fn from_env() -> Self {
        let ro = std::env::var("PG_READ_ONLY")
            .ok()
            .map(|v| {
                matches!(
                    v.trim().to_ascii_lowercase().as_str(),
                    "1" | "true" | "yes"
                )
            })
            .unwrap_or(false);
        Self {
            read_only: ro,
            ..Self::default()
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
        "  census [--json]\n",
        "  status [--json]\n",
        "  query <symbol> [--limit <n>]\n",
        "  locate <file:line>... [--compact] [--neighbors] [--json]\n",
        "  callers <symbol> [--depth <n>]\n",
        "  trace <from> <to> [--max-depth <n>]\n",
        "  impact <symbol> [--depth <n>]\n",
        "  communities [--resolution <f64>] [--limit <n>]\n",
        "  god-nodes [--top <n>] [--min-degree <n>]\n",
        "  compare <base_wt> <head_wt>\n",
        "  export --format json|mermaid|dot|html|markdown-vault [--summary] [--embed] [--output <path>] [--limit <n>] [--entry <symbol>]\n",
        "  ui [--port <n>] [--no-open]\n",
        "  vault <publish|search|sync|pack|read|claim|release|events|watch|handoff-enqueue|handoff-transition|timeline|links|pattern|bridge>\n",
        "  context <task> [--files <csv>] [--harness <id>] [--max-chars <n>]\n",
        "  checkpoint --harness <id> --session <id> --goal <text> [--files <csv>] [--native-artifact <path>]\n",
        "  ingest <calls|sarif|annotations|scip> <file>\n",
        "  context-pack <task> [--include-source] [--max-files <n>] [--max-chars <n>]\n",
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

    let mut opts = GlobalOptions::from_env();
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
        "census" => handle_census(&mut opts, sub_args),
        "status" => handle_status(&mut opts, sub_args),
        "query" => handle_query(&mut opts, sub_args),
        "locate" => handle_locate(&mut opts, sub_args),
        "callers" => handle_callers(&mut opts, sub_args),
        "trace" => handle_trace(&mut opts, sub_args),
        "impact" => handle_impact(&mut opts, sub_args),
        "communities" => handle_communities(&mut opts, sub_args),
        "god-nodes" => handle_god_nodes(&mut opts, sub_args),
        "compare" => handle_compare(&mut opts, sub_args),
        "export" => handle_export(&mut opts, sub_args),
        "vault" => handle_vault(&mut opts, sub_args),
        "context" => handle_context(&mut opts, sub_args),
        "checkpoint" => handle_checkpoint(&mut opts, sub_args),
        "ingest" => handle_ingest(&mut opts, sub_args),
        "context-pack" => handle_context_pack(&mut opts, sub_args),
        "doctor" => handle_doctor(&mut opts, sub_args),
        "ui" => handle_ui(&mut opts, sub_args),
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

pub(crate) fn resolve_context(
    root: &Path,
    worktree_override: Option<&str>,
    prefer_manifest_base: bool,
) -> Result<(RepoIdentity, String, StoragePaths), CliError> {
    let mut identity = resolve_repo_identity(root)?;
    if let Some(wt_id) = worktree_override {
        validate_safe_id("worktree_id", wt_id)
            .map_err(|e| CliError::InvalidArgs(e.to_string()))?;
        identity.worktree_id = wt_id.to_string();
    }

    let git_base = if identity.git_common_dir.is_some() && !identity.head_sha.is_empty() {
        resolve_base_commit(&identity.worktree_root)
            .unwrap_or_else(|_| identity.head_sha.clone())
    } else {
        identity.head_sha.clone()
    };

    let probe_key = sha_key12(&git_base);
    let probe_paths = resolve_storage_paths(&identity, &probe_key, None, None);

    let base_sha = if prefer_manifest_base {
        if let Some(manifest) = read_manifest(&probe_paths.cache_root)? {
            let m_key = sha_key12(&manifest.base_sha);
            let candidate_paths = resolve_storage_paths(&identity, &m_key, None, None);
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

    let base_key = sha_key12(&base_sha);
    let paths = resolve_storage_paths(&identity, &base_key, None, None);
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
        if let Some(parent) = paths.base_db_path.parent() {
            fs::create_dir_all(parent)?;
        }
        let report = with_coordinator_lock(&paths.cache_root, &paths.coordinator_lock_path, || {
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
            let tmp_lock = PathBuf::from(format!("{}.writer.lock", tmp_base_path.display()));

            let base_build_id = format!(
                "{}-{}-{}",
                std::process::id(),
                seq,
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_nanos()
            );

            let report_res = (|| -> Result<pg_extract::IndexReport, WorktreeError> {
                let mut writer = GraphWriter::open(&tmp_base_path)?;
                let rep = index_workspace(&identity.worktree_root, &config, &mut writer)
                    .map_err(|e| WorktreeError::GitFailed(e.to_string()))?;
                if paths.base_db_path.is_file() {
                    writer.carry_forward_ingest_state(&paths.base_db_path)?;
                }
                if paths.delta_db_path.is_file() {
                    writer.carry_forward_ingest_state(&paths.delta_db_path)?;
                }
                writer.set_meta("repo_id", &identity.repo_id)?;
                writer.set_meta("base_sha", &base_sha)?;
                writer.set_meta("base_build_id", &base_build_id)?;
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
            let _ = fs::remove_file(&paths.delta_db_path);
            let _ = fs::remove_file(format!("{}-wal", paths.delta_db_path.display()));
            let _ = fs::remove_file(format!("{}-shm", paths.delta_db_path.display()));

            let reader = GraphReader::open_immutable_readonly(&paths.base_db_path)?;
            let stats = reader.get_stats()?;
            let prev_manifest = read_manifest(&paths.cache_root)?;
            let mut existing_worktrees = match prev_manifest {
                Some(m) if m.base_sha == base_sha => m.worktrees,
                _ => BTreeMap::new(),
            };
            existing_worktrees.remove(&identity.worktree_id);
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
            Ok(report)
        })?;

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
            compute_nongit_delta(&paths, &identity.worktree_root, &base_sha)?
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

        with_coordinator_lock(&paths.cache_root, &paths.coordinator_lock_path, || {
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
            Ok(())
        })?;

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
    confidence: String,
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
                let (conf, _) = classify_edge_props(&hit.edge_type, &hit.props_json);
                callers.push(CallerEntry {
                    qualified_name: hit.source_qn.clone(),
                    edge_type: hit.edge_type,
                    confidence: conf.as_str().to_string(),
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
    confidence: String,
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
                let (conf, _) = classify_edge_props(&hit.edge_type, &hit.props_json);
                parent.insert(
                    hit.target_qn.clone(),
                    TraceStep {
                        source_qn: hit.source_qn,
                        target_qn: hit.target_qn.clone(),
                        edge_type: hit.edge_type,
                        confidence: conf.as_str().to_string(),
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

fn handle_communities(opts: &mut GlobalOptions, args: &[String]) -> Result<String, CliError> {
    let mut cfg = LeidenConfig::default();
    let mut limit: usize = 30;
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        if try_consume_global_flag(arg, &mut iter, opts)? {
            continue;
        }
        match arg.as_str() {
            "--resolution" => {
                let v = next_flag_value("--resolution", &mut iter)?;
                cfg.resolution = v
                    .parse::<f64>()
                    .map_err(|_| CliError::InvalidArgs(format!("invalid --resolution: {v}")))?;
            }
            "--limit" => {
                let v = next_flag_value("--limit", &mut iter)?;
                limit = v
                    .parse::<usize>()
                    .map_err(|_| CliError::InvalidArgs(format!("invalid --limit: {v}")))?;
            }
            "--include-files" => cfg.include_files = true,
            other => {
                return Err(CliError::InvalidArgs(format!(
                    "unexpected argument for communities: {other}"
                )))
            }
        }
    }

    let (identity, _, paths) = resolve_context(&opts.root, None, true)?;
    let overlay = OverlayReader::open(&paths)?;
    let report = analyze_overlay_with_repo(&overlay, Some(&identity.worktree_root), &cfg)?;
    let shown: Vec<_> = report
        .communities
        .iter()
        .take(limit.clamp(1, 200))
        .cloned()
        .collect();

    if opts.json {
        let payload = serde_json::json!({
            "repo_id": identity.repo_id,
            "worktree_id": identity.worktree_id,
            "modularity_q": report.modularity_q,
            "community_count": report.community_count,
            "edge_confidence_counts": report.edge_confidence_counts,
            "communities": shown,
        });
        Ok(serde_json::to_string_pretty(&payload)?)
    } else if shown.is_empty() {
        Ok("no communities detected".to_string())
    } else {
        let mut out = format!(
            "leiden communities: {} (modularity Q={:.4})\n",
            report.community_count, report.modularity_q
        );
        for c in shown {
            let _ = writeln!(
                &mut out,
                "  {} [{}] members={} internal={} external={} cohesion={:.2}",
                c.id, c.label, c.member_count, c.internal_edges, c.external_edges, c.cohesion
            );
        }
        Ok(out.trim_end().to_string())
    }
}

fn handle_god_nodes(opts: &mut GlobalOptions, args: &[String]) -> Result<String, CliError> {
    let mut cfg = LeidenConfig::default();
    let mut top: usize = 20;
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        if try_consume_global_flag(arg, &mut iter, opts)? {
            continue;
        }
        match arg.as_str() {
            "--top" => {
                let v = next_flag_value("--top", &mut iter)?;
                top = v
                    .parse::<usize>()
                    .map_err(|_| CliError::InvalidArgs(format!("invalid --top: {v}")))?;
            }
            "--min-degree" => {
                let v = next_flag_value("--min-degree", &mut iter)?;
                cfg.min_god_degree = Some(
                    v.parse::<usize>()
                        .map_err(|_| CliError::InvalidArgs(format!("invalid --min-degree: {v}")))?,
                );
            }
            "--include-files" => cfg.include_files = true,
            other => {
                return Err(CliError::InvalidArgs(format!(
                    "unexpected argument for god-nodes: {other}"
                )))
            }
        }
    }
    cfg.max_god_nodes = top.clamp(1, 200);

    let (identity, _, paths) = resolve_context(&opts.root, None, true)?;
    let overlay = OverlayReader::open(&paths)?;
    let report = analyze_overlay_with_repo(&overlay, Some(&identity.worktree_root), &cfg)?;

    if opts.json {
        let payload = serde_json::json!({
            "repo_id": identity.repo_id,
            "worktree_id": identity.worktree_id,
            "modularity_q": report.modularity_q,
            "god_nodes": report.god_nodes,
        });
        Ok(serde_json::to_string_pretty(&payload)?)
    } else if report.god_nodes.is_empty() {
        Ok("no god nodes detected above threshold".to_string())
    } else {
        let mut out = format!("god nodes ({}):\n", report.god_nodes.len());
        for g in report.god_nodes {
            let _ = writeln!(
                &mut out,
                "  [{}] {} ({}) deg={} (in={}, out={}, cross_comm={}, hub={:.2})",
                g.risk_tier,
                g.qualified_name,
                g.community_id,
                g.total_degree,
                g.in_degree,
                g.out_degree,
                g.cross_community_edges,
                g.hub_score
            );
        }
        Ok(out.trim_end().to_string())
    }
}

fn open_overlay_for_compare_target(
    base_repo_id: &str,
    base_paths: &StoragePaths,
    target: &str,
) -> Result<OverlayReader, CliError> {
    let as_path = Path::new(target);
    if as_path.is_dir() {
        let (target_identity, _, target_paths) = resolve_context(as_path, None, true)?;
        if target_identity.repo_id != base_repo_id {
            return Err(CliError::InvalidArgs(format!(
                "cross-repository compare rejected ({} != {base_repo_id})",
                target_identity.repo_id
            )));
        }
        return Ok(OverlayReader::open(&target_paths)?);
    }

    validate_safe_id("worktree_id", target).map_err(|e| CliError::InvalidArgs(e.to_string()))?;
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

    let (base_identity, _, base_paths) = resolve_context(&opts.root, None, true)?;
    let reader_a =
        open_overlay_for_compare_target(&base_identity.repo_id, &base_paths, &positional[0])?;
    let reader_b =
        open_overlay_for_compare_target(&base_identity.repo_id, &base_paths, &positional[1])?;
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

fn handle_status(opts: &mut GlobalOptions, args: &[String]) -> Result<String, CliError> {
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        if try_consume_global_flag(arg, &mut iter, opts)? {
            continue;
        }
        return Err(CliError::InvalidArgs(format!(
            "unexpected argument for status: {arg}"
        )));
    }

    let (identity, base_sha, paths) = resolve_context(&opts.root, None, true)?;
    let summary = build_kpi_summary(&identity, &base_sha, &paths, !opts.read_only)?;
    if opts.json {
        return render_kpi_summary_json(&summary);
    }

    Ok(format!(
        "repo={} sha={} worktree={} indexed={} nodes={} edges={} clusters={} god_nodes={} stale_artifacts={} checkpoints={} elapsed_ms={}",
        summary.repo_id,
        summary.git_sha,
        summary.worktree_id,
        summary.indexed,
        summary.nodes_count,
        summary.edges_count,
        summary.clusters_count,
        summary.god_nodes_count,
        summary.stale_artifacts_count,
        summary.recent_checkpoints.len(),
        summary.elapsed_ms
    ))
}

fn handle_export(opts: &mut GlobalOptions, args: &[String]) -> Result<String, CliError> {
    let mut format = ExportFormat::Json;
    let mut limit: Option<usize> = None;
    let mut entry: Option<String> = None;
    let mut summary = false;
    let mut embed = false;
    let mut output: Option<String> = None;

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
            "--summary" => summary = true,
            "--embed" => embed = true,
            "--output" => {
                let val = next_flag_value("--output", &mut iter)?;
                output = Some(val.to_string());
            }
            other => {
                return Err(CliError::InvalidArgs(format!(
                    "unexpected argument for export: {other}"
                )))
            }
        }
    }

    if summary && format != ExportFormat::Json {
        return Err(CliError::InvalidArgs(
            "--summary is only supported with --format json".to_string(),
        ));
    }

    if format == ExportFormat::MarkdownVault && output.is_none() {
        return Err(CliError::InvalidArgs(
            "--format markdown-vault requires --output <dir>".to_string(),
        ));
    }

    if output.is_some() {
        require_writable(opts, "export --output")?;
    }

    let (identity, base_sha, paths) = resolve_context(&opts.root, None, true)?;
    let safe_output = if let Some(ref out_rel) = output {
        let jail = WorkspaceJail::new(&identity.worktree_root)?;
        let dest = jail.resolve(Path::new(out_rel))?;
        let rel = to_posix_rel(jail.root(), &dest).unwrap_or_else(|_| dest.display().to_string());
        Some((dest, rel))
    } else {
        None
    };

    if format == ExportFormat::MarkdownVault {
        let (dest, _rel) = safe_output.ok_or_else(|| {
            CliError::InvalidArgs("--format markdown-vault requires --output <dir>".to_string())
        })?;
        let stats = export_markdown_vault(&identity, &base_sha, &paths, &dest, limit)?;
        if opts.json {
            return Ok(serde_json::to_string_pretty(&stats)?);
        }
        return Ok(format!(
            "exported Markdown vault ({} files: {} communities, {} symbols, {} vault notes, {} bridges) to {}",
            stats.total_files,
            stats.community_notes,
            stats.symbol_notes,
            stats.vault_notes,
            stats.bridge_notes,
            stats.output_dir
        ));
    }

    let rendered = if summary {
        let kpi = build_kpi_summary(&identity, &base_sha, &paths, !opts.read_only)?;
        render_kpi_summary_json(&kpi)?
    } else {
        match format {
            ExportFormat::Html => {
                let bundle =
                    build_html_bundle(&identity, &base_sha, &paths, limit, entry.as_deref(), embed)?;
                render_standalone_html(&bundle)?
            }
            ExportFormat::Json | ExportFormat::Mermaid | ExportFormat::Dot => {
                let ir = build_canonical_ir(&identity, &base_sha, &paths, limit, entry.as_deref())?;
                match format {
                    ExportFormat::Json => render_ir_json(&ir)?,
                    ExportFormat::Mermaid => render_mermaid(&ir).trim_end().to_string(),
                    ExportFormat::Dot => render_dot(&ir).trim_end().to_string(),
                    ExportFormat::Html | ExportFormat::MarkdownVault => unreachable!(),
                }
            }
            ExportFormat::MarkdownVault => unreachable!(),
        }
    };

    if let Some((dest, rel)) = safe_output {
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent)?;
        }
        let parent = dest.parent().unwrap_or(&identity.worktree_root);
        let seq = BASE_TMP_SEQ.fetch_add(1, Ordering::Relaxed);
        let tmp_dest = parent.join(format!(
            ".{}.tmp.{}.{seq}",
            dest.file_name().and_then(|s| s.to_str()).unwrap_or("export"),
            std::process::id()
        ));
        if let Err(err) = fs::write(&tmp_dest, rendered.as_bytes()).and_then(|_| fs::rename(&tmp_dest, &dest)) {
            let _ = fs::remove_file(&tmp_dest);
            return Err(err.into());
        }
        if opts.json {
            return Ok(serde_json::to_string_pretty(&serde_json::json!({
                "status": "ok",
                "output_path": rel,
                "bytes": rendered.len(),
                "embed": embed,
                "format": match format {
                    ExportFormat::Json => "json",
                    ExportFormat::Mermaid => "mermaid",
                    ExportFormat::Dot => "dot",
                    ExportFormat::Html => "html",
                    ExportFormat::MarkdownVault => "markdown-vault",
                }
            }))?);
        }
        return Ok(format!("exported {} bytes to {}", rendered.len(), rel));
    }

    Ok(rendered)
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
            "vault requires a subcommand: publish|search|sync|claim|release|handoff-enqueue|handoff-transition|timeline|links|pattern|bridge".into(),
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
            let mut updated_at = utc_now_rfc3339();
            let mut touched_files = Vec::new();
            let mut touched_symbols = Vec::new();
            let mut annotations = Vec::new();
            let mut tags = Vec::new();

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
                    "--tag" | "--tags" => push_csv(&mut tags, next_flag_value(arg, &mut iter)?),
                    other => {
                        return Err(CliError::InvalidArgs(format!(
                            "unexpected argument for vault publish: {other}"
                        )))
                    }
                }
            }

            require_writable(opts, "vault publish")?;
            let (identity, _, paths) = resolve_context(&opts.root, None, true)?;
            let code_refs = snapshot_code_refs(
                &identity.worktree_root,
                &touched_files,
                &touched_symbols,
            );
            let capsule = SessionCapsule {
                schema_version: 2,
                session_id: session_id
                    .ok_or_else(|| CliError::InvalidArgs("vault publish requires --session".into()))?,
                harness_id: harness_id
                    .ok_or_else(|| CliError::InvalidArgs("vault publish requires --harness".into()))?,
                repo_id: identity.repo_id.clone(),
                git_sha: identity.head_sha.clone(),
                valid_from_sha: identity.head_sha.clone(),
                superseded_by: None,
                branch: branch.unwrap_or_else(|| identity.branch.clone()),
                worktree_id: worktree_id.unwrap_or_else(|| identity.worktree_id.clone()),
                story_id,
                tags,
                touched_files,
                touched_symbols,
                annotations,
                code_refs,
                truncated: false,
                untrusted_data: true,
                updated_at,
                summary,
                body,
            };
            let written = publish_session_capsule(&paths.vault_root, &capsule)?;
            let _ = rebuild_vault_routing_index(
                &identity.worktree_root,
                &paths.vault_root,
                &identity.repo_id,
                DEFAULT_ROUTING_INDEX_MAX_BYTES,
            );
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
        "pack" => {
            let mut ids: Vec<String> = Vec::new();
            let mut output_dir: Option<String> = None;
            let mut iter = rest.iter();
            while let Some(arg) = iter.next() {
                if try_consume_global_flag(arg, &mut iter, opts)? {
                    continue;
                }
                match arg.as_str() {
                    "--output" | "-o" => {
                        output_dir = Some(next_flag_value(arg, &mut iter)?.into());
                    }
                    other if other.starts_with('-') => {
                        return Err(CliError::InvalidArgs(format!(
                            "unexpected flag for vault pack: {other}"
                        )))
                    }
                    other => ids.push(other.to_string()),
                }
            }
            require_writable(opts, "vault pack")?;
            let (identity, _, paths) = resolve_context(&opts.root, None, true)?;
            let report = pack_portable_capsules(
                &identity.worktree_root,
                &paths.vault_root,
                &identity.repo_id,
                &ids,
                output_dir.as_deref(),
            )?;
            if opts.json {
                Ok(serde_json::to_string_pretty(&report)?)
            } else {
                let mut out = format!(
                    "packed {} portable capsule(s) into {} (vault-index.yaml={} bytes)",
                    report.packed_count, report.output_dir, report.routing_index_bytes
                );
                for item in report.items {
                    let _ = write!(&mut out, "\n  @{} [{}]", item.portable_path, item.freshness);
                }
                Ok(out)
            }
        }
        "read" => {
            let mut id_opt: Option<String> = None;
            let mut iter = rest.iter();
            while let Some(arg) = iter.next() {
                if try_consume_global_flag(arg, &mut iter, opts)? {
                    continue;
                }
                if arg.starts_with('-') {
                    return Err(CliError::InvalidArgs(format!(
                        "unexpected flag for vault read: {arg}"
                    )));
                } else if id_opt.is_none() {
                    id_opt = Some(arg.clone());
                } else {
                    return Err(CliError::InvalidArgs(format!(
                        "unexpected extra arg for vault read: {arg}"
                    )));
                }
            }
            let target_id =
                id_opt.ok_or_else(|| CliError::InvalidArgs("vault read requires <id>".into()))?;
            let (identity, _, paths) = resolve_context(&opts.root, None, true)?;
            let base_opt = paths
                .base_db_path
                .is_file()
                .then_some(paths.base_db_path.as_path());
            let delta_opt = paths
                .delta_db_path
                .is_file()
                .then_some(paths.delta_db_path.as_path());
            let res = read_portable_capsule(
                &identity.worktree_root,
                &paths.vault_root,
                &target_id,
                base_opt,
                delta_opt,
            )?;
            if opts.json {
                Ok(serde_json::to_string_pretty(&res)?)
            } else {
                Ok(format!(
                    "# {} [{}] (freshness={})\n\n{}",
                    res.capsule_id, res.kind, res.freshness, res.markdown
                ))
            }
        }
        "claim" => {
            let mut harness_id: Option<String> = None;
            let mut session_id: Option<String> = None;
            let mut worktree_id: Option<String> = None;
            let mut claimed_at = utc_now_rfc3339();
            let mut claim_list = Vec::new();
            let mut symbol_list: Vec<String> = Vec::new();
            let mut ttl_secs = DEFAULT_LEASE_TTL_SECS;
            let mut owner_pid: Option<u32> = None;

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
                    "--symbol" => symbol_list.push(next_flag_value("--symbol", &mut iter)?.into()),
                    "--ttl" => {
                        let raw = next_flag_value("--ttl", &mut iter)?;
                        ttl_secs = raw
                            .parse::<u64>()
                            .map_err(|_| CliError::InvalidArgs(format!("invalid --ttl: {raw}")))?;
                    }
                    "--pid" => {
                        let raw = next_flag_value("--pid", &mut iter)?;
                        owner_pid = Some(
                            raw.parse::<u32>()
                                .map_err(|_| CliError::InvalidArgs(format!("invalid --pid: {raw}")))?,
                        );
                    }
                    other if other.starts_with('-') => {
                        return Err(CliError::InvalidArgs(format!(
                            "unexpected flag for vault claim: {other}"
                        )))
                    }
                    other => claim_list.push(other.to_string()),
                }
            }

            require_writable(opts, "vault claim")?;
            if claim_list.is_empty() && symbol_list.is_empty() {
                return Err(CliError::InvalidArgs(
                    "vault claim requires at least one --path or --symbol".into(),
                ));
            }
            let (identity, _, paths) = resolve_context(&opts.root, None, true)?;
            let h_id = harness_id
                .ok_or_else(|| CliError::InvalidArgs("vault claim requires --harness".into()))?;
            let s_id = session_id
                .ok_or_else(|| CliError::InvalidArgs("vault claim requires --session".into()))?;
            let wt_id = worktree_id.unwrap_or_else(|| identity.worktree_id.clone());

            let neighbor_map = if !symbol_list.is_empty() && paths.base_db_path.is_file() {
                let mut triples = Vec::new();
                if let Ok(overlay) = OverlayReader::open(&paths) {
                    for sym in &symbol_list {
                        let trimmed = sym.trim();
                        if trimmed.is_empty() {
                            continue;
                        }
                        if let Ok(outbound) = overlay.get_neighbors(trimmed, None, true) {
                            for hit in outbound {
                                triples.push((trimmed.to_string(), hit.target_qn, hit.edge_type));
                            }
                        }
                        if let Ok(inbound) = overlay.get_neighbors(trimmed, None, false) {
                            for hit in inbound {
                                triples.push((trimmed.to_string(), hit.source_qn, hit.edge_type));
                            }
                        }
                    }
                }
                triples
            } else {
                Vec::new()
            };
            let (state, blast_radius_warnings) = claim_paths_and_detect_overlaps(
                &paths.vault_root,
                &PathClaim {
                    harness_id: h_id,
                    session_id: s_id,
                    worktree_id: wt_id,
                    paths: claim_list,
                    symbols: symbol_list,
                    ttl_secs,
                    expires_at: String::new(),
                    owner_pid,
                    claimed_at,
                },
                &neighbor_map,
                &identity.repo_id,
                &identity.branch,
                &identity.head_sha,
            )?;
            if opts.json {
                Ok(serde_json::to_string_pretty(&serde_json::json!({
                    "claims": state.claims,
                    "blast_radius_warnings": blast_radius_warnings,
                    "untrusted_data": true,
                }))?)
            } else if blast_radius_warnings.is_empty() {
                Ok(format!("active claims: {}", state.claims.len()))
            } else {
                Ok(format!(
                    "active claims: {} (blast_radius_warnings: {})",
                    state.claims.len(),
                    blast_radius_warnings.len()
                ))
            }
        }
        "release" => {
            let mut harness_id: Option<String> = None;
            let mut session_id: Option<String> = None;
            let mut release_list = Vec::new();
            let mut symbol_list: Vec<String> = Vec::new();

            let mut iter = rest.iter();
            while let Some(arg) = iter.next() {
                if try_consume_global_flag(arg, &mut iter, opts)? {
                    continue;
                }
                match arg.as_str() {
                    "--harness" => harness_id = Some(next_flag_value("--harness", &mut iter)?.into()),
                    "--session" => session_id = Some(next_flag_value("--session", &mut iter)?.into()),
                    "--path" => release_list.push(next_flag_value("--path", &mut iter)?.into()),
                    "--symbol" => symbol_list.push(next_flag_value("--symbol", &mut iter)?.into()),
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
            let path_filter = if release_list.is_empty() {
                None
            } else {
                Some(release_list.as_slice())
            };
            let sym_filter = if symbol_list.is_empty() {
                None
            } else {
                Some(symbol_list.as_slice())
            };
            let state = release_lease(&paths.vault_root, &h, &s, path_filter, sym_filter)?;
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
            let mut to_session: Option<String> = None;
            let mut correlation_id: Option<String> = None;
            let mut hop_count: u8 = 0;
            let mut idempotency_key: Option<String> = None;
            let mut branch: Option<String> = None;
            let mut worktree_id: Option<String> = None;
            let mut story_id = String::new();
            let mut title: Option<String> = None;
            let mut summary: Option<String> = None;
            let mut touched_files = Vec::new();
            let mut touched_symbols = Vec::new();
            let mut annotations = Vec::new();
            let mut timestamp = utc_now_rfc3339();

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
                    "--to-session" => {
                        to_session = Some(next_flag_value("--to-session", &mut iter)?.into())
                    }
                    "--correlation-id" => {
                        correlation_id = Some(next_flag_value("--correlation-id", &mut iter)?.into())
                    }
                    "--hop-count" => {
                        let raw = next_flag_value("--hop-count", &mut iter)?;
                        hop_count = raw.parse::<u8>().map_err(|_| {
                            CliError::InvalidArgs(format!("invalid --hop-count: {raw}"))
                        })?;
                        if hop_count > MAX_COORDINATION_HOPS {
                            return Err(CliError::InvalidArgs(format!(
                                "--hop-count {hop_count} exceeds MAX_COORDINATION_HOPS ({MAX_COORDINATION_HOPS})"
                            )));
                        }
                    }
                    "--idempotency-key" => {
                        idempotency_key =
                            Some(next_flag_value("--idempotency-key", &mut iter)?.into())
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
                    to_session,
                    correlation_id,
                    hop_count,
                    idempotency_key,
                    result_capsule_id: None,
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
            let mut result_capsule_id: Option<String> = None;
            let mut updated_at = utc_now_rfc3339();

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
                    "--result-capsule" => {
                        result_capsule_id =
                            Some(next_flag_value("--result-capsule", &mut iter)?.into())
                    }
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
            let updated = transition_handoff_with_result(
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
                result_capsule_id.as_deref(),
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
        "events" => {
            let mut since_seq: u64 = 0;
            let mut kind_filter: Option<GraphEventKind> = None;
            let mut limit: usize = 50;
            let mut iter = rest.iter();
            while let Some(arg) = iter.next() {
                if try_consume_global_flag(arg, &mut iter, opts)? {
                    continue;
                }
                match arg.as_str() {
                    "--since" => {
                        let raw = next_flag_value("--since", &mut iter)?;
                        since_seq = raw.parse::<u64>().map_err(|_| {
                            CliError::InvalidArgs(format!("invalid --since: {raw}"))
                        })?;
                    }
                    "--kind" => {
                        let raw = next_flag_value("--kind", &mut iter)?;
                        kind_filter = Some(GraphEventKind::from_filter_str(raw).ok_or_else(
                            || CliError::InvalidArgs(format!("invalid --kind: {raw}")),
                        )?);
                    }
                    "--limit" => {
                        let raw = next_flag_value("--limit", &mut iter)?;
                        limit = raw.parse::<usize>().map_err(|_| {
                            CliError::InvalidArgs(format!("invalid --limit: {raw}"))
                        })?;
                    }
                    other => {
                        return Err(CliError::InvalidArgs(format!(
                            "unexpected arg for vault events: {other}"
                        )))
                    }
                }
            }
            let (_, _, paths) = resolve_context(&opts.root, None, true)?;
            let polled = read_events_since(&paths.vault_root, since_seq, kind_filter, limit)?;
            if opts.json {
                Ok(serde_json::to_string_pretty(&polled)?)
            } else if polled.occurrences.is_empty() {
                Ok(format!("no events after seq {since_seq}"))
            } else {
                let mut out = String::new();
                for ev in &polled.occurrences {
                    let _ = writeln!(
                        &mut out,
                        "#{} [{}] {} ({}/{}) hop={} :: {}",
                        ev.seq,
                        ev.created_at,
                        ev.kind.sep3415_name(),
                        ev.harness_id,
                        ev.session_id,
                        ev.hop_count,
                        ev.summary
                    );
                }
                let _ = writeln!(
                    &mut out,
                    "next_seq={} has_more={}",
                    polled.next_seq, polled.has_more
                );
                Ok(out.trim_end().to_string())
            }
        }
        "watch" => {
            let mut cursor: u64 = 0;
            let mut kind_filter: Option<GraphEventKind> = None;
            let mut interval_ms: u64 = 250;
            let mut max_events: Option<usize> = None;
            let mut timeout_secs: u64 = 30;
            let mut iter = rest.iter();
            while let Some(arg) = iter.next() {
                if try_consume_global_flag(arg, &mut iter, opts)? {
                    continue;
                }
                match arg.as_str() {
                    "--since" => {
                        let raw = next_flag_value("--since", &mut iter)?;
                        cursor = raw.parse::<u64>().map_err(|_| {
                            CliError::InvalidArgs(format!("invalid --since: {raw}"))
                        })?;
                    }
                    "--kind" => {
                        let raw = next_flag_value("--kind", &mut iter)?;
                        kind_filter = Some(GraphEventKind::from_filter_str(raw).ok_or_else(
                            || CliError::InvalidArgs(format!("invalid --kind: {raw}")),
                        )?);
                    }
                    "--interval-ms" => {
                        let raw = next_flag_value("--interval-ms", &mut iter)?;
                        interval_ms = raw
                            .parse::<u64>()
                            .map_err(|_| {
                                CliError::InvalidArgs(format!("invalid --interval-ms: {raw}"))
                            })?
                            .clamp(50, 5_000);
                    }
                    "--max-events" => {
                        let raw = next_flag_value("--max-events", &mut iter)?;
                        max_events = Some(raw.parse::<usize>().map_err(|_| {
                            CliError::InvalidArgs(format!("invalid --max-events: {raw}"))
                        })?);
                    }
                    "--timeout-secs" => {
                        let raw = next_flag_value("--timeout-secs", &mut iter)?;
                        timeout_secs = raw
                            .parse::<u64>()
                            .map_err(|_| {
                                CliError::InvalidArgs(format!("invalid --timeout-secs: {raw}"))
                            })?
                            .clamp(1, 3_600);
                    }
                    other => {
                        return Err(CliError::InvalidArgs(format!(
                            "unexpected arg for vault watch: {other}"
                        )))
                    }
                }
            }
            let (_, _, paths) = resolve_context(&opts.root, None, true)?;
            if max_events == Some(0) {
                return Ok(String::new());
            }
            let deadline =
                std::time::Instant::now() + std::time::Duration::from_secs(timeout_secs);
            let mut emitted: usize = 0;
            let mut stdout = std::io::stdout();
            loop {
                let batch_limit = max_events
                    .map(|m| m.saturating_sub(emitted).clamp(1, 200))
                    .unwrap_or(50);
                let polled = read_events_since(&paths.vault_root, cursor, kind_filter, batch_limit)?;
                for ev in polled.occurrences {
                    cursor = cursor.max(ev.seq);
                    let line = serde_json::to_string(&ev)?;
                    use std::io::Write as _;
                    writeln!(stdout, "{line}")?;
                    stdout.flush()?;
                    emitted += 1;
                    if max_events.is_some_and(|m| emitted >= m) {
                        return Ok(String::new());
                    }
                }
                if std::time::Instant::now() >= deadline {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(interval_ms));
            }
            Ok(String::new())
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
        "pattern" => {
            if rest.is_empty() {
                return Err(CliError::InvalidArgs(
                    "vault pattern requires <decision|lesson|runbook|checkpoint|profile|garden>".into(),
                ));
            }
            let kind = VaultPatternKind::parse(&rest[0])
                .map_err(|e| CliError::InvalidArgs(e.to_string()))?;
            let mut id: Option<String> = None;
            let mut title: Option<String> = None;
            let mut body = String::new();
            let mut summary = String::new();
            let mut harness_id = "cli".to_string();
            let mut session_id = String::new();
            let mut status = "active".to_string();
            let mut supersedes: Option<String> = None;
            let mut supersedes_harness: Option<String> = None;
            let mut files: Vec<String> = Vec::new();
            let mut symbols: Vec<String> = Vec::new();
            let mut tags: Vec<String> = Vec::new();
            let mut updated_at = utc_now_rfc3339();

            let mut iter = rest[1..].iter();
            while let Some(arg) = iter.next() {
                if try_consume_global_flag(arg, &mut iter, opts)? {
                    continue;
                }
                match arg.as_str() {
                    "--id" => id = Some(next_flag_value("--id", &mut iter)?.into()),
                    "--title" => title = Some(next_flag_value("--title", &mut iter)?.into()),
                    "--body" => body = next_flag_value("--body", &mut iter)?.into(),
                    "--summary" => summary = next_flag_value("--summary", &mut iter)?.into(),
                    "--harness" => harness_id = next_flag_value("--harness", &mut iter)?.into(),
                    "--session" => session_id = next_flag_value("--session", &mut iter)?.into(),
                    "--status" => status = next_flag_value("--status", &mut iter)?.into(),
                    "--supersedes" => {
                        supersedes = Some(next_flag_value("--supersedes", &mut iter)?.into())
                    }
                    "--supersedes-harness" => {
                        supersedes_harness =
                            Some(next_flag_value("--supersedes-harness", &mut iter)?.into())
                    }
                    "--updated-at" => updated_at = next_flag_value("--updated-at", &mut iter)?.into(),
                    "--files" | "--file" => push_csv(&mut files, next_flag_value(arg, &mut iter)?),
                    "--symbols" | "--symbol" => push_csv(&mut symbols, next_flag_value(arg, &mut iter)?),
                    "--tags" | "--tag" => push_csv(&mut tags, next_flag_value(arg, &mut iter)?),
                    other => {
                        return Err(CliError::InvalidArgs(format!(
                            "unexpected argument for vault pattern: {other}"
                        )))
                    }
                }
            }

            require_writable(opts, "vault pattern")?;
            let entry_id =
                id.ok_or_else(|| CliError::InvalidArgs("vault pattern requires --id".into()))?;
            let entry_title =
                title.ok_or_else(|| CliError::InvalidArgs("vault pattern requires --title".into()))?;
            if supersedes
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                == Some(entry_id.as_str())
            {
                return Err(CliError::InvalidArgs(
                    "supersedes ID must differ from entry ID".into(),
                ));
            }
            let (identity, _, paths) = resolve_context(&opts.root, None, true)?;
            let code_refs = snapshot_code_refs(&identity.worktree_root, &files, &symbols);
            let entry = VaultPatternEntry {
                id: entry_id.clone(),
                kind,
                title: entry_title,
                harness_id: harness_id.clone(),
                session_id,
                repo_id: identity.repo_id.clone(),
                git_sha: identity.head_sha.clone(),
                branch: identity.branch.clone(),
                worktree_id: identity.worktree_id.clone(),
                status,
                valid_from_sha: identity.head_sha.clone(),
                valid_to_sha: None,
                superseded_by: None,
                tags,
                touched_files: files,
                touched_symbols: symbols,
                code_refs,
                native_artifact_refs: Vec::new(),
                updated_at,
                summary: if summary.is_empty() { body.clone() } else { summary },
                body,
            };
            let written = publish_pattern_entry(&paths.vault_root, &entry)?;
            if let Some(old_id) = supersedes.as_deref().filter(|s| !s.trim().is_empty()) {
                supersede_pattern_entry(
                    &paths.vault_root,
                    kind,
                    Some(supersedes_harness.as_deref().unwrap_or(&harness_id)),
                    old_id,
                    &entry_id,
                    &identity.head_sha,
                )?;
            }
            let graph_reader = if paths.base_db_path.is_file() {
                Some(GraphReader::open_immutable_readonly(&paths.base_db_path)?)
            } else {
                None
            };
            let link_stats = link_vault_to_graph(&paths.vault_root, graph_reader.as_ref())?;
            if opts.json {
                Ok(serde_json::to_string_pretty(&serde_json::json!({
                    "published": true,
                    "kind": kind.as_str(),
                    "id": entry_id,
                    "path": written.to_string_lossy().replace('\\', "/"),
                    "link_stats": link_stats,
                }))?)
            } else {
                Ok(format!("published {} pattern {}", kind.as_str(), entry_id))
            }
        }
        "bridge" => {
            let mut do_scan = false;
            let mut check_stale = false;
            let mut iter = rest.iter();
            while let Some(arg) = iter.next() {
                if try_consume_global_flag(arg, &mut iter, opts)? {
                    continue;
                }
                match arg.as_str() {
                    "--scan" => do_scan = true,
                    "--check-stale" => check_stale = true,
                    other => {
                        return Err(CliError::InvalidArgs(format!(
                            "unexpected argument for vault bridge: {other}"
                        )))
                    }
                }
            }

            let (identity, _, paths) = resolve_context(&opts.root, None, true)?;
            let sync_report = if do_scan {
                require_writable(opts, "vault bridge --scan")?;
                let rep = bridge_native_artifacts_with_axis(
                    &identity.worktree_root,
                    &paths.vault_root,
                    &[],
                    &identity.repo_id,
                    &identity.head_sha,
                    &utc_now_rfc3339(),
                )?;
                let graph_reader = if paths.base_db_path.is_file() {
                    Some(GraphReader::open_immutable_readonly(&paths.base_db_path)?)
                } else {
                    None
                };
                let _ = link_vault_to_graph(&paths.vault_root, graph_reader.as_ref())?;
                Some(rep)
            } else {
                None
            };

            let pointers = read_artifact_bridge(&paths.vault_root)?;
            let discovered = if pointers.is_empty() && !do_scan {
                scan_native_artifacts(&identity.worktree_root, &[])?
            } else {
                Vec::new()
            };
            let freshness = if check_stale || !pointers.is_empty() || !list_pattern_entries(&paths.vault_root, None)?.is_empty() {
                let base_opt = paths.base_db_path.is_file().then_some(paths.base_db_path.as_path());
                let delta_opt = paths.delta_db_path.is_file().then_some(paths.delta_db_path.as_path());
                Some(evaluate_freshness(
                    &identity.worktree_root,
                    &paths.vault_root,
                    base_opt,
                    delta_opt,
                )?)
            } else {
                None
            };

            if opts.json {
                Ok(serde_json::to_string_pretty(&serde_json::json!({
                    "sync_report": sync_report,
                    "bridged_pointers": pointers,
                    "discovered_unbridged": discovered,
                    "freshness": freshness,
                }))?)
            } else {
                let stale_cnt = freshness
                    .as_ref()
                    .map(|f| f.stale_by_code_change_count)
                    .unwrap_or(0);
                Ok(format!(
                    "vault bridge: {} bridged pointers ({} unbridged discovered), {} STALE_BY_CODE_CHANGE",
                    pointers.len(),
                    discovered.len(),
                    stale_cnt
                ))
            }
        }
        other => Err(CliError::InvalidArgs(format!(
            "unknown vault subcommand '{other}'"
        ))),
    }
}

fn push_csv(out: &mut Vec<String>, raw: &str) {
    for part in raw.split(',') {
        let trimmed = part.trim();
        if !trimmed.is_empty() {
            out.push(trimmed.to_string());
        }
    }
}

fn handle_context(opts: &mut GlobalOptions, args: &[String]) -> Result<String, CliError> {
    let mut task: Option<String> = None;
    let mut files: Vec<String> = Vec::new();
    let mut harness_id: Option<String> = None;
    let mut max_chars: usize = 4_000;

    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        if try_consume_global_flag(arg, &mut iter, opts)? {
            continue;
        }
        match arg.as_str() {
            "--files" | "--file" => push_csv(&mut files, next_flag_value(arg, &mut iter)?),
            "--harness" => harness_id = Some(next_flag_value("--harness", &mut iter)?.into()),
            "--max-chars" => {
                let v = next_flag_value("--max-chars", &mut iter)?;
                max_chars = v
                    .parse::<usize>()
                    .map_err(|_| CliError::InvalidArgs(format!("invalid --max-chars: {v}")))?;
            }
            other if other.starts_with('-') => {
                return Err(CliError::InvalidArgs(format!(
                    "unexpected flag for context: {other}"
                )))
            }
            other => {
                if task.is_none() {
                    task = Some(other.to_string());
                } else {
                    task = Some(format!("{} {other}", task.as_deref().unwrap_or("")));
                }
            }
        }
    }

    let task_q = task.ok_or_else(|| CliError::InvalidArgs("context requires <task>".into()))?;
    let mut mcp_args = serde_json::json!({
        "task": task_q,
        "files": files,
        "max_chars": max_chars.clamp(500, 5_000),
    });
    if let Some(h) = harness_id {
        mcp_args["harness_id"] = serde_json::Value::String(h);
    }

    let outcome = execute_tool(&opts.root, "pg_context", &mcp_args)?;
    if outcome.is_error {
        return Err(CliError::InvalidArgs(outcome.payload.to_string()));
    }
    if opts.json {
        Ok(serde_json::to_string_pretty(&outcome.payload)?)
    } else {
        let g_cnt = outcome.payload["graph_hits"].as_array().map(|a| a.len()).unwrap_or(0);
        let v_cnt = outcome.payload["vault_hits"].as_array().map(|a| a.len()).unwrap_or(0);
        let n_cnt = outcome.payload["native_artifacts"].as_array().map(|a| a.len()).unwrap_or(0);
        let s_cnt = outcome.payload["stale_alerts"].as_array().map(|a| a.len()).unwrap_or(0);
        Ok(format!(
            "context '{}': graph_hits={} vault_hits={} native_artifacts={} stale_alerts={}",
            outcome.payload["task"].as_str().unwrap_or(""),
            g_cnt,
            v_cnt,
            n_cnt,
            s_cnt
        ))
    }
}

fn handle_checkpoint(opts: &mut GlobalOptions, args: &[String]) -> Result<String, CliError> {
    let mut harness_id: Option<String> = None;
    let mut session_id: Option<String> = None;
    let mut goal: Option<String> = None;
    let mut checkpoint_id: Option<String> = None;
    let mut completed: Vec<String> = Vec::new();
    let mut next: Vec<String> = Vec::new();
    let mut blockers: Vec<String> = Vec::new();
    let mut files: Vec<String> = Vec::new();
    let mut symbols: Vec<String> = Vec::new();
    let mut native_artifact: Option<String> = None;
    let mut supersedes: Option<String> = None;
    let mut supersedes_harness: Option<String> = None;
    let mut updated_at = utc_now_rfc3339();

    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        if try_consume_global_flag(arg, &mut iter, opts)? {
            continue;
        }
        match arg.as_str() {
            "--harness" => harness_id = Some(next_flag_value("--harness", &mut iter)?.into()),
            "--session" => session_id = Some(next_flag_value("--session", &mut iter)?.into()),
            "--goal" => goal = Some(next_flag_value("--goal", &mut iter)?.into()),
            "--id" => checkpoint_id = Some(next_flag_value("--id", &mut iter)?.into()),
            "--supersedes" => supersedes = Some(next_flag_value("--supersedes", &mut iter)?.into()),
            "--supersedes-harness" => {
                supersedes_harness = Some(next_flag_value("--supersedes-harness", &mut iter)?.into())
            }
            "--completed" => push_csv(&mut completed, next_flag_value("--completed", &mut iter)?),
            "--next" => push_csv(&mut next, next_flag_value("--next", &mut iter)?),
            "--blockers" => push_csv(&mut blockers, next_flag_value("--blockers", &mut iter)?),
            "--files" | "--file" => push_csv(&mut files, next_flag_value(arg, &mut iter)?),
            "--symbols" | "--symbol" => push_csv(&mut symbols, next_flag_value(arg, &mut iter)?),
            "--native-artifact" => {
                native_artifact = Some(next_flag_value("--native-artifact", &mut iter)?.into())
            }
            "--updated-at" => updated_at = next_flag_value("--updated-at", &mut iter)?.into(),
            other => {
                return Err(CliError::InvalidArgs(format!(
                    "unexpected argument for checkpoint: {other}"
                )))
            }
        }
    }

    require_writable(opts, "checkpoint")?;
    let h = harness_id.ok_or_else(|| CliError::InvalidArgs("checkpoint requires --harness".into()))?;
    let s = session_id.ok_or_else(|| CliError::InvalidArgs("checkpoint requires --session".into()))?;
    let g = goal.ok_or_else(|| CliError::InvalidArgs("checkpoint requires --goal".into()))?;

    let (identity, _, paths) = resolve_context(&opts.root, None, true)?;
    let graph_reader = if paths.delta_db_path.is_file() {
        Some(GraphReader::open_immutable_readonly(&paths.delta_db_path)?)
    } else if paths.base_db_path.is_file() {
        Some(GraphReader::open_immutable_readonly(&paths.base_db_path)?)
    } else {
        None
    };

    let outcome = create_checkpoint_with_options(
        &identity.worktree_root,
        &paths.vault_root,
        graph_reader.as_ref(),
        &CheckpointInput {
            checkpoint_id,
            pattern: None,
            title: None,
            status: None,
            tags: Vec::new(),
            repo_id: identity.repo_id.clone(),
            git_sha: identity.head_sha.clone(),
            supersedes,
            harness_id: h,
            session_id: s,
            goal: g,
            completed_steps: completed,
            next_steps: next,
            blockers,
            touched_files: files,
            touched_symbols: symbols,
            native_artifact_path: native_artifact,
            branch: identity.branch,
            worktree_id: identity.worktree_id,
            updated_at,
        },
        supersedes_harness.as_deref(),
        None,
    )?;

    if opts.json {
        Ok(serde_json::to_string_pretty(&outcome)?)
    } else {
        Ok(format!(
            "saved checkpoint {} ({} code_refs)",
            outcome.checkpoint_id, outcome.code_refs_count
        ))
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
            "ingest requires <calls|sarif|annotations|scip> <file>".into(),
        ));
    }

    let kind = positional[0].as_str();
    let file_arg = positional[1].as_str();
    if !matches!(kind, "calls" | "sarif" | "annotations" | "scip") {
        return Err(CliError::InvalidArgs(format!(
            "unsupported ingest kind '{kind}' (expected calls, sarif, annotations, or scip)"
        )));
    }

    require_writable(opts, "ingest")?;

    let (identity, _, paths) = resolve_context(&opts.root, None, true)?;
    let jail = WorkspaceJail::new(&identity.worktree_root)?;
    let resolved_file = jail.resolve(Path::new(file_arg))?;
    let raw_json = fs::read_to_string(&resolved_file)?;

    let target_layer = if kind == "scip" {
        if paths.base_db_path.is_file() {
            "base"
        } else {
            return Err(CliError::InvalidArgs(
                "ingest scip requires an existing base index; run `project-graph index --base` first"
                    .into(),
            ));
        }
    } else if paths.base_db_path.is_file() {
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
        "scip" => {
            payload.insert("kind".to_string(), serde_json::json!("scip"));
            payload.insert("scip".to_string(), val);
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
        "scip" => report.scip_edges_upserted,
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
            "scip_edges_upserted": report.scip_edges_upserted,
        }))?)
    } else {
        Ok(format!(
            "ingested {ingested_count} {kind} records into {target_layer} DB (deduplicated={})",
            report.deduplicated
        ))
    }
}

fn handle_census(opts: &mut GlobalOptions, args: &[String]) -> Result<String, CliError> {
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        if try_consume_global_flag(arg, &mut iter, opts)? {
            continue;
        }
        return Err(CliError::InvalidArgs(format!(
            "unexpected flag or argument for census: {arg}"
        )));
    }
    let config = ProjectGraphConfig::load_from_root(&opts.root)?;
    let report = run_corpus_census(&opts.root, &config)?;
    if opts.json {
        Ok(serde_json::to_string_pretty(&report)?)
    } else {
        let code = report.counts_by_role.get("code").copied().unwrap_or(0);
        let test = report.counts_by_role.get("test").copied().unwrap_or(0);
        let fixture = report.counts_by_role.get("fixture").copied().unwrap_or(0);
        let generated = report.counts_by_role.get("generated").copied().unwrap_or(0);
        let mut out = format!(
            "census: total={} (code={code}, test={test}, fixture={fixture}, generated={generated}, bloat_warning={})",
            report.total_files, report.bloat_warning
        );
        if !report.recommended_pgignore.is_empty() {
            let _ = write!(
                &mut out,
                "\nrecommended .pgignore: {}",
                report.recommended_pgignore.join(", ")
            );
        }
        Ok(out)
    }
}

fn handle_locate(opts: &mut GlobalOptions, args: &[String]) -> Result<String, CliError> {
    let mut compact = false;
    let mut include_neighbors = false;
    let mut targets: Vec<String> = Vec::new();
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        if try_consume_global_flag(arg, &mut iter, opts)? {
            continue;
        }
        match arg.as_str() {
            "--compact" => compact = true,
            "--neighbors" => include_neighbors = true,
            other if other.starts_with('-') => {
                return Err(CliError::InvalidArgs(format!(
                    "unexpected flag for locate: {other}"
                )))
            }
            other => targets.push(other.to_string()),
        }
    }
    if targets.is_empty() {
        return Err(CliError::InvalidArgs(
            "locate requires at least one <file:line> target".into(),
        ));
    }
    let (identity, _, paths) = resolve_context(&opts.root, None, true)?;
    let overlay = OverlayReader::open(&paths)?;
    let hits = overlay.locate_enclosing_symbols(
        &identity.worktree_root,
        &targets,
        include_neighbors,
    )?;
    let compact_lines: Vec<String> = hits.iter().map(|h| h.compact_ref.clone()).collect();
    if opts.json {
        Ok(serde_json::to_string_pretty(&serde_json::json!({
            "count": hits.len(),
            "hits": hits,
            "compact_lines": compact_lines,
        }))?)
    } else if compact || !hits.is_empty() {
        Ok(compact_lines.join("\n"))
    } else {
        Ok("no enclosing symbols found".to_string())
    }
}

fn handle_context_pack(opts: &mut GlobalOptions, args: &[String]) -> Result<String, CliError> {
    let mut task: Option<String> = None;
    let mut max_chars: Option<usize> = None;
    let mut include_source = false;
    let mut max_files: Option<usize> = None;

    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        if try_consume_global_flag(arg, &mut iter, opts)? {
            continue;
        }
        match arg.as_str() {
            "--max-chars" => {
                let v = next_flag_value("--max-chars", &mut iter)?;
                max_chars = Some(
                    v.parse::<usize>()
                        .map_err(|_| CliError::InvalidArgs(format!("invalid --max-chars: {v}")))?,
                );
            }
            "--include-source" => include_source = true,
            "--max-files" => {
                let v = next_flag_value("--max-files", &mut iter)?;
                max_files = Some(
                    v.parse::<usize>()
                        .map_err(|_| CliError::InvalidArgs(format!("invalid --max-files: {v}")))?,
                );
            }
            other if other.starts_with('-') => {
                return Err(CliError::InvalidArgs(format!(
                    "unexpected flag for context-pack: {other}"
                )))
            }
            other if task.is_none() => task = Some(other.to_string()),
            other => {
                return Err(CliError::InvalidArgs(format!(
                    "unexpected extra arg for context-pack: {other}"
                )))
            }
        }
    }

    let task_str =
        task.ok_or_else(|| CliError::InvalidArgs("context-pack requires <task>".into()))?;
    let (identity, _, paths) = resolve_context(&opts.root, None, true)?;
    let pack = build_context_pack_with_options(
        &identity,
        &paths,
        &task_str,
        include_source,
        max_files,
    )?;
    let (default_cap, ceiling_cap) = if include_source {
        let tier_cap = pack
            .source_budget
            .map(|b| b.max_output_chars)
            .unwrap_or(13_000);
        (tier_cap, 24_000)
    } else {
        (DEFAULT_CONTEXT_PACK_MAX_CHARS, 5_000)
    };
    let effective_cap = max_chars.unwrap_or(default_cap).min(ceiling_cap);
    let bounded_cap = if effective_cap > 1 {
        effective_cap - 1
    } else {
        effective_cap
    };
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

fn handle_ui(opts: &mut GlobalOptions, args: &[String]) -> Result<String, CliError> {
    let mut port: u16 = 0;
    let mut open_browser = true;
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        if try_consume_global_flag(arg, &mut iter, opts)? {
            continue;
        }
        match arg.as_str() {
            "--port" => {
                let raw = next_flag_value("--port", &mut iter)?;
                port = raw
                    .parse::<u16>()
                    .map_err(|_| CliError::InvalidArgs(format!("invalid --port '{raw}'")))?;
                if is_prohibited_port(port) {
                    return Err(CliError::InvalidArgs(format!(
                        "port {port} is prohibited by infrastructure port isolation policy"
                    )));
                }
            }
            "--no-open" => open_browser = false,
            other => {
                return Err(CliError::InvalidArgs(format!(
                    "unexpected argument for ui: {other}"
                )))
            }
        }
    }

    run_ui_server(UiServerConfig {
        root: opts.root.clone(),
        port,
        read_only: opts.read_only,
        open_browser,
    })
}
