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
        case EC_R_INVALID_HEAP_INDEX_BASE: return "base d'indexation de tas invalide ou non enregistrée";
        case EC_R_HEAP_INDEX_TYPE_MISMATCH: return "type ou disposition incompatible pour l'indexation de tas";
        case EC_R_INVALID_COLLECTION_DESCRIPTOR: return "descripteur de tableau dynamique invalide ou corrompu";
        case EC_R_INVALID_COLLECTION_LENGTH: return "longueur de tableau dynamique invalide";
        case EC_R_INVALID_MEMORY_QUERY: return "requête de taille mémoire invalide";
        case EC_R_MEMORY_SIZE_RANGE: return "taille mémoire non représentable";
        case EC_R_INVALID_MEMORY_RANGE: return "plage mémoire invalide";
        case EC_R_OVERLAPPING_COPY: return "copie mémoire avec chevauchement interdite";
        case EC_R_INVALID_MEMORY_OPERATION: return "opération mémoire étendue invalide";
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
        case EC_R_INVALID_HEAP_INDEX_BASE: return "invalid or unregistered heap indexing base";
        case EC_R_HEAP_INDEX_TYPE_MISMATCH: return "heap indexing type or layout mismatch";
        case EC_R_INVALID_COLLECTION_DESCRIPTOR: return "invalid or corrupted dynamic-array descriptor";
        case EC_R_INVALID_COLLECTION_LENGTH: return "invalid dynamic-array length";
        case EC_R_INVALID_MEMORY_QUERY: return "invalid memory size query";
        case EC_R_MEMORY_SIZE_RANGE: return "memory size is not representable";
        case EC_R_INVALID_MEMORY_RANGE: return "invalid memory range";
        case EC_R_OVERLAPPING_COPY: return "overlapping MemoryCopy is not allowed";
        case EC_R_INVALID_MEMORY_OPERATION: return "invalid extended memory operation";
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
#define EC_NORETURN __attribute__((noreturn))
#else
#define EC_UNUSED
/* MSVC warns about unreferenced static helpers; external linkage avoids C4505
   while the ec_ prefix keeps runtime symbols out of the user namespace. */
#define EC_RUNTIME_FN
#define EC_NORETURN __declspec(noreturn)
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
    EC_R_MEMORY_REGISTRY_FAILURE,
    EC_R_INVALID_HEAP_INDEX_BASE,
    EC_R_HEAP_INDEX_TYPE_MISMATCH,
    EC_R_INVALID_COLLECTION_DESCRIPTOR,
    EC_R_INVALID_COLLECTION_LENGTH,
    EC_R_INVALID_MEMORY_QUERY,
    EC_R_MEMORY_SIZE_RANGE,
    EC_R_INVALID_MEMORY_RANGE,
    EC_R_OVERLAPPING_COPY,
    EC_R_INVALID_MEMORY_OPERATION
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
        case EC_R_INVALID_HEAP_INDEX_BASE: return "E-R0017";
        case EC_R_HEAP_INDEX_TYPE_MISMATCH: return "E-R0018";
        case EC_R_INVALID_COLLECTION_DESCRIPTOR: return "E-R0019";
        case EC_R_INVALID_COLLECTION_LENGTH: return "E-R0020";
        case EC_R_INVALID_MEMORY_QUERY: return "E-R0021";
        case EC_R_MEMORY_SIZE_RANGE: return "E-R0022";
        case EC_R_INVALID_MEMORY_RANGE: return "E-R0023";
        case EC_R_OVERLAPPING_COPY: return "E-R0024";
        case EC_R_INVALID_MEMORY_OPERATION: return "E-R0025";
        default: return "E-R9999";
    }
}

EC_RUNTIME_FN const char *ec_runtime_message(int code) {
    switch (code) {
/*@MESSAGES@*/    }
}

EC_RUNTIME_FN EC_NORETURN void ec_runtime_fail(int code, const char *file,
                                               int line) {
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
    include_str!("memory_runtime.c.in")
        .replace("@LEAK_HEADER@", leak_header)
        .replace("@LEAK_MORE@", leak_more)
        .replace("@LEAK_OVERFLOW@", leak_overflow)
        .replace("@BYTE_UNIT@", byte_unit)
}

/// Restricted dynamic-array descriptor and helper runtime. The descriptor is
/// opaque to E source; all access is compiler-generated.
pub(crate) fn collection_runtime() -> &'static str {
    r#"
