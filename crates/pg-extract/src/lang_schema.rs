use crate::model::{
    base_file_and_module_nodes, extract_sql_refs_from_text, CoverageFault, ExtractContext,
    ExtractedNode, FileExtraction, LanguageExtractor,
};
use regex::Regex;
use std::sync::LazyLock;

pub struct SqlExtractor;
pub struct PrismaExtractor;

impl LanguageExtractor for SqlExtractor {
    fn language_id(&self) -> &'static str {
        "sql"
    }

    fn extensions(&self) -> &'static [&'static str] {
        &["sql"]
    }

    fn extract(&self, ctx: &ExtractContext<'_>, source: &str) -> FileExtraction {
        static RE_CREATE_TABLE: LazyLock<Regex> = LazyLock::new(|| {
            Regex::new(
                r"(?i)CREATE\s+(?:TEMP(?:ORARY)?\s+)?TABLE\s+(?:IF\s+NOT\s+EXISTS\s+)?(?:[`\x22\[]?[A-Za-z_][A-Za-z0-9_]*[`\x22\]]?\.)?[`\x22\[]?([A-Za-z_][A-Za-z0-9_]*)[`\x22\]]?",
            )
            .expect("valid regex")
        });

        let lines: Vec<&str> = source.lines().collect();
        let total_lines = lines.len().max(1) as i64;
        let mut extraction = FileExtraction {
            lang: "sql".to_string(),
            nodes: base_file_and_module_nodes(ctx, total_lines, "sql"),
            ..Default::default()
        };

        for (idx, line) in lines.iter().enumerate() {
            let ln = (idx + 1) as i64;
            if let Some(caps) = RE_CREATE_TABLE.captures(line) {
                let table_name = caps[1].to_string();
                let end_ln = find_stmt_end(&lines, idx);
                let qn = format!("table:{}", table_name.to_ascii_lowercase());
                extraction.nodes.push(ExtractedNode {
                    label: "Table".to_string(),
                    name: table_name.clone(),
                    qualified_name: qn,
                    file_path: ctx.rel_path.to_string(),
                    start_line: ln,
                    end_line: end_ln,
                    props_json: r#"{"dialect":"sql"}"#.to_string(),
                    doc_text: format!("TABLE {table_name}"),
                    is_exported: true,
                    signature: format!("table {table_name}"),
                    parent_qn: Some(ctx.module_qn.to_string()),
                    aliases: vec![table_name],
                });
            }
        }

        // Scan statements separated by `;` for READS_TABLE / WRITES
        let mut stmt_buf = String::new();
        let mut stmt_start = 1i64;
        for (idx, line) in lines.iter().enumerate() {
            let ln = (idx + 1) as i64;
            if stmt_buf.trim().is_empty() {
                stmt_start = ln;
            }
            stmt_buf.push_str(line);
            stmt_buf.push(' ');
            if line.contains(';') {
                extract_sql_refs_from_text(
                    ctx.module_qn,
                    &stmt_buf,
                    stmt_start,
                    "sql_dml",
                    &mut extraction.refs,
                );
                stmt_buf.clear();
            }
        }
        if !stmt_buf.trim().is_empty() {
            extract_sql_refs_from_text(
                ctx.module_qn,
                &stmt_buf,
                stmt_start,
                "sql_dml",
                &mut extraction.refs,
            );
        }

        let open_parens = source.matches('(').count();
        let close_parens = source.matches(')').count();
        if open_parens != close_parens {
            let has_tables = extraction.nodes.iter().any(|n| n.label == "Table");
            let detail = format!("unbalanced SQL parentheses ({open_parens} vs {close_parens})");
            extraction.fault = Some(if has_tables {
                CoverageFault::ParsePartial { detail }
            } else {
                CoverageFault::ParseUnusable { detail }
            });
        }

        extraction
    }
}

