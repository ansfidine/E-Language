# DO025.2 — Final Layout Benchmarks

**Date:** 2026-12-29  
**Environment:** macOS arm64, Apple clang 21.0.0, Rust 1.100.1, warm local
page cache. **Script:** `scripts/separate_build_benchmark.py`.

## Clean-build comparison

Warm-up + five measured clean builds per configuration; each output executed and
validated. No cache reuse. Seconds.

| Modules | Profile | Backend | Median | Min | Max | Stdev |
|---:|---|---|---:|---:|---:|---:|
| 1 | debug | single | 0.3996 | 0.3844 | 0.4632 | 0.0324 |
| 1 | debug | separate | 0.5248 | 0.5105 | 0.5321 | 0.0092 |
| 1 | release | single | 0.3978 | 0.3675 | 0.4762 | 0.0422 |
| 1 | release | separate | 0.5323 | 0.4935 | 0.5721 | 0.0288 |
| 10 | debug | single | 0.4226 | 0.4039 | 0.4393 | 0.0149 |
| 10 | debug | separate | 0.9672 | 0.9590 | 1.0158 | 0.0237 |
| 10 | release | single | 0.4063 | 0.3855 | 0.4364 | 0.0211 |
| 10 | release | separate | 1.0093 | 0.9741 | 1.5110 | 0.2268 |
| 50 | debug | single | 0.4222 | 0.4145 | 0.4388 | 0.0099 |
| 50 | debug | separate | 3.0973 | 3.0807 | 3.1125 | 0.0133 |
| 50 | release | single | 0.4184 | 0.4152 | 0.4422 | 0.0113 |
| 50 | release | separate | 3.0856 | 3.0152 | 3.1515 | 0.0536 |
| 100 | debug | single | 0.4421 | 0.4322 | 0.4582 | 0.0102 |
| 100 | debug | separate | 5.8179 | 5.7963 | 5.8304 | 0.0131 |
| 100 | release | single | 0.4466 | 0.4329 | 0.4632 | 0.0116 |
| 100 | release | separate | 5.8854 | 5.8324 | 5.9118 | 0.0332 |

The final per-module/entry/runtime layout costs more processes and files than
the earlier common-header prototype. No cache reuse or incremental speedup is
claimed; unchanged/private/interface changes remain clean builds.

## Final layout artifact sizes

Preserved debug staging, 1- and 100-module projects:

| Project | Types H | Runtime H | Runtime C | Entry C | Headers total | Manifest | Objects total | Executable | Module C |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 module | 354 | 8,442 | 20,736 | 773 | 9,062 | 1,255 | 43,160 | 42,992 | 1 |
| 100 modules | 354 | 8,442 | 20,736 | 30,860 | 35,575 | 55,095 | 349,240 | 106,976 | 100 |

The 100-module entry unit grows with the public interface include set; runtime
C stays constant.

## Cross-module/native calls

Previous DO025.1 cross-module 5M-call medians remain directional evidence:
single 0.0098 s, separate 0.0186 s, with outliers retained. Native scalar call
overhead is measured by the DO024/DO025 native-call rows. No new cross-platform
claim is made.

## Limitations

Local macOS indicators only; warm cache; no LTO/cold-cache/Windows timing. No
claim that E is faster than C or that the separate backend matches single-unit
clean-build speed.
