use crate::model::{
    base_file_and_module_nodes, extract_sql_refs_from_text, is_test_file_path, normalize_url_path,
    CoverageFault, ExtractContext, ExtractedNode, FileExtraction, ImportSpec, LanguageExtractor,
    RefKind, UnresolvedRef,
};
use regex::Regex;
use std::collections::HashSet;
use std::sync::LazyLock;

pub struct GoExtractor;
pub struct JavaExtractor;
pub struct CppExtractor;
pub struct YamlExtractor;
pub struct TomlExtractor;
pub struct JsonExtractor;
pub struct ShellExtractor;

impl LanguageExtractor for GoExtractor {
    fn language_id(&self) -> &'static str {
        "go"
    }

    fn extensions(&self) -> &'static [&'static str] {
        &["go"]
    }

    fn extract(&self, ctx: &ExtractContext<'_>, source: &str) -> FileExtraction {
        static RE_METHOD: LazyLock<Regex> = LazyLock::new(|| {
            Regex::new(r"^\s*func\s*\([^)]+\)\s*([A-Za-z_][A-Za-z0-9_]*)\s*\(([^)]*)\)")
                .expect("valid")
        });
        static RE_FUNC: LazyLock<Regex> = LazyLock::new(|| {
            Regex::new(r"^\s*func\s+([A-Za-z_][A-Za-z0-9_]*)\s*\(([^)]*)\)").expect("valid")
        });
        static RE_TYPE: LazyLock<Regex> = LazyLock::new(|| {
            Regex::new(r"^\s*type\s+([A-Za-z_][A-Za-z0-9_]*)\s+(?:struct|interface)\b")
                .expect("valid")
        });
        static RE_IMPORT_ONE: LazyLock<Regex> = LazyLock::new(|| {
            Regex::new(r#"^\s*(?:import\s+)?(?:([A-Za-z_][A-Za-z0-9_]*)\s+)?["']([^"']+)["']"#)
                .expect("valid")
        });
        static RE_CONST_VAR: LazyLock<Regex> = LazyLock::new(|| {
            Regex::new(r"^\s*(?:const|var)\s+([A-Za-z_][A-Za-z0-9_]*)\b").expect("valid")
        });
        static RE_ENV: LazyLock<Regex> = LazyLock::new(|| {
            Regex::new(r#"os\.(?:Getenv|LookupEnv)\s*\(\s*["']([A-Za-z_][A-Za-z0-9_]*)["']"#)
                .expect("valid")
        });
        static RE_ROUTE: LazyLock<Regex> = LazyLock::new(|| {
            Regex::new(r#"\.(?:HandleFunc|GET|POST|PUT|DELETE|PATCH)\s*\(\s*["']([^"']+)["']\s*,\s*([A-Za-z_][A-Za-z0-9_.]*)"#).expect("valid")
        });
        static RE_CALL: LazyLock<Regex> = LazyLock::new(|| {
            Regex::new(r"\b([A-Za-z_][A-Za-z0-9_]*(?:\.[A-Za-z_][A-Za-z0-9_]*)*)\s*\(")
                .expect("valid")
        });

        let lines: Vec<&str> = source.lines().collect();
        let total_lines = lines.len().max(1) as i64;
        let mut extraction = FileExtraction {
            lang: "go".to_string(),
            nodes: base_file_and_module_nodes(ctx, total_lines, "go"),
            ..Default::default()
        };
        let mut in_import_block = false;
        let mut brace_depth = 0i32;
        let mut active_scope = ctx.module_qn.to_string();
        let mut seen_env = HashSet::new();

        for (idx, line) in lines.iter().enumerate() {
            let ln = (idx + 1) as i64;
            let trimmed = line.trim();
            if trimmed.starts_with("//") || trimmed.is_empty() {
                continue;
            }
            if trimmed.starts_with("import (") {
                in_import_block = true;
                continue;
            }
            if in_import_block {
                if trimmed == ")" {
                    in_import_block = false;
                    continue;
                }
                if let Some(caps) = RE_IMPORT_ONE.captures(line) {
                    let pkg = caps[2].to_string();
                    let local = caps
                        .get(1)
                        .map(|m| m.as_str().to_string())
                        .unwrap_or_else(|| pkg.rsplit('/').next().unwrap_or(&pkg).to_string());
                    extraction.imports.push(ImportSpec {
                        source_qn: ctx.module_qn.to_string(),
                        module_specifier: pkg,
                        imported_symbol: None,
                        local_name: local,
                        line: ln,
                    });
                }
                continue;
            }
            if trimmed.starts_with("import ") {
                if let Some(caps) = RE_IMPORT_ONE.captures(line) {
                    let pkg = caps[2].to_string();
                    let local = caps
                        .get(1)
                        .map(|m| m.as_str().to_string())
                        .unwrap_or_else(|| pkg.rsplit('/').next().unwrap_or(&pkg).to_string());
                    extraction.imports.push(ImportSpec {
                        source_qn: ctx.module_qn.to_string(),
                        module_specifier: pkg,
                        imported_symbol: None,
                        local_name: local,
                        line: ln,
                    });
                }
            }

            if let Some(caps) = RE_TYPE.captures(line) {
                let name = caps[1].to_string();
                let is_exported = name.chars().next().is_some_and(|c| c.is_ascii_uppercase());
                extraction.nodes.push(ExtractedNode {
                    label: "Class".to_string(),
                    name: name.clone(),
                    qualified_name: format!("{}.{name}", ctx.module_qn),
                    file_path: ctx.rel_path.to_string(),
                    start_line: ln,
                    end_line: find_brace_end_line(&lines, idx),
                    props_json: "{}".to_string(),
                    doc_text: format!("type {name}"),
                    is_exported,
                    signature: format!("type {name}"),
                    parent_qn: Some(ctx.module_qn.to_string()),
                    aliases: Vec::new(),
                });
            } else if let Some(caps) = RE_METHOD.captures(line) {
                let name = caps[1].to_string();
                let is_exported = name.chars().next().is_some_and(|c| c.is_ascii_uppercase());
                let qn = format!("{}.{name}", ctx.module_qn);
                let end_ln = find_brace_end_line(&lines, idx);
                extraction.nodes.push(ExtractedNode {
                    label: "Method".to_string(),
                    name: name.clone(),
                    qualified_name: qn.clone(),
                    file_path: ctx.rel_path.to_string(),
                    start_line: ln,
                    end_line: end_ln,
                    props_json: "{}".to_string(),
                    doc_text: format!("func {name}"),
                    is_exported,
                    signature: format!("func {name}({})", caps[2].trim()),
                    parent_qn: Some(ctx.module_qn.to_string()),
                    aliases: Vec::new(),
                });
                active_scope = qn;
            } else if let Some(caps) = RE_FUNC.captures(line) {
                let name = caps[1].to_string();
                let is_exported = name.chars().next().is_some_and(|c| c.is_ascii_uppercase());
                let qn = format!("{}.{name}", ctx.module_qn);
                let end_ln = find_brace_end_line(&lines, idx);
                if name.starts_with("Test") || is_test_file_path(ctx.rel_path) {
                    extraction.test_symbols.insert(qn.clone());
                }
                extraction.nodes.push(ExtractedNode {
                    label: "Function".to_string(),
                    name: name.clone(),
                    qualified_name: qn.clone(),
                    file_path: ctx.rel_path.to_string(),
                    start_line: ln,
                    end_line: end_ln,
                    props_json: "{}".to_string(),
                    doc_text: format!("func {name}"),
                    is_exported,
                    signature: format!("func {name}({})", caps[2].trim()),
                    parent_qn: Some(ctx.module_qn.to_string()),
                    aliases: Vec::new(),
                });
                active_scope = qn;
            } else if brace_depth == 0 {
                if let Some(caps) = RE_CONST_VAR.captures(line) {
                    let name = caps[1].to_string();
                    let is_exported = name.chars().next().is_some_and(|c| c.is_ascii_uppercase());
                    extraction.nodes.push(ExtractedNode {
                        label: "Variable".to_string(),
                        name: name.clone(),
                        qualified_name: format!("{}.{name}", ctx.module_qn),
                        file_path: ctx.rel_path.to_string(),
                        start_line: ln,
                        end_line: ln,
                        props_json: r#"{"tier":"module"}"#.to_string(),
                        doc_text: format!("var {name}"),
                        is_exported,
                        signature: format!("var {name}"),
                        parent_qn: Some(ctx.module_qn.to_string()),
                        aliases: Vec::new(),
                    });
                }
            }

            for caps in RE_ENV.captures_iter(line) {
                let key = caps[1].to_string();
                let env_qn = format!("env:{key}");
                if seen_env.insert(env_qn.clone()) {
                    extraction.nodes.push(ExtractedNode {
                        label: "EnvVar".to_string(),
                        name: key.clone(),
                        qualified_name: env_qn.clone(),
                        file_path: ctx.rel_path.to_string(),
                        start_line: ln,
                        end_line: ln,
                        props_json: r#"{"source":"os.Getenv"}"#.to_string(),
                        doc_text: format!("ENV {key}"),
                        is_exported: false,
                        signature: format!("env {key}"),
                        parent_qn: Some(ctx.rel_path.to_string()),
                        aliases: Vec::new(),
                    });
                }
                extraction.refs.push(UnresolvedRef {
                    source_qn: active_scope.clone(),
                    kind: RefKind::Mentions { target_hint: env_qn },
                    line: ln,
                    provenance: "env_access".to_string(),
                });
            }

            for caps in RE_ROUTE.captures_iter(line) {
                if let Some(url) = normalize_url_path(&caps[1]) {
                    let route_qn = format!("route:ANY:{url}");
                    extraction.nodes.push(ExtractedNode {
                        label: "Route".to_string(),
                        name: format!("ANY {url}"),
                        qualified_name: route_qn.clone(),
                        file_path: ctx.rel_path.to_string(),
                        start_line: ln,
                        end_line: ln,
                        props_json: format!(r#"{{"url_path":"{url}"}}"#),
                        doc_text: url.clone(),
                        is_exported: true,
                        signature: format!("ANY {url}"),
                        parent_qn: Some(ctx.module_qn.to_string()),
                        aliases: vec![url],
                    });
                    extraction.refs.push(UnresolvedRef {
                        source_qn: route_qn.clone(),
                        kind: RefKind::RouteHandler {
                            route_qn,
                            handler_hint: caps[2].to_string(),
                        },
                        line: ln,
                        provenance: "go_route".to_string(),
                    });
                }
            }

            extract_sql_refs_from_text(&active_scope, line, ln, "go_sql", &mut extraction.refs);
            for caps in RE_CALL.captures_iter(line) {
                let c = &caps[1];
                if !matches!(c, "if" | "for" | "switch" | "func" | "make" | "len" | "append") {
                    extraction.refs.push(UnresolvedRef {
                        source_qn: active_scope.clone(),
                        kind: RefKind::Calls {
                            callee_expr: c.to_string(),
                        },
                        line: ln,
                        provenance: "go_pattern".to_string(),
                    });
                }
            }

            brace_depth += line.matches('{').count() as i32;
            brace_depth -= line.matches('}').count() as i32;
            if brace_depth <= 0 {
                brace_depth = 0;
                active_scope = ctx.module_qn.to_string();
            }
        }
        check_brace_fault(source, &mut extraction);
        extraction
    }
}

impl LanguageExtractor for JavaExtractor {
    fn language_id(&self) -> &'static str {
        "java"
    }

    fn extensions(&self) -> &'static [&'static str] {
        &["java"]
    }

    fn extract(&self, ctx: &ExtractContext<'_>, source: &str) -> FileExtraction {
        static RE_IMPORT: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(r"^\s*import\s+(?:static\s+)?([A-Za-z0-9_.*]+)\s*;").expect("valid"));
        static RE_CLASS: LazyLock<Regex> = LazyLock::new(|| {
            Regex::new(r"^\s*(?:public\s+|private\s+|protected\s+)?(?:abstract\s+|final\s+|static\s+)*(?:class|interface|enum|record)\s+([A-Za-z_][A-Za-z0-9_]*)").expect("valid")
        });
        static RE_METHOD: LazyLock<Regex> = LazyLock::new(|| {
            Regex::new(r"^\s*(?:public|private|protected)\s+(?:static\s+|final\s+|synchronized\s+)*[A-Za-z0-9_<>\[\],\s]+\s+([A-Za-z_][A-Za-z0-9_]*)\s*\(([^)]*)\)").expect("valid")
        });

        let lines: Vec<&str> = source.lines().collect();
        let total_lines = lines.len().max(1) as i64;
        let mut extraction = FileExtraction {
            lang: "java".to_string(),
            nodes: base_file_and_module_nodes(ctx, total_lines, "java"),
            ..Default::default()
        };
        let mut current_class: Option<String> = None;

        for (idx, line) in lines.iter().enumerate() {
            let ln = (idx + 1) as i64;
            if let Some(caps) = RE_IMPORT.captures(line) {
                let path = caps[1].to_string();
                let local = path.rsplit('.').next().unwrap_or(&path).to_string();
                extraction.imports.push(ImportSpec {
                    source_qn: ctx.module_qn.to_string(),
                    module_specifier: path,
                    imported_symbol: Some(local.clone()),
                    local_name: local,
                    line: ln,
                });
            } else if let Some(caps) = RE_CLASS.captures(line) {
                let name = caps[1].to_string();
                let qn = format!("{}.{name}", ctx.module_qn);
                let is_pub = line.contains("public ");
                extraction.nodes.push(ExtractedNode {
                    label: "Class".to_string(),
                    name: name.clone(),
                    qualified_name: qn.clone(),
                    file_path: ctx.rel_path.to_string(),
                    start_line: ln,
                    end_line: find_brace_end_line(&lines, idx),
                    props_json: "{}".to_string(),
                    doc_text: format!("class {name}"),
                    is_exported: is_pub,
                    signature: format!("class {name}"),
                    parent_qn: Some(ctx.module_qn.to_string()),
                    aliases: Vec::new(),
                });
                current_class = Some(qn);
            } else if let Some(caps) = RE_METHOD.captures(line) {
                let name = caps[1].to_string();
                let parent = current_class.as_deref().unwrap_or(ctx.module_qn);
                let qn = format!("{parent}.{name}");
                let is_pub = line.contains("public ");
                extraction.nodes.push(ExtractedNode {
                    label: if current_class.is_some() {
                        "Method".to_string()
                    } else {
                        "Function".to_string()
                    },
                    name: name.clone(),
                    qualified_name: qn,
                    file_path: ctx.rel_path.to_string(),
                    start_line: ln,
                    end_line: find_brace_end_line(&lines, idx),
                    props_json: "{}".to_string(),
                    doc_text: format!("method {name}"),
                    is_exported: is_pub,
                    signature: format!("{name}({})", caps[2].trim()),
                    parent_qn: Some(parent.to_string()),
                    aliases: Vec::new(),
                });
            }
        }
        check_brace_fault(source, &mut extraction);
        extraction
    }
}

