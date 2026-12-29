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
        case EC_R_INVALID_FILE_RESOURCE: return "descripteur de ressource fichier invalide ou corrompu";
        case EC_R_STALE_FILE_RESOURCE: return "identité de ressource fichier périmée ou incohérente";
        case EC_R_FILE_REGISTRY_FAILURE: return "invariant interne du registre de fichiers violé";
        case EC_R_FILE_PROGRESS: return "progression d'écriture native impossible";
        case EC_R_INVALID_DYNAMIC_STRING: return "descripteur de texte dynamique invalide ou corrompu";
        case EC_R_STALE_DYNAMIC_STRING: return "identité de stockage de texte dynamique périmée";
        case EC_R_STRING_REGISTRY_FAILURE: return "invariant interne du registre de textes violé";
        case EC_R_INVALID_STRING_STATE: return "longueur ou capacité de texte dynamique invalide";
        case EC_R_MATH_DOMAIN: return "opérande hors du domaine mathématique";
        case EC_R_MATH_OVERFLOW: return "résultat mathématique hors de la plage représentable";
        case EC_R_MATH_POLE: return "pôle mathématique indéfini";
        case EC_R_MATH_INVALID: return "opérande ou résultat mathématique invalide";
        case EC_R_MATH_ABS_OVERFLOW: return "débordement de la valeur absolue minimale signée";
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
        case EC_R_INVALID_FILE_RESOURCE: return "invalid or corrupted file resource descriptor";
        case EC_R_STALE_FILE_RESOURCE: return "stale or inconsistent file resource identity";
        case EC_R_FILE_REGISTRY_FAILURE: return "internal file registry invariant failure";
        case EC_R_FILE_PROGRESS: return "impossible native write progress";
        case EC_R_INVALID_DYNAMIC_STRING: return "invalid or corrupted dynamic-string descriptor";
        case EC_R_STALE_DYNAMIC_STRING: return "stale dynamic-string storage identity";
        case EC_R_STRING_REGISTRY_FAILURE: return "internal dynamic-string registry invariant failure";
        case EC_R_INVALID_STRING_STATE: return "invalid dynamic-string length or capacity state";
        case EC_R_MATH_DOMAIN: return "mathematical operand outside its domain";
        case EC_R_MATH_OVERFLOW: return "mathematical result outside the representable range";
        case EC_R_MATH_POLE: return "undefined mathematical pole";
        case EC_R_MATH_INVALID: return "invalid mathematical operand or result";
        case EC_R_MATH_ABS_OVERFLOW: return "signed-minimum absolute-value overflow";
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

/* EC_RUNTIME_TYPES_END */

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
    EC_R_INVALID_MEMORY_OPERATION,
    EC_R_INVALID_FILE_RESOURCE,
    EC_R_STALE_FILE_RESOURCE,
    EC_R_FILE_REGISTRY_FAILURE,
    EC_R_FILE_PROGRESS,
    EC_R_INVALID_DYNAMIC_STRING,
    EC_R_STALE_DYNAMIC_STRING,
    EC_R_STRING_REGISTRY_FAILURE,
    EC_R_INVALID_STRING_STATE,
    EC_R_MATH_DOMAIN,
    EC_R_MATH_OVERFLOW,
    EC_R_MATH_POLE,
    EC_R_MATH_INVALID,
    EC_R_MATH_ABS_OVERFLOW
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
        case EC_R_INVALID_FILE_RESOURCE: return "E-R0026";
        case EC_R_STALE_FILE_RESOURCE: return "E-R0027";
        case EC_R_FILE_REGISTRY_FAILURE: return "E-R0028";
        case EC_R_FILE_PROGRESS: return "E-R0029";
        case EC_R_INVALID_DYNAMIC_STRING: return "E-R0030";
        case EC_R_STALE_DYNAMIC_STRING: return "E-R0031";
        case EC_R_STRING_REGISTRY_FAILURE: return "E-R0032";
        case EC_R_INVALID_STRING_STATE: return "E-R0033";
        case EC_R_MATH_DOMAIN: return "E-R0034";
        case EC_R_MATH_OVERFLOW: return "E-R0035";
        case EC_R_MATH_POLE: return "E-R0036";
        case EC_R_MATH_INVALID: return "E-R0037";
        case EC_R_MATH_ABS_OVERFLOW: return "E-R0038";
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

/* EC_RUNTIME_TYPES_END */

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

/* EC_RUNTIME_TYPES_END */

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

/// DO019/DO020 shared native file runtime. The beginner path helper and the
/// explicit resource operations share one registry and one path/write/close
/// implementation.
pub(crate) fn file_runtime() -> &'static str {
    r#"
/* --- EC runtime: native file resources --- */

#if defined(_WIN32)
#include <windows.h>
#else
#include <errno.h>
#include <fcntl.h>
#include <sys/stat.h>
#include <unistd.h>
#endif

typedef int32_t ec_file_mode;
typedef int32_t ec_file_status;

enum {
    EC_FILE_MODE_READ = 1,
    EC_FILE_MODE_WRITE = 2,
    EC_FILE_MODE_APPEND = 3
};

enum {
    EC_FILE_STATUS_SUCCESS = 0,
    EC_FILE_STATUS_INVALID_PATH = 1,
    EC_FILE_STATUS_NOT_FOUND = 2,
    EC_FILE_STATUS_ACCESS_DENIED = 3,
    EC_FILE_STATUS_RESOURCE_EXHAUSTED = 4,
    EC_FILE_STATUS_IO_ERROR = 5,
    EC_FILE_STATUS_CLOSE_ERROR = 6,
    EC_FILE_STATUS_UNSUPPORTED_OPERATION = 7,
    EC_FILE_STATUS_INVALID_KIND = 8,
    EC_FILE_STATUS_SIZE_OVERFLOW = 9,
    EC_FILE_STATUS_INVALID_ENCODING = 10,
    EC_FILE_STATUS_REQUEST_TOO_SMALL = 11
};

#define EC_FILE_MAGIC UINT32_C(0x4543464C)
#define EC_FILE_STATE_CLOSED 0
#define EC_FILE_STATE_OPEN 1
#define EC_FILE_SLOT_EMPTY 0
#define EC_FILE_SLOT_RESERVED 1
#define EC_FILE_SLOT_OPEN 2
#define EC_FILE_SLOT_RETIRED 3

typedef struct {
    uint32_t magic;
    uint32_t state;
    uint32_t identity;
    uint32_t mode;
    int64_t slot;
} ec_file;

_Static_assert(sizeof(ec_file) == 24, "EC file descriptor ABI mismatch");
_Static_assert(_Alignof(ec_file) == 8, "EC file descriptor alignment mismatch");
_Static_assert(offsetof(ec_file, slot) == 16, "EC file descriptor slot offset mismatch");

#if defined(_WIN32)
typedef intptr_t ec_file_native;
#define EC_FILE_NATIVE_INVALID ((intptr_t)-1)
#else
typedef int ec_file_native;
#define EC_FILE_NATIVE_INVALID (-1)
#endif

#define EC_FILE_READ_BUFFER_SIZE 65536

typedef struct {
    uint32_t generation;
    uint32_t state;
    int32_t mode;
    ec_file_native native;
    const char *file;
    int line;
    int eof;
    int read_failed;
    unsigned char *read_buffer;
    size_t read_offset;
    size_t read_length;
    size_t read_capacity;
} ec_file_slot;

/* EC_RUNTIME_TYPES_END */

static ec_file_slot *ec_file_slots = NULL;
static size_t ec_file_capacity = 0;
static size_t ec_file_active = 0;
static size_t ec_file_unresolved_closes = 0;
#if defined(EC_DEBUG) && EC_DEBUG
static int ec_file_atexit_registered = 0;
#endif

#if defined(EC_FILE_TEST_FAULTS) && EC_FILE_TEST_FAULTS
static int ec_file_test_fail_open = 0;
static int ec_file_test_fail_close = 0;
static int ec_file_test_fail_path_alloc = 0;
static int ec_file_test_fail_path_convert = 0;
static int ec_file_test_fail_registry = 0;
static int ec_file_test_fail_growth = 0;
static int ec_file_test_fail_commit = 0;
static int ec_file_test_fail_metadata = 0;
static int ec_file_test_fail_size_overflow = 0;
static int ec_file_test_fail_exists_close = 0;
static int ec_file_test_fail_read = 0;
static int ec_file_test_fail_read_buffer = 0;
static int ec_file_test_impossible_read = 0;
static size_t ec_file_test_read_chunk = 0;
static size_t ec_file_test_opens = 0;
static int ec_file_test_zero_progress = 0;
static int ec_file_test_impossible_progress = 0;
static int ec_file_test_unresolved_close = 0;
static size_t ec_file_test_write_chunk = 0;
static size_t ec_file_test_fail_after = (size_t)-1;

