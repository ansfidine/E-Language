//! Semantic analysis (M04.1): symbol tables, scopes, resolution and
//! entry-point/signature validation.
//!
//! Type checking, conversions, arithmetic and string semantics are
//! deliberately **not** implemented here; they are gated by ADR-009…018.

use ec_ast as ast;
use ec_diagnostics::{Diagnostics, Locale, Span};
use ec_types::{TypeId, TypeTable};

use crate::hir::{
    HirAssign, HirAssignTarget, HirBlock, HirDefine, HirExpr, HirFunction, HirInclude, HirParam,
    HirProgram, HirReturn, HirStmt, HirType,
};
use crate::messages::SemanticMessage;
use crate::symbols::{ScopeId, ScopeKind, SymbolId, SymbolKind, SymbolTable};

/// Outcome of semantic analysis.
#[derive(Debug)]
pub struct SemanticOutput {
    /// Resolved HIR prepared for M04.2 type checking.
    pub program: HirProgram,
    /// Symbol table used by the HIR.
    pub symbols: SymbolTable,
    /// Pending type-syntax table.
    pub types: TypeTable,
    /// Localized semantic diagnostics.
    pub diagnostics: Diagnostics,
}

/// Analyze a parsed program.
pub fn analyze(program: &ast::Program, diagnostic_locale: Locale) -> SemanticOutput {
    let mut analyzer = Analyzer::new(diagnostic_locale);
    let program_scope = analyzer.symbols.program_scope();
    for item in &program.items {
        analyzer.analyze_item(item, program_scope);
    }
    SemanticOutput {
        program: HirProgram {
            language: program.language,
            includes: analyzer.includes,
            functions: analyzer.functions,
        },
        symbols: analyzer.symbols,
        types: analyzer.types,
        diagnostics: analyzer.diagnostics,
    }
}

struct Analyzer {
    locale: Locale,
    symbols: SymbolTable,
    types: TypeTable,
    diagnostics: Diagnostics,
    includes: Vec<HirInclude>,
    functions: Vec<HirFunction>,
}

impl Analyzer {
    fn new(locale: Locale) -> Self {
        Self {
            locale,
            symbols: SymbolTable::new(),
            types: TypeTable::new(),
            diagnostics: Diagnostics::new(),
            includes: Vec::new(),
            functions: Vec::new(),
        }
    }

    fn analyze_item(&mut self, item: &ast::Item, program_scope: ScopeId) {
        match item {
            ast::Item::Include(include) => self.includes.push(HirInclude {
                path: include.path.clone(),
                span: include.span,
            }),
            ast::Item::Function(function) => {
                let hir = self.analyze_function(function, program_scope);
                self.functions.push(hir);
            }
        }
    }

    fn analyze_function(
        &mut self,
        function: &ast::FunctionDecl,
        program_scope: ScopeId,
    ) -> HirFunction {
        let kind = if function.is_entry_point {
            SymbolKind::EntryPoint
        } else {
            SymbolKind::Function
        };
        let symbol = self.declare_symbol(
            program_scope,
            &function.name,
            kind,
            function.name_span,
            None,
        );

        let function_scope = self.symbols.new_scope(program_scope, ScopeKind::Function);
        let mut params = Vec::with_capacity(function.params.len());
        for param in &function.params {
            let ty = self.lower_type(&param.ty);
            let param_symbol = self.declare_symbol(
                function_scope,
                &param.name,
                SymbolKind::Parameter,
                param.name_span,
                Some(ty.id),
            );
            params.push(HirParam {
                symbol: param_symbol,
                name: param.name.clone(),
                ty,
                is_array: param.is_array,
                span: param.span,
            });
        }

        let return_type = function.return_type.as_ref().map(|ty| self.lower_type(ty));
        let body = self.analyze_block_in_scope(&function.body, function_scope);

        if function.is_entry_point {
            self.validate_entry_point(function.name_span, &params);
        }

        HirFunction {
            symbol,
            name: function.name.clone(),
            is_entry_point: function.is_entry_point,
            name_span: function.name_span,
            params,
            return_type,
            body,
            span: function.span,
        }
    }

    fn lower_type(&mut self, syntax: &ast::TypeRef) -> HirType {
        let cloned = syntax.clone();
        let id = self.types.allocate(cloned.clone());
        HirType { id, syntax: cloned }
    }

