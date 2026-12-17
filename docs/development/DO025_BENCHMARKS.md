# DO025 — Benchmark Evidence

**Date:** 2026-12-18  
**Baseline:** `dfe74dd` (DO024 final)  
**Stage A/B head:** `de85b92` (CI `50152391259`)
**Separate backend head:** `a42be56` (CI recorded in Gate H)  
**Local environment:** macOS Darwin 27.0.0 arm64, Apple clang 21.0.0,
Rust/Cargo 1.100.1. Measurements are local indicators, not cross-platform
guarantees.

## Mathematical comparison

DO024 controlled microbenchmarks, 5,000,000 iterations, C17 `-O2
-ffp-contract=off`, volatile accumulator, five runs, median. E rows call the
generated validated runtime helpers; raw C rows call the native operation
without E validation.

| Operation | E runtime ns/op | Raw C ns/op |
|---|---:|---:|
| Integer abs | 3.20 | — |
| Integer min | 1.64 | — |
| Integer max | 1.72 | — |
| Decimal abs | 4.99 | — |
| Square root | 2.22 | 2.50 |
| Power | 2.18 | 2.22 |
| Round | 2.78 | — |
| Sine | 4.28 | 3.85 |
| Natural log | 4.74 | — |
| Exponential | 3.55 | 3.29 |

These are different workloads: the E path includes typed dispatch and status
validation; the raw C path does not. No general E-versus-C claim is made.
Equivalent validated C17, ordinary E calls and external native calls are kept
as separate rows in the native-call table rather than merged into one
"language overhead" figure.

## Native call comparison

5,000,000 calls to an `addone(integer)` function returning `value + 1`;
release builds, five runs, median wall time including process startup.

| Workload | Median | Result |
|---|---:|---:|
| Direct C17 function | 0.0056 s | 12,500,002,500,000 |
| Ordinary E function | 0.0060 s | 12,500,002,500,000 |
| E external C function | 0.0114 s | 12,500,002,500,000 |

Translation-unit boundaries and inlining differ by construction; the external
path adds typed argument temporaries and a direct C call. Measured overhead is
about 5.8 ms over 5M calls versus the ordinary E function in this workload.

## File and registry runtime

DO024 file/input medians (20 MiB aggregate, release, five runs): beginner read
680.9 MiB/s, beginner write 663.1 MiB/s, advanced write 981.7 MiB/s, standard
input 279.6 MiB/s.

DO025 registry operation breakdown, `scripts/string_registry_benchmark.py`
(active strings, milliseconds):

| Active | Mode | Register+append | Lookup 10x | Validate | Clear | Remove | Total |
|---:|---|---:|---:|---:|---:|---:|---:|
| 1 | debug | 0.041 | 0.000 | 0.001 | 0.000 | 0.002 | 0.045 |
| 10 | debug | 0.035 | 0.007 | 0.002 | 0.002 | 0.002 | 0.049 |
| 100 | debug | 0.086 | 0.101 | 0.022 | 0.020 | 0.025 | 0.255 |
| 1,000 | debug | 1.488 | 5.934 | 1.186 | 1.184 | 1.235 | 11.028 |
| 10,000 | debug | 126.361 | 621.018 | 123.741 | 123.654 | 61.658 | 1,056.435 |
| 1 | release | 0.022 | 0.000 | 0.000 | 0.000 | 0.000 | 0.024 |
| 10 | release | 0.015 | 0.003 | 0.001 | 0.000 | 0.001 | 0.021 |
| 100 | release | 0.045 | 0.045 | 0.009 | 0.008 | 0.011 | 0.118 |
| 1,000 | release | 0.720 | 2.656 | 0.531 | 0.528 | 0.414 | 4.853 |
| 10,000 | release | 60.423 | 292.334 | 56.255 | 56.288 | 29.527 | 494.829 |

The registry remains linear by design. The operation split shows lookup
dominates at 10,000 active entries; removal is cheaper than lookup because
clear/free already carry the identity.

## Indexed registry prototype

`tests/research/do025_registry_prototype.py` compares linear, hash-indexed and
generation-slot models. It is a simulation, not a production replacement.
Selected release-style Python timings (milliseconds; ten lookups per entry):

| Model | 1,000 insert | 1,000 lookup10x | 1,000 remove | 10,000 insert | 10,000 lookup10x | 10,000 remove |
|---|---:|---:|---:|---:|---:|---:|
| Linear | 25.9 | 169.6 | 1.4 | 2,541.1 | 15,266.1 | 20.8 |
| Hash | 0.5 | 17.9 | 0.6 | 5.5 | 181.5 | 6.5 |
| Generation (linear scan) | 84.4 | 349.8 | 80.1 | 11,876.6 | 33,280.1 | 14,744.9 |

Hash indexing is the strongest prototype. A generation-indexed design needs a
hash index over slots to avoid linear slot scans. Duplicate identity and stale
identity were rejected by all three prototypes. Memory model estimates at
10,000 entries: linear 160,000 bytes, hash 1,040,000 bytes, generation 240,000
bytes. Production replacement is not authorized in DO025.

## Build and artifact measurements

DO024 compiler medians on a small math program: `ec check` 0.0066 s,
`ec translate` 0.0084 s, `ec build --release` 0.4171 s. Generated C sizes range
from 25,739 bytes (no specialized module) to 35,693 bytes (decimal math).
Release executable sizes are approximately 34.3 KiB.

DO025 separate-backend clean-build scalability, one debug build each after a
warm start, macOS arm64:

| Modules | Single unit | Separate backend |
|---:|---:|---:|
| 1 | 0.385 s | 0.422 s |
| 10 | 0.276 s | 0.917 s |
| 50 | 0.301 s | 3.221 s |
| 100 | 0.369 s | 6.044 s |

The separate backend pays one native compiler process per module and currently
has no cache reuse, so clean builds are slower than the single unit. Unchanged
and incremental rebuilds are not yet optimized; they are conservatively treated
as clean rebuilds. Cache reuse remains deferred under the approved contract.

## Method and limitations

Warm local page cache, release native builds where applicable, median of five
runs, process startup included unless stated. Raw C and validated/E paths are
different workloads. Cross-platform throughput, cold-cache behavior, LTO and
long-running native interaction are not measured. No claim that E is faster than
C is made; correctness, safety and predictable behavior take precedence.
