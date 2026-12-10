//! Semantic analysis and type checking (M04.1/M04.2).
//!
//! Supported: primitives, pointers, typed HIR, symbol resolution, entry-point
//! and function signatures, arithmetic expressions with C17 precedence,
//! context-sensitive literals, checked constant arithmetic, conversions,
//! function calls and the integer ELib Prelude.
//!
//! Deferred: runtime overflow checks (M05), string ownership/allocation,
//! include/module resolution, general arrays, control flow, structures,
//! file I/O, code generation.

use std::collections::HashMap;

use ec_ast as ast;
use ec_diagnostics::{Diagnostics, Locale, Span};
use ec_lexer::LanguageMode;
use ec_types::{FunctionSignature, Primitive, TypeId, TypeKind, TypeTable};

use crate::hir::{
    HirAssign, HirAssignTarget, HirBlock, HirBreak, HirContinue, HirDefine, HirDoWhile,
    HirElseBranch, HirExpr, HirExprKind, HirFor, HirForInitializer, HirFunction, HirIf, HirInclude,
    HirParam, HirProgram, HirReturn, HirStmt, HirWhile,
};
use crate::messages::{LoopControl, PointerProblem, SemanticMessage, TypeContext};
use crate::prelude::PRELUDE_EXPORTS;
use crate::symbols::{ScopeId, ScopeKind, SymbolId, SymbolKind, SymbolTable};

/// Semantic-analysis options.
#[derive(Debug, Clone, Copy, Default)]
pub struct SemanticOptions {
    /// Emit an optional warning when a declaration shadows an outer one (ADR-020).
    pub shadowing_warning: bool,
}

/// Outcome of semantic analysis.
#[derive(Debug)]
pub struct SemanticOutput {
    /// Fully typed HIR for the supported subset.
    pub program: HirProgram,
    /// Symbol table (including the Prelude scope).
    pub symbols: SymbolTable,
    /// Semantic type table.
    pub types: TypeTable,
    /// Function signatures by canonical symbol.
    pub signatures: HashMap<SymbolId, FunctionSignature>,
    /// Localized semantic/type diagnostics.
    pub diagnostics: Diagnostics,
}

/// Analyze a parsed program with default options.
pub fn analyze(program: &ast::Program, diagnostic_locale: Locale) -> SemanticOutput {
    analyze_with_options(program, diagnostic_locale, SemanticOptions::default())
}

/// Analyze a parsed program with explicit options.
pub fn analyze_with_options(
    program: &ast::Program,
    diagnostic_locale: Locale,
    options: SemanticOptions,
) -> SemanticOutput {
    Analyzer::new(diagnostic_locale, options, program.language).run(program)
}

/// Analyze the Prelude source without injecting the Prelude into itself.
///
/// This is the bootstrap mode used to validate/compile `elib/prelude/arithmetic.e`.
pub fn analyze_without_prelude(
    program: &ast::Program,
    diagnostic_locale: Locale,
) -> SemanticOutput {
    Analyzer::new_without_prelude(diagnostic_locale, SemanticOptions::default()).run(program)
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum ConstValue {
    Int(i128),
    Float(f64),
    Char(char),
}

/// Statically tracked pointer provenance for local-address escape checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PointerOrigin {
    /// The pointer value currently points at this local variable/parameter.
    Local(SymbolId),
    /// The pointer came from a caller or was initialized from an external value.
    Caller,
    /// Provenance is unknown (for example a pointer-returning call).
    Unknown,
    /// At least one control-flow path may contain a local address.
    MayLocal,
}

struct FunctionHeader<'a> {
    function: &'a ast::FunctionDecl,
    symbol: SymbolId,
    param_types: Vec<TypeId>,
    return_type: TypeId,
}

struct Analyzer {
    locale: Locale,
    options: SemanticOptions,
    symbols: SymbolTable,
    types: TypeTable,
    signatures: HashMap<SymbolId, FunctionSignature>,
    diagnostics: Diagnostics,
    includes: Vec<HirInclude>,
    functions: Vec<HirFunction>,
    prelude_scope: ScopeId,
    program_scope: ScopeId,
    pointer_origins: HashMap<SymbolId, PointerOrigin>,
    loop_depth: usize,
}

impl Analyzer {
    fn new(locale: Locale, options: SemanticOptions, language: LanguageMode) -> Self {
        let mut analyzer = Self::new_without_prelude(locale, options);
        analyzer.inject_prelude(language);
        analyzer
    }

    fn new_without_prelude(locale: Locale, options: SemanticOptions) -> Self {
        let (symbols, prelude_scope, program_scope) = SymbolTable::new_with_prelude();
        Self {
            locale,
            options,
            symbols,
            types: TypeTable::new(),
            signatures: HashMap::new(),
            diagnostics: Diagnostics::new(),
            includes: Vec::new(),
            functions: Vec::new(),
            prelude_scope,
            program_scope,
            pointer_origins: HashMap::new(),
            loop_depth: 0,
        }
    }

    fn inject_prelude(&mut self, language: LanguageMode) {
        for export in PRELUDE_EXPORTS {
            debug_assert!(export.canonical.starts_with("elib.prelude."));
            let params: Vec<TypeId> = export
                .params
                .iter()
                .map(|primitive| self.types.primitive(*primitive))
                .collect();
            let return_type = self.types.primitive(export.return_type);
            let signature = FunctionSignature {
                params,
                return_type,
            };
            // The implementation symbol uses the canonical identity (contains
            // dots, so it can never be written as an EC identifier).
            let implementation = match self.symbols.declare(
                self.prelude_scope,
                export.canonical,
                SymbolKind::Function,
                Span::empty(0),
                None,
            ) {
                Ok(symbol) => symbol,
                Err(_) => continue,
            };
            self.signatures.insert(implementation, signature.clone());

            // Only the active language's public name is exposed (ADR-020). The
            // opposite-language alias must not resolve in this mode.
            let public_name = match language {
                LanguageMode::French => export.french,
                LanguageMode::English => export.english,
            };
            if let Ok(alias) = self.symbols.declare(
                self.prelude_scope,
                public_name,
                SymbolKind::Function,
                Span::empty(0),
                None,
            ) {
                self.symbols.set_canonical(alias, implementation);
                self.signatures.insert(alias, signature);
            }
        }
    }

    fn run(mut self, program: &ast::Program) -> SemanticOutput {
        for item in &program.items {
            if let ast::Item::Include(include) = item {
                self.includes.push(HirInclude {
                    path: include.path.clone(),
                    span: include.span,
                });
                self.report(
                    SemanticMessage::UnresolvedInclude {
                        path: include.path.clone(),
                    },
                    include.span,
                );
            }
        }

        let mut headers = Vec::new();
        for item in &program.items {
            if let ast::Item::Function(function) = item {
                headers.push(self.declare_function(function));
            }
        }
        for header in headers {
            let function = self.analyze_function_body(header);
            self.functions.push(function);
        }

        SemanticOutput {
            program: HirProgram {
                language: program.language,
                includes: self.includes,
                functions: self.functions,
            },
            symbols: self.symbols,
            types: self.types,
            signatures: self.signatures,
            diagnostics: self.diagnostics,
        }
    }

    // --- Functions and signatures -----------------------------------------

