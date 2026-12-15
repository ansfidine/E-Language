//! Canonical AST rendering for bilingual parity tests.
//!
//! The canonical form intentionally ignores:
//! - source spans,
//! - the language mode (French and English must render identically),
//! - language-specific spellings (keywords become node kinds).
//!
//! The entry point is always rendered as `main`, so `principal`/`main`
//! programs compare equal.

use crate::{
    AssignStmt, AssignTarget, BinaryOp, Block, DefineStmt, DisplayStmt, ElseBranch, Expr,
    ExternalBlock, FieldDecl, ForInitializer, FunctionDecl, Item, Param, Program, PrototypeDecl,
    ReturnStmt, Stmt, StructDecl, TypeKind, TypeRef, UnaryOp,
};

pub(crate) fn program(program: &Program) -> String {
    let mut out = String::from("(program");
    for item in &program.items {
        out.push(' ');
        match item {
            Item::Include(include) => {
                out.push_str(&format!("(include \"{}\")", escape(&include.path)));
            }
            Item::Struct(declaration) => write_struct(&mut out, declaration),
            Item::Function(function) => write_function(&mut out, function),
            Item::Prototype(prototype) => write_prototype(&mut out, prototype),
            Item::ExternalBlock(block) => write_external_block(&mut out, block),
        }
    }
    out.push(')');
    out
}

fn write_function(out: &mut String, function: &FunctionDecl) {
    out.push_str(&format!("(function {}", function.name));
    out.push_str(" (params");
    for param in &function.params {
        write_param(out, param);
    }
    out.push(')');
    let returns = function
        .return_type
        .as_ref()
        .map(type_ref)
        .unwrap_or_else(|| "none".to_string());
    out.push_str(&format!(" (returns {returns}"));
    for dimension in &function.return_array_dimensions {
        out.push_str(" (dim ");
        write_expr(out, &dimension.value);
        out.push(')');
    }
    out.push_str(") ");
    write_block(out, &function.body);
    out.push(')');
}

fn write_prototype(out: &mut String, prototype: &PrototypeDecl) {
    out.push_str(&format!("(prototype {}", prototype.name));
    out.push_str(" (params");
    for param in &prototype.params {
        write_param(out, param);
    }
    out.push(')');
    let returns = type_ref(&prototype.return_type);
    out.push_str(&format!(" (returns {returns}"));
    for dimension in &prototype.return_array_dimensions {
        out.push_str(" (dim ");
        write_expr(out, &dimension.value);
        out.push(')');
    }
    out.push_str("))");
}

fn write_external_block(out: &mut String, block: &ExternalBlock) {
    out.push_str(&format!("(extern \"{}\"", escape(&block.abi)));
    for function in &block.functions {
        out.push_str(&format!(" (external-function {}", function.name));
        out.push_str(" (params");
        for param in &function.params {
            write_param(out, param);
        }
        out.push(')');
        out.push_str(&format!(" (returns {})", type_ref(&function.return_type)));
        if let Some(symbol) = &function.native_symbol {
            out.push_str(&format!(" (symbol \"{}\")", escape(symbol)));
        }
        out.push(')');
    }
    out.push(')');
}

fn write_struct(out: &mut String, declaration: &StructDecl) {
    out.push_str(&format!("(struct {}", declaration.name));
    for field in &declaration.fields {
        out.push(' ');
        write_field(out, field);
    }
    out.push(')');
}

fn write_field(out: &mut String, field: &FieldDecl) {
    out.push_str(&format!("(field {} {}", type_ref(&field.ty), field.name));
    for dimension in &field.array_dimensions {
        out.push_str(" (dim ");
        write_expr(out, &dimension.value);
        out.push(')');
    }
    out.push(')');
}

fn write_param(out: &mut String, param: &Param) {
    let ty = type_ref(&param.ty);
    let ty = if param.is_array || !param.array_dimensions.is_empty() {
        format!("(array {ty})")
    } else {
        ty
    };
    out.push_str(&format!(" (param {} {ty}", param.name));
    for dimension in &param.array_dimensions {
        out.push_str(" (dim ");
        write_expr(out, &dimension.value);
        out.push(')');
    }
    out.push(')');
}

fn type_ref(ty: &TypeRef) -> String {
    match &ty.kind {
        TypeKind::Integer => "integer".to_string(),
        TypeKind::Decimal => "decimal".to_string(),
        TypeKind::Double => "double".to_string(),
        TypeKind::Character => "character".to_string(),
        TypeKind::String => "string".to_string(),
        TypeKind::Boolean => "boolean".to_string(),
        TypeKind::Void => "void".to_string(),
        TypeKind::Byte => "byte".to_string(),
        TypeKind::Short => "short".to_string(),
        TypeKind::Long => "long".to_string(),
        TypeKind::Pointer(inner) => format!("(pointer {})", type_ref(inner)),
        TypeKind::Generic { name, arguments } => {
            let arguments = arguments.iter().map(type_ref).collect::<Vec<_>>().join(" ");
            format!(
                "(generic {name}{}{})",
                if arguments.is_empty() { "" } else { " " },
                arguments
            )
        }
        TypeKind::Named(name) => format!("(named {name})"),
    }
}

