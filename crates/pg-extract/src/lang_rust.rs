use crate::model::{
    base_file_and_module_nodes, extract_sql_refs_from_text, is_test_file_path, normalize_url_path,
    CoverageFault, ExtractContext, ExtractedNode, FileExtraction, ImportSpec, LanguageExtractor,
    RefKind, UnresolvedRef,
};
use regex::Regex;
use std::collections::HashSet;
use std::sync::LazyLock;
use syn::visit::{self, Visit};
use syn::{Attribute, Expr, Item, ItemFn, ItemImpl, Lit, Stmt, Type, UseTree, Visibility};

pub struct RustExtractor;

impl LanguageExtractor for RustExtractor {
    fn language_id(&self) -> &'static str {
        "rust"
    }

    fn extensions(&self) -> &'static [&'static str] {
        &["rs"]
    }

    fn extract(&self, ctx: &ExtractContext<'_>, source: &str) -> FileExtraction {
        let total_lines = source.lines().count().max(1) as i64;
        let mut extraction = FileExtraction {
            lang: "rust".to_string(),
            nodes: base_file_and_module_nodes(ctx, total_lines, "rust"),
            ..Default::default()
        };

        match syn::parse_file(source) {
            Ok(ast) => {
                let mut walker = RustAstWalker {
                    ctx,
                    lines: source.lines().collect(),
                    cursor_line: 0,
                    extraction: &mut extraction,
                    seen_env_vars: HashSet::new(),
                    seen_routes: HashSet::new(),
                };
                for item in &ast.items {
                    walker.visit_top_item(item, ctx.module_qn);
                }
            }
            Err(err) => {
                let recovered = recover_partial_rust(ctx, source, &mut extraction);
                extraction.fault = Some(if recovered > 0 {
                    CoverageFault::ParsePartial {
                        detail: err.to_string(),
                    }
                } else {
                    CoverageFault::ParseUnusable {
                        detail: err.to_string(),
                    }
                });
            }
        }

        if is_test_file_path(ctx.rel_path) {
            extraction.test_symbols.insert(ctx.module_qn.to_string());
        }

        extraction
    }
}

struct RustAstWalker<'a, 'b> {
    ctx: &'a ExtractContext<'a>,
    lines: Vec<&'a str>,
    cursor_line: usize,
    extraction: &'b mut FileExtraction,
    seen_env_vars: HashSet<String>,
    seen_routes: HashSet<String>,
}

impl<'a, 'b> RustAstWalker<'a, 'b> {
    fn find_line_matching(&mut self, needle_a: &str, needle_b: Option<&str>) -> i64 {
        for idx in self.cursor_line..self.lines.len() {
            let line = self.lines[idx];
            if line.contains(needle_a) && needle_b.is_none_or(|b| line.contains(b)) {
                self.cursor_line = idx + 1;
                return (idx + 1) as i64;
            }
        }
        // Fallback scan from top in case macro/attribute ordering shifted cursor
        for (idx, line) in self.lines.iter().enumerate() {
            if line.contains(needle_a) && needle_b.is_none_or(|b| line.contains(b)) {
                return (idx + 1) as i64;
            }
        }
        1
    }

    fn find_block_end(&self, start_line: i64) -> i64 {
        let start_idx = (start_line.max(1) - 1) as usize;
        let mut depth: i32 = 0;
        let mut seen_brace = false;
        for (idx, line) in self.lines.iter().enumerate().skip(start_idx) {
            for ch in line.chars() {
                if ch == '{' {
                    depth += 1;
                    seen_brace = true;
                } else if ch == '}' {
                    depth -= 1;
                    if seen_brace && depth <= 0 {
                        return (idx + 1) as i64;
                    }
                }
            }
            if !seen_brace && line.trim_end().ends_with(';') {
                return (idx + 1) as i64;
            }
        }
        start_line
    }

