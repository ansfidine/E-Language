# ADR-006: Future object-oriented programming

- **Status:** Proposed (deferred to v2.0)
- **Date:** 2026-12-10
- **Authority:** Master Development Specification v1.0 §11
- **Supersedes:** —

## Context

OOP is a mandatory long-term objective for E Language, but the procedural
compiler foundation must be stable first. Vocabulary was requested with
descriptive names (`blueprint` rather than `class`).

## Decision

- OOP must not be implemented before the procedural language reaches a stable
  foundation (v1.0 line).
- English keyword for a class is **`blueprint`** (not `class`); French is
  **`modele`**.
- Proposed future vocabulary (not registered yet): `nouveau`/`new`,
  `constructeur`/`constructor`, `destructeur`/`destructor`, `ceci`/`this`,
  `public`, `prive`/`private`, `protege`/`protected`, `herite`/`extends`,
  `interface`, `abstrait`/`abstract`, `virtuel`/`virtual`,
  `redefinir`/`override`, `statique`/`static`.
- Object lifetime, ownership, inheritance and dispatch semantics require
  separate ADRs before implementation.
- The C backend may implement objects through structures, composition and
  function pointers.

## Consequences

- The keyword registry excludes OOP vocabulary today; `class` is not reserved.
- Parser and type system design should not preclude future nominal types, but
  no OOP hooks may be added speculatively.
- Any movement on OOP requires owner approval and a superseding ADR.

## Alternatives considered

| Alternative | Why rejected for now |
|---|---|
| Implement classes early | Violates the spec-first, foundation-first principle; destabilises the procedural core |
| `class` keyword | Explicitly rejected by the owner in favour of `blueprint` |
| Prototype-based objects | Unapproved; conflicts with a C-like explicitness goal |
