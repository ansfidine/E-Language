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
    AssignStmt, AssignTarget, BinaryOp, Block, DefineStmt, DisplayStmt, Expr, FunctionDecl, Item,
    Param, Program, ReturnStmt, Stmt, TypeKind, TypeRef, UnaryOp,
};

pub(crate) fn program(program: &Program) -> String {
    let mut out = String::from("(program");
    for item in &program.items {
        out.push(' ');
        match item {
            Item::Include(include) => {
                out.push_str(&format!("(include \"{}\")", escape(&include.path)));
            }
            Item::Function(function) => write_function(&mut out, function),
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
    out.push_str(&format!(" (returns {returns}) "));
    write_block(out, &function.body);
    out.push(')');
}

fn write_param(out: &mut String, param: &Param) {
    let ty = type_ref(&param.ty);
    let ty = if param.is_array {
        format!("(array {ty})")
    } else {
        ty
    };
    out.push_str(&format!(" (param {} {ty})", param.name));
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
    }
}

fn write_define(out: &mut String, define: &DefineStmt) {
    out.push_str(&format!(
        "(define {} {} ",
        type_ref(&define.ty),
        define.name
    ));
    write_expr(out, &define.value);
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
        Expr::Call { callee, args, .. } => {
            out.push_str(&format!("(call {callee}"));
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
    }
}

fn unary_name(op: UnaryOp) -> &'static str {
    match op {
        UnaryOp::Plus => "pos",
        UnaryOp::Negate => "neg",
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
