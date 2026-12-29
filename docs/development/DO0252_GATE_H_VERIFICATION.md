# DO025.2 — Gate H Verification

**Branch:** `feature/do025-separate-compilation`  
**Baseline:** `a38a5a3`  
**Implementation head:** `14307c9` (compiler `7f7334c`)  
**CI:** `52444825469`  
**Local:** macOS arm64, Apple clang 21.0.0, Rust/Cargo 1.100.1.

## Local quality

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | PASS |
| `cargo clippy --workspace --all-targets -- -D warnings` | PASS |
| `cargo test --workspace` (ordinary) | PASS, **699 tests** |
| `cargo test --workspace --features ec-cli/test-support` | PASS, **707 tests** |
| `cargo build --workspace` | PASS |
| `bash scripts/sanitizers.sh` | PASS, includes actual separate multi-unit ASan/UBSan |

Native execution remains **134**. Documentation entries **63**; C17 cases
**34**; ELib modules/operations **6/52**.

## R01 proof

- `ec-fslock` holds OS `flock`/`LockFileEx` on an open handle; inert sidecar is
  persistent and never unlinked.
- Same-output second acquisition rejected; metadata PID is not authoritative.
- Live holder rejects a separate build while preserving prior executable bytes.
- Killed Unix Python holder releases ownership; restart succeeds.
- Multiple outputs acquired in deterministic sorted order; independent
  destinations remain independent.
- Competing-build test runs on Windows CI.

## R02 proof

- Canonical ABI digest includes module, ordered parameter types, return type,
  layout/field/offset/type identity, calling convention and visibility.
- Same-arity parameter `integer`→`long` changes the interface digest.
- Implementation-only edit changes source hash but not interface digest.
- Exact `local:a/report`/`local:b/report` source identities are bound, not suffix
  guesses.
- Manifest rejects duplicate singleton fields, unknown fields, malformed rows,
  unsafe paths, duplicate/missing objects, reordered links, hash tampering,
  empty/tampered objects and target/profile mismatch.
- Object names use actual `.o`/`.obj`; no cache is read.

## R03 proof

- Trace/fault/retention env hooks compile only with non-default
  `test-support` feature.
- Ordinary binary test sets every legacy env var, including a trace path aimed
  at a protected input: build succeeds, input bytes unchanged, no artificial
  failure or staging retention.
- CI runs ordinary and test-support suites; controlled tests prove selected
  backend units/objects and fault preservation.

## R04 proof

- Native sources compile into `native_<hash>.o/.obj` in staging before link.
- Native include dirs, strict C17 flags, debug/release, MSVC PDB isolation and
  all-directory library resolution retained.
- Two native sources with identical basenames and separate dirs link correctly;
  no `.o/.obj/.pdb` leaks into source dirs; prior executable preserved on failed
  native compile/link.

## R05 proof

Generated layout inspected:

```text
ec_entry.c
ec_types.h
ec_runtime.h
ec_runtime.c
ec_module_<hash>.h
ec_module_<hash>.c
```

- Entry object first, modules sorted, runtime after modules, then native
  objects/libraries.
- Public module header contains only public declarations; private helper
  appears only in its module unit.
- One runtime object; one entry object; per-module interfaces.
- Legacy single-unit `ec_fn_*`/`ec_struct_*` naming restored and tested.
- FR/EN/mixed and C17 examples print `42` (or their established outputs).

## R06 proof

Both backends execute multi-module, FR/EN/mixed, string, collection, file,
memory, structure/pointer, math and native scalar fixtures. Negative runtime
fixtures preserve exit/status and E-R codes. Math fixtures run in both modes.
Separate ASan/UBSan covers modular/memory/collection/math and a negative memory
path. Destination concurrency and killed-holder restart are tested. Windows
sanitizers remain explicitly unsupported/not claimed.

## Exact-commit CI

`52444825469` at `14307c9`: Ubuntu, macOS, Windows all green; ordinary and
test-support test steps, build and supported sanitizers pass. Report commit/CI
recorded in the delivery note.

## Acceptance

- [x] R01–R06 corrected with executed evidence.
- [x] Approved per-module/entry/runtime layout implemented.
- [x] Single-unit behavior/naming preserved.
- [x] 699 ordinary / 707 controlled tests and sanitizers pass locally.
- [x] Tri-platform exact-commit CI green.
- [ ] Independent architectural acceptance; merge/tag/release not authorized.
