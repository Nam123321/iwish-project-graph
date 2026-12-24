//! Local loopback HTTP/1.1 workbench server (`project-graph ui`).
//!
//! Security & Isolation invariants:
//! - Binds strictly to `127.0.0.1:<port>` (default port `0` picks an OS-assigned free port).
//! - Rejects any `PROHIBITED_PORTS` binding upfront (`CliError::InvalidArgs`, exit code 2).
//! - Protects every mutating `POST /api/...` route with per-session CSRF token (`X-PG-Token`),
//!   a 64 KiB body cap, and `--read-only` PEP (`403 Forbidden`).
//! - Zero external crate dependencies: implemented over `std::net::TcpListener`.

use crate::html_export::{build_html_bundle, render_live_html};
use crate::router::resolve_context;
use crate::CliError;
use pg_core::{redact_secrets_and_paths, utc_now_rfc3339};
use pg_store::GraphReader;
use pg_vault::{
    bridge_native_artifacts_with_axis, create_checkpoint_with_options, link_vault_to_graph,
    pack_portable_capsules, publish_pattern_entry, rebuild_vault_routing_index,
    refresh_bridge_pointer, snapshot_code_refs, supersede_pattern_entry, validate_safe_id,
    BridgeRefreshInput, CheckpointInput, VaultError, VaultPatternEntry, VaultPatternKind,
    DEFAULT_ROUTING_INDEX_MAX_BYTES,
};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::io::{BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Ports strictly forbidden to bind per workspace infrastructure isolation policy.
pub const PROHIBITED_PORTS: &[u16] = &[
    3689, 4195, 4196, 4245, 4250, 5000, 6333, 6334, 6379, 6380, 6381, 6382, 6383, 7000, 8080,
    8765, 8788, 11434, 15510, 39813, 54321, 54322, 54323, 54324,
];

const MAX_HEADER_BYTES: usize = 16 * 1024;
const MAX_BODY_BYTES: usize = 64 * 1024;
const MAX_CONCURRENT_CONNECTIONS: usize = 16;

/// Checks whether a port number is on the prohibited host port deny-list.
pub fn is_prohibited_port(port: u16) -> bool {
    PROHIBITED_PORTS.contains(&port)
}

/// Configuration for starting the loopback workbench HTTP server.
#[derive(Debug, Clone)]
pub struct UiServerConfig {
    pub root: PathBuf,
    pub port: u16,
    pub read_only: bool,
    pub open_browser: bool,
}

/// Handle to a running background `project-graph ui` HTTP server (used by tests and callers).
pub struct UiServerHandle {
    pub port: u16,
    pub url: String,
    pub csrf_token: String,
    shutdown: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl UiServerHandle {
    /// Signals the background listener to stop cleanly and wakes `accept()`.
    pub fn stop(&mut self) {
        self.shutdown.store(true, Ordering::SeqCst);
        let _ = TcpStream::connect(("127.0.0.1", self.port));
        if let Some(handle) = self.thread.take() {
            let _ = handle.join();
        }
    }
}

impl Drop for UiServerHandle {
    fn drop(&mut self) {
        self.stop();
    }
}

fn generate_csrf_token(root: &Path) -> String {
    #[cfg(unix)]
    if let Ok(mut f) = std::fs::File::open("/dev/urandom") {
        let mut buf = [0u8; 24];
        if f.read_exact(&mut buf).is_ok() {
            let mut hex = String::with_capacity(48);
            for b in buf {
                let _ = std::fmt::Write::write_fmt(&mut hex, format_args!("{b:02x}"));
            }
            return hex;
        }
    }
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let mut hasher = Sha256::new();
    hasher.update(nanos.to_le_bytes());
    hasher.update(std::process::id().to_le_bytes());
    hasher.update(root.to_string_lossy().as_bytes());
    let digest = hasher.finalize();
    let mut hex = String::with_capacity(48);
    for b in digest.iter().take(24) {
        let _ = std::fmt::Write::write_fmt(&mut hex, format_args!("{b:02x}"));
    }
    hex
}

fn constant_time_eq(a: &str, b: &str) -> bool {
    let ab = a.as_bytes();
    let bb = b.as_bytes();
    if ab.len() != bb.len() {
        return false;
    }
    let mut diff = 0u8;
    for (&x, &y) in ab.iter().zip(bb.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

#[derive(Debug, Deserialize)]
struct PublishRequest {
    kind: String,
    #[serde(default)]
    id: Option<String>,
    #[serde(default)]
    harness: Option<String>,
    title: String,
    #[serde(default)]
    summary: String,
    #[serde(default)]
    body: String,
    #[serde(default)]
    tags: Vec<String>,
    #[serde(default)]
    files: Vec<String>,
    #[serde(default)]
    symbols: Vec<String>,
    #[serde(default)]
    supersedes: Option<String>,
    #[serde(default)]
    supersedes_harness: Option<String>,
}

#[derive(Debug, Deserialize)]
struct CheckpointRequest {
    #[serde(default)]
    harness: Option<String>,
    #[serde(default)]
    session: Option<String>,
    #[serde(default)]
    pattern: Option<String>,
    #[serde(default)]
    bridge_pointer_id: Option<String>,
    goal: String,
    #[serde(default)]
    files: Vec<String>,
    #[serde(default)]
    symbols: Vec<String>,
    #[serde(default)]
    summary: String,
    #[serde(default)]
    supersedes: Option<String>,
    #[serde(default)]
    supersedes_harness: Option<String>,
}

#[derive(Debug, Deserialize)]
struct PackRequest {
    #[serde(default)]
    ids: Vec<String>,
    #[serde(default)]
    output_dir: Option<String>,
}

struct HttpRequest {
    method: String,
    path: String,
    headers: BTreeMap<String, String>,
    body: Vec<u8>,
}

enum ParseError {
    BadRequest(&'static str),
    PayloadTooLarge,
    NotImplemented(&'static str),
}

fn read_bounded_line(
    reader: &mut BufReader<&mut TcpStream>,
    max_bytes: usize,
) -> Result<Option<Vec<u8>>, ParseError> {
    let mut line = Vec::with_capacity(128);
    let mut byte = [0u8; 1];
    loop {
        match reader.read(&mut byte) {
            Ok(0) => {
                return if line.is_empty() {
                    Ok(None)
                } else {
                    Ok(Some(line))
                };
            }
            Ok(_) => {
                if line.len() >= max_bytes {
                    return Err(ParseError::PayloadTooLarge);
                }
                line.push(byte[0]);
                if byte[0] == b'\n' {
                    return Ok(Some(line));
                }
            }
            Err(_) => {
                return if line.is_empty() {
                    Ok(None)
                } else {
                    Err(ParseError::BadRequest("header read failure"))
                };
            }
        }
    }
}

fn read_http_request(stream: &mut TcpStream) -> Result<Option<HttpRequest>, ParseError> {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(5)));
    let mut reader = BufReader::new(stream);
    let Some(req_bytes) = read_bounded_line(&mut reader, MAX_HEADER_BYTES)? else {
        return Ok(None);
    };
    let req_line =
        std::str::from_utf8(&req_bytes).map_err(|_| ParseError::BadRequest("invalid UTF-8 request line"))?;
    let trimmed_req = req_line.trim_end_matches(['\r', '\n']);
    let parts: Vec<&str> = trimmed_req.split_whitespace().collect();
    if parts.len() != 3 || !parts[2].starts_with("HTTP/1.") {
        return Err(ParseError::BadRequest("malformed HTTP/1.x request line"));
    }
    let method = parts[0].to_ascii_uppercase();
    let raw_target = parts[1];
    let path = raw_target.split('?').next().unwrap_or(raw_target).to_string();

    let mut headers = BTreeMap::new();
    let mut header_bytes = req_bytes.len();
    let mut content_len_seen: Option<usize> = None;
    loop {
        let remaining = MAX_HEADER_BYTES.saturating_sub(header_bytes);
        if remaining == 0 {
            return Err(ParseError::PayloadTooLarge);
        }
        let Some(line_bytes) = read_bounded_line(&mut reader, remaining)? else {
            break;
        };
        header_bytes += line_bytes.len();
        let line = std::str::from_utf8(&line_bytes)
            .map_err(|_| ParseError::BadRequest("invalid UTF-8 header"))?;
        if line == "\r\n" || line == "\n" {
            break;
        }
        let line_no_eol = line.trim_end_matches(['\r', '\n']);
        let Some((raw_k, raw_v)) = line_no_eol.split_once(':') else {
            return Err(ParseError::BadRequest("malformed header missing colon"));
        };
        if raw_k.is_empty() || raw_k.bytes().any(|b| b.is_ascii_whitespace()) {
            return Err(ParseError::BadRequest("invalid header name"));
        }
        let key = raw_k.to_ascii_lowercase();
        let val = raw_v.trim().to_string();
        if key == "transfer-encoding" {
            return Err(ParseError::NotImplemented("Transfer-Encoding is not supported"));
        }
        if key == "content-length" {
            if val.is_empty() || !val.bytes().all(|b| b.is_ascii_digit()) {
                return Err(ParseError::BadRequest("invalid Content-Length"));
            }
            let parsed_len = val
                .parse::<usize>()
                .map_err(|_| ParseError::PayloadTooLarge)?;
            if parsed_len > MAX_BODY_BYTES {
                return Err(ParseError::PayloadTooLarge);
            }
            if content_len_seen.is_some() {
                return Err(ParseError::BadRequest("duplicate Content-Length header"));
            }
            content_len_seen = Some(parsed_len);
        }
        if matches!(
            key.as_str(),
            "host" | "origin" | "sec-fetch-site" | "x-pg-token"
        ) && headers.contains_key(&key)
        {
            return Err(ParseError::BadRequest("duplicate security header"));
        }
        headers.insert(key, val);
    }

    let content_len = content_len_seen.unwrap_or(0);
    let mut body = vec![0u8; content_len];
    if content_len > 0 {
        reader
            .read_exact(&mut body)
            .map_err(|_| ParseError::BadRequest("incomplete request body"))?;
    }

    Ok(Some(HttpRequest {
        method,
        path,
        headers,
        body,
    }))
}

fn is_allowed_loopback_authority(raw: &str, bound_port: u16) -> bool {
    let lower = raw.trim().to_ascii_lowercase();
    lower == format!("127.0.0.1:{bound_port}")
        || lower == format!("localhost:{bound_port}")
        || lower == format!("[::1]:{bound_port}")
}

fn validate_loopback_origin(req: &HttpRequest, bound_port: u16) -> Result<(), &'static str> {
    let host = req.headers.get("host").map(String::as_str).unwrap_or("");
    if !is_allowed_loopback_authority(host, bound_port) {
        return Err("invalid or missing loopback Host header");
    }
    if req.path.starts_with("/api/") {
        if let Some(origin) = req.headers.get("origin") {
            let trimmed = origin.trim_end_matches('/');
            let expected_1 = format!("http://127.0.0.1:{bound_port}");
            let expected_2 = format!("http://localhost:{bound_port}");
            let expected_3 = format!("http://[::1]:{bound_port}");
            if !trimmed.eq_ignore_ascii_case(&expected_1)
                && !trimmed.eq_ignore_ascii_case(&expected_2)
                && !trimmed.eq_ignore_ascii_case(&expected_3)
            {
                return Err("cross-origin /api request blocked");
            }
        }
        if let Some(sfs) = req.headers.get("sec-fetch-site") {
            let lower = sfs.trim().to_ascii_lowercase();
            if lower != "same-origin" && lower != "none" {
                return Err("cross-site /api request blocked");
            }
        }
    }
    Ok(())
}

fn write_http_response_with_mode(
    stream: &mut TcpStream,
    status: u16,
    reason: &str,
    content_type: &str,
    body: &[u8],
    send_body: bool,
    frame_protect: bool,
) {
    let frame_headers = if frame_protect {
        "X-Frame-Options: DENY\r\nContent-Security-Policy: frame-ancestors 'none'\r\n"
    } else {
        ""
    };
    let head = format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\n{frame_headers}Connection: close\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(head.as_bytes());
    if send_body && !body.is_empty() {
        let _ = stream.write_all(body);
    }
    let _ = stream.flush();
}

fn write_http_response(
    stream: &mut TcpStream,
    status: u16,
    reason: &str,
    content_type: &str,
    body: &[u8],
) {
    write_http_response_with_mode(stream, status, reason, content_type, body, true, false);
}

fn cli_error_to_http_status(err: &CliError) -> (u16, &'static str) {
    match err {
        CliError::InvalidArgs(_)
        | CliError::Vault(VaultError::InvalidId(_))
        | CliError::Vault(VaultError::InvalidFormat(_)) => (400, "Bad Request"),
        CliError::ReadOnlyForbidden(_) => (403, "Forbidden"),
        CliError::Core(pg_core::CoreError::PathEscape(_))
        | CliError::Extract(pg_extract::ExtractError::Core(pg_core::CoreError::PathEscape(_)))
        | CliError::Worktree(pg_worktree::WorktreeError::Core(pg_core::CoreError::PathEscape(_)))
        | CliError::Vault(VaultError::PathEscape(_))
        | CliError::Vault(VaultError::Core(pg_core::CoreError::PathEscape(_)))
        | CliError::Mcp(pg_mcp::McpError::Core(pg_core::CoreError::PathEscape(_))) => {
            (403, "Forbidden")
        }
        CliError::Vault(VaultError::NotFound(_)) => (404, "Not Found"),
        _ => (500, "Internal Server Error"),
    }
}

fn write_cli_error_json(stream: &mut TcpStream, err: &CliError) {
    let (status, reason) = cli_error_to_http_status(err);
    let safe_msg = redact_secrets_and_paths(&err.to_string());
    write_json_error(stream, status, reason, &safe_msg);
}

fn write_json_error(stream: &mut TcpStream, status: u16, reason: &str, msg: &str) {
    let payload = serde_json::json!({ "ok": false, "error": msg });
    let bytes = serde_json::to_vec(&payload).unwrap_or_else(|_| b"{}".to_vec());
    write_http_response(stream, status, reason, "application/json; charset=utf-8", &bytes);
}

fn sanitize_slug_id(prefix: &str, title: &str) -> String {
    let mut slug = String::new();
    let mut prev_dash = false;
    for ch in title.chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch.to_ascii_lowercase());
            prev_dash = false;
        } else if !prev_dash && !slug.is_empty() {
            slug.push('-');
            prev_dash = true;
        }
        if slug.len() >= 32 {
            break;
        }
    }
    let clean = slug.trim_matches('-');
    if clean.is_empty() {
        format!("{prefix}-note")
    } else {
        format!("{prefix}-{clean}")
    }
}

