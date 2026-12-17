# DO025 — DO024 Audit Dispositions

**Baseline:** `dfe74dd8005665976ff4c72b28bb858f6f0b70e2`  
**Branch:** `feature/do025-separate-compilation`  
**Implementation head:** `de85b92`  
**CI:** `50152391259` (Ubuntu, macOS, Windows green)  
**Date:** 2026-12-18

Each finding records observation, reproduction, root cause, severity, action,
source changes, regression tests, compatibility, limitations, commit and CI.

## A1 — Windows library search used only the first directory

**Severity:** high for multi-library native builds on MSVC.

**Reproduction:** two static libraries in different `--native-library-path`
directories; the previous MSVC branch resolved a name only against
`native.library_dirs.first()`, so a library in a later directory was passed as a
bare name and failed with `LNK1181`.

**Root cause:** first-directory-only resolution in `toolchain::compile`.

**Correction:** all explicit directories are searched. An MSVC name found in
exactly one directory is passed as an explicit `.lib` path; none is a controlled
error when explicit directories were supplied; duplicates in multiple
directories are rejected as ambiguous. Unix searches `lib<name>.so`,
`lib<name>.dylib` and `lib<name>.a` across explicit directories and rejects
duplicates across directories; within one directory the linker keeps its normal
static/shared choice. Library names, option names and default toolchain search
behavior when no directory is supplied are unchanged.

**Tests:** `multiple_native_libraries_resolve_across_directories` covers two
libraries, two directories, forward/reverse ordering, spaces and Unicode,
duplicate names, missing library and Windows `.lib`/Unix archive construction.
`native_static_library_links_and_runs` retains explicit `.lib` coverage. Windows
execution is mandatory in CI.

**Compatibility:** previously ambiguous or later-directory libraries now resolve
or fail deterministically; no CLI option changed.

**Limitations:** duplicate detection is based on explicit directories; default
toolchain search paths remain the linker's responsibility. Shared-library import
libraries are supported through `.lib`, `.so`, `.dylib` and `.a` candidates.

## A2 — Build outputs could overwrite native inputs

**Severity:** high; destructive publication.

**Reproduction:** `ec build main.e --c-source native.c -o native.c` could replace
the native source, because only the entry E source was protected.

**Root cause:** `validate_output_target` compared the output only with the
primary E source.

**Correction:** all discoverable inputs are protected before any write: entry
and imported E sources, E headers, explicit native C sources, native headers,
and native libraries resolvable in explicit search directories. Path identity
uses canonicalization, Unix device/inode comparison for hard links, and
case-insensitive Windows canonical paths. Both executable and generated C
destinations are checked.

**Tests:** `protected_build_inputs_are_never_overwritten` verifies byte-for-byte
preservation for native source collisions, generated C collisions, and imported
E header/implementation collisions. Existing transactional publication and
recovery tests remain green.

**Compatibility:** unsafe collisions now fail before modification; valid builds
are unchanged.

**Limitations:** native headers discovered only by the C preprocessor after
native compilation cannot be protected pre-emptively; they are not known build
inputs at publication time. Documented in the test and report.

## A3 — Header paths were lossily normalized

**Severity:** medium; wrong file or unrepresentable include.

**Reproduction:** the driver replaced every backslash with `/` and emitted
header names through C string escaping, so a Unix filename containing a
backslash could be interpreted as a different path and valid header names were
double-escaped.

**Root cause:** unconditional cross-platform normalization plus `#include`
emission through `c_string_contents`.

**Correction:** platform-aware `native_header_include`; Windows converts native
separators and strips the extended prefix; Unix preserves backslashes. Quotes,
newlines, NUL and control characters are rejected explicitly; non-UTF-8 paths
are rejected instead of lossily converted. Generated `#include "..."` uses raw
header-name syntax, not C string escapes.

**Tests:** `native_header_paths_are_platform_aware_and_reproducible` covers a
literal Unix backslash filename and quoted-name rejection;
`native_header_include_policy_is_platform_aware` unit-tests the policy.

**Compatibility:** `translate --to c` with native headers emits absolute,
machine-specific include paths by design; generated C without native headers
remains portable. Relocation independence is not claimed.

**Limitations:** C header-name syntax has no escape mechanism; unrepresentable
paths are rejected. Trigraph sequences in exotic paths are not specially
transformed.

## A4 — Native symbols were checked only by identifier pattern

**Severity:** medium; avoidable native collisions.

**Reproduction:** aliases such as `while`, `_reserved`, `main` or
`ec_runtime_helper` passed semantic analysis and failed later or collided with
generated names.

