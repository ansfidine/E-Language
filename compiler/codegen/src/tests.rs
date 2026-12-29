//! Backend unit tests.

use ec_diagnostics::SourceFile;
use ec_lexer::lex_str;
use ec_parser::parse;
use ec_semantic::analyze;
use ec_types::Primitive;

use crate::{generate, CodegenInput, GeneratedC, PreludeProgram};

fn generate_source(source: &str) -> Result<GeneratedC, crate::BackendError> {
    generate_named_source(source, "test.e")
}

fn generate_named_source(source: &str, name: &str) -> Result<GeneratedC, crate::BackendError> {
    let lexed = lex_str(source);
    assert!(lexed.diagnostics.is_empty(), "{:?}", lexed.diagnostics);
    let parsed = parse(source, lexed.tokens, lexed.mode, lexed.diagnostic_locale);
    assert!(parsed.diagnostics.is_empty(), "{:?}", parsed.diagnostics);
    let output = analyze(&parsed.program, lexed.diagnostic_locale);
    assert!(!output.diagnostics.has_errors(), "{:?}", output.diagnostics);
    let prelude = PreludeProgram::load().expect("prelude");
    let file = SourceFile::new(name, source);
    generate(CodegenInput {
        program: &output.program,
        symbols: &output.symbols,
        types: &output.types,
        prelude: &prelude,
        source: &file,
        sources: None,
        native_headers: &[],
    })
}

fn private_name(name: &str) -> String {
    let digest = crate::sha256_hex(b"local:main");
    format!("ec_m_{}_{}_p", &digest[..12], name)
}

fn generated(source: &str) -> GeneratedC {
    generate_source(source).expect("generation")
}

fn generate_with_limits_source(
    source: &str,
    limits: crate::CodegenLimits,
) -> Result<GeneratedC, crate::BackendError> {
    let lexed = lex_str(source);
    assert!(lexed.diagnostics.is_empty(), "{:?}", lexed.diagnostics);
    let parsed = parse(source, lexed.tokens, lexed.mode, lexed.diagnostic_locale);
    assert!(parsed.diagnostics.is_empty(), "{:?}", parsed.diagnostics);
    let output = analyze(&parsed.program, lexed.diagnostic_locale);
    assert!(!output.diagnostics.has_errors(), "{:?}", output.diagnostics);
    let prelude = PreludeProgram::load().expect("prelude");
    let file = SourceFile::new("test.e", source);
    crate::generate_with_limits(
        CodegenInput {
            program: &output.program,
            symbols: &output.symbols,
            types: &output.types,
            prelude: &prelude,
            source: &file,
            sources: None,
            native_headers: &[],
        },
        limits,
    )
}

#[test]
fn hello_generates_c17_without_manual_headers() {
    let output = generated("@lang en;\nfunction main() { display \"Hello, World!\"; return 0; }\n");
    assert!(output.has_entry_point);
    assert!(!output.entry_point_has_parameters);
    assert!(output.c_source.contains("int main(void)"));
    assert!(output.c_source.contains("_Static_assert(CHAR_BIT == 8"));
    assert!(output.c_source.contains("ec_display_string"));
    assert!(output.c_source.contains("Hello, World!"));
    assert!(output.dependencies.contains(&"stdint.h"));
    assert!(output.dependencies.contains(&"stdio.h"));
    assert!(output.dependencies.contains(&"float.h"));
    assert!(output.link_libraries.is_empty());
    assert!(!output.c_source.contains("#include \""));
}

