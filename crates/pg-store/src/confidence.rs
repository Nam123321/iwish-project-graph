//! Deterministic `EXTRACTED | INFERRED` edge confidence classification and provenance helpers.

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Canonical confidence tier attached to every graph edge (`[@entity:EdgeConfidence]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum EdgeConfidence {
    Extracted,
    Inferred,
}

impl EdgeConfidence {
    /// Canonical uppercase label (`"EXTRACTED"` or `"INFERRED"`).
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Extracted => "EXTRACTED",
            Self::Inferred => "INFERRED",
        }
    }
}

/// Extracts `provenance` from edge `props_json`, falling back deterministically by `edge_type`.
pub fn extract_provenance_from_props(edge_type: &str, props_json: &str) -> String {
    if !props_json.trim().is_empty() && props_json != "{}" {
        if let Ok(val) = serde_json::from_str::<Value>(props_json) {
            if let Some(p) = val.get("provenance").and_then(Value::as_str) {
                let trimmed = p.trim();
                if !trimmed.is_empty() {
                    return trimmed.to_string();
                }
            }
        }
    }
    match edge_type {
        "CONTAINS" => "ast_containment".to_string(),
        "IMPORTS" => "static_import".to_string(),
        "HTTP_CALLS" => "http_match".to_string(),
        "READS_TABLE" | "WRITES" => "schema_ref".to_string(),
        "MENTIONS" => "doc_ref".to_string(),
        "SUPERSEDES" => "adr_supersedes".to_string(),
        "TESTS" => "test_call_graph".to_string(),
        "SEMANTICALLY_RELATED" => "rotsq4_semantic".to_string(),
        _ => "static_ast".to_string(),
    }
}

/// Deterministically classifies an edge into `(EdgeConfidence, confidence_score)` (`[0.0, 1.0]`).
///
/// Honors explicit `"confidence"` / `"confidence_score"` fields in `props_json` when present;
/// otherwise inspects `(edge_type, provenance)`.
pub fn classify_edge_confidence(
    edge_type: &str,
    provenance: &str,
    props_json: &str,
) -> (EdgeConfidence, f64) {
    let parsed: Option<Value> = if !props_json.trim().is_empty() && props_json != "{}" {
        serde_json::from_str(props_json).ok()
    } else {
        None
    };

    let explicit_score = parsed
        .as_ref()
        .and_then(|v| v.get("confidence_score"))
        .and_then(Value::as_f64)
        .filter(|s| s.is_finite())
        .map(|s| s.clamp(0.0, 1.0));

    if let Some(ref val) = parsed {
        if let Some(conf_str) = val.get("confidence").and_then(Value::as_str) {
            if conf_str.eq_ignore_ascii_case("EXTRACTED") {
                return (EdgeConfidence::Extracted, explicit_score.unwrap_or(0.95));
            }
            if conf_str.eq_ignore_ascii_case("INFERRED") {
                return (EdgeConfidence::Inferred, explicit_score.unwrap_or(0.70));
            }
        }
    }

    let eff_prov = if !provenance.trim().is_empty() {
        provenance.trim().to_ascii_lowercase()
    } else {
        extract_provenance_from_props(edge_type, props_json).to_ascii_lowercase()
    };

    if eff_prov.contains("heuristic")
        || eff_prov.contains("fuzzy")
        || eff_prov.contains("name_fallback")
        || eff_prov.contains("inferred")
        || eff_prov == "static_ast_unique"
    {
        return (EdgeConfidence::Inferred, explicit_score.unwrap_or(0.78));
    }

    match edge_type {
        "SEMANTICALLY_RELATED" => {
            let sim = parsed
                .as_ref()
                .and_then(|v| v.get("similarity"))
                .and_then(Value::as_f64)
                .filter(|s| s.is_finite())
                .map(|s| s.clamp(0.30, 0.90))
                .unwrap_or(0.65);
            (EdgeConfidence::Inferred, explicit_score.unwrap_or(sim))
        }
        "HTTP_CALLS" => (EdgeConfidence::Inferred, explicit_score.unwrap_or(0.75)),
        "READS_TABLE" | "WRITES" => (EdgeConfidence::Inferred, explicit_score.unwrap_or(0.72)),
        "MENTIONS" => (EdgeConfidence::Inferred, explicit_score.unwrap_or(0.68)),
        "CONTAINS" | "IMPORTS" | "SUPERSEDES" | "TESTS" => {
            (EdgeConfidence::Extracted, explicit_score.unwrap_or(1.0))
        }
        "CALLS" => {
            if eff_prov.starts_with("static_ast")
                || eff_prov.contains("observed")
                || eff_prov.contains("route_handler")
                || eff_prov.contains("ast_call")
            {
                (EdgeConfidence::Extracted, explicit_score.unwrap_or(0.96))
            } else {
                (EdgeConfidence::Inferred, explicit_score.unwrap_or(0.75))
            }
        }
        _ => {
            if eff_prov.starts_with("static_")
                || eff_prov.starts_with("ast_")
                || eff_prov.contains("observed")
            {
                (EdgeConfidence::Extracted, explicit_score.unwrap_or(0.95))
            } else {
                (EdgeConfidence::Inferred, explicit_score.unwrap_or(0.65))
            }
        }
    }
}

/// Returns `(confidence, score)` directly from `(edge_type, props_json)`.
pub fn classify_edge_props(edge_type: &str, props_json: &str) -> (EdgeConfidence, f64) {
    let prov = extract_provenance_from_props(edge_type, props_json);
    classify_edge_confidence(edge_type, &prov, props_json)
}