EC_RUNTIME_FN void ec_file_test_fail_open_next(void) { ec_file_test_fail_open = 1; }
EC_RUNTIME_FN void ec_file_test_fail_close_next(void) { ec_file_test_fail_close = 1; }
EC_RUNTIME_FN void ec_file_test_fail_path_alloc_next(void) { ec_file_test_fail_path_alloc = 1; }
EC_RUNTIME_FN void ec_file_test_fail_path_convert_next(void) { ec_file_test_fail_path_convert = 1; }
EC_RUNTIME_FN void ec_file_test_fail_registry_next(void) { ec_file_test_fail_registry = 1; }
EC_RUNTIME_FN void ec_file_test_fail_growth_next(void) { ec_file_test_fail_growth = 1; }
EC_RUNTIME_FN void ec_file_test_fail_commit_next(void) { ec_file_test_fail_commit = 1; }
EC_RUNTIME_FN void ec_file_test_fail_metadata_next(void) { ec_file_test_fail_metadata = 1; }
EC_RUNTIME_FN void ec_file_test_fail_size_overflow_next(void) { ec_file_test_fail_size_overflow = 1; }
EC_RUNTIME_FN void ec_file_test_fail_exists_close_next(void) {
    ec_file_test_fail_exists_close = 1;
}
EC_RUNTIME_FN void ec_file_test_fail_read_next(void) { ec_file_test_fail_read = 1; }
EC_RUNTIME_FN void ec_file_test_fail_read_buffer_next(void) {
    ec_file_test_fail_read_buffer = 1;
}
EC_RUNTIME_FN void ec_file_test_impossible_read_next(void) {
    ec_file_test_impossible_read = 1;
}
EC_RUNTIME_FN size_t ec_file_test_open_count(void) { return ec_file_test_opens; }
EC_RUNTIME_FN void ec_file_test_set_read_chunk(size_t chunk) {
    ec_file_test_read_chunk = chunk;
}
EC_RUNTIME_FN void ec_file_test_zero_progress_next(void) { ec_file_test_zero_progress = 1; }
EC_RUNTIME_FN void ec_file_test_set_impossible_progress_next(void) { ec_file_test_impossible_progress = 1; }
EC_RUNTIME_FN void ec_file_test_unresolved_close_next(void) { ec_file_test_unresolved_close = 1; }
EC_RUNTIME_FN size_t ec_file_test_unresolved_close_count(void) {
    return ec_file_unresolved_closes;
}
EC_RUNTIME_FN void ec_file_test_set_write_chunk(size_t chunk) { ec_file_test_write_chunk = chunk; }
EC_RUNTIME_FN void ec_file_test_fail_write_after(size_t count) { ec_file_test_fail_after = count; }
EC_RUNTIME_FN size_t ec_file_test_active_count(void) { return ec_file_active; }
EC_RUNTIME_FN size_t ec_file_test_registry_capacity(void) { return ec_file_capacity; }
EC_RUNTIME_FN void ec_file_test_reset_registry(void) {
    if (ec_file_active != 0) return;
    free(ec_file_slots);
    ec_file_slots = NULL;
    ec_file_capacity = 0;
}
EC_RUNTIME_FN void ec_file_test_exhaust_generation(size_t slot) {
    if (slot < ec_file_capacity) {
        ec_file_slots[slot].generation = UINT32_MAX;
    }
}
EC_RUNTIME_FN void ec_file_test_reset(void) {
    ec_file_test_fail_open = 0;
    ec_file_test_fail_close = 0;
    ec_file_test_fail_path_alloc = 0;
    ec_file_test_fail_path_convert = 0;
    ec_file_test_fail_registry = 0;
    ec_file_test_fail_growth = 0;
    ec_file_test_fail_commit = 0;
    ec_file_test_fail_metadata = 0;
    ec_file_test_fail_size_overflow = 0;
    ec_file_test_fail_exists_close = 0;
    ec_file_test_fail_read = 0;
    ec_file_test_fail_read_buffer = 0;
    ec_file_test_impossible_read = 0;
    ec_file_test_read_chunk = 0;
    ec_file_test_opens = 0;
    ec_file_test_zero_progress = 0;
    ec_file_test_impossible_progress = 0;
    ec_file_test_unresolved_close = 0;
    ec_file_test_write_chunk = 0;
    ec_file_test_fail_after = (size_t)-1;
    ec_file_unresolved_closes = 0;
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

EC_RUNTIME_FN int ec_file_path_valid(ec_string path) {
    if (path.data == NULL || path.length == 0) return 0;
    if (path.length > SIZE_MAX - 1) return 0;
    if (memchr(path.data, 0, path.length) != NULL) return 0;
    return ec_file_valid_utf8(path.data, path.length);
}

EC_RUNTIME_FN int ec_file_mode_valid(ec_file_mode mode) {
    return mode == EC_FILE_MODE_READ || mode == EC_FILE_MODE_WRITE ||
           mode == EC_FILE_MODE_APPEND;
}

EC_RUNTIME_FN int ec_file_progress_valid(size_t written, size_t chunk,
                                         size_t remaining) {
    return written <= chunk && written <= remaining;
}

EC_RUNTIME_FN void ec_file_reset(ec_file *resource) {
    if (resource == NULL) return;
    resource->magic = EC_FILE_MAGIC;
    resource->state = EC_FILE_STATE_CLOSED;
    resource->identity = 0;
    resource->mode = 0;
    resource->slot = -1;
}

EC_RUNTIME_FN ec_file ec_file_init(void) {
    ec_file resource;
    ec_file_reset(&resource);
    return resource;
}

enum {
    EC_FILE_DESCRIPTOR_CLOSED = 0,
    EC_FILE_DESCRIPTOR_OPEN = 1
};

/* Authoritative descriptor validation. Ordinary state errors are returned to
   the caller as statuses; corrupted/stale/impossible descriptors are fatal. */
EC_RUNTIME_FN int ec_file_validate(const ec_file *resource,
                                   const char *file, int line) {
    if (resource == NULL) {
        ec_runtime_fail(EC_R_NULL_DEREFERENCE, file, line);
    }
    if (resource->magic != EC_FILE_MAGIC) {
        ec_runtime_fail(EC_R_INVALID_FILE_RESOURCE, file, line);
    }
    if (resource->state == EC_FILE_STATE_CLOSED) {
        if (resource->identity != 0 || resource->mode != 0 || resource->slot != -1) {
            ec_runtime_fail(EC_R_INVALID_FILE_RESOURCE, file, line);
        }
        return EC_FILE_DESCRIPTOR_CLOSED;
    }
    if (resource->state != EC_FILE_STATE_OPEN) {
        ec_runtime_fail(EC_R_INVALID_FILE_RESOURCE, file, line);
    }
    if (resource->identity == 0 || !ec_file_mode_valid((ec_file_mode)resource->mode) ||
        resource->slot < 0 || (size_t)resource->slot >= ec_file_capacity) {
        ec_runtime_fail(EC_R_INVALID_FILE_RESOURCE, file, line);
    }
    ec_file_slot *slot = &ec_file_slots[(size_t)resource->slot];
    if (slot->state != EC_FILE_SLOT_OPEN) {
        ec_runtime_fail(EC_R_FILE_REGISTRY_FAILURE, file, line);
    }
    if (slot->generation != resource->identity) {
        ec_runtime_fail(EC_R_STALE_FILE_RESOURCE, file, line);
    }
    if ((uint32_t)slot->mode != resource->mode) {
        ec_runtime_fail(EC_R_FILE_REGISTRY_FAILURE, file, line);
    }
    return EC_FILE_DESCRIPTOR_OPEN;
}

#if defined(EC_DEBUG) && EC_DEBUG
EC_RUNTIME_FN void ec_file_report_leaks(void) {
    if (ec_file_active == 0 && ec_file_unresolved_closes == 0) return;
    if (ec_file_active > 0) {
        fprintf(stderr, "EC: %zu file resource(s) still open at exit\n",
                ec_file_active);
    }
    if (ec_file_unresolved_closes > 0) {
        fprintf(stderr, "EC: %zu close failure(s) left native ownership unresolved\n",
                ec_file_unresolved_closes);
    }
    size_t shown = 0;
    for (size_t index = 0; index < ec_file_capacity && shown < 8; index++) {
        const ec_file_slot *slot = &ec_file_slots[index];
        if (slot->state != EC_FILE_SLOT_OPEN) continue;
        fprintf(stderr, "EC: %s:%d: resource %u mode %d state %u\n",
                slot->file != NULL ? slot->file : "unknown", slot->line,
                slot->generation, (int)slot->mode, slot->state);
        shown++;
    }
}
#endif

EC_RUNTIME_FN void ec_file_read_buffer_clear(ec_file_slot *slot) {
    if (slot == NULL) return;
    free(slot->read_buffer);
    slot->read_buffer = NULL;
    slot->read_offset = 0;
    slot->read_length = 0;
    slot->read_capacity = 0;
}

EC_RUNTIME_FN int ec_file_read_buffer_prepare(ec_file_slot *slot) {
    if (slot == NULL) return 0;
    if (slot->read_buffer != NULL) return 1;
#if defined(EC_FILE_TEST_FAULTS) && EC_FILE_TEST_FAULTS
    if (ec_file_test_fail_read_buffer) {
        ec_file_test_fail_read_buffer = 0;
        return 0;
    }
#endif
    unsigned char *buffer = (unsigned char *)malloc(EC_FILE_READ_BUFFER_SIZE);
    if (buffer == NULL) return 0;
    slot->read_buffer = buffer;
    slot->read_offset = 0;
    slot->read_length = 0;
    slot->read_capacity = EC_FILE_READ_BUFFER_SIZE;
    return 1;
}

EC_RUNTIME_FN int ec_size_from_i64(int64_t value, size_t *out) {
    if (value < 0 || out == NULL) return 0;
    if ((uint64_t)value > (uint64_t)SIZE_MAX) return 0;
    *out = (size_t)value;
    return 1;
}

EC_RUNTIME_FN int ec_file_registry_grow(void) {
    size_t new_capacity = ec_file_capacity == 0 ? 4 : ec_file_capacity * 2;
    if (new_capacity < ec_file_capacity) return 0;
    if (new_capacity > SIZE_MAX / sizeof(ec_file_slot)) return 0;
#if defined(EC_FILE_TEST_FAULTS) && EC_FILE_TEST_FAULTS
    if (ec_file_test_fail_growth) {
        ec_file_test_fail_growth = 0;
        return 0;
    }
#endif
    ec_file_slot *slots = (ec_file_slot *)realloc(
        ec_file_slots, new_capacity * sizeof(ec_file_slot));
    if (slots == NULL) return 0;
    memset(slots + ec_file_capacity, 0,
           (new_capacity - ec_file_capacity) * sizeof(ec_file_slot));
    ec_file_slots = slots;
    ec_file_capacity = new_capacity;
    return 1;
}

EC_RUNTIME_FN int ec_file_registry_reserve(int64_t *slot_out, uint32_t *identity_out) {
#if defined(EC_FILE_TEST_FAULTS) && EC_FILE_TEST_FAULTS
    if (ec_file_test_fail_registry) {
        ec_file_test_fail_registry = 0;
        return 0;
    }
#endif
    for (int attempt = 0; attempt < 2; attempt++) {
        for (size_t index = 0; index < ec_file_capacity; index++) {
            ec_file_slot *slot = &ec_file_slots[index];
            if (slot->state != EC_FILE_SLOT_EMPTY) continue;
            if (slot->generation == UINT32_MAX) {
                slot->state = EC_FILE_SLOT_RETIRED;
                continue;
            }
            slot->generation++;
            if (slot->generation == 0) slot->generation = 1;
            ec_file_read_buffer_clear(slot);
            slot->state = EC_FILE_SLOT_RESERVED;
            slot->native = EC_FILE_NATIVE_INVALID;
            slot->mode = 0;
            slot->file = NULL;
            slot->line = 0;
            *slot_out = (int64_t)index;
            *identity_out = slot->generation;
            return 1;
        }
        if (!ec_file_registry_grow()) return 0;
    }
    return 0;
}

EC_RUNTIME_FN int ec_file_registry_commit(int64_t slot_index, uint32_t identity,
                                          ec_file_mode mode, ec_file_native native,
                                          const char *file, int line) {
    if (slot_index < 0 || (size_t)slot_index >= ec_file_capacity) return 0;
    ec_file_slot *slot = &ec_file_slots[(size_t)slot_index];
    if (slot->state != EC_FILE_SLOT_RESERVED || slot->generation != identity) return 0;
#if defined(EC_FILE_TEST_FAULTS) && EC_FILE_TEST_FAULTS
    if (ec_file_test_fail_commit) {
        ec_file_test_fail_commit = 0;
        return 0;
    }
#endif
    ec_file_read_buffer_clear(slot);
    slot->state = EC_FILE_SLOT_OPEN;
    slot->native = native;
    slot->mode = (int32_t)mode;
    slot->file = file != NULL ? file : "unknown";
    slot->line = line;
    slot->eof = 0;
    slot->read_failed = 0;
    ec_file_active++;
#if defined(EC_DEBUG) && EC_DEBUG
    if (!ec_file_atexit_registered) {
        if (atexit(ec_file_report_leaks) == 0) ec_file_atexit_registered = 1;
    }
#endif
    return 1;
}

EC_RUNTIME_FN void ec_file_registry_release_reserved(int64_t slot_index) {
    if (slot_index < 0 || (size_t)slot_index >= ec_file_capacity) return;
    ec_file_slot *slot = &ec_file_slots[(size_t)slot_index];
    if (slot->state == EC_FILE_SLOT_RESERVED) {
        ec_file_read_buffer_clear(slot);
        slot->state = EC_FILE_SLOT_EMPTY;
        slot->native = EC_FILE_NATIVE_INVALID;
        slot->mode = 0;
        slot->file = NULL;
        slot->line = 0;
        slot->eof = 0;
        slot->read_failed = 0;
    }
}

EC_RUNTIME_FN int64_t ec_file_registry_find(const ec_file *resource) {
    if (resource == NULL || resource->magic != EC_FILE_MAGIC) return -1;
    if (resource->state != EC_FILE_STATE_OPEN) return -1;
    if (resource->slot < 0 || (size_t)resource->slot >= ec_file_capacity) return -1;
    const ec_file_slot *slot = &ec_file_slots[(size_t)resource->slot];
    if (slot->state != EC_FILE_SLOT_OPEN) return -1;
    if (slot->generation != resource->identity) return -1;
    return resource->slot;
}

EC_RUNTIME_FN ec_file_slot *ec_file_registry_slot(int64_t slot_index) {
    if (slot_index < 0 || (size_t)slot_index >= ec_file_capacity) return NULL;
    return &ec_file_slots[(size_t)slot_index];
}

#if !defined(_WIN32)
EC_RUNTIME_FN ec_file_status ec_file_map_errno(int error) {
    switch (error) {
        case ENOENT:
        case ENOTDIR:
            return EC_FILE_STATUS_NOT_FOUND;
        case EACCES:
        case EPERM:
        case EROFS:
            return EC_FILE_STATUS_ACCESS_DENIED;
        case ENOMEM:
        case EMFILE:
        case ENFILE:
            return EC_FILE_STATUS_RESOURCE_EXHAUSTED;
        case ENAMETOOLONG:
        case EINVAL:
            return EC_FILE_STATUS_INVALID_PATH;
        case EISDIR:
            return EC_FILE_STATUS_INVALID_KIND;
        default:
            return EC_FILE_STATUS_IO_ERROR;
    }
}
#endif

#if defined(_WIN32)
EC_RUNTIME_FN ec_file_status ec_file_map_windows(DWORD error) {
    switch (error) {
        case ERROR_FILE_NOT_FOUND:
        case ERROR_PATH_NOT_FOUND:
            return EC_FILE_STATUS_NOT_FOUND;
        case ERROR_ACCESS_DENIED:
        case ERROR_PRIVILEGE_NOT_HELD:
        case ERROR_SHARING_VIOLATION:
        case ERROR_LOCK_VIOLATION:
            return EC_FILE_STATUS_ACCESS_DENIED;
        case ERROR_NOT_ENOUGH_MEMORY:
        case ERROR_OUTOFMEMORY:
        case ERROR_TOO_MANY_OPEN_FILES:
            return EC_FILE_STATUS_RESOURCE_EXHAUSTED;
        case ERROR_INVALID_NAME:
        case ERROR_BAD_PATHNAME:
        case ERROR_FILENAME_EXCED_RANGE:
            return EC_FILE_STATUS_INVALID_PATH;
        case ERROR_DISK_FULL:
        case ERROR_HANDLE_DISK_FULL:
        case ERROR_WRITE_FAULT:
        case ERROR_READ_FAULT:
        case ERROR_CRC:
            return EC_FILE_STATUS_IO_ERROR;
        default:
            return EC_FILE_STATUS_IO_ERROR;
    }
}
#endif

EC_RUNTIME_FN ec_file_status ec_file_native_open(ec_string path, ec_file_mode mode,
                                                 ec_file_native *native_out) {
    *native_out = EC_FILE_NATIVE_INVALID;
    if (!ec_file_path_valid(path)) return EC_FILE_STATUS_INVALID_PATH;
#if defined(_WIN32)
    if (path.length > (size_t)INT_MAX) return EC_FILE_STATUS_INVALID_PATH;
    int wide_length = MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS,
                                          path.data, (int)path.length, NULL, 0);
    if (wide_length <= 0) return EC_FILE_STATUS_INVALID_PATH;
    if ((size_t)wide_length > (SIZE_MAX / sizeof(wchar_t)) - 1) {
        return EC_FILE_STATUS_RESOURCE_EXHAUSTED;
    }
#if defined(EC_FILE_TEST_FAULTS) && EC_FILE_TEST_FAULTS
    if (ec_file_test_fail_path_alloc) {
        ec_file_test_fail_path_alloc = 0;
        return EC_FILE_STATUS_RESOURCE_EXHAUSTED;
    }
    if (ec_file_test_fail_path_convert) {
        ec_file_test_fail_path_convert = 0;
        return EC_FILE_STATUS_INVALID_PATH;
    }
#endif
    wchar_t *wide = (wchar_t *)malloc(((size_t)wide_length + 1) * sizeof(wchar_t));
    if (wide == NULL) return EC_FILE_STATUS_RESOURCE_EXHAUSTED;
    if (MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS,
                            path.data, (int)path.length,
                            wide, wide_length) != wide_length) {
        free(wide);
        return EC_FILE_STATUS_INVALID_PATH;
    }
    wide[wide_length] = L'\0';
    DWORD access = 0;
    DWORD disposition = 0;
    if (mode == EC_FILE_MODE_READ) {
        access = GENERIC_READ | FILE_READ_ATTRIBUTES;
        disposition = OPEN_EXISTING;
    } else if (mode == EC_FILE_MODE_WRITE) {
        access = GENERIC_WRITE | FILE_READ_ATTRIBUTES;
        disposition = CREATE_ALWAYS;
    } else {
        access = FILE_APPEND_DATA | FILE_READ_ATTRIBUTES;
        disposition = OPEN_ALWAYS;
    }
