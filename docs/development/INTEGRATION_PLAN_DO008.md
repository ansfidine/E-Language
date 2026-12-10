# Integration Plan — Development Order 008

- **Order:** DO008
- **Base:** M06 final `a2e7a83` (315 tests)
- **Correction commit:** `74b4d96` on `feature/m06-control-flow` (322 tests)
- **M07 branch:** `feature/m07-aggregates` from `74b4d96`
- **Status:** corrections and M07 implemented locally; CI/owner review pending

## 1. Mandatory M06 corrections (before M07)

| Requirement | Implementation | Evidence |
|---|---|---|
| Conditional pointer provenance restores incoming state and merges reachable branches | `analyze_if` captures incoming provenance, analyzes both branches independently, merges only normal outcomes | semantic conditional/nested tests |
| Loop provenance follows init → condition → body → update with fixed point | `pointer_loop_exit`/`pointer_block_outcomes`; 32-iteration cap becomes `MayLocal`; for/while/do/continue/break states | `loop_provenance_uses_execution_order_and_reaches_a_fixed_point`, break/continue/nesting test |
| Rollback failures are propagated, backups preserved, publication vs restoration distinguished | `PublishError`/`RecoveryError`, `PublishedFile::rollback`, `TempDirectory::preserve` | driver fault-injection test |
| Structured control flow replaces last-statement return analysis | `ec-semantic::flow` outcomes shared by semantic/codegen; unreachable code warned `E-S0007` and not emitted | flow/return/native tests |

Corrections were committed separately (`74b4d96`) before M07 work, as required.

## 2. M07 mapping

| Requirement | Implementation |
|---|---|
| Fixed arrays, dimensions/initializers/indexing | ADR-031; AST/parser/types/HIR/codegen |
| Checked bounds | constant `E-T0027`; runtime `E-R0010` via `ec_check_index` |
| Structures/fields/nested aggregates | ADR-032; `StructDecl`, `StructId`, field metadata |
| Assignment | struct copy/assignment; member/index lvalues |
| Pointer integration | `Pointer<Struct>` and `PointerValue(p).field`; pointer fields deferred |
| Typed HIR | `HirInitializer`, `Index`, `Member`, expression assignment target |
| C17 lowering | typedefs, declarators, brace initializers, struct assignment, bounds helper |
| Diagnostics | `E-T0024`…`E-T0037`, `E-R0010`, French/English |
| Student-management example | `examples/{en,fr}/student_management.e` |

## 3. Explicit deferrals

- dynamic arrays/VLAs and dynamic allocation;
- null pointers, pointer arithmetic and pointer casts;
- array assignment/copy and array-to-pointer decay;
- array/structure parameters and returns;
- pointer fields and arrays of pointers;
- unions/enums/switch/bitwise operators;
- generics/overloading/OOP/tooling;
- full file I/O and include/module resolution.

## 4. Release discipline

- M06 release-candidate evidence remains on `feature/m06-control-flow`.
- M07 is not merged, tagged or published.
- Merges/tags/releases require owner authorization.