**Root cause:** `valid_native_symbol` checked only
`[A-Za-z_][A-Za-z0-9_]*`.

**Correction:** reject C17 keywords, all leading-underscore identifiers
(file-scope implementation reservation), `main`, and the generated `ec_`
namespace. Valid native names, including aliases with mixed case and digits,
remain accepted.

**Tests:** `native_external_declarations_validate_scalar_abi_bilingually`
covers keyword, reserved, generated-namespace and entry-name rejection.

**Compatibility:** new `E-T0108` rejections for names that were unsafe or
implementation-reserved. This is a public diagnostic restriction and is listed
in the Stage C approval package (item 23).

**Limitations:** standard-header macro collisions cannot be detected without
preprocessing; no complete macro analysis is claimed.

## A5 — Mathematical fixtures were structural only

**Severity:** medium evidence gap.

**Reproduction:** the DO024 validator checked row shape and operation coverage
but never executed expected results or statuses.

**Correction:** `math_reference_execution.rs` generates an E program for every
executable fixture, calls the runtime, reads result bits through a scalar native
helper, checks status and output preservation, and compares exact integers/bits
or approved ULP tolerances. Runtime-classified near-pole rows are explicitly
skipped.

**Tests:** exact integer results, binary32 bits, signed zero, domain/pole/
overflow/invalid statuses, subnormals, secondary operands and preservation on
failure. `mutant_fixtures_are_detected` proves wrong bits, wrong status, wrong
operands, signed-zero mutation, missing coverage and unexpected output
modification are detected.

**Compatibility:** research-only test infrastructure; no language change.

**Limitations:** fixture coverage is representative, not every rounding
boundary; runtime tolerance policies remain the approved DO023 contract.

## A6 — Reference generation used intended rather than exact inputs

**Severity:** medium evidence gap.

**Reproduction:** log/exp inputs such as `1e-40` were used as decimal values
instead of the exact binary32 value actually passed to the runtime.

**Correction:** `do025_math_reference.py` quantizes intended input to binary32,
decodes the exact value, computes at precision 80, rounds directly to binary32
with half-even, and records bits/status/comparison/preservation/provenance.
Signed zero is preserved explicitly for power and square root. The unsupported
"MPFR-equivalent" claim was removed; no MPFR installation is asserted.

**Tests:** regenerated `do025_math_reference_fixtures.tsv` is executed by A5;
the subnormal logarithm and signed-zero power rows changed accordingly.

**Compatibility:** development-only tooling; no runtime dependency.

**Limitations:** Python `decimal` plus documented series is the independent
oracle; MPFR validation was not available and is not claimed.

## A7 — Native tests could skip silently

**Severity:** medium CI integrity gap.

**Correction:** native interoperability, native reference, mathematical runtime
and executable math fixture tests now call a `require_native` policy. When
`EC_REQUIRE_NATIVE_TESTS` is set, missing native execution panics; otherwise
skips are reported. Compiler probing mirrors EC's MSVC banner detection so test
fixtures choose the same toolchain as the compiler.

**Tests:** CI sets `EC_REQUIRE_NATIVE_TESTS=1`; Windows failures in this stage
were diagnosed and corrected rather than bypassed.

**Compatibility:** test-only.

**Limitations:** the policy is applied to DO025-relevant native suites; other
pre-existing suites retain their existing explicit policy.

## A8 — Benchmark completeness and registry research

**Severity:** low evidence gap.

**Correction:** `DO025_BENCHMARKS.md` separates raw C, validated C/E runtime,
ordinary E calls and external native calls; records file/input and native-call
medians; splits registry registration, lookup, validation, clear, removal and
total; and compares linear, hash and generation-indexed prototypes at
1/10/100/1,000/10,000 entries.

**Tests/tools:** `scripts/string_registry_benchmark.py`,
`tests/research/do025_registry_prototype.py`.

**Results:** hash indexing is the strongest prototype; generation slots need a
hash index. Production replacement is not authorized. The existing linear
registry remains.

**Compatibility:** research only.

**Limitations:** local macOS measurements; Python simulation is not production
timing; separate-compilation build benchmarks await Stage D–H.

## Stage A/B acceptance

| Item | Evidence |
|---|---|
| Eight findings dispositioned | This document |
| Local tests | 684 pass |
| Formatting/clippy/build | Pass |
| Sanitizers | Pass with ASan/UBSan |
| Exact-commit CI | `de85b92` / `50152391259`, all three platforms green |
| Runtime identity review | `DO025_RUNTIME_IDENTITY.md` |
| Stage C contract | `SEPARATE_COMPILATION_CONTRACT_DO025.md` |