#if defined(EC_FILE_TEST_FAULTS) && EC_FILE_TEST_FAULTS
    if (ec_file_test_fail_open) {
        ec_file_test_fail_open = 0;
        free(wide);
        return EC_FILE_STATUS_IO_ERROR;
    }
#endif
    HANDLE handle = CreateFileW(
        wide, access, FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
        NULL, disposition, FILE_ATTRIBUTE_NORMAL, NULL);
    DWORD error = GetLastError();
    free(wide);
    if (handle == INVALID_HANDLE_VALUE) return ec_file_map_windows(error);
    *native_out = (ec_file_native)(intptr_t)handle;
    return EC_FILE_STATUS_SUCCESS;
#else
#if defined(EC_FILE_TEST_FAULTS) && EC_FILE_TEST_FAULTS
    if (ec_file_test_fail_path_alloc) {
        ec_file_test_fail_path_alloc = 0;
        return EC_FILE_STATUS_RESOURCE_EXHAUSTED;
    }
#endif
    char *native = (char *)malloc(path.length + 1);
    if (native == NULL) return EC_FILE_STATUS_RESOURCE_EXHAUSTED;
    memcpy(native, path.data, path.length);
    native[path.length] = '\0';
#if defined(EC_FILE_TEST_FAULTS) && EC_FILE_TEST_FAULTS
    if (ec_file_test_fail_open) {
        ec_file_test_fail_open = 0;
        free(native);
        return EC_FILE_STATUS_IO_ERROR;
    }
#endif
    int flags = 0;
    if (mode == EC_FILE_MODE_READ) {
        flags = O_RDONLY;
    } else if (mode == EC_FILE_MODE_WRITE) {
        flags = O_WRONLY | O_CREAT | O_TRUNC;
    } else {
        flags = O_WRONLY | O_CREAT | O_APPEND;
    }
    int descriptor = open(native, flags, 0666);
    int error = errno;
    free(native);
    if (descriptor < 0) return ec_file_map_errno(error);
    *native_out = descriptor;
    return EC_FILE_STATUS_SUCCESS;
#endif
}

EC_RUNTIME_FN ec_file_status ec_file_native_close(ec_file_native native) {
#if defined(_WIN32)
    return CloseHandle((HANDLE)(intptr_t)native) ? EC_FILE_STATUS_SUCCESS
                                                 : EC_FILE_STATUS_CLOSE_ERROR;
#else
    return close(native) == 0 ? EC_FILE_STATUS_SUCCESS : EC_FILE_STATUS_CLOSE_ERROR;
#endif
}

EC_RUNTIME_FN ec_file_status ec_file_open(ec_file *resource, ec_string path,
                                          ec_file_mode mode,
                                          const char *file, int line) {
#if defined(EC_FILE_TEST_FAULTS) && EC_FILE_TEST_FAULTS
    ec_file_test_opens++;
#endif
    if (ec_file_validate(resource, file, line) == EC_FILE_DESCRIPTOR_OPEN) {
        return EC_FILE_STATUS_UNSUPPORTED_OPERATION;
    }
    if (!ec_file_mode_valid(mode)) return EC_FILE_STATUS_UNSUPPORTED_OPERATION;
    int64_t slot = -1;
    uint32_t identity = 0;
    if (!ec_file_registry_reserve(&slot, &identity)) {
        return EC_FILE_STATUS_RESOURCE_EXHAUSTED;
    }
    ec_file_native native = EC_FILE_NATIVE_INVALID;
    ec_file_status status = ec_file_native_open(path, mode, &native);
    if (status != EC_FILE_STATUS_SUCCESS) {
        ec_file_registry_release_reserved(slot);
        return status;
    }
    if (!ec_file_registry_commit(slot, identity, mode, native, file, line)) {
        (void)ec_file_native_close(native);
        ec_file_registry_release_reserved(slot);
        return EC_FILE_STATUS_RESOURCE_EXHAUSTED;
    }
    resource->state = EC_FILE_STATE_OPEN;
    resource->identity = identity;
    resource->mode = (uint32_t)mode;
    resource->slot = slot;
    return EC_FILE_STATUS_SUCCESS;
}

EC_RUNTIME_FN ec_file_status ec_file_close(ec_file *resource,
                                           const char *file, int line) {
    int descriptor = ec_file_validate(resource, file, line);
    if (descriptor == EC_FILE_DESCRIPTOR_CLOSED) {
        return EC_FILE_STATUS_SUCCESS;
    }
    int64_t slot_index = ec_file_registry_find(resource);
    if (slot_index < 0) {
        ec_runtime_fail(EC_R_FILE_REGISTRY_FAILURE, file, line);
    }
    ec_file_slot *slot = ec_file_registry_slot(slot_index);
    if (slot == NULL || slot->state != EC_FILE_SLOT_OPEN) {
        ec_runtime_fail(EC_R_FILE_REGISTRY_FAILURE, file, line);
    }
    ec_file_native native = slot->native;
    ec_file_read_buffer_clear(slot);
    slot->state = EC_FILE_SLOT_EMPTY;
    slot->native = EC_FILE_NATIVE_INVALID;
    slot->mode = 0;
    slot->file = NULL;
    slot->line = 0;
    slot->eof = 0;
    slot->read_failed = 0;
    if (ec_file_active > 0) ec_file_active--;
    ec_file_reset(resource);
    int unresolved = 0;
#if defined(EC_FILE_TEST_FAULTS) && EC_FILE_TEST_FAULTS
    if (ec_file_test_unresolved_close) {
        ec_file_test_unresolved_close = 0;
        unresolved = 1;
    }
#endif
    ec_file_status status;
    if (unresolved) {
        status = EC_FILE_STATUS_CLOSE_ERROR;
    } else {
        status = ec_file_native_close(native);
        if (status != EC_FILE_STATUS_SUCCESS) unresolved = 1;
    }
    if (unresolved) ec_file_unresolved_closes++;
#if defined(EC_FILE_TEST_FAULTS) && EC_FILE_TEST_FAULTS
    if (ec_file_test_fail_close) {
        ec_file_test_fail_close = 0;
        status = EC_FILE_STATUS_CLOSE_ERROR;
    }
#endif
    return status;
}

EC_RUNTIME_FN ec_file_status ec_file_write(ec_file *resource, ec_string content,
                                           int64_t *completed,
                                           const char *file, int line) {
    if (completed != NULL) *completed = 0;
    if (completed == NULL) return EC_FILE_STATUS_UNSUPPORTED_OPERATION;
    if (ec_file_validate(resource, file, line) == EC_FILE_DESCRIPTOR_CLOSED) {
        return EC_FILE_STATUS_UNSUPPORTED_OPERATION;
    }
    int64_t slot_index = ec_file_registry_find(resource);
    ec_file_slot *slot = ec_file_registry_slot(slot_index);
    if (slot == NULL) {
        ec_runtime_fail(EC_R_FILE_REGISTRY_FAILURE, file, line);
    }
    if (slot->mode == EC_FILE_MODE_READ) {
        return EC_FILE_STATUS_UNSUPPORTED_OPERATION;
    }
    if (content.length > 0 && content.data == NULL) {
        return EC_FILE_STATUS_IO_ERROR;
    }
    size_t offset = 0;
    ec_file_status status = EC_FILE_STATUS_SUCCESS;
    while (offset < content.length) {
        size_t remaining = content.length - offset;
        size_t chunk = remaining > (size_t)0x7FFFFFFF ? (size_t)0x7FFFFFFF : remaining;
#if defined(EC_FILE_TEST_FAULTS) && EC_FILE_TEST_FAULTS
        if (ec_file_test_fail_after != (size_t)-1 &&
            offset >= ec_file_test_fail_after) {
            status = EC_FILE_STATUS_IO_ERROR;
            break;
        }
        if (ec_file_test_fail_after != (size_t)-1 &&
            chunk > ec_file_test_fail_after - offset) {
            chunk = ec_file_test_fail_after - offset;
        }
        if (ec_file_test_write_chunk != 0 && chunk > ec_file_test_write_chunk) {
            chunk = ec_file_test_write_chunk;
        }
#endif
#if defined(_WIN32)
        DWORD written = 0;
#if defined(EC_FILE_TEST_FAULTS) && EC_FILE_TEST_FAULTS
        if (ec_file_test_zero_progress) {
            ec_file_test_zero_progress = 0;
            written = 0;
        } else if (!WriteFile((HANDLE)(intptr_t)slot->native,
                              content.data + offset, (DWORD)chunk, &written, NULL)) {
            status = ec_file_map_windows(GetLastError());
            break;
        }
#else
        if (!WriteFile((HANDLE)(intptr_t)slot->native,
                       content.data + offset, (DWORD)chunk, &written, NULL)) {
            status = ec_file_map_windows(GetLastError());
            break;
        }
#endif
        if (written == 0) {
            status = EC_FILE_STATUS_IO_ERROR;
            break;
        }
        size_t progress = (size_t)written;
#if defined(EC_FILE_TEST_FAULTS) && EC_FILE_TEST_FAULTS
        if (ec_file_test_impossible_progress) {
            ec_file_test_impossible_progress = 0;
            progress = chunk + 1;
        }
#endif
        if (!ec_file_progress_valid(progress, chunk, remaining) ||
            offset > SIZE_MAX - progress) {
            ec_runtime_fail(EC_R_FILE_PROGRESS, file, line);
        }
        offset += progress;
#else
        ssize_t written;
#if defined(EC_FILE_TEST_FAULTS) && EC_FILE_TEST_FAULTS
        if (ec_file_test_zero_progress) {
            ec_file_test_zero_progress = 0;
            written = 0;
        } else {
            written = write(slot->native, content.data + offset, chunk);
        }
#else
        written = write(slot->native, content.data + offset, chunk);
#endif
        if (written < 0) {
            if (errno == EINTR) continue;
            status = ec_file_map_errno(errno);
            break;
        }
        if (written == 0) {
            status = EC_FILE_STATUS_IO_ERROR;
            break;
        }
        size_t progress = (size_t)written;
#if defined(EC_FILE_TEST_FAULTS) && EC_FILE_TEST_FAULTS
        if (ec_file_test_impossible_progress) {
            ec_file_test_impossible_progress = 0;
            progress = chunk + 1;
        }
#endif
        if (!ec_file_progress_valid(progress, chunk, remaining) ||
            offset > SIZE_MAX - progress) {
            ec_runtime_fail(EC_R_FILE_PROGRESS, file, line);
        }
        offset += progress;
#endif
    }
    *completed = (int64_t)offset;
    return status;
}

