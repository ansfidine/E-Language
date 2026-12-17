//! M04.2 semantic/type-checking tests.

use std::collections::HashSet;

use ec_diagnostics::{Locale, Severity};
use ec_types::{Primitive, TypeKind};

use crate::hir::{
    HirAssign, HirAssignTarget, HirBlock, HirDefine, HirExpr, HirExprKind, HirFunction, HirStmt,
};
use crate::symbols::{ScopeKind, Symbol};
use crate::{
    analyze, analyze_project, analyze_with_options, ModuleInput, SemanticOptions, SemanticOutput,
};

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

fn parse_program(source: &str) -> ec_ast::Program {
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
    parsed.program
}

fn analyze_options(source: &str, options: SemanticOptions) -> SemanticOutput {
    let lexed = ec_lexer::lex_str(source);
    assert!(lexed.diagnostics.is_empty(), "{:?}", lexed.diagnostics);
    let parsed = ec_parser::parse(source, lexed.tokens, lexed.mode, lexed.diagnostic_locale);
    assert!(parsed.diagnostics.is_empty(), "{:?}", parsed.diagnostics);
    analyze_with_options(&parsed.program, lexed.diagnostic_locale, options)
}

fn analyze_file(path: &str) -> SemanticOutput {
    let text =
        std::fs::read_to_string(path).unwrap_or_else(|error| panic!("cannot read {path}: {error}"));
    analyze_source(&text)
}

fn codes(output: &SemanticOutput) -> Vec<&'static str> {
    output.diagnostics.iter().map(|d| d.code).collect()
}

fn assert_clean(output: &SemanticOutput) {
    assert!(
        !output.diagnostics.has_errors(),
        "unexpected diagnostics: {:?}",
        output.diagnostics
    );
}

fn assert_has_code(output: &SemanticOutput, code: &str) {
    assert!(
        codes(output).contains(&code),
        "expected {code}, got {:?}: {:?}",
        codes(output),
        output.diagnostics
    );
}

fn find_function<'a>(output: &'a SemanticOutput, name: &str) -> Option<&'a HirFunction> {
    output
        .program
        .functions
        .iter()
        .find(|function| function.name == name)
}

fn find_define<'a>(block: &'a HirBlock, name: &str) -> Option<&'a HirDefine> {
    for statement in &block.statements {
        match statement {
            HirStmt::Define(define) if define.name == name => return Some(define),
            HirStmt::Block(block) => {
                if let Some(found) = find_define(block, name) {
                    return Some(found);
                }
            }
            _ => {}
        }
    }
    None
}

fn define_expr(define: &crate::hir::HirDefine) -> &HirExpr {
    match &define.initializer {
        crate::hir::HirInitializer::Expr(expression) => expression,
        other => panic!("expected expression initializer, got {other:?}"),
    }
}

fn first_display(block: &HirBlock) -> Option<&HirExpr> {
    for statement in &block.statements {
        match statement {
            HirStmt::Display(expression) => return Some(expression),
            HirStmt::Block(block) => {
                if let Some(found) = first_display(block) {
                    return Some(found);
                }
            }
            _ => {}
        }
    }
    None
}

fn program_symbol<'a>(output: &'a SemanticOutput, name: &str) -> Option<&'a Symbol> {
    output.symbols.symbols().iter().find(|symbol| {
        symbol.name == name
            && output
                .symbols
                .scope(symbol.scope)
                .map(|scope| matches!(scope.kind(), ScopeKind::Program | ScopeKind::Module))
                .unwrap_or(false)
    })
}

fn prelude_symbol<'a>(output: &'a SemanticOutput, name: &str) -> Option<&'a Symbol> {
    output.symbols.symbols().iter().find(|symbol| {
        symbol.name == name
            && output
                .symbols
                .scope(symbol.scope)
                .map(|scope| scope.kind() == ScopeKind::Prelude)
                .unwrap_or(false)
    })
}

// --- Primitive types -------------------------------------------------------

#[test]
fn primitive_type_examples_are_valid_in_both_languages() {
    for path in ["../../examples/fr/types.e", "../../examples/en/types.e"] {
        let output = analyze_file(path);
        assert_clean(&output);
    }
}

#[test]
fn primitive_symbols_get_canonical_type_ids() {
    let output = analyze_source(
        "@lang en;\nfunction main() {\n    define byte b = 1;\n    define short s = -15;\n    define integer i = 25;\n    define long l = 8000000000;\n    define decimal d = 19.95;\n    define double f = 3.14;\n    define boolean ok = true;\n    define character c = 'A';\n    define string t = \"Steve\";\n    return 0;\n}\n",
    );
    assert_clean(&output);
    let expected = [
        ("b", TypeKind::Byte),
        ("s", TypeKind::Short),
        ("i", TypeKind::Integer),
        ("l", TypeKind::Long),
        ("d", TypeKind::Decimal),
        ("f", TypeKind::Double),
        ("ok", TypeKind::Boolean),
        ("c", TypeKind::Character),
        ("t", TypeKind::String),
    ];
    let mut ids = HashSet::new();
    for (name, kind) in expected {
        let symbol = output
            .symbols
            .symbols()
            .iter()
            .find(|symbol| symbol.name == name && symbol.type_id.is_some())
            .expect("typed symbol");
        let type_id = symbol.type_id.expect("type id");
        assert_eq!(output.types.kind(type_id), Some(kind), "{name}");
        assert!(ids.insert(type_id), "duplicate type id for {name}");
    }
    assert_eq!(output.types.primitive(Primitive::Integer).index(), 2);
    assert_eq!(output.types.primitive(Primitive::Void).index(), 9);
}

#[test]
fn void_variables_are_rejected() {
    let output =
        analyze_source("@lang en;\nfunction main() { define void nothing = 1; return 0; }\n");
    assert_has_code(&output, "E-T0001");
}

#[test]
fn integer_boundaries_accept_exact_limits() {
    let output = analyze_source(
        "@lang en;\nfunction main() {\n    define byte b0 = 0;\n    define byte b1 = 255;\n    define short s0 = -32768;\n    define short s1 = 32767;\n    define integer i0 = -2147483648;\n    define integer i1 = 2147483647;\n    define long l0 = -9223372036854775808;\n    define long l1 = 9223372036854775807;\n    return 0;\n}\n",
    );
    assert_clean(&output);
}

#[test]
fn minimum_integer_literals_fold_correctly() {
    let output = analyze_source(
        "@lang en;\nfunction main() {\n    define short s = -32768;\n    define integer i = -2147483648;\n    define long l = -9223372036854775808;\n    return 0;\n}\n",
    );
    assert_clean(&output);
    let function = find_function(&output, "main").expect("main");
    let s = find_define(&function.body, "s").expect("s");
    match &define_expr(s).kind {
        HirExprKind::IntegerLiteral { value, .. } => assert_eq!(*value, -32768),
        other => panic!("expected folded short minimum, got {other:?}"),
    }
    let i = find_define(&function.body, "i").expect("i");
    match &define_expr(i).kind {
        HirExprKind::IntegerLiteral { value, .. } => assert_eq!(*value, -2147483648),
        other => panic!("expected folded integer minimum, got {other:?}"),
    }
    let l = find_define(&function.body, "l").expect("l");
    match &define_expr(l).kind {
        HirExprKind::IntegerLiteral { value, .. } => assert_eq!(*value, -9223372036854775808),
        other => panic!("expected folded long minimum, got {other:?}"),
    }
}

#[test]
fn out_of_range_integer_literals_are_rejected() {
    let cases = [
        ("byte", "256"),
        ("byte", "-1"),
        ("short", "32768"),
        ("short", "-32769"),
        ("integer", "2147483648"),
        ("integer", "-2147483649"),
        ("long", "9223372036854775808"),
        ("long", "-9223372036854775809"),
    ];
    for (ty, literal) in cases {
        let source =
            format!("@lang en;\nfunction main() {{ define {ty} value = {literal}; return 0; }}\n");
        let output = analyze_source(&source);
        assert!(
            output.diagnostics.has_errors(),
            "expected an error for {ty} {literal}"
        );
        let found = codes(&output);
        assert!(
            found
                .iter()
                .any(|code| *code == "E-T0015" || *code == "E-T0007"),
            "unexpected codes for {ty} {literal}: {found:?}"
        );
    }
}

#[test]
fn default_integer_literal_outside_integer_is_rejected() {
    let output = analyze_source("@lang en;\nfunction main() { display 8000000000; return 0; }\n");
    assert_has_code(&output, "E-T0015");
}

// --- Arithmetic ------------------------------------------------------------

#[test]
fn arithmetic_precedence_is_represented_in_hir() {
    let output = analyze_source("@lang en;\nfunction main() { display 10 + 5 * 2; return 0; }\n");
    assert_clean(&output);
    let function = find_function(&output, "main").expect("main");
    let expression = first_display(&function.body).expect("display");
    match &expression.kind {
        HirExprKind::Binary {
            op: ec_ast::BinaryOp::Add,
            right,
            ..
        } => {
            assert!(matches!(
                &right.kind,
                HirExprKind::Binary {
                    op: ec_ast::BinaryOp::Multiply,
                    ..
                }
            ));
        }
        other => panic!("expected add, got {other:?}"),
    }
}

#[test]
fn constant_overflow_is_rejected() {
    let cases = [
        "display 2147483647 + 1;",
        "display 50000 * 50000;",
        "define short x = 30000 + 30000;",
        "define byte x = -1;",
        "display -2147483648 / -1;",
    ];
    for statement in cases {
        let source = format!("@lang en;\nfunction main() {{ {statement} return 0; }}\n");
        let output = analyze_source(&source);
        assert_has_code(&output, "E-T0007");
    }
}

#[test]
fn division_and_remainder_by_zero_are_rejected() {
    for statement in ["display 10 / 0;", "display 10 % 0;"] {
        let source = format!("@lang en;\nfunction main() {{ {statement} return 0; }}\n");
        let output = analyze_source(&source);
        assert_has_code(&output, "E-T0008");
    }
}

#[test]
fn ordinary_integer_division_and_remainder_type_check() {
    let output = analyze_source(
        "@lang en;\nfunction main() { display 10 / 3; display 7 % 3; display -7 / 2; return 0; }\n",
    );
    assert_clean(&output);
}

#[test]
fn invalid_arithmetic_operands_are_rejected() {
    let output = analyze_source(
        "@lang en;\nfunction main() { display \"text\" + 1; display true * 2; return 0; }\n",
    );
    assert_has_code(&output, "E-T0006");
}

// --- Floating point --------------------------------------------------------

#[test]
fn floating_point_types_and_operations_type_check() {
    let output = analyze_source(
        "@lang en;\nfunction main() {\n    define decimal d = 1.5;\n    define double x = 2.5;\n    display d + 1;\n    display 1 + d;\n    display x + 1;\n    display 1.0 / 0.0;\n    display 0.0 / 0.0;\n    return 0;\n}\n",
    );
    assert_clean(&output);
}

#[test]
fn float_to_integer_conversion_rejects_non_finite_values() {
    for conversion in ["convert<integer>(1.0 / 0.0)", "convert<integer>(0.0 / 0.0)"] {
        let source = format!("@lang en;\nfunction main() {{ display {conversion}; return 0; }}\n");
        let output = analyze_source(&source);
        assert_has_code(&output, "E-T0009");
    }
}

#[test]
fn floating_special_values_follow_ieee_contract() {
    let output = analyze_source(
        "@lang en;\nfunction main() { display -0.0; display 1.0 / 0.0; display 0.0 / 0.0; return 0; }\n",
    );
    assert_clean(&output);
}

#[test]
fn floating_literal_overflow_is_rejected() {
    let digits = "9".repeat(400);
    let source = format!("@lang en;\nfunction main() {{ display {digits}.0; return 0; }}\n");
    let output = analyze_source(&source);
    assert_has_code(&output, "E-T0015");
}

#[test]
fn float_to_integer_conversion_truncates_finite_values() {
    let output = analyze_source(
        "@lang en;\nfunction main() { display convert<integer>(19.95); return 0; }\n",
    );
    assert_clean(&output);
}

#[test]
fn implicit_float_narrowing_is_rejected() {
    let output = analyze_source(
        "@lang en;\nfunction main() { define double d = 1.0; define decimal m = d; return 0; }\n",
    );
    assert_has_code(&output, "E-T0002");
}

#[test]
fn integer_to_decimal_requires_explicit_conversion() {
    let output = analyze_source(
        "@lang en;\nfunction main() { define integer i = 1; define decimal d = i; return 0; }\n",
    );
    assert_has_code(&output, "E-T0002");
}

// --- Conversions -----------------------------------------------------------

#[test]
fn widening_conversions_are_implicit() {
    let output = analyze_source(
        "@lang en;\nfunction main() {\n    define byte b = 1;\n    define short s = b;\n    define integer i = s;\n    define long l = i;\n    define double d = i;\n    define decimal m = 1.5;\n    define double n = m;\n    return 0;\n}\n",
    );
    assert_clean(&output);
}

#[test]
fn implicit_narrowing_is_rejected() {
    let output = analyze_source(
        "@lang en;\nfunction main() {\n    define long l = 8000000000;\n    define integer i = l;\n    return 0;\n}\n",
    );
    assert_has_code(&output, "E-T0002");
}

#[test]
fn explicit_conversions_validate_constants_and_types() {
    assert_clean(&analyze_source(
        "@lang en;\nfunction main() { define integer i = convert<integer>(19.95); return 0; }\n",
    ));
    assert_clean(&analyze_source(
        "@lang en;\nfunction main() { define long l = 1; define integer i = convert<integer>(l); return 0; }\n",
    ));
    assert_has_code(
        &analyze_source("@lang en;\nfunction main() { display convert<byte>(1000); return 0; }\n"),
        "E-T0009",
    );
    assert_has_code(
        &analyze_source(
            "@lang en;\nfunction main() { display convert<integer>(true); return 0; }\n",
        ),
        "E-T0009",
    );
}

#[test]
fn pointer_conversions_are_rejected() {
    let output = analyze_source(
        "@lang en;\nfunction main() { define integer x = 1; display convert<integer>(PointerAddress(x)); return 0; }\n",
    );
    assert_has_code(&output, "E-T0010");
}

#[test]
fn character_conversions_validate_scalar_values() {
    assert_clean(&analyze_source(
        "@lang en;\nfunction main() { display convert<integer>('A'); return 0; }\n",
    ));
    assert_clean(&analyze_source(
        "@lang en;\nfunction main() { define character c = convert<character>(65); return 0; }\n",
    ));
    assert_has_code(
        &analyze_source(
            "@lang en;\nfunction main() { define character c = convert<character>(55296); return 0; }\n",
        ),
        "E-T0019",
    );
}

// --- Functions and returns -------------------------------------------------

#[test]
fn function_calls_type_check_and_resolve() {
    let output = analyze_source(
        "@lang en;\nfunction integer square(integer n) { return n * n; }\nfunction main() { display square(5); return 0; }\n",
    );
    assert_clean(&output);
    let function = find_function(&output, "main").expect("main");
    let expression = first_display(&function.body).expect("display");
    assert!(matches!(
        &expression.kind,
        HirExprKind::Call {
            symbol: Some(_),
            ..
        }
    ));
}

#[test]
fn function_call_errors_are_reported() {
    let undefined =
        analyze_source("@lang en;\nfunction main() { display unknown(1); return 0; }\n");
    assert_has_code(&undefined, "E-S0002");

    let wrong_count = analyze_source(
        "@lang en;\nfunction integer square(integer n) { return n * n; }\nfunction main() { display square(); return 0; }\n",
    );
    assert_has_code(&wrong_count, "E-T0005");

    let wrong_type = analyze_source(
        "@lang en;\nfunction integer square(integer n) { return n * n; }\nfunction main() { display square(\"x\"); return 0; }\n",
    );
    assert_has_code(&wrong_type, "E-T0002");

    let not_callable = analyze_source(
        "@lang en;\nfunction main() { define integer f = 1; display f(1); return 0; }\n",
    );
    assert_has_code(&not_callable, "E-T0016");
}

#[test]
fn forward_and_recursive_function_resolution_works() {
    let output = analyze_source(
        "@lang en;\nfunction integer first(integer n) { return later(n); }\nfunction integer later(integer n) { return n + 1; }\nfunction integer recurse(integer n) { return recurse(n); }\nfunction main() { display first(2); display recurse(1); return 0; }\n",
    );
    assert_clean(&output);
}

#[test]
fn return_statements_are_validated() {
    let mismatch = analyze_source("@lang en;\nfunction integer bad() { return \"x\"; }\n");
    assert_has_code(&mismatch, "E-T0002");

    let missing_value = analyze_source("@lang en;\nfunction integer bad() { return; }\n");
    assert_has_code(&missing_value, "E-T0013");

    let value_in_void = analyze_source("@lang en;\nfunction void bad() { return 1; }\n");
    assert_has_code(&value_in_void, "E-T0012");

    let missing_return = analyze_source("@lang en;\nfunction integer bad() { }\n");
    assert_has_code(&missing_return, "E-T0014");
}

// --- Prelude ---------------------------------------------------------------

#[test]
fn prelude_functions_are_available_in_both_modes() {
    let french = analyze_source(
        "@lang fr;\nfonction principal() { afficher addition(1, 2); afficher soustraction(5, 3); afficher multiplication(2, 3); afficher division(10, 2); afficher modulo(10, 3); returner 0; }\n",
    );
    assert_clean(&french);

    let english = analyze_source(
        "@lang en;\nfunction main() { display addition(1, 2); display subtraction(5, 3); display multiplication(2, 3); display division(10, 2); display modulo(10, 3); return 0; }\n",
    );
    assert_clean(&english);
}

#[test]
fn bilingual_prelude_names_share_one_canonical_symbol() {
    let english =
        analyze_source("@lang en;\nfunction main() { display subtraction(5, 3); return 0; }\n");
    let french = analyze_source(
        "@lang fr;\nfonction principal() { afficher soustraction(5, 3); returner 0; }\n",
    );
    let english_alias = prelude_symbol(&english, "subtraction").expect("English alias");
    let french_alias = prelude_symbol(&french, "soustraction").expect("French alias");
    let english_canonical = english.symbols.canonical_symbol(english_alias.id);
    let french_canonical = french.symbols.canonical_symbol(french_alias.id);
    assert_eq!(
        english
            .symbols
            .symbol(english_canonical)
            .expect("canonical")
            .name,
        "elib.prelude.subtraction"
    );
    assert_eq!(
        french
            .symbols
            .symbol(french_canonical)
            .expect("canonical")
            .name,
        "elib.prelude.subtraction"
    );
    assert_eq!(english_alias.canonical, Some(english_canonical));
    assert_eq!(french_alias.canonical, Some(french_canonical));
}

#[test]
fn opposite_language_prelude_names_are_not_exposed() {
    let english =
        analyze_source("@lang en;\nfunction main() { display soustraction(5, 3); return 0; }\n");
    assert_has_code(&english, "E-S0002");

    let french = analyze_source(
        "@lang fr;\nfonction principal() { afficher subtraction(5, 3); returner 0; }\n",
    );
    assert_has_code(&french, "E-S0002");
}

#[test]
fn local_declarations_shadow_prelude_names() {
    let output = analyze_source(
        "@lang en;\nfunction integer addition(integer a, integer b) { return a; }\nfunction main() { display addition(1, 2); return 0; }\n",
    );
    assert_clean(&output);
    let user = program_symbol(&output, "addition").expect("user addition");
    let function = find_function(&output, "main").expect("main");
    let expression = first_display(&function.body).expect("display");
    if let HirExprKind::Call {
        symbol: Some(symbol),
        ..
    } = &expression.kind
    {
        assert_eq!(*symbol, user.id);
    } else {
        panic!("expected call");
    }
}

#[test]
fn prelude_source_is_parseable_and_semantically_valid() {
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../elib/prelude/arithmetic.e");
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()));
    let lexed = ec_lexer::lex_str(&text);
    assert!(lexed.diagnostics.is_empty(), "{:?}", lexed.diagnostics);
    let locale = lexed.diagnostic_locale;
    let parsed = ec_parser::parse(&text, lexed.tokens, lexed.mode, locale);
    assert!(parsed.diagnostics.is_empty(), "{:?}", parsed.diagnostics);
    let output = crate::analyze_without_prelude(&parsed.program, locale);
    assert_clean(&output);
}

#[test]
fn official_arithmetic_examples_type_check() {
    for path in [
        "../../examples/fr/arithmetic.e",
        "../../examples/en/arithmetic.e",
    ] {
        let output = analyze_file(path);
        assert_clean(&output);
    }
}

#[test]
fn function_examples_type_check() {
    for path in [
        "../../examples/fr/functions.e",
        "../../examples/en/functions.e",
    ] {
        let output = analyze_file(path);
        assert_clean(&output);
    }
}

// --- Scope, entry point, pointers -----------------------------------------

#[test]
fn duplicate_declarations_and_nested_shadowing_follow_adr_020() {
    let duplicate = analyze_source(
        "@lang en;\nfunction main() { define integer x = 1; define integer x = 2; return 0; }\n",
    );
    assert_has_code(&duplicate, "E-S0001");

    let shadow = analyze_source(
        "@lang en;\nfunction main() { define integer age = 25; { define integer age = 19; display age; } display age; return 0; }\n",
    );
    assert_clean(&shadow);

    let warning = analyze_options(
        "@lang en;\nfunction main() { define integer age = 25; { define integer age = 19; display age; } return 0; }\n",
        SemanticOptions {
            shadowing_warning: true,
        },
    );
    assert_has_code(&warning, "E-S0006");
    assert!(!warning.diagnostics.has_errors());
    let warning_diagnostic = warning
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "E-S0006")
        .expect("shadow warning");
    assert_eq!(warning_diagnostic.severity, Severity::Warning);
}

#[test]
fn entry_point_forms_and_signatures_are_validated() {
    let forms = [
        "@lang fr;\nfonction principal() { returner 0; }\n",
        "@lang fr;\nfonction principal(vide) { returner 0; }\n",
        "@lang fr;\nfonction principal(entier argumentC, texte argumentV[]) { returner 0; }\n",
        "@lang en;\nfunction main() { return 0; }\n",
        "@lang en;\nfunction main(void) { return 0; }\n",
        "@lang en;\nfunction main(integer argumentC, string argumentV[]) { return 0; }\n",
    ];
    for source in forms {
        assert_clean(&analyze_source(source));
    }

    assert_has_code(
        &analyze_source("@lang en;\nfunction main(integer only) { return 0; }\n"),
        "E-S0003",
    );
    assert_has_code(
        &analyze_source("@lang en;\nfunction main(integer a, integer b[]) { return 0; }\n"),
        "E-S0004",
    );
}

#[test]
fn missing_entry_point_is_allowed_for_check_and_library_sources() {
    let output = analyze_source("@lang en;\nfunction integer helper() { return 1; }\n");
    assert_clean(&output);
}

#[test]
fn duplicate_entry_points_are_rejected() {
    let output =
        analyze_source("@lang en;\nfunction main() { return 0; }\nfunction main() { return 1; }\n");
    assert_has_code(&output, "E-S0001");
}

#[test]
fn pointer_operations_and_types_are_checked() {
    let valid = analyze_source(
        "@lang en;\nfunction main() {\n    define integer age = 19;\n    define Pointer<integer> ptr = PointerAddress(age);\n    define Pointer<Pointer<integer>> nested = PointerAddress(ptr);\n    PointerValue(ptr) = 20;\n    display age;\n    return 0;\n}\n",
    );
    assert_clean(&valid);
    let function = find_function(&valid, "main").expect("main");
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

    let incompatible = analyze_source(
        "@lang en;\nfunction main() { define integer a = 1; define Pointer<long> p = PointerAddress(a); return 0; }\n",
    );
    assert_has_code(&incompatible, "E-T0002");

    let temporary = analyze_source(
        "@lang en;\nfunction main() { define Pointer<integer> p = PointerAddress(1); return 0; }\n",
    );
    assert_has_code(&temporary, "E-T0010");

    let non_pointer =
        analyze_source("@lang en;\nfunction main() { PointerValue(1) = 2; return 0; }\n");
    assert_has_code(&non_pointer, "E-T0010");
}

#[test]
fn display_expression_types_are_checked() {
    let valid = analyze_source(
        "@lang en;\nfunction main() { define integer i = 1; define boolean b = true; define character c = 'A'; define string s = \"ok\"; define decimal d = 1.5; display i; display b; display c; display s; display d; return 0; }\n",
    );
    assert_clean(&valid);

    let pointer = analyze_source(
        "@lang en;\nfunction main() { define integer x = 1; define Pointer<integer> p = PointerAddress(x); display p; return 0; }\n",
    );
    assert_has_code(&pointer, "E-T0011");

    let void_call = analyze_source(
        "@lang en;\nfunction void noop() { return; }\nfunction main() { display noop(); return 0; }\n",
    );
    assert_has_code(&void_call, "E-T0011");
}

#[test]
fn strings_and_characters_preserve_values() {
    let output = analyze_source(
        "@lang en;\nfunction main() { define string s = \"a\\0b\"; define character c = '😀'; display s; display c; return 0; }\n",
    );
    assert_clean(&output);
    let function = find_function(&output, "main").expect("main");
    let string_define = find_define(&function.body, "s").expect("s");
    assert!(matches!(
        &define_expr(string_define).kind,
        HirExprKind::StringLiteral { value } if value == "a\0b"
    ));
    let char_define = find_define(&function.body, "c").expect("c");
    assert!(matches!(
        &define_expr(char_define).kind,
        HirExprKind::CharacterLiteral { value: '😀' }
    ));
}

// --- Audit corrections (Development Order 006) -----------------------------

#[test]
fn float_to_integer_boundaries_are_checked_mathematically() {
    let accepted = [
        ("byte", "255.0"),
        ("byte", "255.9"),
        ("short", "-32768.0"),
        ("short", "32767.9"),
        ("integer", "2147483647.0"),
        ("integer", "-2147483648.0"),
        ("long", "-9223372036854775808.0"),
        ("long", "9223372036854774784.0"),
        ("long", "-0.0"),
        ("byte", "-0.9"),
        ("short", "-32768.9"),
        ("integer", "2147483647.9"),
        ("integer", "19.95"),
    ];
    for (ty, expression) in accepted {
        let source = format!(
            "@lang en;\nfunction main() {{ display convert<{ty}>({expression}); return 0; }}\n"
        );
        assert_clean(&analyze_source(&source));
    }

    let rejected = [
        ("byte", "256.0"),
        ("byte", "-1.0"),
        ("short", "32768.0"),
        ("short", "-32769.0"),
        ("integer", "2147483648.0"),
        ("integer", "-2147483649.0"),
        ("long", "9223372036854775808.0"),
        ("long", "-10000000000000000000.0"),
        ("integer", "1.0 / 0.0"),
        ("integer", "-1.0 / 0.0"),
        ("integer", "0.0 / 0.0"),
    ];
    for (ty, expression) in rejected {
        let source = format!(
            "@lang en;\nfunction main() {{ display convert<{ty}>({expression}); return 0; }}\n"
        );
        let output = analyze_source(&source);
        assert_has_code(&output, "E-T0009");
    }
}

#[test]
fn non_numeric_arithmetic_is_rejected_in_both_modes() {
    let cases = [
        "@lang en;\nfunction main() { define boolean r = true + false; return 0; }\n",
        "@lang fr;\nfonction principal() { definir booleen r = vrai + faux; returner 0; }\n",
        "@lang en;\nfunction main() { define string r = \"a\" - \"b\"; return 0; }\n",
        "@lang fr;\nfonction principal() { definir texte r = \"a\" * \"b\"; returner 0; }\n",
        "@lang en;\nfunction main() { define character r = 'A' + 'B'; return 0; }\n",
        "@lang en;\nfunction main() { define integer a = 1; define integer b = 2; define Pointer<integer> p = PointerAddress(a); define Pointer<integer> q = PointerAddress(b); display p * q; return 0; }\n",
        "@lang en;\nfunction void noop() { return; }\nfunction main() { display noop() + 1; return 0; }\n",
    ];
    for source in cases {
        let output = analyze_source(source);
        assert_has_code(&output, "E-T0006");
    }
}

