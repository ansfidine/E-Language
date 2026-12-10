# ADR-021: M05 native C17 backend and checked runtime

- **Status:** **Approved and implemented** — direction supplied by Development
  Order 006
- **Date:** 2026-12-11
- **Authority:** Development Order 006 §§10–31
- **Related:** ADR-001, ADR-005, ADR-010, ADR-011, ADR-012, ADR-015, ADR-019, ADR-020

## Context

M04.2 produced checked typed HIR but no executable path. Development Order 006
required a real native compiler, checked runtime arithmetic, actual ELib Prelude
source compilation, safe conversions, deterministic evaluation order, UTF-8
output, automatic native dependencies and cross-platform evidence without
claiming unsupported features.

Development Order 006 also required corrections to four semantic defects found
by independent audit:

1. floating-point-to-integer bounds allowed `2^63` into `long`;
2. matching non-numeric TypeIds could enter arithmetic;
3. binary32 constant evaluation used f64 operations;
4. signed-minimum remainder by `-1` was not an explicit checked contract.

## Decision

### Backend

- Add `compiler/codegen` (`ec-codegen`). It consumes typed HIR, symbol tables
  and type tables. It never reconstructs types from source text and never
  performs keyword replacement.
- Emit deterministic C17: sorted includes, stable symbol-derived names, stable
  temporary numbering, no timestamps or random identifiers.
- Emit prototypes for every function before definitions, enabling forward
  references and recursion.
- Preserve EC evaluation order with explicit temporaries for binary operands
  and call arguments. C operand/argument order is never relied upon.

### Native mapping and runtime

- Fixed-width primitives map exactly to `stdint.h` types; `decimal` → `float`,
  `double` → `double`, `boolean` → `bool`, `character` → `uint32_t`.
  `_Static_assert` checks reject targets that do not provide the approved widths
  or IEEE-754 binary32/binary64 mantissa precision.
- Strings are immutable `{const char *data; size_t length;}` values. Literals
  are static, UTF-8 bytes are octal-escaped, embedded NUL is preserved, and
  display uses explicit lengths (never user format strings).
- Checked integer helpers cover add/subtract/multiply, division/remainder by
  zero, signed minimum `/-1` and `%-1`, unary negation, and explicit narrowing
  conversions. GCC/Clang builtins are used when available; a portable
  pre-checked fallback is emitted otherwise.
- Floating-point operations use explicit `float`/`double` temporaries. Builds
  disable FP contraction (`-ffp-contract=off`); MSVC uses `/fp:precise`. No
  fast-math is used. `%` on floating values remains rejected.
- Floating-to-integer conversion validates the truncated value against
  mathematically correct exclusive upper bounds, including `2^63` for `long`.
- Display appends one newline per statement. Booleans follow the source mode
  (`vrai`/`faux`, `true`/`false`). `decimal` uses `%.9g`, `double` uses `%.17g`
  (round-trip precision), and the runtime standardizes `inf`, `-inf`, `nan`;
  negative zero prints `-0`.

### Prelude

The five arithmetic functions are parsed and semantically analyzed from
`elib/prelude/arithmetic.e` without recursive Prelude injection, then lowered
from HIR to C17. Metadata validation runs at compiler initialization and fails
deterministically on missing implementations, name/keyword collisions,
duplicate canonical identities, or parameter/return mismatches. Prelude bodies
use ordinary EC operators and therefore the same checked runtime helpers.

### CLI, toolchain and diagnostics

- Commands: `ec check`, `ec build`, `ec run`, `ec translate --to c`; build flags
  `-o`, `--keep-c`, `--debug`, `--release`.
- GCC/Clang are supported on Unix; Microsoft `cl` is supported on Windows.
  `EC_CC`/`CC` override detection. Compilers are invoked with argument arrays,
  never shell strings. Toolchains are never downloaded.
- Native dependencies are emitted automatically for the runtime/display
  features (`stdint.h`, `stddef.h`, `stdio.h`, `stdlib.h`, `stdbool.h`,
  `inttypes.h`, `limits.h`, `float.h`). The current runtime needs no external
  math library; the CLI still supports a backend-provided linker-library
  manifest for future dependencies. No user header imports are required.
- Runtime errors use stable `E-R0001`…`E-R0009` codes, localized FR/EN messages,
  original source file/line, and exit status `1`.
- `#line` directives and source comments map generated C and native compiler
  diagnostics back to EC source.
- Entry points with command-line parameters are explicitly rejected by the
  backend until an argument adapter exists. Unresolved includes are rejected for
  native builds and remain partial-check warnings for `ec check`.
- Direct return of a local/parameter address is rejected; indirect pointer
  escape remains outside the memory-safety claim.

### Evidence

- M04.2 correction gate and M05 tests run on Ubuntu, macOS and Windows.
- Native tests compile and execute FR/EN Hello World, arithmetic/Prelude,
  functions, pointers, UTF-8, conversions, evaluation order and runtime errors.
- ASan/UBSan scripts cover checked arithmetic, portable fallback, conversions,
  pointers and strings on Linux/macOS. Windows sanitizer differences are
  documented rather than hidden.

## Consequences

- The project has a real native compiler for the approved subset, still
  pre-alpha.
- Control flow, comparisons, arrays, structures, dynamic strings, file I/O,
  include resolution and general pointer operations remain future work.
- Pointer lifetime safety is limited to implemented checks; no general memory
  safety is claimed.
