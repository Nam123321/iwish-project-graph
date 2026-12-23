//! Bounded parser and sanitizer for optional SCIP overlay JSON payloads.
//! Supports compact edge arrays and SCIP-JSON document occurrence overlays with
//! zero external runtime dependencies.

use crate::McpError;
use pg_core::{redact_secrets_and_paths, to_posix_rel, CoreError, WorkspaceJail};
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::collections::BTreeSet;
use std::io::{Error as IoError, ErrorKind};
use std::path::{Component, Path};

/// Maximum number of deduplicated overlay edges accepted in a single call.
pub const MAX_SCIP_EDGES_PER_CALL: usize = 5_000;

/// SCIP symbol role bit indicating a definition occurrence.
const SCIP_SYMBOL_ROLE_DEFINITION: u64 = 1;

/// Protected provenance keys unconditionally stamped by the server.
const PROTECTED_PROP_KEYS: &[&str] = &["confidence", "confidence_score", "provenance"];

/// Structural keys consumed directly into `ScipOverlayEdge` fields.
const STRUCTURAL_EDGE_KEYS: &[&str] = &[
    "source_qn",
    "target_qn",
    "edge_type",
    "local_name",
    "file_path",
];

/// Hard upper bound on raw candidate rows scanned to guard against oversized payloads.
const MAX_RAW_CANDIDATES_FACTOR: usize = 10;

/// Normalized, deduplicated compiler-verified edge ready for overlay persistence.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ScipOverlayEdge {
    pub source_qn: String,
    pub target_qn: String,
    pub edge_type: String,
    pub local_name: String,
    pub props_json: String,
}

fn invalid_input(msg: impl Into<String>) -> McpError {
    McpError::Io(IoError::new(ErrorKind::InvalidInput, msg.into()))
}

fn validate_overlay_rel_path(raw: &str, jail: &WorkspaceJail) -> Result<String, McpError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.contains('\0') {
        return Err(CoreError::PathEscape(raw.to_string()).into());
    }
    if trimmed.starts_with('/')
        || trimmed.starts_with('\\')
        || trimmed.contains("://")
        || Path::new(trimmed).is_absolute()
    {
        return Err(CoreError::PathEscape(raw.to_string()).into());
    }
    // Reject Windows drive-prefixed paths (e.g., `C:\...` or `C:/...`).
    let bytes = trimmed.as_bytes();
    if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
        return Err(CoreError::PathEscape(raw.to_string()).into());
    }

    let normalized = trimmed.replace('\\', "/");
    if normalized.starts_with('/') || normalized.split('/').any(|seg| seg == "..") {
        return Err(CoreError::PathEscape(raw.to_string()).into());
    }

    let mut parts: Vec<String> = Vec::new();
    for comp in Path::new(&normalized).components() {
        match comp {
            Component::Normal(seg) => parts.push(seg.to_string_lossy().into_owned()),
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(CoreError::PathEscape(raw.to_string()).into());
            }
        }
    }
    if parts.is_empty() {
        return Err(CoreError::PathEscape(raw.to_string()).into());
    }

    let clean_rel = parts.join("/");
    let resolved = jail.resolve(Path::new(&clean_rel))?;
    Ok(to_posix_rel(jail.root(), &resolved)?)
}

fn redact_json_value(value: &Value) -> Value {
    match value {
        Value::String(s) => Value::String(redact_secrets_and_paths(s)),
        Value::Array(arr) => Value::Array(arr.iter().map(redact_json_value).collect()),
        Value::Object(map) => {
            let mut out = Map::new();
            for (k, v) in map {
                out.insert(redact_secrets_and_paths(k), redact_json_value(v));
            }
            Value::Object(out)
        }
        other => other.clone(),
    }
}

fn build_stamped_props_json(
    extra_fields: Option<&Map<String, Value>>,
    file_path: Option<&str>,
) -> Result<String, McpError> {
    let mut props = Map::new();

    if let Some(src) = extra_fields {
        for (k, v) in src {
            if PROTECTED_PROP_KEYS.contains(&k.as_str())
                || STRUCTURAL_EDGE_KEYS.contains(&k.as_str())
            {
                continue;
            }
            props.insert(redact_secrets_and_paths(k), redact_json_value(v));
        }
    }

    if let Some(fp) = file_path {
        props.insert("file_path".to_string(), Value::String(fp.to_string()));
    }

    // Stamp authoritative metadata last so caller payloads can never override it.
    props.insert("confidence".to_string(), Value::String("EXTRACTED".to_string()));
    props.insert("confidence_score".to_string(), json!(1.0));
    props.insert("provenance".to_string(), Value::String("scip_overlay".to_string()));

    Ok(serde_json::to_string(&Value::Object(props))?)
}