    fn declare_symbol(
        &mut self,
        scope: ScopeId,
        name: &str,
        kind: SymbolKind,
        span: Span,
        type_id: Option<TypeId>,
    ) -> SymbolId {
        match self.symbols.declare(scope, name, kind, span, type_id) {
            Ok(id) => id,
            Err(existing) => {
                self.report(
                    SemanticMessage::DuplicateDeclaration {
                        name: name.to_string(),
                        category: kind,
                    },
                    span,
                );
                existing
            }
        }
    }

    fn analyze_block(&mut self, block: &ast::Block, parent: ScopeId) -> HirBlock {
        let scope = self.symbols.new_scope(parent, ScopeKind::Block);
        self.analyze_block_in_scope(block, scope)
    }

    fn analyze_block_in_scope(&mut self, block: &ast::Block, scope: ScopeId) -> HirBlock {
        let mut statements = Vec::with_capacity(block.statements.len());
        for statement in &block.statements {
            statements.push(self.analyze_statement(statement, scope));
        }
        HirBlock {
            scope,
            statements,
            span: block.span,
        }
    }

    fn analyze_statement(&mut self, statement: &ast::Stmt, scope: ScopeId) -> HirStmt {
        match statement {
            ast::Stmt::Block(block) => HirStmt::Block(self.analyze_block(block, scope)),
            ast::Stmt::Define(define) => {
                let ty = self.lower_type(&define.ty);
                let symbol = self.declare_symbol(
                    scope,
                    &define.name,
                    SymbolKind::Variable,
                    define.name_span,
                    Some(ty.id),
                );
                let value = self.analyze_expr(&define.value, scope);
                HirStmt::Define(HirDefine {
                    symbol,
                    name: define.name.clone(),
                    ty,
                    value,
                    span: define.span,
                })
            }
            ast::Stmt::Assign(assign) => {
                let target = self.analyze_assign_target(&assign.target, scope);
                let value = self.analyze_expr(&assign.value, scope);
                HirStmt::Assign(HirAssign {
                    target,
                    value,
                    span: assign.span,
                })
            }
            ast::Stmt::Display(display) => {
                HirStmt::Display(self.analyze_expr(&display.value, scope))
            }
            ast::Stmt::Return(ret) => {
                let value = ret
                    .value
                    .as_ref()
                    .map(|expression| self.analyze_expr(expression, scope));
                HirStmt::Return(HirReturn {
                    value,
                    span: ret.span,
                })
            }
        }
    }

    fn analyze_assign_target(
        &mut self,
        target: &ast::AssignTarget,
        scope: ScopeId,
    ) -> HirAssignTarget {
        match target {
            ast::AssignTarget::Variable { name, span } => {
                let symbol = self.resolve(scope, name, *span);
                HirAssignTarget::Variable {
                    name: name.clone(),
                    symbol,
                    span: *span,
                }
            }
            ast::AssignTarget::PointerValue { operand, span } => HirAssignTarget::PointerValue {
                operand: Box::new(self.analyze_expr(operand, scope)),
                span: *span,
            },
        }
    }

    fn analyze_expr(&mut self, expression: &ast::Expr, scope: ScopeId) -> HirExpr {
        match expression {
            ast::Expr::IntegerLiteral { text, span } => HirExpr::IntegerLiteral {
                text: text.clone(),
                span: *span,
            },
            ast::Expr::StringLiteral { value, span } => HirExpr::StringLiteral {
                value: value.clone(),
                span: *span,
            },
            ast::Expr::Identifier { name, span } => {
                let symbol = self.resolve(scope, name, *span);
                HirExpr::Identifier {
                    name: name.clone(),
                    symbol,
                    span: *span,
                }
            }
            ast::Expr::PointerAddress { operand, span } => HirExpr::PointerAddress {
                operand: Box::new(self.analyze_expr(operand, scope)),
                span: *span,
            },
            ast::Expr::PointerValue { operand, span } => HirExpr::PointerValue {
                operand: Box::new(self.analyze_expr(operand, scope)),
                span: *span,
            },
            ast::Expr::Parenthesized { inner, span } => HirExpr::Parenthesized {
                inner: Box::new(self.analyze_expr(inner, scope)),
                span: *span,
            },
        }
    }

