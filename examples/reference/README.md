# Future reference examples

Files under `examples/reference/` are **reference programs for future
milestones**. They are intentionally **not** parser-supported or executable yet.

| Program | Requires |
|---|---|
| `fr/student_management.e`, `en/student_management.e` | Extended class-average design requiring pointer indexing, aggregate/pointer ABI details, library includes and dynamic strings — still future/unapproved |

The arithmetic references were promoted to executable examples once native C17
compilation was verified:

- `examples/fr/arithmetic.e`
- `examples/en/arithmetic.e`

A reduced, executable student-management example now lives in
`examples/fr/student_management.e` and `examples/en/student_management.e`
(array of structures, nested score arrays, member/index updates and a
primitive helper function). The reference files above remain the extended
future design.

`examples/reference/c17/` contains pedagogical traditional-C17 equivalents for
implemented reference programs. These are documentation, not compiler output.

Current executable examples live in `examples/fr/` and `examples/en/`. Hello
World and arithmetic require **no include**; the Prelude is automatic, and the
DO012 null-pointer reference programs live in both language directories.
