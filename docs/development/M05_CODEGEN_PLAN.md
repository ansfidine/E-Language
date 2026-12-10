# M05 — C17 Backend Implementation Plan

**Status:** Planned — preparation document for Development Order 005 §28.
**No C code generation is implemented.** M05 begins only after M04.2 quality
gates and a new development order.

## 1. Goal

Lower the typed HIR to deterministic, readable C17, invoke a native toolchain,
and produce executable or library artifacts with checked runtime behavior and
compiler-managed dependencies.

No VM, bytecode engine or mandatory garbage collector.

## 2. Inputs and prerequisites

- Fully typed `HirProgram` from `ec-semantic` (symbols, types, operators, calls,
  conversions, pointer ops, spans).
- Approved ADR-009…020 semantics.
- Runtime-check contract for checked integer arithmetic and traps.
- String representation and ownership rules (literal-only initial scope).
- Prelude bootstrap procedure and bilingual export metadata.
- Include/module resolution for non-Prelude imports (can remain deferred for the
  first M05 slice; unresolved includes must stay explicit warnings/errors).

## 3. Proposed crate and pipeline

```text
compiler/codegen/   # new crate: HIR → C17
runtime/            # checked arithmetic + diagnostics support (C17/header)
```

Pipeline:

1. Validate typed HIR invariants (no `Error` types reach codegen).
2. Lower the Prelude (bootstrap mode) and user functions.
3. Emit deterministic C17 translation units.
4. Determine native headers and linker dependencies from semantic features.
5. Detect a C compiler (`CC`, `gcc`, `clang`; Windows toolchains later).
6. Invoke compiler/linker with argument arrays only (never a shell string).
7. Produce native executable/library in a temporary build directory.
8. Optionally keep generated C (`--keep-c`) and `.eo`/object artifacts.
9. Map C diagnostics back to EC source spans.

## 4. Lowering rules

### Primitives

| EC | C17 |
|---|---|
| byte | `uint8_t` |
| short | `int16_t` |
| integer | `int32_t` |
| long | `int64_t` |
| decimal | `float` |
| double | `double` |
| boolean | `bool` |
| character | `uint32_t` |
| string | `ec_string { const char *data; size_t length; }` |
| void | `void` |
| Pointer<T> | `T *` |

### Checked integer arithmetic

- No signed overflow may occur in generated C (C UB).
- Lower `+ - *` through runtime helpers using `__builtin_*_overflow` where
  available, or portable widen/compare fallbacks.
- Division/remainder by zero and `INT_MIN / -1` must trap with a diagnostic.
- Unary negation must check the minimum value.
- Traps must produce a clear localized runtime message and non-zero exit status.
- Release optimisation must not remove checks.

### Strings

- Immutable `{data,length}` values; literals are static.
- No NUL-termination requirement; embedded NUL preserved.
- Initial M05 scope: literals, assignment/copies of the struct, display; dynamic
  allocation/ownership remains deferred until ADR-012 details are approved.
- `display` emits type-appropriate output via `stdio.h` (formatting per OQ-11).

### Functions and calls

- Deterministic mangling scheme (e.g. `ec_<canonical>_<signature-hash>`), stable
  across runs; Prelude aliases resolve to one symbol.
- Preserve left-to-right evaluation with temporaries/sequenced statements where
  C argument order would be unspecified.
- Entry point lowers to `int main(void)` or `int main(int argc, char **argv)` as
  approved.
- Recursion and forward declarations map to C prototypes.

### Pointers

- `PointerAddress(x)` → `&x`; `PointerValue(p)` → `*p`.
- Writable dereference is an lvalue.
- No pointer arithmetic/null semantics until approved.
- No implicit pointer casts.

## 5. Determinism and generated-code quality

- Stable symbol/type IDs and mangling; sorted dependency emission.
- Readable C with source comments and `#line`-style mapping where practical.
- No timestamps/random identifiers in output.
- Golden-C tests for equivalent FR/EN programs; byte-identical output where
  semantics are equivalent.
