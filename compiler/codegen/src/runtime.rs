//! Generated runtime support for checked arithmetic, conversions, display and
//! localized runtime diagnostics.
//!
//! The runtime is emitted as C17 into the same translation unit. It uses
//! compiler overflow builtins when available and portable pre-checks
//! otherwise. The generated C never performs an overflowing signed operation
//! before reporting an error.

use ec_lexer::LanguageMode;

pub(crate) fn runtime_preamble(language: LanguageMode) -> String {
    let (true_word, false_word) = match language {
        LanguageMode::French => ("vrai", "faux"),
        LanguageMode::English => ("true", "false"),
    };
    let messages = match language {
        LanguageMode::French => {
            r#"        case EC_R_ADDITION_OVERFLOW: return "débordement lors de l'addition entière";
        case EC_R_SUBTRACTION_OVERFLOW: return "débordement lors de la soustraction entière";
        case EC_R_MULTIPLICATION_OVERFLOW: return "débordement lors de la multiplication entière";
        case EC_R_DIVISION_BY_ZERO: return "division entière par zéro";
        case EC_R_REMAINDER_BY_ZERO: return "reste entier par zéro";
        case EC_R_MIN_DIV_NEG_ONE: return "division du minimum signé par -1";
        case EC_R_MIN_REM_NEG_ONE: return "reste du minimum signé par -1";
        case EC_R_NEGATION_OVERFLOW: return "débordement lors de la négation entière";
        case EC_R_INVALID_CONVERSION: return "conversion hors limites ou valeur non finie";
        case EC_R_INDEX_OUT_OF_BOUNDS: return "indice de tableau hors bornes";
        case EC_R_INVALID_LOOP_STEP: return "pas de boucle invalide (doit être strictement positif)";
        case EC_R_NULL_DEREFERENCE: return "déréférencement d'un pointeur nul";
        case EC_R_INVALID_MEMORY_RELEASE: return "libération mémoire invalide";
        case EC_R_INVALID_REALLOCATION: return "réallocation mémoire invalide";
        case EC_R_INVALID_ALLOCATION: return "taille d'allocation invalide";
        case EC_R_MEMORY_REGISTRY_FAILURE: return "échec interne du registre mémoire";
        default: return "erreur d'exécution inconnue";
"#
        }
        LanguageMode::English => {
            r#"        case EC_R_ADDITION_OVERFLOW: return "integer addition overflow";
        case EC_R_SUBTRACTION_OVERFLOW: return "integer subtraction overflow";
        case EC_R_MULTIPLICATION_OVERFLOW: return "integer multiplication overflow";
        case EC_R_DIVISION_BY_ZERO: return "integer division by zero";
        case EC_R_REMAINDER_BY_ZERO: return "integer remainder by zero";
        case EC_R_MIN_DIV_NEG_ONE: return "signed minimum divided by -1";
        case EC_R_MIN_REM_NEG_ONE: return "signed minimum remainder by -1";
        case EC_R_NEGATION_OVERFLOW: return "integer negation overflow";
        case EC_R_INVALID_CONVERSION: return "conversion out of range or non-finite value";
        case EC_R_INDEX_OUT_OF_BOUNDS: return "array index out of bounds";
        case EC_R_INVALID_LOOP_STEP: return "invalid loop step (must be strictly positive)";
        case EC_R_NULL_DEREFERENCE: return "null pointer dereference";
        case EC_R_INVALID_MEMORY_RELEASE: return "invalid memory release";
        case EC_R_INVALID_REALLOCATION: return "invalid memory reallocation";
        case EC_R_INVALID_ALLOCATION: return "invalid allocation size";
        case EC_R_MEMORY_REGISTRY_FAILURE: return "internal memory registry failure";
        default: return "unknown runtime error";
"#
        }
    };

    let template = r#"/* --- EC runtime: checked arithmetic, conversions and display --- */

#if defined(_WIN32)
#include <fcntl.h>
#include <io.h>
#endif

#if defined(__GNUC__) || defined(__clang__)
#define EC_UNUSED __attribute__((unused))
#define EC_RUNTIME_FN static inline EC_UNUSED
#else
#define EC_UNUSED
/* MSVC warns about unreferenced static helpers; external linkage avoids C4505
   while the ec_ prefix keeps runtime symbols out of the user namespace. */
#define EC_RUNTIME_FN
#endif

/* Native target validation. The backend refuses to silently change EC type
   semantics on a target that does not provide the approved fixed widths and
   IEEE-754 binary32/binary64 representations. */
_Static_assert(CHAR_BIT == 8, "EC requires 8-bit bytes");
_Static_assert(sizeof(uint8_t) == 1, "EC byte requires uint8_t");
_Static_assert(sizeof(int16_t) == 2, "EC short requires int16_t");
_Static_assert(sizeof(int32_t) == 4, "EC integer requires int32_t");
_Static_assert(sizeof(int64_t) == 8, "EC long requires int64_t");
_Static_assert(sizeof(uint32_t) == 4, "EC character requires uint32_t");
_Static_assert(sizeof(float) == 4, "EC decimal requires 32-bit float");
_Static_assert(sizeof(double) == 8, "EC double requires 64-bit double");
_Static_assert(FLT_RADIX == 2, "EC decimal/double require binary floating point");
_Static_assert(FLT_MANT_DIG == 24, "EC decimal requires binary32 precision");
_Static_assert(DBL_MANT_DIG == 53, "EC double requires binary64 precision");

typedef struct {
    const char *data;
    size_t length;
} ec_string;

/* Supported native ABI: 64-bit Linux, macOS and Windows targets. */
struct ec_abi_pointer_probe { char byte; void *pointer; };
struct ec_abi_u16_probe { char byte; uint16_t value; };
struct ec_abi_u32_probe { char byte; uint32_t value; };
struct ec_abi_u64_probe { char byte; uint64_t value; };
struct ec_abi_float_probe { char byte; float value; };
struct ec_abi_double_probe { char byte; double value; };

_Static_assert(sizeof(void *) == 8, "EC native ABI requires 64-bit pointers");
_Static_assert(sizeof(size_t) == 8, "EC native ABI requires 64-bit size_t");
_Static_assert(_Alignof(uint8_t) == 1, "EC byte ABI requires 1-byte alignment");
_Static_assert(_Alignof(int16_t) == 2, "EC short ABI requires 2-byte alignment");
_Static_assert(_Alignof(int32_t) == 4, "EC integer ABI requires 4-byte alignment");
_Static_assert(_Alignof(int64_t) == 8, "EC long ABI requires 8-byte alignment");
_Static_assert(_Alignof(uint32_t) == 4, "EC character ABI requires 4-byte alignment");
_Static_assert(_Alignof(float) == 4, "EC decimal ABI requires 4-byte alignment");
_Static_assert(_Alignof(double) == 8, "EC double ABI requires 8-byte alignment");
_Static_assert(sizeof(bool) == 1, "EC boolean requires a 1-byte representation");
_Static_assert(_Alignof(bool) == 1, "EC boolean requires 1-byte alignment");
_Static_assert(offsetof(struct ec_abi_pointer_probe, pointer) == 8,
               "EC native ABI requires 8-byte pointer alignment");
_Static_assert(offsetof(struct ec_abi_u16_probe, value) == 2,
               "EC native ABI requires 2-byte uint16_t alignment");
_Static_assert(offsetof(struct ec_abi_u32_probe, value) == 4,
               "EC native ABI requires 4-byte uint32_t alignment");
_Static_assert(offsetof(struct ec_abi_u64_probe, value) == 8,
               "EC native ABI requires 8-byte uint64_t alignment");
_Static_assert(offsetof(struct ec_abi_float_probe, value) == 4,
               "EC native ABI requires 4-byte float alignment");
_Static_assert(offsetof(struct ec_abi_double_probe, value) == 8,
               "EC native ABI requires 8-byte double alignment");
_Static_assert(sizeof(ec_string) == 16, "EC string ABI requires 16 bytes");
_Static_assert(_Alignof(ec_string) == 8, "EC string ABI requires 8-byte alignment");
_Static_assert(offsetof(ec_string, length) == 8,
               "EC string ABI requires an 8-byte length offset");

EC_RUNTIME_FN void ec_init_runtime(void) {
#if defined(_WIN32)
    /* Exact byte output: prevent CRLF translation for strings and embedded NUL. */
    (void)_setmode(_fileno(stdout), _O_BINARY);
#endif
}

EC_RUNTIME_FN ec_string ec_make_string(const char *data, size_t length) {
    ec_string value;
    value.data = data;
    value.length = length;
    return value;
}

enum {
    EC_R_ADDITION_OVERFLOW = 1,
    EC_R_SUBTRACTION_OVERFLOW,
    EC_R_MULTIPLICATION_OVERFLOW,
    EC_R_DIVISION_BY_ZERO,
    EC_R_REMAINDER_BY_ZERO,
    EC_R_MIN_DIV_NEG_ONE,
    EC_R_MIN_REM_NEG_ONE,
    EC_R_NEGATION_OVERFLOW,
    EC_R_INVALID_CONVERSION,
    EC_R_INDEX_OUT_OF_BOUNDS,
    EC_R_INVALID_LOOP_STEP,
    EC_R_NULL_DEREFERENCE,
    EC_R_INVALID_MEMORY_RELEASE,
    EC_R_INVALID_REALLOCATION,
    EC_R_INVALID_ALLOCATION,
    EC_R_MEMORY_REGISTRY_FAILURE
};

EC_RUNTIME_FN const char *ec_runtime_code(int code) {
    switch (code) {
        case EC_R_ADDITION_OVERFLOW: return "E-R0001";
        case EC_R_SUBTRACTION_OVERFLOW: return "E-R0002";
        case EC_R_MULTIPLICATION_OVERFLOW: return "E-R0003";
        case EC_R_DIVISION_BY_ZERO: return "E-R0004";
        case EC_R_REMAINDER_BY_ZERO: return "E-R0005";
        case EC_R_MIN_DIV_NEG_ONE: return "E-R0006";
        case EC_R_MIN_REM_NEG_ONE: return "E-R0007";
        case EC_R_NEGATION_OVERFLOW: return "E-R0008";
        case EC_R_INVALID_CONVERSION: return "E-R0009";
        case EC_R_INDEX_OUT_OF_BOUNDS: return "E-R0010";
        case EC_R_INVALID_LOOP_STEP: return "E-R0011";
        case EC_R_NULL_DEREFERENCE: return "E-R0012";
        case EC_R_INVALID_MEMORY_RELEASE: return "E-R0013";
        case EC_R_INVALID_REALLOCATION: return "E-R0014";
        case EC_R_INVALID_ALLOCATION: return "E-R0015";
        case EC_R_MEMORY_REGISTRY_FAILURE: return "E-R0016";
        default: return "E-R9999";
    }
}

EC_RUNTIME_FN const char *ec_runtime_message(int code) {
    switch (code) {
/*@MESSAGES@*/    }
}

EC_RUNTIME_FN void ec_runtime_fail(int code, const char *file, int line) {
    fprintf(stderr, "%s:%d: runtime error[%s]: %s\n",
            file, line, ec_runtime_code(code), ec_runtime_message(code));
    exit(1);
}

EC_RUNTIME_FN size_t ec_check_index(int64_t index, size_t length,
                                    const char *file, int line) {
    if (index < 0 || (uint64_t)index >= (uint64_t)length) {
        ec_runtime_fail(EC_R_INDEX_OUT_OF_BOUNDS, file, line);
    }
    return (size_t)index;
}

/* Mandatory null-dereference guard. This is emitted for every dereference in
   both debug and release builds; it is a real call, not a removable assert. */
EC_RUNTIME_FN void *ec_null_check(void *pointer, const char *file, int line) {
    if (pointer == NULL) {
        ec_runtime_fail(EC_R_NULL_DEREFERENCE, file, line);
    }
    return pointer;
}

#define EC_DEFINE_STEP_CHECK(SUFFIX, TYPE) \
EC_RUNTIME_FN TYPE ec_check_step_##SUFFIX(TYPE step, const char *file, int line) { \
    if (step <= 0) { \
        ec_runtime_fail(EC_R_INVALID_LOOP_STEP, file, line); \
    } \
    return step; \
}