impl LanguageExtractor for CppExtractor {
    fn language_id(&self) -> &'static str {
        "cpp"
    }

    fn extensions(&self) -> &'static [&'static str] {
        &["c", "h", "cpp", "cc", "cxx", "hpp", "hh"]
    }

    fn extract(&self, ctx: &ExtractContext<'_>, source: &str) -> FileExtraction {
        static RE_INCLUDE: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(r#"^\s*#include\s+[<"]([^>"]+)[>"]"#).expect("valid"));
        static RE_CLASS: LazyLock<Regex> = LazyLock::new(|| {
            Regex::new(r"^\s*(?:class|struct)\s+([A-Za-z_][A-Za-z0-9_]*)\s*(?:\{|:)").expect("valid")
        });
        static RE_FUNC: LazyLock<Regex> = LazyLock::new(|| {
            Regex::new(r"^\s*(?:static\s+|inline\s+|virtual\s+|extern\s+)*[A-Za-z_][A-Za-z0-9_:*&<>\s]*\s+([A-Za-z_][A-Za-z0-9_]*)\s*\(([^)]*)\)\s*(?:const\s*)?(?:\{|$)").expect("valid")
        });

        let lang = if matches!(ctx.ext, "c" | "h") { "c" } else { "cpp" };
        let lines: Vec<&str> = source.lines().collect();
        let total_lines = lines.len().max(1) as i64;
        let mut extraction = FileExtraction {
            lang: lang.to_string(),
            nodes: base_file_and_module_nodes(ctx, total_lines, lang),
            ..Default::default()
        };
        let mut depth = 0i32;

        for (idx, line) in lines.iter().enumerate() {
            let ln = (idx + 1) as i64;
            if let Some(caps) = RE_INCLUDE.captures(line) {
                let inc = caps[1].to_string();
                extraction.imports.push(ImportSpec {
                    source_qn: ctx.module_qn.to_string(),
                    module_specifier: inc.clone(),
                    imported_symbol: None,
                    local_name: inc,
                    line: ln,
                });
            } else if depth == 0 {
                if let Some(caps) = RE_CLASS.captures(line) {
                    let name = caps[1].to_string();
                    extraction.nodes.push(ExtractedNode {
                        label: "Class".to_string(),
                        name: name.clone(),
                        qualified_name: format!("{}.{name}", ctx.module_qn),
                        file_path: ctx.rel_path.to_string(),
                        start_line: ln,
                        end_line: find_brace_end_line(&lines, idx),
                        props_json: "{}".to_string(),
                        doc_text: format!("struct/class {name}"),
                        is_exported: true,
                        signature: format!("type {name}"),
                        parent_qn: Some(ctx.module_qn.to_string()),
                        aliases: Vec::new(),
                    });
                } else if let Some(caps) = RE_FUNC.captures(line) {
                    let name = caps[1].to_string();
                    if !matches!(name.as_str(), "if" | "for" | "while" | "switch" | "return") {
                        extraction.nodes.push(ExtractedNode {
                            label: "Function".to_string(),
                            name: name.clone(),
                            qualified_name: format!("{}.{name}", ctx.module_qn),
                            file_path: ctx.rel_path.to_string(),
                            start_line: ln,
                            end_line: find_brace_end_line(&lines, idx),
                            props_json: "{}".to_string(),
                            doc_text: format!("fn {name}"),
                            is_exported: !line.trim_start().starts_with("static "),
                            signature: format!("{name}({})", caps[2].trim()),
                            parent_qn: Some(ctx.module_qn.to_string()),
                            aliases: Vec::new(),
                        });
                    }
                }
            }
            depth += line.matches('{').count() as i32;
            depth -= line.matches('}').count() as i32;
            if depth < 0 {
                depth = 0;
            }
        }
        check_brace_fault(source, &mut extraction);
        extraction
    }
}