/* --- EC runtime: restricted dynamic arrays --- */

typedef struct {
    void *data;
    int64_t length;
    int64_t capacity;
} ec_dynarray;

_Static_assert(sizeof(ec_dynarray) == 24, "EC dynamic-array descriptor ABI mismatch");
_Static_assert(_Alignof(ec_dynarray) == 8, "EC dynamic-array descriptor alignment mismatch");
_Static_assert(offsetof(ec_dynarray, length) == 8, "EC dynamic-array length offset mismatch");
_Static_assert(offsetof(ec_dynarray, capacity) == 16, "EC dynamic-array capacity offset mismatch");

EC_RUNTIME_FN ec_dynarray ec_dyn_create(void) {
    ec_dynarray array = {0};
    return array;
}

EC_RUNTIME_FN int ec_dyn_valid(const ec_dynarray *array) {
    if (array == NULL) return 0;
    if (array->length < 0 || array->capacity < 0) return 0;
    if (array->length > array->capacity) return 0;
    if (array->capacity == 0) return array->data == NULL;
    return array->data != NULL;
}

EC_RUNTIME_FN void ec_dyn_validate(const ec_dynarray *array,
                                   const char *file, int line) {
    if (!ec_dyn_valid(array)) {
        ec_runtime_fail(EC_R_INVALID_COLLECTION_DESCRIPTOR, file, line);
    }
}

EC_RUNTIME_FN int ec_dyn_append(ec_dynarray *array, const void *value,
                                size_t element_size, size_t alignment,
                                uint64_t type_identity, const char *type_name,
                                const char *file, int line) {
    ec_dyn_validate(array, file, line);
    if (value == NULL) {
        ec_runtime_fail(EC_R_INVALID_COLLECTION_DESCRIPTOR, file, line);
    }
    if (array->length == array->capacity) {
        if (array->capacity > INT64_MAX / 2) return 0;
        int64_t capacity = array->capacity == 0 ? 1 : array->capacity * 2;
        void *data = NULL;
        int result = ec_memory_reallocate_core(array->data, capacity,
                                               element_size, alignment,
                                               type_identity, type_name,
                                               file, line, &data);
        if (result == EC_MEMORY_RESULT_INVALID_ARGUMENT ||
            result == EC_MEMORY_RESULT_INVALID_ALLOCATION) {
            ec_runtime_fail(EC_R_INVALID_COLLECTION_DESCRIPTOR, file, line);
        }
        if (result != EC_MEMORY_RESULT_OK) return 0;
        array->data = data;
        array->capacity = capacity;
    }
    memcpy((unsigned char *)array->data + (size_t)array->length * element_size,
           value, element_size);
    array->length++;
    return 1;
}

EC_RUNTIME_FN int ec_dyn_resize(ec_dynarray *array, int64_t length,
                                const void *fill, size_t element_size,
                                size_t alignment, uint64_t type_identity,
                                const char *type_name, const char *file, int line) {
    ec_dyn_validate(array, file, line);
    if (length < 0) {
        ec_runtime_fail(EC_R_INVALID_COLLECTION_LENGTH, file, line);
    }
    if (length > array->capacity) {
        int64_t capacity = array->capacity == 0 ? 1 : array->capacity;
        while (capacity < length) {
            if (capacity > INT64_MAX / 2) return 0;
            capacity *= 2;
        }
        void *data = NULL;
        int result = ec_memory_reallocate_core(array->data, capacity,
                                               element_size, alignment,
                                               type_identity, type_name,
                                               file, line, &data);
        if (result == EC_MEMORY_RESULT_INVALID_ARGUMENT ||
            result == EC_MEMORY_RESULT_INVALID_ALLOCATION) {
            ec_runtime_fail(EC_R_INVALID_COLLECTION_DESCRIPTOR, file, line);
        }
        if (result != EC_MEMORY_RESULT_OK) return 0;
        array->data = data;
        array->capacity = capacity;
    }
    if (length > array->length) {
        if (fill == NULL) {
            ec_runtime_fail(EC_R_INVALID_COLLECTION_DESCRIPTOR, file, line);
        }
        for (int64_t index = array->length; index < length; index++) {
            memcpy((unsigned char *)array->data + (size_t)index * element_size,
                   fill, element_size);
        }
    }
    array->length = length;
    return 1;
}