    fn visit_top_item(&mut self, item: &Item, scope_qn: &str) {
        match item {
            Item::Fn(func) => self.handle_fn(func, scope_qn),
            Item::Struct(s) => {
                let name = s.ident.to_string();
                let is_pub = is_public(&s.vis);
                let start = self.find_line_matching("struct ", Some(&name));
                let end = self.find_block_end(start);
                let qn = format!("{scope_qn}.{name}");
                self.extraction.nodes.push(ExtractedNode {
                    label: "Class".to_string(),
                    name: name.clone(),
                    qualified_name: qn,
                    file_path: self.ctx.rel_path.to_string(),
                    start_line: start,
                    end_line: end,
                    props_json: r#"{"kind":"struct"}"#.to_string(),
                    doc_text: format!("struct {name}"),
                    is_exported: is_pub,
                    signature: format!("struct {name}"),
                    parent_qn: Some(scope_qn.to_string()),
                    aliases: Vec::new(),
                });
            }
            Item::Enum(e) => {
                let name = e.ident.to_string();
                let is_pub = is_public(&e.vis);
                let start = self.find_line_matching("enum ", Some(&name));
                let end = self.find_block_end(start);
                let qn = format!("{scope_qn}.{name}");
                self.extraction.nodes.push(ExtractedNode {
                    label: "Class".to_string(),
                    name: name.clone(),
                    qualified_name: qn,
                    file_path: self.ctx.rel_path.to_string(),
                    start_line: start,
                    end_line: end,
                    props_json: r#"{"kind":"enum"}"#.to_string(),
                    doc_text: format!("enum {name}"),
                    is_exported: is_pub,
                    signature: format!("enum {name}"),
                    parent_qn: Some(scope_qn.to_string()),
                    aliases: Vec::new(),
                });
            }
            Item::Trait(t) => {
                let name = t.ident.to_string();
                let is_pub = is_public(&t.vis);
                let start = self.find_line_matching("trait ", Some(&name));
                let end = self.find_block_end(start);
                let qn = format!("{scope_qn}.{name}");
                self.extraction.nodes.push(ExtractedNode {
                    label: "Class".to_string(),
                    name: name.clone(),
                    qualified_name: qn,
                    file_path: self.ctx.rel_path.to_string(),
                    start_line: start,
                    end_line: end,
                    props_json: r#"{"kind":"trait"}"#.to_string(),
                    doc_text: format!("trait {name}"),
                    is_exported: is_pub,
                    signature: format!("trait {name}"),
                    parent_qn: Some(scope_qn.to_string()),
                    aliases: Vec::new(),
                });
            }
            Item::Impl(imp) => self.handle_impl(imp, scope_qn),
            Item::Const(c) => {
                let name = c.ident.to_string();
                let is_pub = is_public(&c.vis);
                let start = self.find_line_matching("const ", Some(&name));
                let tier = if is_pub { "exported" } else { "constant" };
                self.extraction.nodes.push(ExtractedNode {
                    label: "Variable".to_string(),
                    name: name.clone(),
                    qualified_name: format!("{scope_qn}.{name}"),
                    file_path: self.ctx.rel_path.to_string(),
                    start_line: start,
                    end_line: start,
                    props_json: format!(r#"{{"tier":"{tier}"}}"#),
                    doc_text: format!("const {name}"),
                    is_exported: is_pub,
                    signature: format!("const {name}"),
                    parent_qn: Some(scope_qn.to_string()),
                    aliases: Vec::new(),
                });
            }
            Item::Static(s) => {
                let name = s.ident.to_string();
                let is_pub = is_public(&s.vis);
                let start = self.find_line_matching("static ", Some(&name));
                let tier = if is_pub { "exported" } else { "module" };
                self.extraction.nodes.push(ExtractedNode {
                    label: "Variable".to_string(),
                    name: name.clone(),
                    qualified_name: format!("{scope_qn}.{name}"),
                    file_path: self.ctx.rel_path.to_string(),
                    start_line: start,
                    end_line: start,
                    props_json: format!(r#"{{"tier":"{tier}"}}"#),
                    doc_text: format!("static {name}"),
                    is_exported: is_pub,
                    signature: format!("static {name}"),
                    parent_qn: Some(scope_qn.to_string()),
                    aliases: Vec::new(),
                });
            }
            Item::Use(u) => {
                let line = self.find_line_matching("use ", None);
                let mut pairs = Vec::new();
                flatten_use_tree(&u.tree, &mut Vec::new(), &mut pairs);
                for (mod_path, sym, local_name) in pairs {
                    self.extraction.imports.push(ImportSpec {
                        source_qn: self.ctx.module_qn.to_string(),
                        module_specifier: mod_path,
                        imported_symbol: sym,
                        local_name,
                        line,
                    });
                }
            }
            Item::Mod(m) => {
                let name = m.ident.to_string();
                let is_pub = is_public(&m.vis);
                let start = self.find_line_matching("mod ", Some(&name));
                let mod_qn = format!("{scope_qn}.{name}");
                if let Some((_, items)) = &m.content {
                    let end = self.find_block_end(start);
                    self.extraction.nodes.push(ExtractedNode {
                        label: "Module".to_string(),
                        name: name.clone(),
                        qualified_name: mod_qn.clone(),
                        file_path: self.ctx.rel_path.to_string(),
                        start_line: start,
                        end_line: end,
                        props_json: r#"{"lang":"rust","inline":true}"#.to_string(),
                        doc_text: format!("mod {name}"),
                        is_exported: is_pub,
                        signature: format!("mod {name}"),
                        parent_qn: Some(scope_qn.to_string()),
                        aliases: Vec::new(),
                    });
                    for inner in items {
                        self.visit_top_item(inner, &mod_qn);
                    }
                } else {
                    self.extraction.imports.push(ImportSpec {
                        source_qn: self.ctx.module_qn.to_string(),
                        module_specifier: format!("mod::{name}"),
                        imported_symbol: None,
                        local_name: name,
                        line: start,
                    });
                }
            }
            _ => {}
        }
    }

    fn handle_fn(&mut self, func: &ItemFn, scope_qn: &str) {
        let name = func.sig.ident.to_string();
        let is_pub = is_public(&func.vis);
        let start = self.find_line_matching("fn ", Some(&name));
        let end = self.find_block_end(start);
        let qn = format!("{scope_qn}.{name}");
        let is_async = func.sig.asyncness.is_some();
        let param_count = func.sig.inputs.len();
        let sig = format!(
            "{}fn {name}(/* {param_count} params */)",
            if is_async { "async " } else { "" }
        );

        let is_test = has_test_attr(&func.attrs) || name.starts_with("test_");
        if is_test || is_test_file_path(self.ctx.rel_path) {
            self.extraction.test_symbols.insert(qn.clone());
        }
        self.extract_route_attrs(&func.attrs, &qn, start, end);

        self.extraction.nodes.push(ExtractedNode {
            label: "Function".to_string(),
            name,
            qualified_name: qn.clone(),
            file_path: self.ctx.rel_path.to_string(),
            start_line: start,
            end_line: end,
            props_json: format!(r#"{{"async":{is_async},"test":{is_test}}}"#),
            doc_text: sig.clone(),
            is_exported: is_pub,
            signature: sig,
            parent_qn: Some(scope_qn.to_string()),
            aliases: Vec::new(),
        });

        let mut body_visitor = RustBodyVisitor {
            ctx: self.ctx,
            fn_qn: &qn,
            line: start,
            extraction: self.extraction,
            seen_env_vars: &mut self.seen_env_vars,
        };
        body_visitor.visit_block(&func.block);
    }

    fn handle_impl(&mut self, imp: &ItemImpl, scope_qn: &str) {
        let Some(ty_name) = type_ident(&imp.self_ty) else {
            return;
        };
        let class_qn = format!("{scope_qn}.{ty_name}");
        for item in &imp.items {
            if let syn::ImplItem::Fn(method) = item {
                let name = method.sig.ident.to_string();
                let is_pub = is_public(&method.vis);
                let start = self.find_line_matching("fn ", Some(&name));
                let end = self.find_block_end(start);
                let qn = format!("{class_qn}.{name}");
                let is_async = method.sig.asyncness.is_some();
                let param_count = method.sig.inputs.len();
                let sig = format!(
                    "{}fn {ty_name}::{name}(/* {param_count} params */)",
                    if is_async { "async " } else { "" }
                );
                self.extract_route_attrs(&method.attrs, &qn, start, end);
                self.extraction.nodes.push(ExtractedNode {
                    label: "Method".to_string(),
                    name,
                    qualified_name: qn.clone(),
                    file_path: self.ctx.rel_path.to_string(),
                    start_line: start,
                    end_line: end,
                    props_json: format!(r#"{{"async":{is_async}}}"#),
                    doc_text: sig.clone(),
                    is_exported: is_pub,
                    signature: sig,
                    parent_qn: Some(class_qn.clone()),
                    aliases: Vec::new(),
                });

                let mut body_visitor = RustBodyVisitor {
                    ctx: self.ctx,
                    fn_qn: &qn,
                    line: start,
                    extraction: self.extraction,
                    seen_env_vars: &mut self.seen_env_vars,
                };
                body_visitor.visit_block(&method.block);
            }
        }
    }

    fn extract_route_attrs(&mut self, attrs: &[Attribute], handler_qn: &str, start: i64, end: i64) {
        static RE_ROUTE_ATTR: LazyLock<Regex> = LazyLock::new(|| {
            Regex::new(r#"(?i)(get|post|put|delete|patch)\s*\(\s*"([^"]+)""#).expect("valid regex")
        });
        for attr in attrs {
            let tokens = quote_tokens_compact(attr);
            if let Some(caps) = RE_ROUTE_ATTR.captures(&tokens) {
                let method = caps[1].to_ascii_uppercase();
                if let Some(url_path) = normalize_url_path(&caps[2]) {
                    let route_qn = format!("route:{method}:{url_path}");
                    if self.seen_routes.insert(route_qn.clone()) {
                        self.extraction.nodes.push(ExtractedNode {
                            label: "Route".to_string(),
                            name: format!("{method} {url_path}"),
                            qualified_name: route_qn.clone(),
                            file_path: self.ctx.rel_path.to_string(),
                            start_line: start,
                            end_line: end,
                            props_json: format!(
                                r#"{{"method":"{method}","url_path":"{url_path}"}}"#
                            ),
                            doc_text: format!("{method} {url_path}"),
                            is_exported: true,
                            signature: format!("{method} {url_path}"),
                            parent_qn: Some(self.ctx.module_qn.to_string()),
                            aliases: vec![url_path],
                        });
                    }
                    self.extraction.refs.push(UnresolvedRef {
                        source_qn: route_qn.clone(),
                        kind: RefKind::RouteHandler {
                            route_qn,
                            handler_hint: handler_qn.to_string(),
                        },
                        line: start,
                        provenance: "rust_route_attr".to_string(),
                    });
                }
            }
        }
    }
}

struct RustBodyVisitor<'a, 'b> {
    ctx: &'a ExtractContext<'a>,
    fn_qn: &'a str,
    line: i64,
    extraction: &'b mut FileExtraction,
    seen_env_vars: &'b mut HashSet<String>,
}

impl<'a, 'b> RustBodyVisitor<'a, 'b> {
    fn record_env(&mut self, key: &str) {
        let qn = format!("env:{key}");
        if self.seen_env_vars.insert(qn.clone()) {
            self.extraction.nodes.push(ExtractedNode {
                label: "EnvVar".to_string(),
                name: key.to_string(),
                qualified_name: qn.clone(),
                file_path: self.ctx.rel_path.to_string(),
                start_line: self.line,
                end_line: self.line,
                props_json: r#"{"source":"std::env"}"#.to_string(),
                doc_text: format!("ENV {key}"),
                is_exported: false,
                signature: format!("env {key}"),
                parent_qn: Some(self.ctx.rel_path.to_string()),
                aliases: Vec::new(),
            });
        }
        self.extraction.refs.push(UnresolvedRef {
            source_qn: self.fn_qn.to_string(),
            kind: RefKind::Mentions { target_hint: qn },
            line: self.line,
            provenance: "env_access".to_string(),
        });
    }
}

impl<'ast> Visit<'ast> for RustBodyVisitor<'_, '_> {
    fn visit_stmt(&mut self, stmt: &'ast Stmt) {
        if let Stmt::Local(local) = stmt {
            if self.ctx.include_local_variables {
                if let syn::Pat::Ident(pi) = &local.pat {
                    let name = pi.ident.to_string();
                    self.extraction.nodes.push(ExtractedNode {
                        label: "Variable".to_string(),
                        name: name.clone(),
                        qualified_name: format!("{}.{name}", self.fn_qn),
                        file_path: self.ctx.rel_path.to_string(),
                        start_line: self.line,
                        end_line: self.line,
                        props_json: r#"{"tier":"local"}"#.to_string(),
                        doc_text: format!("local {name}"),
                        is_exported: false,
                        signature: format!("let {name}"),
                        parent_qn: Some(self.fn_qn.to_string()),
                        aliases: Vec::new(),
                    });
                }
            }
        }
        visit::visit_stmt(self, stmt);
    }

    fn visit_expr(&mut self, expr: &'ast Expr) {
        match expr {
            Expr::Call(call) => {
                if let Some(callee) = expr_path_name(&call.func) {
                    if (callee == "std::env::var" || callee == "env::var" || callee == "std::env::var_os")
                        && !call.args.is_empty()
                    {
                        if let Some(Expr::Lit(el)) = call.args.first() {
                            if let Lit::Str(s) = &el.lit {
                                self.record_env(&s.value());
                            }
                        }
                    }
                    if callee.contains("reqwest::get") {
                        if let Some(Expr::Lit(el)) = call.args.first() {
                            if let Lit::Str(s) = &el.lit {
                                if let Some(url) = normalize_url_path(&s.value()) {
                                    self.extraction.refs.push(UnresolvedRef {
                                        source_qn: self.fn_qn.to_string(),
                                        kind: RefKind::HttpCalls {
                                            method: Some("GET".to_string()),
                                            url_path: url,
                                        },
                                        line: self.line,
                                        provenance: "static_ast_http".to_string(),
                                    });
                                }
                            }
                        }
                    }
                    self.extraction.refs.push(UnresolvedRef {
                        source_qn: self.fn_qn.to_string(),
                        kind: RefKind::Calls {
                            callee_expr: callee,
                        },
                        line: self.line,
                        provenance: "static_ast".to_string(),
                    });
                }
            }
            Expr::MethodCall(mc) => {
                let method = mc.method.to_string();
                let recv = expr_path_name(&mc.receiver);
                let callee_expr = match recv {
                    Some(r) => format!("{r}.{method}"),
                    None => method.clone(),
                };
                if matches!(method.as_str(), "get" | "post" | "put" | "delete" | "patch") {
                    if let Some(Expr::Lit(el)) = mc.args.first() {
                        if let Lit::Str(s) = &el.lit {
                            if let Some(url) = normalize_url_path(&s.value()) {
                                self.extraction.refs.push(UnresolvedRef {
                                    source_qn: self.fn_qn.to_string(),
                                    kind: RefKind::HttpCalls {
                                        method: Some(method.to_ascii_uppercase()),
                                        url_path: url,
                                    },
                                    line: self.line,
                                    provenance: "static_ast_http".to_string(),
                                });
                            }
                        }
                    }
                }
                self.extraction.refs.push(UnresolvedRef {
                    source_qn: self.fn_qn.to_string(),
                    kind: RefKind::Calls { callee_expr },
                    line: self.line,
                    provenance: "static_ast".to_string(),
                });
            }
            Expr::Lit(el) => {
                if let Lit::Str(s) = &el.lit {
                    extract_sql_refs_from_text(
                        self.fn_qn,
                        &s.value(),
                        self.line,
                        "rust_sql_literal",
                        &mut self.extraction.refs,
                    );
                }
            }
            _ => {}
        }
        visit::visit_expr(self, expr);
    }
}

fn is_public(vis: &Visibility) -> bool {
    matches!(vis, Visibility::Public(_))
}

fn has_test_attr(attrs: &[Attribute]) -> bool {
    attrs.iter().any(|a| {
        let s = quote_tokens_compact(a);
        s == "test" || s.ends_with("::test")
    })
}

fn quote_tokens_compact(attr: &Attribute) -> String {
    use syn::Meta;
    match &attr.meta {
        Meta::Path(p) => p
            .segments
            .iter()
            .map(|s| s.ident.to_string())
            .collect::<Vec<_>>()
            .join("::"),
        Meta::List(l) => {
            let p = l
                .path
                .segments
                .iter()
                .map(|s| s.ident.to_string())
                .collect::<Vec<_>>()
                .join("::");
            format!("{p}({})", l.tokens)
        }
        Meta::NameValue(nv) => nv
            .path
            .segments
            .iter()
            .map(|s| s.ident.to_string())
            .collect::<Vec<_>>()
            .join("::"),
    }
}

fn type_ident(ty: &Type) -> Option<String> {
    if let Type::Path(tp) = ty {
        tp.path.segments.last().map(|s| s.ident.to_string())
    } else {
        None
    }
}

fn expr_path_name(expr: &Expr) -> Option<String> {
    match expr {
        Expr::Path(p) => Some(
            p.path
                .segments
                .iter()
                .map(|s| s.ident.to_string())
                .collect::<Vec<_>>()
                .join("::"),
        ),
        Expr::Field(f) => {
            let base = expr_path_name(&f.base)?;
            if let syn::Member::Named(id) = &f.member {
                Some(format!("{base}.{id}"))
            } else {
                None
            }
        }
        _ => None,
    }
}

fn flatten_use_tree(
    tree: &UseTree,
    prefix: &mut Vec<String>,
    out: &mut Vec<(String, Option<String>, String)>,
) {
    match tree {
        UseTree::Path(p) => {
            prefix.push(p.ident.to_string());
            flatten_use_tree(&p.tree, prefix, out);
            prefix.pop();
        }
        UseTree::Name(n) => {
            let sym = n.ident.to_string();
            let mod_path = if prefix.is_empty() {
                sym.clone()
            } else {
                prefix.join("::")
            };
            out.push((mod_path, Some(sym.clone()), sym));
        }
        UseTree::Rename(r) => {
            let sym = r.ident.to_string();
            let local = r.rename.to_string();
            let mod_path = if prefix.is_empty() {
                sym.clone()
            } else {
                prefix.join("::")
            };
            out.push((mod_path, Some(sym), local));
        }
        UseTree::Glob(_) => {
            let mod_path = prefix.join("::");
            out.push((mod_path, None, "*".to_string()));
        }
        UseTree::Group(g) => {
            for item in &g.items {
                flatten_use_tree(item, prefix, out);
            }
        }
    }
}

fn recover_partial_rust(
    ctx: &ExtractContext<'_>,
    source: &str,
    extraction: &mut FileExtraction,
) -> usize {
    static RE_FN: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^\s*(pub(?:\([^)]*\))?\s+)?(?:async\s+)?fn\s+([A-Za-z_][A-Za-z0-9_]*)\s*\(")
            .expect("valid regex")
    });
    static RE_STRUCT: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^\s*(pub(?:\([^)]*\))?\s+)?(?:struct|enum|trait)\s+([A-Za-z_][A-Za-z0-9_]*)")
            .expect("valid regex")
    });
    let mut count = 0usize;
    for (idx, line) in source.lines().enumerate() {
        let ln = (idx + 1) as i64;
        if let Some(caps) = RE_FN.captures(line) {
            let is_pub = caps.get(1).is_some();
            let name = caps[2].to_string();
            extraction.nodes.push(ExtractedNode {
                label: "Function".to_string(),
                name: name.clone(),
                qualified_name: format!("{}.{name}", ctx.module_qn),
                file_path: ctx.rel_path.to_string(),
                start_line: ln,
                end_line: ln,
                props_json: r#"{"recovered":true}"#.to_string(),
                doc_text: format!("fn {name}"),
                is_exported: is_pub,
                signature: format!("fn {name}()"),
                parent_qn: Some(ctx.module_qn.to_string()),
                aliases: Vec::new(),
            });
            count += 1;
        } else if let Some(caps) = RE_STRUCT.captures(line) {
            let is_pub = caps.get(1).is_some();
            let name = caps[2].to_string();
            extraction.nodes.push(ExtractedNode {
                label: "Class".to_string(),
                name: name.clone(),
                qualified_name: format!("{}.{name}", ctx.module_qn),
                file_path: ctx.rel_path.to_string(),
                start_line: ln,
                end_line: ln,
                props_json: r#"{"recovered":true}"#.to_string(),
                doc_text: format!("type {name}"),
                is_exported: is_pub,
                signature: format!("type {name}"),
                parent_qn: Some(ctx.module_qn.to_string()),
                aliases: Vec::new(),
            });
            count += 1;
        }
    }
    count
}