#[test]
fn literal_operand_type_is_independent_of_source_order() {
    let cases = [
        (
            "@lang en;\nfunction main() { define byte b = 200; display b + 1; return 0; }\n",
            "@lang en;\nfunction main() { define byte b = 200; display 1 + b; return 0; }\n",
        ),
        (
            "@lang en;\nfunction main() { define decimal d = 1.5; display d + 1.0; return 0; }\n",
            "@lang en;\nfunction main() { define decimal d = 1.5; display 1.0 + d; return 0; }\n",
        ),
        (
            "@lang en;\nfunction main() { define long l = 3; display l + 1; return 0; }\n",
            "@lang en;\nfunction main() { define long l = 3; display 1 + l; return 0; }\n",
        ),
        (
            "@lang en;\nfunction main() { define integer i = 2; define double x = 2.5; display i + x; return 0; }\n",
            "@lang en;\nfunction main() { define integer i = 2; define double x = 2.5; display x + i; return 0; }\n",
        ),
    ];
    for (left, right) in cases {
        let left = analyze_source(left);
        let right = analyze_source(right);
        assert_clean(&left);
        assert_clean(&right);
        let left_function = find_function(&left, "main").expect("left main");
        let right_function = find_function(&right, "main").expect("right main");
        let left_type = first_display(&left_function.body).expect("left display").ty;
        let right_type = first_display(&right_function.body)
            .expect("right display")
            .ty;
        assert_eq!(
            left.types.kind(left_type),
            right.types.kind(right_type),
            "{:?}",
            left.diagnostics
        );
    }
}

#[test]
fn floating_point_remainder_is_rejected() {
    let output = analyze_source("@lang en;\nfunction main() { display 5.0 % 2.0; return 0; }\n");
    assert_has_code(&output, "E-T0006");
}

#[test]
fn signed_minimum_remainder_by_negative_one_is_rejected() {
    let cases = [
        "@lang en;\nfunction main() { display (-2147483648) % -1; return 0; }\n",
        "@lang en;\nfunction main() { display convert<short>(-32768) % -1; return 0; }\n",
        "@lang en;\nfunction main() { display convert<long>(-9223372036854775808) % -1; return 0; }\n",
        "@lang en;\nfunction main() { display (-2147483648) / -1; return 0; }\n",
    ];
    for source in cases {
        let output = analyze_source(source);
        assert_has_code(&output, "E-T0007");
    }
}

#[test]
fn mixed_width_arithmetic_types_and_operand_order_are_consistent() {
    let output = analyze_source(
        "@lang en;\nfunction main() {\n    define byte b = 200;\n    define short s = 1;\n    define integer i = 2;\n    define long l = 3;\n    define decimal d = 1.5;\n    define double x = 2.5;\n    display b + 50;\n    display s + i;\n    display i + l;\n    display i + x;\n    display d + 1;\n    display 1 + d;\n    display b + x;\n    return 0;\n}\n",
    );
    assert_clean(&output);
}

#[test]
fn explicit_conversion_context_types_boundary_literals_without_changing_codes() {
    assert_clean(&analyze_source(
        "@lang en;\nfunction main() { display convert<long>(-9223372036854775808); return 0; }\n",
    ));
    assert_has_code(
        &analyze_source(
            "@lang en;\nfunction main() { display convert<long>(-9223372036854775808) % -1; return 0; }\n",
        ),
        "E-T0007",
    );
    assert_has_code(
        &analyze_source("@lang en;\nfunction main() { display convert<byte>(1000); return 0; }\n"),
        "E-T0009",
    );
}

#[test]
fn contextual_literal_retry_does_not_duplicate_diagnostics() {
    let output = analyze_source("@lang en;\nfunction main() { display 1e9999 + 1.0; return 0; }\n");
    let literal_errors = codes(&output)
        .iter()
        .filter(|code| **code == "E-T0015")
        .count();
    assert_eq!(literal_errors, 1, "{:?}", output.diagnostics);
}

#[test]
fn a_definition_cannot_read_the_variable_being_defined() {
    let output = analyze_source(
        "@lang en;\nfunction main() { define integer value = value + 1; display value; return 0; }\n",
    );
    assert_has_code(&output, "E-S0002");
    assert!(
        !codes(&output).contains(&"E-T0002"),
        "{:?}",
        output.diagnostics
    );
}

#[test]
fn an_initializer_can_read_an_outer_shadowed_variable() {
    let output = analyze_source(
        "@lang en;\nfunction main() { define integer value = 5; { define integer value = value + 1; display value; } return 0; }\n",
    );
    assert_clean(&output);
}

#[test]
fn returning_a_local_address_is_rejected() {
    let output = analyze_source(
        "@lang en;\nfunction Pointer<integer> leak() { define integer x = 1; return PointerAddress(x); }\n",
    );
    assert_has_code(&output, "E-T0010");
    assert!(output
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.message.contains("dangle")));

    let french = analyze_source(
        "@lang fr;\nfonction Pointeur<entier> fuite() { definir entier x = 1; returner PointeurAdresse(x); }\n",
    );
    assert_has_code(&french, "E-T0010");
}

// --- Diagnostics, includes, determinism ------------------------------------

#[test]
fn unresolved_includes_are_warnings_not_errors() {
    let output =
        analyze_source("@lang en;\n#include<lib.eh>\nfunction main() { display 1; return 0; }\n");
    assert_has_code(&output, "E-S0005");
    assert!(!output.diagnostics.has_errors());
    assert!(output
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.severity == Severity::Warning));
}

#[test]
fn type_errors_are_localized_and_consistent_across_languages() {
    let french = analyze_source(
        "@lang fr;\nfonction principal() { definir entier x = \"texte\"; returner 0; }\n",
    );
    let english =
        analyze_source("@lang en;\nfunction main() { define integer x = \"text\"; return 0; }\n");
    assert_has_code(&french, "E-T0002");
    assert_has_code(&english, "E-T0002");
    assert_eq!(codes(&french), codes(&english));
    assert_ne!(
        french.diagnostics.as_slice()[0].message,
        english.diagnostics.as_slice()[0].message
    );
    assert_eq!(
        french.diagnostics.as_slice()[0].severity,
        english.diagnostics.as_slice()[0].severity
    );
}

#[test]
fn analysis_is_deterministic_on_large_programs() {
    let mut body = String::new();
    for index in 0..200 {
        body.push_str(&format!("    define integer v{index} = {index};\n"));
    }
    let source = format!("@lang en;\nfunction main() {{\n{body}    return 0;\n}}\n");
    let first = analyze_source(&source);
    let second = analyze_source(&source);
    assert_clean(&first);
    assert_eq!(first.symbols.len(), second.symbols.len());
    assert_eq!(first.types.len(), second.types.len());
    let first_names: Vec<_> = first
        .symbols
        .symbols()
        .iter()
        .map(|symbol| &symbol.name)
        .collect();
    let second_names: Vec<_> = second
        .symbols
        .symbols()
        .iter()
        .map(|symbol| &symbol.name)
        .collect();
    assert_eq!(first_names, second_names);
}

#[test]
fn semantic_messages_use_the_explicit_fallback_locale_when_needed() {
    // The analyzer receives the diagnostic locale explicitly; verify French text.
    let output = analyze_source(
        "@lang fr;\nfonction principal() { definir entier x = \"texte\"; returner 0; }\n",
    );
    assert!(output
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.message.contains("impossible d'utiliser")));
}

#[test]
fn explicit_diagnostic_locale_is_respected() {
    let source = "@lang en;\nfunction main() { define integer x = \"t\"; return 0; }\n";
    let lexed = ec_lexer::lex_str(source);
    assert!(lexed.diagnostics.is_empty());
    let parsed = ec_parser::parse(source, lexed.tokens, lexed.mode, Locale::French);
    assert!(parsed.diagnostics.is_empty());
    let output = analyze(&parsed.program, Locale::French);
    assert!(output
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.message.contains("impossible d'utiliser")));
}

#[test]
fn pointer_provenance_rejects_local_address_aliases_and_outer_scope_storage() {
    let alias = analyze_source(
        "@lang en;\nfunction Pointer<integer> leak() { define integer x = 1; define Pointer<integer> p = PointerAddress(x); return p; }\n",
    );
    assert_has_code(&alias, "E-T0010");
    assert!(alias
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.message.contains("dangle")));

    let nested = analyze_source(
        "@lang en;\nfunction Pointer<integer> leak() { define integer x = 1; define Pointer<integer> p = PointerAddress(x); define Pointer<Pointer<integer>> pp = PointerAddress(p); return PointerValue(pp); }\n",
    );
    assert_has_code(&nested, "E-T0010");

    let outer = analyze_source(
        "@lang en;\nfunction main() { define integer seed = 1; define Pointer<integer> outer = PointerAddress(seed); { define integer inner = 2; outer = PointerAddress(inner); } return 0; }\n",
    );
    assert_has_code(&outer, "E-T0010");
    assert!(outer
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.message.contains("shorter-lived")));
}

#[test]
fn block_scope_lifetime_expiration_is_rejected_for_pointer_parameters() {
    let output = analyze_source(
        "@lang en;\n\
         function void displayValue(Pointer<integer> value) {\n\
             { define integer inner = 7; value = PointerAddress(inner); }\n\
             display PointerValue(value);\n\
         }\n\
         function main() { return 0; }\n",
    );
    assert_has_code(&output, "E-T0010");
    assert!(output
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.message.contains("shorter-lived")));
}

#[test]
fn pointer_provenance_allows_caller_owned_pointers() {
    let identity = analyze_source(
        "@lang en;\nfunction Pointer<integer> identity(Pointer<integer> value) { return value; }\n",
    );
    assert_clean(&identity);

    let through_helper = analyze_source(
        "@lang en;\nfunction Pointer<integer> identity(Pointer<integer> value) { return value; }\nfunction Pointer<integer> pass(Pointer<integer> value) { return identity(value); }\n",
    );
    assert_clean(&through_helper);

    let inner_scope = analyze_source(
        "@lang en;\nfunction main() { define integer value = 7; { define Pointer<integer> local = PointerAddress(value); display PointerValue(local); } return 0; }\n",
    );
    assert_clean(&inner_scope);
}

#[test]
fn conditions_and_logical_operators_require_boolean_values() {
    for body in [
        "if (19) { display 1; }",
        "while (0) { display 1; }",
        "do { display 1; } while (1);",
        "for (; 1; ) { display 1; }",
    ] {
        let source = format!("@lang en;\nfunction main() {{ {body} return 0; }}\n");
        let output = analyze_source(&source);
        assert_has_code(&output, "E-T0020");
    }
    for expression in ["true and false", "true or false", "not false"] {
        let source = format!(
            "@lang en;\nfunction main() {{ define boolean value = {expression}; return 0; }}\n"
        );
        assert_clean(&analyze_source(&source));
    }
    for expression in ["1 and true", "true or 0", "not 1"] {
        let source = format!(
            "@lang en;\nfunction main() {{ define boolean value = {expression}; return 0; }}\n"
        );
        assert_has_code(&analyze_source(&source), "E-T0023");
    }
}

#[test]
fn comparison_semantics_cover_numeric_boolean_and_character_operands() {
    let numeric = analyze_source(
        "@lang en;\nfunction main() { define byte b = 200; define long l = 3; define decimal d = 1.5; define double x = 2.5; display b < l; display l == 3; display d < x; return 0; }\n",
    );
    assert_clean(&numeric);

    let boolean = analyze_source(
        "@lang en;\nfunction main() { define boolean a = true; define boolean b = false; display a == b; display a != b; display a < b; return 0; }\n",
    );
    assert_has_code(&boolean, "E-T0022");

    let character = analyze_source(
        "@lang en;\nfunction main() { display 'a' < 'b'; display 'é' >= 'e'; display '😀' != 'a'; return 0; }\n",
    );
    assert_clean(&character);

    for expression in ["\"a\" == \"b\"", "true < false", "(1 < 2) < 3"] {
        let source = format!("@lang en;\nfunction main() {{ display {expression}; return 0; }}\n");
        assert_has_code(&analyze_source(&source), "E-T0022");
    }
}

#[test]
fn branch_and_loop_scopes_are_lexical() {
    let branch = analyze_source(
        "@lang en;\nfunction main() { if (true) { define integer inner = 1; display inner; } display inner; return 0; }\n",
    );
    assert_has_code(&branch, "E-S0002");

    let loop_scope = analyze_source(
        "@lang en;\nfunction main() { for (define integer i = 0; i < 2; i = i + 1) { display i; } display i; return 0; }\n",
    );
    assert_has_code(&loop_scope, "E-S0002");

    let visible = analyze_source(
        "@lang en;\nfunction main() { for (define integer i = 0; i < 2; i = i + 1) { display i + 1; } return 0; }\n",
    );
    assert_clean(&visible);
}

#[test]
fn break_and_continue_require_an_enclosing_loop() {
    for statement in ["break;", "continue;"] {
        let source = format!("@lang en;\nfunction main() {{ {statement} return 0; }}\n");
        assert_has_code(&analyze_source(&source), "E-T0021");
    }
    let nested = analyze_source(
        "@lang en;\nfunction main() { while (true) { for (define integer i = 0; i < 2; i = i + 1) { if (i == 0) { continue; } break; } break; } return 0; }\n",
    );
    assert_clean(&nested);
}

#[test]
fn definite_return_analysis_handles_branches_and_conservative_loops() {
    let both = analyze_source(
        "@lang en;\nfunction integer classify(integer age) { if (age >= 18) { return 1; } else { return 0; } }\n",
    );
    assert_clean(&both);

    let one = analyze_source(
        "@lang en;\nfunction integer classify(integer age) { if (age >= 18) { return 1; } }\n",
    );
    assert_has_code(&one, "E-T0014");

    let while_loop = analyze_source(
        "@lang en;\nfunction integer value() { define boolean keep_going = false; while (keep_going) { return 1; } }\n",
    );
    assert_has_code(&while_loop, "E-T0014");

    let infinite_returning_loop =
        analyze_source("@lang en;\nfunction integer value() { while (true) { return 1; } }\n");
    assert_clean(&infinite_returning_loop);

    let do_loop =
        analyze_source("@lang en;\nfunction integer value() { do { return 1; } while (false); }\n");
    assert_clean(&do_loop);

    let recursive = analyze_source(
        "@lang en;\nfunction integer factorial(integer number) { if (number <= 1) { return 1; } return number * factorial(number - 1); }\n",
    );
    assert_clean(&recursive);
}

#[test]
fn pointer_provenance_is_conservatively_merged_across_branches_and_loops() {
    let branch = analyze_source(
        "@lang en;\nfunction Pointer<integer> pick(boolean condition, Pointer<integer> caller) { define integer local = 1; define Pointer<integer> result = caller; if (condition) { result = PointerAddress(local); } return result; }\n",
    );
    assert_has_code(&branch, "E-T0010");

    let loop_branch = analyze_source(
        "@lang en;\nfunction Pointer<integer> pick(integer count, Pointer<integer> caller) { define integer local = 1; define Pointer<integer> result = caller; for (define integer i = 0; i < count; i = i + 1) { result = PointerAddress(local); } return result; }\n",
    );
    assert_has_code(&loop_branch, "E-T0010");

    let valid = analyze_source(
        "@lang en;\nfunction Pointer<integer> pick(boolean condition, Pointer<integer> a, Pointer<integer> b) { define Pointer<integer> result = a; if (condition) { result = b; } return result; }\n",
    );
    assert_clean(&valid);
}

#[test]
fn nested_pointer_assignment_updates_alias_provenance() {
    let output = analyze_source(
        "@lang en;\n\
         function Pointer<integer> leak(Pointer<integer> caller) {\n\
             define integer local = 1;\n\
             define Pointer<integer> value = caller;\n\
             define Pointer<Pointer<integer>> holder = PointerAddress(value);\n\
             PointerValue(holder) = PointerAddress(local);\n\
             return value;\n\
         }\n",
    );
    assert_has_code(&output, "E-T0010");
}

#[test]
fn do_while_definite_return_is_rejected_when_break_can_escape() {
    let output =
        analyze_source("@lang en;\nfunction integer value() { do { break; } while (true); }\n");
    assert_has_code(&output, "E-T0014");

    let returning =
        analyze_source("@lang en;\nfunction integer value() { do { return 1; } while (false); }\n");
    assert_clean(&returning);
}

#[test]
fn conditional_pointer_provenance_merges_reachable_branches() {
    let candidate = analyze_source(
        "@lang en;\n\
         function Pointer<integer> choosePointer(boolean condition, Pointer<integer> external) {\n\
             define integer local = 19;\n\
             define Pointer<integer> ptr = external;\n\
             if (condition) { ptr = PointerAddress(local); } else { ptr = external; }\n\
             return ptr;\n\
         }\n",
    );
    assert_has_code(&candidate, "E-T0010");

    let no_else = analyze_source(
        "@lang en;\n\
         function Pointer<integer> choosePointer(boolean condition, Pointer<integer> external) {\n\
             define integer local = 19;\n\
             define Pointer<integer> ptr = external;\n\
             if (condition) { ptr = PointerAddress(local); }\n\
             return ptr;\n\
         }\n",
    );
    assert_has_code(&no_else, "E-T0010");

    let both_external = analyze_source(
        "@lang en;\n\
         function Pointer<integer> choosePointer(boolean condition, Pointer<integer> a, Pointer<integer> b) {\n\
             define Pointer<integer> ptr = a;\n\
             if (condition) { ptr = a; } else { ptr = b; }\n\
             return ptr;\n\
         }\n",
    );
    assert_clean(&both_external);

    let returning_branch = analyze_source(
        "@lang en;\n\
         function Pointer<integer> choosePointer(boolean condition, Pointer<integer> external) {\n\
             define integer local = 19;\n\
             define Pointer<integer> ptr = external;\n\
             if (condition) { ptr = PointerAddress(local); return ptr; } else { ptr = external; }\n\
             return ptr;\n\
         }\n",
    );
    assert_has_code(&returning_branch, "E-T0010");

    let french = analyze_source(
        "@lang fr;\n\
         fonction Pointeur<entier> selectionner(booleen condition, Pointeur<entier> externe) {\n\
             definir entier local = 19;\n\
             definir Pointeur<entier> ptr = externe;\n\
             si (condition) { ptr = PointeurAdresse(local); } sinon { ptr = externe; }\n\
             returner ptr;\n\
         }\n",
    );
    assert_has_code(&french, "E-T0010");
}

#[test]
fn else_if_and_nested_conditions_merge_pointer_provenance() {
    let else_if = analyze_source(
        "@lang en;\n\
         function Pointer<integer> pick(integer mode, Pointer<integer> external) {\n\
             define integer local = 1;\n\
             define Pointer<integer> result = external;\n\
             if (mode == 0) { result = external; } else if (mode == 1) { result = PointerAddress(local); } else { result = external; }\n\
             return result;\n\
         }\n",
    );
    assert_has_code(&else_if, "E-T0010");

    let nested = analyze_source(
        "@lang en;\n\
         function Pointer<integer> pick(boolean a, boolean b, Pointer<integer> external) {\n\
             define integer local = 1;\n\
             define Pointer<integer> result = external;\n\
             if (a) { if (b) { result = PointerAddress(local); } else { result = external; } } else { result = external; }\n\
             return result;\n\
         }\n",
    );
    assert_has_code(&nested, "E-T0010");
}

#[test]
fn loop_provenance_uses_execution_order_and_reaches_a_fixed_point() {
    let carried = analyze_source(
        "@lang en;\n\
         function Pointer<integer> carried(integer count, Pointer<integer> external) {\n\
             define integer local = 1;\n\
             define Pointer<integer> result = external;\n\
             for (define integer i = 0; i < count; i = i + 1) {\n\
                 define Pointer<integer> copy = result;\n\
                 result = PointerAddress(local);\n\
                 if (i == 0) { continue; }\n\
                 result = copy;\n\
             }\n\
             return result;\n\
         }\n",
    );
    assert_has_code(&carried, "E-T0010");

    let update_local = analyze_source(
        "@lang en;\n\
         function Pointer<integer> update(integer count, Pointer<integer> external) {\n\
             define integer local = 1;\n\
             define Pointer<integer> result = external;\n\
             for (define integer i = 0; i < count; i = i + 1) { result = external; }\n\
             return result;\n\
         }\n",
    );
    assert_clean(&update_local);

    let while_loop = analyze_source(
        "@lang en;\n\
         function Pointer<integer> looping(integer count, Pointer<integer> external) {\n\
             define integer local = 1;\n\
             define Pointer<integer> result = external;\n\
             while (count > 0) { result = PointerAddress(local); count = count - 1; }\n\
             return result;\n\
         }\n",
    );
    assert_has_code(&while_loop, "E-T0010");

    let do_loop = analyze_source(
        "@lang en;\n\
         function Pointer<integer> looping(integer count, Pointer<integer> external) {\n\
             define integer local = 1;\n\
             define Pointer<integer> result = external;\n\
             do { result = PointerAddress(local); count = count - 1; } while (count > 0);\n\
             return result;\n\
         }\n",
    );
    assert_has_code(&do_loop, "E-T0010");
}

#[test]
fn unreachable_source_is_analyzed_but_warned() {
    let output = analyze_source(
        "@lang en;\nfunction integer example() { return 10; display \"Unreachable\"; }\n",
    );
    assert!(!output.diagnostics.has_errors(), "{:?}", output.diagnostics);
    assert_has_code(&output, "E-S0007");
}

#[test]
fn break_continue_and_nested_loop_states_are_merged_conservatively() {
    let break_state = analyze_source(
        "@lang en;\nfunction Pointer<integer> pick(boolean condition, Pointer<integer> external) { define integer local = 1; define Pointer<integer> result = external; while (true) { result = PointerAddress(local); break; } return result; }\n",
    );
    assert_has_code(&break_state, "E-T0010");

    let continue_state = analyze_source(
        "@lang en;\nfunction Pointer<integer> pick(boolean condition, Pointer<integer> external) { define integer local = 1; define Pointer<integer> result = external; while (true) { result = PointerAddress(local); if (condition) { continue; } break; } return result; }\n",
    );
    assert_has_code(&continue_state, "E-T0010");

    let nested = analyze_source(
        "@lang en;\nfunction Pointer<integer> pick(integer count, Pointer<integer> external) { define integer local = 1; define Pointer<integer> result = external; for (define integer i = 0; i < count; i = i + 1) { while (true) { result = PointerAddress(local); break; } } return result; }\n",
    );
    assert_has_code(&nested, "E-T0010");
}

// --- M07 fixed arrays and structures ---------------------------------------

#[test]
fn arrays_and_structures_have_typed_hir_and_default_initialization() {
    let output = analyze_source(
        r#"@lang en;
struct Point { integer x; integer y; }
function main() {
    define integer values[3] = {10, 20, 30};
    define integer defaults[2];
    define Point p = {1, 2};
    define Point copy = p;
    return values[0] + defaults[0] + p.x + copy.y;
}
"#,
    );
    assert_clean(&output);
    let function = find_function(&output, "main").expect("main");
    let values = find_define(&function.body, "values").expect("values");
    let integer = output.types.primitive(Primitive::Integer);
    assert_eq!(
        output.types.kind(values.ty),
        Some(TypeKind::Array(integer, 3))
    );
    assert!(matches!(
        &values.initializer,
        crate::hir::HirInitializer::List(elements) if elements.len() == 3
    ));
    let defaults = find_define(&function.body, "defaults").expect("defaults");
    assert!(matches!(
        defaults.initializer,
        crate::hir::HirInitializer::None
    ));
    let p = find_define(&function.body, "p").expect("p");
    assert!(output.types.is_struct(p.ty));
    let copy = find_define(&function.body, "copy").expect("copy");
    assert!(matches!(
        &copy.initializer,
        crate::hir::HirInitializer::Expr(expression)
            if matches!(expression.kind, HirExprKind::Identifier { .. })
    ));
    let assign = function
        .body
        .statements
        .iter()
        .find_map(|statement| match statement {
            HirStmt::Assign(assign) => Some(assign),
            _ => None,
        });
    assert!(assign.is_none());
}

#[test]
fn nested_aggregate_members_and_indexes_are_checked() {
    let output = analyze_source(
        r#"@lang en;
struct Point { integer x; integer y; }
struct Matrix { integer rows[2]; Point points[2]; }
function main() {
    define Matrix matrix = {{1, 2}, {{3, 4}, {5, 6}}};
    matrix.rows[1] = matrix.points[0].y;
    return matrix.rows[1];
}
"#,
    );
    assert_clean(&output);
    let function = find_function(&output, "main").expect("main");
    let assign = function
        .body
        .statements
        .iter()
        .find_map(|statement| match statement {
            HirStmt::Assign(assign) => Some(assign),
            _ => None,
        })
        .expect("assignment");
    assert!(matches!(assign.target, HirAssignTarget::Expression { .. }));
}

#[test]
fn aggregate_declarations_reject_invalid_shapes_and_initializers() {
    let cases = [
        (
            "@lang en;\nfunction main() { define integer a[0]; return 0; }\n",
            "E-T0024",
        ),
        (
            "@lang en;\nfunction main() { define integer n = 3; define integer a[n]; return 0; }\n",
            "E-T0024",
        ),
        (
            "@lang en;\nfunction main() { define integer a[2] = {1}; return 0; }\n",
            "E-T0025",
        ),
        (
            "@lang en;\nfunction main() { define integer a[2] = {1, 2, 3}; return 0; }\n",
            "E-T0025",
        ),
        (
            "@lang en;\nfunction main() { define integer a[2] = {1, 2}; display a[2]; return 0; }\n",
            "E-T0027",
        ),
        (
            "@lang en;\nfunction main() { define integer a[2] = {1, 2}; display a[-1]; return 0; }\n",
            "E-T0027",
        ),
        (
            "@lang en;\nfunction main() { define boolean b = true; define integer a[2]; display a[b]; return 0; }\n",
            "E-T0026",
        ),
        (
            "@lang en;\nfunction main() { define integer x = 1; display x[0]; return 0; }\n",
            "E-T0035",
        ),
        (
            "@lang en;\nfunction main() { define integer x; return 0; }\n",
            "E-T0033",
        ),
    ];
    for (source, code) in cases {
        let output = analyze_source(source);
        assert_has_code(&output, code);
    }
}

#[test]
fn structure_declarations_and_members_are_validated() {
    let cases = [
        (
            "@lang en;\nfunction main() { define Missing x = {1}; return 0; }\n",
            "E-T0028",
        ),
        (
            "@lang en;\nstruct Point { integer x; integer x; }\nfunction main() { return 0; }\n",
            "E-T0029",
        ),
        (
            "@lang en;\nstruct Point { integer x; }\nstruct Point { integer y; }\nfunction main() { return 0; }\n",
            "E-T0029",
        ),
        (
            "@lang en;\nstruct Point { integer x; }\nfunction main() { define Point p = {1}; display p.y; return 0; }\n",
            "E-T0030",
        ),
        (
            "@lang en;\nstruct Point { integer x; }\nfunction main() { define Point p = {1, 2}; return 0; }\n",
            "E-T0037",
        ),
        (
            "@lang en;\nstruct Point { integer x; }\nfunction main() { define integer x = 1; display x.y; return 0; }\n",
            "E-T0034",
        ),
        (
            "@lang en;\nfunction main() { define Pointer<integer> values[2]; return 0; }\n",
            "E-T0058",
        ),
        (
            "@lang en;\nstruct Node { integer value; Node next; }\nfunction main() { return 0; }\n",
            "E-T0057",
        ),
        (
            "@lang en;\nstruct First { Second second; }\nstruct Second { integer value; }\nfunction main() { return 0; }\n",
            "E-T0056",
        ),
        (
            "@lang en;\nstruct Node { integer value; Pointer<Node> next; }\nfunction main() { define Node node; return 0; }\n",
            "E-T0058",
        ),
    ];
    for (source, code) in cases {
        let output = analyze_source(source);
        assert_has_code(&output, code);
    }
}