fn handle_client(
    mut stream: TcpStream,
    root: &Path,
    bound_port: u16,
    csrf_token: &str,
    read_only: bool,
) {
    let req = match read_http_request(&mut stream) {
        Ok(Some(r)) => r,
        Ok(None) => return,
        Err(ParseError::PayloadTooLarge) => {
            write_json_error(&mut stream, 413, "Payload Too Large", "request exceeds 64 KiB cap");
            return;
        }
        Err(ParseError::NotImplemented(msg)) => {
            write_json_error(&mut stream, 501, "Not Implemented", msg);
            return;
        }
        Err(ParseError::BadRequest(msg)) => {
            write_json_error(&mut stream, 400, "Bad Request", msg);
            return;
        }
    };

    if let Err(msg) = validate_loopback_origin(&req, bound_port) {
        write_json_error(&mut stream, 403, "Forbidden", msg);
        return;
    }

    match (req.method.as_str(), req.path.as_str()) {
        ("GET", "/") | ("GET", "/index.html") | ("HEAD", "/") | ("HEAD", "/index.html") => {
            let is_head = req.method == "HEAD";
            let res = resolve_context(root, None, true).and_then(|(identity, base_sha, paths)| {
                let bundle = build_html_bundle(&identity, &base_sha, &paths, None, None, false)?;
                render_live_html(&bundle, csrf_token, read_only)
            });
            match res {
                Ok(html) => write_http_response_with_mode(
                    &mut stream,
                    200,
                    "OK",
                    "text/html; charset=utf-8",
                    html.as_bytes(),
                    !is_head,
                    true,
                ),
                Err(e) => write_cli_error_json(&mut stream, &e),
            }
        }
        ("GET", "/api/bundle") => {
            let res = resolve_context(root, None, true).and_then(|(identity, base_sha, paths)| {
                let bundle = build_html_bundle(&identity, &base_sha, &paths, None, None, false)?;
                Ok(serde_json::to_vec(&bundle)?)
            });
            match res {
                Ok(json_bytes) => write_http_response(&mut stream, 200, "OK", "application/json; charset=utf-8", &json_bytes),
                Err(e) => write_cli_error_json(&mut stream, &e),
            }
        }
        ("POST", "/api/vault/publish")
        | ("POST", "/api/vault/checkpoint")
        | ("POST", "/api/vault/bridge-scan")
        | ("POST", "/api/vault/pack") => {
            if read_only {
                write_json_error(&mut stream, 403, "Forbidden", "server started with --read-only");
                return;
            }
            let supplied = req.headers.get("x-pg-token").map(String::as_str).unwrap_or("");
            if !constant_time_eq(supplied, csrf_token) {
                write_json_error(&mut stream, 403, "Forbidden", "missing or invalid X-PG-Token");
                return;
            }

            if req.path == "/api/vault/publish" {
                let parsed: PublishRequest = match serde_json::from_slice(&req.body) {
                    Ok(v) => v,
                    Err(e) => {
                        write_json_error(&mut stream, 400, "Bad Request", &format!("invalid JSON: {e}"));
                        return;
                    }
                };
                let outcome = (|| -> Result<serde_json::Value, CliError> {
                    let kind = VaultPatternKind::parse(&parsed.kind)?;
                    let prefix = kind.as_str().chars().take(3).collect::<String>();
                    let entry_id = parsed
                        .id
                        .filter(|s| !s.trim().is_empty())
                        .unwrap_or_else(|| sanitize_slug_id(&prefix, &parsed.title));
                    validate_safe_id("pattern_id", &entry_id)?;
                    let harness_id = parsed
                        .harness
                        .filter(|s| !s.trim().is_empty())
                        .unwrap_or_else(|| "live_ui".to_string());
                    validate_safe_id("harness_id", &harness_id)?;
                    let (identity, _, paths) = resolve_context(root, None, true)?;
                    let code_refs = snapshot_code_refs(&identity.worktree_root, &parsed.files, &parsed.symbols);
                    let updated_at = utc_now_rfc3339();
                    let body = if parsed.body.trim().is_empty() {
                        parsed.summary.clone()
                    } else {
                        parsed.body.clone()
                    };
                    let entry = VaultPatternEntry {
                        id: entry_id.clone(),
                        kind,
                        title: parsed.title,
                        harness_id: harness_id.clone(),
                        session_id: "live-ui".to_string(),
                        repo_id: identity.repo_id.clone(),
                        git_sha: identity.head_sha.clone(),
                        branch: identity.branch.clone(),
                        worktree_id: identity.worktree_id.clone(),
                        status: "active".to_string(),
                        valid_from_sha: identity.head_sha.clone(),
                        valid_to_sha: None,
                        superseded_by: None,
                        tags: parsed.tags,
                        touched_files: parsed.files,
                        touched_symbols: parsed.symbols,
                        code_refs,
                        native_artifact_refs: Vec::new(),
                        updated_at,
                        summary: parsed.summary,
                        body,
                    };
                    if parsed
                        .supersedes
                        .as_deref()
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        == Some(entry_id.as_str())
                    {
                        return Err(CliError::InvalidArgs(
                            "supersedes ID must differ from entry ID".into(),
                        ));
                    }
                    publish_pattern_entry(&paths.vault_root, &entry)?;
                    if let Some(old_id) = parsed.supersedes.filter(|s| !s.trim().is_empty()) {
                        let sup_harness = parsed
                            .supersedes_harness
                            .as_deref()
                            .map(str::trim)
                            .filter(|s| !s.is_empty())
                            .unwrap_or(&harness_id);
                        supersede_pattern_entry(
                            &paths.vault_root,
                            kind,
                            Some(sup_harness),
                            &old_id,
                            &entry_id,
                            &identity.head_sha,
                        )?;
                    }
                    let reader = if paths.base_db_path.is_file() {
                        Some(GraphReader::open_immutable_readonly(&paths.base_db_path)?)
                    } else {
                        None
                    };
                    let _ = link_vault_to_graph(&paths.vault_root, reader.as_ref())?;
                    let _ = rebuild_vault_routing_index(
                        &identity.worktree_root,
                        &paths.vault_root,
                        &identity.repo_id,
                        DEFAULT_ROUTING_INDEX_MAX_BYTES,
                    );
                    Ok(serde_json::json!({ "ok": true, "id": entry_id, "kind": kind.as_str() }))
                })();
                match outcome {
                    Ok(v) => {
                        let b = serde_json::to_vec(&v).unwrap_or_else(|_| b"{}".to_vec());
                        write_http_response(&mut stream, 200, "OK", "application/json; charset=utf-8", &b);
                    }
                    Err(e) => write_cli_error_json(&mut stream, &e),
                }
            } else if req.path == "/api/vault/checkpoint" {
                let parsed: CheckpointRequest = match serde_json::from_slice(&req.body) {
                    Ok(v) => v,
                    Err(e) => {
                        write_json_error(&mut stream, 400, "Bad Request", &format!("invalid JSON: {e}"));
                        return;
                    }
                };
                let outcome = (|| -> Result<serde_json::Value, CliError> {
                    let (identity, _, paths) = resolve_context(root, None, true)?;
                    let reader = if paths.base_db_path.is_file() {
                        Some(GraphReader::open_immutable_readonly(&paths.base_db_path)?)
                    } else {
                        None
                    };
                    if let Some(pointer_id) = parsed
                        .bridge_pointer_id
                        .as_deref()
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                    {
                        let now = utc_now_rfc3339();
                        let rec = refresh_bridge_pointer(
                            &identity.worktree_root,
                            &paths.vault_root,
                            &BridgeRefreshInput {
                                pointer_id,
                                linked_files: &parsed.files,
                                linked_symbols: &parsed.symbols,
                                repo_id: &identity.repo_id,
                                git_sha: &identity.head_sha,
                                captured_at: &now,
                            },
                        )?
                        .ok_or_else(|| {
                            CliError::Vault(VaultError::NotFound(format!(
                                "bridge pointer not found: {pointer_id}"
                            )))
                        })?;
                        let _ = link_vault_to_graph(&paths.vault_root, reader.as_ref())?;
                        return Ok(serde_json::json!({ "ok": true, "refreshed_bridge": rec }));
                    }
                    let h = parsed
                        .harness
                        .filter(|s| !s.trim().is_empty())
                        .unwrap_or_else(|| "live_ui".to_string());
                    let s = parsed
                        .session
                        .filter(|s| !s.trim().is_empty())
                        .unwrap_or_else(|| "ui".to_string());
                    let completed = if parsed.summary.trim().is_empty() {
                        Vec::new()
                    } else {
                        vec![parsed.summary.clone()]
                    };
                    let summary_override = (!parsed.summary.trim().is_empty()).then_some(parsed.summary.as_str());
                    let res = create_checkpoint_with_options(
                        &identity.worktree_root,
                        &paths.vault_root,
                        reader.as_ref(),
                        &CheckpointInput {
                            checkpoint_id: None,
                            pattern: parsed.pattern,
                            title: None,
                            status: None,
                            tags: Vec::new(),
                            repo_id: identity.repo_id,
                            git_sha: identity.head_sha,
                            supersedes: parsed.supersedes,
                            harness_id: h,
                            session_id: s,
                            goal: parsed.goal,
                            completed_steps: completed,
                            next_steps: Vec::new(),
                            blockers: Vec::new(),
                            touched_files: parsed.files,
                            touched_symbols: parsed.symbols,
                            native_artifact_path: None,
                            branch: identity.branch,
                            worktree_id: identity.worktree_id,
                            updated_at: utc_now_rfc3339(),
                        },
                        parsed.supersedes_harness.as_deref(),
                        summary_override,
                    )?;
                    Ok(serde_json::json!({ "ok": true, "checkpoint": res }))
                })();
                match outcome {
                    Ok(v) => {
                        let b = serde_json::to_vec(&v).unwrap_or_else(|_| b"{}".to_vec());
                        write_http_response(&mut stream, 200, "OK", "application/json; charset=utf-8", &b);
                    }
                    Err(e) => write_cli_error_json(&mut stream, &e),
                }
            } else if req.path == "/api/vault/pack" {
                let parsed: PackRequest = match serde_json::from_slice(&req.body) {
                    Ok(v) => v,
                    Err(e) => {
                        write_json_error(&mut stream, 400, "Bad Request", &format!("invalid JSON: {e}"));
                        return;
                    }
                };
                if parsed.ids.len() > 100 || parsed.ids.iter().any(|id| id.len() > 256) {
                    write_json_error(
                        &mut stream,
                        400,
                        "Bad Request",
                        "ids must contain at most 100 entries, each <= 256 bytes",
                    );
                    return;
                }
                let outcome = (|| -> Result<serde_json::Value, CliError> {
                    let (identity, _, paths) = resolve_context(root, None, true)?;
                    let report = pack_portable_capsules(
                        &identity.worktree_root,
                        &paths.vault_root,
                        &identity.repo_id,
                        &parsed.ids,
                        parsed.output_dir.as_deref(),
                    )?;
                    Ok(serde_json::json!({ "ok": true, "report": report, "items": report.items }))
                })();
                match outcome {
                    Ok(v) => {
                        let b = serde_json::to_vec(&v).unwrap_or_else(|_| b"{}".to_vec());
                        write_http_response(&mut stream, 200, "OK", "application/json; charset=utf-8", &b);
                    }
                    Err(e) => write_cli_error_json(&mut stream, &e),
                }
            } else {
                let outcome = (|| -> Result<serde_json::Value, CliError> {
                    let (identity, _, paths) = resolve_context(root, None, true)?;
                    let rep = bridge_native_artifacts_with_axis(
                        &identity.worktree_root,
                        &paths.vault_root,
                        &[],
                        &identity.repo_id,
                        &identity.head_sha,
                        &utc_now_rfc3339(),
                    )?;
                    let reader = if paths.base_db_path.is_file() {
                        Some(GraphReader::open_immutable_readonly(&paths.base_db_path)?)
                    } else {
                        None
                    };
                    let _ = link_vault_to_graph(&paths.vault_root, reader.as_ref())?;
                    Ok(serde_json::json!({ "ok": true, "sync_report": rep }))
                })();
                match outcome {
                    Ok(v) => {
                        let b = serde_json::to_vec(&v).unwrap_or_else(|_| b"{}".to_vec());
                        write_http_response(&mut stream, 200, "OK", "application/json; charset=utf-8", &b);
                    }
                    Err(e) => write_cli_error_json(&mut stream, &e),
                }
            }
        }
        _ => write_json_error(&mut stream, 404, "Not Found", "unknown route"),
    }
}