impl LanguageExtractor for YamlExtractor {
    fn language_id(&self) -> &'static str {
        "yaml"
    }

    fn extensions(&self) -> &'static [&'static str] {
        &["yaml", "yml"]
    }

    fn extract(&self, ctx: &ExtractContext<'_>, source: &str) -> FileExtraction {
        static RE_TOP_KEY: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(r"^([A-Za-z_][A-Za-z0-9_-]*)\s*:").expect("valid"));

        let lines: Vec<&str> = source.lines().collect();
        let total_lines = lines.len().max(1) as i64;
        let mut extraction = FileExtraction {
            lang: "yaml".to_string(),
            nodes: base_file_and_module_nodes(ctx, total_lines, "yaml"),
            ..Default::default()
        };
        for (idx, line) in lines.iter().enumerate() {
            if let Some(caps) = RE_TOP_KEY.captures(line) {
                let key = caps[1].to_string();
                let ln = (idx + 1) as i64;
                extraction.nodes.push(ExtractedNode {
                    label: "Variable".to_string(),
                    name: key.clone(),
                    qualified_name: format!("{}.{key}", ctx.module_qn),
                    file_path: ctx.rel_path.to_string(),
                    start_line: ln,
                    end_line: ln,
                    props_json: r#"{"tier":"config","format":"yaml"}"#.to_string(),
                    doc_text: format!("yaml key {key}"),
                    is_exported: true,
                    signature: format!("{key}:"),
                    parent_qn: Some(ctx.module_qn.to_string()),
                    aliases: Vec::new(),
                });
            }
        }
        extraction
    }
}