    fn declare_function<'a>(&mut self, function: &'a ast::FunctionDecl) -> FunctionHeader<'a> {
        let kind = if function.is_entry_point {
            SymbolKind::EntryPoint
        } else {
            SymbolKind::Function
        };
        let symbol = self.declare_symbol(
            self.program_scope,
            &function.name,
            kind,
            function.name_span,
            None,
        );
        let mut param_types = Vec::with_capacity(function.params.len());
        for param in &function.params {
            param_types.push(self.lower_type(&param.ty));
        }
        let return_type = if function.is_entry_point {
            self.types.primitive(Primitive::Integer)
        } else {
            function
                .return_type
                .as_ref()
                .map(|syntax| self.lower_type(syntax))
                .unwrap_or_else(|| self.types.error())
        };
        self.signatures.insert(
            symbol,
            FunctionSignature {
                params: param_types.clone(),
                return_type,
            },
        );
        if function.is_entry_point {
            self.validate_entry_point(function, &param_types);
        }
        FunctionHeader {
            function,
            symbol,
            param_types,
            return_type,
        }
    }

    fn validate_entry_point(&mut self, function: &ast::FunctionDecl, param_types: &[TypeId]) {
        if param_types.is_empty() {
            return;
        }
        if param_types.len() != 2 {
            self.report(
                SemanticMessage::EntryPointParameterCount {
                    found: param_types.len(),
                },
                function.name_span,
            );
            return;
        }
        if self.types.kind(param_types[0]) != Some(TypeKind::Integer) {
            self.report(
                SemanticMessage::EntryPointFirstParameterType,
                function.params[0].ty.span,
            );
        }
        let second = &function.params[1];
        if self.types.kind(param_types[1]) != Some(TypeKind::String) || !second.is_array {
            self.report(
                SemanticMessage::EntryPointSecondParameterType,
                second.ty.span,
            );
        }
    }

    fn analyze_function_body(&mut self, header: FunctionHeader<'_>) -> HirFunction {
        self.loop_depth = 0;
        let function_scope = self
            .symbols
            .new_scope(self.program_scope, ScopeKind::Function);
        let mut params = Vec::with_capacity(header.function.params.len());
        for (param, ty) in header
            .function
            .params
            .iter()
            .zip(header.param_types.iter().copied())
        {
            let symbol = self.declare_symbol(
                function_scope,
                &param.name,
                SymbolKind::Parameter,
                param.name_span,
                Some(ty),
            );
            if self.types.is_pointer(ty) {
                self.pointer_origins.insert(symbol, PointerOrigin::Caller);
            }
            params.push(HirParam {
                symbol,
                name: param.name.clone(),
                ty,
                ty_span: param.ty.span,
                is_array: param.is_array,
                span: param.span,
            });
        }

        let body =
            self.analyze_block_in_scope(&header.function.body, function_scope, header.return_type);
        if !self.types.is_void(header.return_type) && !block_guarantees_return(&body) {
            self.report(
                SemanticMessage::MissingReturnStatement,
                header.function.name_span,
            );
        }

        HirFunction {
            symbol: header.symbol,
            name: header.function.name.clone(),
            is_entry_point: header.function.is_entry_point,
            name_span: header.function.name_span,
            params,
            return_type: header.return_type,
            return_type_span: header.function.return_type.as_ref().map(|ty| ty.span),
            body,
            span: header.function.span,
        }
    }

    fn lower_type(&mut self, syntax: &ast::TypeRef) -> TypeId {
        match &syntax.kind {
            ast::TypeKind::Byte => self.types.primitive(Primitive::Byte),
            ast::TypeKind::Short => self.types.primitive(Primitive::Short),
            ast::TypeKind::Integer => self.types.primitive(Primitive::Integer),
            ast::TypeKind::Long => self.types.primitive(Primitive::Long),
            ast::TypeKind::Decimal => self.types.primitive(Primitive::Decimal),
            ast::TypeKind::Double => self.types.primitive(Primitive::Double),
            ast::TypeKind::Boolean => self.types.primitive(Primitive::Boolean),
            ast::TypeKind::Character => self.types.primitive(Primitive::Character),
            ast::TypeKind::String => self.types.primitive(Primitive::String),
            ast::TypeKind::Void => self.types.primitive(Primitive::Void),
            ast::TypeKind::Pointer(inner) => {
                let target = self.lower_type(inner);
                self.types.pointer(target)
            }
        }
    }

    // --- Statements --------------------------------------------------------

    fn analyze_block_in_scope(
        &mut self,
        block: &ast::Block,
        scope: ScopeId,
        return_type: TypeId,
    ) -> HirBlock {
        let mut statements = Vec::with_capacity(block.statements.len());
        for statement in &block.statements {
            statements.push(self.analyze_statement(statement, scope, return_type));
        }
        HirBlock {
            scope,
            statements,
            span: block.span,
        }
    }

    fn analyze_statement(
        &mut self,
        statement: &ast::Stmt,
        scope: ScopeId,
        return_type: TypeId,
    ) -> HirStmt {
        match statement {
            ast::Stmt::Block(block) => {
                let child = self.symbols.new_scope(scope, ScopeKind::Block);
                HirStmt::Block(self.analyze_block_in_scope(block, child, return_type))
            }
            ast::Stmt::Define(define) => HirStmt::Define(self.analyze_define(define, scope)),
            ast::Stmt::Assign(assign) => HirStmt::Assign(self.analyze_assign(assign, scope)),
            ast::Stmt::If(statement) => HirStmt::If(self.analyze_if(statement, scope, return_type)),
            ast::Stmt::While(statement) => {
                HirStmt::While(self.analyze_while(statement, scope, return_type))
            }
            ast::Stmt::For(statement) => {
                HirStmt::For(Box::new(self.analyze_for(statement, scope, return_type)))
            }
            ast::Stmt::DoWhile(statement) => {
                HirStmt::DoWhile(self.analyze_do_while(statement, scope, return_type))
            }
            ast::Stmt::Break(statement) => {
                if self.loop_depth == 0 {
                    self.report(
                        SemanticMessage::LoopControlOutsideLoop {
                            control: LoopControl::Break,
                        },
                        statement.span,
                    );
                }
                HirStmt::Break(HirBreak {
                    span: statement.span,
                })
            }
            ast::Stmt::Continue(statement) => {
                if self.loop_depth == 0 {
                    self.report(
                        SemanticMessage::LoopControlOutsideLoop {
                            control: LoopControl::Continue,
                        },
                        statement.span,
                    );
                }
                HirStmt::Continue(HirContinue {
                    span: statement.span,
                })
            }
            ast::Stmt::Display(display) => {
                let value = self.check_expr(&display.value, scope, None);
                if !self.types.is_error(value.ty) && !self.displayable(value.ty) {
                    let found = self.type_name(value.ty);
                    self.report(SemanticMessage::InvalidDisplayType { found }, value.span);
                }
                HirStmt::Display(value)
            }
            ast::Stmt::Return(ret) => {
                let value = match &ret.value {
                    Some(expression) => {
                        if self.types.is_void(return_type) {
                            self.report(SemanticMessage::ReturnValueInVoid, expression.span());
                            Some(self.check_expr(expression, scope, None))
                        } else {
                            let value = self.check_expr(expression, scope, Some(return_type));
                            Some(self.coerce(
                                value,
                                return_type,
                                TypeContext::Return,
                                expression.span(),
                            ))
                        }
                    }
                    None => {
                        if !self.types.is_void(return_type) {
                            self.report(SemanticMessage::MissingReturnValue, ret.span);
                        }
                        None
                    }
                };
                if self.types.is_pointer(return_type) {
                    if let Some(expression) = &value {
                        let provenance = self.pointer_origin_of(expression);
                        let escapes = matches!(
                            provenance,
                            PointerOrigin::Local(_) | PointerOrigin::MayLocal
                        ) || self.escapes_local_address(expression);
                        if escapes {
                            self.report(
                                SemanticMessage::InvalidPointerOperation {
                                    problem: PointerProblem::AddressOfLocalEscapes,
                                },
                                expression.span,
                            );
                        }
                    }
                }
                HirStmt::Return(HirReturn {
                    value,
                    span: ret.span,
                })
            }
        }
    }

    fn analyze_define(&mut self, define: &ast::DefineStmt, scope: ScopeId) -> HirDefine {
        let declared = self.lower_type(&define.ty);
        let ty = self.validate_variable_type(declared, define.ty.span, define.name_span);
        // The initializer is checked before the new name is declared, so
        // `define integer x = x + 1;` cannot read the variable being defined.
        // If an outer declaration exists, it is resolved instead (ADR-020).
        let value = self.check_expr(&define.value, scope, Some(ty));
        let value = self.coerce(value, ty, TypeContext::Initializer, define.value.span());
        let symbol = self.declare_symbol(
            scope,
            &define.name,
            SymbolKind::Variable,
            define.name_span,
            Some(ty),
        );
        self.maybe_warn_shadow(scope, &define.name, define.name_span);
        if self.types.is_pointer(ty) {
            let origin = self.pointer_origin_of(&value);
            self.check_pointer_target_lifetime(symbol, origin, define.value.span());
            self.pointer_origins.insert(symbol, origin);
        }
        HirDefine {
            symbol,
            name: define.name.clone(),
            ty,
            ty_span: define.ty.span,
            value,
            span: define.span,
        }
    }

    fn analyze_assign(&mut self, assign: &ast::AssignStmt, scope: ScopeId) -> HirAssign {
        let (target, target_ty) = self.check_assign_target(&assign.target, scope);
        let value = self.check_expr(&assign.value, scope, Some(target_ty));
        let value = self.coerce(
            value,
            target_ty,
            TypeContext::Assignment,
            assign.value.span(),
        );
        if self.types.is_pointer(target_ty) {
            let origin = self.pointer_origin_of(&value);
            match &target {
                HirAssignTarget::Variable {
                    symbol: Some(symbol),
                    ..
                } => {
                    self.check_pointer_target_lifetime(*symbol, origin, assign.value.span());
                    self.pointer_origins.insert(*symbol, origin);
                }
                HirAssignTarget::PointerValue { operand, .. } => {
                    if let Some(symbol) = self.pointer_pointee_symbol(operand) {
                        if self
                            .symbols
                            .symbol(symbol)
                            .map(|symbol| {
                                symbol
                                    .type_id
                                    .map(|ty| self.types.is_pointer(ty))
                                    .unwrap_or(false)
                            })
                            .unwrap_or(false)
                        {
                            self.check_pointer_target_lifetime(symbol, origin, assign.value.span());
                            self.pointer_origins.insert(symbol, origin);
                        }
                    }
                }
                _ => {}
            }
        }
        HirAssign {
            target,
            value,
            span: assign.span,
        }
    }

    fn check_condition(&mut self, condition: &ast::Expr, scope: ScopeId, span: Span) -> HirExpr {
        let boolean = self.types.primitive(Primitive::Boolean);
        let value = self.check_expr(condition, scope, Some(boolean));
        if !self.types.is_error(value.ty) && self.types.kind(value.ty) != Some(TypeKind::Boolean) {
            let found = self.type_name(value.ty);
            self.report(SemanticMessage::InvalidCondition { found }, span);
        }
        value
    }

    fn analyze_if(
        &mut self,
        statement: &ast::IfStmt,
        scope: ScopeId,
        return_type: TypeId,
    ) -> HirIf {
        let condition =
            self.check_condition(&statement.condition, scope, statement.condition.span());
        let then_scope = self.symbols.new_scope(scope, ScopeKind::Block);
        let then_block =
            self.analyze_block_in_scope(&statement.then_block, then_scope, return_type);
        let else_branch = match &statement.else_branch {
            None => None,
            Some(ast::ElseBranch::Block(block)) => {
                let else_scope = self.symbols.new_scope(scope, ScopeKind::Block);
                Some(HirElseBranch::Block(self.analyze_block_in_scope(
                    block,
                    else_scope,
                    return_type,
                )))
            }
            Some(ast::ElseBranch::If(nested)) => {
                let else_scope = self.symbols.new_scope(scope, ScopeKind::Block);
                Some(HirElseBranch::If(Box::new(self.analyze_if(
                    nested,
                    else_scope,
                    return_type,
                ))))
            }
        };
        HirIf {
            condition,
            then_block,
            else_branch,
            span: statement.span,
        }
    }

    fn analyze_while(
        &mut self,
        statement: &ast::WhileStmt,
        scope: ScopeId,
        return_type: TypeId,
    ) -> HirWhile {
        let condition =
            self.check_condition(&statement.condition, scope, statement.condition.span());
        let before = self.pointer_origins.clone();
        let body_scope = self.symbols.new_scope(scope, ScopeKind::Block);
        self.loop_depth += 1;
        let body = self.analyze_block_in_scope(&statement.body, body_scope, return_type);
        self.loop_depth -= 1;
        let after = self.pointer_origins.clone();
        self.pointer_origins = merge_pointer_origins(&before, &after);
        HirWhile {
            condition,
            body,
            span: statement.span,
        }
    }

    fn analyze_do_while(
        &mut self,
        statement: &ast::DoWhileStmt,
        scope: ScopeId,
        return_type: TypeId,
    ) -> HirDoWhile {
        let body_scope = self.symbols.new_scope(scope, ScopeKind::Block);
        self.loop_depth += 1;
        let body = self.analyze_block_in_scope(&statement.body, body_scope, return_type);
        self.loop_depth -= 1;
        let condition =
            self.check_condition(&statement.condition, scope, statement.condition.span());
        HirDoWhile {
            body,
            condition,
            span: statement.span,
        }
    }

    fn analyze_for(
        &mut self,
        statement: &ast::ForStmt,
        scope: ScopeId,
        return_type: TypeId,
    ) -> HirFor {
        let loop_scope = self.symbols.new_scope(scope, ScopeKind::Block);
        let initializer = match &statement.initializer {
            None => None,
            Some(ast::ForInitializer::Define(define)) => Some(HirForInitializer::Define(
                self.analyze_define(define, loop_scope),
            )),
            Some(ast::ForInitializer::Assign(assign)) => Some(HirForInitializer::Assign(
                self.analyze_assign(assign, loop_scope),
            )),
        };
        let condition = statement
            .condition
            .as_ref()
            .map(|condition| self.check_condition(condition, loop_scope, condition.span()));
        let update = statement
            .update
            .as_ref()
            .map(|update| self.analyze_assign(update, loop_scope));
        let before_loop = self.pointer_origins.clone();
        let body_scope = self.symbols.new_scope(loop_scope, ScopeKind::Block);
        self.loop_depth += 1;
        let body = self.analyze_block_in_scope(&statement.body, body_scope, return_type);
        self.loop_depth -= 1;
        let after_loop = self.pointer_origins.clone();
        self.pointer_origins = merge_pointer_origins(&before_loop, &after_loop);
        HirFor {
            scope: loop_scope,
            initializer,
            condition,
            update,
            body,
            span: statement.span,
        }
    }

    fn validate_variable_type(&mut self, ty: TypeId, ty_span: Span, name_span: Span) -> TypeId {
        if self.types.is_void(ty) {
            let type_name = self.type_name(ty);
            self.report(
                SemanticMessage::InvalidVariableType { type_name },
                name_span,
            );
            return self.types.error();
        }
        if let Some(target) = self.types.pointer_target(ty) {
            if self.types.is_void(target) {
                self.report(
                    SemanticMessage::InvalidPointerOperation {
                        problem: PointerProblem::PointerToVoid,
                    },
                    ty_span,
                );
                return self.types.error();
            }
        }
        ty
    }

    fn check_assign_target(
        &mut self,
        target: &ast::AssignTarget,
        scope: ScopeId,
    ) -> (HirAssignTarget, TypeId) {
        match target {
            ast::AssignTarget::Variable { name, span } => {
                let symbol = self.resolve(scope, name, *span);
                let (kind, type_id) = match symbol.and_then(|id| self.symbols.symbol(id)) {
                    Some(symbol) => (Some(symbol.kind), symbol.type_id),
                    None => (None, None),
                };
                let ty = if matches!(kind, Some(SymbolKind::Function | SymbolKind::EntryPoint)) {
                    self.report(SemanticMessage::InvalidAssignmentTarget, *span);
                    self.types.error()
                } else {
                    type_id.unwrap_or_else(|| self.types.error())
                };
                (
                    HirAssignTarget::Variable {
                        name: name.clone(),
                        symbol,
                        ty,
                        span: *span,
                    },
                    ty,
                )
            }
            ast::AssignTarget::PointerValue { operand, span } => {
                let expression = self.check_expr(operand, scope, None);
                match self.types.pointer_target(expression.ty) {
                    Some(ty) => (
                        HirAssignTarget::PointerValue {
                            operand: Box::new(expression),
                            ty,
                            span: *span,
                        },
                        ty,
                    ),
                    None => {
                        if !self.types.is_error(expression.ty) {
                            self.report(
                                SemanticMessage::InvalidPointerOperation {
                                    problem: PointerProblem::DereferenceNonPointer,
                                },
                                *span,
                            );
                        }
                        let error = self.types.error();
                        (
                            HirAssignTarget::PointerValue {
                                operand: Box::new(expression),
                                ty: error,
                                span: *span,
                            },
                            error,
                        )
                    }
                }
            }
        }
    }

    // --- Expressions -------------------------------------------------------

    fn check_expr(
        &mut self,
        expression: &ast::Expr,
        scope: ScopeId,
        expected: Option<TypeId>,
    ) -> HirExpr {
        match expression {
            ast::Expr::IntegerLiteral { text, span } => {
                self.check_integer_literal(text, *span, expected)
            }
            ast::Expr::FloatLiteral { text, span } => {
                self.check_float_literal(text, *span, expected)
            }
            ast::Expr::BooleanLiteral { value, span } => HirExpr {
                kind: HirExprKind::BooleanLiteral { value: *value },
                ty: self.types.primitive(Primitive::Boolean),
                span: *span,
            },
            ast::Expr::CharacterLiteral { value, span } => HirExpr {
                kind: HirExprKind::CharacterLiteral { value: *value },
                ty: self.types.primitive(Primitive::Character),
                span: *span,
            },
            ast::Expr::StringLiteral { value, span } => HirExpr {
                kind: HirExprKind::StringLiteral {
                    value: value.clone(),
                },
                ty: self.types.primitive(Primitive::String),
                span: *span,
            },
            ast::Expr::Identifier { name, span } => {
                let symbol = self.resolve(scope, name, *span);
                let (kind, type_id) = match symbol.and_then(|id| self.symbols.symbol(id)) {
                    Some(symbol) => (Some(symbol.kind), symbol.type_id),
                    None => (None, None),
                };
                if matches!(kind, Some(SymbolKind::Function | SymbolKind::EntryPoint)) {
                    self.report(
                        SemanticMessage::FunctionUsedAsValue { name: name.clone() },
                        *span,
                    );
                    return self.error_expr(*span);
                }
                let ty = type_id.unwrap_or_else(|| self.types.error());
                HirExpr {
                    kind: HirExprKind::Identifier {
                        name: name.clone(),
                        symbol,
                    },
                    ty,
                    span: *span,
                }
            }
            ast::Expr::Parenthesized { inner, span } => {
                let inner = self.check_expr(inner, scope, expected);
                let ty = inner.ty;
                HirExpr {
                    kind: HirExprKind::Parenthesized {
                        inner: Box::new(inner),
                    },
                    ty,
                    span: *span,
                }
            }
            ast::Expr::Unary { op, operand, span } => {
                self.check_unary(*op, operand, *span, scope, expected)
            }
            ast::Expr::Binary {
                op,
                left,
                right,
                span,
            } => self.check_binary(*op, left, right, *span, scope, expected),
            ast::Expr::Call {
                callee,
                callee_span,
                args,
                span,
            } => self.check_call(callee, *callee_span, args, *span, scope),
            ast::Expr::Convert { ty, value, span } => {
                self.check_conversion(ty, value, *span, scope)
            }
            ast::Expr::PointerAddress { operand, span } => {
                self.check_address(operand, *span, scope)
            }
            ast::Expr::PointerValue { operand, span } => self.check_deref(operand, *span, scope),
        }
    }

    fn check_integer_literal(
        &mut self,
        text: &str,
        span: Span,
        expected: Option<TypeId>,
    ) -> HirExpr {
        if let Some(target) = expected {
            if self.types.is_float(target) {
                let parsed = match text.parse::<f64>() {
                    Ok(value) => value,
                    Err(_) => {
                        let expected_name = self.type_name(target);
                        self.report(
                            SemanticMessage::InvalidLiteral {
                                text: text.to_string(),
                                expected: expected_name,
                            },
                            span,
                        );
                        return self.error_expr(span);
                    }
                };
                let valid = parsed.is_finite()
                    && (self.types.kind(target) != Some(TypeKind::Decimal)
                        || (parsed as f32).is_finite());
                if !valid {
                    let expected_name = self.type_name(target);
                    self.report(
                        SemanticMessage::InvalidLiteral {
                            text: text.to_string(),
                            expected: expected_name,
                        },
                        span,
                    );
                    return self.error_expr(span);
                }
                return HirExpr {
                    kind: HirExprKind::FloatLiteral {
                        text: text.to_string(),
                        value: parsed,
                    },
                    ty: target,
                    span,
                };
            }
        }

        let target = match expected {
            Some(ty) if self.types.is_integer(ty) => ty,
            _ => self.types.primitive(Primitive::Integer),
        };
        let value = match text.parse::<i128>() {
            Ok(value) => value,
            Err(_) => {
                let expected_name = self.type_name(target);
                self.report(
                    SemanticMessage::InvalidLiteral {
                        text: text.to_string(),
                        expected: expected_name,
                    },
                    span,
                );
                return self.error_expr(span);
            }
        };
        if !self.integer_fits(value, target) {
            let expected_name = self.type_name(target);
            self.report(
                SemanticMessage::InvalidLiteral {
                    text: text.to_string(),
                    expected: expected_name,
                },
                span,
            );
            return self.error_expr(span);
        }
        HirExpr {
            kind: HirExprKind::IntegerLiteral {
                text: text.to_string(),
                value,
            },
            ty: target,
            span,
        }
    }

    fn check_float_literal(&mut self, text: &str, span: Span, expected: Option<TypeId>) -> HirExpr {
        let target = match expected {
            Some(ty) if self.types.is_float(ty) => ty,
            _ => self.types.primitive(Primitive::Double),
        };
        let valid = if self.types.kind(target) == Some(TypeKind::Decimal) {
            text.parse::<f32>()
                .map(|value| value.is_finite())
                .unwrap_or(false)
        } else {
            text.parse::<f64>()
                .map(|value| value.is_finite())
                .unwrap_or(false)
        };
        if !valid {
            let expected_name = self.type_name(target);
            self.report(
                SemanticMessage::InvalidLiteral {
                    text: text.to_string(),
                    expected: expected_name,
                },
                span,
            );
            return self.error_expr(span);
        }
        let value = if self.types.kind(target) == Some(TypeKind::Decimal) {
            text.parse::<f32>().expect("validated") as f64
        } else {
            text.parse::<f64>().expect("validated")
        };
        HirExpr {
            kind: HirExprKind::FloatLiteral {
                text: text.to_string(),
                value,
            },
            ty: target,
            span,
        }
    }

    fn check_unary(
        &mut self,
        op: ast::UnaryOp,
        operand: &ast::Expr,
        span: Span,
        scope: ScopeId,
        expected: Option<TypeId>,
    ) -> HirExpr {
        if op == ast::UnaryOp::Not {
            let boolean = self.types.primitive(Primitive::Boolean);
            let operand = self.check_expr(operand, scope, Some(boolean));
            if self.types.is_error(operand.ty) {
                return self.error_expr(span);
            }
            if self.types.kind(operand.ty) != Some(TypeKind::Boolean) {
                let found = self.type_name(operand.ty);
                self.report(SemanticMessage::InvalidLogicalOperand { found }, span);
                return self.error_expr(span);
            }
            return HirExpr {
                kind: HirExprKind::Unary {
                    op: ast::UnaryOp::Not,
                    operand: Box::new(operand),
                },
                ty: boolean,
                span,
            };
        }
        if op == ast::UnaryOp::Negate {
            if let ast::Expr::IntegerLiteral { text, .. } = operand {
                let target = match expected {
                    Some(ty) if self.types.is_integer(ty) => ty,
                    _ => self.types.primitive(Primitive::Integer),
                };
                if let Some((min, _)) = self.types.integer_bounds(target) {
                    if let Ok(magnitude) = text.parse::<i128>() {
                        if magnitude > 0 && magnitude == -min {
                            return HirExpr {
                                kind: HirExprKind::IntegerLiteral {
                                    text: format!("-{text}"),
                                    value: min,
                                },
                                ty: target,
                                span,
                            };
                        }
                    }
                }
            }
        }

        let operand = self.check_expr(operand, scope, expected);
        if self.types.is_error(operand.ty) {
            return self.error_expr(span);
        }
        if !self.types.is_numeric(operand.ty) {
            let found = self.type_name(operand.ty);
            self.report(SemanticMessage::InvalidArithmeticOperand { found }, span);
            return self.error_expr(span);
        }
        let ty = operand.ty;
        if let Some(ConstValue::Int(value)) = self.const_value(&operand) {
            let result = match op {
                ast::UnaryOp::Plus => Some(value),
                ast::UnaryOp::Negate => value.checked_neg(),
                ast::UnaryOp::Not => None,
            };
            let Some(result) = result else {
                self.report(SemanticMessage::IntegerOverflow, span);
                return self.error_expr(span);
            };
            if !self.integer_fits(result, ty) {
                self.report(SemanticMessage::IntegerOverflow, span);
                return self.error_expr(span);
            }
        }
        HirExpr {
            kind: HirExprKind::Unary {
                op,
                operand: Box::new(operand),
            },
            ty,
            span,
        }
    }

    fn check_binary(
        &mut self,
        op: ast::BinaryOp,
        left_ast: &ast::Expr,
        right_ast: &ast::Expr,
        span: Span,
        scope: ScopeId,
        expected: Option<TypeId>,
    ) -> HirExpr {
        match op {
            ast::BinaryOp::Add
            | ast::BinaryOp::Subtract
            | ast::BinaryOp::Multiply
            | ast::BinaryOp::Divide
            | ast::BinaryOp::Remainder => {
                self.check_arithmetic(op, left_ast, right_ast, span, scope, expected)
            }
            ast::BinaryOp::Equal
            | ast::BinaryOp::NotEqual
            | ast::BinaryOp::Less
            | ast::BinaryOp::LessEqual
            | ast::BinaryOp::Greater
            | ast::BinaryOp::GreaterEqual => {
                self.check_comparison(op, left_ast, right_ast, span, scope)
            }
            ast::BinaryOp::LogicalAnd | ast::BinaryOp::LogicalOr => {
                self.check_logical(op, left_ast, right_ast, span, scope)
            }
        }
    }

    fn check_logical(
        &mut self,
        op: ast::BinaryOp,
        left_ast: &ast::Expr,
        right_ast: &ast::Expr,
        span: Span,
        scope: ScopeId,
    ) -> HirExpr {
        let boolean = self.types.primitive(Primitive::Boolean);
        let left = self.check_expr(left_ast, scope, Some(boolean));
        let right = self.check_expr(right_ast, scope, Some(boolean));
        let mut invalid = false;
        for operand in [&left, &right] {
            if !self.types.is_error(operand.ty)
                && self.types.kind(operand.ty) != Some(TypeKind::Boolean)
            {
                let found = self.type_name(operand.ty);
                self.report(
                    SemanticMessage::InvalidLogicalOperand { found },
                    operand.span,
                );
                invalid = true;
            }
        }
        if invalid || self.types.is_error(left.ty) || self.types.is_error(right.ty) {
            return self.error_expr(span);
        }
        HirExpr {
            kind: HirExprKind::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
            },
            ty: boolean,
            span,
        }
    }

    fn check_comparison(
        &mut self,
        op: ast::BinaryOp,
        left_ast: &ast::Expr,
        right_ast: &ast::Expr,
        span: Span,
        scope: ScopeId,
    ) -> HirExpr {
        let left_is_literal = is_context_literal(left_ast);
        let right_is_literal = is_context_literal(right_ast);
        let (left, right) = if left_is_literal && !right_is_literal {
            let right = self.check_expr(right_ast, scope, None);
            let left_expected = if self.types.is_numeric(right.ty) {
                Some(right.ty)
            } else {
                None
            };
            let left = self.check_expr(left_ast, scope, left_expected);
            (left, right)
        } else {
            let left = self.check_expr(left_ast, scope, None);
            let right_expected = if self.types.is_numeric(left.ty) {
                Some(left.ty)
            } else {
                None
            };
            let right = self.check_expr(right_ast, scope, right_expected);
            (left, right)
        };
        if self.types.is_error(left.ty) || self.types.is_error(right.ty) {
            return self.error_expr(span);
        }
        let boolean = self.types.primitive(Primitive::Boolean);
        if self.types.is_numeric(left.ty) && self.types.is_numeric(right.ty) {
            if let Some(common) = self.common_arithmetic_type(left.ty, right.ty) {
                return HirExpr {
                    kind: HirExprKind::Binary {
                        op,
                        left: Box::new(self.apply_implicit(left, common)),
                        right: Box::new(self.apply_implicit(right, common)),
                    },
                    ty: boolean,
                    span,
                };
            }
        } else if (self.types.kind(left.ty) == Some(TypeKind::Boolean)
            && self.types.kind(right.ty) == Some(TypeKind::Boolean)
            && matches!(op, ast::BinaryOp::Equal | ast::BinaryOp::NotEqual))
            || (self.types.kind(left.ty) == Some(TypeKind::Character)
                && self.types.kind(right.ty) == Some(TypeKind::Character))
        {
            return HirExpr {
                kind: HirExprKind::Binary {
                    op,
                    left: Box::new(left),
                    right: Box::new(right),
                },
                ty: boolean,
                span,
            };
        }
        let left_name = self.type_name(left.ty);
        let right_name = self.type_name(right.ty);
        self.report(
            SemanticMessage::InvalidComparisonOperands {
                left: left_name,
                right: right_name,
                operator: comparison_operator_text(op).to_string(),
            },
            span,
        );
        self.error_expr(span)
    }

    fn check_arithmetic(
        &mut self,
        op: ast::BinaryOp,
        left_ast: &ast::Expr,
        right_ast: &ast::Expr,
        span: Span,
        scope: ScopeId,
        expected: Option<TypeId>,
    ) -> HirExpr {
        // Type literal operands from the non-literal operand when exactly one
        // side is a literal. This keeps `byteValue + 1` and `1 + byteValue`
        // identical, instead of letting source order pick `byte` vs `integer`.
        let left_is_literal = is_context_literal(left_ast);
        let right_is_literal = is_context_literal(right_ast);
        let (mut left, right) = if left_is_literal && !right_is_literal {
            let right = self.check_expr(right_ast, scope, expected);
            let left_expected = if self.types.is_numeric(right.ty) {
                Some(right.ty)
            } else {
                expected
            };
            let left = self.check_expr(left_ast, scope, left_expected);
            (left, right)
        } else {
            let left = self.check_expr(left_ast, scope, expected);
            let right_expected = if self.types.is_numeric(left.ty) {
                Some(left.ty)
            } else {
                expected
            };
            let right = self.check_expr(right_ast, scope, right_expected);
            (left, right)
        };
        if self.types.is_error(left.ty) || self.types.is_error(right.ty) {
            return self.error_expr(span);
        }
        let mut common = self.common_arithmetic_type(left.ty, right.ty);
        if common.is_none() && self.types.is_float(right.ty) && is_context_literal(left_ast) {
            // Context-sensitive literal retry: `1 + decimalValue` should type the
            // literal from the floating operand rather than fail on int/decimal.
            // Restricted to literals to avoid duplicating diagnostics. If the
            // retry fails, discard its speculative diagnostics so the original
            // incompatible-operands diagnostic is reported exactly once.
            let before_retry = self.diagnostics.len();
            let retried = self.check_expr(left_ast, scope, Some(right.ty));
            if !self.types.is_error(retried.ty) {
                left = retried;
                common = self.common_arithmetic_type(left.ty, right.ty);
            } else {
                self.diagnostics.truncate(before_retry);
            }
        }
        let Some(common) = common else {
            let left_name = self.type_name(left.ty);
            let right_name = self.type_name(right.ty);
            self.report(
                SemanticMessage::InvalidArithmeticOperands {
                    left: left_name,
                    right: right_name,
                },
                span,
            );
            return self.error_expr(span);
        };
        if matches!(op, ast::BinaryOp::Remainder) && self.types.is_float(common) {
            let left_name = self.type_name(left.ty);
            let right_name = self.type_name(right.ty);
            self.report(
                SemanticMessage::InvalidArithmeticOperands {
                    left: left_name,
                    right: right_name,
                },
                span,
            );
            return self.error_expr(span);
        }
        let left = self.apply_implicit(left, common);
        let right = self.apply_implicit(right, common);

        if matches!(op, ast::BinaryOp::Divide | ast::BinaryOp::Remainder) {
            if let Some(ConstValue::Int(0)) = self.const_value(&right) {
                self.report(
                    SemanticMessage::DivisionByZero {
                        remainder: matches!(op, ast::BinaryOp::Remainder),
                    },
                    span,
                );
                return self.error_expr(span);
            }
        }

        if let (Some(ConstValue::Int(a)), Some(ConstValue::Int(b))) =
            (self.const_value(&left), self.const_value(&right))
        {
            if self.types.is_integer(common) {
                if matches!(op, ast::BinaryOp::Divide | ast::BinaryOp::Remainder) && b == -1 {
                    if let Some((min, _)) = self.types.integer_bounds(common) {
                        if a == min {
                            // ADR-010: signed-minimum division/remainder by -1 is a
                            // checked-arithmetic error for every supported width.
                            self.report(SemanticMessage::IntegerOverflow, span);
                            return self.error_expr(span);
                        }
                    }
                }
                let result = match op {
                    ast::BinaryOp::Add => a.checked_add(b),
                    ast::BinaryOp::Subtract => a.checked_sub(b),
                    ast::BinaryOp::Multiply => a.checked_mul(b),
                    ast::BinaryOp::Divide => a.checked_div(b),
                    ast::BinaryOp::Remainder => a.checked_rem(b),
                    _ => None,
                };
                let Some(result) = result else {
                    self.report(SemanticMessage::IntegerOverflow, span);
                    return self.error_expr(span);
                };
                if !self.integer_fits(result, common) {
                    self.report(SemanticMessage::IntegerOverflow, span);
                    return self.error_expr(span);
                }
            }
        }

        HirExpr {
            kind: HirExprKind::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
            },
            ty: common,
            span,
        }
    }

    fn check_call(
        &mut self,
        callee: &str,
        callee_span: Span,
        args: &[ast::Expr],
        span: Span,
        scope: ScopeId,
    ) -> HirExpr {
        let Some(symbol) = self.resolve(scope, callee, callee_span) else {
            for argument in args {
                let _ = self.check_expr(argument, scope, None);
            }
            return self.error_expr(span);
        };
        let kind = self.symbols.symbol(symbol).map(|symbol| symbol.kind);
        if !matches!(kind, Some(SymbolKind::Function | SymbolKind::EntryPoint)) {
            self.report(
                SemanticMessage::NotCallable {
                    name: callee.to_string(),
                },
                callee_span,
            );
            for argument in args {
                let _ = self.check_expr(argument, scope, None);
            }
            return self.error_expr(span);
        }
        let canonical = self.symbols.canonical_symbol(symbol);
        let Some(signature) = self.signatures.get(&canonical).cloned() else {
            self.report(
                SemanticMessage::NotCallable {
                    name: callee.to_string(),
                },
                callee_span,
            );
            return self.error_expr(span);
        };

        let mut hir_args = Vec::with_capacity(args.len());
        if signature.params.len() != args.len() {
            self.report(
                SemanticMessage::IncorrectArgumentCount {
                    function: callee.to_string(),
                    expected: signature.params.len(),
                    found: args.len(),
                },
                span,
            );
            for argument in args {
                hir_args.push(self.check_expr(argument, scope, None));
            }
            return self.error_expr(span);
        }
        for (argument, expected) in args.iter().zip(signature.params.iter().copied()) {
            let value = self.check_expr(argument, scope, Some(expected));
            let value = self.coerce(value, expected, TypeContext::Argument, argument.span());
            hir_args.push(value);
        }
        HirExpr {
            kind: HirExprKind::Call {
                symbol: Some(canonical),
                args: hir_args,
            },
            ty: signature.return_type,
            span,
        }
    }

    fn check_conversion(
        &mut self,
        ty: &ast::TypeRef,
        value: &ast::Expr,
        span: Span,
        scope: ScopeId,
    ) -> HirExpr {
        let target = self.lower_type(ty);
        if self.types.is_void(target) {
            let value = self.check_expr(value, scope, None);
            let found = self.type_name(value.ty);
            let expected = self.type_name(target);
            self.report(SemanticMessage::InvalidConversion { found, expected }, span);
            return self.error_expr(span);
        }
        if let Some(inner) = self.types.pointer_target(target) {
            if self.types.is_void(inner) {
                self.report(
                    SemanticMessage::InvalidPointerOperation {
                        problem: PointerProblem::PointerToVoid,
                    },
                    ty.span,
                );
                return self.error_expr(span);
            }
        }
        let literal_source = is_context_literal(value);
        let before = self.diagnostics.len();
        let value = self.check_expr(
            value,
            scope,
            if literal_source && self.types.is_numeric(target) {
                Some(target)
            } else {
                None
            },
        );
        if self.types.is_error(value.ty) {
            if literal_source && self.types.is_numeric(target) {
                // Literal typing is performed in the conversion target context
                // so that boundaries such as `convert<long>(-2^63)` work. If the
                // literal cannot be represented, report the stable conversion
                // diagnostic rather than a duplicate/incorrect literal error.
                self.diagnostics.truncate(before);
                let found = self.type_name(self.types.primitive(Primitive::Integer));
                let expected = self.type_name(target);
                self.report(SemanticMessage::InvalidConversion { found, expected }, span);
            }
            return self.error_expr(span);
        }
        let from = value.ty;
        if !self.explicit_conversion_allowed(from, target) {
            if self.types.is_pointer(from) || self.types.is_pointer(target) {
                self.report(
                    SemanticMessage::InvalidPointerOperation {
                        problem: PointerProblem::PointerConversion,
                    },
                    span,
                );
            } else {
                let found = self.type_name(from);
                let expected = self.type_name(target);
                self.report(SemanticMessage::InvalidConversion { found, expected }, span);
            }
            return self.error_expr(span);
        }
        if let Some(constant) = self.const_value(&value) {
            if self.convert_const(constant, target).is_none() {
                if self.types.kind(target) == Some(TypeKind::Character) {
                    self.report(SemanticMessage::InvalidCharacter, span);
                } else {
                    let found = self.type_name(from);
                    let expected = self.type_name(target);
                    self.report(SemanticMessage::InvalidConversion { found, expected }, span);
                }
                return self.error_expr(span);
            }
        }
        HirExpr {
            kind: HirExprKind::Convert {
                value: Box::new(value),
                explicit: true,
                from,
            },
            ty: target,
            span,
        }
    }

    fn check_address(&mut self, operand: &ast::Expr, span: Span, scope: ScopeId) -> HirExpr {
        match operand {
            ast::Expr::Identifier {
                name,
                span: operand_span,
            } => {
                let Some(symbol) = self.resolve(scope, name, *operand_span) else {
                    return self.error_expr(span);
                };
                let (kind, type_id) = match self.symbols.symbol(symbol) {
                    Some(symbol) => (symbol.kind, symbol.type_id),
                    None => (SymbolKind::Variable, None),
                };
                if !matches!(kind, SymbolKind::Variable | SymbolKind::Parameter) {
                    self.report(
                        SemanticMessage::InvalidPointerOperation {
                            problem: PointerProblem::AddressOfTemporary,
                        },
                        *operand_span,
                    );
                    return self.error_expr(span);
                }
                let ty = type_id.unwrap_or_else(|| self.types.error());
                if self.types.is_error(ty) {
                    return self.error_expr(span);
                }
                let operand = HirExpr {
                    kind: HirExprKind::Identifier {
                        name: name.clone(),
                        symbol: Some(symbol),
                    },
                    ty,
                    span: *operand_span,
                };
                let pointer = self.types.pointer(ty);
                HirExpr {
                    kind: HirExprKind::PointerAddress {
                        operand: Box::new(operand),
                    },
                    ty: pointer,
                    span,
                }
            }
            _ => {
                let _ = self.check_expr(operand, scope, None);
                self.report(
                    SemanticMessage::InvalidPointerOperation {
                        problem: PointerProblem::AddressOfTemporary,
                    },
                    operand.span(),
                );
                self.error_expr(span)
            }
        }
    }

    fn check_deref(&mut self, operand: &ast::Expr, span: Span, scope: ScopeId) -> HirExpr {
        let operand = self.check_expr(operand, scope, None);
        if self.types.is_error(operand.ty) {
            return self.error_expr(span);
        }
        match self.types.pointer_target(operand.ty) {
            Some(ty) => HirExpr {
                kind: HirExprKind::PointerValue {
                    operand: Box::new(operand),
                },
                ty,
                span,
            },
            None => {
                self.report(
                    SemanticMessage::InvalidPointerOperation {
                        problem: PointerProblem::DereferenceNonPointer,
                    },
                    span,
                );
                self.error_expr(span)
            }
        }
    }

    // --- Type helpers ------------------------------------------------------

    fn error_expr(&self, span: Span) -> HirExpr {
        HirExpr {
            kind: HirExprKind::Error,
            ty: self.types.error(),
            span,
        }
    }

    fn pointer_origin_of(&self, expression: &HirExpr) -> PointerOrigin {
        match &expression.kind {
            HirExprKind::PointerAddress { operand } => match &operand.kind {
                HirExprKind::Identifier {
                    symbol: Some(symbol),
                    ..
                } => PointerOrigin::Local(*symbol),
                _ => PointerOrigin::Unknown,
            },
            HirExprKind::Identifier {
                symbol: Some(symbol),
                ..
            } if self.types.is_pointer(expression.ty) => self
                .pointer_origins
                .get(symbol)
                .copied()
                .unwrap_or(PointerOrigin::Unknown),
            HirExprKind::PointerValue { operand } if self.types.is_pointer(expression.ty) => self
                .pointer_pointee_symbol(operand)
                .and_then(|symbol| self.pointer_origins.get(&symbol).copied())
                .unwrap_or(PointerOrigin::Unknown),
            HirExprKind::Convert { value, .. } | HirExprKind::Parenthesized { inner: value } => {
                self.pointer_origin_of(value)
            }
            _ => PointerOrigin::Unknown,
        }
    }

    /// Statically known local variable whose value is produced by dereferencing
    /// `expression`, when the pointer provenance is an address-of local.
    fn pointer_pointee_symbol(&self, expression: &HirExpr) -> Option<SymbolId> {
        match &expression.kind {
            HirExprKind::PointerAddress { operand } => match &operand.kind {
                HirExprKind::Identifier {
                    symbol: Some(symbol),
                    ..
                } => Some(*symbol),
                _ => None,
            },
            HirExprKind::Identifier {
                symbol: Some(symbol),
                ..
            } => match self.pointer_origins.get(symbol) {
                Some(PointerOrigin::Local(target)) => Some(*target),
                _ => None,
            },
            HirExprKind::Parenthesized { inner } => self.pointer_pointee_symbol(inner),
            _ => None,
        }
    }

    fn check_pointer_target_lifetime(
        &mut self,
        target: SymbolId,
        origin: PointerOrigin,
        span: Span,
    ) {
        let origin_symbol = match origin {
            PointerOrigin::Local(symbol) => symbol,
            PointerOrigin::MayLocal => {
                if self
                    .symbols
                    .symbol(target)
                    .map(|symbol| symbol.kind != SymbolKind::Parameter)
                    .unwrap_or(false)
                {
                    self.report(
                        SemanticMessage::InvalidPointerOperation {
                            problem: PointerProblem::AddressOutlivesPointer,
                        },
                        span,
                    );
                }
                return;
            }
            _ => return,
        };
        let Some(target_symbol) = self.symbols.symbol(target) else {
            return;
        };
        if target_symbol.kind == SymbolKind::Parameter {
            // Reassigning a pointer parameter only changes the local copy.
            // Returning it is checked separately.
            return;
        }
        let Some(origin_symbol) = self.symbols.symbol(origin_symbol) else {
            return;
        };
        if target_symbol.scope != origin_symbol.scope
            && self.scope_is_ancestor(target_symbol.scope, origin_symbol.scope)
        {
            self.report(
                SemanticMessage::InvalidPointerOperation {
                    problem: PointerProblem::AddressOutlivesPointer,
                },
                span,
            );
        }
    }

    fn scope_is_ancestor(&self, ancestor: ScopeId, mut current: ScopeId) -> bool {
        loop {
            if current == ancestor {
                return true;
            }
            let Some(parent) = self.symbols.scope(current).and_then(|scope| scope.parent()) else {
                return false;
            };
            current = parent;
        }
    }

    /// Whether an expression contains a direct address-of a local variable or
    /// parameter in a returned pointer expression. This conservative walk also
    /// catches local addresses passed through intermediate pointer-returning
    /// calls. Indirect escapes through assignments are handled by provenance.
    fn escapes_local_address(&self, expression: &HirExpr) -> bool {
        match &expression.kind {
            HirExprKind::PointerAddress { operand } => match &operand.kind {
                HirExprKind::Identifier {
                    symbol: Some(symbol),
                    ..
                } => self
                    .symbols
                    .symbol(*symbol)
                    .map(|symbol| {
                        matches!(symbol.kind, SymbolKind::Variable | SymbolKind::Parameter)
                    })
                    .unwrap_or(false),
                _ => self.escapes_local_address(operand),
            },
            HirExprKind::Unary { operand, .. } => self.escapes_local_address(operand),
            HirExprKind::Binary { left, right, .. } => {
                self.escapes_local_address(left) || self.escapes_local_address(right)
            }
            HirExprKind::Convert { value, .. } => self.escapes_local_address(value),
            HirExprKind::Parenthesized { inner } => self.escapes_local_address(inner),
            HirExprKind::PointerValue { operand } => self.escapes_local_address(operand),
            HirExprKind::Call { args, .. } => args
                .iter()
                .any(|argument| self.escapes_local_address(argument)),
            _ => false,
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

    fn maybe_warn_shadow(&mut self, scope: ScopeId, name: &str, span: Span) {
        if !self.options.shadowing_warning {
            return;
        }
        let Some(outer) = self.symbols.lookup_outer(scope, name) else {
            return;
        };
        let outer_kind = self
            .symbols
            .symbol(outer)
            .map(|symbol| symbol.scope)
            .and_then(|scope| self.symbols.scope(scope))
            .map(|scope| scope.kind());
        if matches!(outer_kind, Some(ScopeKind::Prelude)) {
            return;
        }
        self.report(
            SemanticMessage::ShadowedDeclaration {
                name: name.to_string(),
            },
            span,
        );
    }

    fn coerce(
        &mut self,
        expression: HirExpr,
        expected: TypeId,
        context: TypeContext,
        span: Span,
    ) -> HirExpr {
        if expression.ty == expected
            || self.types.is_error(expression.ty)
            || self.types.is_error(expected)
        {
            return expression;
        }
        if self.implicitly_convertible(expression.ty, expected) {
            let from = expression.ty;
            let expression_span = expression.span;
            return HirExpr {
                kind: HirExprKind::Convert {
                    value: Box::new(expression),
                    explicit: false,
                    from,
                },
                ty: expected,
                span: expression_span,
            };
        }
        let found = self.type_name(expression.ty);
        let expected_name = self.type_name(expected);
        self.report(
            SemanticMessage::IncompatibleTypes {
                found,
                expected: expected_name,
                context,
            },
            span,
        );
        expression
    }

    fn apply_implicit(&self, expression: HirExpr, target: TypeId) -> HirExpr {
        if expression.ty == target
            || self.types.is_error(expression.ty)
            || self.types.is_error(target)
        {
            return expression;
        }
        if self.implicitly_convertible(expression.ty, target) {
            let from = expression.ty;
            let span = expression.span;
            HirExpr {
                kind: HirExprKind::Convert {
                    value: Box::new(expression),
                    explicit: false,
                    from,
                },
                ty: target,
                span,
            }
        } else {
            expression
        }
    }

    fn implicitly_convertible(&self, from: TypeId, target: TypeId) -> bool {
        if from == target {
            return true;
        }
        let Some(from_kind) = self.types.kind(from) else {
            return false;
        };
        let Some(target_kind) = self.types.kind(target) else {
            return false;
        };
        if let (Some(from_rank), Some(target_rank)) =
            (integer_rank(from_kind), integer_rank(target_kind))
        {
            return target_rank >= from_rank;
        }
        matches!(
            (from_kind, target_kind),
            (
                TypeKind::Byte | TypeKind::Short | TypeKind::Integer,
                TypeKind::Double
            ) | (TypeKind::Decimal, TypeKind::Double)
        )
    }

    fn explicit_conversion_allowed(&self, from: TypeId, target: TypeId) -> bool {
        if from == target {
            return true;
        }
        let Some(from_kind) = self.types.kind(from) else {
            return false;
        };
        let Some(target_kind) = self.types.kind(target) else {
            return false;
        };
        if self.types.is_numeric(from) && self.types.is_numeric(target) {
            return true;
        }
        matches!(
            (from_kind, target_kind),
            (TypeKind::Character, TypeKind::Byte)
                | (TypeKind::Character, TypeKind::Short)
                | (TypeKind::Character, TypeKind::Integer)
                | (TypeKind::Character, TypeKind::Long)
                | (TypeKind::Byte, TypeKind::Character)
                | (TypeKind::Short, TypeKind::Character)
                | (TypeKind::Integer, TypeKind::Character)
                | (TypeKind::Long, TypeKind::Character)
        )
    }

    fn convert_const(&self, value: ConstValue, target: TypeId) -> Option<ConstValue> {
        let target_kind = self.types.kind(target)?;
        match (value, target_kind) {
            (ConstValue::Int(value), TypeKind::Byte)
            | (ConstValue::Int(value), TypeKind::Short)
            | (ConstValue::Int(value), TypeKind::Integer)
            | (ConstValue::Int(value), TypeKind::Long) => {
                if self.integer_fits(value, target) {
                    Some(ConstValue::Int(value))
                } else {
                    None
                }
            }
            (ConstValue::Int(value), TypeKind::Decimal) => {
                let converted = value as f32;
                if converted.is_finite() {
                    Some(ConstValue::Float(converted as f64))
                } else {
                    None
                }
            }
            (ConstValue::Int(value), TypeKind::Double) => {
                let converted = value as f64;
                if converted.is_finite() {
                    Some(ConstValue::Float(converted))
                } else {
                    None
                }
            }
            (ConstValue::Float(value), TypeKind::Byte)
            | (ConstValue::Float(value), TypeKind::Short)
            | (ConstValue::Float(value), TypeKind::Integer)
            | (ConstValue::Float(value), TypeKind::Long) => {
                if !value.is_finite() {
                    return None;
                }
                let (min, max) = self.types.integer_bounds(target)?;
                let truncated = value.trunc();
                // Compare against an exclusive upper bound. Using `max as f64` is
                // wrong for i64: i64::MAX rounds to 2^63, so 2^63.0 would pass.
                let lower = min as f64;
                let upper_exclusive = (max + 1) as f64;
                if truncated < lower || truncated >= upper_exclusive {
                    return None;
                }
                let result = truncated as i128;
                if !self.integer_fits(result, target) {
                    return None;
                }
                Some(ConstValue::Int(result))
            }
            (ConstValue::Float(value), TypeKind::Decimal) => {
                let converted = value as f32;
                if converted.is_finite() {
                    Some(ConstValue::Float(converted as f64))
                } else {
                    None
                }
            }
            (ConstValue::Float(value), TypeKind::Double) => Some(ConstValue::Float(value)),
            (ConstValue::Char(value), TypeKind::Byte)
            | (ConstValue::Char(value), TypeKind::Short)
            | (ConstValue::Char(value), TypeKind::Integer)
            | (ConstValue::Char(value), TypeKind::Long) => {
                let code = value as i128;
                if self.integer_fits(code, target) {
                    Some(ConstValue::Int(code))
                } else {
                    None
                }
            }
            (ConstValue::Int(value), TypeKind::Character) => {
                if !(0..=0x10FFFF).contains(&value) {
                    return None;
                }
                char::from_u32(value as u32).map(ConstValue::Char)
            }
            (ConstValue::Char(value), TypeKind::Character) => Some(ConstValue::Char(value)),
            _ => None,
        }
    }

    fn const_value(&self, expression: &HirExpr) -> Option<ConstValue> {
        match &expression.kind {
            HirExprKind::IntegerLiteral { value, .. } => Some(ConstValue::Int(*value)),
            HirExprKind::FloatLiteral { value, .. } => Some(ConstValue::Float(*value)),
            HirExprKind::CharacterLiteral { value, .. } => Some(ConstValue::Char(*value)),
            HirExprKind::Parenthesized { inner } => self.const_value(inner),
            HirExprKind::Unary { op, operand } => {
                let value = self.const_value(operand)?;
                match (op, value) {
                    (ast::UnaryOp::Plus, ConstValue::Int(value)) => Some(ConstValue::Int(value)),
                    (ast::UnaryOp::Negate, ConstValue::Int(value)) => {
                        value.checked_neg().map(ConstValue::Int)
                    }
                    (ast::UnaryOp::Plus, ConstValue::Float(value)) => {
                        Some(ConstValue::Float(self.round_float(value, expression.ty)))
                    }
                    (ast::UnaryOp::Negate, ConstValue::Float(value)) => {
                        Some(ConstValue::Float(self.round_float(-value, expression.ty)))
                    }
                    _ => None,
                }
            }
            HirExprKind::Binary { op, left, right } => {
                let left = self.const_value(left)?;
                let right = self.const_value(right)?;
                match (left, right) {
                    (ConstValue::Int(a), ConstValue::Int(b)) => match op {
                        ast::BinaryOp::Add => a.checked_add(b).map(ConstValue::Int),
                        ast::BinaryOp::Subtract => a.checked_sub(b).map(ConstValue::Int),
                        ast::BinaryOp::Multiply => a.checked_mul(b).map(ConstValue::Int),
                        ast::BinaryOp::Divide => a.checked_div(b).map(ConstValue::Int),
                        ast::BinaryOp::Remainder => a.checked_rem(b).map(ConstValue::Int),
                        _ => None,
                    },
                    (ConstValue::Float(a), ConstValue::Float(b)) => {
                        if self.types.kind(expression.ty) == Some(TypeKind::Decimal) {
                            // Evaluate binary32 at binary32 precision after each
                            // operation. Converting an f64 result to f32 would
                            // introduce a double-rounding step for division.
                            let a = a as f32;
                            let b = b as f32;
                            let value = match op {
                                ast::BinaryOp::Add => a + b,
                                ast::BinaryOp::Subtract => a - b,
                                ast::BinaryOp::Multiply => a * b,
                                ast::BinaryOp::Divide => a / b,
                                ast::BinaryOp::Remainder => a % b,
                                _ => return None,
                            };
                            Some(ConstValue::Float(value as f64))
                        } else {
                            let value = match op {
                                ast::BinaryOp::Add => a + b,
                                ast::BinaryOp::Subtract => a - b,
                                ast::BinaryOp::Multiply => a * b,
                                ast::BinaryOp::Divide => a / b,
                                ast::BinaryOp::Remainder => a % b,
                                _ => return None,
                            };
                            Some(ConstValue::Float(value))
                        }
                    }
                    _ => None,
                }
            }
            HirExprKind::Convert { value, .. } => {
                let value = self.const_value(value)?;
                self.convert_const(value, expression.ty)
            }
            _ => None,
        }
    }

    fn common_arithmetic_type(&self, left: TypeId, right: TypeId) -> Option<TypeId> {
        if self.types.is_error(left) || self.types.is_error(right) {
            return None;
        }
        if !self.types.is_numeric(left) || !self.types.is_numeric(right) {
            return None;
        }
        if left == right {
            return Some(left);
        }
        let left_kind = self.types.kind(left)?;
        let right_kind = self.types.kind(right)?;
        if let (Some(left_rank), Some(right_rank)) =
            (integer_rank(left_kind), integer_rank(right_kind))
        {
            let primitive = match left_rank.max(right_rank) {
                0 => Primitive::Byte,
                1 => Primitive::Short,
                2 => Primitive::Integer,
                _ => Primitive::Long,
            };
            return Some(self.types.primitive(primitive));
        }
        match (self.types.is_float(left), self.types.is_float(right)) {
            (true, true) => {
                if matches!(left_kind, TypeKind::Double) || matches!(right_kind, TypeKind::Double) {
                    Some(self.types.primitive(Primitive::Double))
                } else {
                    Some(self.types.primitive(Primitive::Decimal))
                }
            }
            (true, false) if matches!(left_kind, TypeKind::Double) => {
                if matches!(
                    right_kind,
                    TypeKind::Byte | TypeKind::Short | TypeKind::Integer
                ) {
                    Some(self.types.primitive(Primitive::Double))
                } else {
                    None
                }
            }
            (false, true) if matches!(right_kind, TypeKind::Double) => {
                if matches!(
                    left_kind,
                    TypeKind::Byte | TypeKind::Short | TypeKind::Integer
                ) {
                    Some(self.types.primitive(Primitive::Double))
                } else {
                    None
                }
            }
            _ => None,
        }
    }

    fn integer_fits(&self, value: i128, ty: TypeId) -> bool {
        match self.types.integer_bounds(ty) {
            Some((min, max)) => value >= min && value <= max,
            None => false,
        }
    }

    fn round_float(&self, value: f64, ty: TypeId) -> f64 {
        if self.types.kind(ty) == Some(TypeKind::Decimal) {
            (value as f32) as f64
        } else {
            value
        }
    }

    fn displayable(&self, ty: TypeId) -> bool {
        matches!(
            self.types.kind(ty),
            Some(
                TypeKind::Byte
                    | TypeKind::Short
                    | TypeKind::Integer
                    | TypeKind::Long
                    | TypeKind::Decimal
                    | TypeKind::Double
                    | TypeKind::Boolean
                    | TypeKind::Character
                    | TypeKind::String
            )
        )
    }

    fn type_name(&self, ty: TypeId) -> String {
        match self.types.kind(ty) {
            Some(TypeKind::Byte) => self.choose("octet", "byte").to_string(),
            Some(TypeKind::Short) => self.choose("court", "short").to_string(),
            Some(TypeKind::Integer) => self.choose("entier", "integer").to_string(),
            Some(TypeKind::Long) => "long".to_string(),
            Some(TypeKind::Decimal) => "decimal".to_string(),
            Some(TypeKind::Double) => "double".to_string(),
            Some(TypeKind::Boolean) => self.choose("booleen", "boolean").to_string(),
            Some(TypeKind::Character) => self.choose("caractere", "character").to_string(),
            Some(TypeKind::String) => self.choose("texte", "string").to_string(),
            Some(TypeKind::Void) => self.choose("vide", "void").to_string(),
            Some(TypeKind::Pointer(target)) => {
                format!(
                    "{}<{}>",
                    self.choose("Pointeur", "Pointer"),
                    self.type_name(target)
                )
            }
            Some(TypeKind::Error) | None => self.choose("type inconnu", "unknown type").to_string(),
        }
    }

    fn choose(&self, french: &'static str, english: &'static str) -> &'static str {
        match self.locale {
            Locale::French => french,
            Locale::English => english,
        }
    }

    fn report(&mut self, message: SemanticMessage, span: impl Into<Option<Span>>) {
        self.diagnostics
            .push(message.to_diagnostic(self.locale, span));
    }
}

