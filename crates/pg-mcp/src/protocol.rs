use crate::McpError;
use serde_json::{json, Value};
use std::io::{BufRead, Write};

pub const MCP_PROTOCOL_VERSION: &str = "2025-11-25";
pub const SUPPORTED_PROTOCOL_VERSIONS: &[&str] = &["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];

pub const ERR_PARSE: i64 = -32700;
pub const ERR_INVALID_REQUEST: i64 = -32600;
pub const ERR_METHOD_NOT_FOUND: i64 = -32601;
pub const ERR_INVALID_PARAMS: i64 = -32602;
pub const ERR_INTERNAL: i64 = -32603;
pub const ERR_READ_ONLY_SESSION_FORBIDDEN: i64 = -32003;

const MAX_FRAME_BYTES: usize = 16 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameMode {
    Ndjson,
    ContentLength,
}

/// Reads the next JSON-RPC 2.0 frame, supporting both newline-delimited JSON and
/// `Content-Length: N\r\n\r\n` framing. Returns `Ok(None)` on clean EOF.
pub fn read_frame<R: BufRead>(reader: &mut R) -> Result<Option<(FrameMode, String)>, McpError> {
    let mut line = String::new();
    loop {
        line.clear();
        let n = reader.read_line(&mut line)?;
        if n == 0 {
            return Ok(None);
        }
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        if let Some((hdr_name, hdr_val)) = trimmed.split_once(':') {
            if hdr_name.trim().eq_ignore_ascii_case("content-length") {
                let content_len: usize = hdr_val.trim().parse().map_err(|_| {
                    std::io::Error::new(
                        std::io::ErrorKind::InvalidData,
                        format!("invalid Content-Length header: {trimmed}"),
                    )
                })?;
                if content_len > MAX_FRAME_BYTES {
                    return Err(std::io::Error::new(
                        std::io::ErrorKind::InvalidData,
                        format!("Content-Length {content_len} exceeds max frame size"),
                    )
                    .into());
                }

                // Consume remaining headers until the blank separator line.
                loop {
                    line.clear();
                    let hn = reader.read_line(&mut line)?;
                    if hn == 0 {
                        return Err(std::io::Error::new(
                            std::io::ErrorKind::UnexpectedEof,
                            "EOF before Content-Length body",
                        )
                        .into());
                    }
                    if line.trim().is_empty() {
                        break;
                    }
                }

                let mut buf = vec![0u8; content_len];
                reader.read_exact(&mut buf)?;
                let body = String::from_utf8(buf).map_err(|e| {
                    std::io::Error::new(std::io::ErrorKind::InvalidData, e.to_string())
                })?;
                return Ok(Some((FrameMode::ContentLength, body)));
            }
        }

        return Ok(Some((FrameMode::Ndjson, trimmed.to_string())));
    }
}

/// Writes a JSON-RPC 2.0 response frame using the matching framing mode and flushes.
pub fn write_frame<W: Write>(
    writer: &mut W,
    mode: FrameMode,
    payload: &Value,
) -> Result<(), McpError> {
    let json_text = serde_json::to_string(payload)?;
    match mode {
        FrameMode::Ndjson => {
            writer.write_all(json_text.as_bytes())?;
            writer.write_all(b"\n")?;
        }
        FrameMode::ContentLength => {
            let header = format!("Content-Length: {}\r\n\r\n", json_text.len());
            writer.write_all(header.as_bytes())?;
            writer.write_all(json_text.as_bytes())?;
        }
    }
    writer.flush()?;
    Ok(())
}

pub fn jsonrpc_ok(id: Value, result: Value) -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "result": result,
    })
}

pub fn jsonrpc_error(id: Value, code: i64, message: impl Into<String>, data: Option<Value>) -> Value {
    let mut err_obj = serde_json::Map::new();
    err_obj.insert("code".to_string(), json!(code));
    err_obj.insert("message".to_string(), json!(message.into()));
    if let Some(d) = data {
        err_obj.insert("data".to_string(), d);
    }
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "error": Value::Object(err_obj),
    })
}

pub fn negotiate_protocol_version(params: Option<&Value>) -> &'static str {
    if let Some(client_ver) = params
        .and_then(|p| p.get("protocolVersion"))
        .and_then(|v| v.as_str())
    {
        for &supported in SUPPORTED_PROTOCOL_VERSIONS {
            if supported == client_ver {
                return supported;
            }
        }
    }
    MCP_PROTOCOL_VERSION
}
