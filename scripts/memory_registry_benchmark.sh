#!/bin/sh
# Measure the generated elib.memory hash registry. Internal benchmark only.
set -eu

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$ROOT"

if [ -n "${EC_CC:-}" ]; then
    CC_BIN=$EC_CC
elif [ -n "${CC:-}" ]; then
    CC_BIN=$CC
elif command -v cc >/dev/null 2>&1; then
    CC_BIN=cc
else
    echo "memory benchmark: no C compiler found" >&2
    exit 1
fi

cargo build --quiet -p ec-cli
EC="$ROOT/target/debug/ec"
TMP=$(mktemp -d "${TMPDIR:-/tmp}/ec-memory-bench.XXXXXX")
trap 'rm -rf "$TMP"' EXIT INT TERM

cat >"$TMP/program.e" <<'EOS'
@lang en;
#include<memory.eh>
function main() { return 0; }
EOS
"$EC" translate "$TMP/program.e" --to c -o "$TMP/program.c"

"$CC_BIN" -std=c17 -Wall -Wextra -Werror -pedantic -O2 \
    -ffp-contract=off -DEC_MEMORY_TEST_FAULTS=1 \
    -I"$TMP" "$ROOT/tests/native/memory_registry_benchmark.c" \
    -o "$TMP/benchmark"

"$TMP/benchmark"
