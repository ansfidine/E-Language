# DO024 — Controlled Benchmark Evidence (A7)

**Date:** 2026-12-15
**Stage A/B evidence commit:** `c6ce1b3` (CI `49485586974`, Ubuntu/macOS/Windows green)
**Native-call evidence:** scalar interoperability at verified head `719b442`
(CI `49584584637`, Ubuntu/macOS/Windows green)
**Branch:** `feature/do024-c-interoperability`
**Local environment:** macOS Darwin 27.0.0 arm64, Apple clang 21.0.0,
Rust 1.100.1. Measurements are local indicators, not cross-platform guarantees.

## File and input workloads

Same 20 MiB aggregate workloads, release builds, one warm-up and five measured
runs, median wall time.

| Workload | DO022 | DO023 | DO024 |
|---|---:|---:|---:|
| Beginner read | 465.9 MiB/s | 167.1 MiB/s | **680.9 MiB/s** |
| Beginner write | 912.1 MiB/s | 591.6 MiB/s | **663.1 MiB/s** |
| Advanced write | 1,043.6 MiB/s | 886.3 MiB/s | **981.7 MiB/s** |
| Standard input | 281.9 MiB/s | 276.4 MiB/s | **279.6 MiB/s** |

DO024 reads 64 KiB delivery chunks and advances a buffer offset instead of
moving retained bytes on every delivery. Recovery, transactional commit, UTF-8
validation and EOF tests remain green.

## Mathematical microbenchmarks

5,000,000 iterations, C17 `-O2 -ffp-contract=off`, volatile accumulator, five
runs, median. E rows call the generated validated runtime helpers.

| Operation | E runtime median | E ns/op | Raw C median | Raw C ns/op |
|---|---:|---:|---:|---:|
| Integer abs | 0.0160 s | 3.20 | — | — |
| Integer min | 0.0082 s | 1.64 | — | — |
| Integer max | 0.0086 s | 1.72 | — | — |
| Decimal abs | 0.0249 s | 4.99 | — | — |
| Square root | 0.0111 s | 2.22 | 0.0125 s | 2.50 |
| Power | 0.0109 s | 2.18 | 0.0111 s | 2.22 |
| Round | 0.0139 s | 2.78 | — | — |
| Sine | 0.0214 s | 4.28 | 0.0192 s | 3.85 |
| Natural log | 0.0237 s | 4.74 | — | — |
| Exponential | 0.0178 s | 3.55 | 0.0165 s | 3.29 |

Raw C and E validated calls are different workloads; no general E-versus-C
speed claim is made.

## Registry scalability

`scripts/string_registry_benchmark.py`, active strings 1/10/100/1,000/10,000.
Times in milliseconds.

| Active | Debug total | Release total |
|---:|---:|---:|
| 1 | 0.031 | 0.022 |
| 10 | 0.029 | 0.014 |
| 100 | 0.245 | 0.106 |
| 1,000 | 11.476 | 4.812 |
| 10,000 | 1,203.858 | 499.061 |

The linear registry remains the measured tradeoff; no redesign was approved.

## Compiler performance

`ec check`, `ec translate`, `ec build --release` on a small math program,
eight runs, median.

| Command | Median |
|---|---:|
| `ec check` | 0.0066 s |
| `ec translate` | 0.0084 s |
| `ec build --release` | 0.4171 s |

## Generated C and executable size

| Program | Generated C bytes | Release executable bytes | Math core | Decimal helpers | `<math.h>` |
|---|---:|---:|---:|---:|---:|
| No specialized module | 25,739 | 34,296 | no | no | no |
| Unused math import | 25,747 | 34,296 | no | no | no |
| Constants only | 25,766 | 34,296 | no | no | no |
| Integer math | 28,492 | 34,296 | yes | no | no |
| Decimal math | 35,693 | 34,296 | yes | yes | yes |
| Advanced integer | 29,351 | 34,304 | yes | no | no |

## Native C call performance

5,000,000 calls to an `addone(integer)` function returning `value + 1`;
release builds, five runs, median wall time including process startup.

| Workload | Median | Result |
|---|---:|---:|
| Direct C17 function | 0.0056 s | 12,500,002,500,000 |
| Ordinary E function | 0.0060 s | 12,500,002,500,000 |
| E external C function | 0.0114 s | 12,500,002,500,000 |

The external path adds typed argument temporaries and a direct C call; measured
overhead is approximately 5.8 ms over 5M calls (~1.16 ns/call) versus the
ordinary E function in this local workload. Process startup is included.

Generated C: external scalar program 25,822 bytes; ordinary E equivalent 26,384
bytes. Release executable sizes: external 34,360 bytes, ordinary E 34,424 bytes,
direct C 33,432 bytes.

## Method and limitations

Warm local page cache, release native builds, median of five runs, process
startup included. Raw C comparisons use the same compiler and optimization
settings but omit E validation. Cross-platform throughput and cold-cache
behavior remain local indicators; native-call overhead is measured above and
integrated in Gate H.