    fn resolve(&mut self, scope: ScopeId, name: &str, span: Span) -> Option<SymbolId> {
        match self.symbols.lookup(scope, name) {
            Some(id) => Some(id),
            None => {
                self.report(
                    SemanticMessage::UndefinedIdentifier {
                        name: name.to_string(),
                    },
                    span,
                );
                None
            }
        }
    }

    fn validate_entry_point(&mut self, name_span: Span, params: &[HirParam]) {
        if params.is_empty() {
            return;
        }
        if params.len() != 2 {
            self.report(
                SemanticMessage::EntryPointParameterCount {
                    found: params.len(),
                },
                name_span,
            );
            return;
        }
        if params[0].ty.syntax.kind != ast::TypeKind::Integer {
            self.report(
                SemanticMessage::EntryPointFirstParameterType,
                params[0].span,
            );
        }
        let second = &params[1];
        if second.ty.syntax.kind != ast::TypeKind::String || !second.is_array {
            self.report(SemanticMessage::EntryPointSecondParameterType, second.span);
        }
    }

    fn report(&mut self, message: SemanticMessage, span: impl Into<Option<Span>>) {
        self.diagnostics
            .push(message.to_diagnostic(self.locale, span));
    }
}

#[cfg(test)]
mod tests {
    use ec_ast::TypeKind;
    use ec_diagnostics::Locale;
    use ec_types::TypeSlot;

    use super::{analyze, SemanticOutput};
    use crate::hir::{HirAssign, HirAssignTarget, HirStmt};
    use crate::symbols::SymbolKind;

    fn analyze_source(source: &str) -> SemanticOutput {
        let lexed = ec_lexer::lex_str(source);
        assert!(
            lexed.diagnostics.is_empty(),
            "lexical diagnostics: {:?}",
            lexed.diagnostics
        );
        let parsed = ec_parser::parse(source, lexed.tokens, lexed.mode, lexed.diagnostic_locale);
        assert!(
            parsed.diagnostics.is_empty(),
            "parser diagnostics: {:?}",
            parsed.diagnostics
        );
        analyze(&parsed.program, lexed.diagnostic_locale)
    }