impl LanguageExtractor for TomlExtractor {
    fn language_id(&self) -> &'static str {
        "toml"
    }

    fn extensions(&self) -> &'static [&'static str] {
        &["toml"]
    }

    fn extract(&self, ctx: &ExtractContext<'_>, source: &str) -> FileExtraction {
        static RE_SECTION: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(r"^\s*\[+([^\]]+)\]+").expect("valid"));

        let lines: Vec<&str> = source.lines().collect();
        let total_lines = lines.len().max(1) as i64;
        let mut extraction = FileExtraction {
            lang: "toml".to_string(),
            nodes: base_file_and_module_nodes(ctx, total_lines, "toml"),
            ..Default::default()
        };
        for (idx, line) in lines.iter().enumerate() {
            if let Some(caps) = RE_SECTION.captures(line) {
                let sec = caps[1].trim().to_string();
                let ln = (idx + 1) as i64;
                extraction.nodes.push(ExtractedNode {
                    label: "Section".to_string(),
                    name: sec.clone(),
                    qualified_name: format!("{}#{sec}", ctx.rel_path),
                    file_path: ctx.rel_path.to_string(),
                    start_line: ln,
                    end_line: ln,
                    props_json: r#"{"format":"toml"}"#.to_string(),
                    doc_text: format!("[{sec}]"),
                    is_exported: false,
                    signature: format!("[{sec}]"),
                    parent_qn: Some(ctx.rel_path.to_string()),
                    aliases: Vec::new(),
                });
            }
        }
        extraction
    }
}