EC_RUNTIME_FN ec_file_status ec_file_exists(ec_string path, bool *exists,
                                            const char *file, int line) {
    (void)file;
    (void)line;
    if (exists != NULL) *exists = false;
    if (exists == NULL) return EC_FILE_STATUS_UNSUPPORTED_OPERATION;
    if (!ec_file_path_valid(path)) return EC_FILE_STATUS_INVALID_PATH;
#if defined(EC_FILE_TEST_FAULTS) && EC_FILE_TEST_FAULTS
    if (ec_file_test_fail_metadata) {
        ec_file_test_fail_metadata = 0;
        return EC_FILE_STATUS_IO_ERROR;
    }
#endif
#if defined(_WIN32)
    if (path.length > (size_t)INT_MAX) return EC_FILE_STATUS_INVALID_PATH;
    int wide_length = MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS,
                                          path.data, (int)path.length, NULL, 0);
    if (wide_length <= 0) return EC_FILE_STATUS_INVALID_PATH;
    wchar_t *wide = (wchar_t *)malloc(((size_t)wide_length + 1) * sizeof(wchar_t));
    if (wide == NULL) return EC_FILE_STATUS_RESOURCE_EXHAUSTED;
    if (MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS,
                            path.data, (int)path.length,
                            wide, wide_length) != wide_length) {
        free(wide);
        return EC_FILE_STATUS_INVALID_PATH;
    }
    wide[wide_length] = L'\0';
    HANDLE handle = CreateFileW(
        wide, FILE_READ_ATTRIBUTES,
        FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
        NULL, OPEN_EXISTING, FILE_FLAG_BACKUP_SEMANTICS, NULL);
    DWORD error = GetLastError();
    free(wide);
    if (handle != INVALID_HANDLE_VALUE) {
#if defined(EC_FILE_TEST_FAULTS) && EC_FILE_TEST_FAULTS
        if (ec_file_test_fail_exists_close) {
            ec_file_test_fail_exists_close = 0;
            ec_file_unresolved_closes++;
            *exists = false;
            return EC_FILE_STATUS_CLOSE_ERROR;
        }
#endif
        if (CloseHandle(handle)) {
            *exists = true;
            return EC_FILE_STATUS_SUCCESS;
        }
        ec_file_unresolved_closes++;
        *exists = false;
        return EC_FILE_STATUS_CLOSE_ERROR;
    }
    if (error == ERROR_FILE_NOT_FOUND || error == ERROR_PATH_NOT_FOUND) {
        return EC_FILE_STATUS_SUCCESS;
    }
    return ec_file_map_windows(error);
#else
    char *native = (char *)malloc(path.length + 1);
    if (native == NULL) return EC_FILE_STATUS_RESOURCE_EXHAUSTED;
    memcpy(native, path.data, path.length);
    native[path.length] = '\0';
    struct stat metadata;
    int result = stat(native, &metadata);
    int error = errno;
    free(native);
    if (result == 0) {
        *exists = true;
        return EC_FILE_STATUS_SUCCESS;
    }
    if (error == ENOENT || error == ENOTDIR) return EC_FILE_STATUS_SUCCESS;
    return ec_file_map_errno(error);
#endif
}

EC_RUNTIME_FN ec_file_status ec_file_size(ec_file *resource, int64_t *size,
                                          const char *file, int line) {
    if (size != NULL) *size = 0;
    if (size == NULL) return EC_FILE_STATUS_UNSUPPORTED_OPERATION;
    if (ec_file_validate(resource, file, line) == EC_FILE_DESCRIPTOR_CLOSED) {
        return EC_FILE_STATUS_UNSUPPORTED_OPERATION;
    }
    int64_t slot_index = ec_file_registry_find(resource);
    ec_file_slot *slot = ec_file_registry_slot(slot_index);
    if (slot == NULL) {
        ec_runtime_fail(EC_R_FILE_REGISTRY_FAILURE, file, line);
    }
#if defined(EC_FILE_TEST_FAULTS) && EC_FILE_TEST_FAULTS
    if (ec_file_test_fail_metadata) {
        ec_file_test_fail_metadata = 0;
        return EC_FILE_STATUS_IO_ERROR;
    }
#endif
#if defined(_WIN32)
    if (GetFileType((HANDLE)(intptr_t)slot->native) != FILE_TYPE_DISK) {
        return EC_FILE_STATUS_INVALID_KIND;
    }
    BY_HANDLE_FILE_INFORMATION information;
    if (!GetFileInformationByHandle((HANDLE)(intptr_t)slot->native, &information)) {
        return ec_file_map_windows(GetLastError());
    }
    if ((information.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY) != 0) {
        return EC_FILE_STATUS_INVALID_KIND;
    }
    LARGE_INTEGER value;
    if (!GetFileSizeEx((HANDLE)(intptr_t)slot->native, &value)) {
        return ec_file_map_windows(GetLastError());
    }
    if (value.QuadPart < 0) return EC_FILE_STATUS_SIZE_OVERFLOW;
#if defined(EC_FILE_TEST_FAULTS) && EC_FILE_TEST_FAULTS
    if (ec_file_test_fail_size_overflow) {
        ec_file_test_fail_size_overflow = 0;
        return EC_FILE_STATUS_SIZE_OVERFLOW;
    }
#endif
    *size = (int64_t)value.QuadPart;
    return EC_FILE_STATUS_SUCCESS;
#else
    struct stat metadata;
    if (fstat(slot->native, &metadata) != 0) {
        return ec_file_map_errno(errno);
    }
    if (!S_ISREG(metadata.st_mode)) return EC_FILE_STATUS_INVALID_KIND;
    if (metadata.st_size < 0 || (uintmax_t)metadata.st_size > (uintmax_t)INT64_MAX) {
        return EC_FILE_STATUS_SIZE_OVERFLOW;
    }
#if defined(EC_FILE_TEST_FAULTS) && EC_FILE_TEST_FAULTS
    if (ec_file_test_fail_size_overflow) {
        ec_file_test_fail_size_overflow = 0;
        return EC_FILE_STATUS_SIZE_OVERFLOW;
    }
#endif
    *size = (int64_t)metadata.st_size;
    return EC_FILE_STATUS_SUCCESS;
#endif
}

EC_RUNTIME_FN void ec_file_read_consume(ec_file_slot *slot, size_t count) {
    if (slot == NULL) return;
    slot->read_offset += count;
    if (slot->read_offset >= slot->read_length) {
        slot->read_offset = 0;
        slot->read_length = 0;
    }
}

/* Returns 1 on success, 0 on append failure, -1 when the destination cannot
   represent or reserve the required length. The read buffer is unchanged on
   every failure path. */
EC_RUNTIME_FN int ec_file_read_commit(ec_file_slot *slot,
                                      ec_dynamic_string *destination,
                                      size_t deliver,
                                      const char *file, int line) {
    if (slot == NULL || slot->read_buffer == NULL ||
        slot->read_offset > slot->read_length) {
        return -1;
    }
    size_t retained = slot->read_length - slot->read_offset;
    if (deliver == 0 || deliver > retained) {
        return -1;
    }
    if (destination->length > (int64_t)(INT64_MAX - 1) ||
        deliver > (size_t)(INT64_MAX - 1 - destination->length)) {
        return -1;
    }
    int64_t required = destination->length + (int64_t)deliver;
    if (!ec_string_reserve(destination, required, file, line)) return -1;
    ec_string view = ec_make_string(
        (const char *)slot->read_buffer + slot->read_offset, deliver);
    if (!ec_string_append(destination, view, file, line)) return 0;
    ec_file_read_consume(slot, deliver);
    return 1;
}

EC_RUNTIME_FN ec_file_status ec_file_end(ec_file *resource, bool *end,
                                         const char *file, int line) {
    if (end != NULL) *end = false;
    if (ec_file_validate(resource, file, line) == EC_FILE_DESCRIPTOR_CLOSED) {
        return EC_FILE_STATUS_UNSUPPORTED_OPERATION;
    }
    int64_t slot_index = ec_file_registry_find(resource);
    ec_file_slot *slot = ec_file_registry_slot(slot_index);
    if (slot == NULL) {
        ec_runtime_fail(EC_R_FILE_REGISTRY_FAILURE, file, line);
    }
    if (slot->mode != EC_FILE_MODE_READ) {
        return EC_FILE_STATUS_UNSUPPORTED_OPERATION;
    }
    if (end == NULL) return EC_FILE_STATUS_UNSUPPORTED_OPERATION;
    if (slot->read_failed) return EC_FILE_STATUS_INVALID_ENCODING;
    *end = slot->eof && slot->read_offset == slot->read_length;
    return EC_FILE_STATUS_SUCCESS;
}

EC_RUNTIME_FN ec_file_status ec_file_read(ec_file *resource,
                                          ec_dynamic_string *destination,
                                          int64_t requested,
                                          int64_t *completed,
                                          const char *file, int line) {
    if (completed != NULL) *completed = 0;
    if (ec_file_validate(resource, file, line) == EC_FILE_DESCRIPTOR_CLOSED) {
        return EC_FILE_STATUS_UNSUPPORTED_OPERATION;
    }
    int64_t slot_index = ec_file_registry_find(resource);
    ec_file_slot *slot = ec_file_registry_slot(slot_index);
    if (slot == NULL) {
        ec_runtime_fail(EC_R_FILE_REGISTRY_FAILURE, file, line);
    }
    if (slot->mode != EC_FILE_MODE_READ) {
        return EC_FILE_STATUS_UNSUPPORTED_OPERATION;
    }
    if (destination == NULL || completed == NULL) {
        return EC_FILE_STATUS_UNSUPPORTED_OPERATION;
    }
    ec_string_validate_owner(destination, file, line);
    *completed = 0;
    size_t wanted = 0;
    if (!ec_size_from_i64(requested, &wanted)) {
        return EC_FILE_STATUS_REQUEST_TOO_SMALL;
    }
    if (slot->read_failed) return EC_FILE_STATUS_INVALID_ENCODING;
    if (wanted == 0) return EC_FILE_STATUS_SUCCESS;
    if (slot->eof && slot->read_offset == slot->read_length) {
        return EC_FILE_STATUS_SUCCESS;
    }
    if (!ec_file_read_buffer_prepare(slot)) {
        return EC_FILE_STATUS_RESOURCE_EXHAUSTED;
    }

    size_t retained = slot->read_length - slot->read_offset;
    while (retained < 4 && !slot->eof) {
        size_t available = slot->read_capacity - slot->read_length;
        if (available == 0 && slot->read_offset > 0) {
            memmove(slot->read_buffer, slot->read_buffer + slot->read_offset,
                    retained);
            slot->read_offset = 0;
            slot->read_length = retained;
            available = slot->read_capacity - slot->read_length;
        }
        if (available == 0) break;
        size_t target = available;
        if (target > (size_t)0x7FFFFFFF) target = (size_t)0x7FFFFFFF;
#if defined(EC_FILE_TEST_FAULTS) && EC_FILE_TEST_FAULTS
        if (ec_file_test_read_chunk != 0 && target > ec_file_test_read_chunk) {
            target = ec_file_test_read_chunk;
        }
        if (ec_file_test_fail_read) {
            ec_file_test_fail_read = 0;
            return EC_FILE_STATUS_IO_ERROR;
        }
#endif
#if defined(_WIN32)
        DWORD got = 0;
        if (!ReadFile((HANDLE)(intptr_t)slot->native,
                      slot->read_buffer + slot->read_length,
                      (DWORD)target, &got, NULL)) {
            return ec_file_map_windows(GetLastError());
        }
        size_t native_read = (size_t)got;
#else
        ssize_t got = read(slot->native,
                           slot->read_buffer + slot->read_length, target);
        if (got < 0) {
            if (errno == EINTR) continue;
            return ec_file_map_errno(errno);
        }
        size_t native_read = (size_t)got;
#endif
        if (native_read == 0) {
            slot->eof = 1;
            break;
        }
#if defined(EC_FILE_TEST_FAULTS) && EC_FILE_TEST_FAULTS
        if (ec_file_test_impossible_read) {
            ec_file_test_impossible_read = 0;
            native_read = target + 1;
        }
#endif
        if (native_read > target) {
            ec_runtime_fail(EC_R_FILE_PROGRESS, file, line);
        }
        slot->read_length += native_read;
        retained += native_read;
    }

    const unsigned char *data = slot->read_buffer + slot->read_offset;
    int invalid = 0;
    size_t prefix = ec_string_utf8_prefix((const char *)data, retained, &invalid);
    if (invalid || (slot->eof && prefix < retained)) {
        slot->read_failed = 1;
        slot->read_offset = 0;
        slot->read_length = 0;
        return EC_FILE_STATUS_INVALID_ENCODING;
    }

    size_t deliver = prefix;
    if (deliver > wanted) {
        int boundary_invalid = 0;
        deliver = ec_string_utf8_prefix((const char *)data, wanted, &boundary_invalid);
        if (boundary_invalid) {
            slot->read_failed = 1;
            slot->read_offset = 0;
            slot->read_length = 0;
            return EC_FILE_STATUS_INVALID_ENCODING;
        }
    }
    if (deliver == 0) {
        if (retained == 0) return EC_FILE_STATUS_SUCCESS;
        if (prefix > 0) return EC_FILE_STATUS_REQUEST_TOO_SMALL;
        slot->read_failed = 1;
        slot->read_offset = 0;
        slot->read_length = 0;
        return EC_FILE_STATUS_INVALID_ENCODING;
    }
    int commit = ec_file_read_commit(slot, destination, deliver, file, line);
    if (commit < 0) return EC_FILE_STATUS_RESOURCE_EXHAUSTED;
    if (commit == 0) return EC_FILE_STATUS_IO_ERROR;
    *completed = (int64_t)deliver;
    return EC_FILE_STATUS_SUCCESS;
}

