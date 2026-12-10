# M08 — Case Sensitive Vocabulary and Simplified Iteration

- **Order:** Development Order 009
- **Branch:** `feature/do009-case-keywords`
- **Base:** M07 `931157f`
- **Status:** Implemented; tri-platform CI green (run `48633061527`); owner
  review pending
- **ADRs:** ADR-034 (case sensitivity/registry), ADR-035 (simplified iteration)

## 1. Delivered scope

### Case sensitivity (Phase A/C)

- Exact keyword/type/intrinsic matching; identifiers, functions, structures and
  fields preserve case.
- `define`, `Define`, `DEFINE` are distinct; `Pointeur`/`Pointer` and the
  pointer intrinsics keep canonical capitalization.
- `E-P0112` localized capitalization suggestion in keyword-required positions.
- Keyword-like identifiers remain legal in identifier positions.
- Unknown type capitalization suggests the type keyword via `E-T0028`.
- One centralized classified `REGISTRY` in `compiler/lexer/src/keywords.rs`.

### Simplified iteration (Phase D/E)

```c
boucle (de 0 a 4) { afficher compter; }
boucle (definir entier i de 0 a 10 pas 2) { afficher i; }

loop (from 0 to 4) { display counter; }
loop (define integer i from 0 to 10 step 2) { display i; }
```

Owner-confirmed contract:

- inclusive endpoints; default step magnitude one;
- automatic direction from start/end; equal endpoints execute once;
- positive step magnitude, zero/negative constants rejected (`E-T0040`) and
  non-constant non-positive steps abort at runtime (`E-R0011`);
- start/end/step evaluated once in source order and captured before the body;
- implicit counter `integer`; explicit counters `byte`, `short`, `integer`,
  `long`;
- read-only counters (`E-T0041` assignment, `E-T0042` address);
- counter shares the body block scope; redeclaration `E-S0001`; nested loops
  shadow and restore; no counter after the loop;
- `break` nearest loop, `continue` advances first, `return` exits function;
- overflow-safe advancement at integer boundaries;
- no floating-point ranges.

## 2. Compiler integration

- **Lexer/registry:** `boucle`/`loop` → `TokenKind::Loop`; contextual header
  words remain identifiers; registry classifications and exact spellings are
  tested.
- **Parser/AST:** `SimplifiedLoopStmt`, optional `LoopCounterDecl`, contextual
  header recognition, canonical `(range-loop ...)` output and bilingual parity.
- **Semantic/HIR:** `HirSimplifiedLoop`, scoped `SymbolKind::LoopCounter`,
  range/step coercion, constant step checks, read-only assignment/address
  checks, pointer provenance and flow integration.
- **Codegen/runtime:** scoped C17 range loop; captured range temporaries;
  direction flag; `ec_check_step_*`; `ec_step_fits_*`; continue label before
  advancement; `E-R0011`.
- **Traditional loops:** unchanged and regression-tested.

## 3. Overflow strategy

Before advancing, generated C compares the positive step with the unsigned
distance from the current counter to the endpoint:

```c
if (!ec_step_fits_i32(counter, end, step, ascending)) break;
counter = ascending ? (counter + step) : (counter - step);
```

Because the step fits within the remaining distance, the following
addition/subtraction cannot overflow. This covers `INT_MAX`, `INT_MIN`,
descending loops, custom steps crossing the endpoint, and non-divisible ranges.

## 4. Diagnostics

| Code | Meaning |
|---|---|
| `E-P0112` | incorrect keyword capitalization with suggestion |
| `E-S0001` | duplicate implicit/explicit counter declaration |
| `E-S0002` | implicit counter used after its loop |
| `E-T0038` | invalid explicit counter type |
| `E-T0039` | non-integer step |
| `E-T0040` | zero/negative constant step |
| `E-T0041` | counter assignment |
| `E-T0042` | counter address-taking |
| `E-R0011` | non-positive runtime step |

## 5. Reference examples

- `examples/en/simplified_loops.e`
- `examples/fr/simplified_loops.e`
- `examples/en/student_management_simplified.e`
- `examples/fr/student_management_simplified.e`

The original M07 student-management example and all traditional loops remain
as regression fixtures.

## 6. Verification

```text
cargo fmt --all -- --check                              PASS
cargo clippy --workspace --all-targets -- -D warnings   PASS
cargo test --workspace                                  372 tests PASS
cargo build --workspace                                 PASS
./scripts/sanitizers.sh                                 PASS
```

Sanitizers include boundary iteration, continue/step advancement and the
runtime `E-R0011` path.

## 7. Deferred

- floating-point ranges;
- step as a signed direction (negative magnitudes are rejected);
- aggregate/pointer counters;
- source-to-source French/English translation (not implemented);
- dynamic arrays and other prior DO008 deferrals.
