# DO019 Controlled Performance Comparison — DO017 vs DO018

**Status:** Measurement evidence. Single-machine observations, not language
guarantees.

## Method

- Exact source commits extracted with `git archive` into temporary build
  directories under the OS temp directory: DO017 `77f2dc4`, DO018 `e8d6db2`.
- No extra Git worktree and no duplicate official project directory.
- Release compilers built independently with separate `CARGO_TARGET_DIR`.
- Identical 50-module benchmark project, dynamic-array append/traversal program
  and extended-memory program.
- Same native compiler (Apple clang 21.0.0), same `-O2` release settings.
- Apple M4, 32 GiB RAM, macOS 27.0.1 arm64.
- OS page cache warm; no cache dropping. One cold invocation was run and then
  21 repetitions for check/translate, 9 for build and 11 for native programs.
- Values are seconds: cold, minimum, median, maximum.

## Compiler workloads

| Compiler | Workload | Cold | Min | Median | Max | Generated C bytes |
|---|---|---:|---:|---:|---:|---:|
| DO017 | check 50 modules | 0.004640 | 0.003606 | 0.004090 | 0.004640 | — |
| DO018 | check 50 modules | 0.004360 | 0.003765 | 0.004158 | 0.004719 | — |
| DO017 | translate 50 modules | 0.004412 | 0.004124 | 0.004359 | 0.004724 | 26,267 |
| DO018 | translate 50 modules | 0.004519 | 0.004133 | 0.004443 | 0.004854 | 26,413 |
| DO017 | native build | 0.548548 | 0.253108 | 0.276493 | 0.628676 | — |
| DO018 | native build | 0.881212 | 0.250540 | 0.255252 | 0.881212 | — |

## Native workloads

| Compiler | Workload | Cold | Min | Median | Max |
|---|---|---:|---:|---:|---:|
| DO017 | append/traverse 200k | 0.740829 | 0.003106 | 0.003302 | 0.740829 |
| DO018 | append/traverse 200k | 0.412488 | 0.002986 | 0.003246 | 0.412488 |
| DO017 | fill/copy/move 1M longs | 0.338627 | 0.004083 | 0.004249 | 0.338627 |
| DO018 | fill/copy/move 1M longs | 0.332904 | 0.004015 | 0.004352 | 0.332904 |

## Findings

- Check/translate medians differ by roughly 1.7–1.9%, within observed noise.
  The previously reported 3.6→5.7 ms translation difference was not reproduced.
- Generated C grew by 146 bytes (0.56%) due to DO018 source/runtime changes; it
  is not a translation-time regression of the reported magnitude.
- Native build medians differ by about -7.7% for DO018, but max variation is
  large and native compiler/cache state dominates. No causal optimization is
  claimed.
- Native program medians are within 2–3% and noise.
- Cold native program runs include first-execution overhead and are not warm
  runtime comparisons.