impl LanguageExtractor for JsonExtractor {
    fn language_id(&self) -> &'static str {
        "json"
    }

    fn extensions(&self) -> &'static [&'static str] {
        &["json"]
    }

    fn extract(&self, ctx: &ExtractContext<'_>, source: &str) -> FileExtraction {
        let total_lines = source.lines().count().max(1) as i64;
        let mut extraction = FileExtraction {
            lang: "json".to_string(),
            nodes: base_file_and_module_nodes(ctx, total_lines, "json"),
            ..Default::default()
        };
        match serde_json::from_str::<serde_json::Value>(source) {
            Ok(serde_json::Value::Object(map)) => {
                for key in map.keys() {
                    extraction.nodes.push(ExtractedNode {
                        label: "Variable".to_string(),
                        name: key.clone(),
                        qualified_name: format!("{}.{key}", ctx.module_qn),
                        file_path: ctx.rel_path.to_string(),
                        start_line: 1,
                        end_line: total_lines,
                        props_json: r#"{"tier":"config","format":"json"}"#.to_string(),
                        doc_text: format!("json key {key}"),
                        is_exported: true,
                        signature: format!("\"{key}\""),
                        parent_qn: Some(ctx.module_qn.to_string()),
                        aliases: Vec::new(),
                    });
                }
            }
            Ok(_) => {}
            Err(e) => {
                extraction.fault = Some(CoverageFault::ParseUnusable {
                    detail: e.to_string(),
                });
            }
        }
        extraction
    }
}