EC_RUNTIME_FN uint8_t ec_check_step_u8(uint8_t step, const char *file, int line) {
    if (step == 0u) {
        ec_runtime_fail(EC_R_INVALID_LOOP_STEP, file, line);
    }
    return step;
}

EC_DEFINE_STEP_CHECK(i16, int16_t)
EC_DEFINE_STEP_CHECK(i32, int32_t)
EC_DEFINE_STEP_CHECK(i64, int64_t)

#define EC_DEFINE_STEP_FITS(SUFFIX, TYPE, UTYPE) \
EC_RUNTIME_FN bool ec_step_fits_##SUFFIX(TYPE current, TYPE limit, TYPE step, \
                                         bool ascending) { \
    if (ascending) { \
        return (UTYPE)step <= (UTYPE)((UTYPE)limit - (UTYPE)current); \
    } \
    return (UTYPE)step <= (UTYPE)((UTYPE)current - (UTYPE)limit); \
}

EC_DEFINE_STEP_FITS(u8, uint8_t, uint8_t)
EC_DEFINE_STEP_FITS(i16, int16_t, uint16_t)
EC_DEFINE_STEP_FITS(i32, int32_t, uint32_t)
EC_DEFINE_STEP_FITS(i64, int64_t, uint64_t)

#define EC_HAS_BUILTIN_OVERFLOW 0
#if (defined(__GNUC__) || defined(__clang__)) && !defined(EC_FORCE_PORTABLE_ARITH)
#undef EC_HAS_BUILTIN_OVERFLOW
#define EC_HAS_BUILTIN_OVERFLOW 1
#endif

