# ELib — reference architecture (not compiled yet)

This directory is the future home of the E standard library. **Nothing here is
compiled or imported yet.** The files are reference material for the approved
architecture in ADR-018 and `docs/architecture/ELIB_ARCHITECTURE.md`.

## Planned layout

```text
elib/
├── prelude/       # automatically available E functions
├── include/
│   ├── fr/        # French public headers
│   └── en/        # English public headers
├── core/          # standard-library E modules
├── native/        # C17 low-level implementations
└── tests/         # library test suites
```

## Prelude

`prelude/arithmetic.e` is the integer-only reference implementation. It is
written in French; the English public names (`subtraction`, …) resolve to the
same canonical symbol through export metadata once that mechanism is approved.

The Prelude must be compiled in bootstrap mode (without importing itself) before
ordinary programs can rely on it. No keyword registration is involved.

## Rules

- Do not add empty implementations to claim library support.
- Do not compile or import these files until the Prelude bootstrap and
  arithmetic semantics are approved and M05 code generation exists.
- One implementation per operation; bilingual APIs share it.
- High-level library code in E; native low-level code in C17 behind a documented
  interface.
