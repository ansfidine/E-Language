# Future reference examples

Files under `examples/reference/` are **reference programs for future
milestones**. They are intentionally **not** parser-supported or executable yet.

| Program | Requires |
|---|---|
| `fr/student_management.e`, `en/student_management.e` | Structures, arrays, loops, conditions, indexing, member access, library includes, dynamic strings, pointer operations, type checking and code generation — all future/unapproved |

The arithmetic references were promoted to executable examples once native C17
compilation was verified:

- `examples/fr/arithmetic.e`
- `examples/en/arithmetic.e`

Current executable examples live in `examples/fr/` and `examples/en/`. Hello
World and arithmetic require **no include**; the Prelude is automatic.
