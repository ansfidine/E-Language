# ADR-054: Header declarations and source implementations

- **Status:** **Approved and implemented (DO016)**
- **Date:** 2026-12-12
- **Related:** ADR-032, ADR-041, ADR-053

## Decision

- A `.eh` header may contain typed function declarations without bodies:
  `function integer square(integer value);` / `fonction entier carre(entier valeur);`.
- A header may import standard or local modules.
- Function bodies are not permitted in headers (`E-M0009`).
- Public structure declarations, aliases, constants and globals in headers are
  not approved in DO016 (`E-M0008`); the internal type architecture remains
  module-aware.
- Implementation association uses the same stem: `calculation.eh` → `calculation.e`,
  `calcul.eh` → `calcul.e`. Loading the header automatically loads that sibling
  implementation when present.
- Multiple implementation files for one header are unsupported.
- A declared public function without an implementation is `E-M0005`.
- Compatible repeated declarations are allowed; conflicting signatures are
  `E-M0003`; duplicate definitions are `E-M0004`.
- Identifier spelling is not translated.
- Functions declared only in an implementation are private to that module.
- Transitive imports are not automatically re-exported.

The automatic `.eh` → `.e` convention and function-only public header surface are
the DO016 policy; broader manifest/search/visibility rules remain pending owner
confirmation.
