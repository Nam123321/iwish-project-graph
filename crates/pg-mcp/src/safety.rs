use crate::McpError;
use pg_core::redact_secrets_and_paths;
use pg_vault::{truncate_chars, ProvenanceEnvelope, VaultSearchHit};
use serde::Serialize;
use serde_json::{json, Value};

/// Hard inline character ceiling enforced on every default MCP tool response.
pub const MAX_MCP_PAYLOAD_CHARS: usize = 5_000;

/// Adaptive inline ceiling allowed strictly for `pg_context` when `include_source: true`.
pub const MAX_MCP_SOURCE_PAYLOAD_CHARS: usize = 24_000;

/// Recursively applies `pg_core::redact_secrets_and_paths` to every JSON string value.
pub fn redact_json_strings(value: &mut Value) {
    match value {
        Value::String(s) => {
            *s = redact_secrets_and_paths(s);
        }
        Value::Array(arr) => {
            for item in arr {
                redact_json_strings(item);
            }
        }
        Value::Object(map) => {
            let needs_key_rewrite = map.keys().any(|k| redact_secrets_and_paths(k) != *k);
            if needs_key_rewrite {
                let mut rebuilt = serde_json::Map::with_capacity(map.len());
                for (k, mut v) in std::mem::take(map) {
                    redact_json_strings(&mut v);
                    rebuilt.insert(redact_secrets_and_paths(&k), v);
                }
                *map = rebuilt;
            } else {
                for (_, v) in map.iter_mut() {
                    redact_json_strings(v);
                }
            }
        }
        Value::Null | Value::Bool(_) | Value::Number(_) => {}
    }
}

fn find_largest_array_key(map: &serde_json::Map<String, Value>) -> Option<String> {
    map.iter()
        .filter_map(|(k, v)| match v {
            Value::Array(arr) if !arr.is_empty() => Some((k, arr.len())),
            _ => None,
        })
        .max_by_key(|(_, len)| *len)
        .map(|(k, _)| k.clone())
}

fn find_longest_string_key(map: &serde_json::Map<String, Value>) -> Option<(String, usize)> {
    map.iter()
        .filter_map(|(k, v)| match v {
            Value::String(s) => {
                let len = s.chars().count();
                if len > 64 {
                    Some((k.clone(), len))
                } else {
                    None
                }
            }
            _ => None,
        })
        .max_by_key(|(_, len)| *len)
}

fn shrink_nested_strings(value: &mut Value, max_str_len: usize) {
    match value {
        Value::String(s) => {
            if s.chars().count() > max_str_len {
                *s = truncate_chars(s, max_str_len);
            }
        }
        Value::Array(arr) => {
            for item in arr {
                shrink_nested_strings(item, max_str_len);
            }
        }
        Value::Object(map) => {
            for (_, v) in map.iter_mut() {
                shrink_nested_strings(v, max_str_len);
            }
        }
        _ => {}
    }
}

/// Redacts all strings and enforces a strict `<= max_chars` serialized JSON payload cap.
pub fn sanitize_and_cap_json(mut value: Value, max_chars: usize) -> Result<String, McpError> {
    redact_json_strings(&mut value);

    let mut serialized = serde_json::to_string(&value)?;
    if serialized.chars().count() <= max_chars {
        return Ok(serialized);
    }

    if let Value::Object(ref mut map) = value {
        map.insert("truncated".to_string(), Value::Bool(true));

        // Phase 1: Trim largest arrays cleanly until within budget.
        while let Some(key) = find_largest_array_key(map) {
            if let Some(Value::Array(arr)) = map.get_mut(&key) {
                let new_len = arr.len() / 2;
                arr.truncate(new_len);
            }
            serialized = serde_json::to_string(map)?;
            if serialized.chars().count() <= max_chars {
                return Ok(serialized);
            }
        }

        // Phase 2: Shrink nested long strings inside remaining objects/arrays.
        for cap in [512, 256, 128, 64] {
            for (_, v) in map.iter_mut() {
                shrink_nested_strings(v, cap);
            }
            serialized = serde_json::to_string(map)?;
            if serialized.chars().count() <= max_chars {
                return Ok(serialized);
            }
        }

        // Phase 3: Truncate top-level string fields.
        while let Some((key, len)) = find_longest_string_key(map) {
            if let Some(Value::String(s)) = map.get_mut(&key) {
                let next_len = (len / 2).max(32);
                *s = truncate_chars(s, next_len);
            }
            serialized = serde_json::to_string(map)?;
            if serialized.chars().count() <= max_chars {
                return Ok(serialized);
            }
        }
    }

    // Hard-stop fallback guaranteed valid JSON <= max_chars.
    let mut cap = max_chars.saturating_sub(64);
    loop {
        let preview = truncate_chars(&serialized, cap);
        let fallback = json!({
            "truncated": true,
            "payload_preview": preview,
        });
        let out = serde_json::to_string(&fallback)?;
        if out.chars().count() <= max_chars || cap == 0 {
            return Ok(out);
        }
        cap /= 2;
    }
}

#[derive(Debug, Serialize)]
struct VaultSearchEnvelopeItem {
    #[serde(flatten)]
    envelope: ProvenanceEnvelope<VaultSearchHit>,
    source_tier: &'static str,
}

/// Wraps `pg_vault` search hits with `ProvenanceEnvelope` metadata and `source_tier: "vault_note"`.
pub fn wrap_vault_search_payload(hits: Vec<ProvenanceEnvelope<VaultSearchHit>>) -> Value {
    let items: Vec<VaultSearchEnvelopeItem> = hits
        .into_iter()
        .map(|envelope| VaultSearchEnvelopeItem {
            envelope,
            source_tier: "vault_note",
        })
        .collect();
    json!({
        "untrusted_data": true,
        "source_tier": "vault_note",
        "provenance": "vault:search",
        "count": items.len(),
        "hits": items,
    })
}
