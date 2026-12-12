use crate::model::{
    base_file_and_module_nodes, extract_sql_refs_from_text, is_test_file_path, normalize_url_path,
    CoverageFault, ExtractContext, ExtractedNode, FileExtraction, ImportSpec, LanguageExtractor,
    LineIndex, RefKind, UnresolvedRef,
};
use oxc_allocator::Allocator;
use oxc_ast::ast::{
    Argument, BindingPattern, Class, ClassElement, Declaration, Expression, Function,
    ImportDeclarationSpecifier, MethodDefinitionKind, ModuleExportName, PropertyKey, Statement,
    VariableDeclaration, VariableDeclarationKind,
};
use oxc_parser::Parser;
use oxc_span::{GetSpan, SourceType};
use std::collections::HashSet;
use std::path::Path;

pub struct TypeScriptExtractor;

impl LanguageExtractor for TypeScriptExtractor {
    fn language_id(&self) -> &'static str {
        "typescript"
    }

    fn extensions(&self) -> &'static [&'static str] {
        &["ts", "mts", "cts", "tsx", "js", "mjs", "cjs", "jsx"]
    }

    fn extract(&self, ctx: &ExtractContext<'_>, source: &str) -> FileExtraction {
        let lang = match ctx.ext {
            "js" | "mjs" | "cjs" | "jsx" => "javascript",
            _ => "typescript",
        };
        let line_index = LineIndex::new(source);
        let total_lines = source.lines().count().max(1) as i64;

        let source_type = SourceType::from_path(Path::new(ctx.rel_path)).unwrap_or_else(|_| {
            if ctx.ext == "tsx" {
                SourceType::tsx()
            } else if ctx.ext == "jsx" {
                SourceType::jsx()
            } else if matches!(ctx.ext, "js" | "mjs" | "cjs") {
                SourceType::mjs()
            } else {
                SourceType::ts()
            }
        });

        let allocator = Allocator::default();
        let ret = Parser::new(&allocator, source, source_type).parse();

        let mut extraction = FileExtraction {
            lang: lang.to_string(),
            nodes: base_file_and_module_nodes(ctx, total_lines, lang),
            ..Default::default()
        };

        if ret.fatal_error {
            let detail = ret
                .diagnostics
                .iter()
                .map(|d| d.to_string())
                .collect::<Vec<_>>()
                .join("; ");
            extraction.fault = Some(CoverageFault::ParseUnusable {
                detail: if detail.is_empty() {
                    "fatal syntax error".to_string()
                } else {
                    detail
                },
            });
            return extraction;
        } else if !ret.diagnostics.is_empty() {
            let detail = ret
                .diagnostics
                .iter()
                .take(3)
                .map(|d| d.to_string())
                .collect::<Vec<_>>()
                .join("; ");
            extraction.fault = Some(CoverageFault::ParsePartial { detail });
        }

        let mut state = TsWalkState {
            ctx,
            source,
            lines: &line_index,
            extraction: &mut extraction,
            late_exports: HashSet::new(),
            seen_env_vars: HashSet::new(),
            seen_routes: HashSet::new(),
        };

        for stmt in &ret.program.body {
            state.visit_statement(stmt, ctx.module_qn, 0, false);
        }

        // Apply `export { foo, bar }` late export flags
        for node in &mut state.extraction.nodes {
            if state.late_exports.contains(&node.name) {
                node.is_exported = true;
            }
        }

        if is_test_file_path(ctx.rel_path) {
            state
                .extraction
                .test_symbols
                .insert(ctx.module_qn.to_string());
        }

        extraction
    }
}

struct TsWalkState<'a, 'b> {
    ctx: &'a ExtractContext<'a>,
    source: &'a str,
    lines: &'a LineIndex,
    extraction: &'b mut FileExtraction,
    late_exports: HashSet<String>,
    seen_env_vars: HashSet<String>,
    seen_routes: HashSet<String>,
}

impl<'a, 'b> TsWalkState<'a, 'b> {
    fn line_of(&self, offset: u32) -> i64 {
        self.lines.line_at_offset(offset as usize)
    }