    fn codes(output: &SemanticOutput) -> Vec<&'static str> {
        output.diagnostics.iter().map(|d| d.code).collect()
    }

    #[test]
    fn valid_entry_point_forms_have_no_diagnostics() {
        let sources = [
            "@lang en;\nfunction main() { display 1; return 0; }\n",
            "@lang fr;\nfonction principal(vide) { afficher 1; returner 0; }\n",
            "@lang fr;\nfonction principal(entier argumentC, texte argumentV[]) { returner 0; }\n",
            "@lang en;\nfunction main(integer argumentC, string argumentV[]) { return 0; }\n",
        ];
        for source in sources {
            let output = analyze_source(source);
            assert!(
                output.diagnostics.is_empty(),
                "unexpected diagnostics for {source:?}: {:?}",
                output.diagnostics
            );
        }
    }

    #[test]
    fn header_free_hello_analyzes_and_includes_are_preserved() {
        let hello =
            analyze_source("@lang en;\nfunction main() { display \"Hello, World!\"; return 0; }\n");
        assert!(hello.diagnostics.is_empty());
        assert_eq!(hello.program.functions.len(), 1);
        assert!(hello.program.includes.is_empty());

        let with_include = analyze_source(
            "@lang en;\n#include<lib.eh>\nfunction main() { display 1; return 0; }\n",
        );
        assert!(with_include.diagnostics.is_empty());
        assert_eq!(with_include.program.includes.len(), 1);
        assert_eq!(with_include.program.includes[0].path, "lib.eh");
        assert!(!with_include.program.includes[0].span.is_empty());
    }

    #[test]
    fn undefined_identifiers_are_localized() {
        let french =
            analyze_source("@lang fr;\nfonction principal() { afficher inconnu; returner 0; }\n");
        assert_eq!(codes(&french), vec!["E-S0002"]);
        assert!(french.diagnostics.as_slice()[0]
            .message
            .contains("non défini"));

        let english = analyze_source("@lang en;\nfunction main() { display unknown; return 0; }\n");
        assert_eq!(codes(&english), vec!["E-S0002"]);
        assert!(english.diagnostics.as_slice()[0]
            .message
            .contains("undefined identifier"));
    }

    #[test]
    fn duplicate_variables_parameters_and_functions_are_reported() {
        let variable = analyze_source(
            "@lang en;\nfunction main() { define integer x = 1; define integer x = 2; return 0; }\n",
        );
        assert_eq!(codes(&variable), vec!["E-S0001"]);
        assert!(variable.diagnostics.as_slice()[0]
            .message
            .contains("duplicate variable `x`"));

        let parameter =
            analyze_source("@lang en;\nfunction integer f(integer a, integer a) { return 0; }\n");
        assert_eq!(codes(&parameter), vec!["E-S0001"]);
        assert!(parameter.diagnostics.as_slice()[0]
            .message
            .contains("duplicate parameter `a`"));

        let parameter_local = analyze_source(
            "@lang en;\nfunction integer f(integer x) { define integer x = 1; return 0; }\n",
        );
        assert_eq!(codes(&parameter_local), vec!["E-S0001"]);

        let function = analyze_source(
            "@lang en;\nfunction integer f() { return 0; }\nfunction integer f() { return 1; }\n",
        );
        assert_eq!(codes(&function), vec!["E-S0001"]);
        assert!(function.diagnostics.as_slice()[0]
            .message
            .contains("duplicate function `f`"));
    }

    #[test]
    fn nested_scopes_resolve_outer_names_and_shadowing_is_pending_but_allowed() {
        let output = analyze_source(
            "@lang en;\nfunction main() { define integer x = 1; { define integer x = 2; display x; } return 0; }\n",
        );
        assert!(output.diagnostics.is_empty(), "{:?}", output.diagnostics);
        let x_symbols = output
            .symbols
            .symbols()
            .iter()
            .filter(|symbol| symbol.name == "x")
            .count();
        assert_eq!(x_symbols, 2);
    }

    #[test]
    fn entry_point_parameter_count_is_validated() {
        let output = analyze_source("@lang en;\nfunction main(integer only) { return 0; }\n");
        assert_eq!(codes(&output), vec!["E-S0003"]);
        assert!(output.diagnostics.as_slice()[0].message.contains("found 1"));
    }

    #[test]
    fn entry_point_parameter_types_are_validated() {
        let first = analyze_source(
            "@lang fr;\nfonction principal(texte argumentC, texte argumentV[]) { returner 0; }\n",
        );
        assert_eq!(codes(&first), vec!["E-S0004"]);
        assert!(first.diagnostics.as_slice()[0]
            .message
            .contains("premier paramètre"));

        let second = analyze_source(
            "@lang en;\nfunction main(integer argumentC, string argumentV) { return 0; }\n",
        );
        assert_eq!(codes(&second), vec!["E-S0004"]);
        assert!(second.diagnostics.as_slice()[0]
            .message
            .contains("array of `string`"));

        let wrong_kind = analyze_source(
            "@lang en;\nfunction main(integer argumentC, integer argumentV[]) { return 0; }\n",
        );
        assert_eq!(codes(&wrong_kind), vec!["E-S0004"]);
    }

    #[test]
    fn pointer_program_resolves_and_keeps_pointer_assignment() {
        let output = analyze_source(
            "@lang en;\nfunction main() {\n    define integer age = 19;\n    define Pointer<integer> ptr = PointerAddress(age);\n    PointerValue(ptr) = 20;\n    display age;\n    return 0;\n}\n",
        );
        assert!(output.diagnostics.is_empty(), "{:?}", output.diagnostics);
        let function = &output.program.functions[0];
        let has_pointer_assignment = function.body.statements.iter().any(|statement| {
            matches!(
                statement,
                HirStmt::Assign(HirAssign {
                    target: HirAssignTarget::PointerValue { .. },
                    ..
                })
            )
        });
        assert!(has_pointer_assignment);
    }

    #[test]
    fn type_ids_are_allocated_for_written_types() {
        let output =
            analyze_source("@lang en;\nfunction main() { define integer x = 1; return 0; }\n");
        assert!(output.diagnostics.is_empty());
        assert_eq!(output.types.len(), 1);
        let x = output
            .symbols
            .symbols()
            .iter()
            .find(|symbol| symbol.name == "x")
            .expect("x symbol");
        let type_id = x.type_id.expect("variable type id");
        match output.types.get(type_id).expect("type slot") {
            TypeSlot::PendingSyntax(syntax) => assert_eq!(syntax.kind, TypeKind::Integer),
        }
    }

    #[test]
    fn symbol_categories_are_recorded() {
        let output = analyze_source(
            "@lang en;\nfunction main(integer argumentC, string argumentV[]) { define integer x = 1; return 0; }\n",
        );
        assert!(output.diagnostics.is_empty());
        let entry = output
            .symbols
            .symbols()
            .iter()
            .find(|symbol| symbol.kind == SymbolKind::EntryPoint)
            .expect("entry point");
        assert_eq!(entry.name, "main");
        assert_eq!(
            output
                .symbols
                .symbols()
                .iter()
                .filter(|symbol| symbol.kind == SymbolKind::Parameter)
                .count(),
            2
        );
        assert!(output
            .symbols
            .symbols()
            .iter()
            .any(|symbol| symbol.kind == SymbolKind::Variable && symbol.name == "x"));
    }

    #[test]
    fn missing_entry_point_is_not_yet_an_error() {
        // Project/library files without an entry point must not be rejected until
        // the project/library distinction is approved.
        let output = analyze_source("@lang en;\nfunction integer helper() { return 1; }\n");
        assert!(output.diagnostics.is_empty());
        assert_eq!(output.program.functions.len(), 1);
    }

    #[test]
    fn include_resolution_is_not_performed_yet() {
        let output = analyze_source(
            "@lang en;\n#include<does-not-exist.eh>\nfunction main() { display 1; return 0; }\n",
        );
        assert!(output.diagnostics.is_empty());
        assert_eq!(output.program.includes[0].path, "does-not-exist.eh");
    }

    #[test]
    fn semantic_codes_match_across_languages() {
        let french =
            analyze_source("@lang fr;\nfonction principal() { afficher inconnu; returner 0; }\n");
        let english = analyze_source("@lang en;\nfunction main() { display unknown; return 0; }\n");
        assert_eq!(codes(&french), codes(&english));
        assert_eq!(codes(&french), vec!["E-S0002"]);
        assert_ne!(
            french.diagnostics.as_slice()[0].message,
            english.diagnostics.as_slice()[0].message
        );
        assert_eq!(
            french.diagnostics.as_slice()[0].severity,
            english.diagnostics.as_slice()[0].severity
        );
        assert_eq!(
            french.diagnostics.as_slice()[0].code,
            english.diagnostics.as_slice()[0].code
        );
    }

    #[test]
    fn large_symbol_tables_are_supported_deterministically() {
        let mut body = String::new();
        for index in 0..500 {
            body.push_str(&format!("    define integer v{index} = 1;\n"));
        }
        let source = format!("@lang en;\nfunction main() {{\n{body}    return 0;\n}}\n");
        let first = analyze_source(&source);
        let second = analyze_source(&source);
        assert!(first.diagnostics.is_empty(), "{:?}", first.diagnostics);
        assert!(
            first
                .symbols
                .symbols()
                .iter()
                .filter(|symbol| symbol.kind == SymbolKind::Variable)
                .count()
                >= 500
        );
        assert_eq!(first.symbols.len(), second.symbols.len());
        assert_eq!(first.types.len(), second.types.len());
        let first_names: Vec<_> = first.symbols.symbols().iter().map(|s| &s.name).collect();
        let second_names: Vec<_> = second.symbols.symbols().iter().map(|s| &s.name).collect();
        assert_eq!(first_names, second_names);
    }

    #[test]
    fn locale_is_respected_for_semantic_messages() {
        let french = analyze(
            &ec_parser::parse(
                "@lang fr;\nfonction principal() { afficher inconnu; returner 0; }\n",
                ec_lexer::lex_str(
                    "@lang fr;\nfonction principal() { afficher inconnu; returner 0; }\n",
                )
                .tokens,
                ec_lexer::LanguageMode::French,
                Locale::French,
            )
            .program,
            Locale::French,
        );
        assert!(french.diagnostics.as_slice()[0]
            .message
            .contains("non défini"));
    }
}