impl LanguageExtractor for PrismaExtractor {
    fn language_id(&self) -> &'static str {
        "prisma"
    }

    fn extensions(&self) -> &'static [&'static str] {
        &["prisma"]
    }

    fn extract(&self, ctx: &ExtractContext<'_>, source: &str) -> FileExtraction {
        static RE_MODEL: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(r"^\s*model\s+([A-Za-z_][A-Za-z0-9_]*)\s*\{").expect("valid"));
        static RE_ENUM: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(r"^\s*enum\s+([A-Za-z_][A-Za-z0-9_]*)\s*\{").expect("valid"));
        static RE_MAP: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(r#"@@map\s*\(\s*["']([^"']+)["']\s*\)"#).expect("valid"));

        let lines: Vec<&str> = source.lines().collect();
        let total_lines = lines.len().max(1) as i64;
        let mut extraction = FileExtraction {
            lang: "prisma".to_string(),
            nodes: base_file_and_module_nodes(ctx, total_lines, "prisma"),
            ..Default::default()
        };

        let mut i = 0usize;
        while i < lines.len() {
            let line = lines[i];
            let ln = (i + 1) as i64;
            if let Some(caps) = RE_MODEL.captures(line) {
                let model_name = caps[1].to_string();
                let mut end_idx = i;
                let mut depth = 0i32;
                let mut mapped_table: Option<String> = None;
                for (j, bline) in lines.iter().enumerate().skip(i) {
                    if let Some(mc) = RE_MAP.captures(bline) {
                        mapped_table = Some(mc[1].to_string());
                    }
                    depth += bline.matches('{').count() as i32;
                    depth -= bline.matches('}').count() as i32;
                    end_idx = j;
                    if depth <= 0 {
                        break;
                    }
                }
                let canonical_table = mapped_table
                    .clone()
                    .unwrap_or_else(|| model_name.to_ascii_lowercase());
                let qn = format!("table:{}", canonical_table.to_ascii_lowercase());
                let mut aliases = vec![model_name.clone()];
                if let Some(m) = mapped_table {
                    aliases.push(m);
                }
                extraction.nodes.push(ExtractedNode {
                    label: "Table".to_string(),
                    name: model_name.clone(),
                    qualified_name: qn,
                    file_path: ctx.rel_path.to_string(),
                    start_line: ln,
                    end_line: (end_idx + 1) as i64,
                    props_json: r#"{"dialect":"prisma"}"#.to_string(),
                    doc_text: format!("prisma model {model_name}"),
                    is_exported: true,
                    signature: format!("model {model_name}"),
                    parent_qn: Some(ctx.module_qn.to_string()),
                    aliases,
                });
                i = end_idx + 1;
                continue;
            } else if let Some(caps) = RE_ENUM.captures(line) {
                let enum_name = caps[1].to_string();
                let end_ln = find_brace_end(&lines, i);
                extraction.nodes.push(ExtractedNode {
                    label: "Class".to_string(),
                    name: enum_name.clone(),
                    qualified_name: format!("{}.{enum_name}", ctx.module_qn),
                    file_path: ctx.rel_path.to_string(),
                    start_line: ln,
                    end_line: end_ln,
                    props_json: r#"{"kind":"prisma_enum"}"#.to_string(),
                    doc_text: format!("enum {enum_name}"),
                    is_exported: true,
                    signature: format!("enum {enum_name}"),
                    parent_qn: Some(ctx.module_qn.to_string()),
                    aliases: Vec::new(),
                });
            }
            i += 1;
        }

        let open_braces = source.matches('{').count();
        let close_braces = source.matches('}').count();
        if open_braces != close_braces {
            let has_models = extraction.nodes.iter().any(|n| n.label == "Table");
            let detail = format!("unbalanced Prisma braces ({open_braces} vs {close_braces})");
            extraction.fault = Some(if has_models {
                CoverageFault::ParsePartial { detail }
            } else {
                CoverageFault::ParseUnusable { detail }
            });
        }

        extraction
    }
}

fn find_stmt_end(lines: &[&str], start_idx: usize) -> i64 {
    for (idx, line) in lines.iter().enumerate().skip(start_idx) {
        if line.contains(';') {
            return (idx + 1) as i64;
        }
    }
    (start_idx + 1) as i64
}

fn find_brace_end(lines: &[&str], start_idx: usize) -> i64 {
    let mut depth = 0i32;
    for (idx, line) in lines.iter().enumerate().skip(start_idx) {
        depth += line.matches('{').count() as i32;
        depth -= line.matches('}').count() as i32;
        if depth <= 0 {
            return (idx + 1) as i64;
        }
    }
    (start_idx + 1) as i64
}