fn push_deduped_edge(
    out: &mut Vec<ScipOverlayEdge>,
    seen: &mut BTreeSet<(String, String, String, String)>,
    edge: ScipOverlayEdge,
) -> Result<(), McpError> {
    let key = (
        edge.source_qn.clone(),
        edge.target_qn.clone(),
        edge.edge_type.clone(),
        edge.local_name.clone(),
    );
    if !seen.insert(key) {
        return Ok(());
    }
    if out.len() >= MAX_SCIP_EDGES_PER_CALL {
        return Err(invalid_input(format!(
            "SCIP overlay exceeds MAX_SCIP_EDGES_PER_CALL ({MAX_SCIP_EDGES_PER_CALL})"
        )));
    }
    out.push(edge);
    Ok(())
}

fn parse_compact_edges(
    arr: &[Value],
    jail: &WorkspaceJail,
    out: &mut Vec<ScipOverlayEdge>,
    seen: &mut BTreeSet<(String, String, String, String)>,
    raw_scanned: &mut usize,
) -> Result<(), McpError> {
    let raw_cap = MAX_SCIP_EDGES_PER_CALL * MAX_RAW_CANDIDATES_FACTOR;
    for (idx, item) in arr.iter().enumerate() {
        *raw_scanned += 1;
        if *raw_scanned > raw_cap {
            return Err(invalid_input(format!(
                "SCIP overlay raw entry count exceeds safety limit ({raw_cap})"
            )));
        }
        let Some(obj) = item.as_object() else {
            return Err(invalid_input(format!(
                "SCIP overlay edges[{idx}] must be an object"
            )));
        };

        let source_raw = obj
            .get("source_qn")
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| invalid_input(format!("edges[{idx}].source_qn must be a non-empty string")))?;
        let target_raw = obj
            .get("target_qn")
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| invalid_input(format!("edges[{idx}].target_qn must be a non-empty string")))?;

        let edge_type_raw = match obj.get("edge_type") {
            None | Some(Value::Null) => "CALLS",
            Some(v) => v
                .as_str()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| {
                    invalid_input(format!("edges[{idx}].edge_type must be a non-empty string"))
                })?,
        };
        let local_name_raw = match obj.get("local_name") {
            None | Some(Value::Null) => "",
            Some(v) => v
                .as_str()
                .map(str::trim)
                .ok_or_else(|| invalid_input(format!("edges[{idx}].local_name must be a string")))?,
        };

        let validated_path = match obj.get("file_path") {
            None | Some(Value::Null) => None,
            Some(v) => {
                let raw_path = v.as_str().ok_or_else(|| {
                    invalid_input(format!("edges[{idx}].file_path must be a string"))
                })?;
                Some(validate_overlay_rel_path(raw_path, jail)?)
            }
        };

        let props_json = build_stamped_props_json(Some(obj), validated_path.as_deref())?;
        let edge = ScipOverlayEdge {
            source_qn: redact_secrets_and_paths(source_raw),
            target_qn: redact_secrets_and_paths(target_raw),
            edge_type: redact_secrets_and_paths(edge_type_raw),
            local_name: redact_secrets_and_paths(local_name_raw),
            props_json,
        };
        push_deduped_edge(out, seen, edge)?;
    }
    Ok(())
}

fn parse_scip_documents(
    docs: &[Value],
    jail: &WorkspaceJail,
    out: &mut Vec<ScipOverlayEdge>,
    seen: &mut BTreeSet<(String, String, String, String)>,
    raw_scanned: &mut usize,
) -> Result<(), McpError> {
    let raw_cap = MAX_SCIP_EDGES_PER_CALL * MAX_RAW_CANDIDATES_FACTOR;
    for (doc_idx, doc) in docs.iter().enumerate() {
        let Some(doc_obj) = doc.as_object() else {
            return Err(invalid_input(format!(
                "SCIP overlay documents[{doc_idx}] must be an object"
            )));
        };

        let rel_path = match doc_obj.get("relative_path") {
            None | Some(Value::Null) => None,
            Some(v) => {
                let raw_path = v.as_str().ok_or_else(|| {
                    invalid_input(format!(
                        "documents[{doc_idx}].relative_path must be a string"
                    ))
                })?;
                Some(validate_overlay_rel_path(raw_path, jail)?)
            }
        };

        let Some(occurrences) = doc_obj.get("occurrences") else {
            continue;
        };
        let Some(occ_arr) = occurrences.as_array() else {
            return Err(invalid_input(format!(
                "documents[{doc_idx}].occurrences must be an array"
            )));
        };

        for (occ_idx, occ) in occ_arr.iter().enumerate() {
            *raw_scanned += 1;
            if *raw_scanned > raw_cap {
                return Err(invalid_input(format!(
                    "SCIP overlay raw entry count exceeds safety limit ({raw_cap})"
                )));
            }
            let Some(occ_obj) = occ.as_object() else {
                return Err(invalid_input(format!(
                    "documents[{doc_idx}].occurrences[{occ_idx}] must be an object"
                )));
            };

            let symbol_roles = occ_obj
                .get("symbol_roles")
                .and_then(|v| v.as_u64())
                .unwrap_or(0);
            if (symbol_roles & SCIP_SYMBOL_ROLE_DEFINITION) != 0 {
                continue;
            }

            let Some(symbol) = occ_obj
                .get("symbol")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
            else {
                continue;
            };
            let Some(enclosing) = occ_obj
                .get("enclosing_symbol")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
            else {
                continue;
            };
            if symbol == enclosing {
                continue;
            }

            let props_json = build_stamped_props_json(None, rel_path.as_deref())?;
            let edge = ScipOverlayEdge {
                source_qn: redact_secrets_and_paths(enclosing),
                target_qn: redact_secrets_and_paths(symbol),
                edge_type: "CALLS".to_string(),
                local_name: String::new(),
                props_json,
            };
            push_deduped_edge(out, seen, edge)?;
        }
    }
    Ok(())
}