#[test]
fn math_selects_math_runtime_and_native_library() {
    let unused =
        generated("@lang en;\n#include<math.eh>\nfunction main() { display 1; return 0; }\n");
    assert!(!unused.c_source.contains("ec_math_status"));
    assert!(unused.link_libraries.is_empty());

    let constants = generated(
        "@lang en;\n#include<math.eh>\nfunction main() { display MathPi; display MathE; return 0; }\n",
    );
    assert!(!constants.c_source.contains("ec_math_status"));
    assert!(constants.link_libraries.is_empty());

    let integers = generated(
        "@lang en;\n#include<math.eh>\nfunction main() { display MathAbs(-25); display MathMin(10, 20); define integer out = 0; if (MathTryAbs(-7, PointerAddress(out)) != MathSuccess) { return 1; } return 0; }\n",
    );
    assert!(integers.c_source.contains("ec_math_abs_i32"));
    assert!(!integers.c_source.contains("ec_math_sqrt_beginner"));
    assert!(!integers.c_source.contains("#include <math.h>"));
    assert!(integers.link_libraries.is_empty());

    let decimal = generated(
        "@lang en;\n#include<math.eh>\nfunction main() { display MathSqrt(81.0); display MathAbs(-2.5); return 0; }\n",
    );
    assert!(decimal.c_source.contains("ec_math_sqrt_beginner"));
    assert!(decimal.c_source.contains("ec_math_abs_f32"));
    assert!(decimal.c_source.contains("#include <math.h>"));
    assert_eq!(decimal.link_libraries, vec!["m"]);
    assert!(!decimal.c_source.contains("ec_file_open"));
}

#[test]
fn external_scalar_declarations_and_calls_lower_directly() {
    let output = generated(
        "@lang en;\nextern \"C\" { function integer doubler(integer value); function boolean positive(integer value) symbol \"native_positive\"; function void notify(integer value); }\nfunction main() { display doubler(21); display positive(3); notify(1); return 0; }\n",
    );
    assert!(output.c_source.contains("extern int32_t doubler(int32_t);"));
    assert!(output
        .c_source
        .contains("extern bool native_positive(int32_t);"));
    assert!(output.c_source.contains("extern void notify(int32_t);"));
    assert!(output.c_source.contains("doubler(ec_t_"));
    assert!(output.c_source.contains("native_positive(ec_t_"));
    assert!(output.c_source.contains("notify(ec_t_"));
    assert!(output.link_libraries.is_empty());
    assert!(!output.c_source.contains("ec_memory_allocate_core"));
}

#[test]
fn generated_c_is_ascii_even_for_french_and_emoji_sources() {
    let output =
        generated("@lang fr;\nfonction principal() { afficher \"Bonjour é😀\"; returner 0; }\n");
    assert!(output.c_source.is_ascii(), "non-ASCII generated C");
    assert!(output.c_source.contains("\\303\\251"));
}

#[test]
fn c_string_escaping_neutralizes_all_nine_trigraph_sequences() {
    let trigraphs = "??=??/??'??(??)??!??<??>??-";
    let escaped = crate::c_string_contents(trigraphs);
    assert_eq!(
        escaped,
        r"\077\077=\077\077/\077\077'\077\077(\077\077)\077\077!\077\077<\077\077>\077\077-"
    );
    assert!(!escaped.contains("??"));
}

#[test]
fn native_string_literals_preserve_question_marks_and_embedded_bytes() {
    let output = generated(
        "@lang en;\nfunction main() { display \"??=??/??'??(??)??!??<??>??-\"; display \"q:? \\\" \\\\ a\\0b\"; return 0; }\n",
    );
    assert!(output.c_source.contains(
        r"\077\077=\077\077/\077\077'\077\077(\077\077)\077\077!\077\077<\077\077>\077\077-"
    ));
    assert!(output.c_source.contains(r"\077"));
    assert!(output.c_source.contains("\\\""));
    assert!(output.c_source.contains("\\\\"));
    assert!(output.c_source.contains("\\000"));
    assert!(output.c_source.is_ascii());
}

#[test]
fn user_controlled_paths_never_raw_text_in_generated_comments() {
    let output = generate_named_source(
        "@lang en;\nfunction main() { display \"safe\"; return 0; }\n",
        "dir*/weird \"name\" \\ café.e",
    )
    .expect("generation");
    assert!(!output.c_source.contains("EC source:"));
    for line in output.c_source.lines() {
        if line.trim_start().starts_with("/*") {
            assert!(
                !line.contains("dir*/weird"),
                "unsafe generated comment: {line}"
            );
        }
    }
    assert!(output.c_source.contains("#line"));
    assert!(output.c_source.contains("\\\"name\\\""));
    assert!(output.c_source.is_ascii());
}