fn merge_pointer_origins(
    left: &HashMap<SymbolId, PointerOrigin>,
    right: &HashMap<SymbolId, PointerOrigin>,
) -> HashMap<SymbolId, PointerOrigin> {
    let mut merged = HashMap::new();
    for symbol in left.keys().chain(right.keys()) {
        let a = left.get(symbol).copied().unwrap_or(PointerOrigin::Unknown);
        let b = right.get(symbol).copied().unwrap_or(PointerOrigin::Unknown);
        merged.insert(*symbol, merge_pointer_origin(a, b));
    }
    merged
}

fn merge_pointer_origin(left: PointerOrigin, right: PointerOrigin) -> PointerOrigin {
    if left == right {
        return left;
    }
    if matches!(left, PointerOrigin::MayLocal) || matches!(right, PointerOrigin::MayLocal) {
        return PointerOrigin::MayLocal;
    }
    if matches!(left, PointerOrigin::Local(_)) || matches!(right, PointerOrigin::Local(_)) {
        return PointerOrigin::MayLocal;
    }
    PointerOrigin::Unknown
}

fn comparison_operator_text(op: ast::BinaryOp) -> &'static str {
    match op {
        ast::BinaryOp::Equal => "==",
        ast::BinaryOp::NotEqual => "!=",
        ast::BinaryOp::Less => "<",
        ast::BinaryOp::LessEqual => "<=",
        ast::BinaryOp::Greater => ">",
        ast::BinaryOp::GreaterEqual => ">=",
        _ => "?",
    }
}