    fn visit_statement(&mut self, stmt: &Statement<'_>, scope_qn: &str, depth: usize, exported: bool) {
        match stmt {
            Statement::ImportDeclaration(imp) => {
                let line = self.line_of(imp.span.start);
                let module_spec = imp.source.value.as_str().unwrap_or_default().to_string();
                match &imp.specifiers {
                    Some(specs) if !specs.is_empty() => {
                        for spec in specs {
                            match spec {
                                ImportDeclarationSpecifier::ImportSpecifier(s) => {
                                    let imported_name = module_export_name(&s.imported);
                                    let local_name = s.local.name.as_str().to_string();
                                    self.extraction.imports.push(ImportSpec {
                                        source_qn: self.ctx.module_qn.to_string(),
                                        module_specifier: module_spec.clone(),
                                        imported_symbol: Some(imported_name),
                                        local_name,
                                        line,
                                    });
                                }
                                ImportDeclarationSpecifier::ImportDefaultSpecifier(s) => {
                                    let local_name = s.local.name.as_str().to_string();
                                    self.extraction.imports.push(ImportSpec {
                                        source_qn: self.ctx.module_qn.to_string(),
                                        module_specifier: module_spec.clone(),
                                        imported_symbol: Some("default".to_string()),
                                        local_name,
                                        line,
                                    });
                                }
                                ImportDeclarationSpecifier::ImportNamespaceSpecifier(s) => {
                                    let local_name = s.local.name.as_str().to_string();
                                    self.extraction.imports.push(ImportSpec {
                                        source_qn: self.ctx.module_qn.to_string(),
                                        module_specifier: module_spec.clone(),
                                        imported_symbol: None,
                                        local_name,
                                        line,
                                    });
                                }
                            }
                        }
                    }
                    _ => {
                        self.extraction.imports.push(ImportSpec {
                            source_qn: self.ctx.module_qn.to_string(),
                            module_specifier: module_spec,
                            imported_symbol: None,
                            local_name: "*side_effect*".to_string(),
                            line,
                        });
                    }
                }
            }
            Statement::ExportDeclaration(exp) => {
                self.visit_declaration(&exp.declaration, scope_qn, depth, true);
            }
            Statement::ExportNamedDeclaration(exp) => {
                for spec in &exp.specifiers {
                    self.late_exports
                        .insert(module_export_name(&spec.local));
                }
            }
            Statement::ExportAllDeclaration(exp) => {
                let line = self.line_of(exp.span.start);
                self.extraction.imports.push(ImportSpec {
                    source_qn: self.ctx.module_qn.to_string(),
                    module_specifier: exp.source.value.as_str().unwrap_or_default().to_string(),
                    imported_symbol: None,
                    local_name: exp
                        .exported
                        .as_ref()
                        .map(module_export_name)
                        .unwrap_or_else(|| "*reexport*".to_string()),
                    line,
                });
            }
            Statement::ExportFromDeclaration(exp) => {
                let line = self.line_of(exp.span.start);
                let module_spec = exp.source.value.as_str().unwrap_or_default().to_string();
                for spec in &exp.specifiers {
                    let local = module_export_name(&spec.local);
                    let exported_name = module_export_name(&spec.exported);
                    self.extraction.imports.push(ImportSpec {
                        source_qn: self.ctx.module_qn.to_string(),
                        module_specifier: module_spec.clone(),
                        imported_symbol: Some(local),
                        local_name: exported_name,
                        line,
                    });
                }
            }
            Statement::ExportDefaultDeclaration(exp) => {
                use oxc_ast::ast::ExportDefaultDeclarationKind;
                match &exp.declaration {
                    ExportDefaultDeclarationKind::FunctionDeclaration(f) => {
                        self.extract_function(f, scope_qn, true, Some("default"));
                    }
                    ExportDefaultDeclarationKind::ClassDeclaration(c) => {
                        self.extract_class(c, scope_qn, true);
                    }
                    _ => {
                        if let Some(expr) = exp.declaration.as_expression() {
                            self.visit_expr(expr, scope_qn);
                        }
                    }
                }
            }
            Statement::FunctionDeclaration(f) => {
                self.extract_function(f, scope_qn, exported, None);
            }
            Statement::ClassDeclaration(c) => {
                self.extract_class(c, scope_qn, exported);
            }
            Statement::VariableDeclaration(v) => {
                self.extract_variable_decl(v, scope_qn, depth, exported);
            }
            Statement::ExpressionStatement(es) => {
                self.visit_expr(&es.expression, scope_qn);
            }
            Statement::BlockStatement(b) => {
                for inner in &b.body {
                    self.visit_statement(inner, scope_qn, depth + 1, false);
                }
            }
            Statement::IfStatement(ifs) => {
                self.visit_expr(&ifs.test, scope_qn);
                self.visit_statement(&ifs.consequent, scope_qn, depth + 1, false);
                if let Some(alt) = &ifs.alternate {
                    self.visit_statement(alt, scope_qn, depth + 1, false);
                }
            }
            Statement::ReturnStatement(ret) => {
                if let Some(arg) = &ret.argument {
                    self.visit_expr(arg, scope_qn);
                }
            }
            Statement::ThrowStatement(t) => {
                self.visit_expr(&t.argument, scope_qn);
            }
            Statement::TryStatement(ts) => {
                for inner in &ts.block.body {
                    self.visit_statement(inner, scope_qn, depth + 1, false);
                }
                if let Some(handler) = &ts.handler {
                    for inner in &handler.body.body {
                        self.visit_statement(inner, scope_qn, depth + 1, false);
                    }
                }
                if let Some(fin) = &ts.finalizer {
                    for inner in &fin.body {
                        self.visit_statement(inner, scope_qn, depth + 1, false);
                    }
                }
            }
            Statement::ForStatement(fs) => {
                self.visit_statement(&fs.body, scope_qn, depth + 1, false);
            }
            Statement::ForInStatement(fi) => {
                self.visit_expr(&fi.right, scope_qn);
                self.visit_statement(&fi.body, scope_qn, depth + 1, false);
            }
            Statement::ForOfStatement(fo) => {
                self.visit_expr(&fo.right, scope_qn);
                self.visit_statement(&fo.body, scope_qn, depth + 1, false);
            }
            Statement::WhileStatement(ws) => {
                self.visit_expr(&ws.test, scope_qn);
                self.visit_statement(&ws.body, scope_qn, depth + 1, false);
            }
            Statement::SwitchStatement(sw) => {
                self.visit_expr(&sw.discriminant, scope_qn);
                for case in &sw.cases {
                    for inner in &case.consequent {
                        self.visit_statement(inner, scope_qn, depth + 1, false);
                    }
                }
            }
            _ => {
                // Handle ExportDeclaration (`export const ...`, `export function ...`)
                if let Some(decl) = stmt.as_declaration() {
                    self.visit_declaration(decl, scope_qn, depth, exported);
                } else if let Statement::ExportNamedDeclaration(_) = stmt {
                    // already handled
                }
            }
        }
    }