impl LanguageExtractor for ShellExtractor {
    fn language_id(&self) -> &'static str {
        "shell"
    }

    fn extensions(&self) -> &'static [&'static str] {
        &["sh", "bash", "zsh"]
    }

    fn extract(&self, ctx: &ExtractContext<'_>, source: &str) -> FileExtraction {
        static RE_FN: LazyLock<Regex> = LazyLock::new(|| {
            Regex::new(r"^\s*(?:function\s+)?([A-Za-z_][A-Za-z0-9_]*)\s*\(\s*\)\s*\{?")
                .expect("valid")
        });
        static RE_EXPORT: LazyLock<Regex> = LazyLock::new(|| {
            Regex::new(r"^\s*export\s+([A-Za-z_][A-Za-z0-9_]*)=").expect("valid")
        });
        static RE_SOURCE: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(r#"^\s*(?:source|\.)\s+["']?([^\s"']+)["']?"#).expect("valid"));

        let lines: Vec<&str> = source.lines().collect();
        let total_lines = lines.len().max(1) as i64;
        let mut extraction = FileExtraction {
            lang: "shell".to_string(),
            nodes: base_file_and_module_nodes(ctx, total_lines, "shell"),
            ..Default::default()
        };
        for (idx, line) in lines.iter().enumerate() {
            let ln = (idx + 1) as i64;
            if line.trim_start().starts_with('#') {
                continue;
            }
            if let Some(caps) = RE_FN.captures(line) {
                let name = caps[1].to_string();
                extraction.nodes.push(ExtractedNode {
                    label: "Function".to_string(),
                    name: name.clone(),
                    qualified_name: format!("{}.{name}", ctx.module_qn),
                    file_path: ctx.rel_path.to_string(),
                    start_line: ln,
                    end_line: find_brace_end_line(&lines, idx),
                    props_json: "{}".to_string(),
                    doc_text: format!("function {name}"),
                    is_exported: true,
                    signature: format!("{name}()"),
                    parent_qn: Some(ctx.module_qn.to_string()),
                    aliases: Vec::new(),
                });
            } else if let Some(caps) = RE_EXPORT.captures(line) {
                let key = caps[1].to_string();
                extraction.nodes.push(ExtractedNode {
                    label: "EnvVar".to_string(),
                    name: key.clone(),
                    qualified_name: format!("env:{key}"),
                    file_path: ctx.rel_path.to_string(),
                    start_line: ln,
                    end_line: ln,
                    props_json: r#"{"source":"shell_export"}"#.to_string(),
                    doc_text: format!("export {key}"),
                    is_exported: true,
                    signature: format!("export {key}"),
                    parent_qn: Some(ctx.rel_path.to_string()),
                    aliases: Vec::new(),
                });
            } else if let Some(caps) = RE_SOURCE.captures(line) {
                let tgt = caps[1].to_string();
                extraction.imports.push(ImportSpec {
                    source_qn: ctx.module_qn.to_string(),
                    module_specifier: tgt.clone(),
                    imported_symbol: None,
                    local_name: tgt,
                    line: ln,
                });
            }
        }
        extraction
    }
}

fn find_brace_end_line(lines: &[&str], start_idx: usize) -> i64 {
    let mut depth = 0i32;
    let mut seen = false;
    for (idx, line) in lines.iter().enumerate().skip(start_idx) {
        for ch in line.chars() {
            if ch == '{' {
                depth += 1;
                seen = true;
            } else if ch == '}' {
                depth -= 1;
                if seen && depth <= 0 {
                    return (idx + 1) as i64;
                }
            }
        }
    }
    (start_idx + 1) as i64
}

fn check_brace_fault(source: &str, extraction: &mut FileExtraction) {
    let open = source.matches('{').count();
    let close = source.matches('}').count();
    if open != close {
        let has_defs = extraction
            .nodes
            .iter()
            .any(|n| matches!(n.label.as_str(), "Function" | "Method" | "Class"));
        let detail = format!("unbalanced braces ({open} vs {close})");
        extraction.fault = Some(if has_defs {
            CoverageFault::ParsePartial { detail }
        } else {
            CoverageFault::ParseUnusable { detail }
        });
    }
}