#[test]
fn decimal_literals_use_binary32_suffix_and_double_uses_binary64() {
    let output = generated(
        "@lang en;\nfunction main() { define decimal d = 0.1; define double x = 0.1; display d; display x; return 0; }\n",
    );
    assert!(output.c_source.contains("1e-1f"), "{}", output.c_source);
    assert!(output.c_source.contains("double ec_v_12 = 1e-1;"));
    assert!(!output.c_source.contains("((float)0.1)"));
}

#[test]
fn generation_is_deterministic() {
    let source = "@lang fr;\nfonction principal() { afficher \"Bonjour\"; returner 0; }\n";
    let first = generated(source);
    let second = generated(source);
    assert_eq!(first.c_source, second.c_source);
    assert_eq!(first.dependencies, second.dependencies);
}

#[test]
fn string_literals_preserve_utf8_and_embedded_nul() {
    let output = generated("@lang en;\nfunction main() { display \"a\\0é😀\"; return 0; }\n");
    assert!(output.c_source.contains("\\000"));
    assert!(output.c_source.contains("\\303\\251"));
    assert!(output.c_source.contains("\\360\\237\\230\\200"));
    assert!(output
        .c_source
        .contains("\"a\\000\\303\\251\\360\\237\\230\\200\", 8"));
}

#[test]
fn pointers_lower_to_typed_address_and_dereference() {
    let output = generated(
        "@lang en;\nfunction main() { define integer age = 19; define Pointer<integer> p = PointerAddress(age); PointerValue(p) = 25; display age; return 0; }\n",
    );
    assert!(output.c_source.contains("int32_t* ec_v_"));
    assert!(output.c_source.contains("(&ec_v_"));
    assert!(output.c_source.contains("(*ec_t_"));
}

#[test]
fn evaluation_order_is_materialized_left_to_right() {
    let output = generated(
        "@lang en;\nfunction integer first() { display 1; return 1; }\nfunction integer second() { display 2; return 2; }\nfunction main() { display first() + second(); return 0; }\n",
    );
    let first = output
        .c_source
        .find(&format!("ec_t_0 = {}", private_name("first")))
        .expect("first temp");
    let second = output
        .c_source
        .find(&format!("ec_t_1 = {}", private_name("second")))
        .expect("second temp");
    assert!(first < second, "{}", output.c_source);
}

#[test]
fn unresolved_includes_are_rejected() {
    let error = generate_source("@lang en;\n#include<missing.eh>\nfunction main() { return 0; }\n")
        .expect_err("include");
    assert_eq!(error.code, "E-C0001");
    assert!(error.message.contains("missing.eh"));
}

#[test]
fn entry_point_arguments_are_rejected_not_discarded() {
    let error = generate_source(
        "@lang en;\nfunction main(integer argumentC, string argumentV[]) { return 0; }\n",
    )
    .expect_err("arguments");
    assert_eq!(error.code, "E-C0003");
}

#[test]
fn array_parameters_are_rejected_by_semantic_analysis() {
    let source = "@lang en;\nfunction void helper(string values[]) { display values; }\nfunction main() { return 0; }\n";
    let lexed = lex_str(source);
    let parsed = parse(source, lexed.tokens, lexed.mode, lexed.diagnostic_locale);
    let output = analyze(&parsed.program, lexed.diagnostic_locale);
    assert!(output.diagnostics.has_errors());
    assert!(output
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "E-T0032"));
}

#[test]
fn signed_minimum_literals_avoid_unsigned_unary_minus_in_c() {
    let output = generated(
        "@lang en;\nfunction main() { define short s = -32768; define integer i = -2147483648; define long l = -9223372036854775808; display s; display i; display l; return 0; }\n",
    );
    assert!(output.c_source.contains("INT16_MIN"));
    assert!(output.c_source.contains("INT32_MIN"));
    assert!(output.c_source.contains("INT64_MIN"));
}