- Runtime helper names are reserved/prefixed (`ec_rt_*`).

## 6. Native dependency tracking

The backend derives dependencies from semantic features:

| Feature | Header | Linker |
|---|---|---|
| display | `stdio.h` | — |
| fixed-width integers | `stdint.h` | — |
| boolean | `stdbool.h` | — |
| allocation (future) | `stdlib.h` | — |
| advanced math (future) | `math.h` | `-lm` where needed |
| strings (native ops) | `string.h` | — |
| time (future) | `time.h` | — |

Users do not import ordinary C headers for normal EC functionality.
Third-party native code uses a documented FFI boundary (future).

## 7. Toolchain invocation

- Detect `CC`, `gcc`, `clang`; Windows handled later with a documented matrix.
- Use `std::process::Command` with argument arrays; never shell interpolation.
- Build in a temporary directory; clean up unless `--keep-c`/debug.
- Capture stdout/stderr and convert tool failures into `E-R` diagnostics.
- Support `ec build`, `ec run`, `-o`, `--keep-c`, `--release`, `--debug`.
- Library/executable mode controls entry-point requirements (ADR-020).

## 8. Prelude build and bootstrap

1. Build the Prelude E source in bootstrap mode (no Prelude imports).
2. Emit and compile its translation unit.
3. Link Prelude declarations/objects for user programs.
4. Validate named arithmetic vs operator equivalence at runtime.
5. Cache Prelude artifacts in a deterministic build cache (future).

## 9. Testing strategy

- Golden C snapshots (FR/EN parity, precedence, unary, calls, conversions,
  pointers).
- Compile-and-run tests for every supported feature.
- Checked-arithmetic runtime tests (overflow, division/remainder by zero,
  min/−1, unary negation).
- Pointer aliasing tests (`PointerValue(ptr)=20` changes the variable).
- Function call/recursion/forward-reference tests.
- Prelude availability, both language names, canonical identity and equivalence
  with operators.
- Entry-point modes: executable vs library; argument forms.
- Deterministic builds: repeated runs produce identical C/artefacts.
- Cross-platform CI: Ubuntu, macOS, Windows.
- Failure tests: missing toolchain, compiler errors, missing includes.
- Fuzzing/regression for generated C and resource limits.

## 10. Milestones

| Milestone | Scope |
|---|---|
| M05.1 | Codegen skeleton: HIR validation, C emitter for primitives/display/returns |
| M05.2 | Checked arithmetic + runtime helpers + conversions |
| M05.3 | Functions/calls, Prelude lowering, mangling |
| M05.4 | Pointers, entry-point modes, toolchain invocation, linking |
| M05.5 | Strings (literal-only), source mapping, deterministic build |
| M05.6 | Golden/run/CI suites, fuzz and release hardening for v0.1.0 |

## 11. Exit criteria (v0.1.0)

- French/English reference Hello World compile and run natively.
- Arithmetic reference programs produce the approved output.
- Function/pointer examples compile and run.
- Prelude named arithmetic matches operators.
- Runtime overflow checks demonstrably trap.
- Deterministic C output; dependency tracking works.
- CI green on three platforms.
- Documentation/reporting complete; no unsupported semantics silently accepted.

## 12. Non-goals for the first backend slice

- Dynamic string allocation/ownership.
- File I/O.
- Include/module resolution beyond the Prelude.
- Structures/arrays/control flow before their milestones.
- Overloading/generics.
- Package manager, IDE, debugger, language server, OOP.
- Claims of complete memory safety.

## 13. Risks

- Checked arithmetic lowering complexity and performance.
- Evaluation-order preservation when lowering to C.
- String ownership decisions delaying full support.
- Toolchain discovery/linking differences across platforms.
- Prelude bootstrap recursion/caching.
- Source-mapping quality for C compiler diagnostics.

**Do not begin full M05 implementation without the next development order and a
green M04.2 baseline.**
