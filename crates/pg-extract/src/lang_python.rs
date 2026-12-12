use crate::model::{
    base_file_and_module_nodes, extract_sql_refs_from_text, is_test_file_path, normalize_url_path,
    CoverageFault, ExtractContext, ExtractedNode, FileExtraction, ImportSpec, LanguageExtractor,
    RefKind, UnresolvedRef,
};
use regex::Regex;
use std::collections::HashSet;
use std::sync::LazyLock;

pub struct PythonExtractor;

impl LanguageExtractor for PythonExtractor {
    fn language_id(&self) -> &'static str {
        "python"
    }

    fn extensions(&self) -> &'static [&'static str] {
        &["py", "pyi"]
    }

    fn extract(&self, ctx: &ExtractContext<'_>, source: &str) -> FileExtraction {
        static RE_CLASS: LazyLock<Regex> = LazyLock::new(|| {
            Regex::new(r"^(\s*)class\s+([A-Za-z_][A-Za-z0-9_]*)\s*(?:\([^)]*\))?\s*:")
                .expect("valid regex")
        });
        static RE_DEF: LazyLock<Regex> = LazyLock::new(|| {
            Regex::new(
                r"^(\s*)(async\s+)?def\s+([A-Za-z_][A-Za-z0-9_]*)\s*\(([^)]*)\)\s*(?:->\s*[^:]+)?\s*:",
            )
            .expect("valid regex")
        });
        static RE_FROM_IMPORT: LazyLock<Regex> = LazyLock::new(|| {
            Regex::new(r"^\s*from\s+(\.*(?:[A-Za-z_][A-Za-z0-9_.]*)?)\s+import\s+(.+)$")
                .expect("valid regex")
        });
        static RE_IMPORT: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(r"^\s*import\s+(.+)$").expect("valid regex"));
        static RE_ASSIGN: LazyLock<Regex> = LazyLock::new(|| {
            Regex::new(r"^(\s*)([A-Za-z_][A-Za-z0-9_]*)\s*(?::\s*[^=]+)?\s*=\s*(.+)$")
                .expect("valid regex")
        });
        static RE_ROUTE_DEC: LazyLock<Regex> = LazyLock::new(|| {
            Regex::new(
                r#"^\s*@[A-Za-z_][A-Za-z0-9_.]*\.(get|post|put|delete|patch|route)\s*\(\s*["']([^"']+)["']"#,
            )
            .expect("valid regex")
        });
        static RE_ENV: LazyLock<Regex> = LazyLock::new(|| {
            Regex::new(r#"(?:os\.environ\.get|os\.getenv|os\.environ\s*\[)\s*[\(\[]?\s*["']([A-Za-z_][A-Za-z0-9_]*)["']"#)
                .expect("valid regex")
        });
        static RE_HTTP_CALL: LazyLock<Regex> = LazyLock::new(|| {
            Regex::new(
                r#"\b(?:requests|httpx|client|session)\.(get|post|put|delete|patch)\s*\(\s*[f]?["']([^"']+)["']"#,
            )
            .expect("valid regex")
        });
        static RE_CALL: LazyLock<Regex> = LazyLock::new(|| {
            Regex::new(r"\b([A-Za-z_][A-Za-z0-9_]*(?:\.[A-Za-z_][A-Za-z0-9_]*)*)\s*\(")
                .expect("valid regex")
        });
        static RE_BROKEN_HEADER: LazyLock<Regex> = LazyLock::new(|| {
            Regex::new(r"^\s*(?:async\s+)?(?:def|class)\s+[A-Za-z_][A-Za-z0-9_]*").expect("valid")
        });

        let lines: Vec<&str> = source.lines().collect();
        let total_lines = lines.len().max(1) as i64;
        let mut extraction = FileExtraction {
            lang: "python".to_string(),
            nodes: base_file_and_module_nodes(ctx, total_lines, "python"),
            ..Default::default()
        };

        // Stack of active scopes: (indent, qn, is_class, node_index)
        let mut scope_stack: Vec<(usize, String, bool, usize)> = Vec::new();
        let mut pending_routes: Vec<(String, String, i64)> = Vec::new();
        let mut pending_pytest = false;
        let mut seen_env_vars: HashSet<String> = HashSet::new();
        let mut seen_routes: HashSet<String> = HashSet::new();
        let mut py_exports: Vec<String> = Vec::new();
        let mut syntax_errors: Vec<String> = Vec::new();
        let mut paren_balance: i32 = 0;

        for (idx, raw_line) in lines.iter().enumerate() {
            let ln = (idx + 1) as i64;
            let trimmed = raw_line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            let indent = raw_line.len() - raw_line.trim_start().len();

            for ch in trimmed.chars() {
                match ch {
                    '(' | '[' | '{' => paren_balance += 1,
                    ')' | ']' | '}' => paren_balance -= 1,
                    _ => {}
                }
            }

            // Close scopes that ended at this indent (only at top-level or shallower/equal indent when not continuing)
            if !trimmed.starts_with('@') {
                while let Some(&(s_indent, _, _, node_idx)) = scope_stack.last() {
                    if indent <= s_indent {
                        extraction.nodes[node_idx].end_line = (ln - 1).max(extraction.nodes[node_idx].start_line);
                        scope_stack.pop();
                    } else {
                        break;
                    }
                }
            }

            let current_scope_qn = scope_stack
                .last()
                .map(|s| s.1.as_str())
                .unwrap_or(ctx.module_qn)
                .to_string();

            // Route decorator
            if let Some(caps) = RE_ROUTE_DEC.captures(raw_line) {
                let method_raw = caps[1].to_ascii_uppercase();
                let method = if method_raw == "ROUTE" {
                    "ANY".to_string()
                } else {
                    method_raw
                };
                if let Some(url_path) = normalize_url_path(&caps[2]) {
                    pending_routes.push((method, url_path, ln));
                }
                continue;
            }
            if trimmed.starts_with("@pytest") {
                pending_pytest = true;
                continue;
            }

            // Class definition
            if let Some(caps) = RE_CLASS.captures(raw_line) {
                let c_indent = caps[1].len();
                let name = caps[2].to_string();
                let qn = format!("{current_scope_qn}.{name}");
                let is_exported = c_indent == 0 && !name.starts_with('_');
                if is_exported {
                    py_exports.push(name.clone());
                }
                let node_idx = extraction.nodes.len();
                extraction.nodes.push(ExtractedNode {
                    label: "Class".to_string(),
                    name: name.clone(),
                    qualified_name: qn.clone(),
                    file_path: ctx.rel_path.to_string(),
                    start_line: ln,
                    end_line: total_lines,
                    props_json: "{}".to_string(),
                    doc_text: format!("class {name}"),
                    is_exported,
                    signature: format!("class {name}"),
                    parent_qn: Some(current_scope_qn),
                    aliases: Vec::new(),
                });
                scope_stack.push((c_indent, qn, true, node_idx));
                pending_routes.clear();
                pending_pytest = false;
                continue;
            }

            // Function / Method definition
            if let Some(caps) = RE_DEF.captures(raw_line) {
                let f_indent = caps[1].len();
                let is_async = caps.get(2).is_some();
                let name = caps[3].to_string();
                let params = caps[4].trim();
                let parent_is_class = scope_stack.last().is_some_and(|s| s.2);
                let label = if parent_is_class { "Method" } else { "Function" };
                let qn = format!("{current_scope_qn}.{name}");
                let is_exported = f_indent == 0 && !name.starts_with('_');
                if is_exported {
                    py_exports.push(name.clone());
                }
                let sig = format!(
                    "{}def {name}({params})",
                    if is_async { "async " } else { "" }
                );
                let is_test =
                    pending_pytest || name.starts_with("test_") || is_test_file_path(ctx.rel_path);
                if is_test {
                    extraction.test_symbols.insert(qn.clone());
                }
                let node_idx = extraction.nodes.len();
                extraction.nodes.push(ExtractedNode {
                    label: label.to_string(),
                    name,
                    qualified_name: qn.clone(),
                    file_path: ctx.rel_path.to_string(),
                    start_line: ln,
                    end_line: total_lines,
                    props_json: format!(r#"{{"async":{is_async},"test":{is_test}}}"#),
                    doc_text: sig.clone(),
                    is_exported,
                    signature: sig,
                    parent_qn: Some(current_scope_qn),
                    aliases: Vec::new(),
                });

                for (method, url_path, dec_line) in pending_routes.drain(..) {
                    let route_qn = format!("route:{method}:{url_path}");
                    if seen_routes.insert(route_qn.clone()) {
                        extraction.nodes.push(ExtractedNode {
                            label: "Route".to_string(),
                            name: format!("{method} {url_path}"),
                            qualified_name: route_qn.clone(),
                            file_path: ctx.rel_path.to_string(),
                            start_line: dec_line,
                            end_line: ln,
                            props_json: format!(
                                r#"{{"method":"{method}","url_path":"{url_path}"}}"#
                            ),
                            doc_text: format!("{method} {url_path}"),
                            is_exported: true,
                            signature: format!("{method} {url_path}"),
                            parent_qn: Some(ctx.module_qn.to_string()),
                            aliases: vec![url_path],
                        });
                    }
                    extraction.refs.push(UnresolvedRef {
                        source_qn: route_qn.clone(),
                        kind: RefKind::RouteHandler {
                            route_qn,
                            handler_hint: qn.clone(),
                        },
                        line: dec_line,
                        provenance: "python_route_decorator".to_string(),
                    });
                }
                pending_pytest = false;
                scope_stack.push((f_indent, qn, false, node_idx));
                continue;
            }

            // Detect malformed def/class headers
            if RE_BROKEN_HEADER.is_match(raw_line) && !trimmed.ends_with(':') && !trimmed.ends_with('(') {
                syntax_errors.push(format!("line {ln}: malformed def/class header"));
            }

            // Imports
            if let Some(caps) = RE_FROM_IMPORT.captures(raw_line) {
                let mod_spec = caps[1].trim().to_string();
                let items_part = caps[2].trim().trim_matches(|c| c == '(' || c == ')');
                for item in items_part.split(',') {
                    let item = item.trim();
                    if item.is_empty() {
                        continue;
                    }
                    let (sym, local) = if let Some((s, a)) = item.split_once(" as ") {
                        (s.trim().to_string(), a.trim().to_string())
                    } else {
                        (item.to_string(), item.to_string())
                    };
                    extraction.imports.push(ImportSpec {
                        source_qn: ctx.module_qn.to_string(),
                        module_specifier: mod_spec.clone(),
                        imported_symbol: Some(sym),
                        local_name: local,
                        line: ln,
                    });
                }
                continue;
            }
            if let Some(caps) = RE_IMPORT.captures(raw_line) {
                for item in caps[1].split(',') {
                    let item = item.trim();
                    if item.is_empty() {
                        continue;
                    }
                    let (mod_spec, local) = if let Some((m, a)) = item.split_once(" as ") {
                        (m.trim().to_string(), a.trim().to_string())
                    } else {
                        let base = item.split('.').next().unwrap_or(item).to_string();
                        (item.to_string(), base)
                    };
                    extraction.imports.push(ImportSpec {
                        source_qn: ctx.module_qn.to_string(),
                        module_specifier: mod_spec,
                        imported_symbol: None,
                        local_name: local,
                        line: ln,
                    });
                }
                continue;
            }

            // EnvVar extraction
            for caps in RE_ENV.captures_iter(raw_line) {
                let key = caps[1].to_string();
                let env_qn = format!("env:{key}");
                if seen_env_vars.insert(env_qn.clone()) {
                    extraction.nodes.push(ExtractedNode {
                        label: "EnvVar".to_string(),
                        name: key.clone(),
                        qualified_name: env_qn.clone(),
                        file_path: ctx.rel_path.to_string(),
                        start_line: ln,
                        end_line: ln,
                        props_json: r#"{"source":"os.environ"}"#.to_string(),
                        doc_text: format!("ENV {key}"),
                        is_exported: false,
                        signature: format!("env {key}"),
                        parent_qn: Some(ctx.rel_path.to_string()),
                        aliases: Vec::new(),
                    });
                }
                extraction.refs.push(UnresolvedRef {
                    source_qn: current_scope_qn.clone(),
                    kind: RefKind::Mentions {
                        target_hint: env_qn,
                    },
                    line: ln,
                    provenance: "env_access".to_string(),
                });
            }

            // Tiered Variable filtering
            if let Some(caps) = RE_ASSIGN.captures(raw_line) {
                let a_indent = caps[1].len();
                let var_name = caps[2].to_string();
                let rhs = caps[3].trim();
                let inside_fn = scope_stack.iter().any(|s| !s.2);
                let is_env = RE_ENV.is_match(rhs);
                let is_handler = rhs.contains("FastAPI(")
                    || rhs.contains("APIRouter(")
                    || rhs.contains("Flask(")
                    || rhs.contains("Blueprint(");

                if (!inside_fn && a_indent == 0)
                    || is_env
                    || is_handler
                    || ctx.include_local_variables
                {
                    let tier = if is_env {
                        "env"
                    } else if is_handler {
                        "handler"
                    } else if !inside_fn && var_name.chars().all(|c| c.is_ascii_uppercase() || c == '_' || c.is_ascii_digit()) {
                        "constant"
                    } else if !inside_fn {
                        "module"
                    } else {
                        "local"
                    };
                    let is_exported = !inside_fn && !var_name.starts_with('_');
                    if is_exported {
                        py_exports.push(var_name.clone());
                    }
                    extraction.nodes.push(ExtractedNode {
                        label: "Variable".to_string(),
                        name: var_name.clone(),
                        qualified_name: format!("{current_scope_qn}.{var_name}"),
                        file_path: ctx.rel_path.to_string(),
                        start_line: ln,
                        end_line: ln,
                        props_json: format!(r#"{{"tier":"{tier}"}}"#),
                        doc_text: format!("{tier} {var_name}"),
                        is_exported,
                        signature: format!("{tier} {var_name}"),
                        parent_qn: Some(current_scope_qn.clone()),
                        aliases: Vec::new(),
                    });
                }
            }

            // HTTP client calls
            for caps in RE_HTTP_CALL.captures_iter(raw_line) {
                let method = caps[1].to_ascii_uppercase();
                if let Some(url_path) = normalize_url_path(&caps[2]) {
                    extraction.refs.push(UnresolvedRef {
                        source_qn: current_scope_qn.clone(),
                        kind: RefKind::HttpCalls {
                            method: Some(method),
                            url_path,
                        },
                        line: ln,
                        provenance: "python_http_call".to_string(),
                    });
                }
            }

            // SQL literals
            extract_sql_refs_from_text(
                &current_scope_qn,
                raw_line,
                ln,
                "python_sql_literal",
                &mut extraction.refs,
            );

            // General function/method calls
            for caps in RE_CALL.captures_iter(raw_line) {
                let callee = caps[1].to_string();
                if matches!(
                    callee.as_str(),
                    "if" | "elif" | "while" | "for" | "with" | "return" | "yield" | "print" | "len" | "str" | "int" | "list" | "dict" | "set" | "range"
                ) {
                    continue;
                }
                extraction.refs.push(UnresolvedRef {
                    source_qn: current_scope_qn.clone(),
                    kind: RefKind::Calls {
                        callee_expr: callee,
                    },
                    line: ln,
                    provenance: "python_ast_pattern".to_string(),
                });
            }
        }

        if paren_balance != 0 {
            syntax_errors.push(format!("unbalanced delimiters (balance={paren_balance})"));
        }
        if !syntax_errors.is_empty() {
            let has_defs = extraction
                .nodes
                .iter()
                .any(|n| matches!(n.label.as_str(), "Function" | "Class" | "Method"));
            let detail = syntax_errors.join("; ");
            extraction.fault = Some(if has_defs {
                CoverageFault::ParsePartial { detail }
            } else {
                CoverageFault::ParseUnusable { detail }
            });
        }

        py_exports.sort();
        py_exports.dedup();
        extraction.py_namespace_exports = Some(py_exports);

        if is_test_file_path(ctx.rel_path) {
            extraction.test_symbols.insert(ctx.module_qn.to_string());
        }

        extraction
    }
}
