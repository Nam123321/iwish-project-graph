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

fn read_bounded_line<R: BufRead>(reader: &mut R, limit: usize) -> Result<Option<String>, McpError> {
    let mut buf: Vec<u8> = Vec::new();
    let mut bytes_read = 0usize;
    loop {
        let avail = reader.fill_buf()?;
        if avail.is_empty() {
            if buf.is_empty() {
                return Ok(None);
            }
            break;
        }
        if let Some(nl_pos) = avail.iter().position(|&b| b == b'\n') {
            let take = nl_pos + 1;
            bytes_read += take;
            if bytes_read > limit {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    format!("frame line exceeds max cap {limit} bytes"),
                )
                .into());
            }
            buf.extend_from_slice(&avail[..take]);
            reader.consume(take);
            break;
        } else {
            let chunk_len = avail.len();
            bytes_read += chunk_len;
            if bytes_read > limit {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    format!("frame line exceeds max cap {limit} bytes"),
                )
                .into());
            }
            buf.extend_from_slice(avail);
            reader.consume(chunk_len);
        }
    }
    let s = String::from_utf8(buf)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e.to_string()))?;
    Ok(Some(s))
}

/// Reads the next JSON-RPC 2.0 frame, supporting both newline-delimited JSON and
/// `Content-Length: N\r\n\r\n` framing. Returns `Ok(None)` on clean EOF.
pub fn read_frame<R: BufRead>(reader: &mut R) -> Result<Option<(FrameMode, String)>, McpError> {
    loop {
        let Some(first_line) = read_bounded_line(reader, MAX_FRAME_BYTES)? else {
            return Ok(None);
        };
        let trimmed = first_line.trim();
        if trimmed.is_empty() {
            continue;
        }

        // JSON object/array lines start with `{` or `[`; otherwise parse full MIME header block
        // cleanly regardless of header order (`Content-Type:` before `Content-Length:`).
        if !trimmed.starts_with('{') && !trimmed.starts_with('[') && trimmed.contains(':') {
            let mut content_len: Option<usize> = None;
            let mut cur_line = first_line;
            loop {
                let t = cur_line.trim();
                if t.is_empty() {
                    break;
                }
                let Some((hdr_name, hdr_val)) = t.split_once(':') else {
                    return Err(std::io::Error::new(
                        std::io::ErrorKind::InvalidData,
                        format!("malformed MIME header: {t}"),
                    )
                    .into());
                };
                if hdr_name.trim().eq_ignore_ascii_case("content-length") {
                    if content_len.is_some() {
                        return Err(std::io::Error::new(
                            std::io::ErrorKind::InvalidData,
                            "duplicate Content-Length header rejected",
                        )
                        .into());
                    }
                    let parsed_len: usize = hdr_val.trim().parse().map_err(|_| {
                        std::io::Error::new(
                            std::io::ErrorKind::InvalidData,
                            format!("invalid Content-Length header: {t}"),
                        )
                    })?;
                    if parsed_len > MAX_FRAME_BYTES {
                        return Err(std::io::Error::new(
                            std::io::ErrorKind::InvalidData,
                            format!("Content-Length {parsed_len} exceeds max frame size"),
                        )
                        .into());
                    }
                    content_len = Some(parsed_len);
                }
                let Some(next_line) = read_bounded_line(reader, 16 * 1024)? else {
                    return Err(std::io::Error::new(
                        std::io::ErrorKind::UnexpectedEof,
                        "EOF before Content-Length body",
                    )
                    .into());
                };
                cur_line = next_line;
            }

            let len = content_len.ok_or_else(|| {
                std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    "MIME header block missing Content-Length",
                )
            })?;
            let mut buf = vec![0u8; len];
            reader.read_exact(&mut buf)?;
            let body = String::from_utf8(buf)
                .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e.to_string()))?;
            return Ok(Some((FrameMode::ContentLength, body)));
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