fn write_block(out: &mut String, block: &Block) {
    out.push_str("(block");
    for statement in &block.statements {
        out.push(' ');
        write_stmt(out, statement);
    }
    out.push(')');
}

fn write_stmt(out: &mut String, statement: &Stmt) {
    match statement {
        Stmt::Block(block) => write_block(out, block),
        Stmt::Define(define) => write_define(out, define),
        Stmt::Assign(assign) => write_assign(out, assign),
        Stmt::Display(display) => write_display(out, display),
        Stmt::Return(ret) => write_return(out, ret),
        Stmt::If(statement) => write_if(out, statement),
        Stmt::While(statement) => {
            out.push_str("(while ");
            write_expr(out, &statement.condition);
            out.push(' ');
            write_block(out, &statement.body);
            out.push(')');
        }
        Stmt::For(statement) => write_for(out, statement),
        Stmt::SimplifiedLoop(statement) => write_simplified_loop(out, statement),
        Stmt::DoWhile(statement) => {
            out.push_str("(do ");
            write_block(out, &statement.body);
            out.push(' ');
            write_expr(out, &statement.condition);
            out.push(')');
        }
        Stmt::Break(_) => out.push_str("(break)"),
        Stmt::Continue(_) => out.push_str("(continue)"),
        Stmt::Expression(expression) => {
            out.push_str("(expr ");
            write_expr(out, expression);
            out.push(')');
        }
    }
}

fn write_if(out: &mut String, statement: &crate::IfStmt) {
    out.push_str("(if ");
    write_expr(out, &statement.condition);
    out.push(' ');
    write_block(out, &statement.then_block);
    if let Some(else_branch) = &statement.else_branch {
        out.push(' ');
        match else_branch {
            ElseBranch::Block(block) => {
                out.push_str("(else ");
                write_block(out, block);
                out.push(')');
            }
            ElseBranch::If(nested) => {
                out.push_str("(else ");
                write_if(out, nested);
                out.push(')');
            }
        }
    }
    out.push(')');
}

fn write_for(out: &mut String, statement: &crate::ForStmt) {
    out.push_str("(for ");
    match &statement.initializer {
        Some(ForInitializer::Define(define)) => write_define(out, define),
        Some(ForInitializer::Assign(assign)) => write_assign(out, assign),
        None => out.push_str("(none)"),
    }
    out.push(' ');
    if let Some(condition) = &statement.condition {
        write_expr(out, condition);
    } else {
        out.push_str("(none)");
    }
    out.push(' ');
    if let Some(update) = &statement.update {
        write_assign(out, update);
    } else {
        out.push_str("(none)");
    }
    out.push(' ');
    write_block(out, &statement.body);
    out.push(')');
}

fn write_simplified_loop(out: &mut String, statement: &crate::SimplifiedLoopStmt) {
    out.push_str("(range-loop ");
    if let Some(counter) = &statement.counter {
        out.push_str(&format!(
            "(counter {} {}) ",
            type_ref(&counter.ty),
            counter.name
        ));
    } else {
        out.push_str("(implicit-counter) ");
    }
    write_expr(out, &statement.start);
    out.push(' ');
    write_expr(out, &statement.end);
    out.push(' ');
    if let Some(step) = &statement.step {
        write_expr(out, step);
    } else {
        out.push_str("(none)");
    }
    out.push(' ');
    write_block(out, &statement.body);
    out.push(')');
}

fn write_define(out: &mut String, define: &DefineStmt) {
    out.push_str(&format!("(define {} {}", type_ref(&define.ty), define.name));
    for dimension in &define.array_dimensions {
        out.push_str(" (dim ");
        write_expr(out, &dimension.value);
        out.push(')');
    }
    out.push(' ');
    if let Some(value) = &define.value {
        write_expr(out, value);
    } else {
        out.push_str("(none)");
    }
    out.push(')');
}

fn write_assign(out: &mut String, assign: &AssignStmt) {
    out.push_str("(assign ");
    match &assign.target {
        AssignTarget::Variable { name, .. } => {
            out.push_str(&format!("(var {name})"));
        }
        AssignTarget::PointerValue { operand, .. } => {
            out.push_str("(deref ");
            write_expr(out, operand);
            out.push(')');
        }
        AssignTarget::Expression { expression, .. } => write_expr(out, expression),
    }
    out.push(' ');
    write_expr(out, &assign.value);
    out.push(')');
}