EC_RUNTIME_FN void ec_dyn_free(ec_dynarray *array, size_t element_size,
                               size_t alignment, uint64_t type_identity,
                               const char *type_name, const char *file, int line) {
    ec_dyn_validate(array, file, line);
    (void)element_size;
    (void)alignment;
    (void)type_name;
    if (array->data != NULL) {
        ec_memory_free(array->data, type_identity, file, line);
    }
    array->data = NULL;
    array->length = 0;
    array->capacity = 0;
}

EC_RUNTIME_FN void *ec_dyn_index(ec_dynarray *array, int64_t index,
                                 size_t element_size, size_t alignment,
                                 uint64_t type_identity, const char *type_name,
                                 const char *file, int line) {
    (void)type_name;
    ec_dyn_validate(array, file, line);
    (void)ec_check_index(index, (size_t)array->length, file, line);
    return ec_memory_index(array->data, index, element_size, alignment,
                           type_identity, file, line);
}
"#
}

/// Extended typed memory operations over the shared allocation registry.
pub(crate) fn extended_memory_runtime() -> &'static str {
    r#"
/* --- EC runtime: extended typed memory operations --- */

EC_RUNTIME_FN const ec_memory_record *ec_memory_checked_record(
    void *base, uint64_t type_identity, size_t element_size, size_t alignment,
    const char *file, int line) {
    if (base == NULL) {
        ec_runtime_fail(EC_R_INVALID_MEMORY_OPERATION, file, line);
    }
    size_t slot = ec_memory_find_slot(base);
    if (slot == SIZE_MAX) {
        ec_runtime_fail(EC_R_INVALID_MEMORY_OPERATION, file, line);
    }
    const ec_memory_record *record = &ec_memory_slots[slot].record;
    if (record->type_identity != type_identity ||
        record->element_size != element_size ||
        record->alignment != alignment) {
        ec_runtime_fail(EC_R_INVALID_MEMORY_OPERATION, file, line);
    }
    return record;
}

EC_RUNTIME_FN size_t ec_memory_range_start(const ec_memory_record *record,
                                           int64_t offset, int64_t count,
                                           const char *file, int line) {
    if (offset < 0 || count < 0) {
        ec_runtime_fail(EC_R_INVALID_MEMORY_RANGE, file, line);
    }
    uint64_t unsigned_offset = (uint64_t)offset;
    uint64_t unsigned_count = (uint64_t)count;
    if (unsigned_offset > record->count ||
        unsigned_count > record->count - unsigned_offset) {
        ec_runtime_fail(EC_R_INVALID_MEMORY_RANGE, file, line);
    }
    return (size_t)unsigned_offset * record->element_size;
}

EC_RUNTIME_FN int64_t ec_memory_size(void *base, uint64_t type_identity,
                                     const char *file, int line) {
    if (base == NULL) {
        ec_runtime_fail(EC_R_INVALID_MEMORY_QUERY, file, line);
    }
    size_t slot = ec_memory_find_slot(base);
    if (slot == SIZE_MAX ||
        ec_memory_slots[slot].record.type_identity != type_identity) {
        ec_runtime_fail(EC_R_INVALID_MEMORY_QUERY, file, line);
    }
    size_t size = ec_memory_slots[slot].record.size;
    if (size > (size_t)INT64_MAX) {
        ec_runtime_fail(EC_R_MEMORY_SIZE_RANGE, file, line);
    }
    return (int64_t)size;
}

EC_RUNTIME_FN void ec_memory_copy(void *destination, int64_t destination_offset,
                                  void *source, int64_t source_offset,
                                  int64_t count, size_t element_size,
                                  size_t alignment, uint64_t type_identity,
                                  const char *file, int line) {
    const ec_memory_record *destination_record =
        ec_memory_checked_record(destination, type_identity, element_size,
                                 alignment, file, line);
    const ec_memory_record *source_record =
        ec_memory_checked_record(source, type_identity, element_size,
                                 alignment, file, line);
    size_t destination_start = ec_memory_range_start(destination_record,
                                                     destination_offset, count,
                                                     file, line);
    size_t source_start = ec_memory_range_start(source_record, source_offset,
                                                count, file, line);
    if (count > 0 && destination_record == source_record) {
        size_t bytes = (size_t)count * element_size;
        if (destination_start < source_start + bytes &&
            source_start < destination_start + bytes) {
            ec_runtime_fail(EC_R_OVERLAPPING_COPY, file, line);
        }
    }
    if (count > 0) {
        memcpy((unsigned char *)destination + destination_start,
               (unsigned char *)source + source_start,
               (size_t)count * element_size);
    }
}