#if EC_HAS_BUILTIN_OVERFLOW
#define EC_DEFINE_SIGNED_ARITH(SUFFIX, TYPE, MINIMUM, MAXIMUM) \
EC_RUNTIME_FN TYPE ec_add_##SUFFIX(TYPE a, TYPE b, const char *file, int line) { \
    TYPE result; \
    if (__builtin_add_overflow(a, b, &result)) { \
        ec_runtime_fail(EC_R_ADDITION_OVERFLOW, file, line); \
    } \
    return result; \
} \
EC_RUNTIME_FN TYPE ec_sub_##SUFFIX(TYPE a, TYPE b, const char *file, int line) { \
    TYPE result; \
    if (__builtin_sub_overflow(a, b, &result)) { \
        ec_runtime_fail(EC_R_SUBTRACTION_OVERFLOW, file, line); \
    } \
    return result; \
} \
EC_RUNTIME_FN TYPE ec_mul_##SUFFIX(TYPE a, TYPE b, const char *file, int line) { \
    TYPE result; \
    if (__builtin_mul_overflow(a, b, &result)) { \
        ec_runtime_fail(EC_R_MULTIPLICATION_OVERFLOW, file, line); \
    } \
    return result; \
}
#else
#define EC_DEFINE_SIGNED_ARITH(SUFFIX, TYPE, MINIMUM, MAXIMUM) \
EC_RUNTIME_FN TYPE ec_add_##SUFFIX(TYPE a, TYPE b, const char *file, int line) { \
    if ((b > 0 && a > (TYPE)(MAXIMUM - b)) || (b < 0 && a < (TYPE)(MINIMUM - b))) { \
        ec_runtime_fail(EC_R_ADDITION_OVERFLOW, file, line); \
    } \
    return (TYPE)(a + b); \
} \
EC_RUNTIME_FN TYPE ec_sub_##SUFFIX(TYPE a, TYPE b, const char *file, int line) { \
    if ((b < 0 && a > (TYPE)(MAXIMUM + b)) || (b > 0 && a < (TYPE)(MINIMUM + b))) { \
        ec_runtime_fail(EC_R_SUBTRACTION_OVERFLOW, file, line); \
    } \
    return (TYPE)(a - b); \
} \
EC_RUNTIME_FN TYPE ec_mul_##SUFFIX(TYPE a, TYPE b, const char *file, int line) { \
    if (a > 0) { \
        if (b > 0) { \
            if (a > (TYPE)(MAXIMUM / b)) ec_runtime_fail(EC_R_MULTIPLICATION_OVERFLOW, file, line); \
        } else if (b < 0) { \
            if (b < (TYPE)(MINIMUM / a)) ec_runtime_fail(EC_R_MULTIPLICATION_OVERFLOW, file, line); \
        } \
    } else if (a < 0) { \
        if (b > 0) { \
            if (a < (TYPE)(MINIMUM / b)) ec_runtime_fail(EC_R_MULTIPLICATION_OVERFLOW, file, line); \
        } else if (b < 0) { \
            if (a < (TYPE)(MAXIMUM / b)) ec_runtime_fail(EC_R_MULTIPLICATION_OVERFLOW, file, line); \
        } \
    } \
    return (TYPE)(a * b); \
}
#endif

