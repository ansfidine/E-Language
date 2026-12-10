# ADR-019: Metadata-Based Bilingual Library Exports

- **Status:** **Approved** (Development Order 005); the minimal Prelude
  signature/alias mapping is implemented in M04.2. The illustrative TOML format
  and package-level parsing remain proposed for later milestones.
- **Date:** 2026-12-10
- **Authority:** Development Order 005 §14
- **Supersedes:** —

## Context

French and English library APIs must share one implementation. Registering all
library functions as lexer keywords is prohibited; keyword collisions, stable
canonical identities and future third-party packages require a data-driven
export mechanism.

## Decision

Adopt **metadata-based bilingual exports**.

Illustrative module metadata (implementation format, not public package syntax):

```toml
[module]
id = "elib.prelude"

[[exports]]
symbol = "subtraction"
implementation = "soustraction"
fr = "soustraction"
en = "subtraction"
```

Rules:

- One canonical implementation per export.
- Stable internal symbol identity (`elib.prelude.subtraction` style).
- Language-specific public names (FR/EN) map to the canonical identity.
- Resolution is deterministic.
- Duplicate exports and duplicate public names in one module are errors.
- Public names colliding with reserved keywords are rejected.
- Third-party packages use the same metadata model.
- Future source-translation tools consume the mapping.
- Library functions are **not** registered in the lexer keyword dictionary.

## Initial Prelude mapping

| Canonical | FR public | EN public | Implementation |
|---|---|---|---|
| `elib.prelude.addition` | `addition` | `addition` | `addition` |
| `elib.prelude.subtraction` | `soustraction` | `subtraction` | `soustraction` |
| `elib.prelude.multiplication` | `multiplication` | `multiplication` | `multiplication` |
| `elib.prelude.division` | `division` | `division` | `division` |
| `elib.prelude.modulo` | `modulo` | `modulo` | `modulo` |

## M04.2 implementation scope

- The semantic analyzer injects the Prelude declarations into a dedicated
  **prelude scope** and maps both language names to one canonical symbol.
- Calls resolve through ordinary symbol resolution and are type-checked against
  the Prelude signature.
- The Prelude E source remains the reference implementation; M05 will lower it.
- No package manager or external metadata parser is implemented yet.
- The TOML shape above is illustrative until a package-format specification is
  approved.

## Consequences

- Library functions never become keywords (test-enforced).
- English and French calls resolve to the same canonical symbol (tested).
- Local declarations shadow Prelude names; collisions/ambiguity rules are
  defined in ADR-020.
- The package manager and third-party resolution remain future work.

## Alternatives considered

| Alternative | Why rejected |
|---|---|
| Bilingual header declarations only | Duplicate declarations drift; two implementation risk |
| Source-level export aliases | Requires unapproved syntax |
| Package-level symbol mappings only | Resolution depends on package config; harder to audit |
| Lexer keywords for library names | Violates language/library boundary and causes collisions |
