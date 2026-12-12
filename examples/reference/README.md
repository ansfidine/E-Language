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

DO013 adds the bilingual dynamic-memory examples:

- `examples/en/dynamic_memory.e`
- `examples/fr/dynamic_memory.e`
- `examples/reference/c17/dynamic_memory.c` (pedagogical traditional C17,
  hand-written documentation, **not** compiler output)

DO014 adds the recursive structure and linked-list examples:

- `examples/en/linked_list.e`
- `examples/fr/linked_list.e`
- `examples/reference/c17/linked_list.c` (pedagogical traditional C17,
  hand-written documentation, **not** compiler output)

DO015 adds checked heap indexing and pointer-array examples:

- `examples/{en,fr}/heap_array.e`
- `examples/{en,fr}/pointer_array.e`
- `examples/{en,fr}/indexed_element_address.e`
- `examples/{en,fr}/pointer_array_copy.e`
- corresponding `examples/reference/c17/*.c` pedagogical files

DO016 adds modular projects under `examples/modular/` and pedagogical C17
multi-file equivalents under `examples/reference/c17/modular/`. Each E header
declares typed functions and its sibling `.e` file implements them. Mixed
projects keep user-defined French or English identifiers unchanged.

The traditional C17 files use untyped `malloc`/`realloc`/`free`; the E examples
use the canonical `elib.memory` module (`memory.eh` / `memoire.eh`). Generated
C17 is a separate artifact produced by `ec translate --to c`.


## DO017 references

DO017 adds:

- `examples/reference/c17/dynamic_array.c` — traditional single-file dynamic
  array.
- `examples/reference/c17/extended_memory.c` — traditional typed fill/copy/move
  and explicit byte size.
- `examples/reference/c17/modular/dynamic_array/` — multi-file C17 array module
  and entry point.

The matching E reference programs/projects live under `examples/en`,
`examples/fr`, `examples/modular/en/dynamic_array`,
`examples/modular/fr/dynamic_array` and `examples/modular/mixed/`.
All C17 files are pedagogical equivalents, not compiler output.


## DO018 references

- `examples/reference/c17/stabilized_collection.c`
- `examples/reference/c17/stabilized_memory.c`
- `examples/reference/c17/modular/stabilized_collection/`

The matching E programs are listed in
`tests/documentation/examples.tsv` and executed by the documentation test.
