# ADR-038: Aggregate correctness, layout limits and compiler resource bounds

- **Status:** **Approved and implemented** — DO010; corrected and extended in DO012
- **Date:** 2026-12-12
- **Related:** ADR-031, ADR-033, ADR-036, ADR-037

## Context

DO010 identified correctness risks that M07 did not demonstrate:

- C17 initializer evaluation order is unspecified;
- inline indexed lvalues could evaluate RHS side effects before bounds checks;
- aggregate size accounting ignored alignment/padding;
- long expressions and large initializers could exhaust the process;
- multiple artifact recovery paths could be discarded.

## Decision

### Initializer order

Aggregate declarations are zero-initialized, then every initializer expression
is materialized by an ordinary assignment in source order. Nested arrays and
structures recurse left-to-right. The compiler does not rely on C initializer
evaluation order.

### Storage-location lowering

- Index expressions are evaluated once into temporaries.
- Bounds checks are emitted immediately into `size_t` location temporaries.
- Nested locations resolve inner-to-outer before outer indices.
- Assignment targets resolve before the RHS is lowered.
- Reads and writes use one lvalue resolver; no lvalue-side-effect reconstruction
  occurs in the final C expression.
- A bounds failure therefore exits before any subsequent index or RHS side
  effect.

### Native layout and limits

- `TypeTable` computes native size/alignment with natural alignment and padding,
  checked arithmetic, recursive aggregate support and a structure nesting cap.
- Generated structures carry `_Static_assert` size/alignment/offset verification.
- Generated array wrappers carry size, alignment and data-offset assertions.
- The authoritative 64-bit native layout is used for pointers, `size_t` and
  strings; host `usize` is never used to derive language layout.
- Per-aggregate limit: 64 KiB.
- Cumulative local/temporary storage per function: 256 KiB (`E-C0009`).
  This counts declared parameters, explicit locals, compiler temporaries and
  aggregate copies emitted in the function. It is **not** a stack-safety
  guarantee: recursion, nested calls, ABI-generated spill slots, native
  compiler stack overhead and OS stack limits can still exhaust the stack.
- Generated C text per translation unit: 64 MiB (`E-C0010`), enforced while
  writing through a shared bounded writer, not after assembling the output.
- Source file size: 16 MiB.
- The CLI still uses an explicit 16 MiB worker stack, but correctness no longer
  depends on it alone.

### Resource controls

- Parser nesting limit: 96.
- Binary-chain limit: 256 operators (`E-P0113`).
- Initializer element limit: 4096 (`E-P0113`/`E-T0044`).
- Semantic expression depth: 192 (`E-T0043`).
- Structure nesting: 64.
- Diagnostics retained per stage: 200; long source lines are truncated in
  rendered diagnostics.
- Generated C size and source size are rejected before publication/native
  compilation.

### Artifact recovery

When executable publication fails and generated-C rollback also fails, both
recovery artifact paths are reported. Staging is preserved. Secondary recovery
errors are never silently discarded.

## Consequences

Pathological inputs produce deterministic diagnostics or controlled backend
errors rather than stack exhaustion or unbounded output. Limits are
implementation limits, not language semantics.
