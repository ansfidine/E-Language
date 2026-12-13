# DO022 — Gate H Integrated Verification and Benchmarks

**Date:** 2026-12-14
**Branch:** `feature/do022-file-reading-input`
**Baseline:** `d5e635a161d60b4bcb95acbe4a82cdb5f6ae4d6e`
**Gate G implementation head:** `25ad254c363ef8946ae061e638c7c613b849cf2a`
**Local environment:** macOS Darwin 27.0.0 arm64, Apple clang 21.0.0,
Rust 1.100.1, Cargo 1.100.1.

## 1. Local quality gates

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | PASS |
| `cargo clippy --workspace --all-targets -- -D warnings` | PASS |
| `cargo test --workspace` | PASS, **652 tests** |
| `cargo build --workspace` | PASS |
| `scripts/sanitizers.sh` | PASS with ASan/UBSan |

The sanitizer script covers checked arithmetic, memory, collections, file
resources, file reading, string operations, standard input and dynamic-text
writing, including strict-aliasing file/string harnesses.

## 2. Exact-commit CI evidence

| Gate | Commit | CI run | Result |
|---|---|---|---|
| A corrections | `f57ff05` | `49113827623` | green (Ubuntu/macOS/Windows) |
| B file-reading contract | `f431c34` | `49114338214` | green |
| C file reading | `ad34762` | `49118347859` | green |
| D standard-input contract | `f6aea48` | `49118715326` | green |
| E standard input | `bab2d9b` + fix `3fc5fce` | `49129113690` failed Windows harness CRLF; `49129538294` green | green after normalizing harness stdout |
| F dynamic-writing contract | `e853170` | `49129974055` | green |
| G dynamic-text writing | `25ad254` | `49134628708` | green |

The only Gate E failure was test-harness output normalization on Windows: the
standalone C harness used translated stdout while the assertion expected LF.
Runtime behavior was correct; `3fc5fce` normalized the harness comparison and
all three platforms passed.

## 3. Coverage summary

| Area | Evidence |
|---|---|
| Baseline preservation | 636 baseline tests increased to 652; no existing behavior removed |
| File reading | 5 integration tests: beginner replacement/preservation, advanced EOF/zero/bounded chunks, invalid/truncated/wrong mode, Unicode/NUL/large files, too-small requests |
| Standard input | 4 integration tests + 1 deterministic fault harness: delimiters, empty/EOF/final line, NUL, invalid UTF-8, 1 MiB limit, allocation/native faults |
| Dynamic writing | 3 integration tests: exact bytes/NUL, source non-mutation, mutation-safe evaluation, beginner/advanced failures, French parity |
| Metadata | 5 modules, 31 exports; `text_source` validated |
| Executable documentation | 50 entries, including 26 C17 reference programs |
| Sanitizers | Local ASan/UBSan pass covering all three new runtime areas |

## 4. Benchmarks

Method: release builds (`ec build --release`), 20 MiB aggregate workloads on a
warm local filesystem/page cache, one warm-up run and five measured runs.
Values are medians; throughput is aggregate bytes divided by median wall time.
These are indicative local measurements, not a cross-platform performance
guarantee.

| Workload | Median | Samples (s) | Throughput |
|---|---:|---|---:|
| Beginner file read, 20 × 1 MiB | 0.0429 s | 0.0423, 0.0424, 0.0429, 0.0430, 0.0439 | 465.9 MiB/s |
| Beginner file write, 20 × 1 MiB | 0.0219 s | 0.0189, 0.0168, 0.0266, 0.0222, 0.0219 | 912.1 MiB/s |
| Advanced file write, 20 × 1 MiB | 0.0192 s | 0.0201, 0.0200, 0.0190, 0.0192, 0.0162 | 1,043.6 MiB/s |
| Standard input, 20 × 1 MiB lines | 0.0709 s | 0.0727, 0.0709, 0.0710, 0.0706, 0.0702 | 281.9 MiB/s |

Registry scalability from Gate A (10,000 active strings) remains the governing
result for string lookup: 1,082.109 ms debug / 494.368 ms release total for the
fixed query workload. DO022 keeps the linear registry; no redesign was approved.
Most file/input/writing workloads hold few active strings at once.

## 5. Requirements traceability

| Requirement | Evidence |
|---|---|
| Resolve eight DO021 findings | `DO022_AUDIT_DISPOSITIONS.md` A1–A8; strict-aliasing harnesses, registry length/owner tests, UTF-8 matrix, size helpers, benchmark |
| File reading only after approval | Gate B package `f431c34`; Gate C `ad34762` |
| Standard input only after approval | Gate D package `f6aea48`; Gate E `3fc5fce` |
| Dynamic writing only after approval | Gate F package `e853170`; Gate G `25ad254` |
| Bilingual equality | English/French tests and examples for all three features |
| Mixed-language projects | File-reading mixed/reverse modular examples |
| No automatic GC/borrowed views/runtime concatenation | Ownership remains explicit; no new implicit ownership transfer |
| Exact-commit CI | Table in section 2 |
| Report | Gate I report follows this verification |

## 6. Residual risks and deferrals

- General pointer provenance for forwarded heap pointers remains outside the
  supported static subset; runtime output-pointer checks remain mandatory.
- Windows interactive console input uses wide-character APIs but CI exercises
  redirected streams; interactive behavior is reviewed, not CI-automated.
- Standard input is not rewindable. Allocation/native failures preserve the
  destination but consume the affected line.
- Dynamic writer sources are identifier-only; pointer-form sources and automatic
  conversion remain deferred.
- Native C interoperability, binary file APIs, seeking, locking, atomic
  replacement, deletion, renaming, directories, advanced typed input and
  borrowed text views remain deferred.
- Benchmarks are local macOS measurements with cached I/O; they do not establish
  Windows/Linux throughput or durability.