#[test]
fn aggregate_diagnostics_are_bilingual() {
    let french = analyze_source(
        "@lang fr;\nstructure Point { entier x; }\nfonction principal() { definir Point p = {1}; afficher p.y; returner 0; }\n",
    );
    assert_has_code(&french, "E-T0030");
    let message = french
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "E-T0030")
        .map(|diagnostic| diagnostic.message.clone())
        .unwrap_or_default();
    assert!(message.contains("n'a pas de champ"));
}

// --- DO009 case sensitivity and keyword diagnostics ------------------------

#[test]
fn identifiers_functions_structures_and_fields_are_case_sensitive() {
    let output = analyze_source(
        r#"@lang en;
struct Pair { integer value; integer Value; }
struct pair { integer lower; }
function integer Value() { return 10; }
function integer value() { return 20; }
function main() {
    define integer age = 25;
    define integer Age = 30;
    define Pair first = {1, 2};
    define pair second = {3};
    first.value = age;
    first.Value = Age;
    display value() + Value();
    display first.value + first.Value + second.lower;
    return 0;
}
"#,
    );
    assert_clean(&output);
    let function = find_function(&output, "main").expect("main");
    let age = find_define(&function.body, "age").expect("age");
    let upper = find_define(&function.body, "Age").expect("Age");
    assert_ne!(age.symbol, upper.symbol);
    assert_eq!(
        output.types.structure_by_name("Pair").map(|s| s.id),
        output.types.structure_by_name("Pair").map(|s| s.id)
    );
    assert!(output.types.structure_by_name("Pair").is_some());
    assert!(output.types.structure_by_name("pair").is_some());
}

#[test]
fn keyword_like_identifiers_are_not_rejected_by_semantics() {
    let output = analyze_source(
        r#"@lang en;
function integer Return() { return 1; }
function main() {
    define integer Define = 2;
    define integer Display = 3;
    define integer a = 4;
    define integer from = 5;
    define integer to = 6;
    define integer step = 7;
    display Define + Display + a + from + to + step + Return();
    return 0;
}
"#,
    );
    assert_clean(&output);
}

#[test]
fn unknown_type_case_variants_get_a_suggestion() {
    let english =
        analyze_source("@lang en;\nfunction main() { define Integer value = 1; return 0; }\n");
    assert_has_code(&english, "E-T0028");
    let message = english
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "E-T0028")
        .map(|diagnostic| diagnostic.message.clone())
        .unwrap_or_default();
    assert!(message.contains("integer"), "{message}");

    let french = analyze_source(
        "@lang fr;\nfonction principal() { definir Entier valeur = 1; returner 0; }\n",
    );
    assert_has_code(&french, "E-T0028");
    let message = french
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "E-T0028")
        .map(|diagnostic| diagnostic.message.clone())
        .unwrap_or_default();
    assert!(message.contains("entier"), "{message}");
}

#[test]
fn field_names_remain_case_sensitive() {
    let output = analyze_source(
        "@lang en;\nstruct Pair { integer value; }\nfunction main() { define Pair pair = {1}; display pair.Value; return 0; }\n",
    );
    assert_has_code(&output, "E-T0030");
    assert!(!output
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "E-P0112"));
}

// --- DO009 simplified iteration -------------------------------------------

#[test]
fn simplified_loop_counters_are_scoped_and_shadow_outer_bindings() {
    let output = analyze_source(
        r#"@lang en;
function main() {
    define integer counter = 99;
    display counter;
    loop (from 0 to 1) { display counter; }
    display counter;
    loop (define integer i from 1 to 2) {
        display i;
        loop (from 3 to 4) { display counter; }
        display i;
    }
    return 0;
}
"#,
    );
    assert_clean(&output);
    let function = find_function(&output, "main").expect("main");
    let outer = find_define(&function.body, "counter").expect("outer counter");
    assert_eq!(
        output
            .symbols
            .symbol(outer.symbol)
            .map(|symbol| symbol.kind),
        Some(crate::symbols::SymbolKind::Variable)
    );
    let loops: Vec<_> = function
        .body
        .statements
        .iter()
        .filter_map(|statement| match statement {
            HirStmt::SimplifiedLoop(statement) => Some(statement),
            _ => None,
        })
        .collect();
    assert_eq!(loops.len(), 2);
    assert!(loops[0].implicit_counter);
    assert_eq!(loops[0].counter_name, "counter");
    assert_eq!(
        output
            .symbols
            .symbol(loops[0].counter)
            .map(|symbol| symbol.kind),
        Some(crate::symbols::SymbolKind::LoopCounter)
    );
    assert!(!loops[1].implicit_counter);
    assert_eq!(loops[1].counter_name, "i");

    // `counter` used in the inner loop's range expression resolves to the
    // outer ordinary variable, not to a not-yet-declared inner counter.
    let inner = loops[1]
        .body
        .statements
        .iter()
        .find_map(|statement| match statement {
            HirStmt::SimplifiedLoop(statement) => Some(statement),
            _ => None,
        })
        .expect("inner loop");
    assert!(matches!(
        inner.start.kind,
        HirExprKind::IntegerLiteral { value: 3, .. }
    ));
}

#[test]
fn simplified_loop_counter_types_and_steps_are_validated() {
    let cases = [
        (
            "@lang en;\nfunction main() { loop (define decimal d from 0 to 2) { display d; } return 0; }\n",
            "E-T0038",
        ),
        (
            "@lang en;\nfunction main() { loop (from 0 to 2 step 1.5) { display counter; } return 0; }\n",
            "E-T0039",
        ),
        (
            "@lang en;\nfunction main() { loop (from 0 to 2 step 0) { display counter; } return 0; }\n",
            "E-T0040",
        ),
        (
            "@lang en;\nfunction main() { loop (from 0 to 2 step -1) { display counter; } return 0; }\n",
            "E-T0040",
        ),
        (
            "@lang en;\nfunction main() { loop (from 0 to 2 step convert<integer>(0)) { display counter; } return 0; }\n",
            "E-T0040",
        ),
        (
            "@lang en;\nfunction main() { loop (from 0 to 2) { counter = 5; } return 0; }\n",
            "E-T0041",
        ),
        (
            "@lang en;\nfunction main() { loop (from 0 to 2) { define Pointer<integer> p = PointerAddress(counter); } return 0; }\n",
            "E-T0042",
        ),
        (
            "@lang en;\nfunction main() { loop (from 0 to 2) { define integer counter = 1; } return 0; }\n",
            "E-S0001",
        ),
        (
            "@lang en;\nfunction main() { loop (define byte b from 0 to 300) { display b; } return 0; }\n",
            "E-T0015",
        ),
        (
            "@lang en;\nfunction main() { define long limit = 3; loop (define integer i from 0 to limit) { display i; } return 0; }\n",
            "E-T0002",
        ),
        (
            "@lang en;\nfunction main() { loop (from 0 to 2) { display counter; } display counter; return 0; }\n",
            "E-S0002",
        ),
    ];
    for (source, code) in cases {
        let output = analyze_source(source);
        assert_has_code(&output, code);
    }
}

#[test]
fn explicit_loop_counters_accept_every_integer_type() {
    let output = analyze_source(
        r#"@lang en;
function main() {
    loop (define byte b from 250 to 255 step 2) { display b; }
    loop (define short s from -2 to 2) { display s; }
    loop (define integer i from 0 to 2) { display i; }
    loop (define long l from -2 to 2) { display l; }
    return 0;
}
"#,
    );
    assert_clean(&output);
}

#[test]
fn simplified_loop_pointer_provenance_is_conservative() {
    let carried = analyze_source(
        r#"@lang en;
function Pointer<integer> pick(integer n, Pointer<integer> external) {
    define integer local = 1;
    define Pointer<integer> result = external;
    loop (from 0 to n) {
        result = PointerAddress(local);
        if (counter == 0) { continue; }
        result = external;
    }
    return result;
}
"#,
    );
    assert_has_code(&carried, "E-T0010");

    let safe = analyze_source(
        r#"@lang en;
function Pointer<integer> pick(integer n, Pointer<integer> external) {
    define Pointer<integer> result = external;
    loop (from 0 to n) { result = external; }
    return result;
}
"#,
    );
    assert_clean(&safe);
}

#[test]
fn simplified_loop_definite_returns_remain_conservative() {
    let output = analyze_source(
        r#"@lang en;
function integer first(integer n) {
    loop (from 0 to n) { return counter; }
    return 99;
}
"#,
    );
    assert_clean(&output);
}

#[test]
fn a_structure_may_use_a_keyword_capitalization_variant_as_its_name() {
    let output = analyze_source(
        "@lang en;\nstruct Entier { integer value; }\nfunction main() { define Entier number = {1}; display number.value; return 0; }\n",
    );
    assert_clean(&output);
    assert!(output.types.structure_by_name("Entier").is_some());
}

#[test]
fn simplified_loop_automatic_counter_binds_bilingually() {
    let french = analyze_source(
        "@lang fr;\nfonction principal() { boucle (de 1 a 3) { afficher compter; } returner 0; }\n",
    );
    let english = analyze_source(
        "@lang en;\nfunction main() { loop (from 1 to 3) { display counter; } return 0; }\n",
    );
    assert_clean(&french);
    assert_clean(&english);
    for (output, expected_name) in [(&french, "compter"), (&english, "counter")] {
        let function = find_function(output, "main").expect("main");
        let loop_statement = function
            .body
            .statements
            .iter()
            .find_map(|statement| match statement {
                HirStmt::SimplifiedLoop(statement) => Some(statement),
                _ => None,
            })
            .expect("simplified loop");
        assert!(loop_statement.implicit_counter);
        assert_eq!(loop_statement.counter_name, expected_name);
        let display = loop_statement
            .body
            .statements
            .iter()
            .find_map(|statement| match statement {
                HirStmt::Display(expression) => Some(expression),
                _ => None,
            })
            .expect("display counter");
        assert!(matches!(
            &display.kind,
            HirExprKind::Identifier {
                symbol: Some(symbol),
                ..
            } if *symbol == loop_statement.counter
        ));
    }
}

#[test]
fn simplified_loop_pointer_provenance_handles_nesting() {
    let output = analyze_source(
        r#"@lang en;
function Pointer<integer> pick(integer outer, integer inner, Pointer<integer> external) {
    define integer local = 1;
    define Pointer<integer> result = external;
    loop (from 0 to outer) {
        loop (from 0 to inner) {
            result = PointerAddress(local);
            if (counter == 0) { continue; }
            result = external;
        }
        if (counter == 0) { break; }
        result = external;
    }
    return result;
}
"#,
    );
    assert_has_code(&output, "E-T0010");
}

#[test]
fn semantic_expression_depth_has_a_controlled_limit() {
    let mut expression = String::from("0");
    for _ in 0..220 {
        expression.push_str(" + 1");
    }
    let source = format!("@lang en;\nfunction main() {{ display {expression}; return 0; }}\n");
    let output = analyze_source(&source);
    assert_has_code(&output, "E-T0043");
}

#[test]
fn excessive_structure_nesting_is_rejected_by_layout_analysis() {
    let mut source = String::from("@lang en;\nstruct S0 { integer value; }\n");
    for index in 1..70 {
        source.push_str(&format!("struct S{index} {{ S{} field; }}\n", index - 1));
    }
    source.push_str("function main() { return 0; }\n");
    let output = analyze_source(&source);
    assert_has_code(&output, "E-T0031");
}

#[test]
fn aggregate_parameters_returns_array_copy_and_named_initializers_type_check() {
    let output = analyze_source(
        r#"@lang en;
struct Point { integer x; integer y; }
function Point make(integer value) { return Point { y: value + 1, x: value }; }
function integer sum(Point point) { return point.x + point.y; }
function integer[3] triple(integer value) {
    define integer values[3] = {value, value * 2, value * 3};
    return values;
}
function integer first(integer values[3]) { return values[0]; }
function main() {
    define Point firstPoint = make(1);
    define Point secondPoint = firstPoint;
    secondPoint.x = 9;
    define integer values[3] = triple(2);
    define integer copy[3] = values;
    copy[0] = 99;
    return sum(firstPoint) + first(values) + copy[0];
}
"#,
    );
    assert_clean(&output);
    let function = find_function(&output, "main").expect("main");
    let sum = find_define(&function.body, "firstPoint").expect("firstPoint");
    assert!(output.types.is_struct(sum.ty));
    let values = find_define(&function.body, "values").expect("values");
    assert!(output.types.is_array(values.ty));
}

#[test]
fn named_structure_initializers_validate_fields() {
    let cases = [
        (
            "@lang en;\nstruct Point { integer x; integer y; }\nfunction main() { define Point p = Point { x: 1, x: 2 }; return 0; }\n",
            "E-T0045",
        ),
        (
            "@lang en;\nstruct Point { integer x; integer y; }\nfunction main() { define Point p = Point { x: 1 }; return 0; }\n",
            "E-T0046",
        ),
        (
            "@lang en;\nstruct Point { integer x; }\nfunction main() { define Point p = Point { y: 1 }; return 0; }\n",
            "E-T0030",
        ),
        (
            "@lang en;\nstruct Point { integer x; }\nstruct Other { integer x; }\nfunction main() { define Point p = Other { x: 1 }; return 0; }\n",
            "E-T0002",
        ),
        (
            "@lang en;\nstruct Point { integer x; }\nfunction main() { define Point p = Point { x: true }; return 0; }\n",
            "E-T0002",
        ),
    ];
    for (source, code) in cases {
        let output = analyze_source(source);
        assert_has_code(&output, code);
    }
}

#[test]
fn aggregate_fields_and_elements_are_addressable_with_lifetime_checks() {
    let accepted = analyze_source(
        r#"@lang en;
struct Point { integer x; integer y; }
function main() {
    define Point point = {1, 2};
    define integer values[2] = {3, 4};
    define Pointer<integer> field = PointerAddress(point.y);
    define Pointer<integer> element = PointerAddress(values[1]);
    PointerValue(field) = 7;
    PointerValue(element) = 8;
    display point.y + values[1];
    return 0;
}
"#,
    );
    assert_clean(&accepted);

    let local_field = analyze_source(
        "@lang en;\nstruct Point { integer x; }\nfunction Pointer<integer> escape() { define Point point = {1}; return PointerAddress(point.x); }\n",
    );
    assert_has_code(&local_field, "E-T0010");

    let local_element = analyze_source(
        "@lang en;\nfunction Pointer<integer> escape() { define integer values[2] = {1, 2}; return PointerAddress(values[1]); }\n",
    );
    assert_has_code(&local_element, "E-T0010");

    let through_local_pointer = analyze_source(
        "@lang en;\nstruct Point { integer x; }\nfunction Pointer<integer> escape() { define Point point = {1}; define Pointer<Point> pointer = PointerAddress(point); return PointerAddress(PointerValue(pointer).x); }\n",
    );
    assert_has_code(&through_local_pointer, "E-T0010");

    let temporary = analyze_source(
        "@lang en;\nstruct Point { integer x; }\nfunction Point make() { return Point { x: 1 }; }\nfunction Pointer<integer> escape() { return PointerAddress(make().x); }\n",
    );
    assert_has_code(&temporary, "E-T0010");

    let caller_owned = analyze_source(
        "@lang en;\nstruct Point { integer x; }\nfunction Pointer<integer> field(Pointer<Point> point) { return PointerAddress(PointerValue(point).x); }\n",
    );
    assert_clean(&caller_owned);
}

#[test]
fn addressability_validation_rejects_non_storage_targets() {
    let cases = [
        (
            "@lang en;\nfunction integer helper() { return 1; }\nfunction main() { define Pointer<integer> p = PointerAddress(helper); return 0; }\n",
            "E-T0017",
        ),
        (
            "@lang en;\nfunction main() { define Pointer<integer> p = PointerAddress(1); return 0; }\n",
            "E-T0010",
        ),
        (
            "@lang en;\nfunction main() { define integer x = 1; define Pointer<integer> p = PointerAddress(x + 1); return 0; }\n",
            "E-T0010",
        ),
        (
            "@lang en;\nstruct Point { integer x; }\nfunction main() { define Pointer<integer> p = PointerAddress(Point { x: 1 }); return 0; }\n",
            "E-T0010",
        ),
        (
            "@lang en;\nstruct Point { integer x; }\nfunction Point make() { return Point { x: 1 }; }\nfunction main() { define Pointer<integer> p = PointerAddress(make().x); return 0; }\n",
            "E-T0010",
        ),
        (
            "@lang en;\nfunction main() { loop (from 0 to 2) { define Pointer<integer> p = PointerAddress(counter); } return 0; }\n",
            "E-T0042",
        ),
    ];
    for (source, code) in cases {
        let output = analyze_source(source);
        assert_has_code(&output, code);
    }
}

#[test]
fn pointer_provenance_uses_simulated_branch_and_loop_states() {
    let local_field = analyze_source(
        r#"@lang en;
struct Point { integer x; integer y; }
function Pointer<integer> pick(boolean condition) {
    define Point local = {1, 2};
    define Pointer<integer> result = PointerAddress(local.x);
    if (condition) { result = PointerAddress(local.y); }
    return result;
}
"#,
    );
    assert_has_code(&local_field, "E-T0010");

    let caller_field = analyze_source(
        r#"@lang en;
struct Point { integer x; integer y; }
function Pointer<integer> pick(Pointer<Point> point, boolean condition) {
    if (condition) { return PointerAddress(PointerValue(point).x); }
    return PointerAddress(PointerValue(point).y);
}
"#,
    );
    assert_clean(&caller_field);

    let loop_carried = analyze_source(
        r#"@lang en;
struct Point { integer x; integer y; }
function Pointer<integer> pick(integer count, Pointer<Point> external) {
    define Point local = {1, 2};
    define Pointer<integer> result = PointerAddress(PointerValue(external).x);
    for (define integer i = 0; i < count; i = i + 1) {
        result = PointerAddress(local.x);
        if (i == 0) { continue; }
        result = PointerAddress(PointerValue(external).y);
    }
    return result;
}
"#,
    );
    assert_has_code(&loop_carried, "E-T0010");

    let nested = analyze_source(
        r#"@lang en;
struct Point { integer scores[2]; }
function Pointer<integer> pick(integer outer, integer inner, Pointer<Point> external) {
    define Point local = {{1, 2}};
    define Pointer<integer> result = PointerAddress(PointerValue(external).scores[0]);
    loop (from 0 to outer) {
        loop (from 0 to inner) {
            result = PointerAddress(local.scores[0]);
            if (counter == 0) { continue; }
            result = PointerAddress(PointerValue(external).scores[1]);
        }
        if (counter == 0) { break; }
        result = PointerAddress(PointerValue(external).scores[0]);
    }
    return result;
}
"#,
    );
    assert_has_code(&nested, "E-T0010");

    let local_pointer_chain = analyze_source(
        r#"@lang en;
struct Point { integer scores[2]; }
function Pointer<integer> pick() {
    define Point local = {{1, 2}};
    define Pointer<Point> pointer = PointerAddress(local);
    return PointerAddress(PointerValue(pointer).scores[1]);
}
"#,
    );
    assert_has_code(&local_pointer_chain, "E-T0010");
}

#[test]
fn null_pointers_are_contextually_typed_across_assignments_and_comparisons() {
    let output = analyze_source(
        r#"@lang en;
function main() {
    define integer age = 25;
    define Pointer<integer> first = PointerAddress(age);
    define Pointer<integer> second = first;
    first = null;
    if (first == null) { display "empty"; }
    if (null != second) { display PointerValue(second); }
    if (null == first) { display "still empty"; }
    return 0;
}
"#,
    );
    assert_clean(&output);
}

#[test]
fn null_crosses_typed_function_arguments_and_returns() {
    let output = analyze_source(
        r#"@lang en;
function Pointer<integer> choose(boolean available, Pointer<integer> value) {
    if (available) { return value; }
    return null;
}
function integer show(Pointer<integer> value) {
    if (value != null) { return PointerValue(value); }
    return -1;
}
function main() {
    define integer age = 25;
    display show(choose(true, PointerAddress(age)));
    display show(null);
    return 0;
}
"#,
    );
    assert_clean(&output);
}

#[test]
fn null_checks_refine_short_circuit_and_branch_paths() {
    let output = analyze_source(
        r#"@lang en;
function integer readOr(Pointer<integer> value) {
    if (value != null and PointerValue(value) > 0) { return PointerValue(value); }
    if (value == null or PointerValue(value) == 0) { return 0; }
    return -1;
}
function integer guarded(Pointer<integer> value) {
    if (value == null) { return 0; } else { return PointerValue(value); }
}
function main() { display readOr(null); display guarded(null); return 0; }
"#,
    );
    assert_clean(&output);
}

#[test]
fn null_dereferences_that_are_statically_established_are_rejected() {
    let direct = analyze_source(
        "@lang en;\nfunction main() { define Pointer<integer> p = null; display PointerValue(p); return 0; }\n",
    );
    assert_has_code(&direct, "E-T0049");

    let assigned = analyze_source(
        "@lang en;\nfunction main() { define integer x = 1; define Pointer<integer> p = PointerAddress(x); p = null; display PointerValue(p); return 0; }\n",
    );
    assert_has_code(&assigned, "E-T0049");

    let branch = analyze_source(
        "@lang en;\nfunction main() { define Pointer<integer> p = null; if (p == null) { display PointerValue(p); } return 0; }\n",
    );
    assert_has_code(&branch, "E-T0049");

    let target = analyze_source(
        "@lang en;\nfunction main() { define Pointer<integer> p = null; PointerValue(p) = 5; return 0; }\n",
    );
    assert_has_code(&target, "E-T0049");
}

#[test]
fn null_rejects_non_pointer_contexts_and_unsupported_operations() {
    for source in [
        "@lang en;\nfunction main() { define integer x = null; return 0; }\n",
        "@lang en;\nfunction main() { define decimal x = null; return 0; }\n",
        "@lang en;\nfunction main() { define boolean x = null; return 0; }\n",
        "@lang en;\nfunction main() { define string x = null; return 0; }\n",
        "@lang en;\nfunction main() { define Pointer<integer> p = null; display p + 1; return 0; }\n",
        "@lang en;\nfunction main() { display null; return 0; }\n",
        "@lang en;\nfunction main() { if (null == null) { display 1; } return 0; }\n",
        "@lang en;\nfunction main() { define Pointer<integer> p = null; if (p < null) { display 1; } return 0; }\n",
        "@lang en;\nfunction main() { define Pointer<integer> p = PointerAddress(null); return 0; }\n",
        "@lang fr;\nfonction principal() { definir Pointeur<entier> p = null; returner 0; }\n",
        "@lang en;\nfunction main() { define Pointer<integer> p = nul; return 0; }\n",
    ] {
        let output = analyze_source(source);
        assert!(
            output.diagnostics.has_errors(),
            "expected rejection: {source}"
        );
    }
}

#[test]
fn null_case_variants_get_a_case_sensitive_suggestion() {
    let output = analyze_source(
        "@lang en;\nfunction main() { define Pointer<integer> p = Null; return 0; }\n",
    );
    assert_has_code(&output, "E-S0002");
    assert!(output
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.message.contains("did you mean `null`")));
}

#[test]
fn nullness_ignores_unreachable_control_flow() {
    let sources = [
        "@lang en;\nfunction main() { define Pointer<integer> p = null; if (false) { display PointerValue(p); } return 0; }\n",
        "@lang en;\nfunction main() { define Pointer<integer> p = null; if (true) { return 0; } else { display PointerValue(p); } return 0; }\n",
        "@lang en;\nfunction integer f() { define Pointer<integer> p = null; return 0; display PointerValue(p); }\nfunction main() { return 0; }\n",
        "@lang en;\nfunction main() { define Pointer<integer> p = null; while (true) { break; display PointerValue(p); } return 0; }\n",
        "@lang en;\nfunction main() { define Pointer<integer> p = null; while (true) { continue; display PointerValue(p); } return 0; }\n",
        "@lang en;\nfunction main() { define Pointer<integer> p = null; if (p != null) { if (p == null) { display PointerValue(p); } } return 0; }\n",
    ];
    for source in sources {
        let output = analyze_source(source);
        assert!(
            !output.diagnostics.iter().any(|d| d.code == "E-T0049"),
            "{:?}",
            output.diagnostics
        );
    }
}

#[test]
fn nullness_refinement_is_invalidated_across_calls_and_merges_reachable_paths() {
    let side_effect = analyze_source(
        r#"@lang en;
function boolean bind(Pointer<Pointer<integer>> slot, Pointer<integer> value) {
    PointerValue(slot) = value;
    return true;
}
function main() {
    define integer age = 25;
    define Pointer<integer> ptr = null;
    if (ptr == null && bind(PointerAddress(ptr), PointerAddress(age))) {
        display PointerValue(ptr);
    }
    return 0;
}
"#,
    );
    assert!(!side_effect.diagnostics.iter().any(|d| d.code == "E-T0049"));

    let early_return = analyze_source(
        r#"@lang en;
function integer show(Pointer<integer> ptr) {
    if (ptr == null) { return 0; }
    display PointerValue(ptr);
    return 1;
}
"#,
    );
    assert_clean(&early_return);
}

// --- DO013 ELib memory module and typed calls ------------------------------

#[test]
fn memory_module_resolves_bilingually_and_requires_import() {
    let french = analyze_source(
        "@lang fr;\n#inclure<memoire.eh>\nfonction principal() { definir Pointeur<entier> p = MemoireAllouer<entier>(1); MemoireLiberer(p); returner 0; }\n",
    );
    assert_clean(&french);
    let english = analyze_source(
        "@lang en;\n#include<memory.eh>\nfunction main() { define Pointer<integer> p = MemoryAllocate<integer>(1); MemoryFree(p); return 0; }\n",
    );
    assert_clean(&english);

    let missing = analyze_source(
        "@lang en;\nfunction main() { define Pointer<integer> p = MemoryAllocate<integer>(1); return 0; }\n",
    );
    assert_has_code(&missing, "E-S0002");

    let wrong_language = analyze_source(
        "@lang fr;\n#inclure<memoire.eh>\nfonction principal() { definir Pointeur<entier> p = MemoryAllocate<entier>(1); returner 0; }\n",
    );
    assert_has_code(&wrong_language, "E-S0002");

    let duplicate = analyze_source(
        "@lang en;\n#include<memory.eh>\n#include<memory.eh>\nfunction main() { define Pointer<integer> p = MemoryAllocate<integer>(1); MemoryFree(p); return 0; }\n",
    );
    assert_clean(&duplicate);
    assert_has_code(&duplicate, "E-S0008");
    assert_eq!(
        duplicate
            .diagnostics
            .iter()
            .filter(|diagnostic| diagnostic.code == "E-S0008")
            .count(),
        1
    );

    let wrong_header = analyze_source(
        "@lang fr;\n#inclure<memory.eh>\nfonction principal() { definir Pointeur<entier> p = MemoireAllouer<entier>(1); MemoireLiberer(p); returner 0; }\n",
    );
    assert_has_code(&wrong_header, "E-S0009");

    let both_headers = analyze_source(
        "@lang en;\n#include<memory.eh>\n#include<memory.eh>\nfunction main() { define Pointer<integer> p = MemoryAllocate<integer>(1); MemoryFree(p); return 0; }\n",
    );
    assert_clean(&both_headers);
    assert_has_code(&both_headers, "E-S0008");

    for path in ["custom/memory.eh", "missing/memory.eh", "../memory.eh"] {
        let source = format!(
            "@lang en;\n#include<{path}>\nfunction main() {{ define Pointer<integer> p = MemoryAllocate<integer>(1); MemoryFree(p); return 0; }}\n"
        );
        let rejected = analyze_source(&source);
        assert_has_code(&rejected, "E-S0005");
        assert_has_code(&rejected, "E-S0002");
    }
    for path in ["custom/memoire.eh", "missing/memoire.eh", "../memoire.eh"] {
        let source = format!(
            "@lang fr;\n#inclure<{path}>\nfonction principal() {{ definir Pointeur<entier> p = MemoireAllouer<entier>(1); MemoireLiberer(p); returner 0; }}\n"
        );
        let rejected = analyze_source(&source);
        assert_has_code(&rejected, "E-S0005");
        assert_has_code(&rejected, "E-S0002");
    }
}