EC_RUNTIME_FN int ec_file_read_path_text(ec_string path,
                                         ec_dynamic_string *destination,
                                         const char *file, int line) {
    if (destination == NULL) return 0;
    ec_string_validate_owner(destination, file, line);
    ec_dynamic_string staged = ec_string_create();
    ec_file resource = ec_file_init();
    ec_file_status status = ec_file_open(&resource, path, EC_FILE_MODE_READ,
                                         file, line);
    if (status != EC_FILE_STATUS_SUCCESS) {
        ec_string_free(&staged, file, line);
        return 0;
    }
    const int64_t limit = INT64_C(64) * INT64_C(1024) * INT64_C(1024);
    int64_t size = 0;
    if (ec_file_size(&resource, &size, file, line) == EC_FILE_STATUS_SUCCESS &&
        size > limit) {
        (void)ec_file_close(&resource, file, line);
        ec_string_free(&staged, file, line);
        return 0;
    }
    int64_t total = 0;
    for (;;) {
        int64_t remaining = limit - total;
        ec_dynamic_string probe = ec_string_create();
        ec_dynamic_string *target = &staged;
        int64_t request = remaining >= 4
                              ? (remaining > (int64_t)EC_FILE_READ_BUFFER_SIZE
                                     ? (int64_t)EC_FILE_READ_BUFFER_SIZE
                                     : remaining)
                              : 4;
        int using_probe = remaining < 4;
        if (using_probe) target = &probe;
        int64_t completed = 0;
        status = ec_file_read(&resource, target, request, &completed, file, line);
        if (status != EC_FILE_STATUS_SUCCESS) {
            ec_string_free(&probe, file, line);
            (void)ec_file_close(&resource, file, line);
            ec_string_free(&staged, file, line);
            return 0;
        }
        if (using_probe) {
            if (completed > remaining) {
                ec_string_free(&probe, file, line);
                (void)ec_file_close(&resource, file, line);
                ec_string_free(&staged, file, line);
                return 0;
            }
            if (completed > 0) {
                ec_string view = ec_make_string(
                    probe.storage, (size_t)completed);
                if (!ec_string_append(&staged, view, file, line)) {
                    ec_string_free(&probe, file, line);
                    (void)ec_file_close(&resource, file, line);
                    ec_string_free(&staged, file, line);
                    return 0;
                }
            }
            ec_string_free(&probe, file, line);
        }
        total += completed;
        if (total > limit) {
            (void)ec_file_close(&resource, file, line);
            ec_string_free(&staged, file, line);
            return 0;
        }
        bool end = false;
        status = ec_file_end(&resource, &end, file, line);
        if (status != EC_FILE_STATUS_SUCCESS) {
            (void)ec_file_close(&resource, file, line);
            ec_string_free(&staged, file, line);
            return 0;
        }
        if (end) break;
        if (completed == 0) {
            (void)ec_file_close(&resource, file, line);
            ec_string_free(&staged, file, line);
            return 0;
        }
    }
    status = ec_file_close(&resource, file, line);
    if (status != EC_FILE_STATUS_SUCCESS) {
        ec_string_free(&staged, file, line);
        return 0;
    }
    ec_string_replace(destination, &staged, file, line);
    return 1;
}

EC_RUNTIME_FN int ec_file_write_text(ec_string path, ec_string content,
                                     const char *file, int line) {
    if (content.length > 0 && content.data == NULL) return 0;
    ec_file resource = ec_file_init();
    ec_file_status status = ec_file_open(&resource, path, EC_FILE_MODE_WRITE, file, line);
    if (status != EC_FILE_STATUS_SUCCESS) return 0;
    int64_t completed = 0;
    status = ec_file_write(&resource, content, &completed, file, line);
    ec_file_status close_status = ec_file_close(&resource, file, line);
    return status == EC_FILE_STATUS_SUCCESS && close_status == EC_FILE_STATUS_SUCCESS;
}
"#
}

/// DO021 owned dynamic UTF-8 text runtime. Emitted only when `elib.string` is
/// imported; storage uses the shared memory runtime's recoverable allocation
/// cores and registry.
pub(crate) fn string_runtime() -> &'static str {
    r#"
/* --- EC runtime: owned dynamic UTF-8 strings --- */

#define EC_STRING_MAGIC UINT32_C(0x45435354)
#define EC_STRING_STATE_VALID 0
#define EC_STRING_STORAGE_TAG UINT64_C(0xFFFFFFFFFFF00001)

typedef struct {
    uint32_t magic;
    uint32_t state;
    uint64_t allocation_identity;
    int64_t length;
    int64_t capacity;
    char *storage;
} ec_dynamic_string;

_Static_assert(sizeof(ec_dynamic_string) == 40, "EC dynamic-string ABI mismatch");
_Static_assert(_Alignof(ec_dynamic_string) == 8, "EC dynamic-string alignment mismatch");
_Static_assert(offsetof(ec_dynamic_string, length) == 16,
               "EC dynamic-string length offset mismatch");
_Static_assert(offsetof(ec_dynamic_string, capacity) == 24,
               "EC dynamic-string capacity offset mismatch");
_Static_assert(offsetof(ec_dynamic_string, storage) == 32,
               "EC dynamic-string storage offset mismatch");

typedef struct {
    uint64_t identity;
    char *base;
    int64_t capacity;
    int64_t length;
    uintptr_t owner;
} ec_string_record;

/* EC_RUNTIME_TYPES_END */

static ec_string_record *ec_string_records = NULL;
static size_t ec_string_record_capacity = 0;
static size_t ec_string_record_count = 0;
static uint64_t ec_string_next_identity = 1;

#if defined(EC_STRING_TEST_FAULTS) && EC_STRING_TEST_FAULTS
static int ec_string_test_fail_registry = 0;
static int ec_string_test_fail_alloc = 0;
static int ec_string_test_fail_realloc = 0;
static int ec_string_test_capacity_overflow = 0;

EC_RUNTIME_FN void ec_string_test_fail_registry_next(void) { ec_string_test_fail_registry = 1; }
EC_RUNTIME_FN void ec_string_test_fail_alloc_next(void) { ec_string_test_fail_alloc = 1; }
EC_RUNTIME_FN void ec_string_test_fail_realloc_next(void) { ec_string_test_fail_realloc = 1; }
EC_RUNTIME_FN void ec_string_test_capacity_overflow_next(void) {
    ec_string_test_capacity_overflow = 1;
}
EC_RUNTIME_FN size_t ec_string_test_active_count(void) { return ec_string_record_count; }
EC_RUNTIME_FN size_t ec_string_test_registry_capacity(void) { return ec_string_record_capacity; }
EC_RUNTIME_FN void ec_string_test_reset(void) {
    ec_string_test_fail_registry = 0;
    ec_string_test_fail_alloc = 0;
    ec_string_test_fail_realloc = 0;
    ec_string_test_capacity_overflow = 0;
}
#endif