#[test]
fn binary32_expressions_use_float_temporaries_and_float_helpers() {
    let output = generated(
        "@lang en;\nfunction main() { define integer result = convert<integer>((convert<decimal>(16777216) + 1.0) - convert<decimal>(16777216)); display result; return 0; }\n",
    );
    assert!(
        output.c_source.contains("float ec_t_"),
        "{}",
        output.c_source
    );
    assert!(output.c_source.contains("ec_add_f32"));
    assert!(output.c_source.contains("ec_sub_f32"));
    assert!(!output.c_source.contains("ec_add_f64(ec_t_"));
}

#[test]
fn primitive_mapping_matches_the_specification() {
    assert_eq!(crate::primitive_c_type(Primitive::Byte), "uint8_t");
    assert_eq!(crate::primitive_c_type(Primitive::Short), "int16_t");
    assert_eq!(crate::primitive_c_type(Primitive::Integer), "int32_t");
    assert_eq!(crate::primitive_c_type(Primitive::Long), "int64_t");
    assert_eq!(crate::primitive_c_type(Primitive::Decimal), "float");
    assert_eq!(crate::primitive_c_type(Primitive::Double), "double");
    assert_eq!(crate::primitive_c_type(Primitive::Boolean), "bool");
    assert_eq!(crate::primitive_c_type(Primitive::Character), "uint32_t");
    assert_eq!(crate::primitive_c_type(Primitive::String), "ec_string");
    assert_eq!(crate::primitive_c_type(Primitive::Void), "void");
}

#[test]
fn control_flow_lowers_to_structured_c17() {
    let output = generated(
        "@lang en;\n\
         function integer fact(integer n) { define integer r = 1; for (define integer i = 2; i <= n; i = i + 1) { if (i == 3) { continue; } r = r * i; } return r; }\n\
         function main() { define integer i = 0; while (i < 2) { i = i + 1; } do { i = i - 1; } while (i > 0); display fact(4); return 0; }\n",
    );
    assert!(output.c_source.contains("for (;;) {"));
    assert!(output.c_source.contains("if (ec_t_"));
    assert!(output.c_source.contains("ec_loop_continue_0: ;"));
    assert!(output.c_source.contains("goto ec_loop_continue_0;"));
    assert!(!output.c_source.contains("while (1)"));
}

#[test]
fn short_circuit_right_operand_is_lowered_inside_a_guard() {
    let output = generated(
        "@lang en;\n\
         function boolean boom() { define integer zero = 0; display 1 / zero; return true; }\n\
         function main() { display false and boom(); display true or boom(); return 0; }\n",
    );
    let false_guard = output
        .c_source
        .find("if (ec_t_")
        .expect("short-circuit guard");
    let boom_call = output.c_source[false_guard..]
        .find(&private_name("boom"))
        .expect("right operand call");
    assert!(boom_call > 0, "right operand was lowered before the guard");
    assert!(output.c_source.contains("if (!ec_t_"));
}

#[test]
fn comparison_conditions_do_not_emit_redundant_equality_parentheses() {
    let output = generated("@lang en;\nfunction main() { if (1 == 1) { display 1; } return 0; }\n");
    assert!(!output.c_source.contains("if ((ec_t_"));
    assert!(output.c_source.contains("if (ec_t_"));
}

#[test]
fn control_flow_generation_is_deterministic() {
    let source = "@lang en;\nfunction main() { define integer i = 0; for (; i < 2; i = i + 1) { if (i == 1) { continue; } display i; } return 0; }\n";
    let first = generated(source);
    let second = generated(source);
    assert_eq!(first.c_source, second.c_source);
}

#[test]
fn unreachable_source_statements_are_not_emitted() {
    let output = generated(
        "@lang en;\nfunction integer example() { return 10; display \"Unreachable\"; }\nfunction main() { display example(); return 0; }\n",
    );
    assert!(!output.c_source.contains("Unreachable"));
}