EC_DEFINE_SIGNED_ARITH(i16, int16_t, INT16_MIN, INT16_MAX)
EC_DEFINE_SIGNED_ARITH(i32, int32_t, INT32_MIN, INT32_MAX)
EC_DEFINE_SIGNED_ARITH(i64, int64_t, INT64_MIN, INT64_MAX)

EC_RUNTIME_FN uint8_t ec_add_u8(uint8_t a, uint8_t b, const char *file, int line) {
    unsigned result = (unsigned)a + (unsigned)b;
    if (result > 255u) {
        ec_runtime_fail(EC_R_ADDITION_OVERFLOW, file, line);
    }
    return (uint8_t)result;
}

EC_RUNTIME_FN uint8_t ec_sub_u8(uint8_t a, uint8_t b, const char *file, int line) {
    if (a < b) {
        ec_runtime_fail(EC_R_SUBTRACTION_OVERFLOW, file, line);
    }
    return (uint8_t)(a - b);
}

EC_RUNTIME_FN uint8_t ec_mul_u8(uint8_t a, uint8_t b, const char *file, int line) {
    unsigned result = (unsigned)a * (unsigned)b;
    if (result > 255u) {
        ec_runtime_fail(EC_R_MULTIPLICATION_OVERFLOW, file, line);
    }
    return (uint8_t)result;
}

#define EC_DEFINE_SIGNED_DIV(SUFFIX, TYPE, MINIMUM) \
EC_RUNTIME_FN TYPE ec_div_##SUFFIX(TYPE a, TYPE b, const char *file, int line) { \
    if (b == 0) ec_runtime_fail(EC_R_DIVISION_BY_ZERO, file, line); \
    if (a == (TYPE)(MINIMUM) && b == (TYPE)-1) ec_runtime_fail(EC_R_MIN_DIV_NEG_ONE, file, line); \
    return (TYPE)(a / b); \
} \
EC_RUNTIME_FN TYPE ec_rem_##SUFFIX(TYPE a, TYPE b, const char *file, int line) { \
    if (b == 0) ec_runtime_fail(EC_R_REMAINDER_BY_ZERO, file, line); \
    if (a == (TYPE)(MINIMUM) && b == (TYPE)-1) ec_runtime_fail(EC_R_MIN_REM_NEG_ONE, file, line); \
    return (TYPE)(a % b); \
}

EC_DEFINE_SIGNED_DIV(i16, int16_t, INT16_MIN)
EC_DEFINE_SIGNED_DIV(i32, int32_t, INT32_MIN)
EC_DEFINE_SIGNED_DIV(i64, int64_t, INT64_MIN)

EC_RUNTIME_FN uint8_t ec_div_u8(uint8_t a, uint8_t b, const char *file, int line) {
    if (b == 0) ec_runtime_fail(EC_R_DIVISION_BY_ZERO, file, line);
    return (uint8_t)(a / b);
}

EC_RUNTIME_FN uint8_t ec_rem_u8(uint8_t a, uint8_t b, const char *file, int line) {
    if (b == 0) ec_runtime_fail(EC_R_REMAINDER_BY_ZERO, file, line);
    return (uint8_t)(a % b);
}

#define EC_DEFINE_SIGNED_NEG(SUFFIX, TYPE, MINIMUM) \
EC_RUNTIME_FN TYPE ec_neg_##SUFFIX(TYPE value, const char *file, int line) { \
    if (value == (TYPE)(MINIMUM)) ec_runtime_fail(EC_R_NEGATION_OVERFLOW, file, line); \
    return (TYPE)(-value); \
}

EC_DEFINE_SIGNED_NEG(i16, int16_t, INT16_MIN)
EC_DEFINE_SIGNED_NEG(i32, int32_t, INT32_MIN)
EC_DEFINE_SIGNED_NEG(i64, int64_t, INT64_MIN)

EC_RUNTIME_FN uint8_t ec_neg_u8(uint8_t value, const char *file, int line) {
    if (value != 0) ec_runtime_fail(EC_R_NEGATION_OVERFLOW, file, line);
    return 0;
}

EC_RUNTIME_FN float ec_add_f32(float a, float b) { return a + b; }
EC_RUNTIME_FN float ec_sub_f32(float a, float b) { return a - b; }
EC_RUNTIME_FN float ec_mul_f32(float a, float b) { return a * b; }
EC_RUNTIME_FN float ec_div_f32(float a, float b) { return a / b; }
EC_RUNTIME_FN double ec_add_f64(double a, double b) { return a + b; }
EC_RUNTIME_FN double ec_sub_f64(double a, double b) { return a - b; }
EC_RUNTIME_FN double ec_mul_f64(double a, double b) { return a * b; }
EC_RUNTIME_FN double ec_div_f64(double a, double b) { return a / b; }

/* Explicit narrowing conversions. Checks happen before the C cast. */
EC_RUNTIME_FN uint8_t ec_convert_i64_to_u8(int64_t value, const char *file, int line) {
    if (value < 0 || value > 255) ec_runtime_fail(EC_R_INVALID_CONVERSION, file, line);
    return (uint8_t)value;
}

EC_RUNTIME_FN int16_t ec_convert_i64_to_i16(int64_t value, const char *file, int line) {
    if (value < INT16_MIN || value > INT16_MAX) ec_runtime_fail(EC_R_INVALID_CONVERSION, file, line);
    return (int16_t)value;
}