struct ActiveConnGuard(Arc<AtomicUsize>);

impl Drop for ActiveConnGuard {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::AcqRel);
    }
}

fn dispatch_connection(
    mut stream: TcpStream,
    active_conns: &Arc<AtomicUsize>,
    root: &Path,
    port: u16,
    token: &str,
    read_only: bool,
) {
    let cur = active_conns.fetch_add(1, Ordering::AcqRel);
    if cur >= MAX_CONCURRENT_CONNECTIONS {
        active_conns.fetch_sub(1, Ordering::AcqRel);
        write_json_error(&mut stream, 503, "Service Unavailable", "too many concurrent connections");
        return;
    }
    let counter = Arc::clone(active_conns);
    let root_buf = root.to_path_buf();
    let tok_str = token.to_string();
    thread::spawn(move || {
        let _guard = ActiveConnGuard(counter);
        handle_client(stream, &root_buf, port, &tok_str, read_only);
    });
}

fn bind_safe_listener(port: u16) -> Result<TcpListener, CliError> {
    if port != 0 && is_prohibited_port(port) {
        return Err(CliError::InvalidArgs(format!(
            "port {port} is prohibited by infrastructure port isolation policy"
        )));
    }
    // Retry ephemeral allocation if OS ever lands on a prohibited port.
    for _attempt in 0..8 {
        let listener = TcpListener::bind(("127.0.0.1", port))?;
        let actual_port = listener.local_addr()?.port();
        if !is_prohibited_port(actual_port) {
            return Ok(listener);
        }
        if port != 0 {
            return Err(CliError::InvalidArgs(format!(
                "port {actual_port} is prohibited"
            )));
        }
    }
    Err(CliError::InvalidArgs(
        "failed to allocate non-prohibited ephemeral port".to_string(),
    ))
}