#[test]
fn arrays_and_structures_lower_to_c17_declarators_and_checks() {
    let output = generated(
        r#"@lang en;
struct Point { integer x; integer y; integer marks[2]; }
function main() {
    define integer values[3] = {10, 20, 30};
    define Point point = {1, 2, {7, 8}};
    define Point points[2];
    define integer index = 1;
    points[0] = point;
    values[index] = points[0].marks[1];
    return values[index];
}
"#,
    );
    let c = output.c_source;
    assert!(c.contains("typedef struct ec_m_struct_Point"));
    assert!(c.contains("ec_m_array_"));
    assert!(c.contains("ec_m_struct_Point"));
    assert!(c.contains("int32_t ec_v_"));
    assert!(c.contains("ec_m_array_"));
    assert!(c.contains("_Static_assert(sizeof(ec_m_array_"));
    assert!(c.contains("_Static_assert(_Alignof(ec_m_array_"));
    assert!(c.contains("_Static_assert(offsetof(ec_m_array_"));
    assert!(c.contains("= {0};"));
    assert!(c.contains("ec_check_index("));
    assert!(c.contains(".ec_f_2_marks)"));
    assert!(c.contains("ec_check_index((int64_t)"));
}

#[test]
fn aggregate_parameters_and_returns_lower_by_value() {
    let output = generated(
        "@lang en;\nstruct Point { integer x; }\nfunction Point copy(Point value) { return value; }\nfunction main() { define Point p = {1}; define Point q = copy(p); display q.x; return 0; }\n",
    );
    assert!(output
        .c_source
        .contains(&format!("ec_m_struct_Point {}", private_name("copy"))));
    assert!(output.c_source.contains("ec_m_struct_Point ec_v_"));
}

#[test]
fn simplified_loops_lower_to_checked_range_iteration() {
    let output = generated(
        r#"@lang en;
function main() {
    loop (from 0 to 4) {
        if (counter == 2) { continue; }
        display counter;
    }
    return 0;
}
"#,
    );
    let c = output.c_source;
    assert!(c.contains("ec_check_step_i32("));
    assert!(c.contains("ec_step_fits_i32("));
    assert!(c.contains("for (;;) {"));
    assert!(c.contains("? (ec_v_"));
    assert!(c.contains("goto ec_loop_continue_"));
    assert!(c.contains("ec_loop_continue_"));
}

#[test]
fn cumulative_function_storage_has_a_controlled_backend_limit() {
    let source = "@lang en;\nfunction main() { define byte a[60000]; define byte b[60000]; define byte c[60000]; define byte d[60000]; define byte e[60000]; return 0; }\n";
    let error = generate_source(source).expect_err("storage limit");
    assert_eq!(error.code, "E-C0009");
    assert!(error.message.contains("local storage"));
}

#[test]
fn aggregate_layout_size_accounts_for_padding() {
    let output = generated(
        "@lang en;\nstruct Mixed { byte first; integer second; short third; }\nfunction main() { display 1; return 0; }\n",
    );
    let c = output.c_source;
    assert!(c.contains("_Static_assert(sizeof(ec_m_struct_Mixed) == 12"));
    assert!(c.contains("_Static_assert(_Alignof(ec_m_struct_Mixed) == 4"));
    assert!(c.contains("offsetof(ec_m_struct_Mixed, ec_f_0_first) == 0"));
    assert!(c.contains("offsetof(ec_m_struct_Mixed, ec_f_1_second) == 4"));
    assert!(c.contains("offsetof(ec_m_struct_Mixed, ec_f_2_third) == 8"));
}

#[test]
fn storage_location_checks_precede_rhs_side_effects() {
    let output = generated(
        r#"@lang en;
function integer first() { return 0; }
function integer second() { return 1; }
function main() {
    define integer values[2] = {10, 20};
    values[first()] = second();
    display values[0];
    return 0;
}
"#,
    );
    let main = output
        .c_source
        .rsplit("int main(void)")
        .next()
        .expect("main");
    let check = main.find("ec_check_index").expect("bounds check");
    let rhs = main.find(&private_name("second")).expect("rhs call");
    assert!(check < rhs, "bounds check must precede RHS evaluation");
}

#[test]
fn aggregate_initializers_lower_to_ordered_assignments() {
    let output = generated(
        r#"@lang en;
struct Pair { integer first; integer second; }
function integer first() { return 1; }
function integer second() { return 2; }
function main() {
    define Pair pair = {first(), second()};
    define integer values[2] = {first(), second()};
    return 0;
}
"#,
    );
    let main = output
        .c_source
        .rsplit("int main(void)")
        .next()
        .expect("main");
    let first = main.find(&private_name("first")).expect("first");
    let second = main.find(&private_name("second")).expect("second");
    assert!(first < second);
    assert!(!main.contains("= { ec_fn_first_"));
    assert!(main.contains("ec_v_") && main.contains("= {0};"));
}