#[test]
fn typed_memory_calls_validate_types_counts_and_arity() {
    let valid = analyze_source(
        r#"@lang en;
#include<memory.eh>
struct Student { string name; integer age; }
function main() {
    define Pointer<byte> a = MemoryAllocate<byte>(1);
    define Pointer<short> b = MemoryAllocate<short>(1);
    define Pointer<integer> c = MemoryAllocate<integer>(1);
    define Pointer<long> d = MemoryAllocate<long>(1);
    define Pointer<decimal> e = MemoryAllocate<decimal>(1);
    define Pointer<double> f = MemoryAllocate<double>(1);
    define Pointer<boolean> g = MemoryAllocate<boolean>(1);
    define Pointer<character> h = MemoryAllocate<character>(1);
    define Pointer<string> i = MemoryAllocate<string>(1);
    define Pointer<Student> j = MemoryAllocate<Student>(1);
    MemoryFree(a); MemoryFree(b); MemoryFree(c); MemoryFree(d);
    MemoryFree(e); MemoryFree(f); MemoryFree(g); MemoryFree(h);
    MemoryFree(i); MemoryFree(j);
    return 0;
}
"#,
    );
    assert_clean(&valid);

    let cases = [
        (
            "@lang en;\n#include<memory.eh>\nfunction main() { MemoryAllocate<void>(1); return 0; }\n",
            "E-T0051",
        ),
        (
            "@lang en;\n#include<memory.eh>\nfunction main() { define Pointer<Pointer<integer>> p = MemoryAllocate<Pointer<integer>>(1); return 0; }\n",
            "E-T0051",
        ),
        (
            "@lang en;\n#include<memory.eh>\nfunction main() { define Pointer<integer> p = MemoryAllocate<integer>(true); return 0; }\n",
            "E-T0050",
        ),
        (
            "@lang en;\n#include<memory.eh>\nfunction main() { define Pointer<integer> p = MemoryAllocate<integer>(1.5); return 0; }\n",
            "E-T0050",
        ),
        (
            "@lang en;\n#include<memory.eh>\nfunction main() { define Pointer<integer> p = MemoryAllocate<integer>(-1); return 0; }\n",
            "E-T0050",
        ),
        (
            "@lang en;\n#include<memory.eh>\nfunction integer helper() { return 1; }\nfunction main() { display helper<integer>(); return 0; }\n",
            "E-T0055",
        ),
        (
            "@lang en;\n#include<memory.eh>\nfunction main() { define Pointer<integer> p = MemoryAllocate<integer, integer>(1); return 0; }\n",
            "E-T0054",
        ),
        (
            "@lang en;\n#include<memory.eh>\nfunction integer helper() { return 1; }\nfunction main() { helper(); return 0; }\n",
            "E-T0053",
        ),
    ];
    for (source, code) in cases {
        let output = analyze_source(source);
        assert_has_code(&output, code);
    }
}

#[test]
fn memory_release_and_reallocation_type_check() {
    let valid = analyze_source(
        r#"@lang en;
#include<memory.eh>
function main() {
    define Pointer<integer> p = MemoryAllocate<integer>(1);
    define Pointer<integer> q = MemoryReallocate<integer>(p, 4);
    MemoryFree(q);
    MemoryFree(null);
    return 0;
}
"#,
    );
    assert_clean(&valid);

    let automatic = analyze_source(
        "@lang en;\n#include<memory.eh>\nfunction main() { define integer x = 1; define Pointer<integer> p = PointerAddress(x); MemoryFree(p); return 0; }\n",
    );
    assert_has_code(&automatic, "E-T0052");

    let mismatch = analyze_source(
        "@lang en;\n#include<memory.eh>\nfunction main() { define Pointer<integer> p = MemoryAllocate<integer>(1); define Pointer<long> q = MemoryReallocate<long>(p, 2); return 0; }\n",
    );
    assert_has_code(&mismatch, "E-T0002");

    let bad_count = analyze_source(
        "@lang en;\n#include<memory.eh>\nfunction main() { define Pointer<integer> p = MemoryAllocate<integer>(1); define Pointer<integer> q = MemoryReallocate<integer>(p, -1); return 0; }\n",
    );
    assert_has_code(&bad_count, "E-T0050");
}

#[test]
fn allocation_result_nullness_is_uncertain() {
    let output = analyze_source(
        "@lang en;\n#include<memory.eh>\nfunction main() { define Pointer<integer> p = MemoryAllocate<integer>(1); display PointerValue(p); MemoryFree(p); return 0; }\n",
    );
    assert_clean(&output);
}

#[test]
fn memory_allocation_accepts_every_integer_count_type() {
    let output = analyze_source(
        r#"@lang en;
#include<memory.eh>
function main() {
    define byte a = 1;
    define short b = 1;
    define integer c = 1;
    define long d = 1;
    define Pointer<integer> pa = MemoryAllocate<integer>(a);
    define Pointer<integer> pb = MemoryAllocate<integer>(b);
    define Pointer<integer> pc = MemoryAllocate<integer>(c);
    define Pointer<integer> pd = MemoryAllocate<integer>(d);
    MemoryFree(pa); MemoryFree(pb); MemoryFree(pc); MemoryFree(pd);
    return 0;
}
"#,
    );
    assert_clean(&output);

    let negative_long = analyze_source(
        "@lang en;\n#include<memory.eh>\nfunction main() { define long count = -1; define Pointer<integer> value = MemoryReallocate<integer>(null, count); return 0; }\n",
    );
    assert_clean(&negative_long);
}

#[test]
fn pointer_target_mutation_through_calls_preserves_escape_rejection() {
    let sources = [
        r#"@lang en;
function void bind(Pointer<Pointer<integer>> slot, Pointer<integer> value) {
    PointerValue(slot) = value;
}
function Pointer<integer> leak() {
    define integer local = 25;
    define Pointer<integer> ptr = null;
    bind(PointerAddress(ptr), PointerAddress(local));
    return ptr;
}
function main() { return 0; }
"#,
        r#"@lang en;
function void bind(Pointer<Pointer<integer>> slot, Pointer<integer> value) {
    PointerValue(slot) = value;
}
function Pointer<integer> leak() {
    define integer local = 25;
    define Pointer<integer> ptr = null;
    define Pointer<Pointer<integer>> slot = PointerAddress(ptr);
    bind(slot, PointerAddress(local));
    return ptr;
}
function main() { return 0; }
"#,
        r#"@lang en;
function void bind(Pointer<Pointer<integer>> slot, Pointer<integer> value) {
    PointerValue(slot) = value;
}
function Pointer<integer> leak(boolean condition) {
    define integer local = 25;
    define Pointer<integer> ptr = null;
    while (condition) {
        bind(PointerAddress(ptr), PointerAddress(local));
        condition = false;
    }
    return ptr;
}
function main() { return 0; }
"#,
    ];
    for source in sources {
        let output = analyze_source(source);
        assert_has_code(&output, "E-T0010");
    }
}

#[test]
fn uncertain_call_mutation_defers_release_validation_to_the_registry() {
    let output = analyze_source(
        r#"@lang en;
#include<memory.eh>
function void setHeap(Pointer<Pointer<integer>> slot) {
    PointerValue(slot) = MemoryAllocate<integer>(1);
}
function main() {
    define Pointer<integer> ptr = null;
    setHeap(PointerAddress(ptr));
    if (ptr != null) {
        PointerValue(ptr) = 25;
        display PointerValue(ptr);
    }
    MemoryFree(ptr);
    ptr = null;
    return 0;
}
"#,
    );
    assert_clean(&output);
    assert!(!codes(&output).contains(&"E-T0052"));
}

// --- DO014 recursive structures and pointer fields -------------------------

#[test]
fn recursive_pointer_structures_resolve_with_nominal_layouts() {
    let output = analyze_source(
        r#"@lang en;
struct Node {
    integer value;
    Pointer<Node> next;
}
struct Parent { Pointer<Child> child; }
struct Child { Pointer<Parent> parent; }
struct Tree {
    integer value;
    Pointer<Tree> left;
    Pointer<Tree> right;
}
struct DoubleNode {
    integer value;
    Pointer<DoubleNode> previous;
    Pointer<DoubleNode> next;
}
function main() {
    define Node node = Node { value: 1, next: null };
    define Parent parent = Parent { child: null };
    define Child child = Child { parent: null };
    define Tree tree = Tree { value: 2, left: null, right: null };
    define DoubleNode doubleNode = DoubleNode {
        value: 3,
        previous: null,
        next: null
    };
    return 0;
}
"#,
    );
    assert_clean(&output);
    let node = output
        .types
        .structure_by_name("Node")
        .expect("Node structure");
    assert_eq!(
        output.types.structure_layout(node.id),
        Some(ec_types::NativeLayout {
            size: 16,
            alignment: 8
        })
    );
    let tree = output
        .types
        .structure_by_name("Tree")
        .expect("Tree structure");
    assert_eq!(
        output.types.structure_layout(tree.id),
        Some(ec_types::NativeLayout {
            size: 24,
            alignment: 8
        })
    );
}

#[test]
fn recursive_value_layouts_and_forward_by_value_references_are_rejected() {
    let cases = [
        (
            "@lang en;\nstruct Node { integer value; Node next; }\nfunction main() { return 0; }\n",
            "E-T0057",
        ),
        (
            "@lang en;\nstruct A { B b; }\nstruct B { integer value; A a; }\nfunction main() { return 0; }\n",
            "E-T0057",
        ),
        (
            "@lang en;\nstruct A { B values[2]; }\nstruct B { integer value; }\nfunction main() { return 0; }\n",
            "E-T0056",
        ),
        (
            "@lang en;\nstruct Node { Missing next; }\nfunction main() { return 0; }\n",
            "E-T0028",
        ),
    ];
    for (source, code) in cases {
        let output = analyze_source(source);
        assert_has_code(&output, code);
    }
}

#[test]
fn pointer_field_initialization_is_explicit_and_typed() {
    let valid = analyze_source(
        r#"@lang en;
#include<memory.eh>
struct Node { integer value; Pointer<Node> next; }
struct Holder { Node node; }
function main() {
    define Node named = Node { value: 1, next: null };
    define Node positional = {2, null};
    define Pointer<Node> heap = MemoryAllocate<Node>(1);
    define Node fromHeap = Node { value: 3, next: heap };
    define Holder holder = Holder { node: Node { value: 4, next: null } };
    MemoryFree(heap);
    return 0;
}
"#,
    );
    assert_clean(&valid);

    let incompatible = analyze_source(
        r#"@lang en;
struct Node { integer value; Pointer<Node> next; }
function main() {
    define integer value = 1;
    define Node node = Node { value: 2, next: PointerAddress(value) };
    return 0;
}
"#,
    );
    assert_has_code(&incompatible, "E-T0002");

    let missing = analyze_source(
        "@lang en;\nstruct Node { integer value; Pointer<Node> next; }\nfunction main() { define Node node = Node { value: 1 }; return 0; }\n",
    );
    assert_has_code(&missing, "E-T0046");

    for source in [
        "@lang en;\nstruct Node { integer value; Pointer<Node> next; }\nfunction main() { define Node node; return 0; }\n",
        "@lang en;\nstruct Node { integer value; Pointer<Node> next; }\nstruct Holder { Node node; }\nfunction main() { define Holder holder; return 0; }\n",
        "@lang en;\nstruct Node { integer value; Pointer<Node> next; }\nfunction main() { define Node nodes[2]; return 0; }\n",
    ] {
        assert_has_code(&analyze_source(source), "E-T0058");
    }

    let pointer_array = analyze_source(
        "@lang en;\nstruct Node { integer value; Pointer<Node> next; }\nfunction main() { define Pointer<Node> slots[2] = { null, null }; return 0; }\n",
    );
    assert_clean(&pointer_array);
}

#[test]
fn pointer_field_access_assignment_and_address_are_typed() {
    let output = analyze_source(
        r#"@lang en;
#include<memory.eh>
struct Node { integer value; Pointer<Node> next; }
function main() {
    define Node first = Node { value: 1, next: null };
    define Node second = Node { value: 2, next: null };
    define Pointer<Pointer<Node>> slot = PointerAddress(first.next);
    PointerValue(slot) = PointerAddress(second);
    display PointerValue(first.next).value;
    first.next = null;
    return 0;
}
"#,
    );
    assert_clean(&output);
}

#[test]
fn aggregate_pointer_provenance_rejects_known_local_escapes() {
    let cases = [
        r#"@lang en;
struct Reference { Pointer<integer> ptr; }
function Reference leak() {
    define integer local = 1;
    define Reference result = Reference { ptr: PointerAddress(local) };
    return result;
}
function main() { return 0; }
"#,
        r#"@lang en;
struct Inner { Pointer<integer> ptr; }
struct Outer { Inner inner; }
function Outer leak() {
    define integer local = 1;
    define Outer result = Outer { inner: Inner { ptr: PointerAddress(local) } };
    return result;
}
function main() { return 0; }
"#,
        r#"@lang en;
struct Reference { Pointer<integer> ptr; }
function Reference leak() {
    define integer local = 1;
    define Reference first = Reference { ptr: PointerAddress(local) };
    define Reference second = first;
    return second;
}
function main() { return 0; }
"#,
        r#"@lang en;
struct Reference { Pointer<integer> ptr; }
function Reference leak(boolean condition) {
    define integer local = 1;
    define Reference result = Reference { ptr: null };
    if (condition) { result.ptr = PointerAddress(local); }
    return result;
}
function main() { return 0; }
"#,
        r#"@lang en;
struct Reference { Pointer<integer> ptr; }
function Reference leak(boolean condition) {
    define integer local = 1;
    define Reference result = Reference { ptr: null };
    while (condition) {
        result.ptr = PointerAddress(local);
        condition = false;
    }
    return result;
}
function main() { return 0; }
"#,
        r#"@lang en;
#include<memory.eh>
struct Reference { Pointer<integer> ptr; }
function Pointer<Reference> leak() {
    define integer local = 1;
    define Pointer<Reference> result = MemoryAllocate<Reference>(1);
    if (result == null) { return null; }
    PointerValue(result).ptr = PointerAddress(local);
    return result;
}
function main() { return 0; }
"#,
        r#"@lang en;
struct Reference { Pointer<integer> ptr; }
function void setDangling(Pointer<Reference> result) {
    define integer local = 1;
    PointerValue(result).ptr = PointerAddress(local);
}
function main() { return 0; }
"#,
    ];
    for source in cases {
        assert_has_code(&analyze_source(source), "E-T0010");
    }
}

#[test]
fn aggregate_pointer_provenance_accepts_caller_and_heap_backed_references() {
    let output = analyze_source(
        r#"@lang en;
#include<memory.eh>
struct Reference { Pointer<integer> ptr; }
function Reference wrap(Pointer<integer> value) {
    return Reference { ptr: value };
}
function Reference heapReference() {
    define Pointer<integer> value = MemoryAllocate<integer>(1);
    if (value == null) { return Reference { ptr: null }; }
    PointerValue(value) = 7;
    return Reference { ptr: value };
}
function main() { return 0; }
"#,
    );
    assert_clean(&output);
}

#[test]
fn aggregate_pointer_provenance_crosses_by_value_function_boundaries() {
    let invalid = analyze_source(
        r#"@lang en;
struct Reference { Pointer<integer> ptr; }
function Reference identity(Reference value) {
    return value;
}
function Reference leak() {
    define integer local = 1;
    define Reference result = Reference { ptr: PointerAddress(local) };
    return identity(result);
}
function main() { return 0; }
"#,
    );
    assert_has_code(&invalid, "E-T0010");

    let alias_invalid = analyze_source(
        r#"@lang en;
function Pointer<integer>[2] leak() {
    define integer value = 1;
    define Pointer<integer> refs[2] = { null, null };
    define Pointer<Pointer<integer>> slot = PointerAddress(refs[0]);
    PointerValue(slot) = PointerAddress(value);
    return refs;
}
function main() { return 0; }
"#,
    );
    assert_has_code(&alias_invalid, "E-T0010");

    let struct_invalid = analyze_source(
        r#"@lang en;
struct Holder { Pointer<integer> refs[2]; }
function Holder leak() {
    define integer value = 1;
    define Holder holder = Holder { refs: { PointerAddress(value), null } };
    return holder;
}
function main() { return 0; }
"#,
    );
    assert_has_code(&struct_invalid, "E-T0010");

    let copy_invalid = analyze_source(
        r#"@lang en;
function Pointer<integer>[2] leak() {
    define integer value = 1;
    define Pointer<integer> first[2] = { PointerAddress(value), null };
    define Pointer<integer> second[2] = first;
    return second;
}
function main() { return 0; }
"#,
    );
    assert_has_code(&copy_invalid, "E-T0010");

    let valid = analyze_source(
        r#"@lang en;
#include<memory.eh>
struct Reference { Pointer<integer> ptr; }
function Reference identity(Reference value) {
    return value;
}
function Reference heapReference() {
    define Pointer<integer> value = MemoryAllocate<integer>(1);
    if (value == null) { return Reference { ptr: null }; }
    define Reference result = Reference { ptr: value };
    return identity(result);
}
function main() { return 0; }
"#,
    );
    assert_clean(&valid);
}

#[test]
fn recursive_structure_diagnostics_are_localized() {
    let recursive = analyze_source(
        "@lang fr;\nstructure Noeud { entier valeur; Noeud lien; }\nfonction principal() { returner 0; }\n",
    );
    assert_has_code(&recursive, "E-T0057");
    assert!(
        recursive
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.message.contains("récursive")),
        "{:?}",
        recursive.diagnostics
    );

    let forward = analyze_source(
        "@lang fr;\nstructure Premier { Second lien; }\nstructure Second { entier valeur; }\nfonction principal() { returner 0; }\n",
    );
    assert_has_code(&forward, "E-T0056");
    assert!(
        forward
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.message.contains("avant sa déclaration")),
        "{:?}",
        forward.diagnostics
    );

    let implicit = analyze_source(
        "@lang fr;\nstructure Noeud { entier valeur; Pointeur<Noeud> lien; }\nfonction principal() { definir Noeud noeud; returner 0; }\n",
    );
    assert_has_code(&implicit, "E-T0058");
    assert!(
        implicit
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.message.contains("initialisation explicite")),
        "{:?}",
        implicit.diagnostics
    );
}

// --- DO015 checked heap indexing and pointer arrays ------------------------

#[test]
fn heap_pointer_indexing_is_distinct_and_requires_memory_module() {
    let valid = analyze_source(
        r#"@lang en;
#include<memory.eh>
struct Pair { integer first; integer second; }
function main() {
    define Pointer<integer> numbers = MemoryAllocate<integer>(3);
    if (numbers == null) { return 1; }
    numbers[0] = 10;
    numbers[2] = 30;
    display numbers[1];
    define Pointer<integer> element = PointerAddress(numbers[2]);
    PointerValue(element) = 99;
    define Pointer<Pair> pairs = MemoryAllocate<Pair>(2);
    if (pairs == null) { MemoryFree(numbers); return 1; }
    pairs[1].first = 7;
    display pairs[1].first;
    MemoryFree(pairs);
    MemoryFree(numbers);
    return 0;
}
"#,
    );
    assert_clean(&valid);

    let fixed = analyze_source(
        "@lang en;\nfunction main() { define integer values[2] = {1, 2}; display values[1]; return 0; }\n",
    );
    assert_clean(&fixed);

    let missing_import = analyze_source(
        "@lang en;\nfunction main() { define Pointer<integer> p = null; display p[0]; return 0; }\n",
    );
    assert_has_code(&missing_import, "E-T0060");

    let automatic = analyze_source(
        "@lang en;\n#include<memory.eh>\nfunction main() { define integer value = 1; define Pointer<integer> p = PointerAddress(value); display p[0]; return 0; }\n",
    );
    assert_has_code(&automatic, "E-T0061");

    let bad_base = analyze_source(
        "@lang en;\n#include<memory.eh>\nfunction main() { define integer value = 1; display value[0]; return 0; }\n",
    );
    assert_has_code(&bad_base, "E-T0035");

    let bad_index = analyze_source(
        "@lang en;\n#include<memory.eh>\nfunction main() { define Pointer<integer> p = null; display p[true]; return 0; }\n",
    );
    assert_has_code(&bad_index, "E-T0026");

    let invalidating_rhs = analyze_source(
        r#"@lang en;
#include<memory.eh>
function integer releaseAndReturn(Pointer<integer> value) { MemoryFree(value); return 1; }
function main() {
    define Pointer<integer> values = MemoryAllocate<integer>(2);
    if (values == null) { return 1; }
    values[0] = releaseAndReturn(values);
    return 0;
}
"#,
    );
    assert_has_code(&invalidating_rhs, "E-T0062");

    let safe_rhs = analyze_source(
        r#"@lang en;
#include<memory.eh>
function integer compute() { return 3; }
function main() {
    define Pointer<integer> values = MemoryAllocate<integer>(2);
    if (values == null) { return 1; }
    values[0] = compute();
    return 0;
}
"#,
    );
    assert_clean(&safe_rhs);
}

#[test]
fn fixed_pointer_arrays_require_explicit_initialization_and_copy_shallowly() {
    let valid = analyze_source(
        r#"@lang en;
struct Holder { Pointer<integer> refs[2]; }
function main() {
    define integer first = 1;
    define integer second = 2;
    define Pointer<integer> refs[3] = {
        PointerAddress(first), PointerAddress(second), null
    };
    define Pointer<integer> copy[3] = refs;
    PointerValue(copy[0]) = 10;
    display PointerValue(refs[0]);
    define Holder holder = Holder { refs: { PointerAddress(second), null } };
    display PointerValue(holder.refs[0]);
    define Pointer<Pointer<integer>> slot = PointerAddress(refs[2]);
    PointerValue(slot) = PointerAddress(first);
    display PointerValue(refs[2]);
    return 0;
}
"#,
    );
    assert_clean(&valid);

    let missing_default = analyze_source(
        "@lang en;\nfunction main() { define Pointer<integer> refs[2]; return 0; }\n",
    );
    assert_has_code(&missing_default, "E-T0058");

    let missing_elements = analyze_source(
        "@lang en;\nfunction main() { define Pointer<integer> refs[2] = { null }; return 0; }\n",
    );
    assert_has_code(&missing_elements, "E-T0025");

    let incompatible = analyze_source(
        "@lang en;\nstruct Other { integer value; }\nfunction main() { define Other other = {1}; define Pointer<integer> refs[1] = { PointerAddress(other) }; return 0; }\n",
    );
    assert_has_code(&incompatible, "E-T0002");

    let integer_conversion = analyze_source(
        "@lang en;\nfunction main() { define Pointer<integer> refs[1] = { 0 }; return 0; }\n",
    );
    assert_has_code(&integer_conversion, "E-T0002");

    let out_of_bounds = analyze_source(
        "@lang en;\nfunction main() { define Pointer<integer> refs[2] = { null, null }; display refs[2]; return 0; }\n",
    );
    assert_has_code(&out_of_bounds, "E-T0027");
}

#[test]
fn pointer_arrays_reject_known_local_address_escapes() {
    let invalid = analyze_source(
        r#"@lang en;
function Pointer<integer>[2] leak() {
    define integer value = 1;
    define Pointer<integer> refs[2] = { PointerAddress(value), null };
    return refs;
}
function main() { return 0; }
"#,
    );
    assert_has_code(&invalid, "E-T0010");

    let alias_invalid = analyze_source(
        r#"@lang en;
function Pointer<integer>[2] leak() {
    define integer value = 1;
    define Pointer<integer> refs[2] = { null, null };
    define Pointer<Pointer<integer>> slot = PointerAddress(refs[0]);
    PointerValue(slot) = PointerAddress(value);
    return refs;
}
function main() { return 0; }
"#,
    );
    assert_has_code(&alias_invalid, "E-T0010");

    let struct_invalid = analyze_source(
        r#"@lang en;
struct Holder { Pointer<integer> refs[2]; }
function Holder leak() {
    define integer value = 1;
    define Holder holder = Holder { refs: { PointerAddress(value), null } };
    return holder;
}
function main() { return 0; }
"#,
    );
    assert_has_code(&struct_invalid, "E-T0010");

    let copy_invalid = analyze_source(
        r#"@lang en;
function Pointer<integer>[2] leak() {
    define integer value = 1;
    define Pointer<integer> first[2] = { PointerAddress(value), null };
    define Pointer<integer> second[2] = first;
    return second;
}
function main() { return 0; }
"#,
    );
    assert_has_code(&copy_invalid, "E-T0010");

    let valid = analyze_source(
        r#"@lang en;
#include<memory.eh>
function Pointer<integer>[2] heapPair() {
    define Pointer<integer> value = MemoryAllocate<integer>(1);
    define Pointer<integer> refs[2] = { value, null };
    return refs;
}
function main() { return 0; }
"#,
    );
    assert_clean(&valid);
}

// --- DO016 Phase A invalidation and provenance corrections -----------------

#[test]
fn aggregate_pointer_arguments_can_invalidate_indexed_destinations() {
    let cases = [
        r#"@lang en;
#include<memory.eh>
struct Box { Pointer<integer> data; }
function integer release(Box box) { MemoryFree(box.data); return 10; }
function main() {
    define Pointer<integer> ptr = MemoryAllocate<integer>(2);
    if (ptr == null) { return 1; }
    define Box box = Box { data: ptr };
    ptr[0] = release(box);
    return 0;
}
"#,
        r#"@lang en;
#include<memory.eh>
struct Inner { Pointer<integer> data; }
struct Outer { Inner inner; }
function integer release(Outer outer) { MemoryFree(outer.inner.data); return 10; }
function main() {
    define Pointer<integer> ptr = MemoryAllocate<integer>(2);
    if (ptr == null) { return 1; }
    define Outer outer = Outer { inner: Inner { data: ptr } };
    ptr[0] = release(outer);
    return 0;
}
"#,
        r#"@lang en;
#include<memory.eh>
function integer release(Pointer<integer> values[2]) { MemoryFree(values[0]); return 10; }
function main() {
    define Pointer<integer> ptr = MemoryAllocate<integer>(2);
    if (ptr == null) { return 1; }
    define Pointer<integer> values[2] = { ptr, null };
    ptr[0] = release(values);
    return 0;
}
"#,
    ];
    for source in cases {
        assert_has_code(&analyze_source(source), "E-T0062");
    }
}

