# Integration Plan — Development Order 010

- **Reviewed DO009 head:** `537296a`
- **Branch:** `feature/do010-correctness`
- **Status:** Mandatory corrections and approved aggregate work implemented;
  tri-platform CI green (`48640195529`); owner review pending
- **Policy:** no merge, force-push, tag or publication without owner authorization

## 1. Scope reconciliation

The owner answer **“M07 aggregates satisfy Phase B (Recommended)”** is recorded
verbatim in `DO009_SCOPE_RECONCILIATION.md`. It confirmed the Phase B aggregate
baseline but did not cancel the original DO009 mandatory corrections or
aggregate sections 9–20.

## 2. Mandatory correction mapping

| DO010 requirement | Implementation | Regression evidence |
|---|---|---|
| Aggregate initializer order | zero-init + ordered materialization assignments | `aggregate_initializers_materialize_left_to_right_exactly_once`, codegen order test |
| Storage-location lowering | `lower_lvalue`, checked `size_t` index temps, target-before-RHS | `array_lvalue_resolution_precedes_rhs_and_nested_indices_are_ordered` |
| Native layout/storage limits | native size/alignment/padding, static asserts, 64 KiB aggregate, 256 KiB function, `E-C0009` | `native_layout_accounts_for_padding_and_nesting`, cumulative storage test |
| Compiler resource limits | parser chain/init limits, semantic depth, diagnostic cap/truncation, source/C size limits | `pathological_expression...`, `semantic_expression_depth...`, diagnostics tests |
| Artifact recovery | both executable and C recovery paths reported | driver multi-recovery test |
| Vocabulary registry hardening | `ContextualIdentity` + registry spelling retrieval | lexer/parser/semantic tests |
| Loop header capitalization | `boucle`/`loop`, `definir`/`define`, `de`/`from`, `a`/`to`, `pas`/`step` | parser header diagnostics test |
| Loop regression expansion | all integer boundaries, mutation, copies, pointers, sanitizers | native/semantic tests |
| Bilingual semantic parity | actual `compter`/`counter` bindings through HIR and native execution | semantic + native parity tests |

## 3. Approved aggregate features

Owner approved the by-value model, colon-named initialization and addressable
aggregate lvalues:

- fixed-array copy/assignment;
- structure parameters/returns by value;
- fixed-array parameters (`T name[N]`);
- fixed-array returns (`T[N]` return type);
- named structure initialization `Point { x: 1, y: 2 }`;
- `PointerAddress(field/element)` with lifetime/provenance checks;
- native aggregate ABI document `AGGREGATE_ABI.md`.

## 4. Milestone reconciliation

| Scope | Status |
|---|---|
| Original M08 aggregate baseline | M07 fixed arrays/structures/checked bounds |
| DO009 simplified iteration | Implemented; conditionally accepted, preserved |
| DO010 mandatory corrections | Implemented |
| DO010 aggregate completion | Implemented under owner approval |
| Memory model (ownership, null, dynamic allocation) | Future; out of scope |
| Release candidate | Not prepared; no merge/tag authorized |

## 5. Test and CI policy

- Preserve all 372 DO009 baseline tests; new corrections/features add tests.
- Required gate: fmt, clippy `-D warnings`, workspace tests, build, sanitizers.
- Verify actual CI on Ubuntu, macOS and Windows before claiming CI success.

## 6. Stacked integration outline

1. Keep `feature/m06-control-flow`, `feature/m07-aggregates`,
   `feature/do009-case-keywords` unchanged as evidence.
2. Land DO010 corrections and aggregates on `feature/do010-correctness`.
3. Obtain independent review; only then plan merge order and release scope.
4. No force-push, merge, tag or publication before explicit authorization.
