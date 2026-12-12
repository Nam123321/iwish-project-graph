use pg_store::SurfaceDef;
use std::collections::HashSet;

/// Canonical language/format extraction contract implemented by every static extractor.
pub trait LanguageExtractor: Send + Sync {
    /// Canonical lowercase language identifier (e.g. `"typescript"`, `"rust"`, `"python"`).
    fn language_id(&self) -> &'static str;

    /// Lowercase file extensions handled by this extractor (without leading dots).
    fn extensions(&self) -> &'static [&'static str];

    /// Extracts symbols, tiered variables, tables, routes, sections, ADRs, and unresolved references.
    /// Must NEVER panic on syntax errors; report faults via `FileExtraction.fault`.
    fn extract(&self, ctx: &ExtractContext<'_>, source: &str) -> FileExtraction;
}

/// Per-file extraction context containing strictly repo-relative POSIX identifiers.
#[derive(Debug, Clone)]
pub struct ExtractContext<'a> {
    pub rel_path: &'a str,
    pub ext: &'a str,
    pub module_qn: &'a str,
    pub include_local_variables: bool,
}

/// Non-fatal or unusable parse diagnostic recorded into `index_coverage`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CoverageFault {
    ParsePartial { detail: String },
    ParseUnusable { detail: String },
}

impl CoverageFault {
    pub fn kind(&self) -> &'static str {
        match self {
            Self::ParsePartial { .. } => "parse_partial",
            Self::ParseUnusable { .. } => "parse_unusable",
        }
    }

    pub fn detail(&self) -> &str {
        match self {
            Self::ParsePartial { detail } | Self::ParseUnusable { detail } => detail.as_str(),
        }
    }
}

/// Extracted graph node prior to persistence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtractedNode {
    pub label: String,
    pub name: String,
    pub qualified_name: String,
    pub file_path: String,
    pub start_line: i64,
    pub end_line: i64,
    pub props_json: String,
    pub doc_text: String,
    pub is_exported: bool,
    pub signature: String,
    /// Optional parent symbol QN for intra-file `CONTAINS` edges.
    pub parent_qn: Option<String>,
    /// Optional lookup aliases (e.g. Prisma model name vs `@@map` table name, or ADR short id).
    pub aliases: Vec<String>,
}

/// Extracted import binding supporting `#768` per-symbol `local_name` edge deduplication.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportSpec {
    pub source_qn: String,
    pub module_specifier: String,
    pub imported_symbol: Option<String>,
    pub local_name: String,
    pub line: i64,
}

/// Unresolved cross-file or intra-file relationship resolved during Pass 2.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RefKind {
    Calls {
        callee_expr: String,
    },
    HttpCalls {
        method: Option<String>,
        url_path: String,
    },
    ReadsTable {
        table_name: String,
    },
    WritesTable {
        table_name: String,
    },
    Mentions {
        target_hint: String,
    },
    Supersedes {
        target_adr_hint: String,
    },
    RouteHandler {
        route_qn: String,
        handler_hint: String,
    },
}

/// Unresolved reference emitted in Pass 1 and resolved in Pass 2.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnresolvedRef {
    pub source_qn: String,
    pub kind: RefKind,
    pub line: i64,
    pub provenance: String,
}

/// Complete single-file Pass-1 extraction output.
#[derive(Debug, Clone, Default)]
pub struct FileExtraction {
    pub lang: String,
    pub nodes: Vec<ExtractedNode>,
    pub imports: Vec<ImportSpec>,
    pub refs: Vec<UnresolvedRef>,
    pub py_namespace_exports: Option<Vec<String>>,
    pub fault: Option<CoverageFault>,
    pub test_symbols: HashSet<String>,
}