#[test]
fn index_and_reallocation_count_expressions_cannot_invalidate_captured_pointers() {
    let index_invalid = analyze_source(
        r#"@lang en;
#include<memory.eh>
function integer index(Pointer<integer> ptr) { MemoryFree(ptr); return 0; }
function main() {
    define Pointer<integer> ptr = MemoryAllocate<integer>(2);
    if (ptr == null) { return 1; }
    display ptr[index(ptr)];
    return 0;
}
"#,
    );
    assert_has_code(&index_invalid, "E-T0063");

    let reallocation_invalid = analyze_source(
        r#"@lang en;
#include<memory.eh>
function integer count(Pointer<integer> ptr) { MemoryFree(ptr); return 2; }
function main() {
    define Pointer<integer> ptr = MemoryAllocate<integer>(2);
    if (ptr == null) { return 1; }
    define Pointer<integer> resized = MemoryReallocate<integer>(ptr, count(ptr));
    return 0;
}
"#,
    );
    assert_has_code(&reallocation_invalid, "E-T0064");

    let safe = analyze_source(
        r#"@lang en;
#include<memory.eh>
function integer count() { return 2; }
function integer index() { return 0; }
function main() {
    define Pointer<integer> ptr = MemoryAllocate<integer>(2);
    if (ptr == null) { return 1; }
    ptr[0] = 5;
    display ptr[index()];
    define Pointer<integer> resized = MemoryReallocate<integer>(ptr, count());
    if (resized == null) { MemoryFree(ptr); return 1; }
    MemoryFree(resized);
    return 0;
}
"#,
    );
    assert_clean(&safe);
}

#[test]
fn partial_pointer_aggregate_updates_preserve_local_address_summaries() {
    let output = analyze_source(
        r#"@lang en;
function Pointer<integer>[2] leak() {
    define integer first = 1;
    define integer second = 2;
    define Pointer<integer> values[2] = {
        PointerAddress(first), PointerAddress(second)
    };
    define Pointer<Pointer<integer>> slot = PointerAddress(values[1]);
    PointerValue(slot) = null;
    return values;
}
function main() { return 0; }
"#,
    );
    assert_has_code(&output, "E-T0010");
}

// --- DO016 multi-file semantic modules -------------------------------------

#[test]
fn project_modules_link_declarations_definitions_and_cross_module_calls() {
    let header = parse_program("@lang en;\nfunction integer square(integer number);\n");
    let implementation = parse_program(
        "@lang en;\n#include \"calculation.eh\"\nfunction integer square(integer number) { return number * number; }\n",
    );
    let application = parse_program(
        "@lang en;\n#include \"calculation.eh\"\nfunction main() { display square(5); return 0; }\n",
    );
    let modules = [
        ModuleInput {
            id: "local:calculation".to_string(),
            header_source_index: Some(0),
            implementation_source_index: Some(1),
            header: Some(&header),
            implementation: Some(&implementation),
            header_dependencies: Vec::new(),
            implementation_dependencies: Vec::new(),
            source_paths: vec!["calculation.eh".to_string(), "calculation.e".to_string()],
            is_root: false,
        },
        ModuleInput {
            id: "local:main".to_string(),
            header_source_index: None,
            implementation_source_index: Some(2),
            header: None,
            implementation: Some(&application),
            header_dependencies: Vec::new(),
            implementation_dependencies: vec!["local:calculation".to_string()],
            source_paths: vec!["main.e".to_string()],
            is_root: true,
        },
    ];
    let output = analyze_project(&modules, Locale::English, SemanticOptions::default());
    assert_clean(&output);
    let square = find_function(&output, "square").expect("square HIR");
    assert_eq!(square.module, "local:calculation");
    assert_eq!(square.source_index, 1);
    let main = find_function(&output, "main").expect("main HIR");
    let display = first_display(&main.body).expect("display");
    let HirExprKind::Call {
        symbol: Some(symbol),
        ..
    } = &display.kind
    else {
        panic!("expected call: {:?}", display.kind);
    };
    assert_eq!(*symbol, square.symbol);
}

#[test]
fn project_module_diagnostics_cover_compatibility_visibility_and_cycles() {
    let header = parse_program("@lang en;\nfunction integer value(integer number);\n");
    let mismatched =
        parse_program("@lang en;\nfunction integer value(long number) { return 1; }\n");
    let missing = ModuleInput {
        id: "local:library".to_string(),
        header_source_index: Some(0),
        implementation_source_index: None,
        header: Some(&header),
        implementation: None,
        header_dependencies: Vec::new(),
        implementation_dependencies: Vec::new(),
        source_paths: vec!["library.eh".to_string()],
        is_root: false,
    };
    let dependency = ModuleInput {
        id: "local:main".to_string(),
        header_source_index: None,
        implementation_source_index: Some(1),
        header: None,
        implementation: Some(&parse_program(
            "@lang en;\n#include \"library.eh\"\nfunction main() { display value(1); return 0; }\n",
        )),
        header_dependencies: Vec::new(),
        implementation_dependencies: vec!["local:library".to_string()],
        source_paths: vec!["main.e".to_string()],
        is_root: true,
    };
    let missing_output = analyze_project(
        &[missing.clone(), dependency.clone()],
        Locale::English,
        SemanticOptions::default(),
    );
    assert_has_code(&missing_output, "E-M0005");

    let conflicting = ModuleInput {
        implementation: Some(&mismatched),
        implementation_source_index: Some(1),
        ..missing.clone()
    };
    let conflict_output = analyze_project(
        &[conflicting, dependency.clone()],
        Locale::English,
        SemanticOptions::default(),
    );
    assert_has_code(&conflict_output, "E-M0003");

    let private_header = parse_program("@lang en;\nfunction integer publicValue();\n");
    let private_impl = parse_program(
        "@lang en;\nfunction integer publicValue() { return helper(); }\nfunction integer helper() { return 1; }\n",
    );
    let app = parse_program(
        "@lang en;\n#include \"library.eh\"\nfunction main() { display helper(); return 0; }\n",
    );
    let private_output = analyze_project(
        &[
            ModuleInput {
                id: "local:library".to_string(),
                header_source_index: Some(0),
                implementation_source_index: Some(1),
                header: Some(&private_header),
                implementation: Some(&private_impl),
                header_dependencies: Vec::new(),
                implementation_dependencies: Vec::new(),
                source_paths: vec!["library.eh".to_string(), "library.e".to_string()],
                is_root: false,
            },
            ModuleInput {
                id: "local:main".to_string(),
                header_source_index: None,
                implementation_source_index: Some(2),
                header: None,
                implementation: Some(&app),
                header_dependencies: Vec::new(),
                implementation_dependencies: vec!["local:library".to_string()],
                source_paths: vec!["main.e".to_string()],
                is_root: true,
            },
        ],
        Locale::English,
        SemanticOptions::default(),
    );
    assert_has_code(&private_output, "E-S0002");
}

#[test]
fn project_module_ambiguity_multiple_entries_and_header_restrictions() {
    let header_a = parse_program("@lang en;\nfunction integer value();\n");
    let impl_a = parse_program("@lang en;\nfunction integer value() { return 1; }\n");
    let header_b = parse_program("@lang en;\nfunction integer value();\n");
    let impl_b = parse_program("@lang en;\nfunction integer value() { return 2; }\n");
    let app = parse_program(
        "@lang en;\n#include \"a.eh\"\n#include \"b.eh\"\nfunction main() { display value(); return 0; }\n",
    );
    let ambiguous = analyze_project(
        &[
            ModuleInput {
                id: "local:a".to_string(),
                header_source_index: Some(0),
                implementation_source_index: Some(1),
                header: Some(&header_a),
                implementation: Some(&impl_a),
                header_dependencies: Vec::new(),
                implementation_dependencies: Vec::new(),
                source_paths: vec!["a.eh".to_string(), "a.e".to_string()],
                is_root: false,
            },
            ModuleInput {
                id: "local:b".to_string(),
                header_source_index: Some(2),
                implementation_source_index: Some(3),
                header: Some(&header_b),
                implementation: Some(&impl_b),
                header_dependencies: Vec::new(),
                implementation_dependencies: Vec::new(),
                source_paths: vec!["b.eh".to_string(), "b.e".to_string()],
                is_root: false,
            },
            ModuleInput {
                id: "local:main".to_string(),
                header_source_index: None,
                implementation_source_index: Some(4),
                header: None,
                implementation: Some(&app),
                header_dependencies: Vec::new(),
                implementation_dependencies: vec!["local:a".to_string(), "local:b".to_string()],
                source_paths: vec!["main.e".to_string()],
                is_root: true,
            },
        ],
        Locale::English,
        SemanticOptions::default(),
    );
    assert_has_code(&ambiguous, "E-M0006");

    let main_a = parse_program("@lang en;\nfunction main() { return 0; }\n");
    let main_b = parse_program("@lang fr;\nfonction principal() { returner 0; }\n");
    let multiple = analyze_project(
        &[
            ModuleInput {
                id: "local:a".to_string(),
                header_source_index: None,
                implementation_source_index: Some(0),
                header: None,
                implementation: Some(&main_a),
                header_dependencies: Vec::new(),
                implementation_dependencies: Vec::new(),
                source_paths: vec!["a.e".to_string()],
                is_root: false,
            },
            ModuleInput {
                id: "local:b".to_string(),
                header_source_index: None,
                implementation_source_index: Some(1),
                header: None,
                implementation: Some(&main_b),
                header_dependencies: Vec::new(),
                implementation_dependencies: Vec::new(),
                source_paths: vec!["b.e".to_string()],
                is_root: true,
            },
        ],
        Locale::English,
        SemanticOptions::default(),
    );
    assert_has_code(&multiple, "E-M0007");

    let restricted_header = parse_program(
        "@lang en;\nstruct Hidden { integer value; }\nfunction integer hidden() { return 1; }\n",
    );
    let restricted = analyze_project(
        &[ModuleInput {
            id: "local:header".to_string(),
            header_source_index: Some(0),
            implementation_source_index: None,
            header: Some(&restricted_header),
            implementation: None,
            header_dependencies: Vec::new(),
            implementation_dependencies: Vec::new(),
            source_paths: vec!["header.eh".to_string()],
            is_root: true,
        }],
        Locale::English,
        SemanticOptions::default(),
    );
    assert_has_code(&restricted, "E-M0009");
}

#[test]
fn project_modules_support_mixed_languages_and_missing_dependencies() {
    let french_header = parse_program("@lang fr;\nfonction entier carre(entier nombre);\n");
    let french_impl = parse_program(
        "@lang fr;\n#inclure \"calcul.eh\"\nfonction entier carre(entier nombre) { returner nombre * nombre; }\n",
    );
    let english_app = parse_program(
        "@lang en;\n#include \"calcul.eh\"\nfunction main() { display carre(5); return 0; }\n",
    );
    let mixed = analyze_project(
        &[
            ModuleInput {
                id: "local:calcul".to_string(),
                header_source_index: Some(0),
                implementation_source_index: Some(1),
                header: Some(&french_header),
                implementation: Some(&french_impl),
                header_dependencies: Vec::new(),
                implementation_dependencies: Vec::new(),
                source_paths: vec!["calcul.eh".to_string(), "calcul.e".to_string()],
                is_root: false,
            },
            ModuleInput {
                id: "local:main".to_string(),
                header_source_index: None,
                implementation_source_index: Some(2),
                header: None,
                implementation: Some(&english_app),
                header_dependencies: Vec::new(),
                implementation_dependencies: vec!["local:calcul".to_string()],
                source_paths: vec!["main.e".to_string()],
                is_root: true,
            },
        ],
        Locale::English,
        SemanticOptions::default(),
    );
    assert_clean(&mixed);

    let missing_dependency = analyze_project(
        &[ModuleInput {
            id: "local:main".to_string(),
            header_source_index: None,
            implementation_source_index: Some(0),
            header: None,
            implementation: Some(&english_app),
            header_dependencies: Vec::new(),
            implementation_dependencies: vec!["local:missing".to_string()],
            source_paths: vec!["main.e".to_string()],
            is_root: true,
        }],
        Locale::English,
        SemanticOptions::default(),
    );
    assert_has_code(&missing_dependency, "E-M0002");
}

// --- DO017 Phase A: conservative function effects --------------------------

#[test]
fn transitive_heap_effects_apply_without_pointer_arguments() {
    let output = analyze_source(
        "@lang en;\n\
         #include<memory.eh>\n\
         function integer releaseLater() {\n\
             define Pointer<integer> temporary = MemoryAllocate<integer>(1);\n\
             if (temporary == null) { return 0; }\n\
             MemoryFree(temporary);\n\
             return 0;\n\
         }\n\
         function main() {\n\
             define Pointer<integer> values = MemoryAllocate<integer>(2);\n\
             if (values == null) { return 1; }\n\
             display values[releaseLater()];\n\
             MemoryFree(values);\n\
             return 0;\n\
         }\n",
    );
    assert_has_code(&output, "E-T0063");

    let reallocation = analyze_source(
        "@lang en;\n\
         #include<memory.eh>\n\
         function integer releaseLater() {\n\
             define Pointer<integer> temporary = MemoryAllocate<integer>(1);\n\
             if (temporary == null) { return 0; }\n\
             MemoryFree(temporary);\n\
             return 0;\n\
         }\n\
         function main() {\n\
             define Pointer<integer> values = MemoryAllocate<integer>(2);\n\
             if (values == null) { return 1; }\n\
             values = MemoryReallocate<integer>(values, releaseLater());\n\
             MemoryFree(values);\n\
             return 0;\n\
         }\n",
    );
    assert_has_code(&reallocation, "E-T0064");

    let assignment = analyze_source(
        "@lang en;\n\
         #include<memory.eh>\n\
         function integer releaseLater() {\n\
             define Pointer<integer> temporary = MemoryAllocate<integer>(1);\n\
             if (temporary == null) { return 0; }\n\
             MemoryFree(temporary);\n\
             return 0;\n\
         }\n\
         function main() {\n\
             define Pointer<integer> values = MemoryAllocate<integer>(2);\n\
             if (values == null) { return 1; }\n\
             values[0] = releaseLater();\n\
             MemoryFree(values);\n\
             return 0;\n\
         }\n",
    );
    assert_has_code(&assignment, "E-T0062");
}

#[test]
fn recursive_effects_reach_a_fixed_point() {
    let output = analyze_source(
        "@lang en;\n\
         #include<memory.eh>\n\
         function integer releaseRecursive(Pointer<integer> pointer, integer count) {\n\
             if (count == 0) {\n\
                 MemoryFree(pointer);\n\
                 return 0;\n\
             }\n\
             return releaseRecursive(pointer, count - 1);\n\
         }\n\
         function main() {\n\
             define Pointer<integer> values = MemoryAllocate<integer>(2);\n\
             if (values == null) { return 1; }\n\
             display values[releaseRecursive(values, 1)];\n\
             return 0;\n\
         }\n",
    );
    assert_has_code(&output, "E-T0063");
}

#[test]
fn later_arguments_cannot_invalidate_earlier_pointer_arguments() {
    let output = analyze_source(
        "@lang en;\n\
         #include<memory.eh>\n\
         function integer releaseLater() {\n\
             define Pointer<integer> temporary = MemoryAllocate<integer>(1);\n\
             if (temporary == null) { return 0; }\n\
             MemoryFree(temporary);\n\
             return 0;\n\
         }\n\
         function integer inspect(Pointer<integer> pointer, integer value) {\n\
             return value;\n\
         }\n\
         function main() {\n\
             define Pointer<integer> values = MemoryAllocate<integer>(2);\n\
             if (values == null) { return 1; }\n\
             display inspect(values, releaseLater());\n\
             return 0;\n\
         }\n",
    );
    assert_has_code(&output, "E-T0065");
}

#[test]
fn pure_calls_without_pointer_arguments_remain_accepted() {
    let output = analyze_source(
        "@lang en;\n\
         #include<memory.eh>\n\
         function integer index(integer value) { return value; }\n\
         function main() {\n\
             define Pointer<integer> values = MemoryAllocate<integer>(2);\n\
             if (values == null) { return 1; }\n\
             display values[index(1)];\n\
             MemoryFree(values);\n\
             return 0;\n\
         }\n",
    );
    assert_clean(&output);
}

#[test]
fn cross_module_effects_are_not_assumed_pure() {
    let header = parse_program("@lang en;\nfunction integer releaseLater();\n");
    let implementation = parse_program(
        "@lang en;\n\
         #include<memory.eh>\n\
         function integer releaseLater() {\n\
             define Pointer<integer> temporary = MemoryAllocate<integer>(1);\n\
             if (temporary == null) { return 0; }\n\
             MemoryFree(temporary);\n\
             return 0;\n\
         }\n",
    );
    let main = parse_program(
        "@lang en;\n\
         #include \"effects.eh\"\n\
         #include<memory.eh>\n\
         function main() {\n\
             define Pointer<integer> values = MemoryAllocate<integer>(2);\n\
             if (values == null) { return 1; }\n\
             display values[releaseLater()];\n\
             return 0;\n\
         }\n",
    );
    let output = analyze_project(
        &[
            ModuleInput {
                id: "local:effects".to_string(),
                header_source_index: Some(0),
                implementation_source_index: Some(1),
                header: Some(&header),
                implementation: Some(&implementation),
                header_dependencies: Vec::new(),
                implementation_dependencies: Vec::new(),
                source_paths: vec!["effects.eh".to_string(), "effects.e".to_string()],
                is_root: false,
            },
            ModuleInput {
                id: "local:main".to_string(),
                header_source_index: None,
                implementation_source_index: Some(2),
                header: None,
                implementation: Some(&main),
                header_dependencies: vec!["local:effects".to_string()],
                implementation_dependencies: Vec::new(),
                source_paths: vec!["main.e".to_string()],
                is_root: true,
            },
        ],
        Locale::English,
        SemanticOptions::default(),
    );
    assert_has_code(&output, "E-T0063");
}

#[test]
fn header_declarations_cannot_refer_to_implementation_only_structures() {
    let header = parse_program("@lang en;\nfunction Hidden make();\n");
    let implementation = parse_program(
        "@lang en;\n\
         struct Hidden { integer value; }\n\
         function Hidden make() { return Hidden { value: 1 }; }\n",
    );
    let main = parse_program(
        "@lang en;\n\
         #include \"hidden.eh\"\n\
         function main() { return 0; }\n",
    );
    let output = analyze_project(
        &[
            ModuleInput {
                id: "local:hidden".to_string(),
                header_source_index: Some(0),
                implementation_source_index: Some(1),
                header: Some(&header),
                implementation: Some(&implementation),
                header_dependencies: Vec::new(),
                implementation_dependencies: Vec::new(),
                source_paths: vec!["hidden.eh".to_string(), "hidden.e".to_string()],
                is_root: false,
            },
            ModuleInput {
                id: "local:main".to_string(),
                header_source_index: None,
                implementation_source_index: Some(2),
                header: None,
                implementation: Some(&main),
                header_dependencies: vec!["local:hidden".to_string()],
                implementation_dependencies: Vec::new(),
                source_paths: vec!["main.e".to_string()],
                is_root: true,
            },
        ],
        Locale::English,
        SemanticOptions::default(),
    );
    assert_has_code(&output, "E-T0028");
}

// --- DO017 Phase B: public nominal structures ------------------------------

fn module<'a>(
    id: &str,
    header: Option<&'a ec_ast::Program>,
    implementation: Option<&'a ec_ast::Program>,
    header_dependencies: &[&str],
    implementation_dependencies: &[&str],
    is_root: bool,
) -> ModuleInput<'a> {
    let header_dependencies = header_dependencies
        .iter()
        .map(|dependency| format!("local:{dependency}"))
        .collect();
    let implementation_dependencies = implementation_dependencies
        .iter()
        .map(|dependency| format!("local:{dependency}"))
        .collect();
    ModuleInput {
        id: format!("local:{id}"),
        header_source_index: header.map(|_| 0),
        implementation_source_index: implementation.map(|_| 1),
        header,
        implementation,
        header_dependencies,
        implementation_dependencies,
        source_paths: vec![format!("{id}.eh"), format!("{id}.e")],
        is_root,
    }
}

#[test]
fn public_structures_share_canonical_identity_across_modules() {
    let point_header = parse_program(
        "@lang en;\nstruct Point { integer x; integer y; }\nfunction Point make(integer x, integer y);\n",
    );
    let point_impl = parse_program(
        "@lang en;\nfunction Point make(integer x, integer y) { return Point { x: x, y: y }; }\n",
    );
    let wrapper_header = parse_program(
        "@lang en;\nstruct Wrapper { Point inner; Pointer<Point> link; integer tag; }\nfunction integer total(Wrapper wrapper);\n",
    );
    let wrapper_impl = parse_program(
        "@lang en;\nfunction integer total(Wrapper wrapper) { return wrapper.inner.x + wrapper.inner.y + wrapper.tag; }\n",
    );
    let main = parse_program(
        "@lang en;\nfunction main() {\n define Wrapper wrapper = Wrapper { inner: make(10, 20), link: null, tag: 3 };\n display total(wrapper);\n return 0;\n}\n",
    );
    let output = analyze_project(
        &[
            module(
                "point",
                Some(&point_header),
                Some(&point_impl),
                &[],
                &[],
                false,
            ),
            module(
                "wrapper",
                Some(&wrapper_header),
                Some(&wrapper_impl),
                &["point"],
                &[],
                false,
            ),
            module("main", None, Some(&main), &["wrapper", "point"], &[], true),
        ],
        Locale::English,
        SemanticOptions::default(),
    );
    assert_clean(&output);
    let point_type = output
        .types
        .structure_by_name("Point")
        .and_then(|structure| output.types.structure_type_id(structure.id));
    assert!(point_type.is_some());
}

#[test]
fn same_named_public_structures_remain_distinct_nominals() {
    let b_header = parse_program(
        "@lang en;\nstruct Point { integer x; integer y; }\nfunction Point bmake(integer x, integer y);\n",
    );
    let b_impl = parse_program(
        "@lang en;\nfunction Point bmake(integer x, integer y) { return Point { x: x, y: y }; }\n",
    );
    let c_header = parse_program(
        "@lang en;\nstruct Point { integer x; integer y; }\nfunction integer csum(Point point);\n",
    );
    let c_impl = parse_program(
        "@lang en;\nfunction integer csum(Point point) { return point.x + point.y; }\n",
    );
    let main = parse_program(
        "@lang en;\nfunction main() { define Point point = bmake(1, 2); display csum(point); return 0; }\n",
    );
    let output = analyze_project(
        &[
            module("b", Some(&b_header), Some(&b_impl), &[], &[], false),
            module("c", Some(&c_header), Some(&c_impl), &[], &[], false),
            module("main", None, Some(&main), &["b", "c"], &[], true),
        ],
        Locale::English,
        SemanticOptions::default(),
    );
    assert_has_code(&output, "E-M0006");
    assert_has_code(&output, "E-T0002");
}

#[test]
fn public_header_signatures_require_header_dependencies() {
    let b_header = parse_program(
        "@lang en;\nstruct Point { integer x; integer y; }\nfunction Point make(integer x, integer y);\n",
    );
    let b_impl = parse_program(
        "@lang en;\nfunction Point make(integer x, integer y) { return Point { x: x, y: y }; }\n",
    );
    let a_header = parse_program("@lang en;\nfunction integer total(Point point);\n");
    let a_impl = parse_program(
        "@lang en;\nfunction integer total(Point point) { return point.x + point.y; }\n",
    );
    let main = parse_program("@lang en;\nfunction main() { return 0; }\n");
    let output = analyze_project(
        &[
            module("b", Some(&b_header), Some(&b_impl), &[], &[], false),
            module("a", Some(&a_header), Some(&a_impl), &[], &["b"], false),
            module("main", None, Some(&main), &["a"], &[], true),
        ],
        Locale::English,
        SemanticOptions::default(),
    );
    assert_has_code(&output, "E-M0024");
}

#[test]
fn private_implementation_structures_are_not_imported() {
    let library_header = parse_program("@lang en;\nfunction integer publicValue();\n");
    let library_impl = parse_program(
        "@lang en;\nstruct Hidden { integer value; }\nfunction integer publicValue() { return 1; }\n",
    );
    let main = parse_program("@lang en;\nfunction main() { define Hidden hidden; return 0; }\n");
    let output = analyze_project(
        &[
            module(
                "library",
                Some(&library_header),
                Some(&library_impl),
                &[],
                &[],
                false,
            ),
            module("main", None, Some(&main), &["library"], &[], true),
        ],
        Locale::English,
        SemanticOptions::default(),
    );
    assert_has_code(&output, "E-T0028");
}

#[test]
fn header_and_implementation_cannot_redeclare_the_same_structure() {
    let header = parse_program(
        "@lang en;\nstruct Point { integer x; integer y; }\nfunction Point make();\n",
    );
    let implementation = parse_program(
        "@lang en;\nstruct Point { integer x; integer y; }\nfunction Point make() { return Point { x: 1, y: 2 }; }\n",
    );
    let output = analyze_project(
        &[module(
            "point",
            Some(&header),
            Some(&implementation),
            &[],
            &[],
            true,
        )],
        Locale::English,
        SemanticOptions::default(),
    );
    assert_has_code(&output, "E-T0029");
}

#[test]
fn diamond_public_structure_imports_share_one_identity() {
    let base_header = parse_program(
        "@lang en;\nstruct Point { integer x; integer y; }\nfunction Point make(integer x, integer y);\n",
    );
    let base_impl = parse_program(
        "@lang en;\nfunction Point make(integer x, integer y) { return Point { x: x, y: y }; }\n",
    );
    let a_header =
        parse_program("@lang en;\n#include \"base.eh\"\nfunction integer ax(Point point);\n");
    let a_impl = parse_program("@lang en;\nfunction integer ax(Point point) { return point.x; }\n");
    let b_header =
        parse_program("@lang en;\n#include \"base.eh\"\nfunction integer bx(Point point);\n");
    let b_impl = parse_program("@lang en;\nfunction integer bx(Point point) { return point.y; }\n");
    let main = parse_program(
        "@lang en;\nfunction main() { define Point point = make(3, 4); display ax(point) + bx(point); return 0; }\n",
    );
    let output = analyze_project(
        &[
            module(
                "base",
                Some(&base_header),
                Some(&base_impl),
                &[],
                &[],
                false,
            ),
            module("a", Some(&a_header), Some(&a_impl), &["base"], &[], false),
            module("b", Some(&b_header), Some(&b_impl), &["base"], &[], false),
            module("main", None, Some(&main), &["a", "b", "base"], &[], true),
        ],
        Locale::English,
        SemanticOptions::default(),
    );
    assert_clean(&output);
}

#[test]
fn mixed_language_public_structures_keep_user_names() {
    let header = parse_program(
        "@lang fr;\nstructure Point { entier x; entier y; }\nfonction Point creerPoint(entier x, entier y);\nfonction entier sommePoint(Point point);\n",
    );
    let implementation = parse_program(
        "@lang fr;\nfonction Point creerPoint(entier x, entier y) { returner Point { x: x, y: y }; }\nfonction entier sommePoint(Point point) { returner point.x + point.y; }\n",
    );
    let main = parse_program(
        "@lang en;\nfunction main() { define Point point = creerPoint(10, 20); display sommePoint(point); return 0; }\n",
    );
    let output = analyze_project(
        &[
            module(
                "point",
                Some(&header),
                Some(&implementation),
                &[],
                &[],
                false,
            ),
            module("main", None, Some(&main), &["point"], &[], true),
        ],
        Locale::English,
        SemanticOptions::default(),
    );
    assert_clean(&output);
}

// --- DO017 Phase C: dynamic arrays -----------------------------------------

#[test]
fn dynamic_array_program_has_restricted_typed_hir() {
    let output = analyze_source(
        "@lang en;\n\
         #include<collection.eh>\n\
         function main() {\n\
             define DynamicArray<integer> values = ArrayCreate<integer>(0);\n\
             if (not ArrayAppend(PointerAddress(values), 10)) { return 1; }\n\
             display ArrayLength(values);\n\
             display ArrayCapacity(values);\n\
             values[0] = 20;\n\
             display values[0];\n\
             if (not ArrayResize(PointerAddress(values), 3, 7)) { return 2; }\n\
             ArrayFree(PointerAddress(values));\n\
             return 0;\n\
         }\n",
    );
    assert_clean(&output);
    let function = find_function(&output, "main").expect("main");
    let define = find_define(&function.body, "values").expect("values definition");
    assert_eq!(
        output.types.kind(define.ty),
        Some(TypeKind::DynamicArray(
            output.types.primitive(Primitive::Integer)
        ))
    );
    assert!(output
        .program
        .modules
        .iter()
        .any(|module| module.canonical == crate::collection::COLLECTION_MODULE_CANONICAL));
}

