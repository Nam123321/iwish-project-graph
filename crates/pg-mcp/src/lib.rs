//! Headless 2026 STDIO MCP JSON-RPC 2.0 Server with 11 Intent-Aggregated Tools,
//! `--read-only` PEP (`-32003`), adaptive source budgets, and parent-exit watchdog.

pub mod catalog;
pub mod ingest;
pub mod instructions;
pub mod protocol;
pub mod safety;
pub mod scip_ingest;
pub mod tools;
pub mod watchdog;

use catalog::{catalog_sha256, full_tool_catalog, is_mutating_tool, tools_for_session};
use pg_core::redact_secrets_and_paths;
use protocol::{
    jsonrpc_error, jsonrpc_ok, negotiate_protocol_version, read_frame, write_frame,
    ERR_INVALID_PARAMS, ERR_INVALID_REQUEST, ERR_METHOD_NOT_FOUND, ERR_PARSE,
    ERR_READ_ONLY_SESSION_FORBIDDEN,
};
use safety::{sanitize_and_cap_json, MAX_MCP_PAYLOAD_CHARS};
use serde_json::{json, Value};
use std::io::{BufRead, Write};
use std::path::PathBuf;
use watchdog::WatchdogGuard;

/// Configuration for the headless STDIO MCP server.
#[derive(Debug, Clone)]
pub struct McpServerConfig {
    pub project_root: PathBuf,
    pub read_only: bool,
    pub watchdog_interval_ms: u64,
}

impl McpServerConfig {
    pub fn new(project_root: PathBuf, read_only: bool) -> Self {
        let env_ro = std::env::var("PG_READ_ONLY")
            .ok()
            .is_some_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "1" | "true" | "yes"));
        Self {
            project_root,
            read_only: read_only || env_ro,
            watchdog_interval_ms: 500,
        }
    }
}

