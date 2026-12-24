use serde::Serialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::fmt::Write as _;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolAnnotations {
    pub read_only_hint: bool,
    pub destructive_hint: bool,
    pub idempotent_hint: bool,
    pub open_world_hint: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolDefinition {
    pub name: &'static str,
    pub description: &'static str,
    pub input_schema: Value,
    pub annotations: ToolAnnotations,
}

pub fn is_mutating_tool(name: &str) -> bool {
    matches!(name, "pg_checkpoint" | "pg_index" | "pg_ingest")
}

/// Clean 11-tool MCP catalog (8 read-only + 3 mutating; zero legacy aliases).
pub fn full_tool_catalog() -> Vec<ToolDefinition> {
    vec![
        ToolDefinition {
            name: "pg_context",
            description: "Primary read entry door: unified 4-layer context (Code Graph + Cross-App Native Artifacts & STALE_BY_CODE_CHANGE + Bi-Temporal Sessions/Decisions + Profile & Living Implicit Spec). Set include_source=true to attach verified, redacted line-numbered source slices.",
            input_schema: json!({
                "type": "object",
                "properties": {
                    "task": { "type": "string", "description": "Task description, symbol, or topic query." },
                    "mode": { "type": "string", "enum": ["full", "vault", "bridge"], "default": "full" },
                    "files": { "type": "array", "items": { "type": "string" } },
                    "harness_id": { "type": "string" },
                    "kind": {
                        "type": "string",
                        "enum": [
                            "decision",
                            "lesson",
                            "runbook",
                            "checkpoint",
                            "profile",
                            "garden",
                            "session_capsule",
                            "handoff",
                            "native_artifact"
                        ]
                    },
                    "branch": { "type": "string" },
                    "worktree_id": { "type": "string" },
                    "session_id": { "type": "string", "description": "Optional session_id filter for vault hits." },
                    "tags": { "type": "array", "items": { "type": "string" }, "description": "Optional tags filter (all requested tags must match)." },
                    "since_seq": { "type": "integer", "minimum": 0, "description": "Optional monotonic event sequence cursor; returns unseen graph coordination events with seq > since_seq." },
                    "include_coordination": { "type": "boolean", "default": false, "description": "Include pruned active symbol/path leases, rich open handoffs, and recent graph coordination events (all untrusted_data: true)." },
                    "limit": { "type": "integer", "minimum": 1, "maximum": 20, "default": 6 },
                    "include_source": { "type": "boolean", "default": false, "description": "Attach SHA-256 verified, redacted, verbatim line-numbered source_slices." },
                    "max_files": { "type": "integer", "minimum": 1, "maximum": 12, "description": "Optional cap on files included in source_slices when include_source=true." },
                    "max_chars": { "type": "integer", "minimum": 500, "maximum": 24000, "default": 4000, "description": "Output char budget (500..=5000 when include_source=false; adaptive up to 13000/18000/24000 when include_source=true)." }
                },
                "required": ["task"],
                "additionalProperties": false
            }),
            annotations: ToolAnnotations {
                read_only_hint: true,
                destructive_hint: false,
                idempotent_hint: true,
                open_world_hint: false,
            },
        },
        ToolDefinition {
            name: "pg_locate",
            description: "Sub-5ms reverse file:line lookup resolving targets to their innermost enclosing symbol, bounds, compact ref, and disk-freshness trustworthiness.",
            input_schema: json!({
                "type": "object",
                "properties": {
                    "targets": {
                        "type": "array",
                        "items": { "type": "string" },
                        "minItems": 1,
                        "maxItems": 50,
                        "description": "List of <repo_rel_path>:<line> or <repo_rel_path>:<line1>,<line2> targets."
                    },
                    "include_neighbors": { "type": "boolean", "default": false },
                    "compact": { "type": "boolean", "default": false }
                },
                "required": ["targets"],
                "additionalProperties": false
            }),
            annotations: ToolAnnotations {
                read_only_hint: true,
                destructive_hint: false,
                idempotent_hint: true,
                open_world_hint: false,
            },
        },
        ToolDefinition {
            name: "pg_search",
            description: "FTS5 + label + file-glob search across merged Base+Delta graph nodes with staleness flags.",
            input_schema: json!({
                "type": "object",
                "properties": {
                    "query": { "type": "string", "description": "Search query across node names, qualified names, paths, or docs." },
                    "limit": { "type": "integer", "minimum": 1, "maximum": 50, "default": 20 },
                    "label": { "type": "string", "description": "Optional node label filter (e.g., Function, Class, Route, Table)." },
                    "file_glob": { "type": "string", "description": "Optional repo-relative glob filter (e.g., src/*.rs)." }
                },
                "required": ["query"],
                "additionalProperties": false
            }),
            annotations: ToolAnnotations {
                read_only_hint: true,
                destructive_hint: false,
                idempotent_hint: true,
                open_world_hint: false,
            },
        },
        ToolDefinition {
            name: "pg_callers",
            description: "1-hop inbound and outbound neighbors (CALLS, HTTP_CALLS, READS_TABLE, IMPORTS, TESTS) with provenance and EXTRACTED|INFERRED confidence.",
            input_schema: json!({
                "type": "object",
                "properties": {
                    "qualified_name": { "type": "string", "description": "Canonical repo-relative symbol qualified_name." },
                    "direction": { "type": "string", "enum": ["inbound", "outbound", "both"], "default": "both" },
                    "edge_type": { "type": "string", "description": "Optional edge type filter." },
                    "limit": { "type": "integer", "minimum": 1, "maximum": 100, "default": 50 }
                },
                "required": ["qualified_name"],
                "additionalProperties": false
            }),
            annotations: ToolAnnotations {
                read_only_hint: true,
                destructive_hint: false,
                idempotent_hint: true,
                open_world_hint: false,
            },
        },
        ToolDefinition {
            name: "pg_trace",
            description: "Bounded BFS call/data path (max_depth <= 6) from source symbol to optional target sink, overlaying observed_calls hit counts and confidence.",
            input_schema: json!({
                "type": "object",
                "properties": {
                    "from": { "type": "string", "description": "Starting symbol qualified_name." },
                    "to": { "type": "string", "description": "Optional target sink qualified_name." },
                    "max_depth": { "type": "integer", "minimum": 1, "maximum": 6, "default": 4 },
                    "edge_types": { "type": "array", "items": { "type": "string" } }
                },
                "required": ["from"],
                "additionalProperties": false
            }),
            annotations: ToolAnnotations {
                read_only_hint: true,
                destructive_hint: false,
                idempotent_hint: true,
                open_world_hint: false,
            },
        },
        ToolDefinition {
            name: "pg_impact",
            description: "Transitive blast radius for modified symbols or files returning impacted symbols, tests, routes, and annotations.",
            input_schema: json!({
                "type": "object",
                "properties": {
                    "symbols": { "type": "array", "items": { "type": "string" } },
                    "files": { "type": "array", "items": { "type": "string" } },
                    "max_depth": { "type": "integer", "minimum": 1, "maximum": 6, "default": 4 }
                },
                "additionalProperties": false,
                "anyOf": [
                    { "required": ["symbols"] },
                    { "required": ["files"] }
                ]
            }),
            annotations: ToolAnnotations {
                read_only_hint: true,
                destructive_hint: false,
                idempotent_hint: true,
                open_world_hint: false,
            },
        },
        ToolDefinition {
            name: "pg_analyze",
            description: "Graph intelligence: deterministic Leiden communities, LOC*(degree+churn) God Nodes, EXTRACTED|INFERRED confidence counts, and Base+Delta/worktree semantic compare.",
            input_schema: json!({
                "type": "object",
                "properties": {
                    "mode": { "type": "string", "enum": ["communities", "god_nodes", "compare", "full"], "default": "full" },
                    "resolution": { "type": "number", "minimum": 0.1, "maximum": 5.0, "default": 1.0 },
                    "top": { "type": "integer", "minimum": 1, "maximum": 50, "default": 15 },
                    "min_degree": { "type": "integer", "minimum": 1 },
                    "other_worktree_root": { "type": "string", "description": "Optional secondary worktree root path for mode=compare." }
                },
                "additionalProperties": false
            }),
            annotations: ToolAnnotations {
                read_only_hint: true,
                destructive_hint: false,
                idempotent_hint: true,
                open_world_hint: false,
            },
        },
        ToolDefinition {
            name: "pg_export",
            description: "Deterministic scoped subgraph export in Canonical Graph JSON IR v1, lightweight KPI summary (--summary), Mermaid, or Graphviz DOT (<= 150 nodes).",
            input_schema: json!({
                "type": "object",
                "properties": {
                    "format": { "type": "string", "enum": ["json", "mermaid", "dot"], "default": "json" },
                    "summary": { "type": "boolean", "default": false, "description": "When true with format=json, emit compact KPI counts (< 30ms)." },
                    "root_qn": { "type": "string", "description": "Optional root symbol qualified_name for BFS slice." },
                    "file_prefix": { "type": "string", "description": "Optional repo-relative file prefix filter." },
                    "max_nodes": { "type": "integer", "minimum": 1, "maximum": 150, "default": 25 }
                },
                "additionalProperties": false
            }),
            annotations: ToolAnnotations {
                read_only_hint: true,
                destructive_hint: false,
                idempotent_hint: true,
                open_world_hint: false,
            },
        },
        ToolDefinition {
            name: "pg_checkpoint",
            description: "Primary write exit door: save checkpoint, session capsule, any of the 6 Vault Patterns (decision|lesson|runbook|checkpoint|profile|garden), or coordination actions (handoff|lease) with SHA-256 code_refs, TTL leases, 1-hop blast-radius overlap warnings, and loop-breaker (hop_count <= 2). Rejected under --read-only.",
            input_schema: json!({
                "type": "object",
                "properties": {
                    "pattern": { "type": "string", "enum": ["checkpoint", "session", "decision", "lesson", "runbook", "profile", "garden", "handoff", "lease"], "default": "checkpoint" },
                    "handoff_action": { "type": "string", "enum": ["enqueue", "accept", "complete", "archive"], "default": "enqueue" },
                    "handoff_id": { "type": "string" },
                    "to_harness": { "type": "string" },
                    "to_session": { "type": "string" },
                    "lease_action": { "type": "string", "enum": ["claim", "release"], "default": "claim" },
                    "ttl_secs": { "type": "integer", "minimum": 60, "maximum": 86400, "default": 1800 },
                    "correlation_id": { "type": "string" },
                    "hop_count": { "type": "integer", "minimum": 0, "maximum": 2, "default": 0 },
                    "idempotency_key": { "type": "string" },
                    "result_capsule_id": { "type": "string" },
                    "harness_id": { "type": "string" },
                    "session_id": { "type": "string" },
                    "goal": { "type": "string" },
                    "summary": { "type": "string" },
                    "checkpoint_id": { "type": "string" },
                    "id": { "type": "string" },
                    "title": { "type": "string" },
                    "body": { "type": "string" },
                    "status": { "type": "string" },
                    "supersedes": { "type": "string", "description": "Optional prior Decision or Checkpoint ID marked superseded with valid_to_sha." },
                    "story_id": { "type": "string" },
                    "completed_steps": { "type": "array", "items": { "type": "string" } },
                    "next_steps": { "type": "array", "items": { "type": "string" } },
                    "blockers": { "type": "array", "items": { "type": "string" } },
                    "touched_files": { "type": "array", "items": { "type": "string" } },
                    "touched_symbols": { "type": "array", "items": { "type": "string" } },
                    "annotations": { "type": "array", "items": { "type": "string" } },
                    "tags": { "type": "array", "items": { "type": "string" } },
                    "native_artifact_path": { "type": "string" },
                    "branch": { "type": "string" },
                    "worktree_id": { "type": "string" },
                    "updated_at": { "type": "string" },
                    "sync_index": { "type": "boolean", "default": true }
                },
                "required": ["harness_id", "session_id"],
                "additionalProperties": false
            }),
            annotations: ToolAnnotations {
                read_only_hint: false,
                destructive_hint: false,
                idempotent_hint: false,
                open_world_hint: false,
            },
        },
        ToolDefinition {
            name: "pg_index",
            description: "Build sealed base.db or incremental worktree delta overlay (wt-<id>.delta.db). Rejected under --read-only.",
            input_schema: json!({
                "type": "object",
                "properties": {
                    "only_delta": { "type": "boolean", "description": "When true, index into worktree delta.db without overwriting base.db." },
                    "files": { "type": "array", "items": { "type": "string" }, "description": "Explicit repo-relative files to index into delta.db." }
                },
                "additionalProperties": false
            }),
            annotations: ToolAnnotations {
                read_only_hint: false,
                destructive_hint: false,
                idempotent_hint: true,
                open_world_hint: false,
            },
        },
        ToolDefinition {
            name: "pg_ingest",
            description: "Idempotently ingest observed_calls, SARIF 2.1.0 diagnostics, external annotations/links, and optional SCIP edge overlays. Rejected under --read-only.",
            input_schema: json!({
                "type": "object",
                "properties": {
                    "kind": { "type": "string", "enum": ["observed_calls", "diagnostics", "sarif", "annotations", "scip"] },
                    "payload": { "type": "object" },
                    "scip": { "type": "object" },
                    "observed_calls": { "type": "array", "items": { "type": "object" } },
                    "sarif": { "type": "object" },
                    "diagnostics": { "type": "array", "items": { "type": "object" } },
                    "annotations": { "type": "array", "items": { "type": "object" } },
                    "links": { "type": "array", "items": { "type": "object" } },
                    "idempotency_key": { "type": "string" },
                    "target_db": { "type": "string", "enum": ["auto", "base", "delta"], "default": "auto" }
                },
                "additionalProperties": false
            }),
            annotations: ToolAnnotations {
                read_only_hint: false,
                destructive_hint: false,
                idempotent_hint: true,
                open_world_hint: false,
            },
        },
    ]
}

pub fn tools_for_session(read_only: bool) -> Vec<ToolDefinition> {
    full_tool_catalog()
        .into_iter()
        .filter(|t| !read_only || !is_mutating_tool(t.name))
        .collect()
}

pub fn catalog_sha256() -> String {
    let bytes = serde_json::to_vec(&full_tool_catalog()).unwrap_or_default();
    let digest = Sha256::digest(&bytes);
    let mut out = String::with_capacity(digest.len() * 2);
    for b in digest {
        let _ = write!(&mut out, "{b:02x}");
    }
    out
}
