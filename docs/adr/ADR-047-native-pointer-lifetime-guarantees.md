# ADR-047: Native pointer lifetime guarantees

- **Status:** **Approved and documented (DO014 Phase A)**
- **Date:** 2026-12-11
- **Related:** ADR-024, ADR-040, ADR-041, ADR-046

## Context

E Language uses raw native C17 pointers. Under C17 object-lifetime rules, a
pointer value becomes indeterminate when the pointed-to object's lifetime ends.
Evaluating an expired pointer after `free` or a moving `realloc` therefore
cannot be a portable, universally guaranteed diagnostic mechanism.

## Classification

| Operation | Guarantee |
|---|---|
| Dereference of valid null pointer | Mandatory controlled diagnostic (`E-R0012`) |
| Release of null | No operation |
| Release of live allocation | Supported |
| Release of live automatic storage | Static rejection when provable; registry rejection at runtime otherwise |
| Release of valid interior pointer | Static rejection when provable; registry rejection at runtime otherwise |
| Reallocation failure | Original allocation remains valid |
| Successful reallocation | Returned pointer is the valid allocation handle |
| Evaluation of expired pointer | Invalid program operation |
| Double release through expired pointer | Not a portable guarantee; best-effort observation only |
| Use after release | Not universally detectable |
| Stale pointer after address reuse | Not guaranteed detectable |
| Pointer comparison involving expired storage | Invalid program operation |

## Implementation rules

- Preserve the approved raw-pointer ABI; no fat pointers, handles, ownership
  types, reference counting, GC or hidden release.
- Keep mandatory null checks active in debug and release.
- Keep registry validation active in debug and release.
- Expired-pointer double-release and expired-pointer reallocation are not
  mandatory portable diagnostics. They may be retained only as clearly marked
  platform observations outside mandatory tests.
- Never claim that ASan/UBSan success proves complete temporal memory safety.
- Document address reuse, interior pointers, dangling pointers and pointers
  escaping to native C as limitations.
- A stronger guarantee would require an owner-authorized pointer representation
  change and is not part of DO014.

## Consequences

The registry detects many invalid releases in ordinary programs, but invalid
programs that evaluate expired pointers remain outside portable C17 guarantees.
Correct programs explicitly assign null after release when they retain the
variable, and do not read stale aliases.