/// Parses and sanitizes a bounded SCIP overlay JSON payload in either compact `edges`
/// format or SCIP-JSON `documents` format.
pub fn parse_scip_overlay_payload(
    payload: &Value,
    jail: &WorkspaceJail,
) -> Result<Vec<ScipOverlayEdge>, McpError> {
    let Some(root) = payload.as_object() else {
        return Err(invalid_input("SCIP overlay payload must be a JSON object"));
    };

    let mut out: Vec<ScipOverlayEdge> = Vec::new();
    let mut seen: BTreeSet<(String, String, String, String)> = BTreeSet::new();
    let mut raw_scanned = 0usize;

    if let Some(edges_val) = root.get("edges") {
        let Some(edges_arr) = edges_val.as_array() else {
            return Err(invalid_input("SCIP overlay 'edges' must be an array"));
        };
        parse_compact_edges(edges_arr, jail, &mut out, &mut seen, &mut raw_scanned)?;
    }

    if let Some(docs_val) = root.get("documents") {
        let Some(docs_arr) = docs_val.as_array() else {
            return Err(invalid_input("SCIP overlay 'documents' must be an array"));
        };
        parse_scip_documents(docs_arr, jail, &mut out, &mut seen, &mut raw_scanned)?;
    }

    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    fn test_jail() -> (tempfile::TempDir, WorkspaceJail) {
        let dir = tempdir().expect("create tempdir");
        let jail = WorkspaceJail::new(dir.path()).expect("create jail");
        (dir, jail)
    }

    #[test]
    fn parses_compact_edges_and_redacts_extra_fields() {
        let (_dir, jail) = test_jail();
        let fake_path = format!("{}{}{}", "/Us", "ers/", "alice/secret.rs");
        let payload = json!({
            "edges": [
                {
                    "source_qn": "crate::api::handler",
                    "target_qn": "crate::db::query",
                    "file_path": "src/api.rs",
                    "note": format!("origin {fake_path}"),
                    "confidence": "INFERRED",
                    "confidence_score": 0.25,
                    "provenance": "untrusted_caller"
                },
                {
                    "source_qn": "crate::api::handler",
                    "target_qn": "crate::audit::log",
                    "edge_type": "REFERENCES",
                    "local_name": "audit_log"
                }
            ]
        });

        let edges = parse_scip_overlay_payload(&payload, &jail).expect("parse compact");
        assert_eq!(edges.len(), 2);

        let e0 = &edges[0];
        assert_eq!(e0.source_qn, "crate::api::handler");
        assert_eq!(e0.target_qn, "crate::db::query");
        assert_eq!(e0.edge_type, "CALLS");
        assert_eq!(e0.local_name, "");

        let props0: Value = serde_json::from_str(&e0.props_json).expect("valid props_json");
        assert_eq!(props0["confidence"], "EXTRACTED");
        assert_eq!(props0["confidence_score"], 1.0);
        assert_eq!(props0["provenance"], "scip_overlay");
        assert_eq!(props0["file_path"], "src/api.rs");
        assert_eq!(
            props0["note"].as_str().expect("note string"),
            concat!("origin /Us", "ers/[REDACTED_USER]/secret.rs")
        );

        let e1 = &edges[1];
        assert_eq!(e1.edge_type, "REFERENCES");
        assert_eq!(e1.local_name, "audit_log");
        let props1: Value = serde_json::from_str(&e1.props_json).expect("valid props_json");
        assert_eq!(props1["confidence"], "EXTRACTED");
        assert_eq!(props1["confidence_score"], 1.0);
        assert_eq!(props1["provenance"], "scip_overlay");
    }

    #[test]
    fn parses_scip_documents_and_skips_definitions_and_self_loops() {
        let (_dir, jail) = test_jail();
        let payload = json!({
            "documents": [
                {
                    "relative_path": "src/service.rs",
                    "occurrences": [
                        {
                            "symbol": "rust-analyzer cargo app 0.1.0 service/run().",
                            "enclosing_symbol": "rust-analyzer cargo app 0.1.0 main().",
                            "symbol_roles": 1
                        },
                        {
                            "symbol": "rust-analyzer cargo app 0.1.0 service/run().",
                            "enclosing_symbol": "rust-analyzer cargo app 0.1.0 service/run().",
                            "symbol_roles": 0
                        },
                        {
                            "symbol": "rust-analyzer cargo app 0.1.0 repo/load().",
                            "enclosing_symbol": "rust-analyzer cargo app 0.1.0 service/run().",
                            "symbol_roles": 0
                        },
                        {
                            "symbol": "rust-analyzer cargo app 0.1.0 repo/save().",
                            "enclosing_symbol": "",
                            "symbol_roles": 0
                        }
                    ]
                }
            ]
        });

        let edges = parse_scip_overlay_payload(&payload, &jail).expect("parse documents");
        assert_eq!(edges.len(), 1);
        assert_eq!(edges[0].source_qn, "rust-analyzer cargo app 0.1.0 service/run().");
        assert_eq!(edges[0].target_qn, "rust-analyzer cargo app 0.1.0 repo/load().");
        assert_eq!(edges[0].edge_type, "CALLS");

        let props: Value = serde_json::from_str(&edges[0].props_json).expect("valid props_json");
        assert_eq!(props["file_path"], "src/service.rs");
        assert_eq!(props["confidence"], "EXTRACTED");
        assert_eq!(props["confidence_score"], 1.0);
        assert_eq!(props["provenance"], "scip_overlay");
    }

    #[test]
    fn deduplicates_identical_edges_deterministically() {
        let (_dir, jail) = test_jail();
        let payload = json!({
            "edges": [
                {
                    "source_qn": "a::f",
                    "target_qn": "b::g",
                    "edge_type": "CALLS",
                    "local_name": "g"
                },
                {
                    "source_qn": "a::f",
                    "target_qn": "b::g",
                    "edge_type": "CALLS",
                    "local_name": "g"
                },
                {
                    "source_qn": "a::f",
                    "target_qn": "b::g",
                    "edge_type": "CALLS",
                    "local_name": "alias_g"
                }
            ]
        });

        let edges = parse_scip_overlay_payload(&payload, &jail).expect("dedup");
        assert_eq!(edges.len(), 2);
        assert_eq!(edges[0].local_name, "g");
        assert_eq!(edges[1].local_name, "alias_g");
    }

    #[test]
    fn rejects_empty_absolute_parent_and_backslash_traversal_paths() {
        let (_dir, jail) = test_jail();
        let bad_paths = [
            "",
            "   ",
            "/etc/passwd",
            "../secret.rs",
            "src/../../etc/passwd",
            "..\\secret.rs",
            "src\\..\\secret.rs",
            "\\windows\\system32",
            "C:\\Windows\\System32\\file.rs",
            "file:///etc/passwd",
            ".",
        ];

        for bad in bad_paths {
            let compact = json!({
                "edges": [{
                    "source_qn": "a::f",
                    "target_qn": "b::g",
                    "file_path": bad
                }]
            });
            let err = parse_scip_overlay_payload(&compact, &jail)
                .expect_err(&format!("compact should reject {bad:?}"));
            assert!(
                matches!(err, McpError::Core(CoreError::PathEscape(_))),
                "expected PathEscape for {bad:?}, got {err:?}"
            );

            let doc = json!({
                "documents": [{
                    "relative_path": bad,
                    "occurrences": []
                }]
            });
            let err = parse_scip_overlay_payload(&doc, &jail)
                .expect_err(&format!("document should reject {bad:?}"));
            assert!(
                matches!(err, McpError::Core(CoreError::PathEscape(_))),
                "expected PathEscape for doc {bad:?}, got {err:?}"
            );
        }
    }

    #[test]
    fn rejects_payload_exceeding_max_scip_edges() {
        let (_dir, jail) = test_jail();
        let edges: Vec<Value> = (0..=MAX_SCIP_EDGES_PER_CALL)
            .map(|i| {
                json!({
                    "source_qn": format!("mod::caller_{i}"),
                    "target_qn": "mod::callee"
                })
            })
            .collect();
        let payload = json!({ "edges": edges });

        let err = parse_scip_overlay_payload(&payload, &jail)
            .expect_err("should reject over-limit edges");
        assert!(
            err.to_string().contains("MAX_SCIP_EDGES_PER_CALL"),
            "unexpected error message: {err}"
        );
    }
}