EC_RUNTIME_FN void ec_memory_move(void *destination, int64_t destination_offset,
                                  void *source, int64_t source_offset,
                                  int64_t count, size_t element_size,
                                  size_t alignment, uint64_t type_identity,
                                  const char *file, int line) {
    const ec_memory_record *destination_record =
        ec_memory_checked_record(destination, type_identity, element_size,
                                 alignment, file, line);
    const ec_memory_record *source_record =
        ec_memory_checked_record(source, type_identity, element_size,
                                 alignment, file, line);
    size_t destination_start = ec_memory_range_start(destination_record,
                                                     destination_offset, count,
                                                     file, line);
    size_t source_start = ec_memory_range_start(source_record, source_offset,
                                                count, file, line);
    if (count > 0) {
        memmove((unsigned char *)destination + destination_start,
                (unsigned char *)source + source_start,
                (size_t)count * element_size);
    }
}

EC_RUNTIME_FN void ec_memory_fill(void *destination, int64_t offset,
                                  int64_t count, const void *value,
                                  size_t element_size, size_t alignment,
                                  uint64_t type_identity,
                                  const char *file, int line) {
    const ec_memory_record *record =
        ec_memory_checked_record(destination, type_identity, element_size,
                                 alignment, file, line);
    size_t start = ec_memory_range_start(record, offset, count, file, line);
    if (value == NULL) {
        ec_runtime_fail(EC_R_INVALID_MEMORY_OPERATION, file, line);
    }
    for (int64_t index = 0; index < count; index++) {
        memcpy((unsigned char *)destination + start + (size_t)index * element_size,
               value, element_size);
    }
}
"#
}

/// DO019 shared native file runtime: validated UTF-8 path handling and
/// length-aware, partial-write-safe create-or-truncate text writing.
pub(crate) fn file_runtime() -> &'static str {
    r#"
/* --- EC runtime: file writing --- */

#if defined(_WIN32)
#include <windows.h>
#else
#include <errno.h>
#include <fcntl.h>
#include <unistd.h>
#endif

#if defined(EC_FILE_TEST_FAULTS) && EC_FILE_TEST_FAULTS
static int ec_file_test_fail_open = 0;
static int ec_file_test_fail_close = 0;
static int ec_file_test_fail_path_alloc = 0;
static int ec_file_test_zero_progress = 0;
static size_t ec_file_test_write_chunk = 0;
static size_t ec_file_test_fail_after = (size_t)-1;

EC_RUNTIME_FN void ec_file_test_fail_open_next(void) { ec_file_test_fail_open = 1; }
EC_RUNTIME_FN void ec_file_test_fail_close_next(void) { ec_file_test_fail_close = 1; }
EC_RUNTIME_FN void ec_file_test_fail_path_alloc_next(void) { ec_file_test_fail_path_alloc = 1; }
EC_RUNTIME_FN void ec_file_test_zero_progress_next(void) { ec_file_test_zero_progress = 1; }
EC_RUNTIME_FN void ec_file_test_set_write_chunk(size_t chunk) { ec_file_test_write_chunk = chunk; }
EC_RUNTIME_FN void ec_file_test_fail_write_after(size_t count) { ec_file_test_fail_after = count; }
EC_RUNTIME_FN void ec_file_test_reset(void) {
    ec_file_test_fail_open = 0;
    ec_file_test_fail_close = 0;
    ec_file_test_fail_path_alloc = 0;
    ec_file_test_zero_progress = 0;
    ec_file_test_write_chunk = 0;
    ec_file_test_fail_after = (size_t)-1;
}
#endif

