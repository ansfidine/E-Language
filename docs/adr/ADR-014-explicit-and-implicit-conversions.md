# ADR-014: Explicit and implicit conversions

- **Status:** **Proposed** — requires owner approval
- **Date:** 2026-12-10
- **Authority:** Development Order 002, §7
- **Supersedes:** —

## Context

Implicit conversions are a major source of silent bugs. E must decide which
conversions are implicit (safe/ widening), which require explicit syntax, and
which are forbidden.

## Decision (proposed)

### Implicit conversions (value-preserving only)

| From | To | Rationale |
|---|---|---|
| `court` (i16) | `entier` (i32), `long` (i64) | Widening |
| `entier` (i32) | `long` (i64) | Widening |
| `octet` (u8) | `entier`, `long` | Value-preserving widening |
| `entier` (i32) | `double` (binary64) | Exact: binary64 holds all i32 exactly |
| `decimal` (binary32) | `double` (binary64) | Exact widening |
| integer literals | any integer type they fit | Per ADR-013 |

### Explicit conversions only

- `double` → `decimal` (narrowing)
- `double`/`decimal` → any integer type
- `long` → `entier` / `court` / `octet`
- `entier` → `decimal` (binary32 cannot represent all i32 exactly)
- `long` → `double` (loss beyond 2^53)
- Any pointer conversion

The **syntax** for explicit conversion is not approved. No cast operator or
keyword may be implemented until the owner approves one; this ADR only records
the conversion policy.

### Forbidden implicitly

- Any narrowing conversion listed above.
- Conversions between `booleen`/`boolean` and numeric types.
- Conversions between pointer types (except the future `nul` rule, `OQ-17`).

## Consequences

- `define decimal d = 3.14;` is accepted because the literal is typed in
  context (ADR-013), not because `double` narrows implicitly.
- No silent precision or range loss.
- Until explicit conversion syntax exists, some valid programs cannot be
  written; this is intentional and must be stated in the teaching material.

## Trade-offs and alternatives

| Alternative | Trade-off |
|---|---|
| C-style implicit conversions | Familiar but allows silent narrowing; rejected |
| All conversions explicit | Safest, but verbose for harmless widening |
| `as`-style cast keyword | A candidate for approval; not yet decided |

## Approval required

Approve the widening table, the explicit-only list, and request the owner to
choose a conversion syntax.