EC_RUNTIME_FN int32_t ec_convert_i64_to_i32(int64_t value, const char *file, int line) {
    if (value < INT32_MIN || value > INT32_MAX) ec_runtime_fail(EC_R_INVALID_CONVERSION, file, line);
    return (int32_t)value;
}

EC_RUNTIME_FN int64_t ec_convert_i64_to_i64(int64_t value, const char *file, int line) {
    (void)file;
    (void)line;
    return value;
}

EC_RUNTIME_FN uint32_t ec_convert_i64_to_char(int64_t value, const char *file, int line) {
    if (value < 0 || value > 0x10FFFF || (value >= 0xD800 && value <= 0xDFFF)) {
        ec_runtime_fail(EC_R_INVALID_CONVERSION, file, line);
    }
    return (uint32_t)value;
}

EC_RUNTIME_FN uint8_t ec_convert_f64_to_u8(double value, const char *file, int line) {
    /* Validate the value that will be truncated: -0.9 truncates to 0. */
    if (!(value > -1.0 && value < 256.0)) ec_runtime_fail(EC_R_INVALID_CONVERSION, file, line);
    return (uint8_t)value;
}

EC_RUNTIME_FN int16_t ec_convert_f64_to_i16(double value, const char *file, int line) {
    if (!(value > -32769.0 && value < 32768.0)) ec_runtime_fail(EC_R_INVALID_CONVERSION, file, line);
    return (int16_t)value;
}

EC_RUNTIME_FN int32_t ec_convert_f64_to_i32(double value, const char *file, int line) {
    if (!(value > -2147483649.0 && value < 2147483648.0)) {
        ec_runtime_fail(EC_R_INVALID_CONVERSION, file, line);
    }
    return (int32_t)value;
}

EC_RUNTIME_FN int64_t ec_convert_f64_to_i64(double value, const char *file, int line) {
    if (!(value >= -9223372036854775808.0 && value < 9223372036854775808.0)) {
        ec_runtime_fail(EC_R_INVALID_CONVERSION, file, line);
    }
    return (int64_t)value;
}

/* Display. Every display call appends exactly one newline. */
EC_RUNTIME_FN void ec_display_u8(uint8_t value) {
    printf("%u\n", (unsigned)value);
}

EC_RUNTIME_FN void ec_display_i16(int16_t value) {
    printf("%" PRId16 "\n", (int)value);
}

EC_RUNTIME_FN void ec_display_i32(int32_t value) {
    printf("%" PRId32 "\n", (int32_t)value);
}

EC_RUNTIME_FN void ec_display_i64(int64_t value) {
    printf("%" PRId64 "\n", (int64_t)value);
}

EC_RUNTIME_FN void ec_display_f32(float value) {
    double widened = (double)value;
    if (widened != widened) {
        fputs("nan\n", stdout);
    } else if (widened > DBL_MAX || widened < -DBL_MAX) {
        fputs(widened < 0.0 ? "-inf\n" : "inf\n", stdout);
    } else {
        printf("%.9g\n", widened);
    }
}

EC_RUNTIME_FN void ec_display_f64(double value) {
    if (value != value) {
        fputs("nan\n", stdout);
    } else if (value > DBL_MAX || value < -DBL_MAX) {
        fputs(value < 0.0 ? "-inf\n" : "inf\n", stdout);
    } else {
        printf("%.17g\n", value);
    }
}

EC_RUNTIME_FN void ec_display_bool(bool value) {
    fputs(value ? "@TRUE@" : "@FALSE@", stdout);
    fputc('\n', stdout);
}

EC_RUNTIME_FN void ec_display_string(ec_string value) {
    if (value.length != 0u) {
        fwrite(value.data, 1, value.length, stdout);
    }
    fputc('\n', stdout);
}

EC_RUNTIME_FN void ec_write_utf8(uint32_t scalar) {
    if (scalar < 0x80u) {
        putchar((int)scalar);
    } else if (scalar < 0x800u) {
        putchar((int)(0xC0 | (scalar >> 6)));
        putchar((int)(0x80 | (scalar & 0x3F)));
    } else if (scalar < 0x10000u) {
        putchar((int)(0xE0 | (scalar >> 12)));
        putchar((int)(0x80 | ((scalar >> 6) & 0x3F)));
        putchar((int)(0x80 | (scalar & 0x3F)));
    } else {
        putchar((int)(0xF0 | (scalar >> 18)));
        putchar((int)(0x80 | ((scalar >> 12) & 0x3F)));
        putchar((int)(0x80 | ((scalar >> 6) & 0x3F)));
        putchar((int)(0x80 | (scalar & 0x3F)));
    }
}

EC_RUNTIME_FN void ec_display_char(uint32_t scalar) {
    ec_write_utf8(scalar);
    fputc('\n', stdout);
}
"#;

    template
        .replace("/*@MESSAGES@*/", &escape_non_ascii(messages))
        .replace("@TRUE@", true_word)
        .replace("@FALSE@", false_word)
}

/// Escape non-ASCII bytes in generated C string literals as fixed octal
/// sequences. This keeps generated C ASCII-clean while preserving UTF-8 output
/// on every host compiler/code page.
fn escape_non_ascii(text: &str) -> String {
    let mut out = String::new();
    for byte in text.as_bytes() {
        if *byte < 0x80 {
            out.push(*byte as char);
        } else {
            out.push_str(&format!("\\{byte:03o}"));
        }
    }
    out
}