    fn visit_declaration(
        &mut self,
        decl: &Declaration<'_>,
        scope_qn: &str,
        depth: usize,
        exported: bool,
    ) {
        match decl {
            Declaration::VariableDeclaration(v) => {
                self.extract_variable_decl(v, scope_qn, depth, exported)
            }
            Declaration::FunctionDeclaration(f) => {
                self.extract_function(f, scope_qn, exported, None)
            }
            Declaration::ClassDeclaration(c) => self.extract_class(c, scope_qn, exported),
            _ => {}
        }
    }

    fn extract_function(
        &mut self,
        f: &Function<'_>,
        scope_qn: &str,
        exported: bool,
        fallback_name: Option<&str>,
    ) {
        let Some(name) = f
            .id
            .as_ref()
            .map(|id| id.name.as_str().to_string())
            .or_else(|| fallback_name.map(str::to_string))
        else {
            if let Some(body) = &f.body {
                for stmt in &body.statements {
                    self.visit_statement(stmt, scope_qn, 1, false);
                }
            }
            return;
        };

        let start_line = self.line_of(f.span.start);
        let end_line = self.line_of(f.span.end);
        let qn = format!("{scope_qn}.{name}");
        let param_count = f.params.items.len();
        let async_prefix = if f.r#async { "async " } else { "" };
        let sig = format!("{async_prefix}fn {name}(/* {param_count} params */)");

        self.extraction.nodes.push(ExtractedNode {
            label: "Function".to_string(),
            name: name.clone(),
            qualified_name: qn.clone(),
            file_path: self.ctx.rel_path.to_string(),
            start_line,
            end_line,
            props_json: format!(r#"{{"async":{}}}"#, f.r#async),
            doc_text: sig.clone(),
            is_exported: exported,
            signature: sig,
            parent_qn: Some(scope_qn.to_string()),
            aliases: Vec::new(),
        });

        if is_test_file_path(self.ctx.rel_path) || name.starts_with("test_") {
            self.extraction.test_symbols.insert(qn.clone());
        }

        if let Some(body) = &f.body {
            for stmt in &body.statements {
                self.visit_statement(stmt, &qn, 1, false);
            }
        }
    }

    fn extract_class(&mut self, c: &Class<'_>, scope_qn: &str, exported: bool) {
        let Some(id) = &c.id else { return };
        let class_name = id.name.as_str().to_string();
        let class_qn = format!("{scope_qn}.{class_name}");
        let start_line = self.line_of(c.span.start);
        let end_line = self.line_of(c.span.end);

        self.extraction.nodes.push(ExtractedNode {
            label: "Class".to_string(),
            name: class_name.clone(),
            qualified_name: class_qn.clone(),
            file_path: self.ctx.rel_path.to_string(),
            start_line,
            end_line,
            props_json: format!(r#"{{"abstract":{}}}"#, c.r#abstract),
            doc_text: format!("class {class_name}"),
            is_exported: exported,
            signature: format!("class {class_name}"),
            parent_qn: Some(scope_qn.to_string()),
            aliases: Vec::new(),
        });

        for elem in &c.body.body {
            if let ClassElement::MethodDefinition(m) = elem {
                let method_name = match &m.key {
                    PropertyKey::StaticIdentifier(id) => id.name.as_str().to_string(),
                    PropertyKey::PrivateIdentifier(id) => format!("#{}", id.name.as_str()),
                    _ => continue,
                };
                let method_qn = format!("{class_qn}.{method_name}");
                let m_start = self.line_of(m.span.start);
                let m_end = self.line_of(m.span.end);
                let kind_str = match m.kind {
                    MethodDefinitionKind::Constructor => "constructor",
                    MethodDefinitionKind::Get => "get",
                    MethodDefinitionKind::Set => "set",
                    MethodDefinitionKind::Method => "method",
                };
                let sig = format!("{kind_str} {method_name}()");
                self.extraction.nodes.push(ExtractedNode {
                    label: "Method".to_string(),
                    name: method_name,
                    qualified_name: method_qn.clone(),
                    file_path: self.ctx.rel_path.to_string(),
                    start_line: m_start,
                    end_line: m_end,
                    props_json: format!(r#"{{"static":{},"kind":"{kind_str}"}}"#, m.r#static),
                    doc_text: sig.clone(),
                    is_exported: exported,
                    signature: sig,
                    parent_qn: Some(class_qn.clone()),
                    aliases: Vec::new(),
                });

                if let Some(body) = &m.value.body {
                    for stmt in &body.statements {
                        self.visit_statement(stmt, &method_qn, 1, false);
                    }
                }
            }
        }
    }

    fn extract_variable_decl(
        &mut self,
        v: &VariableDeclaration<'_>,
        scope_qn: &str,
        depth: usize,
        exported: bool,
    ) {
        let is_top_level = depth == 0;
        for decl in &v.declarations {
            let line = self.line_of(decl.span.start);
            let end_line = self.line_of(decl.span.end);
            let names = binding_names(&decl.id);

            // Detect CommonJS `const foo = require('./bar')`
            if let Some(Expression::CallExpression(call)) = &decl.init {
                if expr_name(&call.callee).as_deref() == Some("require") {
                    if let Some(Argument::StringLiteral(s)) = call.arguments.first() {
                        let spec = s.value.as_str().unwrap_or_default().to_string();
                        for name in &names {
                            self.extraction.imports.push(ImportSpec {
                                source_qn: self.ctx.module_qn.to_string(),
                                module_specifier: spec.clone(),
                                imported_symbol: None,
                                local_name: name.clone(),
                                line,
                            });
                        }
                    }
                }
            }

            // Detect arrow / function-expression bindings at module level or exported
            if (is_top_level || exported) && names.len() == 1 {
                let name = &names[0];
                if let Some(init) = &decl.init {
                    match init {
                        Expression::ArrowFunctionExpression(arrow) => {
                            let qn = format!("{scope_qn}.{name}");
                            let async_prefix = if arrow.r#async { "async " } else { "" };
                            let sig = format!("{async_prefix}const {name} = (...) =>");
                            self.extraction.nodes.push(ExtractedNode {
                                label: "Function".to_string(),
                                name: name.clone(),
                                qualified_name: qn.clone(),
                                file_path: self.ctx.rel_path.to_string(),
                                start_line: line,
                                end_line,
                                props_json: format!(r#"{{"arrow":true,"async":{}}}"#, arrow.r#async),
                                doc_text: sig.clone(),
                                is_exported: exported,
                                signature: sig,
                                parent_qn: Some(scope_qn.to_string()),
                                aliases: Vec::new(),
                            });
                            if let Some(fb) = arrow.body.as_function_body() {
                                for stmt in &fb.statements {
                                    self.visit_statement(stmt, &qn, depth + 1, false);
                                }
                            } else if let Some(expr) = arrow.body.as_expression() {
                                self.visit_expr(expr, &qn);
                            }
                            continue;
                        }
                        Expression::FunctionExpression(f) => {
                            self.extract_function(f, scope_qn, exported, Some(name));
                            continue;
                        }
                        _ => {}
                    }
                }
            }

            // Tiered Variable filtering:
            // Retain top-level/exported/constant/env/handler variables; drop block-local temporaries
            let env_ref = decl.init.as_ref().and_then(extract_process_env_name);
            let is_handler_or_app = decl
                .init
                .as_ref()
                .and_then(|e| self.source_slice(e.span().start, e.span().end))
                .is_some_and(|txt| {
                    txt.contains("express()")
                        || txt.contains("Router(")
                        || txt.contains("Fastify")
                        || txt.contains("Hono")
                });
            let should_keep =
                is_top_level || exported || env_ref.is_some() || is_handler_or_app || self.ctx.include_local_variables;

            if should_keep {
                let tier = if exported {
                    "exported"
                } else if env_ref.is_some() {
                    "env"
                } else if is_handler_or_app {
                    "handler"
                } else if is_top_level && v.kind == VariableDeclarationKind::Const {
                    "constant"
                } else if is_top_level {
                    "module"
                } else {
                    "local"
                };
                for name in &names {
                    let qn = format!("{scope_qn}.{name}");
                    self.extraction.nodes.push(ExtractedNode {
                        label: "Variable".to_string(),
                        name: name.clone(),
                        qualified_name: qn,
                        file_path: self.ctx.rel_path.to_string(),
                        start_line: line,
                        end_line,
                        props_json: format!(r#"{{"tier":"{tier}"}}"#),
                        doc_text: format!("{tier} {name}"),
                        is_exported: exported,
                        signature: format!("{tier} {name}"),
                        parent_qn: Some(scope_qn.to_string()),
                        aliases: Vec::new(),
                    });
                }
            }

            if let Some(init) = &decl.init {
                self.visit_expr(init, scope_qn);
            }
        }
    }

    fn source_slice(&self, start: u32, end: u32) -> Option<&'a str> {
        self.source.get(start as usize..end as usize)
    }

    fn record_env_var(&mut self, env_name: &str, scope_qn: &str, line: i64) {
        let qn = format!("env:{env_name}");
        if self.seen_env_vars.insert(qn.clone()) {
            self.extraction.nodes.push(ExtractedNode {
                label: "EnvVar".to_string(),
                name: env_name.to_string(),
                qualified_name: qn.clone(),
                file_path: self.ctx.rel_path.to_string(),
                start_line: line,
                end_line: line,
                props_json: r#"{"source":"process.env"}"#.to_string(),
                doc_text: format!("ENV {env_name}"),
                is_exported: false,
                signature: format!("env {env_name}"),
                parent_qn: Some(self.ctx.rel_path.to_string()),
                aliases: Vec::new(),
            });
        }
        self.extraction.refs.push(UnresolvedRef {
            source_qn: scope_qn.to_string(),
            kind: RefKind::Mentions { target_hint: qn },
            line,
            provenance: "env_access".to_string(),
        });
    }

    fn visit_expr(&mut self, expr: &Expression<'_>, scope_qn: &str) {
        if let Some(env_name) = extract_process_env_name(expr) {
            self.record_env_var(&env_name, scope_qn, self.line_of(expr.span().start));
        }

        match expr {
            Expression::StringLiteral(s) => {
                extract_sql_refs_from_text(
                    scope_qn,
                    s.value.as_str().unwrap_or_default(),
                    self.line_of(s.span.start),
                    "ts_sql_literal",
                    &mut self.extraction.refs,
                );
            }
            Expression::TemplateLiteral(t) => {
                let combined: String = t
                    .quasis
                    .iter()
                    .map(|q| q.value.raw.as_str())
                    .collect::<Vec<_>>()
                    .join(" ? ");
                extract_sql_refs_from_text(
                    scope_qn,
                    &combined,
                    self.line_of(t.span.start),
                    "ts_sql_template",
                    &mut self.extraction.refs,
                );
                for sub in &t.expressions {
                    self.visit_expr(sub, scope_qn);
                }
            }
            Expression::CallExpression(call) => {
                let line = self.line_of(call.span.start);
                self.handle_call_expr(call, scope_qn, line);
                self.visit_expr(&call.callee, scope_qn);
                for arg in &call.arguments {
                    if let Some(e) = arg.as_expression() {
                        self.visit_expr(e, scope_qn);
                    }
                }
            }
            Expression::NewExpression(ne) => {
                let line = self.line_of(ne.span.start);
                if let Some(name) = expr_name(&ne.callee) {
                    self.extraction.refs.push(UnresolvedRef {
                        source_qn: scope_qn.to_string(),
                        kind: RefKind::Calls { callee_expr: name },
                        line,
                        provenance: "static_ast".to_string(),
                    });
                }
                self.visit_expr(&ne.callee, scope_qn);
                for arg in &ne.arguments {
                    if let Some(e) = arg.as_expression() {
                        self.visit_expr(e, scope_qn);
                    }
                }
            }
            Expression::ArrowFunctionExpression(arrow) => {
                if let Some(fb) = arrow.body.as_function_body() {
                    for stmt in &fb.statements {
                        self.visit_statement(stmt, scope_qn, 1, false);
                    }
                } else if let Some(inner) = arrow.body.as_expression() {
                    self.visit_expr(inner, scope_qn);
                }
            }
            Expression::FunctionExpression(f) => {
                if let Some(body) = &f.body {
                    for stmt in &body.statements {
                        self.visit_statement(stmt, scope_qn, 1, false);
                    }
                }
            }
            Expression::AwaitExpression(aw) => self.visit_expr(&aw.argument, scope_qn),
            Expression::ParenthesizedExpression(p) => self.visit_expr(&p.expression, scope_qn),
            Expression::ChainExpression(ch) => {
                use oxc_ast::ast::ChainElement;
                match &ch.expression {
                    ChainElement::CallExpression(call) => {
                        let line = self.line_of(call.span.start);
                        self.handle_call_expr(call, scope_qn, line);
                        for arg in &call.arguments {
                            if let Some(e) = arg.as_expression() {
                                self.visit_expr(e, scope_qn);
                            }
                        }
                    }
                    ChainElement::StaticMemberExpression(m) => {
                        self.visit_expr(&m.object, scope_qn);
                    }
                    _ => {}
                }
            }
            Expression::AssignmentExpression(assign) => self.visit_expr(&assign.right, scope_qn),
            Expression::BinaryExpression(bin) => {
                self.visit_expr(&bin.left, scope_qn);
                self.visit_expr(&bin.right, scope_qn);
            }
            Expression::LogicalExpression(log) => {
                self.visit_expr(&log.left, scope_qn);
                self.visit_expr(&log.right, scope_qn);
            }
            Expression::ConditionalExpression(cond) => {
                self.visit_expr(&cond.test, scope_qn);
                self.visit_expr(&cond.consequent, scope_qn);
                self.visit_expr(&cond.alternate, scope_qn);
            }
            Expression::ArrayExpression(arr) => {
                for el in &arr.elements {
                    if let Some(e) = el.as_expression() {
                        self.visit_expr(e, scope_qn);
                    }
                }
            }
            Expression::ObjectExpression(obj) => {
                use oxc_ast::ast::ObjectPropertyKind;
                for prop in &obj.properties {
                    if let ObjectPropertyKind::ObjectProperty(op) = prop {
                        self.visit_expr(&op.value, scope_qn);
                    }
                }
            }
            Expression::StaticMemberExpression(m) => {
                self.visit_expr(&m.object, scope_qn);
            }
            _ => {}
        }
    }

    fn handle_call_expr(
        &mut self,
        call: &oxc_ast::ast::CallExpression<'_>,
        scope_qn: &str,
        line: i64,
    ) {
        let Some(callee) = expr_name(&call.callee) else {
            return;
        };

        // 1. Test runner blocks (`it`, `test`, `describe`)
        if matches!(callee.as_str(), "it" | "test" | "describe") {
            self.extraction.test_symbols.insert(scope_qn.to_string());
        }

        // 2. HTTP client calls: `fetch('/api/orders')`, `axios.get('/api/orders')`, `ky.post(...)`
        let lower = callee.to_ascii_lowercase();
        let http_client_method: Option<Option<&'static str>> = if lower == "fetch" {
            Some(None)
        } else if lower.ends_with(".get") && (lower.contains("axios") || lower.contains("http") || lower.contains("api")) {
            Some(Some("GET"))
        } else if lower.ends_with(".post") && (lower.contains("axios") || lower.contains("http") || lower.contains("api")) {
            Some(Some("POST"))
        } else if lower.ends_with(".put") && (lower.contains("axios") || lower.contains("http") || lower.contains("api")) {
            Some(Some("PUT"))
        } else if lower.ends_with(".delete") && (lower.contains("axios") || lower.contains("http") || lower.contains("api")) {
            Some(Some("DELETE"))
        } else if lower.ends_with(".patch") && (lower.contains("axios") || lower.contains("http") || lower.contains("api")) {
            Some(Some("PATCH"))
        } else {
            None
        };

        if let Some(method) = http_client_method {
            if let Some(first_str) = call.arguments.first().and_then(arg_as_url_string) {
                if let Some(url_path) = normalize_url_path(&first_str) {
                    self.extraction.refs.push(UnresolvedRef {
                        source_qn: scope_qn.to_string(),
                        kind: RefKind::HttpCalls {
                            method: method.map(str::to_string),
                            url_path,
                        },
                        line,
                        provenance: "static_ast_http".to_string(),
                    });
                }
            }
        }

        // 3. Express/Fastify/Hono route registration: `app.get('/api/orders', handler)`
        if let Some((obj, method_name)) = callee.rsplit_once('.') {
            let obj_lower = obj.to_ascii_lowercase();
            let is_router_obj = obj_lower.contains("app")
                || obj_lower.contains("router")
                || obj_lower.contains("server")
                || obj_lower.contains("fastify")
                || obj_lower.contains("hono");
            let upper_method = method_name.to_ascii_uppercase();
            if is_router_obj
                && matches!(
                    upper_method.as_str(),
                    "GET" | "POST" | "PUT" | "DELETE" | "PATCH" | "ALL"
                )
            {
                if let Some(first_str) = call.arguments.first().and_then(arg_as_url_string) {
                    if let Some(url_path) = normalize_url_path(&first_str) {
                        let route_qn = format!("route:{upper_method}:{url_path}");
                        if self.seen_routes.insert(route_qn.clone()) {
                            self.extraction.nodes.push(ExtractedNode {
                                label: "Route".to_string(),
                                name: format!("{upper_method} {url_path}"),
                                qualified_name: route_qn.clone(),
                                file_path: self.ctx.rel_path.to_string(),
                                start_line: line,
                                end_line: self.line_of(call.span.end),
                                props_json: format!(
                                    r#"{{"method":"{upper_method}","url_path":"{url_path}"}}"#
                                ),
                                doc_text: format!("{upper_method} {url_path}"),
                                is_exported: true,
                                signature: format!("{upper_method} {url_path}"),
                                parent_qn: Some(self.ctx.module_qn.to_string()),
                                aliases: vec![url_path.clone()],
                            });
                        }
                        if let Some(handler_arg) = call.arguments.get(1).and_then(|a| a.as_expression()) {
                            if let Some(handler_name) = expr_name(handler_arg) {
                                self.extraction.refs.push(UnresolvedRef {
                                    source_qn: route_qn,
                                    kind: RefKind::RouteHandler {
                                        route_qn: format!("route:{upper_method}:{url_path}"),
                                        handler_hint: handler_name,
                                    },
                                    line,
                                    provenance: "http_route_registration".to_string(),
                                });
                            }
                        }
                    }
                }
            }
        }

        // 4. Prisma ORM pattern: `prisma.order.findMany(...)` / `prisma.order.create(...)`
        let parts: Vec<&str> = callee.split('.').collect();
        if parts.len() >= 3 && parts[parts.len() - 3].eq_ignore_ascii_case("prisma") {
            let model = parts[parts.len() - 2].to_string();
            let op = parts[parts.len() - 1];
            if matches!(
                op,
                "findMany" | "findUnique" | "findFirst" | "count" | "aggregate"
            ) {
                self.extraction.refs.push(UnresolvedRef {
                    source_qn: scope_qn.to_string(),
                    kind: RefKind::ReadsTable { table_name: model },
                    line,
                    provenance: "prisma_orm".to_string(),
                });
            } else if matches!(
                op,
                "create" | "createMany" | "update" | "updateMany" | "delete" | "deleteMany" | "upsert"
            ) {
                self.extraction.refs.push(UnresolvedRef {
                    source_qn: scope_qn.to_string(),
                    kind: RefKind::WritesTable { table_name: model },
                    line,
                    provenance: "prisma_orm".to_string(),
                });
            }
        }

        // 5. General CALLS edge
        self.extraction.refs.push(UnresolvedRef {
            source_qn: scope_qn.to_string(),
            kind: RefKind::Calls {
                callee_expr: callee,
            },
            line,
            provenance: "static_ast".to_string(),
        });
    }
}

fn module_export_name(name: &ModuleExportName<'_>) -> String {
    match name {
        ModuleExportName::IdentifierName(id) => id.name.as_str().to_string(),
        ModuleExportName::IdentifierReference(id) => id.name.as_str().to_string(),
        ModuleExportName::StringLiteral(s) => s.value.as_str().unwrap_or_default().to_string(),
    }
}

fn binding_names(pattern: &BindingPattern<'_>) -> Vec<String> {
    let mut out = Vec::new();
    match pattern {
        BindingPattern::BindingIdentifier(id) => out.push(id.name.as_str().to_string()),
        BindingPattern::ObjectPattern(obj) => {
            for prop in &obj.properties {
                out.extend(binding_names(&prop.value));
            }
            if let Some(rest) = &obj.rest {
                out.extend(binding_names(&rest.argument));
            }
        }
        BindingPattern::ArrayPattern(arr) => {
            for elem in arr.elements.iter().flatten() {
                out.extend(binding_names(elem));
            }
            if let Some(rest) = &arr.rest {
                out.extend(binding_names(&rest.argument));
            }
        }
        BindingPattern::AssignmentPattern(ap) => {
            out.extend(binding_names(&ap.left));
        }
    }
    out
}

fn expr_name(expr: &Expression<'_>) -> Option<String> {
    match expr {
        Expression::Identifier(id) => Some(id.name.as_str().to_string()),
        Expression::ThisExpression(_) => Some("this".to_string()),
        Expression::StaticMemberExpression(m) => {
            let obj = expr_name(&m.object)?;
            Some(format!("{obj}.{}", m.property.name.as_str()))
        }
        Expression::ParenthesizedExpression(p) => expr_name(&p.expression),
        Expression::TSNonNullExpression(n) => expr_name(&n.expression),
        Expression::TSAsExpression(a) => expr_name(&a.expression),
        Expression::AwaitExpression(a) => expr_name(&a.argument),
        _ => None,
    }
}

fn extract_process_env_name(expr: &Expression<'_>) -> Option<String> {
    if let Expression::StaticMemberExpression(m) = expr {
        if expr_name(&m.object).as_deref() == Some("process.env") {
            return Some(m.property.name.as_str().to_string());
        }
    }
    None
}

fn arg_as_url_string(arg: &Argument<'_>) -> Option<String> {
    let expr = arg.as_expression()?;
    match expr {
        Expression::StringLiteral(s) => s.value.as_str().map(str::to_string),
        Expression::TemplateLiteral(t) => {
            // Reconstruct `/api/orders/${id}` -> `/api/orders/{param}`
            let mut out = String::new();
            for (i, q) in t.quasis.iter().enumerate() {
                out.push_str(q.value.raw.as_str());
                if i < t.expressions.len() {
                    out.push_str("{param}");
                }
            }
            Some(out)
        }
        _ => None,
    }
}