EC_RUNTIME_FN int ec_string_valid_utf8(const char *data, size_t length) {
    size_t index = 0;
    while (index < length) {
        unsigned char first = (unsigned char)data[index];
        if (first < 0x80) {
            index++;
        } else if (first >= 0xC2 && first <= 0xDF) {
            if (index + 1 >= length) return 0;
            if (((unsigned char)data[index + 1] & 0xC0) != 0x80) return 0;
            index += 2;
        } else if (first == 0xE0) {
            if (index + 2 >= length) return 0;
            unsigned char second = (unsigned char)data[index + 1];
            unsigned char third = (unsigned char)data[index + 2];
            if (second < 0xA0 || second > 0xBF || (third & 0xC0) != 0x80) return 0;
            index += 3;
        } else if (first >= 0xE1 && first <= 0xEC) {
            if (index + 2 >= length) return 0;
            if ((((unsigned char)data[index + 1]) & 0xC0) != 0x80 ||
                (((unsigned char)data[index + 2]) & 0xC0) != 0x80) return 0;
            index += 3;
        } else if (first == 0xED) {
            if (index + 2 >= length) return 0;
            unsigned char second = (unsigned char)data[index + 1];
            unsigned char third = (unsigned char)data[index + 2];
            if (second < 0x80 || second > 0x9F || (third & 0xC0) != 0x80) return 0;
            index += 3;
        } else if (first >= 0xEE && first <= 0xEF) {
            if (index + 2 >= length) return 0;
            if ((((unsigned char)data[index + 1]) & 0xC0) != 0x80 ||
                (((unsigned char)data[index + 2]) & 0xC0) != 0x80) return 0;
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
            if ((((unsigned char)data[index + 1]) & 0xC0) != 0x80 ||
                (((unsigned char)data[index + 2]) & 0xC0) != 0x80 ||
                (((unsigned char)data[index + 3]) & 0xC0) != 0x80) return 0;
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

EC_RUNTIME_FN size_t ec_string_utf8_prefix(const char *data, size_t length,
                                            int *invalid) {
    size_t index = 0;
    *invalid = 0;
    while (index < length) {
        unsigned char first = (unsigned char)data[index];
        size_t needed = 0;
        if (first < 0x80) {
            needed = 1;
        } else if (first >= 0xC2 && first <= 0xDF) {
            needed = 2;
        } else if (first >= 0xE0 && first <= 0xEF) {
            needed = 3;
        } else if (first >= 0xF0 && first <= 0xF4) {
            needed = 4;
        } else {
            *invalid = 1;
            break;
        }
        if (index + needed > length) break;
        unsigned char second = needed > 1 ? (unsigned char)data[index + 1] : 0;
        unsigned char third = needed > 2 ? (unsigned char)data[index + 2] : 0;
        unsigned char fourth = needed > 3 ? (unsigned char)data[index + 3] : 0;
        int ok = 1;
        if (needed == 2) {
            ok = (second & 0xC0) == 0x80;
        } else if (needed == 3) {
            if (first == 0xE0) ok = second >= 0xA0 && second <= 0xBF;
            else if (first == 0xED) ok = second >= 0x80 && second <= 0x9F;
            else ok = second >= 0x80 && second <= 0xBF;
            ok = ok && (third & 0xC0) == 0x80;
        } else if (needed == 4) {
            if (first == 0xF0) ok = second >= 0x90 && second <= 0xBF;
            else if (first == 0xF4) ok = second >= 0x80 && second <= 0x8F;
            else ok = second >= 0x80 && second <= 0xBF;
            ok = ok && (third & 0xC0) == 0x80 && (fourth & 0xC0) == 0x80;
        }
        if (!ok) {
            *invalid = 1;
            break;
        }
        index += needed;
    }
    return index;
}

EC_RUNTIME_FN ec_dynamic_string ec_string_create(void) {
    ec_dynamic_string value;
    value.magic = EC_STRING_MAGIC;
    value.state = EC_STRING_STATE_VALID;
    value.allocation_identity = 0;
    value.length = 0;
    value.capacity = 0;
    value.storage = NULL;
    return value;
}

EC_RUNTIME_FN int ec_string_registry_prepare(void) {
#if defined(EC_STRING_TEST_FAULTS) && EC_STRING_TEST_FAULTS
    if (ec_string_test_fail_registry) {
        ec_string_test_fail_registry = 0;
        return 0;
    }
#endif
    if (ec_string_record_count < ec_string_record_capacity) return 1;
    size_t new_capacity = ec_string_record_capacity == 0 ? 4 : ec_string_record_capacity * 2;
    if (new_capacity < ec_string_record_capacity) return 0;
    if (new_capacity > SIZE_MAX / sizeof(ec_string_record)) return 0;
    ec_string_record *records = (ec_string_record *)realloc(
        ec_string_records, new_capacity * sizeof(ec_string_record));
    if (records == NULL) return 0;
    ec_string_records = records;
    ec_string_record_capacity = new_capacity;
    return 1;
}

EC_RUNTIME_FN ec_string_record *ec_string_registry_find(uint64_t identity) {
    for (size_t index = 0; index < ec_string_record_count; index++) {
        if (ec_string_records[index].identity == identity) {
            return &ec_string_records[index];
        }
    }
    return NULL;
}

EC_RUNTIME_FN int ec_string_registry_insert(char *base, int64_t capacity,
                                            int64_t length,
                                            const ec_dynamic_string *owner,
                                            uint64_t *identity_out) {
    if (!ec_string_registry_prepare()) return 0;
    if (ec_string_next_identity == 0) return 0;
    uint64_t identity = ec_string_next_identity++;
    ec_string_records[ec_string_record_count].identity = identity;
    ec_string_records[ec_string_record_count].base = base;
    ec_string_records[ec_string_record_count].capacity = capacity;
    ec_string_records[ec_string_record_count].length = length;
    ec_string_records[ec_string_record_count].owner = (uintptr_t)owner;
    ec_string_record_count++;
    *identity_out = identity;
    return 1;
}

EC_RUNTIME_FN void ec_string_registry_update(uint64_t identity, char *base,
                                             int64_t capacity, int64_t length,
                                             const ec_dynamic_string *owner) {
    ec_string_record *record = ec_string_registry_find(identity);
    if (record == NULL) {
        ec_runtime_fail(EC_R_STRING_REGISTRY_FAILURE, "string", 0);
    }
    record->base = base;
    record->capacity = capacity;
    record->length = length;
    record->owner = (uintptr_t)owner;
}

EC_RUNTIME_FN void ec_string_registry_remove(uint64_t identity) {
    for (size_t index = 0; index < ec_string_record_count; index++) {
        if (ec_string_records[index].identity == identity) {
            ec_string_records[index] = ec_string_records[ec_string_record_count - 1];
            ec_string_record_count--;
            return;
        }
    }
    ec_runtime_fail(EC_R_STRING_REGISTRY_FAILURE, "string", 0);
}

EC_RUNTIME_FN void ec_string_validate(const ec_dynamic_string *value,
                                      const char *file, int line) {
    if (value == NULL) {
        ec_runtime_fail(EC_R_NULL_DEREFERENCE, file, line);
    }
    if (value->magic != EC_STRING_MAGIC || value->state != EC_STRING_STATE_VALID) {
        ec_runtime_fail(EC_R_INVALID_DYNAMIC_STRING, file, line);
    }
    if (value->length < 0 || value->capacity < 0 ||
        value->length > value->capacity) {
        ec_runtime_fail(EC_R_INVALID_STRING_STATE, file, line);
    }
    if (value->capacity == 0) {
        if (value->storage != NULL || value->allocation_identity != 0) {
            ec_runtime_fail(EC_R_INVALID_STRING_STATE, file, line);
        }
        return;
    }
    if (value->storage == NULL || value->allocation_identity == 0) {
        ec_runtime_fail(EC_R_INVALID_STRING_STATE, file, line);
    }
    const ec_string_record *record =
        ec_string_registry_find(value->allocation_identity);
    if (record == NULL || record->base != value->storage ||
        record->capacity != value->capacity) {
        ec_runtime_fail(EC_R_STALE_DYNAMIC_STRING, file, line);
    }
    if (record->length != value->length) {
        ec_runtime_fail(EC_R_INVALID_STRING_STATE, file, line);
    }
    if (record->owner != (uintptr_t)value) {
        ec_runtime_fail(EC_R_STRING_REGISTRY_FAILURE, file, line);
    }
}

EC_RUNTIME_FN void ec_string_validate_owner(const ec_dynamic_string *value,
                                            const char *file, int line) {
    ec_string_validate(value, file, line);
}

EC_RUNTIME_FN int ec_string_capacity_alloc_size(int64_t capacity, size_t *out) {
    if (capacity < 0 || capacity >= INT64_MAX || out == NULL) return 0;
    uint64_t requested = (uint64_t)capacity + 1;
    if (requested > (uint64_t)SIZE_MAX) return 0;
    *out = (size_t)requested;
    return 1;
}

EC_RUNTIME_FN int ec_string_grow(ec_dynamic_string *value, int64_t requested,
                                 const char *file, int line) {
    if (requested < 0 || requested <= value->capacity) return 1;
    int64_t new_capacity = value->capacity;
    int64_t doubled = value->capacity > INT64_MAX / 2
                          ? INT64_MAX
                          : value->capacity * 2;
    if (doubled > new_capacity) new_capacity = doubled;
    if (requested > new_capacity) new_capacity = requested;
    if (new_capacity < requested || new_capacity >= INT64_MAX) return 0;
    size_t allocation_size = 0;
    if (!ec_string_capacity_alloc_size(new_capacity, &allocation_size)) return 0;

#if defined(EC_STRING_TEST_FAULTS) && EC_STRING_TEST_FAULTS
    if (value->storage == NULL && ec_string_test_fail_alloc) {
        ec_string_test_fail_alloc = 0;
        return 0;
    }
    if (value->storage != NULL && ec_string_test_fail_realloc) {
        ec_string_test_fail_realloc = 0;
        return 0;
    }
#endif

    void *allocated = NULL;
    int result;
    if (value->storage == NULL) {
        if (!ec_string_registry_prepare()) return 0;
        result = ec_memory_allocate_core((int64_t)allocation_size, 1, 1,
                                         EC_STRING_STORAGE_TAG,
                                         "DynamicString storage", file, line,
                                         &allocated);
        if (result != EC_MEMORY_RESULT_OK || allocated == NULL) return 0;
        char *resized = (char *)allocated;
        uint64_t identity = 0;
        if (!ec_string_registry_insert(resized, new_capacity, 0, value,
                                       &identity)) {
            ec_memory_free(resized, EC_STRING_STORAGE_TAG, file, line);
            return 0;
        }
        value->storage = resized;
        value->allocation_identity = identity;
        value->capacity = new_capacity;
        value->storage[0] = '\0';
        return 1;
    }

    result = ec_memory_reallocate_core(value->storage, (int64_t)allocation_size,
                                       1, 1, EC_STRING_STORAGE_TAG,
                                       "DynamicString storage", file, line,
                                       &allocated);
    if (result != EC_MEMORY_RESULT_OK || allocated == NULL) return 0;
    char *resized = (char *)allocated;
    value->storage = resized;
    value->capacity = new_capacity;
    ec_string_registry_update(value->allocation_identity, resized, new_capacity,
                              value->length, value);
    value->storage[value->length] = '\0';
    return 1;
}

EC_RUNTIME_FN int ec_string_append(ec_dynamic_string *value, ec_string text,
                                   const char *file, int line) {
    ec_string_validate_owner(value, file, line);
    if (text.length > 0 && text.data == NULL) return 0;
    if (text.length > 0 && !ec_string_valid_utf8(text.data, text.length)) return 0;
    if (value->storage != NULL && text.length > 0) {
        uintptr_t source = (uintptr_t)text.data;
        uintptr_t base = (uintptr_t)value->storage;
        uintptr_t limit = base + (uintptr_t)(value->capacity + 1);
        if (source >= base && source < limit) return 0;
    }
    if (value->length > (int64_t)(INT64_MAX - 1) ||
        text.length > (size_t)(INT64_MAX - 1 - value->length)) {
        return 0;
    }
    int64_t required = value->length + (int64_t)text.length;
    if (required >= INT64_MAX) return 0;
    if (!ec_string_grow(value, required, file, line)) return 0;
    if (text.length > 0) {
        memcpy(value->storage + value->length, text.data, text.length);
    }
    value->length = required;
    if (value->storage != NULL) {
        value->storage[value->length] = '\0';
    }
    if (value->allocation_identity != 0) {
        ec_string_registry_update(value->allocation_identity, value->storage,
                                  value->capacity, value->length, value);
    }
    return 1;
}

EC_RUNTIME_FN int ec_string_reserve(ec_dynamic_string *value, int64_t requested,
                                    const char *file, int line) {
    ec_string_validate_owner(value, file, line);
    if (requested < 0) return 0;
#if defined(EC_STRING_TEST_FAULTS) && EC_STRING_TEST_FAULTS
    if (ec_string_test_capacity_overflow) {
        ec_string_test_capacity_overflow = 0;
        return 0;
    }
#endif
    return ec_string_grow(value, requested, file, line);
}

EC_RUNTIME_FN ec_string ec_string_view(const ec_dynamic_string *value,
                                       const char *file, int line) {
    ec_string_validate(value, file, line);
    return ec_make_string(value->storage, (size_t)value->length);
}

EC_RUNTIME_FN int64_t ec_string_length(const ec_dynamic_string *value,
                                       const char *file, int line) {
    ec_string_validate(value, file, line);
    return value->length;
}

EC_RUNTIME_FN int64_t ec_string_capacity(const ec_dynamic_string *value,
                                         const char *file, int line) {
    ec_string_validate(value, file, line);
    return value->capacity;
}

EC_RUNTIME_FN void ec_string_clear(ec_dynamic_string *value,
                                   const char *file, int line) {
    ec_string_validate_owner(value, file, line);
    value->length = 0;
    if (value->storage != NULL) {
        value->storage[0] = '\0';
        ec_string_registry_update(value->allocation_identity, value->storage,
                                  value->capacity, 0, value);
    }
}

EC_RUNTIME_FN void ec_string_free(ec_dynamic_string *value,
                                  const char *file, int line) {
    ec_string_validate_owner(value, file, line);
    if (value->allocation_identity == 0) {
        value->length = 0;
        value->capacity = 0;
        value->storage = NULL;
        return;
    }
    uint64_t identity = value->allocation_identity;
    char *storage = value->storage;
    ec_string_registry_remove(identity);
    ec_memory_free(storage, EC_STRING_STORAGE_TAG, file, line);
    value->allocation_identity = 0;
    value->length = 0;
    value->capacity = 0;
    value->storage = NULL;
}

EC_RUNTIME_FN void ec_string_replace(ec_dynamic_string *destination,
                                     ec_dynamic_string *source,
                                     const char *file, int line) {
    ec_string_validate_owner(destination, file, line);
    ec_string_validate_owner(source, file, line);
    if (destination->allocation_identity != 0) {
        uint64_t identity = destination->allocation_identity;
        char *storage = destination->storage;
        ec_string_registry_remove(identity);
        ec_memory_free(storage, EC_STRING_STORAGE_TAG, file, line);
    }
    destination->allocation_identity = source->allocation_identity;
    destination->length = source->length;
    destination->capacity = source->capacity;
    destination->storage = source->storage;
    if (destination->allocation_identity != 0) {
        ec_string_registry_update(destination->allocation_identity,
                                  destination->storage, destination->capacity,
                                  destination->length, destination);
    }
    source->allocation_identity = 0;
    source->length = 0;
    source->capacity = 0;
    source->storage = NULL;
}

EC_RUNTIME_FN int ec_string_valid_compare(const ec_dynamic_string *left,
                                          const ec_dynamic_string *right,
                                          const char *file, int line) {
    ec_string_validate(left, file, line);
    ec_string_validate(right, file, line);
    size_t common = (size_t)(left->length < right->length ? left->length
                                                          : right->length);
    for (size_t index = 0; index < common; index++) {
        unsigned char lhs = (unsigned char)left->storage[index];
        unsigned char rhs = (unsigned char)right->storage[index];
        if (lhs < rhs) return -1;
        if (lhs > rhs) return 1;
    }
    if (left->length < right->length) return -1;
    if (left->length > right->length) return 1;
    return 0;
}

EC_RUNTIME_FN int32_t ec_string_compare(const ec_dynamic_string *left,
                                        const ec_dynamic_string *right,
                                        const char *file, int line) {
    return (int32_t)ec_string_valid_compare(left, right, file, line);
}

EC_RUNTIME_FN void ec_display_dynamic_string(const ec_dynamic_string *value,
                                             const char *file, int line) {
    ec_string_validate(value, file, line);
    ec_string view;
    view.data = value->storage != NULL ? value->storage : "";
    view.length = (size_t)value->length;
    ec_display_string(view);
}
"#
}

/// DO022 approved beginner standard-input runtime. Emitted only when
/// `elib.input` is imported; it shares the owned-text runtime for staging and
/// replacement. Interactive Windows consoles use wide Unicode input while
/// redirected streams remain UTF-8 byte streams.
pub(crate) fn input_runtime() -> &'static str {
    r#"
/* --- EC runtime: UTF-8 standard input --- */

#if defined(_WIN32)
#include <windows.h>
#include <io.h>
#else
#include <errno.h>
#include <unistd.h>
#endif

#define EC_INPUT_MAX_LINE (INT64_C(1024) * INT64_C(1024))
#define EC_INPUT_BYTE_BUFFER_SIZE 4096

/* EC_RUNTIME_TYPES_END */

static unsigned char *ec_input_line_data = NULL;
static size_t ec_input_line_length = 0;
static size_t ec_input_line_capacity = 0;
static unsigned char ec_input_byte_buffer[EC_INPUT_BYTE_BUFFER_SIZE];
static size_t ec_input_byte_start = 0;
static size_t ec_input_byte_end = 0;
static int ec_input_byte_eof = 0;

#if defined(EC_INPUT_TEST_FAULTS) && EC_INPUT_TEST_FAULTS
static int ec_input_test_fail_line_alloc = 0;
static int ec_input_test_fail_staging_alloc = 0;
static int ec_input_test_fail_native = 0;

EC_RUNTIME_FN void ec_input_test_fail_line_alloc_next(void) {
    ec_input_test_fail_line_alloc = 1;
}
EC_RUNTIME_FN void ec_input_test_fail_staging_alloc_next(void) {
    ec_input_test_fail_staging_alloc = 1;
}
EC_RUNTIME_FN void ec_input_test_fail_native_next(void) {
    ec_input_test_fail_native = 1;
}
EC_RUNTIME_FN void ec_input_test_reset(void) {
    ec_input_test_fail_line_alloc = 0;
    ec_input_test_fail_staging_alloc = 0;
    ec_input_test_fail_native = 0;
}
#endif

EC_RUNTIME_FN void ec_input_line_reset(void) {
    ec_input_line_length = 0;
}

/* Returns 1 on success, 0 on allocation failure, -1 when the 1 MiB limit is
   exceeded. The caller drains the rest of the line in both failure cases. */
EC_RUNTIME_FN int ec_input_line_push(unsigned char byte) {
    if (ec_input_line_length >= (size_t)EC_INPUT_MAX_LINE) return -1;
    if (ec_input_line_length == ec_input_line_capacity) {
        size_t new_capacity =
            ec_input_line_capacity == 0 ? 4096 : ec_input_line_capacity * 2;
        if (new_capacity > (size_t)EC_INPUT_MAX_LINE) {
            new_capacity = (size_t)EC_INPUT_MAX_LINE;
        }
        if (new_capacity <= ec_input_line_capacity) return -1;
#if defined(EC_INPUT_TEST_FAULTS) && EC_INPUT_TEST_FAULTS
        if (ec_input_test_fail_line_alloc) {
            ec_input_test_fail_line_alloc = 0;
            return 0;
        }
#endif
        unsigned char *resized =
            (unsigned char *)realloc(ec_input_line_data, new_capacity);
        if (resized == NULL) return 0;
        ec_input_line_data = resized;
        ec_input_line_capacity = new_capacity;
    }
    ec_input_line_data[ec_input_line_length++] = byte;
    return 1;
}

EC_RUNTIME_FN int ec_input_native_byte(unsigned char *byte) {
#if defined(EC_INPUT_TEST_FAULTS) && EC_INPUT_TEST_FAULTS
    if (ec_input_test_fail_native) {
        ec_input_test_fail_native = 0;
        return -1;
    }
#endif
    if (ec_input_byte_start < ec_input_byte_end) {
        *byte = ec_input_byte_buffer[ec_input_byte_start++];
        return 1;
    }
    if (ec_input_byte_eof) return 0;
    for (;;) {
#if defined(_WIN32)
        HANDLE input = GetStdHandle(STD_INPUT_HANDLE);
        DWORD got = 0;
        if (input == INVALID_HANDLE_VALUE ||
            !ReadFile(input, ec_input_byte_buffer,
                      (DWORD)sizeof(ec_input_byte_buffer), &got, NULL)) {
            DWORD error = GetLastError();
            if (error == ERROR_BROKEN_PIPE || error == ERROR_HANDLE_EOF) {
                ec_input_byte_eof = 1;
                return 0;
            }
            return -1;
        }
        size_t native_read = (size_t)got;
#else
        ssize_t got = read(0, ec_input_byte_buffer, sizeof(ec_input_byte_buffer));
        if (got < 0) {
            if (errno == EINTR) continue;
            return -1;
        }
        size_t native_read = (size_t)got;
#endif
        if (native_read == 0) {
            ec_input_byte_eof = 1;
            return 0;
        }
        ec_input_byte_start = 0;
        ec_input_byte_end = native_read;
        *byte = ec_input_byte_buffer[ec_input_byte_start++];
        return 1;
    }
}

EC_RUNTIME_FN int ec_input_finalize(ec_dynamic_string *destination,
                                    const char *file, int line) {
    int invalid = 0;
    size_t prefix = ec_string_utf8_prefix(
        (const char *)ec_input_line_data, ec_input_line_length, &invalid);
    if (invalid || prefix != ec_input_line_length) return 0;
    ec_dynamic_string staged = ec_string_create();
    if (ec_input_line_length > 0) {
#if defined(EC_INPUT_TEST_FAULTS) && EC_INPUT_TEST_FAULTS
        if (ec_input_test_fail_staging_alloc) {
            ec_input_test_fail_staging_alloc = 0;
            ec_string_free(&staged, file, line);
            return 0;
        }
#endif
        ec_string view =
            ec_make_string((const char *)ec_input_line_data, ec_input_line_length);
        if (!ec_string_append(&staged, view, file, line)) {
            ec_string_free(&staged, file, line);
            return 0;
        }
    }
    ec_string_replace(destination, &staged, file, line);
    return 1;
}

EC_RUNTIME_FN int ec_input_line_bytes(ec_dynamic_string *destination,
                                      const char *file, int line) {
    ec_input_line_reset();
    int discard = 0;
    int complete = 0;
    int has_byte = 0;
    unsigned char byte = 0;
    for (;;) {
        if (!has_byte) {
            int got = ec_input_native_byte(&byte);
            if (got < 0) return 0;
            if (got == 0) break;
        } else {
            has_byte = 0;
        }
        if (byte == '\n') {
            complete = 1;
            break;
        }
        if (byte == '\r') {
            unsigned char next = 0;
            int next_got = ec_input_native_byte(&next);
            if (next_got < 0) return 0;
            if (next_got == 0) {
                if (!discard) {
                    int push = ec_input_line_push('\r');
                    if (push <= 0) discard = 1;
                }
                complete = 1;
                break;
            }
            if (next == '\n') {
                complete = 1;
                break;
            }
            if (!discard) {
                int push = ec_input_line_push('\r');
                if (push <= 0) discard = 1;
            }
            byte = next;
            has_byte = 1;
            continue;
        }
        if (!discard) {
            int push = ec_input_line_push(byte);
            if (push <= 0) discard = 1;
        }
    }
    if (discard) return 0;
    if (!complete && ec_input_line_length == 0) return 0;
    return ec_input_finalize(destination, file, line);
}

#if defined(_WIN32)
static WCHAR ec_input_wide_buffer[1024];
static size_t ec_input_wide_start = 0;
static size_t ec_input_wide_end = 0;
static int ec_input_wide_eof = 0;
static WCHAR ec_input_wide_pending = 0;
static int ec_input_wide_pending_valid = 0;

EC_RUNTIME_FN int ec_input_console_unit(WCHAR *unit) {
    if (ec_input_wide_pending_valid) {
        ec_input_wide_pending_valid = 0;
        *unit = ec_input_wide_pending;
        return 1;
    }
    if (ec_input_wide_start < ec_input_wide_end) {
        *unit = ec_input_wide_buffer[ec_input_wide_start++];
        return 1;
    }
    if (ec_input_wide_eof) return 0;
    for (;;) {
#if defined(EC_INPUT_TEST_FAULTS) && EC_INPUT_TEST_FAULTS
        if (ec_input_test_fail_native) {
            ec_input_test_fail_native = 0;
            return -1;
        }
#endif
        DWORD got = 0;
        if (!ReadConsoleW(GetStdHandle(STD_INPUT_HANDLE), ec_input_wide_buffer,
                          (DWORD)(sizeof(ec_input_wide_buffer) /
                                  sizeof(ec_input_wide_buffer[0])),
                          &got, NULL)) {
            if (GetLastError() == ERROR_OPERATION_ABORTED) return 0;
            return -1;
        }
        if (got == 0) {
            ec_input_wide_eof = 1;
            return 0;
        }
        ec_input_wide_start = 0;
        ec_input_wide_end = (size_t)got;
        *unit = ec_input_wide_buffer[ec_input_wide_start++];
        return 1;
    }
}

EC_RUNTIME_FN int ec_input_console_codepoint(uint32_t *codepoint, int *invalid) {
    *invalid = 0;
    WCHAR unit = 0;
    int got = ec_input_console_unit(&unit);
    if (got <= 0) return got;
    if (unit >= 0xD800 && unit <= 0xDBFF) {
        WCHAR low = 0;
        int low_got = ec_input_console_unit(&low);
        if (low_got <= 0) {
            *invalid = 1;
            return low_got;
        }
        if (low < 0xDC00 || low > 0xDFFF) {
            *invalid = 1;
            ec_input_wide_pending = low;
            ec_input_wide_pending_valid = 1;
            return 1;
        }
        *codepoint = 0x10000u +
                     (((uint32_t)unit - 0xD800u) << 10) +
                     ((uint32_t)low - 0xDC00u);
        return 1;
    }
    if (unit >= 0xDC00 && unit <= 0xDFFF) {
        *invalid = 1;
        return 1;
    }
    *codepoint = (uint32_t)unit;
    return 1;
}

EC_RUNTIME_FN size_t ec_input_encode_utf8(uint32_t codepoint,
                                           unsigned char out[4]) {
    if (codepoint <= 0x7Fu) {
        out[0] = (unsigned char)codepoint;
        return 1;
    }
    if (codepoint <= 0x7FFu) {
        out[0] = (unsigned char)(0xC0u | (codepoint >> 6));
        out[1] = (unsigned char)(0x80u | (codepoint & 0x3Fu));
        return 2;
    }
    if (codepoint >= 0xD800u && codepoint <= 0xDFFFu) return 0;
    if (codepoint <= 0xFFFFu) {
        out[0] = (unsigned char)(0xE0u | (codepoint >> 12));
        out[1] = (unsigned char)(0x80u | ((codepoint >> 6) & 0x3Fu));
        out[2] = (unsigned char)(0x80u | (codepoint & 0x3Fu));
        return 3;
    }
    if (codepoint <= 0x10FFFFu) {
        out[0] = (unsigned char)(0xF0u | (codepoint >> 18));
        out[1] = (unsigned char)(0x80u | ((codepoint >> 12) & 0x3Fu));
        out[2] = (unsigned char)(0x80u | ((codepoint >> 6) & 0x3Fu));
        out[3] = (unsigned char)(0x80u | (codepoint & 0x3Fu));
        return 4;
    }
    return 0;
}

EC_RUNTIME_FN int ec_input_line_console(ec_dynamic_string *destination,
                                        const char *file, int line) {
    ec_input_line_reset();
    int discard = 0;
    int complete = 0;
    int invalid = 0;
    int has_codepoint = 0;
    uint32_t codepoint = 0;
    for (;;) {
        int bad = 0;
        if (!has_codepoint) {
            int got = ec_input_console_codepoint(&codepoint, &bad);
            if (got < 0) return 0;
            if (got == 0) {
                if (bad) invalid = 1;
                break;
            }
        } else {
            has_codepoint = 0;
        }
        if (bad) {
            invalid = 1;
            continue;
        }
        if (codepoint == 0x0Au) {
            complete = 1;
            break;
        }
        if (codepoint == 0x0Du) {
            uint32_t next = 0;
            int next_bad = 0;
            int next_got = ec_input_console_codepoint(&next, &next_bad);
            if (next_got < 0) return 0;
            if (next_got == 0) {
                if (!discard) {
                    int push = ec_input_line_push('\r');
                    if (push <= 0) discard = 1;
                }
                if (next_bad) invalid = 1;
                complete = 1;
                break;
            }
            if (next_bad) {
                invalid = 1;
                continue;
            }
            if (next == 0x0Au) {
                complete = 1;
                break;
            }
            if (!discard) {
                int push = ec_input_line_push('\r');
                if (push <= 0) discard = 1;
            }
            codepoint = next;
            has_codepoint = 1;
            continue;
        }
        unsigned char encoded[4];
        size_t count = ec_input_encode_utf8(codepoint, encoded);
        if (count == 0) {
            invalid = 1;
            continue;
        }
        if (!discard) {
            for (size_t index = 0; index < count; index++) {
                int push = ec_input_line_push(encoded[index]);
                if (push <= 0) {
                    discard = 1;
                    break;
                }
            }
        }
    }
    if (discard || invalid) return 0;
    if (!complete && ec_input_line_length == 0) return 0;
    return ec_input_finalize(destination, file, line);
}
#endif

EC_RUNTIME_FN int ec_input_line(ec_dynamic_string *destination,
                                const char *file, int line) {
    if (destination == NULL) {
        ec_runtime_fail(EC_R_NULL_DEREFERENCE, file, line);
    }
    ec_string_validate_owner(destination, file, line);
#if defined(_WIN32)
    HANDLE handle = GetStdHandle(STD_INPUT_HANDLE);
    DWORD mode = 0;
    if (handle != INVALID_HANDLE_VALUE && GetConsoleMode(handle, &mode)) {
        return ec_input_line_console(destination, file, line);
    }
#endif
    return ec_input_line_bytes(destination, file, line);
}
"#
}

/// DO023 approved mathematical runtime. Emitted for `elib.math` use; integer
/// helpers require no C math library, decimal helpers use the C17 math library.
/// DO024 selective mathematical runtime: status and integer-only core.
pub(crate) fn math_core_runtime() -> &'static str {
    r#"/* --- EC runtime: approved mathematical status and integer core --- */
typedef int32_t ec_math_status;

enum {
    EC_MATH_STATUS_SUCCESS = 0,
    EC_MATH_STATUS_DOMAIN = 1,
    EC_MATH_STATUS_OVERFLOW = 2,
    EC_MATH_STATUS_POLE = 3,
    EC_MATH_STATUS_INVALID = 4
};

/* EC_RUNTIME_TYPES_END */

EC_RUNTIME_FN void ec_math_beginner_fail(ec_math_status status,
                                          const char *file, int line) {
    switch (status) {
        case EC_MATH_STATUS_DOMAIN:
            ec_runtime_fail(EC_R_MATH_DOMAIN, file, line);
        case EC_MATH_STATUS_OVERFLOW:
            ec_runtime_fail(EC_R_MATH_OVERFLOW, file, line);
        case EC_MATH_STATUS_POLE:
            ec_runtime_fail(EC_R_MATH_POLE, file, line);
        case EC_MATH_STATUS_INVALID:
        default:
            ec_runtime_fail(EC_R_MATH_INVALID, file, line);
    }
}

EC_RUNTIME_FN int32_t ec_math_abs_i32(int32_t value, const char *file, int line) {
    if (value == INT32_MIN) {
        ec_runtime_fail(EC_R_MATH_ABS_OVERFLOW, file, line);
    }
    return value < 0 ? -value : value;
}

EC_RUNTIME_FN int64_t ec_math_abs_i64(int64_t value, const char *file, int line) {
    if (value == INT64_MIN) {
        ec_runtime_fail(EC_R_MATH_ABS_OVERFLOW, file, line);
    }
    return value < 0 ? -value : value;
}

EC_RUNTIME_FN int32_t ec_math_min_i32(int32_t left, int32_t right) {
    return left < right ? left : right;
}

EC_RUNTIME_FN int32_t ec_math_max_i32(int32_t left, int32_t right) {
    return left > right ? left : right;
}

EC_RUNTIME_FN int64_t ec_math_min_i64(int64_t left, int64_t right) {
    return left < right ? left : right;
}

EC_RUNTIME_FN int64_t ec_math_max_i64(int64_t left, int64_t right) {
    return left > right ? left : right;
}

EC_RUNTIME_FN ec_math_status ec_math_try_abs_i32(int32_t value, int32_t *out,
                                                 const char *file, int line) {
    (void)file;
    (void)line;
    if (out == NULL) return EC_MATH_STATUS_INVALID;
    if (value == INT32_MIN) return EC_MATH_STATUS_OVERFLOW;
    *out = value < 0 ? -value : value;
    return EC_MATH_STATUS_SUCCESS;
}

EC_RUNTIME_FN ec_math_status ec_math_try_abs_i64(int64_t value, int64_t *out,
                                                 const char *file, int line) {
    (void)file;
    (void)line;
    if (out == NULL) return EC_MATH_STATUS_INVALID;
    if (value == INT64_MIN) return EC_MATH_STATUS_OVERFLOW;
    *out = value < 0 ? -value : value;
    return EC_MATH_STATUS_SUCCESS;
}
"#
}