fn integer_rank(kind: TypeKind) -> Option<u8> {
    match kind {
        TypeKind::Byte => Some(0),
        TypeKind::Short => Some(1),
        TypeKind::Integer => Some(2),
        TypeKind::Long => Some(3),
        _ => None,
    }
}

fn is_context_literal(expression: &ast::Expr) -> bool {
    match expression {
        ast::Expr::IntegerLiteral { .. } | ast::Expr::FloatLiteral { .. } => true,
        ast::Expr::Unary { operand, .. } => is_context_literal(operand),
        ast::Expr::Parenthesized { inner, .. } => is_context_literal(inner),
        _ => false,
    }
}

fn block_guarantees_return(block: &HirBlock) -> bool {
    block
        .statements
        .last()
        .map(statement_guarantees_return)
        .unwrap_or(false)
}

fn statement_guarantees_return(statement: &HirStmt) -> bool {
    match statement {
        HirStmt::Return(_) => true,
        HirStmt::Block(block) => block_guarantees_return(block),
        HirStmt::If(statement) => {
            block_guarantees_return(&statement.then_block)
                && statement
                    .else_branch
                    .as_ref()
                    .map(else_guarantees_return)
                    .unwrap_or(false)
        }
        // The body executes at least once, but break/continue can leave or
        // restart it before a later return is reached.
        HirStmt::DoWhile(statement) => {
            block_guarantees_return(&statement.body) && !block_has_loop_control(&statement.body)
        }
        // Loops may execute zero times and are not assumed to terminate.
        HirStmt::While(_) | HirStmt::For(_) => false,
        _ => false,
    }
}