EC_RUNTIME_FN int ec_file_valid_utf8(const char *data, size_t length) {
    size_t index = 0;
    while (index < length) {
        unsigned char first = (unsigned char)data[index];
        if (first < 0x80) {
            index++;
        } else if (first >= 0xC2 && first <= 0xDF) {
            if (index + 1 >= length) return 0;
            unsigned char second = (unsigned char)data[index + 1];
            if ((second & 0xC0) != 0x80) return 0;
            index += 2;
        } else if (first == 0xE0) {
            if (index + 2 >= length) return 0;
            unsigned char second = (unsigned char)data[index + 1];
            unsigned char third = (unsigned char)data[index + 2];
            if (second < 0xA0 || second > 0xBF || (third & 0xC0) != 0x80) return 0;
            index += 3;
        } else if (first >= 0xE1 && first <= 0xEC) {
            if (index + 2 >= length) return 0;
            unsigned char second = (unsigned char)data[index + 1];
            unsigned char third = (unsigned char)data[index + 2];
            if ((second & 0xC0) != 0x80 || (third & 0xC0) != 0x80) return 0;
            index += 3;
        } else if (first == 0xED) {
            if (index + 2 >= length) return 0;
            unsigned char second = (unsigned char)data[index + 1];
            unsigned char third = (unsigned char)data[index + 2];
            if (second < 0x80 || second > 0x9F || (third & 0xC0) != 0x80) return 0;
            index += 3;
        } else if (first >= 0xEE && first <= 0xEF) {
            if (index + 2 >= length) return 0;
            unsigned char second = (unsigned char)data[index + 1];
            unsigned char third = (unsigned char)data[index + 2];
            if ((second & 0xC0) != 0x80 || (third & 0xC0) != 0x80) return 0;
            index += 3;
        } else if (first == 0xF0) {
            if (index + 3 >= length) return 0;
            unsigned char second = (unsigned char)data[index + 1];
            unsigned char third = (unsigned char)data[index + 2];
            unsigned char fourth = (unsigned char)data[index + 3];
            if (second < 0x90 || second > 0xBF ||
                (third & 0xC0) != 0x80 || (fourth & 0xC0) != 0x80) return 0;
            index += 4;
        } else if (first >= 0xF1 && first <= 0xF3) {
            if (index + 3 >= length) return 0;
            unsigned char second = (unsigned char)data[index + 1];
            unsigned char third = (unsigned char)data[index + 2];
            unsigned char fourth = (unsigned char)data[index + 3];
            if ((second & 0xC0) != 0x80 || (third & 0xC0) != 0x80 ||
                (fourth & 0xC0) != 0x80) return 0;
            index += 4;
        } else if (first == 0xF4) {
            if (index + 3 >= length) return 0;
            unsigned char second = (unsigned char)data[index + 1];
            unsigned char third = (unsigned char)data[index + 2];
            unsigned char fourth = (unsigned char)data[index + 3];
            if (second < 0x80 || second > 0x8F ||
                (third & 0xC0) != 0x80 || (fourth & 0xC0) != 0x80) return 0;
            index += 4;
        } else {
            return 0;
        }
    }
    return 1;
}

EC_RUNTIME_FN int ec_file_write_text(ec_string path, ec_string content,
                                     const char *file, int line) {
    (void)file;
    (void)line;
    if (path.data == NULL || path.length == 0) return 0;
    if (path.length > SIZE_MAX - 1) return 0;
    if (memchr(path.data, 0, path.length) != NULL) return 0;
    if (!ec_file_valid_utf8(path.data, path.length)) return 0;
    if (content.length > 0 && content.data == NULL) return 0;

#if defined(_WIN32)
    if (path.length > (size_t)INT_MAX) return 0;
    int wide_length = MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS,
                                          path.data, (int)path.length,
                                          NULL, 0);
    if (wide_length <= 0) return 0;
    if ((size_t)wide_length > (SIZE_MAX / sizeof(wchar_t)) - 1) return 0;
#if defined(EC_FILE_TEST_FAULTS) && EC_FILE_TEST_FAULTS
    if (ec_file_test_fail_path_alloc) {
        ec_file_test_fail_path_alloc = 0;
        return 0;
    }
#endif
    wchar_t *wide = (wchar_t *)malloc(((size_t)wide_length + 1) * sizeof(wchar_t));
    if (wide == NULL) return 0;
    if (MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS,
                            path.data, (int)path.length,
                            wide, wide_length) != wide_length) {
        free(wide);
        return 0;
    }
    wide[wide_length] = L'\0';
    HANDLE handle = CreateFileW(wide, GENERIC_WRITE, 0, NULL, CREATE_ALWAYS,
                                FILE_ATTRIBUTE_NORMAL, NULL);
    free(wide);
    if (handle == INVALID_HANDLE_VALUE) return 0;
