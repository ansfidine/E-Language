# Future reference examples

Files under `examples/reference/` are **reference programs for future
milestones**. They are intentionally **not** parser-supported or executable yet.

Current status of each program is stated in its header comment. Do not add them
to CLI acceptance tests or treat them as current fixtures.

| Program | Requires |
|---|---|
| `fr/arithmetic.e`, `en/arithmetic.e` | Arithmetic expressions and named mathematical functions (ADR-017), operator precedence (ADR-015), type checking (M04), code generation (M05) |

Current, parser-supported examples remain in `examples/fr/` and `examples/en/`.