/// Generated ELib memory runtime. Emitted only when `elib.memory` is imported.
pub(crate) fn memory_runtime(language: LanguageMode) -> String {
    let leak_header = match language {
        LanguageMode::French => {
            "EC: %zu allocation(s) mémoire non libérée(s), %zu octet(s) demandé(s)"
        }
        LanguageMode::English => "EC: %zu unreleased allocation(s), %zu requested byte(s)",
    };
    let leak_more = match language {
        LanguageMode::French => "EC: ... et %zu allocation(s) supplémentaire(s)",
        LanguageMode::English => "EC: ... and %zu more allocation(s)",
    };
    let leak_overflow = match language {
        LanguageMode::French => {
            "EC: total des octets demandés non représentable (dépassement de size_t)"
        }
        LanguageMode::English => "EC: total requested bytes is not representable (size_t overflow)",
    };
    let byte_unit = match language {
        LanguageMode::French => "octet(s)",
        LanguageMode::English => "byte(s)",
    };
    format!(
        r#"
/* --- EC memory module runtime (elib.memory) --- */
#define EC_MEMORY_EMPTY 0u
#define EC_MEMORY_OCCUPIED 1u
#define EC_MEMORY_TOMBSTONE 2u

#define EC_MEMORY_FAULT_REGISTRY 1
#define EC_MEMORY_FAULT_USER_ALLOC 2
#define EC_MEMORY_FAULT_USER_REALLOC 3

typedef struct {{
    void *base;
    size_t size;
    size_t count;
    size_t element_size;
    size_t alignment;
    uint64_t type_identity;
    const char *type_name;
    const char *file;
    int line;
}} ec_memory_record;

typedef struct {{
    ec_memory_record record;
    unsigned char state;
}} ec_memory_slot;

static ec_memory_slot *ec_memory_slots = NULL;
static size_t ec_memory_capacity = 0;
static size_t ec_memory_length = 0;
static size_t ec_memory_tombstones = 0;
#if defined(EC_DEBUG) && EC_DEBUG
static int ec_memory_atexit_registered = 0;
#endif

#if defined(EC_MEMORY_TEST_FAULTS) && EC_MEMORY_TEST_FAULTS
static int ec_memory_test_site = 0;
static size_t ec_memory_test_remaining = 0;

EC_RUNTIME_FN void ec_memory_test_fail_next(int site, size_t count) {{
    ec_memory_test_site = site;
    ec_memory_test_remaining = count;
}}

static int ec_memory_test_should_fail(int site) {{
    if (ec_memory_test_site != site || ec_memory_test_remaining == 0) return 0;
    ec_memory_test_remaining--;
    if (ec_memory_test_remaining == 0) ec_memory_test_site = 0;
    return 1;
}}
#else
#define ec_memory_test_should_fail(site) 0
#endif

_Static_assert(sizeof(uintptr_t) == sizeof(void *),
               "EC memory registry requires uintptr_t to represent pointers");

EC_RUNTIME_FN size_t ec_memory_hash(void *base) {{
    uintptr_t value = (uintptr_t)base;
    value ^= value >> 33;
    value *= UINT64_C(0xff51afd7ed558ccd);
    value ^= value >> 33;
    value *= UINT64_C(0xc4ceb9fe1a85ec53);
    value ^= value >> 33;
    return (size_t)value;
}}

/* Transactional rehash: the old table stays valid on any failure. */
EC_RUNTIME_FN int ec_memory_rehash(size_t capacity) {{
    if (capacity < 16) capacity = 16;
    if ((capacity & (capacity - 1)) != 0) return 0;
    if (capacity < ec_memory_length) return 0;
    if (capacity > SIZE_MAX / sizeof(ec_memory_slot)) return 0;
    if (ec_memory_test_should_fail(EC_MEMORY_FAULT_REGISTRY)) return 0;
    ec_memory_slot *slots =
        (ec_memory_slot *)calloc(capacity, sizeof(ec_memory_slot));
    if (slots == NULL) return 0;
    size_t mask = capacity - 1;
    for (size_t index = 0; index < ec_memory_capacity; index++) {{
        if (ec_memory_slots[index].state != EC_MEMORY_OCCUPIED) continue;
        size_t slot = ec_memory_hash(ec_memory_slots[index].record.base) & mask;
        while (slots[slot].state == EC_MEMORY_OCCUPIED) {{
            slot = (slot + 1) & mask;
        }}
        slots[slot] = ec_memory_slots[index];
    }}
    free(ec_memory_slots);
    ec_memory_slots = slots;
    ec_memory_capacity = capacity;
    ec_memory_tombstones = 0;
    return 1;
}}

EC_RUNTIME_FN int ec_memory_ensure_capacity(size_t extra) {{
    if (extra > SIZE_MAX - ec_memory_length) return 0;
    size_t needed = ec_memory_length + extra;
    if (ec_memory_capacity == 0) {{
        size_t capacity = 16;
        while (needed > (capacity / 4) * 3) {{
            if (capacity > SIZE_MAX / 2) return 0;
            capacity *= 2;
        }}
        return ec_memory_rehash(capacity);
    }}
    if (needed > (ec_memory_capacity / 4) * 3) {{
        size_t capacity = ec_memory_capacity;
        while (needed > (capacity / 4) * 3) {{
            if (capacity > SIZE_MAX / 2) return 0;
            capacity *= 2;
        }}
        return ec_memory_rehash(capacity);
    }}
    if (ec_memory_tombstones > ec_memory_capacity / 4) {{
        return ec_memory_rehash(ec_memory_capacity);
    }}
    return 1;
}}

EC_RUNTIME_FN size_t ec_memory_find_slot(void *base) {{
    if (ec_memory_capacity == 0) return SIZE_MAX;
    size_t mask = ec_memory_capacity - 1;
    size_t index = ec_memory_hash(base) & mask;
    for (size_t probe = 0; probe < ec_memory_capacity; probe++) {{
        if (ec_memory_slots[index].state == EC_MEMORY_EMPTY) return SIZE_MAX;
        if (ec_memory_slots[index].state == EC_MEMORY_OCCUPIED &&
            ec_memory_slots[index].record.base == base) {{
            return index;
        }}
        index = (index + 1) & mask;
    }}
    return SIZE_MAX;
}}

/* Insert after capacity has been reserved. This function performs no
   fallible metadata allocation of its own. */
EC_RUNTIME_FN int ec_memory_insert_record(const ec_memory_record *record) {{
    if (!ec_memory_ensure_capacity(1)) return 0;
    size_t mask = ec_memory_capacity - 1;
    size_t index = ec_memory_hash(record->base) & mask;
    size_t tombstone = SIZE_MAX;
    for (size_t probe = 0; probe < ec_memory_capacity; probe++) {{
        unsigned char state = ec_memory_slots[index].state;
        if (state == EC_MEMORY_OCCUPIED) {{
            if (ec_memory_slots[index].record.base == record->base) return 0;
        }} else if (state == EC_MEMORY_TOMBSTONE) {{
            if (tombstone == SIZE_MAX) tombstone = index;
        }} else {{
            if (tombstone != SIZE_MAX) index = tombstone;
            ec_memory_slots[index].record = *record;
            ec_memory_slots[index].state = EC_MEMORY_OCCUPIED;
            ec_memory_length++;
            if (tombstone != SIZE_MAX) ec_memory_tombstones--;
            return 1;
        }}
        index = (index + 1) & mask;
    }}
    if (tombstone != SIZE_MAX) {{
        ec_memory_slots[tombstone].record = *record;
        ec_memory_slots[tombstone].state = EC_MEMORY_OCCUPIED;
        ec_memory_length++;
        ec_memory_tombstones--;
        return 1;
    }}
    return 0;
}}

EC_RUNTIME_FN void ec_memory_remove_slot(size_t index) {{
    ec_memory_slots[index].state = EC_MEMORY_TOMBSTONE;
    ec_memory_length--;
    ec_memory_tombstones++;
}}

EC_RUNTIME_FN int ec_memory_total_requested(size_t *total_out) {{
    size_t total = 0;
    for (size_t index = 0; index < ec_memory_capacity; index++) {{
        if (ec_memory_slots[index].state != EC_MEMORY_OCCUPIED) continue;
        size_t size = ec_memory_slots[index].record.size;
        if (size > SIZE_MAX - total) return 0;
        total += size;
    }}
    *total_out = total;
    return 1;
}}

#if defined(EC_DEBUG) && EC_DEBUG
EC_RUNTIME_FN void ec_memory_report_leaks(void) {{
    if (ec_memory_length == 0) return;
    size_t total = 0;
    if (!ec_memory_total_requested(&total)) {{
        fprintf(stderr, "{leak_overflow}\n");
    }} else {{
        fprintf(stderr, "{leak_header}\n", ec_memory_length, total);
    }}
    size_t shown = 0;
    for (size_t index = 0; index < ec_memory_capacity && shown < 8; index++) {{
        if (ec_memory_slots[index].state != EC_MEMORY_OCCUPIED) continue;
        const ec_memory_record *record = &ec_memory_slots[index].record;
        fprintf(stderr, "EC: %s:%d: %s[%zu] (%zu {byte_unit})\n",
                record->file, record->line, record->type_name,
                record->count, record->size);
        shown++;
    }}
    if (ec_memory_length > shown) {{
        fprintf(stderr, "{leak_more}\n", ec_memory_length - shown);
    }}
}}
#endif

EC_RUNTIME_FN void *ec_memory_allocate(int64_t count, size_t element_size,
                                       size_t alignment, uint64_t type_identity,
                                       const char *type_name,
                                       const char *file, int line) {{
    if (count < 0 || element_size == 0 || alignment > 8) {{
        ec_runtime_fail(EC_R_INVALID_ALLOCATION, file, line);
    }}
    if (count == 0) return NULL;
    uint64_t unsigned_count = (uint64_t)count;
    if (unsigned_count > (uint64_t)(SIZE_MAX / element_size)) {{
        ec_runtime_fail(EC_R_INVALID_ALLOCATION, file, line);
    }}
    size_t size = (size_t)unsigned_count * element_size;
    if (!ec_memory_ensure_capacity(1)) {{
        ec_runtime_fail(EC_R_MEMORY_REGISTRY_FAILURE, file, line);
    }}
    void *base = NULL;
    if (!ec_memory_test_should_fail(EC_MEMORY_FAULT_USER_ALLOC)) {{
        base = malloc(size);
    }}
    if (base == NULL) return NULL;
#if defined(EC_DEBUG) && EC_DEBUG
    if (!ec_memory_atexit_registered) {{
        if (atexit(ec_memory_report_leaks) == 0) ec_memory_atexit_registered = 1;
    }}
#endif
    ec_memory_record record;
    record.base = base;
    record.size = size;
    record.count = (size_t)unsigned_count;
    record.element_size = element_size;
    record.alignment = alignment;
    record.type_identity = type_identity;
    record.type_name = type_name;
    record.file = file;
    record.line = line;
    if (!ec_memory_insert_record(&record)) {{
        free(base);
        ec_runtime_fail(EC_R_MEMORY_REGISTRY_FAILURE, file, line);
    }}
    return base;
}}

EC_RUNTIME_FN void ec_memory_free(void *base, uint64_t type_identity,
                                  const char *file, int line) {{
    if (base == NULL) return;
    size_t index = ec_memory_find_slot(base);
    if (index == SIZE_MAX ||
        ec_memory_slots[index].record.type_identity != type_identity) {{
        ec_runtime_fail(EC_R_INVALID_MEMORY_RELEASE, file, line);
    }}
    void *owned = ec_memory_slots[index].record.base;
    ec_memory_remove_slot(index);
    free(owned);
}}

EC_RUNTIME_FN void *ec_memory_reallocate(void *base, int64_t count,
                                         size_t element_size,
                                         size_t alignment, uint64_t type_identity,
                                         const char *type_name,
                                         const char *file, int line) {{
    if (base == NULL) {{
        return ec_memory_allocate(count, element_size, alignment, type_identity,
                                  type_name, file, line);
    }}
    if (count < 0 || element_size == 0 || alignment > 8) {{
        ec_runtime_fail(EC_R_INVALID_ALLOCATION, file, line);
    }}
    size_t index = ec_memory_find_slot(base);
    if (index == SIZE_MAX ||
        ec_memory_slots[index].record.type_identity != type_identity) {{
        ec_runtime_fail(EC_R_INVALID_REALLOCATION, file, line);
    }}
    if (count == 0) {{
        ec_memory_free(base, type_identity, file, line);
        return NULL;
    }}
    uint64_t unsigned_count = (uint64_t)count;
    if (unsigned_count > (uint64_t)(SIZE_MAX / element_size)) {{
        ec_runtime_fail(EC_R_INVALID_ALLOCATION, file, line);
    }}
    size_t size = (size_t)unsigned_count * element_size;

    /* Perform any registry metadata preparation before the native realloc.
       The old record and the original allocation remain unchanged on failure.
       Compacting before the key moves guarantees insertion after a successful
       realloc needs no fallible metadata allocation. */
    if (!ec_memory_ensure_capacity(0)) {{
        ec_runtime_fail(EC_R_MEMORY_REGISTRY_FAILURE, file, line);
    }}
    if (ec_memory_tombstones > 0 &&
        ec_memory_tombstones + 1 > ec_memory_capacity / 4) {{
        if (!ec_memory_rehash(ec_memory_capacity)) {{
            ec_runtime_fail(EC_R_MEMORY_REGISTRY_FAILURE, file, line);
        }}
    }}
    void *resized = NULL;
    if (!ec_memory_test_should_fail(EC_MEMORY_FAULT_USER_REALLOC)) {{
        resized = realloc(base, size);
    }}
    if (resized == NULL) return NULL;

    if (resized == base) {{
        ec_memory_record *record = &ec_memory_slots[index].record;
        record->size = size;
        record->count = (size_t)unsigned_count;
        return resized;
    }}

    ec_memory_record record = ec_memory_slots[index].record;
    record.base = resized;
    record.size = size;
    record.count = (size_t)unsigned_count;
    record.element_size = element_size;
    record.alignment = alignment;
    record.type_identity = type_identity;
    record.type_name = type_name;
    record.file = file;
    record.line = line;
    ec_memory_remove_slot(index);
    if (!ec_memory_insert_record(&record)) {{
        ec_runtime_fail(EC_R_MEMORY_REGISTRY_FAILURE, file, line);
    }}
    return resized;
}}

#if defined(EC_MEMORY_TEST_FAULTS) && EC_MEMORY_TEST_FAULTS
EC_RUNTIME_FN int ec_memory_test_rehash(size_t capacity) {{
    return ec_memory_rehash(capacity);
}}

EC_RUNTIME_FN int ec_memory_test_reserve(size_t extra) {{
    return ec_memory_ensure_capacity(extra);
}}

EC_RUNTIME_FN int ec_memory_test_insert_sized(void *base, size_t size,
                                              uint64_t type_identity,
                                              const char *type_name) {{
    ec_memory_record record;
    record.base = base;
    record.size = size;
    record.count = size;
    record.element_size = 1;
    record.alignment = 1;
    record.type_identity = type_identity;
    record.type_name = type_name;
    record.file = "test";
    record.line = 1;
    return ec_memory_insert_record(&record);
}}

EC_RUNTIME_FN int ec_memory_test_insert(void *base, uint64_t type_identity,
                                        const char *type_name) {{
    return ec_memory_test_insert_sized(base, 1, type_identity, type_name);
}}

EC_RUNTIME_FN int ec_memory_test_remove(void *base) {{
    size_t index = ec_memory_find_slot(base);
    if (index == SIZE_MAX) return 0;
    ec_memory_remove_slot(index);
    return 1;
}}

EC_RUNTIME_FN int ec_memory_test_lookup(void *base) {{
    return ec_memory_find_slot(base) != SIZE_MAX;
}}

EC_RUNTIME_FN size_t ec_memory_test_length(void) {{
    return ec_memory_length;
}}

EC_RUNTIME_FN size_t ec_memory_test_capacity(void) {{
    return ec_memory_capacity;
}}

EC_RUNTIME_FN size_t ec_memory_test_hash(void *base) {{
    return ec_memory_hash(base);
}}

EC_RUNTIME_FN size_t ec_memory_test_size(void *base) {{
    size_t index = ec_memory_find_slot(base);
    return index == SIZE_MAX ? SIZE_MAX : ec_memory_slots[index].record.size;
}}

EC_RUNTIME_FN size_t ec_memory_test_count(void *base) {{
    size_t index = ec_memory_find_slot(base);
    return index == SIZE_MAX ? SIZE_MAX : ec_memory_slots[index].record.count;
}}

EC_RUNTIME_FN uint64_t ec_memory_test_identity(void *base) {{
    size_t index = ec_memory_find_slot(base);
    return index == SIZE_MAX ? UINT64_C(0) : ec_memory_slots[index].record.type_identity;
}}

EC_RUNTIME_FN int ec_memory_test_total(size_t *total_out) {{
    return ec_memory_total_requested(total_out);
}}
#endif
"#
    )
}