fn block_has_loop_control(block: &HirBlock) -> bool {
    block.statements.iter().any(statement_has_loop_control)
}

fn statement_has_loop_control(statement: &HirStmt) -> bool {
    match statement {
        HirStmt::Break(_) | HirStmt::Continue(_) => true,
        HirStmt::Block(block) => block_has_loop_control(block),
        HirStmt::If(statement) => {
            block_has_loop_control(&statement.then_block)
                || statement
                    .else_branch
                    .as_ref()
                    .map(else_has_loop_control)
                    .unwrap_or(false)
        }
        HirStmt::While(_) | HirStmt::For(_) | HirStmt::DoWhile(_) => false,
        _ => false,
    }
}

fn else_has_loop_control(branch: &HirElseBranch) -> bool {
    match branch {
        HirElseBranch::Block(block) => block_has_loop_control(block),
        HirElseBranch::If(statement) => {
            block_has_loop_control(&statement.then_block)
                || statement
                    .else_branch
                    .as_ref()
                    .map(else_has_loop_control)
                    .unwrap_or(false)
        }
    }
}

fn else_guarantees_return(branch: &HirElseBranch) -> bool {
    match branch {
        HirElseBranch::Block(block) => block_guarantees_return(block),
        HirElseBranch::If(statement) => statement_guarantees_return_if(statement),
    }
}

fn statement_guarantees_return_if(statement: &HirIf) -> bool {
    block_guarantees_return(&statement.then_block)
        && statement
            .else_branch
            .as_ref()
            .map(else_guarantees_return)
            .unwrap_or(false)
}
