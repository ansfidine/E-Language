#!/bin/sh
# Isolated DO018 heap-initialization tracking prototype benchmark.
set -eu
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
CC_BIN=${EC_CC:-${CC:-cc}}
TMP=$(mktemp -d "${TMPDIR:-/tmp}/ec-init-bench.XXXXXX")
trap 'rm -rf "$TMP"' EXIT INT TERM
"$CC_BIN" -std=c17 -Wall -Wextra -Werror -pedantic -O2 \
    "$ROOT/tests/research/heap_initialization_benchmark.c" -o "$TMP/benchmark"
"$TMP/benchmark"