/// Canonical error type for `pg-mcp`.
#[derive(Debug, thiserror::Error)]
pub enum McpError {
    #[error("core error: {0}")]
    Core(#[from] pg_core::CoreError),

    #[error("store error: {0}")]
    Store(#[from] pg_store::StoreError),

    #[error("extract error: {0}")]
    Extract(#[from] pg_extract::ExtractError),

    #[error("worktree error: {0}")]
    Worktree(#[from] pg_worktree::WorktreeError),

    #[error("vault error: {0}")]
    Vault(#[from] pg_vault::VaultError),

    #[error("io error: {0}")]
    Io(#[from] std::io::Error),

    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),
}

/// Stateful JSON-RPC 2.0 MCP server handler (usable both over STDIO and in-memory tests).
pub struct McpServer {
    config: McpServerConfig,
}

impl McpServer {
    pub fn new(config: McpServerConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> &McpServerConfig {
        &self.config
    }

    pub fn serve_streams<R: BufRead, W: Write>(
        &mut self,
        mut reader: R,
        mut writer: W,
    ) -> Result<(), McpError> {
        while let Some((mode, raw_body)) = read_frame(&mut reader)? {
            let parsed: Value = match serde_json::from_str(&raw_body) {
                Ok(v) => v,
                Err(err) => {
                    let resp = jsonrpc_error(
                        Value::Null,
                        ERR_PARSE,
                        format!("parse error: {err}"),
                        None,
                    );
                    write_frame(&mut writer, mode, &resp)?;
                    continue;
                }
            };

            if let Some(resp) = self.handle_message(&parsed)? {
                write_frame(&mut writer, mode, &resp)?;
            }
        }
        Ok(())
    }

    fn handle_message(&self, msg: &Value) -> Result<Option<Value>, McpError> {
        let Some(obj) = msg.as_object() else {
            return Ok(Some(jsonrpc_error(
                Value::Null,
                ERR_INVALID_REQUEST,
                "JSON-RPC request must be an object",
                None,
            )));
        };

        let id_opt = obj.get("id").cloned();
        let is_notification = id_opt.is_none();

        if obj.get("jsonrpc").and_then(|v| v.as_str()) != Some("2.0") {
            return Ok(id_opt.map(|id| {
                jsonrpc_error(id, ERR_INVALID_REQUEST, "expected jsonrpc '2.0'", None)
            }));
        }

        let Some(method) = obj.get("method").and_then(|v| v.as_str()) else {
            return Ok(id_opt.map(|id| {
                jsonrpc_error(id, ERR_INVALID_REQUEST, "missing string 'method'", None)
            }));
        };

        let params = obj.get("params");

        if is_notification {
            // Handle notifications (`notifications/initialized`, `notifications/cancelled`, etc.) silently.
            return Ok(None);
        }

        let id = id_opt.unwrap_or(Value::Null);
        let response = match method {
            "initialize" => {
                let proto = negotiate_protocol_version(params);
                let indexed = pg_core::resolve_repo_identity(&self.config.project_root)
                    .ok()
                    .is_some_and(|identity| {
                        let sha_key: String = identity.head_sha.chars().take(12).collect();
                        let paths =
                            pg_core::resolve_storage_paths(&identity, &sha_key, None, None);
                        paths.base_db_path.is_file()
                            || pg_worktree::read_manifest(&paths.cache_root)
                                .ok()
                                .flatten()
                                .is_some_and(|m| {
                                    let m_key: String = m.base_sha.chars().take(12).collect();
                                    pg_core::resolve_storage_paths(&identity, &m_key, None, None)
                                        .base_db_path
                                        .is_file()
                                })
                    });
                jsonrpc_ok(
                    id,
                    json!({
                        "protocolVersion": proto,
                        "capabilities": {
                            "tools": {
                                "listChanged": false
                            }
                        },
                        "serverInfo": {
                            "name": "iwish-project-graph",
                            "version": env!("CARGO_PKG_VERSION"),
                            "toolCatalogSha256": catalog_sha256()
                        },
                        "instructions": instructions::build_server_instructions(indexed)
                    }),
                )
            }
            "ping" => jsonrpc_ok(id, json!({})),
            "tools/list" => {
                let tools = tools_for_session(self.config.read_only);
                jsonrpc_ok(id, json!({ "tools": tools }))
            }
            "tools/call" => self.handle_tools_call(id, params)?,
            other => jsonrpc_error(
                id,
                ERR_METHOD_NOT_FOUND,
                format!("method not found: {other}"),
                None,
            ),
        };

        Ok(Some(response))
    }

    fn handle_tools_call(&self, id: Value, params: Option<&Value>) -> Result<Value, McpError> {
        let Some(p) = params.and_then(|v| v.as_object()) else {
            return Ok(jsonrpc_error(
                id,
                ERR_INVALID_PARAMS,
                "tools/call requires an object 'params'",
                None,
            ));
        };

        let Some(tool_name) = p.get("name").and_then(|v| v.as_str()) else {
            return Ok(jsonrpc_error(
                id,
                ERR_INVALID_PARAMS,
                "tools/call requires string 'params.name'",
                None,
            ));
        };

        if self.config.read_only && is_mutating_tool(tool_name) {
            return Ok(jsonrpc_error(
                id,
                ERR_READ_ONLY_SESSION_FORBIDDEN,
                format!(
                    "READ_ONLY_SESSION_FORBIDDEN: mutating tool '{tool_name}' is blocked under --read-only"
                ),
                Some(json!({ "tool": tool_name, "read_only": true })),
            ));
        }

        let known = full_tool_catalog().iter().any(|t| t.name == tool_name);
        if !known {
            return Ok(jsonrpc_error(
                id,
                ERR_INVALID_PARAMS,
                format!("unknown tool: {tool_name}"),
                None,
            ));
        }

        let arguments = p
            .get("arguments")
            .cloned()
            .unwrap_or_else(|| json!({}));
        if !arguments.is_object() {
            return Ok(jsonrpc_error(
                id,
                ERR_INVALID_PARAMS,
                "tools/call 'params.arguments' must be an object",
                None,
            ));
        }

        match tools::execute_tool(&self.config.project_root, tool_name, &arguments) {
            Ok(outcome) => {
                let capped_text =
                    sanitize_and_cap_json(outcome.payload, outcome.max_payload_chars)?;
                Ok(jsonrpc_ok(
                    id,
                    json!({
                        "content": [{
                            "type": "text",
                            "text": capped_text,
                        }],
                        "isError": outcome.is_error,
                    }),
                ))
            }
            Err(err) => {
                let safe_msg = redact_secrets_and_paths(&err.to_string());
                let err_payload = json!({ "error": safe_msg });
                let capped_text = sanitize_and_cap_json(err_payload, MAX_MCP_PAYLOAD_CHARS)?;
                Ok(jsonrpc_ok(
                    id,
                    json!({
                        "content": [{
                            "type": "text",
                            "text": capped_text,
                        }],
                        "isError": true,
                    }),
                ))
            }
        }
    }
}

/// Starts the STDIO MCP server loop with PEP filtering and parent-exit watchdog.
pub fn run_stdio_server(config: McpServerConfig) -> Result<(), McpError> {
    let mut _watchdog = WatchdogGuard::spawn(config.watchdog_interval_ms, || {
        std::process::exit(0);
    });
    let stdin = std::io::stdin();
    let stdout = std::io::stdout();
    let mut server = McpServer::new(config);
    let res = server.serve_streams(stdin.lock(), stdout.lock());
    if let Some(ref mut w) = _watchdog {
        w.stop();
    }
    res
}