impl FileExtraction {
    /// Collects canonical `lsp_surface` exported definitions for `LspSurfacePayload` (`v: 2`).
    pub fn to_surface_defs(&self) -> (Vec<SurfaceDef>, Vec<SurfaceDef>) {
        let mut lsp = Vec::new();
        let mut reg = Vec::new();
        for node in &self.nodes {
            if matches!(node.label.as_str(), "Route" | "Table" | "ADR") {
                reg.push(SurfaceDef {
                    name: node.name.clone(),
                    qualified_name: node.qualified_name.clone(),
                    label: node.label.clone(),
                    signature: node.signature.clone(),
                });
            } else if node.is_exported
                && matches!(
                    node.label.as_str(),
                    "Function" | "Method" | "Class" | "Variable"
                )
            {
                lsp.push(SurfaceDef {
                    name: node.name.clone(),
                    qualified_name: node.qualified_name.clone(),
                    label: node.label.clone(),
                    signature: node.signature.clone(),
                });
            }
        }
        (lsp, reg)
    }
}

/// Fast 1-based line-number index over byte offsets.
#[derive(Debug, Clone)]
pub struct LineIndex {
    line_starts: Vec<usize>,
}

impl LineIndex {
    pub fn new(source: &str) -> Self {
        let mut line_starts = vec![0];
        for (idx, b) in source.bytes().enumerate() {
            if b == b'\n' {
                line_starts.push(idx + 1);
            }
        }
        Self { line_starts }
    }

    pub fn line_at_offset(&self, offset: usize) -> i64 {
        match self.line_starts.binary_search(&offset) {
            Ok(idx) => (idx + 1) as i64,
            Err(idx) => idx.max(1) as i64,
        }
    }
}

/// Converts a repo-relative POSIX path into a dotted canonical module QN (`src/api/routes.py` -> `src.api.routes`).
pub fn module_qn_from_rel_path(rel_path: &str) -> String {
    let trimmed = rel_path.trim_start_matches("./");
    let without_ext = match trimmed.rsplit_once('.') {
        Some((stem, ext)) if !stem.is_empty() && !ext.contains('/') => stem,
        _ => trimmed,
    };
    without_ext.replace(['/', '\\'], ".")
}

/// Returns the filename component of a repo-relative POSIX path.
pub fn file_basename(rel_path: &str) -> &str {
    rel_path.rsplit('/').next().unwrap_or(rel_path)
}

/// Creates a lowercase URL-style slug for Markdown headings.
pub fn slugify(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut prev_dash = false;
    for ch in text.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            prev_dash = false;
        } else if (ch.is_whitespace() || ch == '-' || ch == '_') && !prev_dash && !out.is_empty() {
            out.push('-');
            prev_dash = true;
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    if out.is_empty() {
        "section".to_string()
    } else {
        out
    }
}

/// Normalizes an HTTP URL path (strips scheme/host and query params, ensures leading `/`).
pub fn normalize_url_path(raw: &str) -> Option<String> {
    let trimmed = raw.trim().trim_matches(|c| c == '"' || c == '\'' || c == '`');
    if trimmed.is_empty() {
        return None;
    }
    let path_part = if let Some(rest) = trimmed
        .strip_prefix("http://")
        .or_else(|| trimmed.strip_prefix("https://"))
    {
        match rest.find('/') {
            Some(idx) => &rest[idx..],
            None => "/",
        }
    } else {
        trimmed
    };
    let no_query = path_part.split(['?', '#']).next().unwrap_or(path_part);
    if !no_query.starts_with('/') {
        return None;
    }
    let cleaned = if no_query.len() > 1 {
        no_query.trim_end_matches('/')
    } else {
        no_query
    };
    Some(cleaned.to_string())
}

/// Checks if a path looks like a test file by standard multi-language conventions.
pub fn is_test_file_path(rel_path: &str) -> bool {
    let lower = rel_path.to_ascii_lowercase();
    lower.contains("/tests/")
        || lower.starts_with("tests/")
        || lower.contains("/__tests__/")
        || lower.starts_with("__tests__/")
        || lower.contains(".test.")
        || lower.contains(".spec.")
        || lower.ends_with("_test.go")
        || lower.ends_with("_test.rs")
        || lower.ends_with("_test.py")
        || file_basename(&lower).starts_with("test_")
}