#[test]
fn dynamic_array_requires_an_explicit_collection_import() {
    let missing_type = analyze_source(
        "@lang en;\nfunction main() { define DynamicArray<integer> a = ArrayCreate<integer>(0); return 0; }\n",
    );
    assert_has_code(&missing_type, "E-T0066");

    let missing_operation = analyze_source(
        "@lang en;\nfunction main() { define integer a = ArrayLength(1); return 0; }\n",
    );
    assert_has_code(&missing_operation, "E-T0066");
}

#[test]
fn dynamic_array_rejects_generic_non_collection_types() {
    let output = analyze_source(
        "@lang en;\nfunction main() { define Box<integer> value = null; return 0; }\n",
    );
    assert_has_code(&output, "E-T0067");
}

#[test]
fn dynamic_array_rejects_nonzero_initial_capacity() {
    let constant = analyze_source(
        "@lang en;\n#include<collection.eh>\nfunction main() { define DynamicArray<integer> a = ArrayCreate<integer>(4); return 0; }\n",
    );
    assert_has_code(&constant, "E-T0071");

    let variable = analyze_source(
        "@lang en;\n#include<collection.eh>\nfunction main() { define integer count = 0; define DynamicArray<integer> a = ArrayCreate<integer>(count); return 0; }\n",
    );
    assert_has_code(&variable, "E-T0071");
}

#[test]
fn dynamic_array_rejects_descriptor_copies_and_by_value_signatures() {
    let copy = analyze_source(
        "@lang en;\n#include<collection.eh>\nfunction main() { define DynamicArray<integer> a = ArrayCreate<integer>(0); define DynamicArray<integer> b = a; return 0; }\n",
    );
    assert_has_code(&copy, "E-T0068");

    let assignment = analyze_source(
        "@lang en;\n#include<collection.eh>\nfunction main() { define DynamicArray<integer> a = ArrayCreate<integer>(0); define DynamicArray<integer> b = ArrayCreate<integer>(0); b = a; return 0; }\n",
    );
    assert_has_code(&assignment, "E-T0068");

    let parameter = analyze_source(
        "@lang en;\n#include<collection.eh>\nfunction integer size(DynamicArray<integer> values) { return 0; }\nfunction main() { return 0; }\n",
    );
    assert_has_code(&parameter, "E-T0069");

    let returns = analyze_source(
        "@lang en;\n#include<collection.eh>\nfunction DynamicArray<integer> make() { return ArrayCreate<integer>(0); }\nfunction main() { return 0; }\n",
    );
    assert_has_code(&returns, "E-T0069");

    let field = analyze_source(
        "@lang en;\n#include<collection.eh>\nstruct Holder { DynamicArray<integer> values; }\nfunction main() { return 0; }\n",
    );
    assert_has_code(&field, "E-T0069");

    let fixed = analyze_source(
        "@lang en;\n#include<collection.eh>\nfunction main() { define DynamicArray<integer> values[2]; return 0; }\n",
    );
    assert_has_code(&fixed, "E-T0069");

    let indirect = analyze_source(
        "@lang en;\n#include<collection.eh>\nfunction main() { define DynamicArray<integer> a = ArrayCreate<integer>(0); define DynamicArray<integer> b = ArrayCreate<integer>(0); define Pointer<DynamicArray<integer>> p = PointerAddress(a); PointerValue(p) = b; return 0; }\n",
    );
    assert_has_code(&indirect, "E-T0068");
}

#[test]
fn dynamic_array_rejects_unsafe_element_types_and_element_addresses() {
    let pointer_element = analyze_source(
        "@lang en;\n#include<collection.eh>\n#include<memory.eh>\nfunction main() { define DynamicArray<Pointer<integer>> a = ArrayCreate<Pointer<integer>>(0); return 0; }\n",
    );
    assert_has_code(&pointer_element, "E-T0072");

    let pointer_struct = analyze_source(
        "@lang en;\n#include<collection.eh>\nstruct Node { Pointer<integer> next; }\nfunction main() { define DynamicArray<Node> a = ArrayCreate<Node>(0); return 0; }\n",
    );
    assert_has_code(&pointer_struct, "E-T0072");

    let address = analyze_source(
        "@lang en;\n#include<collection.eh>\nfunction main() { define DynamicArray<integer> a = ArrayCreate<integer>(0); if (not ArrayAppend(PointerAddress(a), 1)) { return 1; } define Pointer<integer> p = PointerAddress(a[0]); return 0; }\n",
    );
    assert_has_code(&address, "E-T0073");
}

#[test]
fn dynamic_array_operations_require_mutable_descriptor_access() {
    let append = analyze_source(
        "@lang en;\n#include<collection.eh>\nfunction main() { define DynamicArray<integer> a = ArrayCreate<integer>(0); if (not ArrayAppend(a, 1)) { return 1; } return 0; }\n",
    );
    assert_has_code(&append, "E-T0070");

    let length = analyze_source(
        "@lang en;\n#include<collection.eh>\nfunction main() { display ArrayLength(ArrayCreate<integer>(0)); return 0; }\n",
    );
    assert_has_code(&length, "E-T0070");

    let negative = analyze_source(
        "@lang en;\n#include<collection.eh>\nfunction main() { define DynamicArray<integer> a = ArrayCreate<integer>(0); if (not ArrayResize(PointerAddress(a), -1, 0)) { return 1; } return 0; }\n",
    );
    assert_has_code(&negative, "E-T0070");
}

#[test]
fn dynamic_arrays_support_supported_struct_and_string_elements() {
    let output = analyze_source(
        "@lang en;\n\
         #include<collection.eh>\n\
         struct Pair { integer left; integer right; }\n\
         function main() {\n\
             define DynamicArray<string> words = ArrayCreate<string>(0);\n\
             if (not ArrayAppend(PointerAddress(words), \"hello\")) { return 1; }\n\
             ArrayFree(PointerAddress(words));\n\
             define DynamicArray<Pair> pairs = ArrayCreate<Pair>(0);\n\
             if (not ArrayAppend(PointerAddress(pairs), Pair { left: 1, right: 2 })) { return 2; }\n\
             display pairs[0].left;\n\
             ArrayFree(PointerAddress(pairs));\n\
             return 0;\n\
         }\n",
    );
    assert_clean(&output);
}

#[test]
fn dynamic_array_descriptor_pointers_cross_module_boundaries() {
    let header = parse_program(
        "@lang en;\n#include<collection.eh>\nfunction boolean addValue(Pointer<DynamicArray<integer>> values, integer value);\n",
    );
    let implementation = parse_program(
        "@lang en;\n#include<collection.eh>\nfunction boolean addValue(Pointer<DynamicArray<integer>> values, integer value) { return ArrayAppend(values, value); }\n",
    );
    let main = parse_program(
        "@lang en;\n#include \"lib.eh\"\n#include<collection.eh>\nfunction main() {\n define DynamicArray<integer> values = ArrayCreate<integer>(0);\n if (not addValue(PointerAddress(values), 10)) { return 1; }\n display ArrayLength(values);\n ArrayFree(PointerAddress(values));\n return 0;\n}\n",
    );
    let output = analyze_project(
        &[
            module("lib", Some(&header), Some(&implementation), &[], &[], false),
            module("main", None, Some(&main), &["lib"], &[], true),
        ],
        Locale::English,
        SemanticOptions::default(),
    );
    assert_clean(&output);
}

#[test]
fn dynamic_array_mixed_language_types_share_canonical_identity() {
    let header = parse_program(
        "@lang fr;\n#inclure<collection.eh>\nfonction booleen ajouter(Pointeur<TableauDynamique<entier>> valeurs, entier valeur);\n",
    );
    let implementation = parse_program(
        "@lang fr;\n#inclure<collection.eh>\nfonction booleen ajouter(Pointeur<TableauDynamique<entier>> valeurs, entier valeur) { returner TableauAjouter(valeurs, valeur); }\n",
    );
    let main = parse_program(
        "@lang en;\n#include \"lib.eh\"\n#include<collection.eh>\nfunction main() {\n define DynamicArray<integer> values = ArrayCreate<integer>(0);\n if (not ajouter(PointerAddress(values), 10)) { return 1; }\n display values[0];\n ArrayFree(PointerAddress(values));\n return 0;\n}\n",
    );
    let output = analyze_project(
        &[
            module("lib", Some(&header), Some(&implementation), &[], &[], false),
            module("main", None, Some(&main), &["lib"], &[], true),
        ],
        Locale::English,
        SemanticOptions::default(),
    );
    assert_clean(&output);
}

// --- DO017 Phase D: extended memory operations -----------------------------

#[test]
fn extended_memory_operations_type_check_and_lower() {
    let output = analyze_source(
        "@lang en;\n\
         #include<memory.eh>\n\
         function main() {\n\
             define Pointer<integer> source = MemoryAllocate<integer>(4);\n\
             if (source == null) { return 1; }\n\
             define Pointer<integer> destination = MemoryAllocate<integer>(4);\n\
             if (destination == null) { MemoryFree(source); return 1; }\n\
             MemoryFill(source, 0, 4, 5);\n\
             source[1] = 10;\n\
             MemoryCopy(destination, 0, source, 0, 4);\n\
             MemoryMove(destination, 1, destination, 0, 3);\n\
             display MemorySize(destination);\n\
             MemoryFree(destination);\n\
             MemoryFree(source);\n\
             return 0;\n\
         }\n",
    );
    assert_clean(&output);
    let main = find_function(&output, "main").expect("main");
    assert!(main.body.statements.iter().any(|statement| matches!(
        statement,
        HirStmt::Expression(HirExpr {
            kind: HirExprKind::MemoryCopy { .. },
            ..
        })
    )));
    assert!(main.body.statements.iter().any(|statement| matches!(
        statement,
        HirStmt::Expression(HirExpr {
            kind: HirExprKind::MemoryMove { .. },
            ..
        })
    )));
}

#[test]
fn extended_memory_operations_reject_invalid_pointer_and_range_shapes() {
    let mismatch = analyze_source(
        "@lang en;\n#include<memory.eh>\nfunction main() { define Pointer<integer> a = MemoryAllocate<integer>(1); define Pointer<long> b = MemoryAllocate<long>(1); if (a == null || b == null) { return 1; } MemoryCopy(a, 0, b, 0, 1); return 0; }\n",
    );
    assert_has_code(&mismatch, "E-T0074");

    let negative = analyze_source(
        "@lang en;\n#include<memory.eh>\nfunction main() { define Pointer<integer> a = MemoryAllocate<integer>(1); if (a == null) { return 1; } MemoryFill(a, -1, 1, 0); return 0; }\n",
    );
    assert_has_code(&negative, "E-T0074");

    let null_size = analyze_source(
        "@lang en;\n#include<memory.eh>\nfunction main() { display MemorySize(null); return 0; }\n",
    );
    assert_has_code(&null_size, "E-T0074");

    let pointer_struct = analyze_source(
        "@lang en;\n#include<memory.eh>\nstruct Node { Pointer<integer> next; }\nfunction main() { define Pointer<Node> a = MemoryAllocate<Node>(1); if (a == null) { return 1; } define Node value = Node { next: null }; MemoryFill(a, 0, 1, value); return 0; }\n",
    );
    assert_has_code(&pointer_struct, "E-T0074");
}

#[test]
fn extended_memory_supports_strings_and_pointer_free_structures() {
    let output = analyze_source(
        "@lang en;\n\
         #include<memory.eh>\n\
         struct Pair { integer left; integer right; }\n\
         function main() {\n\
             define Pointer<string> words = MemoryAllocate<string>(2);\n\
             if (words == null) { return 1; }\n\
             MemoryFill(words, 0, 2, \"hello\");\n\
             display words[0];\n\
             MemoryFree(words);\n\
             define Pointer<Pair> pairs = MemoryAllocate<Pair>(2);\n\
             if (pairs == null) { return 2; }\n\
             define Pair value = Pair { left: 1, right: 2 };\n\
             MemoryFill(pairs, 0, 2, value);\n\
             display pairs[1].left + pairs[1].right;\n\
             MemoryFree(pairs);\n\
             return 0;\n\
         }\n",
    );
    assert_clean(&output);
}

#[test]
fn extended_memory_names_are_not_global_keywords() {
    let source = ec_lexer::lex_str(
        "@lang en;\nfunction integer MemorySize(integer value) { return value; }\n",
    );
    assert!(
        source.tokens.iter().any(
            |token| matches!(&token.kind, ec_lexer::TokenKind::Identifier)
                && token.span.end - token.span.start == "MemorySize".len()
        ),
        "MemorySize must remain an ordinary identifier"
    );
}

// --- DO018 Phase A: collection lifetime and logical-range effects ----------

#[test]
fn indexed_collection_assignment_rejects_descriptor_mutating_rhs() {
    let shrink = analyze_source(
        "@lang en;\n\
         #include<collection.eh>\n\
         function integer shrinkAndReturn(Pointer<DynamicArray<integer>> values) {\n\
             if (not ArrayResize(values, 0, 0)) { return 0; }\n\
             return 7;\n\
         }\n\
         function main() {\n\
             define DynamicArray<integer> numbers = ArrayCreate<integer>(0);\n\
             if (not ArrayAppend(PointerAddress(numbers), 1)) { return 1; }\n\
             numbers[0] = shrinkAndReturn(PointerAddress(numbers));\n\
             return 0;\n\
         }\n",
    );
    assert_has_code(&shrink, "E-T0075");

    let recursive = analyze_source(
        "@lang en;\n\
         #include<collection.eh>\n\
         function integer recursiveShrink(Pointer<DynamicArray<integer>> values, integer count) {\n\
             if (count == 0) {\n\
                 if (not ArrayResize(values, 0, 0)) { return 0; }\n\
                 return 7;\n\
             }\n\
             return recursiveShrink(values, count - 1);\n\
         }\n\
         function main() {\n\
             define DynamicArray<integer> numbers = ArrayCreate<integer>(0);\n\
             if (not ArrayAppend(PointerAddress(numbers), 1)) { return 1; }\n\
             numbers[0] = recursiveShrink(PointerAddress(numbers), 1);\n\
             return 0;\n\
         }\n",
    );
    assert_has_code(&recursive, "E-T0075");

    let pure = analyze_source(
        "@lang en;\n\
         #include<collection.eh>\n\
         function integer pureValue(integer value) { return value; }\n\
         function main() {\n\
             define DynamicArray<integer> numbers = ArrayCreate<integer>(0);\n\
             if (not ArrayAppend(PointerAddress(numbers), 1)) { return 1; }\n\
             numbers[0] = pureValue(5);\n\
             return 0;\n\
         }\n",
    );
    assert_clean(&pure);
}

#[test]
fn cross_module_collection_effects_reach_indexed_assignment() {
    let header = parse_program(
        "@lang en;\n#include<collection.eh>\nfunction integer shrinkAndReturn(Pointer<DynamicArray<integer>> values);\n",
    );
    let implementation = parse_program(
        "@lang en;\n#include<collection.eh>\nfunction integer shrinkAndReturn(Pointer<DynamicArray<integer>> values) {\n if (not ArrayResize(values, 0, 0)) { return 0; }\n return 7;\n}\n",
    );
    let main = parse_program(
        "@lang en;\n#include \"lib.eh\"\n#include<collection.eh>\nfunction main() {\n define DynamicArray<integer> numbers = ArrayCreate<integer>(0);\n if (not ArrayAppend(PointerAddress(numbers), 1)) { return 1; }\n numbers[0] = shrinkAndReturn(PointerAddress(numbers));\n return 0;\n}\n",
    );
    let output = analyze_project(
        &[
            module("lib", Some(&header), Some(&implementation), &[], &[], false),
            module("main", None, Some(&main), &["lib"], &[], true),
        ],
        Locale::English,
        SemanticOptions::default(),
    );
    assert_has_code(&output, "E-T0075");
}

#[test]
fn descriptor_pointers_cannot_escape_through_returns_fields_or_indirection() {
    let returned = analyze_source(
        "@lang en;\n#include<collection.eh>\nfunction Pointer<DynamicArray<integer>> leak(Pointer<DynamicArray<integer>> values) { return values; }\nfunction main() { return 0; }\n",
    );
    assert_has_code(&returned, "E-T0069");

    let field = analyze_source(
        "@lang en;\n#include<collection.eh>\nstruct Holder { Pointer<DynamicArray<integer>> values; }\nfunction main() { return 0; }\n",
    );
    assert_has_code(&field, "E-T0069");

    let indirect = analyze_source(
        "@lang en;\n#include<collection.eh>\nfunction main() { define Pointer<Pointer<DynamicArray<integer>>> pointer; return 0; }\n",
    );
    assert_has_code(&indirect, "E-T0069");

    let fixed = analyze_source(
        "@lang en;\n#include<collection.eh>\nfunction main() { define Pointer<DynamicArray<integer>> pointers[2]; return 0; }\n",
    );
    assert_has_code(&indirect, "E-T0069");
    assert_has_code(&fixed, "E-T0069");
}

// --- DO018 Phase B: stabilized contract matrix ----------------------------

#[test]
fn collection_operations_are_language_mode_and_import_scoped() {
    let english_in_french = analyze_source(
        "@lang fr;\n#inclure<collection.eh>\nfonction principal() { definir TableauDynamique<entier> a = TableauCreer<entier>(0); TableauLiberer(PointeurAdresse(a)); returner ArrayLength(a); }\n",
    );
    assert_has_code(&english_in_french, "E-S0002");

    let french_in_english = analyze_source(
        "@lang en;\n#include<collection.eh>\nfunction main() { define DynamicArray<integer> a = ArrayCreate<integer>(0); ArrayFree(PointerAddress(a)); return TableauTaille(a); }\n",
    );
    assert_has_code(&french_in_english, "E-S0002");

    let missing_collection = analyze_source(
        "@lang en;\nfunction main() { define DynamicArray<integer> a = ArrayCreate<integer>(0); return 0; }\n",
    );
    assert_has_code(&missing_collection, "E-T0066");

    let missing_memory = analyze_source(
        "@lang en;\nfunction main() { define Pointer<integer> a = MemoryAllocate<integer>(1); return 0; }\n",
    );
    assert_has_code(&missing_memory, "E-S0002");
}

#[test]
fn collection_arity_and_argument_types_are_stable() {
    let cases = [
        (
            "@lang en;\n#include<collection.eh>\nfunction main() { define DynamicArray<integer> a = ArrayCreate<integer>(); return 0; }\n",
            "E-T0070",
        ),
        (
            "@lang en;\n#include<collection.eh>\nfunction main() { define DynamicArray<integer> a = ArrayCreate<integer>(0); if (not ArrayAppend(PointerAddress(a))) { return 1; } return 0; }\n",
            "E-T0070",
        ),
        (
            "@lang en;\n#include<collection.eh>\nfunction main() { define DynamicArray<integer> a = ArrayCreate<integer>(0); display ArrayLength(a, a); return 0; }\n",
            "E-T0070",
        ),
        (
            "@lang en;\n#include<collection.eh>\nfunction main() { define DynamicArray<integer> a = ArrayCreate<integer>(0); if (not ArrayResize(PointerAddress(a), 2)) { return 1; } return 0; }\n",
            "E-T0070",
        ),
        (
            "@lang en;\n#include<collection.eh>\nfunction main() { define DynamicArray<integer> a = ArrayCreate<integer>(0); ArrayFree(PointerAddress(a), a); return 0; }\n",
            "E-T0070",
        ),
        (
            "@lang en;\n#include<collection.eh>\nfunction main() { define DynamicArray<integer> a = ArrayCreate<integer>(0); if (not ArrayAppend(PointerAddress(a), \"text\")) { return 1; } return 0; }\n",
            "E-T0002",
        ),
    ];
    for (source, code) in cases {
        let output = analyze_source(source);
        assert_has_code(&output, code);
    }
}

#[test]
fn extended_memory_arity_null_and_type_contracts_are_stable() {
    let arity = analyze_source(
        "@lang en;\n#include<memory.eh>\nfunction main() { define Pointer<integer> a = MemoryAllocate<integer>(1); if (a == null) { return 1; } MemoryCopy(a, 0, a, 0); return 0; }\n",
    );
    assert_has_code(&arity, "E-T0005");

    let null_size = analyze_source(
        "@lang en;\n#include<memory.eh>\nfunction main() { display MemorySize(null); return 0; }\n",
    );
    assert_has_code(&null_size, "E-T0074");

    let null_copy = analyze_source(
        "@lang en;\n#include<memory.eh>\nfunction main() { define Pointer<integer> a = MemoryAllocate<integer>(1); if (a == null) { return 1; } MemoryCopy(a, 0, null, 0, 0); return 0; }\n",
    );
    assert_has_code(&null_copy, "E-T0047");

    let wrong_fill = analyze_source(
        "@lang en;\n#include<memory.eh>\nfunction main() { define Pointer<integer> a = MemoryAllocate<integer>(1); if (a == null) { return 1; } MemoryFill(a, 0, 1, \"text\"); return 0; }\n",
    );
    assert_has_code(&wrong_fill, "E-T0002");

    let wrong_size = analyze_source(
        "@lang en;\n#include<memory.eh>\nfunction main() { display MemorySize(1); return 0; }\n",
    );
    assert_has_code(&wrong_size, "E-T0074");
}

// --- DO018 Phase C: unified ELib metadata --------------------------------

fn metadata_source(relative: &str) -> String {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(relative);
    std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("read {path:?}: {error}"))
        .replace("\r\n", "\n")
}

#[test]
fn authoritative_elib_metadata_validates_and_matches_generated_contracts() {
    let memory =
        crate::elib_metadata::parse_module(&metadata_source("../../elib/memory/module.toml"))
            .expect("memory metadata");
    let collection =
        crate::elib_metadata::parse_module(&metadata_source("../../elib/collection/module.toml"))
            .expect("collection metadata");
    let file = crate::elib_metadata::parse_module(&metadata_source("../../elib/file/module.toml"))
        .expect("file metadata");
    let string =
        crate::elib_metadata::parse_module(&metadata_source("../../elib/string/module.toml"))
            .expect("string metadata");
    let input =
        crate::elib_metadata::parse_module(&metadata_source("../../elib/input/module.toml"))
            .expect("input metadata");
    let math = crate::elib_metadata::parse_module(&metadata_source("../../elib/math/module.toml"))
        .expect("math metadata");
    assert_eq!(file.exports.len(), 9);
    assert_eq!(string.exports.len(), 8);
    assert_eq!(input.exports.len(), 1);
    assert_eq!(math.exports.len(), 21);
    crate::elib_metadata::validate_modules(&[
        memory.clone(),
        collection.clone(),
        file.clone(),
        string.clone(),
        input.clone(),
        math.clone(),
    ])
    .expect("module registry");

    assert_eq!(crate::ELIB_MODULES.len(), 6);
    assert_eq!(crate::ELIB_EXPORTS.len(), 52);
    assert_eq!(memory.exports.len(), 7);
    assert_eq!(collection.exports.len(), 6);
    assert_eq!(input.canonical, "elib.input");
    assert_eq!(
        crate::collection::COLLECTION_MODULE_CANONICAL,
        collection.canonical
    );
    assert_eq!(crate::memory::MEMORY_MODULE_CANONICAL, memory.canonical);
    for export in &collection.exports {
        assert!(crate::ELIB_EXPORTS.iter().any(|generated| {
            generated.canonical == export.canonical
                && generated.french == export.french
                && generated.english == export.english
                && generated.implemented
                && generated.runtime == export.runtime.as_slice()
        }));
    }
    for export in &file.exports {
        assert!(crate::ELIB_EXPORTS.iter().any(|generated| {
            generated.canonical == export.canonical
                && generated.french == export.french
                && generated.english == export.english
                && generated.implemented
                && generated.runtime == export.runtime.as_slice()
        }));
    }
    for export in &string.exports {
        assert!(crate::ELIB_EXPORTS.iter().any(|generated| {
            generated.canonical == export.canonical
                && generated.french == export.french
                && generated.english == export.english
                && generated.implemented
                && generated.runtime == export.runtime.as_slice()
        }));
    }
    for export in &input.exports {
        assert!(crate::ELIB_EXPORTS.iter().any(|generated| {
            generated.canonical == export.canonical
                && generated.french == export.french
                && generated.english == export.english
                && generated.implemented
                && generated.runtime == export.runtime.as_slice()
        }));
    }
    for export in &math.exports {
        assert!(crate::ELIB_EXPORTS.iter().any(|generated| {
            generated.canonical == export.canonical
                && generated.french == export.french
                && generated.english == export.english
                && generated.implemented
                && generated.runtime == export.runtime.as_slice()
        }));
    }
    for (name, _) in crate::memory_exports(ec_lexer::LanguageMode::English) {
        assert!(crate::ELIB_EXPORTS
            .iter()
            .any(|generated| generated.english == name));
    }
    for language in [Locale::French, Locale::English] {
        for operation in crate::collection::COLLECTION_OPERATIONS {
            assert!(!operation
                .spelling(match language {
                    Locale::French => ec_lexer::LanguageMode::French,
                    Locale::English => ec_lexer::LanguageMode::English,
                })
                .is_empty());
        }
    }
    assert_eq!(
        crate::resolve_standard_module("memory.eh").map(|module| module.canonical()),
        Some("elib.memory")
    );
    assert_eq!(
        crate::resolve_standard_module("collection.eh").map(|module| module.canonical()),
        Some("elib.collection")
    );
    assert_eq!(
        crate::resolve_standard_module("file.eh").map(|module| module.canonical()),
        Some("elib.file")
    );
    assert_eq!(
        crate::resolve_standard_module("string.eh").map(|module| module.canonical()),
        Some("elib.string")
    );
    assert_eq!(
        crate::resolve_standard_module("texte.eh").map(|module| module.canonical()),
        Some("elib.string")
    );
    assert_eq!(
        crate::resolve_standard_module("input.eh").map(|module| module.canonical()),
        Some("elib.input")
    );
    assert_eq!(
        crate::resolve_standard_module("saisie.eh").map(|module| module.canonical()),
        Some("elib.input")
    );
    assert_eq!(
        crate::resolve_standard_module("math.eh").map(|module| module.canonical()),
        Some("elib.math")
    );
    assert_eq!(
        crate::resolve_standard_module("maths.eh").map(|module| module.canonical()),
        Some("elib.math")
    );
}

