use crate::model::ExtractedNode;
use crate::ExtractError;
use pg_core::AnnotationRule;
use pg_store::AnnotationInput;
use regex::Regex;

/// Compiled config-driven annotation rule (`ProjectGraphConfig.annotations`).
pub struct CompiledAnnotationRule {
    pub namespace: String,
    pub regex: Regex,
}

pub fn compile_annotation_rules(
    rules: &[AnnotationRule],
) -> Result<Vec<CompiledAnnotationRule>, ExtractError> {
    let mut compiled = Vec::with_capacity(rules.len());
    for rule in rules {
        let regex = Regex::new(&rule.regex).map_err(|e| {
            ExtractError::Config(format!(
                "invalid annotation regex for namespace '{}': {e}",
                rule.namespace
            ))
        })?;
        compiled.push(CompiledAnnotationRule {
            namespace: rule.namespace.clone(),
            regex,
        });
    }
    Ok(compiled)
}

/// Scans `source` for all configured annotation rules and binds each match to its enclosing
/// (or immediately following) symbol `qualified_name`.
pub fn extract_annotations(
    rel_path: &str,
    source: &str,
    nodes: &[ExtractedNode],
    rules: &[CompiledAnnotationRule],
) -> Vec<AnnotationInput> {
    if rules.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::new();
    for (idx, line) in source.lines().enumerate() {
        let ln = (idx + 1) as i64;
        for rule in rules {
            for caps in rule.regex.captures_iter(line) {
                let key = caps
                    .get(1)
                    .or_else(|| caps.get(0))
                    .map(|m| m.as_str().trim().to_string())
                    .unwrap_or_default();
                if key.is_empty() {
                    continue;
                }
                let target_qn = find_target_qn(ln, nodes);
                out.push(AnnotationInput {
                    namespace: rule.namespace.clone(),
                    key,
                    file_path: rel_path.to_string(),
                    line: ln,
                    target_qn,
                });
            }
        }
    }
    out
}

fn find_target_qn(line: i64, nodes: &[ExtractedNode]) -> Option<String> {
    // 1. Prefer the narrowest non-File/non-Module symbol enclosing `line`.
    let enclosing = nodes
        .iter()
        .filter(|n| {
            !matches!(n.label.as_str(), "File" | "Module")
                && n.start_line <= line
                && line <= n.end_line
        })
        .min_by_key(|n| (n.end_line - n.start_line, priority_rank(&n.label)));

    if let Some(node) = enclosing {
        return Some(node.qualified_name.clone());
    }

    // 2. Check if annotation is a doc-comment/attribute immediately above a symbol (within 3 lines).
    let following = nodes
        .iter()
        .filter(|n| {
            !matches!(n.label.as_str(), "File" | "Module")
                && n.start_line > line
                && n.start_line <= line + 3
        })
        .min_by_key(|n| (priority_rank(&n.label), n.start_line - line));

    if let Some(node) = following {
        return Some(node.qualified_name.clone());
    }

    // 3. Fall back to Module or File node.
    nodes
        .iter()
        .find(|n| n.label == "Module")
        .or_else(|| nodes.iter().find(|n| n.label == "File"))
        .map(|n| n.qualified_name.clone())
}

fn priority_rank(label: &str) -> u8 {
    match label {
        "Method" | "Function" => 0,
        "Class" | "Route" | "Table" => 1,
        "Section" | "ADR" => 2,
        "Variable" | "EnvVar" => 3,
        _ => 4,
    }
}