/// Starts the loopback `project-graph ui` HTTP server on a background thread (ideal for tests & embed).
pub fn start_ui_server_in_background(cfg: UiServerConfig) -> Result<UiServerHandle, CliError> {
    let listener = bind_safe_listener(cfg.port)?;
    let port = listener.local_addr()?.port();
    let url = format!("http://127.0.0.1:{port}/");
    let token = generate_csrf_token(&cfg.root);
    let shutdown = Arc::new(AtomicBool::new(false));

    let root = cfg.root.clone();
    let tok_clone = token.clone();
    let shut_clone = Arc::clone(&shutdown);
    let ro = cfg.read_only;
    let active_conns = Arc::new(AtomicUsize::new(0));

    let handle = thread::spawn(move || {
        for incoming in listener.incoming() {
            if shut_clone.load(Ordering::SeqCst) {
                break;
            }
            if let Ok(stream) = incoming {
                if shut_clone.load(Ordering::SeqCst) {
                    break;
                }
                dispatch_connection(stream, &active_conns, &root, port, &tok_clone, ro);
            }
        }
    });

    Ok(UiServerHandle {
        port,
        url,
        csrf_token: token,
        shutdown,
        thread: Some(handle),
    })
}

fn open_system_browser(url: &str) {
    #[cfg(target_os = "macos")]
    let _ = Command::new("open").arg(url).spawn();
    #[cfg(target_os = "linux")]
    let _ = Command::new("xdg-open").arg(url).spawn();
    #[cfg(target_os = "windows")]
    let _ = Command::new("cmd").args(["/C", "start", "", url]).spawn();
}

/// Runs the blocking loopback `project-graph ui` server in the foreground until interrupted.
pub fn run_ui_server(cfg: UiServerConfig) -> Result<String, CliError> {
    let (identity, _base_sha, _paths) = resolve_context(&cfg.root, None, true)?;
    let listener = bind_safe_listener(cfg.port)?;
    let port = listener.local_addr()?.port();
    let url = format!("http://127.0.0.1:{port}/");
    let token = generate_csrf_token(&identity.worktree_root);

    eprintln!(
        "project-graph ui listening on {url} (repo: {}, mode: {})",
        identity.repo_id,
        if cfg.read_only { "read-only" } else { "read-write" }
    );
    if cfg.open_browser {
        open_system_browser(&url);
    }

    let active_conns = Arc::new(AtomicUsize::new(0));
    for stream in listener.incoming().flatten() {
        dispatch_connection(
            stream,
            &active_conns,
            &identity.worktree_root,
            port,
            &token,
            cfg.read_only,
        );
    }
    Ok(url)
}