/// DO024 selective mathematical runtime: decimal helpers requiring <math.h>.
pub(crate) fn math_decimal_runtime() -> &'static str {
    r#"/* --- EC runtime: approved decimal mathematical operations --- */
#include <math.h>

/* EC_RUNTIME_TYPES_END */

EC_RUNTIME_FN float ec_math_abs_f32(float value, const char *file, int line) {
    if (!isfinite(value)) ec_runtime_fail(EC_R_MATH_INVALID, file, line);
    return fabsf(value);
}

EC_RUNTIME_FN float ec_math_min_f32(float left, float right,
                                      const char *file, int line) {
    if (!isfinite(left) || !isfinite(right)) {
        ec_runtime_fail(EC_R_MATH_INVALID, file, line);
    }
    if (left == 0.0f && right == 0.0f) {
        return (signbit(left) || signbit(right)) ? -0.0f : 0.0f;
    }
    return left < right ? left : right;
}

EC_RUNTIME_FN float ec_math_max_f32(float left, float right,
                                      const char *file, int line) {
    if (!isfinite(left) || !isfinite(right)) {
        ec_runtime_fail(EC_R_MATH_INVALID, file, line);
    }
    if (left == 0.0f && right == 0.0f) {
        return (signbit(left) && signbit(right)) ? -0.0f : 0.0f;
    }
    return left > right ? left : right;
}

