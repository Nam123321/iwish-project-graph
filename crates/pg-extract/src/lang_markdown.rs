use crate::model::{
    file_basename, slugify, ExtractContext, ExtractedNode, FileExtraction, LanguageExtractor,
    RefKind, UnresolvedRef,
};
use pg_core::redact_secrets_and_paths;
use regex::Regex;
use std::collections::HashMap;
use std::sync::LazyLock;

pub struct MarkdownExtractor;

impl LanguageExtractor for MarkdownExtractor {
    fn language_id(&self) -> &'static str {
        "markdown"
    }

    fn extensions(&self) -> &'static [&'static str] {
        &["md", "mdx"]
    }

    fn extract(&self, ctx: &ExtractContext<'_>, source: &str) -> FileExtraction {
        static RE_HEADING: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(r"^(#{1,6})\s+(.+?)\s*$").expect("valid regex"));
        static RE_CODE_SPAN: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(r"`([^`\n]{2,160})`").expect("valid regex"));
        static RE_MD_LINK: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(r"\[[^\]]+\]\(([^)\s]+)\)").expect("valid regex"));
        static RE_SUPERSEDES: LazyLock<Regex> = LazyLock::new(|| {
            Regex::new(
                r"(?i)\b(?:supersedes|replaces)\b\s*[:\-]?\s*(?:\[([^\]]+)\]\(([^)]+)\)|([A-Za-z0-9_.\-/]+))",
            )
            .expect("valid regex")
        });
        static RE_ADR_ID: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(r"(?i)\b(ADR-\d{1,5})\b").expect("valid regex"));
        static RE_STATUS_LINE: LazyLock<Regex> = LazyLock::new(|| {
            Regex::new(r"(?im)^(?:\*\*status\*\*\s*:|status\s*:)\s*(.+)$").expect("valid regex")
        });

        let lines: Vec<&str> = source.lines().collect();
        let total_lines = lines.len().max(1) as i64;
        let mut extraction = FileExtraction {
            lang: "markdown".to_string(),
            nodes: vec![ExtractedNode {
                label: "File".to_string(),
                name: file_basename(ctx.rel_path).to_string(),
                qualified_name: ctx.rel_path.to_string(),
                file_path: ctx.rel_path.to_string(),
                start_line: 1,
                end_line: total_lines,
                props_json: r#"{"lang":"markdown"}"#.to_string(),
                doc_text: String::new(),
                is_exported: false,
                signature: String::new(),
                parent_qn: None,
                aliases: Vec::new(),
            }],
            ..Default::default()
        };

        // Parse optional YAML frontmatter (`--- ... ---`)
        let (frontmatter, body_start_idx) = parse_frontmatter(&lines);
        let mut adr_status = frontmatter.get("status").cloned().unwrap_or_default();
        if adr_status.is_empty() {
            if let Some(caps) = RE_STATUS_LINE.captures(source) {
                adr_status = caps[1].trim().to_string();
            }
        }

        // First pass over headings to detect sections and Nygard/MADR markers
        let mut in_fence = false;
        let mut headings: Vec<(usize, usize, String)> = Vec::new();
        for (idx, line) in lines.iter().enumerate().skip(body_start_idx) {
            let trimmed = line.trim_start();
            if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
                in_fence = !in_fence;
                continue;
            }
            if in_fence {
                continue;
            }
            if let Some(caps) = RE_HEADING.captures(line) {
                headings.push((idx, caps[1].len(), caps[2].trim().to_string()));
            }
        }

        let lower_path = ctx.rel_path.to_ascii_lowercase();
        let base_lower = file_basename(&lower_path);
        let has_adr_path = lower_path.contains("/adr/")
            || lower_path.starts_with("adr/")
            || lower_path.contains("/adrs/")
            || lower_path.starts_with("adrs/")
            || lower_path.contains("/decisions/")
            || lower_path.starts_with("decisions/")
            || base_lower.starts_with("adr-")
            || base_lower.starts_with("adr_");
        let has_nygard_headings = {
            let titles: Vec<String> = headings.iter().map(|h| h.2.to_ascii_lowercase()).collect();
            titles.iter().any(|t| t == "decision" || t.starts_with("decision "))
                && titles.iter().any(|t| t == "status" || t == "context")
        };
        let has_frontmatter_adr = frontmatter
            .get("type")
            .is_some_and(|v| v.eq_ignore_ascii_case("adr"))
            || frontmatter.contains_key("adr_id");

        let is_adr = has_adr_path || has_nygard_headings || has_frontmatter_adr;
        let mut root_container_qn = ctx.rel_path.to_string();

        if is_adr {
            let title = headings
                .first()
                .map(|h| h.2.clone())
                .unwrap_or_else(|| file_basename(ctx.rel_path).to_string());
            let adr_qn = format!("adr:{}", ctx.rel_path);
            let mut aliases = vec![
                ctx.rel_path.to_string(),
                file_basename(ctx.rel_path).to_string(),
            ];
            let stem = file_basename(ctx.rel_path)
                .rsplit_once('.')
                .map(|(s, _)| s)
                .unwrap_or_else(|| file_basename(ctx.rel_path));
            aliases.push(stem.to_string());
            if let Some(id_val) = frontmatter.get("id") {
                aliases.push(id_val.clone());
            }
            for caps in RE_ADR_ID.captures_iter(&title) {
                aliases.push(caps[1].to_ascii_uppercase());
            }
            for caps in RE_ADR_ID.captures_iter(ctx.rel_path) {
                aliases.push(caps[1].to_ascii_uppercase());
            }
            if let Some(num_prefix) = stem.split('-').next() {
                if !num_prefix.is_empty() && num_prefix.chars().all(|c| c.is_ascii_digit()) {
                    aliases.push(num_prefix.to_string());
                    aliases.push(format!("ADR-{num_prefix}"));
                }
            }
            aliases.sort();
            aliases.dedup();

            let safe_status = adr_status.replace('"', "'");
            extraction.nodes.push(ExtractedNode {
                label: "ADR".to_string(),
                name: title.clone(),
                qualified_name: adr_qn.clone(),
                file_path: ctx.rel_path.to_string(),
                start_line: 1,
                end_line: total_lines,
                props_json: format!(r#"{{"status":"{safe_status}"}}"#),
                doc_text: redact_secrets_and_paths(&format!("{title} {adr_status}")),
                is_exported: true,
                signature: format!("ADR {title}"),
                parent_qn: Some(ctx.rel_path.to_string()),
                aliases,
            });
            root_container_qn = adr_qn.clone();

            // Check frontmatter supersedes
            if let Some(sup_raw) = frontmatter.get("supersedes") {
                for tok in sup_raw
                    .trim_matches(|c| c == '[' || c == ']')
                    .split(',')
                {
                    let clean = tok.trim().trim_matches(|c| c == '"' || c == '\'');
                    if !clean.is_empty() {
                        extraction.refs.push(UnresolvedRef {
                            source_qn: adr_qn.clone(),
                            kind: RefKind::Supersedes {
                                target_adr_hint: clean.to_string(),
                            },
                            line: 1,
                            provenance: "adr_frontmatter".to_string(),
                        });
                    }
                }
            }
        }

        // Build Section nodes and MENTIONS/SUPERSEDES refs per section
        let mut slug_counts: HashMap<String, usize> = HashMap::new();
        let mut section_ranges: Vec<(String, usize, usize)> = Vec::new();

        for i in 0..headings.len() {
            let (start_idx, level, ref title) = headings[i];
            let mut end_idx = lines.len().saturating_sub(1);
            for &(next_idx, next_level, _) in headings.iter().skip(i + 1) {
                if next_level <= level {
                    end_idx = next_idx.saturating_sub(1);
                    break;
                }
            }
            let base_slug = slugify(title);
            let count = slug_counts.entry(base_slug.clone()).or_insert(0);
            *count += 1;
            let unique_slug = if *count == 1 {
                base_slug
            } else {
                format!("{base_slug}-{count}")
            };
            let sec_qn = format!("{}#{unique_slug}", ctx.rel_path);
            let body_slice = lines[start_idx..=end_idx.min(lines.len().saturating_sub(1))].join("\n");
            let doc_text = redact_secrets_and_paths(&body_slice);

            extraction.nodes.push(ExtractedNode {
                label: "Section".to_string(),
                name: title.clone(),
                qualified_name: sec_qn.clone(),
                file_path: ctx.rel_path.to_string(),
                start_line: (start_idx + 1) as i64,
                end_line: (end_idx + 1).max(start_idx + 1) as i64,
                props_json: format!(r#"{{"level":{level}}}"#),
                doc_text,
                is_exported: false,
                signature: format!("h{level} {title}"),
                parent_qn: Some(root_container_qn.clone()),
                aliases: vec![unique_slug, title.clone()],
            });
            section_ranges.push((sec_qn, start_idx, end_idx));
        }

        // Scan lines for MENTIONS (code spans & links) and ADR SUPERSEDES
        in_fence = false;
        for (idx, line) in lines.iter().enumerate().skip(body_start_idx) {
            let trimmed = line.trim_start();
            if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
                in_fence = !in_fence;
                continue;
            }
            if in_fence {
                continue;
            }
            let ln = (idx + 1) as i64;
            let active_source = section_ranges
                .iter()
                .rev()
                .find(|(_, s, e)| idx >= *s && idx <= *e)
                .map(|(qn, _, _)| qn.as_str())
                .unwrap_or(&root_container_qn)
                .to_string();

            if is_adr {
                for caps in RE_SUPERSEDES.captures_iter(line) {
                    let hint = caps
                        .get(2)
                        .or_else(|| caps.get(1))
                        .or_else(|| caps.get(3))
                        .map(|m| m.as_str().trim().to_string())
                        .unwrap_or_default();
                    if !hint.is_empty() {
                        extraction.refs.push(UnresolvedRef {
                            source_qn: root_container_qn.clone(),
                            kind: RefKind::Supersedes {
                                target_adr_hint: hint,
                            },
                            line: ln,
                            provenance: "adr_metadata".to_string(),
                        });
                    }
                }
            }

            for caps in RE_CODE_SPAN.captures_iter(line) {
                let span_text = caps[1].trim();
                if !span_text.contains(' ') {
                    extraction.refs.push(UnresolvedRef {
                        source_qn: active_source.clone(),
                        kind: RefKind::Mentions {
                            target_hint: span_text.to_string(),
                        },
                        line: ln,
                        provenance: "markdown_code_span".to_string(),
                    });
                }
            }

            for caps in RE_MD_LINK.captures_iter(line) {
                let link_target = caps[1].trim();
                if !link_target.starts_with("http://") && !link_target.starts_with("https://") {
                    extraction.refs.push(UnresolvedRef {
                        source_qn: active_source.clone(),
                        kind: RefKind::Mentions {
                            target_hint: link_target.to_string(),
                        },
                        line: ln,
                        provenance: "markdown_link".to_string(),
                    });
                }
            }
        }

        extraction
    }
}

fn parse_frontmatter(lines: &[&str]) -> (HashMap<String, String>, usize) {
    let mut map = HashMap::new();
    if lines.first().map(|l| l.trim()) != Some("---") {
        return (map, 0);
    }
    for (idx, line) in lines.iter().enumerate().skip(1) {
        if line.trim() == "---" {
            return (map, idx + 1);
        }
        if let Some((k, v)) = line.split_once(':') {
            let key = k.trim().to_ascii_lowercase();
            let val = v.trim().trim_matches(|c| c == '"' || c == '\'').to_string();
            if !key.is_empty() && !val.is_empty() {
                map.insert(key, val);
            }
        }
    }
    (HashMap::new(), 0)
}
