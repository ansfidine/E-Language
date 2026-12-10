# ADR-044: Native ABI and C interoperability

- **Status:** **Proposed** — design documentation; current ABI is 64-bit only
- **Date:** 2026-12-12
- **Related:** ADR-010, ADR-036, ADR-038

## Current implemented ABI

- supported native targets: 64-bit Linux, macOS and Windows;
- pointers and `size_t`: 8 bytes, 8-byte alignment;
- fixed primitive widths per ADR-010;
- `ec_string`: `{const char*, size_t}`, 16 bytes;
- arrays: generated wrapper structs containing a native array;
- structures: declaration order with natural alignment/padding;
- generated C emits static assertions for pointer/size/primitive alignment,
  string size, aggregate size and field offsets.

32-bit targets are not supported and generated C rejects them by static
assertion. Host and target must match; no cross-compilation claim is made.

## Proposed future work

- explicit target-layout abstraction for additional widths/ABIs;
- FFI declarations that state borrowed/owned/transfer and nullability;
- stable ABI boundary for dynamic arrays/pointers;
- alignment/size metadata exposed to the compiler;
- optional runtime check hooks at the FFI boundary.

## Non-goals

Assuming host `usize` equals every target pointer width, silently compiling for
unsupported ABIs, or inferring ownership from C signatures.