#[test]
fn malformed_elib_metadata_is_rejected() {
    let valid = metadata_source("../../elib/memory/module.toml");
    let cases = [
        (valid.replace("schema = 2", "schema = 99"), "schema"),
        (valid.replace("english = \"MemoryAllocate\"", ""), "English"),
        (
            valid.replace(
                "canonical = \"elib.memory.allocate\"",
                "canonical = \"wrong\"",
            ),
            "belong",
        ),
        (
            valid.replace("status = \"implemented\"", "status = \"maybe\""),
            "status",
        ),
        (
            valid.replace("kind = \"specialized-native\"", "kind = \"magic\""),
            "kind",
        ),
        (
            valid.replace("category = \"allocation\"", "category = \"magic\""),
            "category",
        ),
        (
            valid.replace(
                "implementation = \"compiler-runtime\"",
                "implementation = \"magic\"",
            ),
            "implementation",
        ),
        (
            valid.replace("runtime = [\"memory\"]", "runtime = [\"magic\"]"),
            "runtime",
        ),
        (format!("{valid}\nunknown = 1\n"), ""),
        (
            valid.replace("return_contract = \"Pointer<T>\"", ""),
            "return_contract",
        ),
        (
            valid.replace(
                "french = \"MemoireReallouer\"",
                "french = \"MemoireAllouer\"",
            ),
            "duplicate French",
        ),
    ];
    for (index, (source, expected)) in cases.into_iter().enumerate() {
        let error = crate::elib_metadata::parse_module(&source)
            .expect_err(&format!("malformed metadata case {index} must fail"));
        if !expected.is_empty() {
            assert!(
                error.to_lowercase().contains(&expected.to_lowercase()),
                "case {index}: expected `{expected}`, got `{error}`"
            );
        }
    }

    let memory =
        crate::elib_metadata::parse_module(&metadata_source("../../elib/memory/module.toml"))
            .expect("memory metadata");
    let collection =
        crate::elib_metadata::parse_module(&metadata_source("../../elib/collection/module.toml"))
            .expect("collection metadata");
    let duplicate = memory.clone();
    let error = crate::elib_metadata::validate_modules(&[memory.clone(), duplicate])
        .expect_err("duplicate module canonical must fail");
    assert!(error.contains("duplicate module canonical"), "{error}");

    let mut duplicate_export = collection.clone();
    duplicate_export.exports[1].canonical = duplicate_export.exports[0].canonical.clone();
    let error = crate::elib_metadata::validate_module(&duplicate_export)
        .expect_err("duplicate export canonical must fail");
    assert!(error.contains("duplicate export canonical"), "{error}");

    let mut conflict = collection.clone();
    conflict.french_header = memory.french_header.clone();
    let error = crate::elib_metadata::validate_modules(&[memory.clone(), conflict])
        .expect_err("conflicting header alias must fail");
    assert!(error.contains("conflicting module header"), "{error}");

    let missing_kind = crate::elib_metadata::parse_module(
        &metadata_source("../../elib/memory/module.toml")
            .replace("kind = \"specialized-native\"\n", ""),
    )
    .expect_err("missing kind must fail");
    assert!(missing_kind.contains("kind"), "{missing_kind}");

    let malformed_number = crate::elib_metadata::parse_module(
        &metadata_source("../../elib/memory/module.toml")
            .replace("type_arguments = 1", "type_arguments = nope"),
    )
    .expect_err("malformed integer must fail");
    assert!(malformed_number.contains("integer"), "{malformed_number}");
}

#[test]
fn duplicate_metadata_fields_are_rejected_even_when_values_match() {
    let valid = metadata_source("../../elib/memory/module.toml");
    let fields = [
        "operation = \"allocate\"",
        "canonical = \"elib.memory.allocate\"",
        "french = \"MemoireAllouer\"",
        "english = \"MemoryAllocate\"",
        "category = \"allocation\"",
        "implementation = \"compiler-runtime\"",
        "type_arguments = 1",
        "value_arguments = 1",
        "arguments = [\"long\"]",
        "return_contract = \"Pointer<T>\"",
        "status = \"implemented\"",
        "runtime = [\"memory\"]",
    ];
    for field in fields {
        let duplicated = valid.replacen(field, &format!("{field}\n{field}"), 1);
        let error = crate::elib_metadata::parse_module(&duplicated)
            .expect_err(&format!("duplicate must fail: {field}"));
        assert!(error.contains("duplicate export key"), "{field}: {error}");
    }

    let whitespace = valid.replacen(
        "operation = \"allocate\"",
        "operation = \"allocate\"\noperation    = \"allocate\"",
        1,
    );
    assert!(crate::elib_metadata::parse_module(&whitespace)
        .expect_err("whitespace duplicate")
        .contains("duplicate export key"));

    let zero = valid.replacen(
        "type_arguments = 0",
        "type_arguments = 0\ntype_arguments = 0",
        1,
    );
    assert!(crate::elib_metadata::parse_module(&zero)
        .expect_err("zero duplicate")
        .contains("duplicate export key"));

    let empty_runtime = valid.replacen("runtime = [\"memory\"]", "runtime = []\nruntime = []", 1);
    assert!(crate::elib_metadata::parse_module(&empty_runtime)
        .expect_err("empty duplicate")
        .contains("duplicate export key"));

    for (field, expected) in [
        ("schema = 2", "duplicate key"),
        ("french = \"memoire.eh\"", "duplicate key"),
    ] {
        let duplicated = valid.replacen(field, &format!("{field}\n{field}"), 1);
        let error = crate::elib_metadata::parse_module(&duplicated)
            .expect_err(&format!("duplicate singleton field: {field}"));
        assert!(error.contains(expected), "{field}: {error}");
    }

    let collection = metadata_source("../../elib/collection/module.toml");
    let duplicate_type = collection.replacen(
        "french = \"TableauDynamique\"",
        "french = \"TableauDynamique\"\nfrench = \"TableauDynamique\"",
        1,
    );
    assert!(crate::elib_metadata::parse_module(&duplicate_type)
        .expect_err("duplicate type field")
        .contains("duplicate key"));

    let repeated_section = format!("{valid}\n[module]\n");
    assert!(crate::elib_metadata::parse_module(&repeated_section)
        .expect_err("repeated singleton section")
        .contains("duplicate singleton section"));

    let crlf = valid.replace('\n', "\r\n");
    assert!(crate::elib_metadata::parse_module(&crlf).is_ok());
}

#[test]
fn every_required_export_field_must_be_explicit() {
    let valid = metadata_source("../../elib/memory/module.toml");
    for field in [
        "operation = \"allocate\"",
        "canonical = \"elib.memory.allocate\"",
        "french = \"MemoireAllouer\"",
        "english = \"MemoryAllocate\"",
        "category = \"allocation\"",
        "implementation = \"compiler-runtime\"",
        "type_arguments = 1",
        "value_arguments = 1",
        "arguments = [\"long\"]",
        "return_contract = \"Pointer<T>\"",
        "status = \"implemented\"",
        "runtime = [\"memory\"]",
    ] {
        let source = valid.replacen(&format!("{field}\n"), "", 1);
        let error = crate::elib_metadata::parse_module(&source)
            .expect_err(&format!("missing field must fail: {field}"));
        assert!(error.contains("missing required field"), "{field}: {error}");
    }

    for field in [
        "schema = 2\n",
        "canonical = \"elib.memory\"\n",
        "version = \"0.1.0-draft\"\n",
        "requires_native_runtime = true\n",
        "shared_implementation = true\n",
    ] {
        let source = valid.replacen(field, "", 1);
        assert!(
            crate::elib_metadata::parse_module(&source).is_err(),
            "{field}"
        );
    }
}

#[test]
fn canonical_identity_boundaries_and_contract_types_are_validated() {
    let valid = metadata_source("../../elib/memory/module.toml");
    let boundary = valid.replace(
        "canonical = \"elib.memory\"",
        "canonical = \"elib.memoryOther\"",
    );
    assert!(crate::elib_metadata::parse_module(&boundary).is_err());

    let wrong_export = valid.replace(
        "canonical = \"elib.memory.allocate\"",
        "canonical = \"elib.memoryOther.allocate\"",
    );
    assert!(crate::elib_metadata::parse_module(&wrong_export).is_err());

    let collection = metadata_source("../../elib/collection/module.toml");
    let wrong_type = collection.replace(
        "canonical = \"elib.collection.dynamic-array\"",
        "canonical = \"elib.collectionOther.dynamic-array\"",
    );
    assert!(crate::elib_metadata::parse_module(&wrong_type).is_err());

    let bad_contract = valid.replace("arguments = [\"long\"]", "arguments = [\"mystery\"]");
    assert!(crate::elib_metadata::parse_module(&bad_contract).is_err());

    let bad_return = valid.replace(
        "return_contract = \"Pointer<T>\"",
        "return_contract = \"Pointer<mystery>\"",
    );
    assert!(crate::elib_metadata::parse_module(&bad_return).is_err());

    let wrong_arity = valid.replace("arguments = [\"long\"]", "arguments = []");
    assert!(crate::elib_metadata::parse_module(&wrong_arity).is_err());
}

#[test]
fn metadata_runtime_and_shape_consistency_is_enforced() {
    let file = metadata_source("../../elib/file/module.toml");
    let cases = [
        (
            file.replace("runtime = [\"file\"]", "runtime = [\"memory\"]"),
            "runtime capabilities",
        ),
        (
            file.replace(
                "implementation = \"compiler-runtime\"",
                "implementation = \"e-authored\"",
            ),
            "implementation",
        ),
        (
            file.replace("status = \"implemented\"", "status = \"deferred\""),
            "must be implemented",
        ),
        (
            file.replace("runtime = [\"file\"]", "runtime = [\"file\", \"file\"]"),
            "duplicate runtime capability",
        ),
        (
            file.replace(
                "requires_native_runtime = true",
                "requires_native_runtime = false",
            ),
            "must require the native runtime",
        ),
        (
            file.replace(
                "shared_implementation = true",
                "shared_implementation = false",
            ),
            "shared implementation",
        ),
        (
            file.replace("kind = \"specialized-native\"", "kind = \"native-library\""),
            "specialized-native",
        ),
        (
            file.replace("category = \"file\"", "category = \"query\""),
            "category",
        ),
    ];
    for (source, expected) in cases {
        let error = crate::elib_metadata::parse_module(&source)
            .expect_err(&format!("metadata mutation must fail: {expected}"));
        assert!(
            error.contains(expected),
            "expected `{expected}`, got `{error}`"
        );
    }

    let string = metadata_source("../../elib/string/module.toml");
    let string_cases = [
        (
            string.replace("runtime = [\"string\"]", "runtime = [\"memory\"]"),
            "runtime capabilities",
        ),
        (
            string.replace(
                "implementation = \"compiler-runtime\"",
                "implementation = \"e-authored\"",
            ),
            "implementation",
        ),
        (
            string.replace("status = \"implemented\"", "status = \"deferred\""),
            "must be implemented",
        ),
        (
            string.replace(
                "runtime = [\"string\"]",
                "runtime = [\"string\", \"string\"]",
            ),
            "duplicate runtime capability",
        ),
        (
            string.replace(
                "canonical = \"elib.string.dynamic-string\"",
                "canonical = \"elib.other.dynamic-string\"",
            ),
            "must belong exactly",
        ),
    ];
    for (source, expected) in string_cases {
        let error = crate::elib_metadata::parse_module(&source)
            .expect_err(&format!("string metadata mutation must fail: {expected}"));
        assert!(
            error.contains(expected),
            "expected `{expected}`, got `{error}`"
        );
    }
}

// --- DO019 Phase A: exhaustive collection mutation coverage -----------------

fn collection_effect_source(rhs: &str) -> String {
    format!(
        "@lang en;\n\
         #include<collection.eh>\n\
         function integer shrinkAndReturn(Pointer<DynamicArray<integer>> values) {{\n\
             if (not ArrayResize(values, 0, 0)) {{ return 0; }}\n\
             return 1;\n\
         }}\n\
         function integer appendAndReturn(Pointer<DynamicArray<integer>> values) {{\n\
             if (not ArrayAppend(values, 2)) {{ return 0; }}\n\
             return 1;\n\
         }}\n\
         function integer freeAndReturn(Pointer<DynamicArray<integer>> values) {{\n\
             ArrayFree(values);\n\
             return 1;\n\
         }}\n\
         struct Holder {{ integer value; }}\n\
         function main() {{\n\
             define DynamicArray<integer> numbers = ArrayCreate<integer>(0);\n\
             if (not ArrayAppend(PointerAddress(numbers), 1)) {{ return 1; }}\n\
             define Pointer<DynamicArray<integer>> reference = PointerAddress(numbers);\n\
             {rhs}\n\
             return 0;\n\
         }}\n"
    )
}

#[test]
fn collection_mutation_matrix_rejects_unsafe_indexed_destinations() {
    let cases = [
        "numbers[0] = shrinkAndReturn(PointerAddress(numbers));",
        "numbers[0] = appendAndReturn(PointerAddress(numbers));",
        "numbers[0] = freeAndReturn(PointerAddress(numbers));",
        "numbers[0] = shrinkAndReturn(reference);",
        "numbers[0] = 1 + shrinkAndReturn(PointerAddress(numbers));",
    ];
    for rhs in cases {
        let output = analyze_source(&collection_effect_source(rhs));
        assert_has_code(&output, "E-T0075");
    }

    let nested_member = analyze_source(
        "@lang en;\n\
         #include<collection.eh>\n\
         struct Holder { integer value; }\n\
         function integer shrinkAndReturn(Pointer<DynamicArray<Holder>> values) {\n\
             if (not ArrayResize(values, 0, Holder { value: 0 })) { return 0; }\n\
             return 1;\n\
         }\n\
         function main() {\n\
             define DynamicArray<Holder> values = ArrayCreate<Holder>(0);\n\
             if (not ArrayAppend(PointerAddress(values), Holder { value: 1 })) { return 1; }\n\
             values[0].value = shrinkAndReturn(PointerAddress(values));\n\
             return 0;\n\
         }\n",
    );
    assert_has_code(&nested_member, "E-T0075");

    let nested_index = analyze_source(
        "@lang en;\n\
         #include<collection.eh>\n\
         function integer shrinkAndReturn(Pointer<DynamicArray<integer>> values) {\n\
             if (not ArrayResize(values, 0, 0)) { return 0; }\n\
             return 0;\n\
         }\n\
         function main() {\n\
             define DynamicArray<integer> numbers = ArrayCreate<integer>(0);\n\
             if (not ArrayAppend(PointerAddress(numbers), 1)) { return 1; }\n\
             numbers[0] = numbers[shrinkAndReturn(PointerAddress(numbers))];\n\
             return 0;\n\
         }\n",
    );
    assert_has_code(&nested_index, "E-T0075");

    let named_initializer = analyze_source(
        "@lang en;\n\
         #include<collection.eh>\n\
         struct Pair { integer left; integer right; }\n\
         function integer shrinkAndReturn(Pointer<DynamicArray<Pair>> values) {\n\
             if (not ArrayResize(values, 0, Pair { left: 0, right: 0 })) { return 0; }\n\
             return 1;\n\
         }\n\
         function main() {\n\
             define DynamicArray<Pair> values = ArrayCreate<Pair>(0);\n\
             if (not ArrayAppend(PointerAddress(values), Pair { left: 1, right: 2 })) { return 1; }\n\
             values[0] = Pair { left: shrinkAndReturn(PointerAddress(values)), right: 3 };\n\
             return 0;\n\
         }\n",
    );
    assert_has_code(&named_initializer, "E-T0075");
}

#[test]
fn safe_collection_evaluation_patterns_remain_accepted() {
    let target_index_mutation = analyze_source(
        "@lang en;\n\
         #include<collection.eh>\n\
         function integer indexAndShrink(Pointer<DynamicArray<integer>> values) {\n\
             if (not ArrayResize(values, 1, 0)) { return 0; }\n\
             return 0;\n\
         }\n\
         function main() {\n\
             define DynamicArray<integer> numbers = ArrayCreate<integer>(0);\n\
             if (not ArrayAppend(PointerAddress(numbers), 1)) { return 1; }\n\
             numbers[indexAndShrink(PointerAddress(numbers))] = 9;\n\
             return 0;\n\
         }\n",
    );
    assert_clean(&target_index_mutation);

    let earlier_argument = analyze_source(
        "@lang en;\n\
         #include<collection.eh>\n\
         function integer shrinkAndReturn(Pointer<DynamicArray<integer>> values) {\n\
             if (not ArrayResize(values, 1, 0)) { return 0; }\n\
             return 0;\n\
         }\n\
         function integer consume(integer value, integer other) { return value + other; }\n\
         function main() {\n\
             define DynamicArray<integer> numbers = ArrayCreate<integer>(0);\n\
             if (not ArrayAppend(PointerAddress(numbers), 1)) { return 1; }\n\
             display consume(numbers[0], shrinkAndReturn(PointerAddress(numbers)));\n\
             return 0;\n\
         }\n",
    );
    assert_clean(&earlier_argument);
}

#[test]
fn collection_range_diagnostic_is_bilingual() {
    let french = analyze_source(
        "@lang fr;\n\
         #inclure<collection.eh>\n\
         fonction entier reduire(Pointeur<TableauDynamique<entier>> valeurs) {\n\
             si (non TableauRedimensionner(valeurs, 0, 0)) { returner 0; }\n\
             returner 1;\n\
         }\n\
         fonction principal() {\n\
             definir TableauDynamique<entier> nombres = TableauCreer<entier>(0);\n\
             si (non TableauAjouter(PointeurAdresse(nombres), 1)) { returner 1; }\n\
             nombres[0] = reduire(PointeurAdresse(nombres));\n\
             returner 0;\n\
         }\n",
    );
    assert_has_code(&french, "E-T0075");
    let english = analyze_source(&collection_effect_source(
        "numbers[0] = shrinkAndReturn(PointerAddress(numbers));",
    ));
    assert_has_code(&english, "E-T0075");
    let french_message = french
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "E-T0075")
        .map(|diagnostic| diagnostic.message.clone())
        .expect("French E-T0075");
    let english_message = english
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "E-T0075")
        .map(|diagnostic| diagnostic.message.clone())
        .expect("English E-T0075");
    assert_ne!(french_message, english_message);
}

// --- DO019 Phase B/D: file module semantics --------------------------------

#[test]
fn file_module_import_and_bilingual_write_calls_type_check() {
    let english = analyze_source(
        "@lang en;\n#include<file.eh>\nfunction main() {\n if (not write(\"report.txt\", \"hello\")) { return 1; }\n define boolean ok = write(\"other.txt\", \"x\");\n return 0;\n}\n",
    );
    assert_clean(&english);
    let french = analyze_source(
        "@lang fr;\n#inclure<fichier.eh>\nfonction principal() {\n si (non ecrire(\"rapport.txt\", \"bonjour\")) { returner 1; }\n returner 0;\n}\n",
    );
    assert_clean(&french);

    let missing = analyze_source(
        "@lang en;\nfunction main() { if (not write(\"a.txt\", \"x\")) { return 1; } return 0; }\n",
    );
    assert_has_code(&missing, "E-T0076");

    let wrong_header = analyze_source(
        "@lang fr;\n#inclure<file.eh>\nfonction principal() { si (non ecrire(\"a.txt\", \"x\")) { returner 1; } returner 0; }\n",
    );
    assert_has_code(&wrong_header, "E-S0011");

    let wrong_language = analyze_source(
        "@lang fr;\n#inclure<fichier.eh>\nfonction principal() { si (non write(\"a.txt\", \"x\")) { returner 1; } returner 0; }\n",
    );
    assert_has_code(&wrong_language, "E-S0002");

    let wrong_arity = analyze_source(
        "@lang en;\n#include<file.eh>\nfunction main() { if (not write(\"a.txt\")) { return 1; } return 0; }\n",
    );
    assert_has_code(&wrong_arity, "E-T0005");

    let wrong_types = analyze_source(
        "@lang en;\n#include<file.eh>\nfunction main() { if (not write(\"a.txt\", 1)) { return 1; } return 0; }\n",
    );
    assert_has_code(&wrong_types, "E-T0002");

    let ignored = analyze_source(
        "@lang en;\n#include<file.eh>\nfunction main() { write(\"a.txt\", \"x\"); return 0; }\n",
    );
    assert_has_code(&ignored, "E-T0053");
}

#[test]
fn dynamic_text_sources_are_accepted_in_both_writing_paths() {
    let english = analyze_source(
        "@lang en;\n#include<file.eh>\n#include<string.eh>\nfunction main() { define DynamicString report = StringCreate(); if (not StringAppend(PointerAddress(report), \"hello\")) { return 1; } if (not write(\"a.txt\", report)) { return 2; } define File f = FileInit(); if (FileOpen(PointerAddress(f), \"b.txt\", WriteMode) != FileSuccess) { return 3; } define long bytes = 0; if (FileWrite(PointerAddress(f), report, PointerAddress(bytes)) != FileSuccess) { return 4; } if (FileClose(PointerAddress(f)) != FileSuccess) { return 5; } StringFree(PointerAddress(report)); return 0; }\n",
    );
    assert_clean(&english);
    let french = analyze_source(
        "@lang fr;\n#inclure<fichier.eh>\n#inclure<texte.eh>\nfonction principal() { definir TexteDynamique rapport = TexteCreer(); si (non TexteAjouter(PointeurAdresse(rapport), \"bonjour\")) { returner 1; } si (non ecrire(\"a.txt\", rapport)) { returner 2; } definir Fichier f = FichierInitialiser(); si (FichierOuvrir(PointeurAdresse(f), \"b.txt\", ModeEcriture) != FichierSucces) { returner 3; } definir long octets = 0; si (FichierEcrire(PointeurAdresse(f), rapport, PointeurAdresse(octets)) != FichierSucces) { returner 4; } si (FichierFermer(PointeurAdresse(f)) != FichierSucces) { returner 5; } TexteLiberer(PointeurAdresse(rapport)); returner 0; }\n",
    );
    assert_clean(&french);

    let temporary = analyze_source(
        "@lang en;\n#include<file.eh>\n#include<string.eh>\nfunction main() { if (not write(\"a.txt\", StringCreate())) { return 1; } return 0; }\n",
    );
    assert_has_code(&temporary, "E-T0096");
    let pointer_source = analyze_source(
        "@lang en;\n#include<file.eh>\n#include<string.eh>\nfunction main() { define DynamicString report = StringCreate(); if (not write(\"a.txt\", PointerAddress(report))) { return 1; } StringFree(PointerAddress(report)); return 0; }\n",
    );
    assert_has_code(&pointer_source, "E-T0002");
    let advanced_temporary = analyze_source(
        "@lang en;\n#include<file.eh>\n#include<string.eh>\nfunction main() { define File f = FileInit(); define long bytes = 0; if (FileOpen(PointerAddress(f), \"a.txt\", WriteMode) != FileSuccess) { return 1; } if (FileWrite(PointerAddress(f), StringCreate(), PointerAddress(bytes)) != FileSuccess) { return 2; } FileClose(PointerAddress(f)); return 0; }\n",
    );
    assert_has_code(&advanced_temporary, "E-T0096");
}

#[test]
fn file_read_and_end_require_approved_arguments() {
    let read_arity = analyze_source(
        "@lang en;\n#include<file.eh>\nfunction main() { display FileRead(\"a.txt\"); return 0; }\n",
    );
    assert_has_code(&read_arity, "E-T0005");
    let end_arity = analyze_source(
        "@lang en;\n#include<file.eh>\nfunction main() { display FileEnd(); return 0; }\n",
    );
    assert_has_code(&end_arity, "E-T0005");
}

#[test]
fn file_reading_type_checks_in_both_languages_and_requires_modules() {
    let english = analyze_source(
        "@lang en;\n#include<file.eh>\n#include<string.eh>\nfunction main() { define File f = FileInit(); define DynamicString s = StringCreate(); define long n = 0; define boolean end = false; if (FileOpen(PointerAddress(f), \"a.txt\", ReadMode) != FileSuccess) { return 1; } if (FileRead(PointerAddress(f), PointerAddress(s), 10, PointerAddress(n)) != FileSuccess) { return 2; } if (FileEnd(PointerAddress(f), PointerAddress(end)) != FileSuccess) { return 3; } if (FileClose(PointerAddress(f)) != FileSuccess) { return 4; } if (not read(\"a.txt\", PointerAddress(s))) { return 5; } StringFree(PointerAddress(s)); return 0; }\n",
    );
    assert_clean(&english);
    let french = analyze_source(
        "@lang fr;\n#inclure<fichier.eh>\n#inclure<texte.eh>\nfonction principal() { definir Fichier f = FichierInitialiser(); definir TexteDynamique s = TexteCreer(); definir long n = 0; definir booleen fin = faux; si (FichierOuvrir(PointeurAdresse(f), \"a.txt\", ModeLecture) != FichierSucces) { returner 1; } si (FichierLire(PointeurAdresse(f), PointeurAdresse(s), 10, PointeurAdresse(n)) != FichierSucces) { returner 2; } si (FichierFin(PointeurAdresse(f), PointeurAdresse(fin)) != FichierSucces) { returner 3; } si (FichierFermer(PointeurAdresse(f)) != FichierSucces) { returner 4; } si (non lire(\"a.txt\", PointeurAdresse(s))) { returner 5; } TexteLiberer(PointeurAdresse(s)); returner 0; }\n",
    );
    assert_clean(&french);

    let missing_file_module = analyze_source(
        "@lang en;\n#include<string.eh>\nfunction main() { define DynamicString s = StringCreate(); read(\"a.txt\", PointerAddress(s)); return 0; }\n",
    );
    assert_has_code(&missing_file_module, "E-T0077");
    let missing_string_module = analyze_source(
        "@lang en;\n#include<file.eh>\nfunction main() { define File f = FileInit(); read(\"a.txt\", PointerAddress(f)); return 0; }\n",
    );
    assert_has_code(&missing_string_module, "E-T0087");
    let destination_null = analyze_source(
        "@lang en;\n#include<file.eh>\n#include<string.eh>\nfunction main() { define File f = FileInit(); define long n = 0; FileRead(PointerAddress(f), null, 10, PointerAddress(n)); return 0; }\n",
    );
    assert!(!destination_null.diagnostics.is_empty());
    let end_null = analyze_source(
        "@lang en;\n#include<file.eh>\nfunction main() { define File f = FileInit(); FileEnd(PointerAddress(f), null); return 0; }\n",
    );
    assert_has_code(&end_null, "E-T0083");
}

#[test]
fn console_input_type_checks_in_both_languages_and_requires_modules() {
    let english = analyze_source(
        "@lang en;\n#include<input.eh>\n#include<string.eh>\nfunction main() { define DynamicString s = StringCreate(); if (not input(PointerAddress(s))) { return 1; } StringFree(PointerAddress(s)); return 0; }\n",
    );
    assert_clean(&english);
    let french = analyze_source(
        "@lang fr;\n#inclure<saisie.eh>\n#inclure<texte.eh>\nfonction principal() { definir TexteDynamique s = TexteCreer(); si (non saisir(PointeurAdresse(s))) { returner 1; } TexteLiberer(PointeurAdresse(s)); returner 0; }\n",
    );
    assert_clean(&french);

    let missing_input_module = analyze_source(
        "@lang en;\n#include<string.eh>\nfunction main() { define DynamicString s = StringCreate(); input(PointerAddress(s)); return 0; }\n",
    );
    assert_has_code(&missing_input_module, "E-T0094");
    let missing_string_module = analyze_source(
        "@lang en;\n#include<input.eh>\nfunction main() { input(null); return 0; }\n",
    );
    assert_has_code(&missing_string_module, "E-T0087");
    let null_destination = analyze_source(
        "@lang en;\n#include<input.eh>\n#include<string.eh>\nfunction main() { input(null); return 0; }\n",
    );
    assert_has_code(&null_destination, "E-T0095");
    let arity = analyze_source(
        "@lang en;\n#include<input.eh>\n#include<string.eh>\nfunction main() { input(); return 0; }\n",
    );
    assert_has_code(&arity, "E-T0005");
    let repeated_destination = analyze_source(
        "@lang en;\n#include<input.eh>\n#include<string.eh>\nfunction main() { define DynamicString s = StringCreate(); if (not input(PointerAddress(s))) { return 1; } if (not input(PointerAddress(s))) { return 2; } StringFree(PointerAddress(s)); return 0; }\n",
    );
    assert_clean(&repeated_destination);
}