#[test]
fn fixed_arrays_lower_to_wrapper_structs_for_value_semantics() {
    let output = generated(
        r#"@lang en;
struct Point { integer x; }
function integer[3] make(integer value) {
    define integer values[3] = {value, value, value};
    return values;
}
function integer first(integer values[3]) { return values[0]; }
function main() {
    define integer values[3] = make(1);
    define integer copy[3] = values;
    display first(copy);
    return 0;
}
"#,
    );
    let c = output.c_source;
    assert!(c.contains("typedef struct {\n    int32_t data[3];\n} ec_m_array_"));
    assert!(c.contains("ec_m_array_"));
    assert!(c.contains(&format!(" {}", private_name("make"))));
    assert!(c.contains(&format!(" {}", private_name("first"))));
    assert!(c.contains(".data["));
}

#[test]
fn named_initializers_and_aggregate_addresses_lower_explicitly() {
    let output = generated(
        r#"@lang en;
struct Point { integer x; integer y; }
function main() {
    define Point point = Point { y: 2, x: 1 };
    define Pointer<integer> field = PointerAddress(point.y);
    define Pointer<integer> element = PointerAddress(point.x);
    PointerValue(field) = 3;
    display point.x + point.y + PointerValue(element);
    return 0;
}
"#,
    );
    let main = output
        .c_source
        .rsplit("int main(void)")
        .next()
        .expect("main");
    assert!(main.contains("= {0};"));
    assert!(main.contains(".ec_f_1_y ="));
    assert!(main.contains(".ec_f_0_x ="));
    let y = main.find(".ec_f_1_y =");
    let x = main.find(".ec_f_0_x =");
    assert!(y < x, "named fields must be materialized in source order");
    assert!(main.contains("&((ec_v_"));
    assert!(main.contains(".ec_f_1_y)"));
}

#[test]
fn generated_c_budget_fails_closed_without_returning_truncated_output() {
    let source = "@lang en;\nfunction main() { display \"budget\"; return 0; }\n";
    let error = generate_with_limits_source(
        source,
        crate::CodegenLimits {
            generated_c_bytes: 512,
            function_storage_bytes: 64 * 1024,
        },
    )
    .expect_err("tiny output budget");
    assert_eq!(error.code, "E-C0010");
    assert!(error.message.contains("512"), "{}", error.message);
}

#[test]
fn function_storage_budget_is_test_configurable_and_checked() {
    let source = "@lang en;\nfunction main() { define byte values[64]; return 0; }\n";
    let error = generate_with_limits_source(
        source,
        crate::CodegenLimits {
            generated_c_bytes: 1024 * 1024,
            function_storage_bytes: 8,
        },
    )
    .expect_err("tiny storage budget");
    assert_eq!(error.code, "E-C0009");
    assert!(error.message.contains("8 bytes"), "{}", error.message);
}

#[test]
fn output_budget_is_shared_across_functions_and_reports_the_limit() {
    let source = "@lang en;\nfunction integer one() { return 1; }\nfunction main() { display one(); return 0; }\n";
    let error = generate_with_limits_source(
        source,
        crate::CodegenLimits {
            generated_c_bytes: 2048,
            function_storage_bytes: 64 * 1024,
        },
    )
    .expect_err("shared output budget");
    assert_eq!(error.code, "E-C0010");
}

#[test]
fn null_literals_and_comparisons_lower_to_standard_c17_null() {
    let output = generated(
        "@lang en;\nfunction main() { define Pointer<integer> p = null; if (p == null) { display \"empty\"; } if (null != p) { display \"unexpected\"; } return 0; }\n",
    );
    let c = output.c_source;
    assert!(c.contains("ec_v_"));
    assert_eq!(c.matches("= NULL;").count(), 3, "{c}");
    assert!(c.contains("== ec_t_"), "{c}");
    assert!(!c.contains("= (int32_t)0"));
}