EC_RUNTIME_FN ec_math_status ec_math_try_abs_f32(float value, float *out,
                                                 const char *file, int line) {
    (void)file;
    (void)line;
    if (out == NULL || !isfinite(value)) return EC_MATH_STATUS_INVALID;
    *out = fabsf(value);
    return EC_MATH_STATUS_SUCCESS;
}

EC_RUNTIME_FN ec_math_status ec_math_try_pow(float base, float exponent,
                                             float *out, const char *file,
                                             int line) {
    (void)file;
    (void)line;
    if (out == NULL || !isfinite(base) || !isfinite(exponent)) {
        return EC_MATH_STATUS_INVALID;
    }
    if (base == 0.0f && exponent < 0.0f) return EC_MATH_STATUS_POLE;
    if (base == 0.0f && exponent > 0.0f) {
        float zero = 0.0f;
        if (signbit(base) && exponent == truncf(exponent) &&
            fmodf(exponent, 2.0f) != 0.0f) {
            zero = -0.0f;
        }
        *out = zero;
        return EC_MATH_STATUS_SUCCESS;
    }
    if (base < 0.0f && exponent != truncf(exponent)) {
        return EC_MATH_STATUS_DOMAIN;
    }
    float result = powf(base, exponent);
    if (isnan(result)) return EC_MATH_STATUS_DOMAIN;
    if (isinf(result)) return EC_MATH_STATUS_OVERFLOW;
    *out = result;
    return EC_MATH_STATUS_SUCCESS;
}

EC_RUNTIME_FN ec_math_status ec_math_try_sqrt(float value, float *out,
                                              const char *file, int line) {
    (void)file;
    (void)line;
    if (out == NULL || !isfinite(value)) return EC_MATH_STATUS_INVALID;
    if (value < 0.0f) return EC_MATH_STATUS_DOMAIN;
    float result = sqrtf(value);
    if (!isfinite(result)) return EC_MATH_STATUS_OVERFLOW;
    *out = result;
    return EC_MATH_STATUS_SUCCESS;
}

EC_RUNTIME_FN ec_math_status ec_math_try_tan(float value, float *out,
                                             const char *file, int line) {
    (void)file;
    (void)line;
    if (out == NULL || !isfinite(value)) return EC_MATH_STATUS_INVALID;
    float result = tanf(value);
    if (isnan(result)) return EC_MATH_STATUS_DOMAIN;
    if (isinf(result)) return EC_MATH_STATUS_OVERFLOW;
    *out = result;
    return EC_MATH_STATUS_SUCCESS;
}

EC_RUNTIME_FN ec_math_status ec_math_try_log(float value, float *out,
                                             const char *file, int line) {
    (void)file;
    (void)line;
    if (out == NULL || !isfinite(value)) return EC_MATH_STATUS_INVALID;
    if (value == 0.0f) {
        return signbit(value) ? EC_MATH_STATUS_DOMAIN : EC_MATH_STATUS_POLE;
    }
    if (value < 0.0f) return EC_MATH_STATUS_DOMAIN;
    float result = logf(value);
    if (!isfinite(result)) return EC_MATH_STATUS_OVERFLOW;
    *out = result;
    return EC_MATH_STATUS_SUCCESS;
}

EC_RUNTIME_FN ec_math_status ec_math_try_log10(float value, float *out,
                                               const char *file, int line) {
    (void)file;
    (void)line;
    if (out == NULL || !isfinite(value)) return EC_MATH_STATUS_INVALID;
    if (value == 0.0f) {
        return signbit(value) ? EC_MATH_STATUS_DOMAIN : EC_MATH_STATUS_POLE;
    }
    if (value < 0.0f) return EC_MATH_STATUS_DOMAIN;
    float result = log10f(value);
    if (!isfinite(result)) return EC_MATH_STATUS_OVERFLOW;
    *out = result;
    return EC_MATH_STATUS_SUCCESS;
}

EC_RUNTIME_FN ec_math_status ec_math_try_exp(float value, float *out,
                                             const char *file, int line) {
    (void)file;
    (void)line;
    if (out == NULL || !isfinite(value)) return EC_MATH_STATUS_INVALID;
    float result = expf(value);
    if (isinf(result)) return EC_MATH_STATUS_OVERFLOW;
    if (isnan(result)) return EC_MATH_STATUS_INVALID;
    *out = result;
    return EC_MATH_STATUS_SUCCESS;
}

EC_RUNTIME_FN float ec_math_beginner_unary(ec_math_status status, float value,
                                            const char *file, int line) {
    if (status != EC_MATH_STATUS_SUCCESS) {
        ec_math_beginner_fail(status, file, line);
    }
    return value;
}

EC_RUNTIME_FN float ec_math_pow_beginner(float base, float exponent,
                                          const char *file, int line) {
    float result = 0.0f;
    ec_math_status status = ec_math_try_pow(base, exponent, &result, file, line);
    return ec_math_beginner_unary(status, result, file, line);
}

EC_RUNTIME_FN float ec_math_sqrt_beginner(float value, const char *file, int line) {
    float result = 0.0f;
    ec_math_status status = ec_math_try_sqrt(value, &result, file, line);
    return ec_math_beginner_unary(status, result, file, line);
}

EC_RUNTIME_FN float ec_math_tan_beginner(float value, const char *file, int line) {
    float result = 0.0f;
    ec_math_status status = ec_math_try_tan(value, &result, file, line);
    return ec_math_beginner_unary(status, result, file, line);
}

EC_RUNTIME_FN float ec_math_log_beginner(float value, const char *file, int line) {
    float result = 0.0f;
    ec_math_status status = ec_math_try_log(value, &result, file, line);
    return ec_math_beginner_unary(status, result, file, line);
}

EC_RUNTIME_FN float ec_math_log10_beginner(float value, const char *file, int line) {
    float result = 0.0f;
    ec_math_status status = ec_math_try_log10(value, &result, file, line);
    return ec_math_beginner_unary(status, result, file, line);
}

EC_RUNTIME_FN float ec_math_exp_beginner(float value, const char *file, int line) {
    float result = 0.0f;
    ec_math_status status = ec_math_try_exp(value, &result, file, line);
    return ec_math_beginner_unary(status, result, file, line);
}

EC_RUNTIME_FN float ec_math_round_beginner(float value, const char *file, int line) {
    if (!isfinite(value)) ec_runtime_fail(EC_R_MATH_INVALID, file, line);
    return roundf(value);
}

EC_RUNTIME_FN float ec_math_floor_beginner(float value, const char *file, int line) {
    if (!isfinite(value)) ec_runtime_fail(EC_R_MATH_INVALID, file, line);
    return floorf(value);
}

EC_RUNTIME_FN float ec_math_ceil_beginner(float value, const char *file, int line) {
    if (!isfinite(value)) ec_runtime_fail(EC_R_MATH_INVALID, file, line);
    return ceilf(value);
}

EC_RUNTIME_FN float ec_math_sin_beginner(float value, const char *file, int line) {
    if (!isfinite(value)) ec_runtime_fail(EC_R_MATH_INVALID, file, line);
    return sinf(value);
}

EC_RUNTIME_FN float ec_math_cos_beginner(float value, const char *file, int line) {
    if (!isfinite(value)) ec_runtime_fail(EC_R_MATH_INVALID, file, line);
    return cosf(value);
}
"#
}