#[test]
fn mathematical_operations_type_check_bilingually_and_restrict_dispatch() {
    let english = analyze_source(
        "@lang en;\n#include<math.eh>\nfunction main() { define decimal root = 0.0; define integer integer_value = -25; define long long_value = -25; define decimal decimal_value = 2.5; define MathStatus status = MathTrySqrt(-4.0, PointerAddress(root)); if (status != MathDomainError) { return 1; } display MathAbs(integer_value); display MathAbs(long_value); display MathAbs(decimal_value); display MathMin(10, 20); display MathMax(10.0, 20.0); display MathPow(2.0, 3.0); display MathSqrt(81.0); display MathRound(2.5); display MathFloor(-2.7); display MathCeil(-2.7); display MathSin(0.0); display MathCos(0.0); display MathTan(0.0); display MathLog(MathE); display MathLog10(1000.0); display MathExp(1.0); display MathPi; display MathE; return 0; }\n",
    );
    assert_clean(&english);
    let french = analyze_source(
        "@lang fr;\n#inclure<maths.eh>\nfonction principal() { definir decimal racine = 0.0; definir entier valeur = -25; definir long grande = -25; definir decimal decimale = 2.5; definir StatutMath statut = MathEssayerRacine(-4.0, PointeurAdresse(racine)); si (statut != MathErreurDomaine) { returner 1; } afficher MathAbsolu(valeur); afficher MathAbsolu(grande); afficher MathAbsolu(decimale); afficher MathMinimum(10, 20); afficher MathMaximum(10.0, 20.0); afficher MathPuissance(2.0, 3.0); afficher MathRacine(81.0); afficher MathArrondir(2.5); afficher MathPlancher(-2.7); afficher MathPlafond(-2.7); afficher MathSinus(0.0); afficher MathCosinus(0.0); afficher MathTangente(0.0); afficher MathLogarithme(MathE); afficher MathLogarithme10(1000.0); afficher MathExponentielle(1.0); afficher MathPi; afficher MathE; returner 0; }\n",
    );
    assert_clean(&french);

    let missing_module =
        analyze_source("@lang en;\nfunction main() { display MathSqrt(4.0); return 0; }\n");
    assert_has_code(&missing_module, "E-T0100");
    let missing_status_type = analyze_source(
        "@lang en;\nfunction main() { define MathStatus status = MathSuccess; return 0; }\n",
    );
    assert_has_code(&missing_status_type, "E-T0101");
    let wrong_header = analyze_source(
        "@lang fr;\n#inclure<math.eh>\nfonction principal() { afficher MathRacine(4.0); returner 0; }\n",
    );
    assert_has_code(&wrong_header, "E-S0014");
    let mixed_min = analyze_source(
        "@lang en;\n#include<math.eh>\nfunction main() { display MathMin(10, 2.5); return 0; }\n",
    );
    assert_has_code(&mixed_min, "E-T0002");
    let integer_pow = analyze_source(
        "@lang en;\n#include<math.eh>\nfunction main() { display MathPow(2, 3); return 0; }\n",
    );
    assert_has_code(&integer_pow, "E-T0002");
    let wrong_output = analyze_source(
        "@lang en;\n#include<math.eh>\nfunction main() { define integer result = 0; display MathTrySqrt(4.0, PointerAddress(result)); return 0; }\n",
    );
    assert_has_code(&wrong_output, "E-T0103");
    let indirect_output = analyze_source(
        "@lang en;\n#include<math.eh>\nfunction main() { define decimal result = 0.0; define Pointer<decimal> pointer = PointerAddress(result); display MathTrySqrt(4.0, pointer); return 0; }\n",
    );
    assert_has_code(&indirect_output, "E-T0097");
    let constant_write = analyze_source(
        "@lang en;\n#include<math.eh>\nfunction main() { MathPi = 1.0; return 0; }\n",
    );
    assert_has_code(&constant_write, "E-T0102");
    let status_write = analyze_source(
        "@lang en;\n#include<math.eh>\nfunction main() { MathSuccess = MathDomainError; return 0; }\n",
    );
    assert_has_code(&status_write, "E-T0102");
    let wrong_arity = analyze_source(
        "@lang en;\n#include<math.eh>\nfunction main() { display MathSqrt(); return 0; }\n",
    );
    assert_has_code(&wrong_arity, "E-T0005");
}

#[test]
fn native_external_declarations_validate_scalar_abi_bilingually() {
    let english = analyze_source(
        "@lang en;\nextern \"C\" {\n function integer doubler(integer value);\n function long addLong(long left, long right);\n function decimal half(decimal value);\n function boolean isPositive(integer value) symbol \"native_is_positive\";\n function void notify(integer value);\n}\nfunction main() { display doubler(21); display addLong(1, 2); display half(2.0); display isPositive(7); notify(3); return 0; }\n",
    );
    assert_clean(&english);
    let french = analyze_source(
        "@lang fr;\nexterne \"C\" {\n fonction entier doubler(entier valeur);\n fonction long ajouterLong(long gauche, long droite);\n fonction decimal moitie(decimal valeur);\n fonction booleen estPositif(entier valeur) symbole \"native_is_positive\";\n fonction vide notifier(entier valeur);\n}\nfonction principal() { afficher doubler(21); afficher ajouterLong(1, 2); afficher moitie(2.0); afficher estPositif(7); notifier(3); returner 0; }\n",
    );
    assert_clean(&french);

    let pointer = analyze_source(
        "@lang en;\nextern \"C\" { function integer bad(Pointer<integer> value); }\nfunction main() { return 0; }\n",
    );
    assert_has_code(&pointer, "E-T0106");
    let double = analyze_source(
        "@lang en;\nextern \"C\" { function double bad(double value); }\nfunction main() { return 0; }\n",
    );
    assert_has_code(&double, "E-T0106");
    let string = analyze_source(
        "@lang en;\nextern \"C\" { function integer bad(string value); }\nfunction main() { return 0; }\n",
    );
    assert_has_code(&string, "E-T0106");
    let array = analyze_source(
        "@lang en;\nextern \"C\" { function integer bad(integer value[2]); }\nfunction main() { return 0; }\n",
    );
    assert_has_code(&array, "E-T0106");
    let symbol = analyze_source(
        "@lang en;\nextern \"C\" { function integer bad(integer value) symbol \"1bad\"; }\nfunction main() { return 0; }\n",
    );
    assert_has_code(&symbol, "E-T0108");
    let duplicate = analyze_source(
        "@lang en;\nextern \"C\" { function integer bad(integer value); function integer bad(long value); }\nfunction main() { return 0; }\n",
    );
    assert_has_code(&duplicate, "E-T0107");
    for alias in ["while", "_reserved", "ec_runtime_helper", "main"] {
        let reserved = analyze_source(&format!(
            "@lang en;\nextern \"C\" {{ function integer bad(integer value) symbol \"{alias}\"; }}\nfunction main() {{ return 0; }}\n"
        ));
        assert_has_code(&reserved, "E-T0108");
    }
    let conflicting = analyze_source(
        "@lang en;\nextern \"C\" { function integer first(integer value) symbol \"native\"; function long second(long value) symbol \"native\"; }\nfunction main() { return 0; }\n",
    );
    assert_has_code(&conflicting, "E-T0112");
    let empty = analyze_source("@lang en;\nextern \"C\" { }\nfunction main() { return 0; }\n");
    assert_has_code(&empty, "E-T0109");

    let arity = analyze_source(
        "@lang en;\nextern \"C\" { function integer doubler(integer value); }\nfunction main() { display doubler(); return 0; }\n",
    );
    assert_has_code(&arity, "E-T0005");
    let wrong_type = analyze_source(
        "@lang en;\nextern \"C\" { function integer doubler(integer value); }\nfunction main() { display doubler(1.0); return 0; }\n",
    );
    assert_has_code(&wrong_type, "E-T0002");
}

// --- DO020 advanced file resources -----------------------------------------

#[test]
fn advanced_file_operations_type_check_in_both_languages() {
    let english = analyze_source(
        "@lang en;\n\
         #include<file.eh>\n\
         function FileStatus helper(Pointer<File> file, Pointer<long> bytes) {\n\
             return FileWrite(file, \"x\", bytes);\n\
         }\n\
         function main() {\n\
             define File file = FileInit();\n\
             define long bytes = 0;\n\
             define boolean exists = false;\n\
             define long size = 0;\n\
             define FileStatus status = FileOpen(PointerAddress(file), \"a.txt\", WriteMode);\n\
             if (status != FileSuccess) { return 1; }\n\
             status = helper(PointerAddress(file), PointerAddress(bytes));\n\
             if (FileSize(PointerAddress(file), PointerAddress(size)) != FileSuccess) { return 2; }\n\
             if (FileExists(\"a.txt\", PointerAddress(exists)) != FileSuccess) { return 3; }\n\
             if (FileClose(PointerAddress(file)) != FileSuccess) { return 4; }\n\
             if (FileClose(PointerAddress(file)) != FileSuccess) { return 5; }\n\
             return 0;\n\
         }\n",
    );
    assert_clean(&english);

    let french = analyze_source(
        "@lang fr;\n\
         #inclure<fichier.eh>\n\
         fonction principal() {\n\
             definir Fichier fichier = FichierInitialiser();\n\
             definir long octets = 0;\n\
             definir StatutFichier statut = FichierOuvrir(PointeurAdresse(fichier), \"a.txt\", ModeEcriture);\n\
             si (statut != FichierSucces) { returner 1; }\n\
             statut = FichierEcrire(PointeurAdresse(fichier), \"x\", PointeurAdresse(octets));\n\
             si (FichierFermer(PointeurAdresse(fichier)) != FichierSucces) { returner 2; }\n\
             returner 0;\n\
         }\n",
    );
    assert_clean(&french);

    let missing_operation =
        analyze_source("@lang en;\nfunction main() { FileInit(); return 0; }\n");
    assert_has_code(&missing_operation, "E-T0077");
    let missing_type =
        analyze_source("@lang en;\nfunction main() { define File file; return 0; }\n");
    assert_has_code(&missing_type, "E-T0078");
    let wrong_arity = analyze_source(
        "@lang en;\n#include<file.eh>\nfunction main() { define File file = FileInit(); define FileStatus s = FileOpen(PointerAddress(file), \"a\"); return 0; }\n",
    );
    assert_has_code(&wrong_arity, "E-T0005");
    let wrong_type = analyze_source(
        "@lang en;\n#include<file.eh>\nfunction main() { define File file = FileInit(); define FileStatus s = FileOpen(PointerAddress(file), 1, WriteMode); return 0; }\n",
    );
    assert_has_code(&wrong_type, "E-T0002");
    let mode_variable = analyze_source(
        "@lang en;\n#include<file.eh>\nfunction main() { define File file = FileInit(); define FileMode mode = WriteMode; define FileStatus s = FileOpen(PointerAddress(file), \"a\", mode); return 0; }\n",
    );
    assert_has_code(&mode_variable, "E-T0084");
    let null_output = analyze_source(
        "@lang en;\n#include<file.eh>\nfunction main() { define File file = FileInit(); define long bytes = 0; define FileStatus s = FileWrite(PointerAddress(file), \"x\", null); return 0; }\n",
    );
    assert_has_code(&null_output, "E-T0083");
    let pointer_output = analyze_source(
        "@lang en;\n#include<file.eh>\nfunction main() { define File file = FileInit(); define Pointer<long> bytes = null; define FileStatus s = FileWrite(PointerAddress(file), \"x\", bytes); return 0; }\n",
    );
    assert_has_code(&pointer_output, "E-T0097");
}

#[test]
fn file_resource_ownership_and_lifetime_are_restricted() {
    let copy = analyze_source(
        "@lang en;\n#include<file.eh>\nfunction main() { define File a = FileInit(); define File b = a; return 0; }\n",
    );
    assert_has_code(&copy, "E-T0079");
    let assignment = analyze_source(
        "@lang en;\n#include<file.eh>\nfunction main() { define File a = FileInit(); a = FileInit(); return 0; }\n",
    );
    assert_has_code(&assignment, "E-T0079");
    let parameter = analyze_source(
        "@lang en;\n#include<file.eh>\nfunction void take(File file) { return; }\nfunction main() { define File f = FileInit(); take(f); return 0; }\n",
    );
    assert_has_code(&parameter, "E-T0079");
    let result = analyze_source(
        "@lang en;\n#include<file.eh>\nfunction File make() { define File f = FileInit(); return f; }\nfunction main() { return 0; }\n",
    );
    assert_has_code(&result, "E-T0082");
    let struct_field = analyze_source(
        "@lang en;\n#include<file.eh>\nstruct Holder { File file; }\nfunction main() { return 0; }\n",
    );
    assert_has_code(&struct_field, "E-T0080");
    let pointer_field = analyze_source(
        "@lang en;\n#include<file.eh>\nstruct Holder { Pointer<File> file; }\nfunction main() { return 0; }\n",
    );
    assert_has_code(&pointer_field, "E-T0081");
    let array = analyze_source(
        "@lang en;\n#include<file.eh>\nfunction main() { define File files[2]; return 0; }\n",
    );
    assert_has_code(&array, "E-T0080");
    let pointer_array = analyze_source(
        "@lang en;\n#include<file.eh>\nfunction main() { define Pointer<File> files[2]; return 0; }\n",
    );
    assert_has_code(&pointer_array, "E-T0081");
    let pointer_return = analyze_source(
        "@lang en;\n#include<file.eh>\nfunction Pointer<File> expose(Pointer<File> file) { return file; }\nfunction main() { return 0; }\n",
    );
    assert_has_code(&pointer_return, "E-T0082");
    let nested_pointer = analyze_source(
        "@lang en;\n#include<file.eh>\nfunction void bad(Pointer<Pointer<File>> file) { return; }\nfunction main() { return 0; }\n",
    );
    assert_has_code(&nested_pointer, "E-T0081");
}

#[test]
fn file_constants_are_read_only_and_status_comparison_is_typed() {
    let assignment = analyze_source(
        "@lang en;\n#include<file.eh>\nfunction main() { FileSuccess = FileIOError; return 0; }\n",
    );
    assert_has_code(&assignment, "E-T0085");
    let address = analyze_source(
        "@lang en;\n#include<file.eh>\nfunction main() { define Pointer<FileStatus> p = PointerAddress(FileSuccess); return 0; }\n",
    );
    assert_has_code(&address, "E-T0085");
    let condition = analyze_source(
        "@lang en;\n#include<file.eh>\nfunction main() { if (FileSuccess) { return 1; } return 0; }\n",
    );
    assert_has_code(&condition, "E-T0020");
    let clean = analyze_source(
        "@lang en;\n#include<file.eh>\nfunction main() { define FileStatus s = FileSuccess; if (s == FileSuccess or s != FileIOError) { return 0; } return 1; }\n",
    );
    assert_clean(&clean);
}

#[test]
fn file_output_pointer_parentheses_do_not_bypass_restrictions() {
    let valid = analyze_source(
        "@lang en;\n#include<file.eh>\nfunction main() { define File f = FileInit(); define long bytes = 0; define FileStatus s = FileWrite(PointerAddress(f), \"x\", ((PointerAddress(bytes)))); if (FileClose(((PointerAddress(f)))) != FileSuccess) { return 1; } return 0; }\n",
    );
    assert_clean(&valid);

    let member = analyze_source(
        "@lang en;\n#include<file.eh>\nstruct Holder { long bytes; }\nfunction main() { define File f = FileInit(); define Holder h = {0}; define FileStatus s = FileWrite(PointerAddress(f), \"x\", (PointerAddress(h.bytes))); return 0; }\n",
    );
    assert_has_code(&member, "E-T0097");

    let indexed = analyze_source(
        "@lang en;\n#include<file.eh>\nfunction main() { define File f = FileInit(); define long values[2] = {0, 0}; define FileStatus s = FileWrite(PointerAddress(f), \"x\", PointerAddress(values[0])); return 0; }\n",
    );
    assert_has_code(&indexed, "E-T0097");

    let french_member = analyze_source(
        "@lang fr;\n#inclure<fichier.eh>\nstructure Boite { long octets; }\nfonction principal() { definir Fichier f = FichierInitialiser(); definir Boite b = {0}; definir StatutFichier s = FichierEcrire(PointeurAdresse(f), \"x\", (PointeurAdresse(b.octets))); returner 0; }\n",
    );
    assert_has_code(&french_member, "E-T0097");
}

#[test]
fn writable_output_pointer_provenance_is_enforced() {
    let nested = analyze_source(
        "@lang en;\n#include<file.eh>\nfunction void inner(Pointer<long> p) { define File f = FileInit(); if (FileWrite(PointerAddress(f), \"x\", p) != FileSuccess) { return; } }\nfunction void outer(Pointer<long> p) { inner(p); }\nfunction main() { define long bytes = 0; outer(PointerAddress(bytes)); return 0; }\n",
    );
    assert_clean(&nested);
    let nested_french = analyze_source(
        "@lang fr;\n#inclure<fichier.eh>\nfonction vide interne(Pointeur<long> p) { definir Fichier f = FichierInitialiser(); si (FichierEcrire(PointeurAdresse(f), \"x\", p) != FichierSucces) { returner; } }\nfonction vide exterieur(Pointeur<long> p) { interne(p); }\nfonction principal() { definir long octets = 0; exterieur(PointeurAdresse(octets)); returner 0; }\n",
    );
    assert_clean(&nested_french);

    let pointer_variable = analyze_source(
        "@lang en;\n#include<file.eh>\nfunction void sink(Pointer<long> p) { define File f = FileInit(); if (FileWrite(PointerAddress(f), \"x\", p) != FileSuccess) { return; } }\nfunction main() { define long bytes = 0; define Pointer<long> p = PointerAddress(bytes); sink(p); return 0; }\n",
    );
    assert_has_code(&pointer_variable, "E-T0097");

    let freed_heap = analyze_source(
        "@lang en;\n#include<file.eh>\n#include<memory.eh>\nfunction void sink(Pointer<long> p) { define File f = FileInit(); if (FileWrite(PointerAddress(f), \"x\", p) != FileSuccess) { return; } }\nfunction main() { define Pointer<long> p = MemoryAllocate<long>(1); if (p == null) { return 1; } MemoryFree(p); sink(p); return 0; }\n",
    );
    assert_has_code(&freed_heap, "E-T0097");

    let reallocated_heap = analyze_source(
        "@lang en;\n#include<file.eh>\n#include<memory.eh>\nfunction void sink(Pointer<long> p) { define File f = FileInit(); if (FileWrite(PointerAddress(f), \"x\", p) != FileSuccess) { return; } }\nfunction main() { define Pointer<long> p = MemoryAllocate<long>(1); if (p == null) { return 1; } p = MemoryReallocate<long>(p, 2); sink(p); return 0; }\n",
    );
    assert_has_code(&reallocated_heap, "E-T0097");

    let member_forward = analyze_source(
        "@lang en;\n#include<file.eh>\nstruct Holder { long bytes; }\nfunction void sink(Pointer<long> p) { define File f = FileInit(); if (FileWrite(PointerAddress(f), \"x\", p) != FileSuccess) { return; } }\nfunction main() { define Holder h = {0}; sink(PointerAddress(h.bytes)); return 0; }\n",
    );
    assert_has_code(&member_forward, "E-T0097");

    let null_forward = analyze_source(
        "@lang en;\n#include<file.eh>\nfunction void sink(Pointer<long> p) { define File f = FileInit(); if (FileWrite(PointerAddress(f), \"x\", p) != FileSuccess) { return; } }\nfunction main() { sink(null); return 0; }\n",
    );
    assert_has_code(&null_forward, "E-T0097");
}

#[test]
fn nested_parenthesized_output_forwarding_is_equivalent() {
    let nested = analyze_source(
        "@lang en;\n#include<file.eh>\nfunction void inner(Pointer<long> p) { define File f = FileInit(); if (FileWrite(PointerAddress(f), \"x\", p) != FileSuccess) { return; } }\nfunction void outer(Pointer<long> p) { inner(((p))); }\nfunction main() { define long bytes = 0; outer((((PointerAddress(bytes))))); return 0; }\n",
    );
    assert_clean(&nested);
    let french = analyze_source(
        "@lang fr;\n#inclure<fichier.eh>\nfonction vide interne(Pointeur<long> p) { definir Fichier f = FichierInitialiser(); si (FichierEcrire(PointeurAdresse(f), \"x\", p) != FichierSucces) { returner; } }\nfonction vide externe(Pointeur<long> p) { interne((((p)))); }\nfonction principal() { definir long octets = 0; externe((((PointeurAdresse(octets))))); returner 0; }\n",
    );
    assert_clean(&french);
}

#[test]
fn writable_output_parameter_reassignment_and_escape_are_rejected() {
    let direct = analyze_source(
        "@lang en;\n#include<file.eh>\nfunction void sink(Pointer<long> p) { p = null; define File f = FileInit(); if (FileWrite(PointerAddress(f), \"x\", p) != FileSuccess) { return; } }\nfunction main() { define long bytes = 0; sink(PointerAddress(bytes)); return 0; }\n",
    );
    assert_has_code(&direct, "E-T0105");

    let heap = analyze_source(
        "@lang en;\n#include<file.eh>\n#include<memory.eh>\nfunction void sink(Pointer<long> p) { p = MemoryAllocate<long>(1); define File f = FileInit(); if (FileWrite(PointerAddress(f), \"x\", p) != FileSuccess) { return; } }\nfunction main() { define long bytes = 0; sink(PointerAddress(bytes)); return 0; }\n",
    );
    assert_has_code(&heap, "E-T0105");

    let conditional = analyze_source(
        "@lang en;\n#include<file.eh>\nfunction void sink(Pointer<long> p, boolean flag) { if (flag) { p = null; } define File f = FileInit(); if (FileWrite(PointerAddress(f), \"x\", p) != FileSuccess) { return; } }\nfunction main() { define long bytes = 0; sink(PointerAddress(bytes), true); return 0; }\n",
    );
    assert_has_code(&conditional, "E-T0105");

    let address_escape = analyze_source(
        "@lang en;\n#include<file.eh>\nfunction void escape(Pointer<Pointer<long>> q) { return; }\nfunction void sink(Pointer<long> p) { escape(PointerAddress(p)); define File f = FileInit(); if (FileWrite(PointerAddress(f), \"x\", p) != FileSuccess) { return; } }\nfunction main() { define long bytes = 0; sink(PointerAddress(bytes)); return 0; }\n",
    );
    assert_has_code(&address_escape, "E-T0105");

    let french = analyze_source(
        "@lang fr;\n#inclure<fichier.eh>\nfonction vide consommer(Pointeur<long> p) { p = null; definir Fichier f = FichierInitialiser(); si (FichierEcrire(PointeurAdresse(f), \"x\", p) != FichierSucces) { returner; } }\nfonction principal() { definir long octets = 0; consommer(PointeurAdresse(octets)); returner 0; }\n",
    );
    assert_has_code(&french, "E-T0105");

    let valid_nested = analyze_source(
        "@lang en;\n#include<file.eh>\nfunction void inner(Pointer<long> p) { define File f = FileInit(); if (FileWrite(PointerAddress(f), \"x\", p) != FileSuccess) { return; } }\nfunction void outer(Pointer<long> p) { inner(p); }\nfunction main() { define long bytes = 0; outer(PointerAddress(bytes)); return 0; }\n",
    );
    assert_clean(&valid_nested);
}

// --- DO021 dynamic strings -------------------------------------------------

#[test]
fn dynamic_string_operations_type_check_in_both_languages() {
    let english = analyze_source(
        "@lang en;\n#include<string.eh>\nfunction void add(Pointer<DynamicString> value) {\n    if (not StringAppend(value, \"x\")) { return; }\n}\nfunction main() {\n    define DynamicString a = StringCreate();\n    define DynamicString b = StringCreate();\n    if (not StringAppend(PointerAddress(a), \"Bonjour\")) { return 1; }\n    add(PointerAddress(b));\n    if (StringLength(a) != 7) { return 2; }\n    if (StringCapacity(a) < 7) { return 3; }\n    if (StringCompare(a, a) != 0) { return 4; }\n    if (not StringReserve(PointerAddress(a), 100)) { return 5; }\n    StringClear(PointerAddress(a));\n    display a;\n    StringFree(PointerAddress(a));\n    StringFree(PointerAddress(b));\n    return 0;\n}\n",
    );
    assert_clean(&english);
    let french = analyze_source(
        "@lang fr;\n#inclure<texte.eh>\nfonction principal() {\n    definir TexteDynamique a = TexteCreer();\n    si (non TexteAjouter(PointeurAdresse(a), \"Bonjour\")) { returner 1; }\n    afficher a;\n    afficher TexteLongueur(a);\n    TexteVider(PointeurAdresse(a));\n    TexteLiberer(PointeurAdresse(a));\n    returner 0;\n}\n",
    );
    assert_clean(&french);

    let missing_operation =
        analyze_source("@lang en;\nfunction main() { StringCreate(); return 0; }\n");
    assert_has_code(&missing_operation, "E-T0087");
    let missing_type =
        analyze_source("@lang en;\nfunction main() { define DynamicString value; return 0; }\n");
    assert_has_code(&missing_type, "E-T0088");
    let wrong_header =
        analyze_source("@lang fr;\n#inclure<string.eh>\nfonction principal() { returner 0; }\n");
    assert_has_code(&wrong_header, "E-S0012");
    let wrong_language = analyze_source("@lang fr;\n#inclure<texte.eh>\nfonction principal() { definir TexteDynamique a = StringCreate(); returner 0; }\n");
    assert_has_code(&wrong_language, "E-S0002");
}

#[test]
fn dynamic_string_ownership_lifetime_and_query_rules_are_enforced() {
    let copy = analyze_source("@lang en;\n#include<string.eh>\nfunction main() { define DynamicString a = StringCreate(); define DynamicString b = a; return 0; }\n");
    assert_has_code(&copy, "E-T0089");
    let assignment = analyze_source("@lang en;\n#include<string.eh>\nfunction main() { define DynamicString a = StringCreate(); a = StringCreate(); return 0; }\n");
    assert_has_code(&assignment, "E-T0089");
    let parameter = analyze_source("@lang en;\n#include<string.eh>\nfunction void take(DynamicString value) { return; }\nfunction main() { define DynamicString a = StringCreate(); take(a); return 0; }\n");
    assert_has_code(&parameter, "E-T0089");
    let result = analyze_source("@lang en;\n#include<string.eh>\nfunction DynamicString make() { define DynamicString a = StringCreate(); return a; }\nfunction main() { return 0; }\n");
    assert_has_code(&result, "E-T0092");
    let struct_field = analyze_source("@lang en;\n#include<string.eh>\nstruct Holder { DynamicString value; }\nfunction main() { return 0; }\n");
    assert_has_code(&struct_field, "E-T0090");
    let pointer_field = analyze_source("@lang en;\n#include<string.eh>\nstruct Holder { Pointer<DynamicString> value; }\nfunction main() { return 0; }\n");
    assert_has_code(&pointer_field, "E-T0091");
    let array = analyze_source("@lang en;\n#include<string.eh>\nfunction main() { define DynamicString values[2]; return 0; }\n");
    assert_has_code(&array, "E-T0090");
    let pointer_array = analyze_source("@lang en;\n#include<string.eh>\nfunction main() { define Pointer<DynamicString> values[2]; return 0; }\n");
    assert_has_code(&pointer_array, "E-T0091");
    let pointer_return = analyze_source("@lang en;\n#include<string.eh>\nfunction Pointer<DynamicString> expose(Pointer<DynamicString> value) { return value; }\nfunction main() { return 0; }\n");
    assert_has_code(&pointer_return, "E-T0092");
    let nested_pointer = analyze_source("@lang en;\n#include<string.eh>\nfunction void bad(Pointer<Pointer<DynamicString>> value) { return; }\nfunction main() { return 0; }\n");
    assert_has_code(&nested_pointer, "E-T0091");
    let length_temporary = analyze_source("@lang en;\n#include<string.eh>\nfunction main() { display StringLength(StringCreate()); return 0; }\n");
    assert_has_code(&length_temporary, "E-T0093");
    let display_temporary = analyze_source(
        "@lang en;\n#include<string.eh>\nfunction main() { display StringCreate(); return 0; }\n",
    );
    assert_has_code(&display_temporary, "E-T0093");
    let compare_immutable = analyze_source("@lang en;\n#include<string.eh>\nfunction main() { define DynamicString a = StringCreate(); display StringCompare(a, \"x\"); return 0; }\n");
    assert_has_code(&compare_immutable, "E-T0093");
}