#[test]
fn every_pointer_dereference_emits_a_mandatory_null_guard() {
    let output = generated(
        r#"@lang en;
function main() {
    define integer age = 25;
    define Pointer<integer> p = PointerAddress(age);
    display PointerValue(p);
    PointerValue(p) = 30;
    return 0;
}
"#,
    );
    let c = output.c_source;
    assert!(c.contains("ec_null_check((void*)"));
    assert!(c.contains("E-R0012") || c.contains("NULL"));
    assert_eq!(c.matches("ec_null_check((void*)").count(), 2, "{c}");
}

#[test]
fn pointer_assignment_checks_the_destination_before_rhs_side_effects() {
    let output = generated(
        r#"@lang en;
function Pointer<integer> getNull() { return null; }
function integer sideEffect() { display 99; return 7; }
function main() { PointerValue(getNull()) = sideEffect(); return 0; }
"#,
    );
    let c = output.c_source;
    let main = c.rsplit("int main(void)").next().expect("main");
    let check = main.find("ec_null_check((void*)").expect("null check");
    let side = main
        .find(&private_name("sideEffect"))
        .expect("side effect call");
    assert!(check < side, "null check must precede RHS:\n{main}");
}

#[test]
fn memory_module_runtime_is_emitted_once_and_only_when_imported() {
    let plain = generated("@lang en;\nfunction main() { display 1; return 0; }\n");
    assert!(!plain.c_source.contains("ec_memory_allocate"));
    assert!(!plain.c_source.contains("elib.memory"));

    let memory = generated(
        r#"@lang en;
#include<memory.eh>
function main() {
    define Pointer<integer> value = MemoryAllocate<integer>(1);
    value = MemoryReallocate<integer>(value, 2);
    MemoryFree(value);
    return 0;
}
"#,
    );
    assert_eq!(memory.c_source.matches("ec_memory_allocate(").count(), 3);
    assert!(memory
        .c_source
        .contains("EC memory module runtime (elib.memory)"));
    assert!(memory.c_source.contains("ec_memory_record"));
    assert!(memory.c_source.contains("ec_memory_reallocate("));
    assert!(memory.c_source.contains("ec_memory_free("));
    assert!(memory.c_source.contains("EC_R_INVALID_MEMORY_RELEASE"));
    assert!(memory.c_source.contains("\"integer\""));
    assert!(memory.c_source.contains("UINT64_C("));

    let french = generated(
        "@lang fr;\n#inclure<memoire.eh>\nfonction principal() { definir Pointeur<entier> valeur = MemoireAllouer<entier>(1); MemoireLiberer(valeur); returner 0; }\n",
    );
    assert!(french
        .c_source
        .contains("EC memory module runtime (elib.memory)"));
    assert_eq!(french.c_source.matches("ec_memory_allocate(").count(), 3);
}

#[test]
fn memory_reallocation_lowers_pointer_and_count_once_in_order() {
    let output = generated(
        r#"@lang en;
#include<memory.eh>
function integer counted() { return 2; }
function main() {
    define Pointer<integer> value = MemoryAllocate<integer>(1);
    value = MemoryReallocate<integer>(value, counted());
    MemoryFree(value);
    return 0;
}
"#,
    );
    let reallocation = output
        .c_source
        .lines()
        .find(|line| line.contains("ec_memory_reallocate(") && line.contains("((int32_t*)"))
        .expect("reallocation call");
    assert!(reallocation.contains("(int64_t)("), "{reallocation}");
    assert!(reallocation.contains("ec_t_"), "{reallocation}");
    assert!(output.c_source.matches("ec_t_").count() >= 3);
}

