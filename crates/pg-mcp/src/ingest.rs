use crate::scip_ingest::parse_scip_overlay_payload;
use crate::McpError;
use pg_core::{redact_secrets_and_paths, sha256_hex, to_posix_rel, RepoIdentity, StoragePaths, WorkspaceJail};
use pg_store::{AnnotationInput, GraphWriter, ObservedCallInput, ScipEdgeInput};
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeSet;
use std::path::{Component, Path, PathBuf};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct IngestObservedCall {
    pub caller_qn: String,
    pub callee_qn: String,
    #[serde(default)]
    pub label: String,
    #[serde(default = "default_hit_count")]
    pub hit_count: i64,
    #[serde(default = "default_last_seen")]
    pub last_seen: String,
}

fn default_hit_count() -> i64 {
    1
}

fn default_last_seen() -> String {
    pg_core::utc_now_rfc3339()
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct IngestDiagnostic {
    pub tool: String,
    pub rule_id: String,
    #[serde(default = "default_severity")]
    pub severity: String,
    pub file_path: String,
    #[serde(default)]
    pub line: i64,
    #[serde(default)]
    pub target_qn: Option<String>,
    pub message: String,
}

fn default_severity() -> String {
    "warning".to_string()
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct IngestAnnotation {
    #[serde(default = "default_namespace")]
    pub namespace: String,
    pub key: String,
    #[serde(default)]
    pub file_path: String,
    #[serde(default)]
    pub line: i64,
    #[serde(default)]
    pub target_qn: Option<String>,
}

fn default_namespace() -> String {
    "external".to_string()
}

#[derive(Debug, Clone, Serialize)]
pub struct IngestReport {
    pub db_path: String,
    pub deduplicated: bool,
    pub observed_calls_upserted: usize,
    pub diagnostics_inserted: usize,
    pub annotations_upserted: usize,
    pub scip_edges_upserted: usize,
}

fn normalize_ingest_rel_path(raw: &str, jail: &WorkspaceJail) -> Result<String, McpError> {
    let stripped = raw
        .trim()
        .strip_prefix("file://")
        .unwrap_or(raw.trim())
        .replace('\\', "/");
    if stripped.is_empty() {
        return Ok(String::new());
    }
    if stripped.contains('\0') {
        return Err(pg_core::CoreError::PathEscape(raw.to_string()).into());
    }
    let p = Path::new(&stripped);
    if p.components().any(|c| matches!(c, Component::ParentDir)) {
        return Err(pg_core::CoreError::PathEscape(raw.to_string()).into());
    }

    if p.is_absolute() {
        let resolved = resolve_possibly_nonexistent(p, jail, raw)?;
        return Ok(to_posix_rel(jail.root(), &resolved)?);
    }

    // For relative paths (possibly non-existent), validate every existing prefix through WorkspaceJail
    // so symlinks pointing outside the workspace cannot mask escapes.
    let mut parts = Vec::new();
    let mut walk = jail.root().to_path_buf();
    for comp in p.components() {
        if let Component::Normal(seg) = comp {
            walk.push(seg);
            if walk.symlink_metadata().is_ok() {
                let resolved = jail.resolve(&walk)?;
                if walk == jail.root().join(p) {
                    return Ok(to_posix_rel(jail.root(), &resolved)?);
                }
            }
            parts.push(seg.to_string_lossy().into_owned());
        }
    }
    Ok(parts.join("/"))
}

fn resolve_possibly_nonexistent(
    abs_path: &Path,
    jail: &WorkspaceJail,
    raw: &str,
) -> Result<PathBuf, McpError> {
    if abs_path.exists() {
        return Ok(jail.resolve(abs_path)?);
    }
    let mut probe = abs_path.to_path_buf();
    let mut tail: Vec<String> = Vec::new();
    while !probe.exists() {
        let Some(name) = probe.file_name() else {
            return Err(pg_core::CoreError::PathEscape(raw.to_string()).into());
        };
        tail.push(name.to_string_lossy().into_owned());
        let Some(parent) = probe.parent() else {
            return Err(pg_core::CoreError::PathEscape(raw.to_string()).into());
        };
        probe = parent.to_path_buf();
    }
    let mut resolved = jail.resolve(&probe)?;
    for seg in tail.into_iter().rev() {
        resolved.push(seg);
    }
    Ok(resolved)
}

fn extract_sarif_diagnostics(
    sarif: &Value,
    jail: &WorkspaceJail,
) -> Result<Vec<IngestDiagnostic>, McpError> {
    let mut out = Vec::new();
    let Some(runs) = sarif.get("runs").and_then(|v| v.as_array()) else {
        return Ok(out);
    };

    for run in runs {
        let tool_name = run
            .pointer("/tool/driver/name")
            .and_then(|v| v.as_str())
            .unwrap_or("sarif")
            .to_string();

        let Some(results) = run.get("results").and_then(|v| v.as_array()) else {
            continue;
        };

        for res in results {
            let rule_id = res
                .get("ruleId")
                .and_then(|v| v.as_str())
                .unwrap_or("unknown")
                .to_string();
            let severity = res
                .get("level")
                .and_then(|v| v.as_str())
                .unwrap_or("warning")
                .to_string();
            let raw_msg = res
                .pointer("/message/text")
                .and_then(|v| v.as_str())
                .or_else(|| res.pointer("/message/markdown").and_then(|v| v.as_str()))
                .unwrap_or("")
                .to_string();
            let message = redact_secrets_and_paths(&raw_msg);

            let locations = res.get("locations").and_then(|v| v.as_array());
            if let Some(locs) = locations.filter(|l| !l.is_empty()) {
                for loc in locs {
                    let raw_uri = loc
                        .pointer("/physicalLocation/artifactLocation/uri")
                        .and_then(|v| v.as_str())
                        .unwrap_or("");
                    let file_path = normalize_ingest_rel_path(raw_uri, jail)?;
                    let line = loc
                        .pointer("/physicalLocation/region/startLine")
                        .and_then(|v| v.as_i64())
                        .unwrap_or(0);
                    let target_qn = loc
                        .get("logicalLocations")
                        .and_then(|v| v.as_array())
                        .and_then(|arr| arr.first())
                        .and_then(|ll| {
                            ll.get("fullyQualifiedName")
                                .or_else(|| ll.get("name"))
                                .and_then(|s| s.as_str())
                        })
                        .map(redact_secrets_and_paths);

                    out.push(IngestDiagnostic {
                        tool: tool_name.clone(),
                        rule_id: rule_id.clone(),
                        severity: severity.clone(),
                        file_path,
                        line,
                        target_qn,
                        message: message.clone(),
                    });
                }
            } else {
                out.push(IngestDiagnostic {
                    tool: tool_name.clone(),
                    rule_id,
                    severity,
                    file_path: String::new(),
                    line: 0,
                    target_qn: None,
                    message,
                });
            }
        }
    }

    Ok(out)
}

pub fn select_ingest_db_path(
    identity: &RepoIdentity,
    paths: &StoragePaths,
    target_db: Option<&str>,
) -> PathBuf {
    match target_db.unwrap_or("auto") {
        "base" => paths.base_db_path.clone(),
        "delta" => paths.delta_db_path.clone(),
        _ => {
            if paths.delta_db_path.is_file() || identity.is_linked_worktree {
                paths.delta_db_path.clone()
            } else {
                paths.base_db_path.clone()
            }
        }
    }
}

fn obs_record_key(obs: &ObservedCallInput) -> String {
    let raw = format!(
        "{}|{}|{}|{}|{}",
        obs.caller_qn, obs.callee_qn, obs.label, obs.hit_count, obs.last_seen
    );
    format!("ingest_obs:{}", sha256_hex(raw.as_bytes()))
}

fn has_store_meta_key(conn: &Connection, key: &str) -> Result<bool, pg_store::StoreError> {
    let count: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM store_meta WHERE k = ?1",
            params![key],
            |r| r.get(0),
        )
        .map_err(pg_store::StoreError::from)?;
    Ok(count > 0)
}

/// Idempotently ingests `observed_calls`, SARIF 2.1.0 / raw diagnostics, and external
/// annotation links into the selected graph SQLite store, sealing cleanly to `DELETE` mode.
pub fn run_ingest(
    identity: &RepoIdentity,
    paths: &StoragePaths,
    args: &Value,
) -> Result<IngestReport, McpError> {
    let jail = WorkspaceJail::new(&identity.worktree_root)?;
    let target_db = args.get("target_db").and_then(|v| v.as_str());
    if target_db == Some("base") && identity.is_linked_worktree {
        return Err(McpError::Core(pg_core::CoreError::PathEscape(
            "linked worktree cannot mutate shared base.db directly".to_string(),
        )));
    }
    let db_path = select_ingest_db_path(identity, paths, target_db);

    let mut obs_inputs: Vec<ObservedCallInput> = Vec::new();
    if let Some(arr) = args.get("observed_calls").and_then(|v| v.as_array()) {
        for item in arr {
            let parsed: IngestObservedCall = serde_json::from_value(item.clone())?;
            obs_inputs.push(ObservedCallInput {
                caller_qn: redact_secrets_and_paths(&parsed.caller_qn),
                callee_qn: redact_secrets_and_paths(&parsed.callee_qn),
                label: redact_secrets_and_paths(&parsed.label),
                hit_count: parsed.hit_count.max(1),
                last_seen: parsed.last_seen,
            });
        }
    }

    let mut diag_inputs: Vec<IngestDiagnostic> = Vec::new();
    if let Some(sarif) = args.get("sarif") {
        diag_inputs.extend(extract_sarif_diagnostics(sarif, &jail)?);
    }
    if let Some(arr) = args.get("diagnostics").and_then(|v| v.as_array()) {
        for item in arr {
            let mut d: IngestDiagnostic = serde_json::from_value(item.clone())?;
            d.file_path = normalize_ingest_rel_path(&d.file_path, &jail)?;
            d.message = redact_secrets_and_paths(&d.message);
            d.target_qn = d.target_qn.map(|s| redact_secrets_and_paths(&s));
            diag_inputs.push(d);
        }
    }

    let mut ann_inputs: Vec<AnnotationInput> = Vec::new();
    for field in ["annotations", "links"] {
        if let Some(arr) = args.get(field).and_then(|v| v.as_array()) {
            for item in arr {
                let parsed: IngestAnnotation = serde_json::from_value(item.clone())?;
                let file_path = normalize_ingest_rel_path(&parsed.file_path, &jail)?;
                ann_inputs.push(AnnotationInput {
                    namespace: redact_secrets_and_paths(&parsed.namespace),
                    key: redact_secrets_and_paths(&parsed.key),
                    file_path,
                    line: parsed.line,
                    target_qn: parsed.target_qn.map(|s| redact_secrets_and_paths(&s)),
                });
            }
        }
    }

    let mut scip_inputs: Vec<ScipEdgeInput> = Vec::new();
    let scip_payload_opt = if let Some(scip_val) = args.get("scip") {
        Some(scip_val)
    } else if args.get("kind").and_then(|v| v.as_str()) == Some("scip") {
        Some(args.get("payload").unwrap_or(args))
    } else {
        None
    };
    if let Some(scip_payload) = scip_payload_opt {
        for edge in parse_scip_overlay_payload(scip_payload, &jail)? {
            scip_inputs.push(ScipEdgeInput {
                source_qn: edge.source_qn,
                target_qn: edge.target_qn,
                edge_type: edge.edge_type,
                local_name: edge.local_name,
                props_json: edge.props_json,
            });
        }
    }

    let batch_digest = match args.get("idempotency_key").and_then(|v| v.as_str()) {
        Some(custom) if !custom.trim().is_empty() => sha256_hex(custom.trim().as_bytes()),
        _ => {
            let canonical = serde_json::to_vec(&serde_json::json!({
                "observed_calls": &obs_inputs.iter().map(|o| (&o.caller_qn, &o.callee_qn, &o.label, o.hit_count, &o.last_seen)).collect::<Vec<_>>(),
                "diagnostics": &diag_inputs,
                "annotations": &ann_inputs.iter().map(|a| (&a.namespace, &a.key, &a.file_path, a.line, &a.target_qn)).collect::<Vec<_>>(),
                "scip_edges": &scip_inputs.iter().map(|e| (&e.source_qn, &e.target_qn, &e.edge_type, &e.local_name, &e.props_json)).collect::<Vec<_>>(),
            }))?;
            sha256_hex(&canonical)
        }
    };
    let batch_meta_key = format!("ingest_batch:{batch_digest}");

    let report = pg_worktree::with_coordinator_lock(
        &paths.cache_root,
        &paths.coordinator_lock_path,
        || {
            let mut writer = GraphWriter::open(&db_path)?;
            if has_store_meta_key(writer.connection_mut(), &batch_meta_key)? {
                writer.seal_to_delete_mode()?;
                return Ok(IngestReport {
                    db_path: db_path.to_string_lossy().replace('\\', "/"),
                    deduplicated: true,
                    observed_calls_upserted: 0,
                    diagnostics_inserted: 0,
                    annotations_upserted: 0,
                    scip_edges_upserted: 0,
                });
            }

            let mut new_obs_inputs: Vec<ObservedCallInput> = Vec::new();
            let mut obs_keys: Vec<String> = Vec::new();
            let mut seen_batch = BTreeSet::new();
            for obs in obs_inputs {
                let key = obs_record_key(&obs);
                if !seen_batch.insert(key.clone()) {
                    continue;
                }
                if !has_store_meta_key(writer.connection_mut(), &key)? {
                    obs_keys.push(key);
                    new_obs_inputs.push(obs);
                }
            }

            let annotations_upserted = ann_inputs.len();
            let observed_calls_upserted = new_obs_inputs.len();
            let mut diagnostics_inserted = 0usize;
            let scip_edges_upserted;

            {
                let tx = writer
                    .connection_mut()
                    .transaction()
                    .map_err(pg_store::StoreError::from)?;
                {
                    if !ann_inputs.is_empty() {
                        let mut ann_stmt = tx
                            .prepare_cached(
                                "INSERT INTO annotations (namespace, key, file_path, line, target_qn)
                                 VALUES (?1, ?2, ?3, ?4, ?5)
                                 ON CONFLICT(namespace, key, file_path, line) DO UPDATE SET
                                   target_qn = COALESCE(excluded.target_qn, annotations.target_qn)",
                            )
                            .map_err(pg_store::StoreError::from)?;
                        for r in &ann_inputs {
                            ann_stmt
                                .execute(params![r.namespace, r.key, r.file_path, r.line, r.target_qn])
                                .map_err(pg_store::StoreError::from)?;
                        }
                    }

                    if !new_obs_inputs.is_empty() {
                        let mut obs_stmt = tx
                            .prepare_cached(
                                "INSERT INTO observed_calls (caller_qn, callee_qn, label, hit_count, last_seen)
                                 VALUES (?1, ?2, ?3, ?4, ?5)
                                 ON CONFLICT(caller_qn, callee_qn, label) DO UPDATE SET
                                   hit_count = observed_calls.hit_count + excluded.hit_count,
                                   last_seen = excluded.last_seen",
                            )
                            .map_err(pg_store::StoreError::from)?;
                        for r in &new_obs_inputs {
                            obs_stmt
                                .execute(params![
                                    r.caller_qn,
                                    r.callee_qn,
                                    r.label,
                                    r.hit_count,
                                    r.last_seen,
                                ])
                                .map_err(pg_store::StoreError::from)?;
                        }
                    }

                    if !diag_inputs.is_empty() {
                        let mut exists_stmt = tx
                            .prepare_cached(
                                "SELECT COUNT(*) FROM diagnostics
                                 WHERE tool = ?1 AND rule_id = ?2 AND severity = ?3
                                   AND file_path = ?4 AND line = ?5 AND message = ?6",
                            )
                            .map_err(pg_store::StoreError::from)?;
                        let mut ins_stmt = tx
                            .prepare_cached(
                                "INSERT INTO diagnostics (tool, rule_id, severity, file_path, line, target_qn, message)
                                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                            )
                            .map_err(pg_store::StoreError::from)?;
                        for d in &diag_inputs {
                            let count: i64 = exists_stmt
                                .query_row(
                                    params![d.tool, d.rule_id, d.severity, d.file_path, d.line, d.message],
                                    |r| r.get(0),
                                )
                                .map_err(pg_store::StoreError::from)?;
                            if count == 0 {
                                ins_stmt
                                    .execute(params![
                                        d.tool,
                                        d.rule_id,
                                        d.severity,
                                        d.file_path,
                                        d.line,
                                        d.target_qn,
                                        d.message
                                    ])
                                    .map_err(pg_store::StoreError::from)?;
                                diagnostics_inserted += 1;
                            }
                        }
                    }

                    let (scip_changed, scip_skipped) =
                        GraphWriter::upsert_scip_edges_in_tx(&tx, &scip_inputs)?;
                    let mut meta_stmt = tx
                        .prepare_cached(
                            "INSERT OR IGNORE INTO store_meta (k, v) VALUES (?1, '1')",
                        )
                        .map_err(pg_store::StoreError::from)?;
                    // Only seal the batch idempotency key when no SCIP edges were skipped for
                    // missing endpoints, so retrying after indexing newly added files succeeds.
                    if scip_skipped == 0 {
                        meta_stmt
                            .execute(params![batch_meta_key])
                            .map_err(pg_store::StoreError::from)?;
                    }
                    let mut recorded_ns = BTreeSet::new();
                    for ann in &ann_inputs {
                        if recorded_ns.insert(ann.namespace.as_str()) {
                            meta_stmt
                                .execute(params![format!("ingest_ns:{}", ann.namespace)])
                                .map_err(pg_store::StoreError::from)?;
                        }
                    }
                    for key in &obs_keys {
                        meta_stmt
                            .execute(params![key])
                            .map_err(pg_store::StoreError::from)?;
                    }
                    GraphWriter::bump_mutation_gen(&tx)?;
                    scip_edges_upserted = scip_changed;
                }
                tx.commit().map_err(pg_store::StoreError::from)?;
            }
            writer.seal_to_delete_mode()?;
            let deduplicated = observed_calls_upserted == 0
                && diagnostics_inserted == 0
                && annotations_upserted == 0
                && scip_edges_upserted == 0;

            Ok(IngestReport {
                db_path: db_path.to_string_lossy().replace('\\', "/"),
                deduplicated,
                observed_calls_upserted,
                diagnostics_inserted,
                annotations_upserted,
                scip_edges_upserted,
            })
        },
    )
    .map_err(|e| match e {
        pg_worktree::WorktreeError::Store(se) => McpError::Store(se),
        pg_worktree::WorktreeError::Core(ce) => McpError::Core(ce),
        pg_worktree::WorktreeError::Io(ie) => McpError::Io(ie),
        other => McpError::Io(std::io::Error::other(other.to_string())),
    })?;

    Ok(report)
}
