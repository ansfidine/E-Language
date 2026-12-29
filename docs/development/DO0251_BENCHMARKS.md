# DO025.1 — Benchmarks and Artifact Evidence

**Date:** 2026-12-29  
**Environment:** macOS Darwin 27.0.0 arm64, Apple clang 21.0.0,
Rust/Cargo 1.100.1, warm local page cache.  
**Implementation:** `7176972`  
**Script:** `scripts/separate_build_benchmark.py`

## Clean-build comparison

Generated equivalent projects with 1/10/50/100 modules. Each configuration:
one warm-up plus five measured builds; output executed and validated after each
build. No cache reuse; every build is clean. Seconds.

| Modules | Profile | Backend | Median | Min | Max | Stdev |
|---:|---|---|---:|---:|---:|---:|
| 1 | debug | single | 0.4181 | 0.3832 | 0.4817 | 0.0360 |
| 1 | debug | separate | 0.5445 | 0.4792 | 1.0055 | 0.2169 |
| 1 | release | single | 0.4208 | 0.3557 | 0.4992 | 0.0533 |
| 1 | release | separate | 0.5835 | 0.5266 | 0.6822 | 0.0597 |
| 10 | debug | single | 0.4404 | 0.4201 | 0.4594 | 0.0143 |
| 10 | debug | separate | 1.0101 | 0.9760 | 1.0378 | 0.0234 |
| 10 | release | single | 0.4283 | 0.4060 | 0.4374 | 0.0123 |
| 10 | release | separate | 1.0052 | 0.9760 | 1.1063 | 0.0508 |
| 50 | debug | single | 0.4544 | 0.3986 | 0.4625 | 0.0280 |
| 50 | debug | separate | 3.0430 | 2.9629 | 3.2431 | 0.1175 |
| 50 | release | single | 0.4144 | 0.3726 | 0.4416 | 0.0296 |
| 50 | release | separate | 3.0998 | 2.9732 | 3.1783 | 0.0800 |
| 100 | debug | single | 0.4341 | 0.4166 | 0.4849 | 0.0282 |
| 100 | debug | separate | 5.4929 | 5.3859 | 6.5120 | 0.4730 |
| 100 | release | single | 0.4321 | 0.4216 | 0.4727 | 0.0209 |
| 100 | release | separate | 5.5485 | 5.4884 | 5.6689 | 0.0725 |

The separate backend pays one native compiler process per module and currently
has no cache. Unchanged, implementation-only and interface-change builds are
all clean; no incremental speedup is claimed.

## Artifact sizes

Preserved debug staging for a 1-module and 100-module project:

| Project | Header | Runtime C | Manifest | Objects total | Executable | Module units |
|---|---:|---:|---:|---:|---:|---:|
| 1 module | 8,712 | 20,736 | 1,544 | 43,184 | 43,024 | 2 |
| 100 modules | 13,742 | 20,736 | 55,386 | 349,264 | 106,976 | 101 |

The runtime C unit is identical in both cases; module units and manifest rows
scale with the graph.

## Cross-module call comparison

5,000,000 calls to a module function `addone` returning `value + 1`, release,
five runs, process startup included:

| Backend | Median | Min | Max |
|---|---:|---:|---:|
| Single unit | 0.0098 s | 0.0081 s | 0.3256 s |
| Separate objects | 0.0186 s | 0.0139 s | 0.2939 s |

The separate path cannot inline across the module object boundary in this
workload; the medians differ by roughly 8.8 ms over 5M calls. The first-run
outliers are retained rather than hidden.

## Existing runtime measurements

DO024 file/input and native-call measurements remain historical evidence, not
DO025.1 reruns. DO025 registry operation split and prototype research remain
valid research evidence. No production registry redesign was performed.

## Method and limitations

All numbers are local macOS indicators. Builds use the same source graph and
validated output; debug/release use the compiler's existing profiles. Warm cache
only; cold-cache, LTO, cross-platform timings and long-running native interaction
were not measured. No claim that E is faster than C is made, and no clean-build
parity target is imposed on the experimental backend.
