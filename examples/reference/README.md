# Future reference examples

Files under `examples/reference/` are **reference programs for future
milestones**. They are intentionally **not** parser-supported or executable yet.

Current status of each program is stated in its header comment. Do not add them
to CLI acceptance tests or treat them as current fixtures.

| Program | Requires |
|---|---|
| `fr/arithmetic.e`, `en/arithmetic.e` | Arithmetic expressions and ELib Prelude functions (ADR-017/018), operator precedence (ADR-015), type checking (M04.2), code generation (M05); no imports |
| `fr/student_management.e`, `en/student_management.e` | Structures, arrays, loops, conditions, indexing, member access, conversions, library includes, pointer operations, Prelude arithmetic, type checking and code generation — all future/unapproved |

Current, parser-supported examples remain in `examples/fr/` and `examples/en/`.
Hello World requires **no include**; `lib.eh` is optional.
