# ADR-020: Lexical Scope, Shadowing and Entry-Point Policies

- **Status:** **Approved** (Development Order 005); M04.2 implements nested
  shadowing, same-scope duplicate errors, the optional warning and check-mode
  entry-point policy. Executable/library build enforcement is M05.
- **Date:** 2026-12-10
- **Authority:** Development Order 005 §15–§16
- **Supersedes:** —

## Context

M04.1 left shadowing and entry-point policy pending. The language needs
deterministic scope rules, an optional shadowing warning, Prelude precedence and
a clear distinction between checking and executable builds.

## Decision

### Scopes and shadowing

- Same-scope duplicate declarations are **errors**.
- Variables in nested scopes **may shadow** outer variables.
- Parameters and top-level function locals share the function scope.
- Shadowing is not reassignment; symbol identities remain distinct.
- An **optional shadowing warning** is available (disabled by default); warnings
  never change the exit status.
- Reserved keywords cannot be redeclared.

Resolution order (inner to outer):

1. current block scope,
2. enclosing function/block scopes,
3. program scope,
4. prelude scope (automatically imported names).

### Prelude precedence

- Local declarations take precedence over automatically imported Prelude names.
- Ambiguous explicit imports must produce a diagnostic (future import system).
- Prelude names are ordinary symbols in a parent scope, not keywords.

### Entry-point policy

| Operation | Entry point required |
|---|---|
| `ec check` | **No** |
| `ec build` executable | **Yes** |
| `ec build` library | **No** |
| `ec run` | **Yes** |

Approved entry forms:

```c
fonction principal()
fonction principal(vide)
fonction principal(entier argumentC, texte argumentV[])
```

```c
function main()
function main(void)
function main(integer argumentC, string argumentV[])
```

- Executable entry points must be unique and use an approved signature.
- `argumentC` and `argumentV` are ordinary identifiers.
- M04.2 validates signatures; executable/library build enforcement arrives with
  M05 because those commands do not exist yet.

## Consequences

- The semantic analyzer creates a prelude scope as the parent of the program
  scope; user declarations shadow Prelude symbols.
- Shadowing tests are deterministic; the optional warning is exercised in tests
  without affecting CI exit status.
- `ec check` accepts library-style files without an entry point.
- Missing/duplicate/invalid entry points are diagnosed when an entry point is used
  for executable builds (future command) and signature validation is performed
  now for present entry points.

## Alternatives considered

| Alternative | Why rejected |
|---|---|
| Forbid all shadowing | Simpler but hostile to nested scopes and common teaching examples |
| Allow same-scope duplicates | Ambiguous resolution; rejected |
| Require an entry point for every file | Breaks libraries and headers |
| Prelude as keywords | Collides with user names and violates ADR-018/019 |
| Always-on shadowing warnings | Noisy; the warning is optional |