fn write_display(out: &mut String, display: &DisplayStmt) {
    out.push_str("(display ");
    write_expr(out, &display.value);
    out.push(')');
}

fn write_return(out: &mut String, ret: &ReturnStmt) {
    out.push_str("(return");
    if let Some(value) = &ret.value {
        out.push(' ');
        write_expr(out, value);
    }
    out.push(')');
}

fn write_expr(out: &mut String, expression: &Expr) {
    match expression {
        Expr::IntegerLiteral { text, .. } => out.push_str(&format!("(int {text})")),
        Expr::FloatLiteral { text, .. } => out.push_str(&format!("(float {text})")),
        Expr::BooleanLiteral { value, .. } => {
            out.push_str(if *value {
                "(bool true)"
            } else {
                "(bool false)"
            });
        }
        Expr::CharacterLiteral { value, .. } => {
            out.push_str(&format!("(char \"{}\")", escape(&value.to_string())));
        }
        Expr::StringLiteral { value, .. } => {
            out.push_str(&format!("(str \"{}\")", escape(value)));
        }
        Expr::NullLiteral { .. } => out.push_str("(null)"),
        Expr::Identifier { name, .. } => out.push_str(&format!("(id {name})")),
        Expr::Binary {
            op, left, right, ..
        } => {
            out.push('(');
            out.push_str(binary_name(*op));
            out.push(' ');
            write_expr(out, left);
            out.push(' ');
            write_expr(out, right);
            out.push(')');
        }
        Expr::Unary { op, operand, .. } => {
            out.push('(');
            out.push_str(unary_name(*op));
            out.push(' ');
            write_expr(out, operand);
            out.push(')');
        }
        Expr::Call {
            callee,
            type_arguments,
            args,
            ..
        } => {
            out.push_str(&format!("(call {callee}"));
            for ty in type_arguments {
                out.push_str(" (type ");
                out.push_str(&type_ref(ty));
                out.push(')');
            }
            for argument in args {
                out.push(' ');
                write_expr(out, argument);
            }
            out.push(')');
        }
        Expr::Convert { ty, value, .. } => {
            out.push_str(&format!("(convert {} ", type_ref(ty)));
            write_expr(out, value);
            out.push(')');
        }
        Expr::PointerAddress { operand, .. } => {
            out.push_str("(address ");
            write_expr(out, operand);
            out.push(')');
        }
        Expr::PointerValue { operand, .. } => {
            out.push_str("(deref ");
            write_expr(out, operand);
            out.push(')');
        }
        Expr::Index { base, index, .. } => {
            out.push_str("(index ");
            write_expr(out, base);
            out.push(' ');
            write_expr(out, index);
            out.push(')');
        }
        Expr::Member { base, field, .. } => {
            out.push_str("(member ");
            write_expr(out, base);
            out.push_str(&format!(" {field})"));
        }
        Expr::InitializerList { elements, .. } => {
            out.push_str("(init");
            for element in elements {
                out.push(' ');
                write_expr(out, element);
            }
            out.push(')');
        }
        Expr::NamedInitializer {
            type_name, fields, ..
        } => {
            out.push_str(&format!("(named-init {type_name}"));
            for field in fields {
                out.push_str(&format!(" (field {}", field.name));
                out.push(' ');
                write_expr(out, &field.value);
                out.push(')');
            }
            out.push(')');
        }
        Expr::Parenthesized { inner, .. } => {
            out.push_str("(paren ");
            write_expr(out, inner);
            out.push(')');
        }
    }
}

fn binary_name(op: BinaryOp) -> &'static str {
    match op {
        BinaryOp::Add => "add",
        BinaryOp::Subtract => "sub",
        BinaryOp::Multiply => "mul",
        BinaryOp::Divide => "div",
        BinaryOp::Remainder => "mod",
        BinaryOp::Equal => "eq",
        BinaryOp::NotEqual => "ne",
        BinaryOp::Less => "lt",
        BinaryOp::LessEqual => "le",
        BinaryOp::Greater => "gt",
        BinaryOp::GreaterEqual => "ge",
        BinaryOp::LogicalAnd => "and",
        BinaryOp::LogicalOr => "or",
    }
}

fn unary_name(op: UnaryOp) -> &'static str {
    match op {
        UnaryOp::Plus => "pos",
        UnaryOp::Negate => "neg",
        UnaryOp::Not => "not",
    }
}

fn escape(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for character in text.chars() {
        match character {
            '\\' => escaped.push_str("\\\\"),
            '"' => escaped.push_str("\\\""),
            '\n' => escaped.push_str("\\n"),
            '\t' => escaped.push_str("\\t"),
            '\r' => escaped.push_str("\\r"),
            other => escaped.push(other),
        }
    }
    escaped
}
