# ADR-044: Native ABI and C interoperability

- **Status:** **Approved and implemented** — 64-bit native ABI; corrected in DO012
- **Date:** 2026-12-12
- **Related:** ADR-010, ADR-036, ADR-038

## Current implemented ABI

- supported native targets: 64-bit Linux, macOS and Windows;
- pointers and `size_t`: 8 bytes, 8-byte alignment;
- fixed primitive widths per ADR-010;
- `ec_string`: `{const char*, size_t}`, 16 bytes, 8-byte alignment;
- arrays: generated wrapper structs containing a native array;
- structures: declaration order with natural alignment/padding;
- semantic layout is derived from one authoritative target definition, never
  from host `usize`/`align_of::<usize>()`;
- generated C emits static assertions for pointer/size/primitive alignment,
  boolean size/alignment, string size/alignment, aggregate size/alignment,
  field offsets, and array-wrapper size/alignment/data offset.

32-bit targets are not supported. Building the compiler on a non-64-bit host is
a compile-time error; generated C also rejects an incompatible target by static
assertion. Host and target must match; no cross-compilation support is claimed.

## Proposed future work

- explicit target-layout abstraction for additional widths/ABIs;
- FFI declarations that state borrowed/owned/transfer and nullability;
- stable ABI boundary for dynamic arrays/pointers;
- alignment/size metadata exposed to the compiler;
- optional runtime check hooks at the FFI boundary.

## Non-goals

Assuming host `usize` equals every target pointer width, silently compiling for
unsupported ABIs, or inferring ownership from C signatures.

## DO013 memory runtime boundary

The `elib.memory` implementation is a compiler-assisted runtime emitted only
when the module is imported. It uses native `void *` bases, `size_t` sizes,
`int64_t` element counts and a static registry record per live allocation. This
is an internal compiler/runtime ABI, not a public stable C ABI. Generated C
still relies on the authoritative 64-bit target layout; no language pointer
representation, size or alignment changed in DO013.