/// Scans an arbitrary SQL snippet inside source code for `READS_TABLE` and `WRITES` table references.
pub fn extract_sql_refs_from_text(
    source_qn: &str,
    text: &str,
    line: i64,
    provenance: &str,
    out: &mut Vec<UnresolvedRef>,
) {
    use regex::Regex;
    use std::sync::LazyLock;

    static RE_READ: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)\b(?:FROM|JOIN)\s+[`\x22\[]?([A-Za-z_][A-Za-z0-9_]*)[`\x22\]]?")
            .expect("valid regex")
    });
    static RE_WRITE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"(?i)\b(?:INSERT\s+INTO|UPDATE|DELETE\s+FROM)\s+[`\x22\[]?([A-Za-z_][A-Za-z0-9_]*)[`\x22\]]?",
        )
        .expect("valid regex")
    });

    let upper = text.to_ascii_uppercase();
    let looks_like_sql = upper.contains("SELECT ")
        || upper.contains("INSERT ")
        || upper.contains("UPDATE ")
        || upper.contains("DELETE ");
    if !looks_like_sql {
        return;
    }

    for cap in RE_WRITE.captures_iter(text) {
        if let Some(m) = cap.get(1) {
            out.push(UnresolvedRef {
                source_qn: source_qn.to_string(),
                kind: RefKind::WritesTable {
                    table_name: m.as_str().to_string(),
                },
                line,
                provenance: provenance.to_string(),
            });
        }
    }
    if upper.contains("SELECT ") {
        for cap in RE_READ.captures_iter(text) {
            if let Some(m) = cap.get(1) {
                let tbl = m.as_str();
                // Skip SQL keywords false-positives like SELECT ... FROM (subquery)
                if matches!(
                    tbl.to_ascii_uppercase().as_str(),
                    "SELECT" | "WHERE" | "SET" | "VALUES" | "DUAL"
                ) {
                    continue;
                }
                out.push(UnresolvedRef {
                    source_qn: source_qn.to_string(),
                    kind: RefKind::ReadsTable {
                        table_name: tbl.to_string(),
                    },
                    line,
                    provenance: provenance.to_string(),
                });
            }
        }
    }
}

/// Creates a standard `File` + `Module` pair at the start of extraction.
pub fn base_file_and_module_nodes(
    ctx: &ExtractContext<'_>,
    total_lines: i64,
    lang: &str,
) -> Vec<ExtractedNode> {
    let base = file_basename(ctx.rel_path).to_string();
    let mod_name = ctx
        .module_qn
        .rsplit('.')
        .next()
        .unwrap_or(&base)
        .to_string();
    vec![
        ExtractedNode {
            label: "File".to_string(),
            name: base,
            qualified_name: ctx.rel_path.to_string(),
            file_path: ctx.rel_path.to_string(),
            start_line: 1,
            end_line: total_lines.max(1),
            props_json: format!(r#"{{"lang":"{lang}"}}"#),
            doc_text: String::new(),
            is_exported: false,
            signature: String::new(),
            parent_qn: None,
            aliases: Vec::new(),
        },
        ExtractedNode {
            label: "Module".to_string(),
            name: mod_name,
            qualified_name: ctx.module_qn.to_string(),
            file_path: ctx.rel_path.to_string(),
            start_line: 1,
            end_line: total_lines.max(1),
            props_json: format!(r#"{{"lang":"{lang}"}}"#),
            doc_text: String::new(),
            is_exported: true,
            signature: format!("module {}", ctx.module_qn),
            parent_qn: Some(ctx.rel_path.to_string()),
            aliases: Vec::new(),
        },
    ]
}
