# ADR-016: Separation of console output and file writing

- **Status:** **Approved** — language-design decision (Development Order 003).
  **DO019 amendment:** the approved boolean path helper
  `ecrire(chemin, contenu)` / `write(path, content) -> boolean` is implemented;
  advanced file resources/reading remain pending under `OQ-27`.
- **Date:** 2026-12-10
- **Authority:** Development Order 003 §5 and §12
- **Supersedes:** The earlier decision that `ecrire` / `write` represented
  console output

## Context

The original design used `ecrire` / `write` for console output. That conflates
two different operations with different semantics, error handling and resource
management. The owner has approved a strict separation and requires that
console output never require parentheses or C-style format specifiers.

## Decision

| French | English | Responsibility |
|---|---|---|
| `afficher` | `display` | **Console output** |
| `ecrire` | `write` | **File writing** (boolean path helper implemented in DO019; advanced resources pending) |

### Console output

- `afficher` / `display` is the only console-output statement.
- No parentheses and no C-style format specifiers are required:

```c
definir entier age = 19;
afficher age;
afficher "Bonjour";
```

```c
define integer age = 19;
display age;
display "Hello";
```

- The compiler will select the output representation according to the
  expression type. Exact formatting (newlines, numeric formatting, multiple
  operands) remains `OQ-11`.

### File writing

- `ecrire` / `write` are reserved **exclusively** for file writing. They are not
  aliases of `afficher` / `display`.
- Illustrative syntax only (not approved, not implemented):

```c
ecrire("data.txt", age);
write("data.txt", age);
```

- File I/O semantics require a separate approved specification covering file
  creation, overwrite/append, handles, encoding, resource management, error
  handling, closing and return values (`OQ-27`).
- At M03.1 the compiler rejected `ecrire` / `write` explicitly with the
  localized unsupported-feature diagnostic `E-P0109`. DO019 supersedes that
  rejection for the approved boolean path helper; advanced file semantics
  remain pending under `OQ-27`.
- Under no circumstances may `ecrire` / `write` silently generate console
  output.

## Consequences

- The keyword registry contains **39** approved entries at M04.2 (38 when this
  ADR was written; the conversion keyword was added by ADR-014): `afficher`/`display`
  was added, while `ecrire`/`write` keeps its own `Write` token kind.
- The AST uses a `DisplayStmt` node (`Stmt::Display`). DO019 represents file
  writing as an ordinary typed call and lowers it through
  `HirExprKind::FileWritePath`; no separate file-writing statement node was
  added.
- The canonical AST renders console output as `(display ...)`.
- Existing console-output fixtures and examples were migrated to
  `afficher`/`display`; the old behavior is covered by negative tests.
- `ecrire` / `write` may not be used as ordinary identifiers in their own mode
  (they remain reserved file-operation keywords; the approved path helper is
  implemented in DO019).
- A function or variable named `display` is now impossible in English mode;
  this is a deliberate reserved-word consequence, verified by the audit.

## Alternatives considered

| Alternative | Why rejected |
|---|---|
| Keep `ecrire`/`write` as console output, add separate file functions | Keeps the ambiguity and misleading vocabulary |
| Make `afficher`/`display` aliases of `ecrire`/`write` | Violates the explicit "not aliases" decision; file and screen semantics differ |
| One keyword selected by argument type | Hides intent and complicates diagnostics |
| Implement file writing immediately | File I/O specification is not approved; premature semantics |