#if defined(EC_FILE_TEST_FAULTS) && EC_FILE_TEST_FAULTS
    if (ec_file_test_fail_open) {
        ec_file_test_fail_open = 0;
        CloseHandle(handle);
        return 0;
    }
#endif
    size_t offset = 0;
    int success = 1;
    while (offset < content.length) {
        size_t remaining = content.length - offset;
        DWORD chunk = remaining > (size_t)UINT32_MAX
                          ? UINT32_MAX
                          : (DWORD)remaining;
#if defined(EC_FILE_TEST_FAULTS) && EC_FILE_TEST_FAULTS
        if (ec_file_test_fail_after != (size_t)-1 &&
            offset >= ec_file_test_fail_after) {
            success = 0;
            break;
        }
        if (ec_file_test_fail_after != (size_t)-1 &&
            (size_t)chunk > ec_file_test_fail_after - offset) {
            chunk = (DWORD)(ec_file_test_fail_after - offset);
        }
        if (ec_file_test_write_chunk != 0 &&
            (size_t)chunk > ec_file_test_write_chunk) {
            chunk = (DWORD)ec_file_test_write_chunk;
        }
#endif
        DWORD written = 0;
#if defined(EC_FILE_TEST_FAULTS) && EC_FILE_TEST_FAULTS
        if (ec_file_test_zero_progress) {
            ec_file_test_zero_progress = 0;
            written = 0;
        } else if (!WriteFile(handle, content.data + offset, chunk, &written, NULL)) {
#else
        if (!WriteFile(handle, content.data + offset, chunk, &written, NULL)) {
#endif
            success = 0;
            break;
        }
        if (written == 0) {
            success = 0;
            break;
        }
        offset += (size_t)written;
    }
    if (!CloseHandle(handle)) success = 0;
#if defined(EC_FILE_TEST_FAULTS) && EC_FILE_TEST_FAULTS
    if (ec_file_test_fail_close) {
        ec_file_test_fail_close = 0;
        success = 0;
    }
#endif
    return success;
#else
#if defined(EC_FILE_TEST_FAULTS) && EC_FILE_TEST_FAULTS
    if (ec_file_test_fail_path_alloc) {
        ec_file_test_fail_path_alloc = 0;
        return 0;
    }
#endif
    char *native = (char *)malloc(path.length + 1);
    if (native == NULL) return 0;
    memcpy(native, path.data, path.length);
    native[path.length] = '\0';
    int descriptor = open(native, O_WRONLY | O_CREAT | O_TRUNC, 0666);
    free(native);
#if defined(EC_FILE_TEST_FAULTS) && EC_FILE_TEST_FAULTS
    if (ec_file_test_fail_open) {
        ec_file_test_fail_open = 0;
        if (descriptor >= 0) close(descriptor);
        return 0;
    }
#endif
    if (descriptor < 0) return 0;
    size_t offset = 0;
    int success = 1;
    while (offset < content.length) {
        size_t remaining = content.length - offset;
        size_t chunk = remaining > (size_t)0x7FFFFFFF
                           ? (size_t)0x7FFFFFFF
                           : remaining;
#if defined(EC_FILE_TEST_FAULTS) && EC_FILE_TEST_FAULTS
        if (ec_file_test_fail_after != (size_t)-1 &&
            offset >= ec_file_test_fail_after) {
            success = 0;
            break;
        }
        if (ec_file_test_fail_after != (size_t)-1 &&
            chunk > ec_file_test_fail_after - offset) {
            chunk = ec_file_test_fail_after - offset;
        }
        if (ec_file_test_write_chunk != 0 && chunk > ec_file_test_write_chunk) {
            chunk = ec_file_test_write_chunk;
        }
        ssize_t written;
        if (ec_file_test_zero_progress) {
            ec_file_test_zero_progress = 0;
            written = 0;
        } else {
            written = write(descriptor, content.data + offset, chunk);
        }
#else
        ssize_t written = write(descriptor, content.data + offset, chunk);
#endif
        if (written < 0) {
            if (errno == EINTR) continue;
            success = 0;
            break;
        }
        if (written == 0) {
            success = 0;
            break;
        }
        offset += (size_t)written;
    }
    if (close(descriptor) != 0) success = 0;
#if defined(EC_FILE_TEST_FAULTS) && EC_FILE_TEST_FAULTS
    if (ec_file_test_fail_close) {
        ec_file_test_fail_close = 0;
        success = 0;
    }
#endif
    return success;
#endif
}
"#
}