#[test]
fn allocation_identities_are_nominal_and_not_textual_hashes() {
    let output = generated(
        r#"@lang en;
#include<memory.eh>
struct First { integer value; }
struct Second { integer value; }
function main() {
    define Pointer<First> first = MemoryAllocate<First>(1);
    define Pointer<Second> second = MemoryAllocate<Second>(1);
    MemoryFree(first);
    MemoryFree(second);
    return 0;
}
"#,
    );
    let mut tags = Vec::new();
    for line in output.c_source.lines() {
        if !line.contains("ec_memory_allocate(") || !line.contains("UINT64_C(") {
            continue;
        }
        let start = line.find("UINT64_C(").expect("tag") + "UINT64_C(".len();
        let end = line[start..].find(')').expect("tag end") + start;
        tags.push(line[start..end].to_string());
    }
    assert_eq!(tags.len(), 2, "two allocation calls: {tags:?}");
    assert_ne!(
        tags[0], tags[1],
        "structurally identical nominal structures must have distinct identities"
    );
    assert!(!output.c_source.contains("struct First {value:integer}"));
}

#[test]
fn recursive_structures_emit_forward_typedefs_and_layout_assertions() {
    let output = generated(
        r#"@lang en;
struct Node {
    integer value;
    Pointer<Node> next;
}
struct Tree {
    integer value;
    Pointer<Tree> left;
    Pointer<Tree> right;
}
function main() {
    define Node node = Node { value: 1, next: null };
    define Tree tree = Tree { value: 2, left: null, right: null };
    return 0;
}
"#,
    );
    assert!(output
        .c_source
        .contains("typedef struct ec_m_struct_Node ec_m_struct_Node;"));
    assert!(output.c_source.contains("struct ec_m_struct_Node {"));
    assert!(output.c_source.contains("ec_m_struct_Node* ec_f_1_next;"));
    assert!(output
        .c_source
        .contains("_Static_assert(sizeof(ec_m_struct_Node) == 16"));
    assert!(output
        .c_source
        .contains("_Static_assert(offsetof(ec_m_struct_Node, ec_f_1_next) == 8"));
    assert!(output
        .c_source
        .contains("_Static_assert(sizeof(ec_m_struct_Tree) == 24"));
}

#[test]
fn checked_heap_indexing_lowers_to_the_registry_helper() {
    let output = generated(
        r#"@lang en;
#include<memory.eh>
function main() {
    define Pointer<integer> numbers = MemoryAllocate<integer>(3);
    if (numbers == null) { return 1; }
    numbers[0] = 10;
    numbers[2] = 30;
    display numbers[1];
    define Pointer<integer> element = PointerAddress(numbers[1]);
    PointerValue(element) = 20;
    MemoryFree(numbers);
    return 0;
}
"#,
    );
    assert!(output.c_source.contains("ec_memory_index("));
    assert!(output.c_source.contains("ec_check_index("));
    assert!(output.c_source.contains("UINT64_C("));
    assert!(output.c_source.contains("(int64_t)("));

    let fixed = generated(
        "@lang en;\nfunction main() { define integer values[2] = {1, 2}; display values[1]; return 0; }\n",
    );
    assert!(!fixed.c_source.contains("ec_memory_index("));
    assert!(fixed.c_source.contains(".data["));
}

#[test]
fn pointer_array_wrappers_emit_pointer_layout_assertions() {
    let output = generated(
        r#"@lang en;
function main() {
    define Pointer<integer> refs[3] = { null, null, null };
    define integer value = 1;
    refs[0] = PointerAddress(value);
    return 0;
}
"#,
    );
    assert!(output.c_source.contains("int32_t* data[3];"));
    assert!(output.c_source.contains("} ec_m_array_"));
    assert!(output
        .c_source
        .contains("_Static_assert(sizeof(ec_m_array_"));
    assert!(output
        .c_source
        .contains("_Static_assert(_Alignof(ec_m_array_"));
    assert!(!output.c_source.contains("ec_memory_index("));
}

#[test]
fn module_identity_normalization_rejects_escape_and_absolute_paths() {
    assert_eq!(
        crate::normalize_module_identity("local:dir\\calc").expect("normalized"),
        "local:dir/calc"
    );
    assert_eq!(
        crate::normalize_module_identity("local:./dir//calc").expect("normalized"),
        "local:dir/calc"
    );
    for escaped in [
        "/absolute/calc",
        "C:/absolute/calc",
        "../calc",
        "local:../calc",
    ] {
        assert!(
            crate::normalize_module_identity(escaped).is_err(),
            "{escaped}"
        );
    }
}
