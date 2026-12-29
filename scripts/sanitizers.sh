#!/bin/sh
# Build generated C with AddressSanitizer and UndefinedBehaviorSanitizer.
# Supported on Linux and macOS with GCC or Clang. Windows sanitizer coverage is
# documented as a platform limitation in the M05 report.
set -eu

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$ROOT"

if [ -n "${EC_CC:-}" ]; then
    CC_BIN=$EC_CC
elif [ -n "${CC:-}" ]; then
    CC_BIN=$CC
elif command -v cc >/dev/null 2>&1; then
    CC_BIN=cc
elif command -v clang >/dev/null 2>&1; then
    CC_BIN=clang
elif command -v gcc >/dev/null 2>&1; then
    CC_BIN=gcc
else
    echo "sanitizers: no C compiler found" >&2
    exit 1
fi

cargo build --quiet -p ec-cli
EC="$ROOT/target/debug/ec"
TMP=$(mktemp -d "${TMPDIR:-/tmp}/ec-sanitize.XXXXXX")
trap 'rm -rf "$TMP"' EXIT INT TERM

compile() {
    "$CC_BIN" -std=c17 -Wall -Wextra -Werror -pedantic \
        -ffp-contract=off -O1 -g -fno-omit-frame-pointer \
        -fsanitize=address,undefined "$1" -o "$2" -lm
}

compile_native() {
    "$CC_BIN" -std=c17 -Wall -Wextra -Werror -pedantic \
        -ffp-contract=off -O1 -g -fno-omit-frame-pointer \
        -fsanitize=address,undefined "$1" "$2" -o "$3" -lm
}

compile_portable() {
    "$CC_BIN" -std=c17 -Wall -Wextra -Werror -pedantic \
        -ffp-contract=off -O1 -g -fno-omit-frame-pointer \
        -DEC_FORCE_PORTABLE_ARITH \
        -fsanitize=address,undefined "$1" -o "$2" -lm
}

run_success() {
    source=$1
    expected=$2
    name=$3
    "$EC" translate "$source" --to c -o "$TMP/$name.c"
    compile "$TMP/$name.c" "$TMP/$name"
    ASAN_OPTIONS=detect_leaks=0 UBSAN_OPTIONS=halt_on_error=1 \
        "$TMP/$name" >"$TMP/$name.out" 2>"$TMP/$name.err"
    printf '%b' "$expected" >"$TMP/$name.expected"
    diff -u "$TMP/$name.expected" "$TMP/$name.out"
}

run_runtime_error() {
    source=$1
    code=$2
    name=$3
    compiler=${4:-compile}
    "$EC" translate "$source" --to c -o "$TMP/$name.c"
    "$compiler" "$TMP/$name.c" "$TMP/$name"
    set +e
    ASAN_OPTIONS=detect_leaks=0 UBSAN_OPTIONS=halt_on_error=1 \
        "$TMP/$name" >"$TMP/$name.out" 2>"$TMP/$name.err"
    status=$?
    set -e
    if [ "$status" -eq 0 ]; then
        echo "sanitizers: $name unexpectedly succeeded" >&2
        exit 1
    fi
    if ! grep -q "$code" "$TMP/$name.err"; then
        echo "sanitizers: $name did not report $code" >&2
        cat "$TMP/$name.err" >&2
        exit 1
    fi
}

run_success tests/native/sanitizer.e \
'2147483647
-2147483648
0
9223372036854775807
254
19
9
héllo 😀
é
' sanitizer

"$EC" translate tests/native/sanitizer_control_flow.e --to c -o "$TMP/sanitizer-control-flow.c"
compile "$TMP/sanitizer-control-flow.c" "$TMP/sanitizer-control-flow"
ASAN_OPTIONS=detect_leaks=0 UBSAN_OPTIONS=halt_on_error=1 \
    "$TMP/sanitizer-control-flow" >"$TMP/sanitizer-control-flow.out" 2>"$TMP/sanitizer-control-flow.err"
printf '%s' '8
2
4
120
true
' >"$TMP/sanitizer-control-flow.expected"
diff -u "$TMP/sanitizer-control-flow.expected" "$TMP/sanitizer-control-flow.out"

run_success tests/native/sanitizer_aggregates.e \
'22
2
' sanitizer-aggregates
run_success tests/native/sanitizer_simplified_loops.e \
'2147483645
2147483646
2147483647
5
3
1
0
1
3
4
0
' sanitizer-simplified-loops
run_success tests/native/sanitizer_aggregate_abi.e \
'4
9
5
7
7
8
' sanitizer-aggregate-abi
run_success tests/native/sanitizer_null.e \
'25
-1
empty
25
30
2
' sanitizer-null
run_runtime_error tests/native/sanitizer_bounds.e E-R0010 sanitizer-bounds
run_runtime_error tests/native/sanitizer_loop_step.e E-R0011 sanitizer-loop-step

run_runtime_error tests/native/sanitizer_overflow.e E-R0001 sanitizer-overflow
run_runtime_error tests/native/sanitizer_loop_overflow.e E-R0003 sanitizer-loop-overflow
run_runtime_error tests/native/sanitizer_conversion.e E-R0009 sanitizer-conversion
run_runtime_error tests/native/sanitizer_null_deref.e E-R0012 sanitizer-null-deref
run_success tests/native/sanitizer_memory.e \
'25
25
7
0
' sanitizer-memory
run_runtime_error tests/native/sanitizer_memory_invalid_realloc.e E-R0014 sanitizer-memory-invalid-realloc
run_runtime_error tests/native/sanitizer_memory_bad_count.e E-R0015 sanitizer-memory-bad-count
run_success tests/native/sanitizer_indexing.e \
'8
8
5
' sanitizer-indexing
run_runtime_error tests/native/sanitizer_index_oob.e E-R0010 sanitizer-index-oob
run_runtime_error tests/native/sanitizer_index_unregistered.e E-R0017 sanitizer-index-unregistered
run_runtime_error tests/native/sanitizer_index_null.e E-R0012 sanitizer-index-null
run_success tests/native/modular/main.e \
'10
40
' sanitizer-modular

# Real separate-compilation execution under ASan/UBSan. The wrapper injects the
# sanitizer runtime into both object compilation and final linking.
cat > "$TMP/cc-asan" <<EOF
#!/bin/sh
case "\${1:-}" in
    --version|/nologo|/Bv) exec "$CC_BIN" "\$@" ;;
esac
exec "$CC_BIN" -fsanitize=address,undefined -fno-omit-frame-pointer "\$@"
EOF
chmod +x "$TMP/cc-asan"

run_success_separate() {
    source=$1
    expected=$2
    name=$3
    EC_SEPARATE_COMPILATION=1 EC_CC="$TMP/cc-asan" \
        "$EC" build "$source" -o "$TMP/$name"
    ASAN_OPTIONS=detect_leaks=0 UBSAN_OPTIONS=halt_on_error=1 \
        "$TMP/$name" >"$TMP/$name.out" 2>"$TMP/$name.err"
    printf '%s' "$expected" >"$TMP/$name.expected"
    diff -u "$TMP/$name.expected" "$TMP/$name.out"
}

run_runtime_error_separate() {
    source=$1
    code=$2
    name=$3
    EC_SEPARATE_COMPILATION=1 EC_CC="$TMP/cc-asan" \
        "$EC" build "$source" -o "$TMP/$name"
    set +e
    ASAN_OPTIONS=detect_leaks=0 UBSAN_OPTIONS=halt_on_error=1 \
        "$TMP/$name" >"$TMP/$name.out" 2>"$TMP/$name.err"
    status=$?
    set -e
    if [ "$status" -eq 0 ]; then
        echo "sanitizers: separate $name unexpectedly succeeded" >&2
        exit 1
    fi
    if ! grep -q "$code" "$TMP/$name.err"; then
        echo "sanitizers: separate $name did not report $code" >&2
        cat "$TMP/$name.err" >&2
        exit 1
    fi
}
EC_SEPARATE_COMPILATION=1 EC_CC="$TMP/cc-asan" \
    "$EC" build tests/native/modular/main.e -o "$TMP/sanitizer-modular-separate"
ASAN_OPTIONS=detect_leaks=0 UBSAN_OPTIONS=halt_on_error=1 \
    "$TMP/sanitizer-modular-separate" >"$TMP/sanitizer-modular-separate.out" 2>"$TMP/sanitizer-modular-separate.err"
printf '%s' '10
40
' >"$TMP/sanitizer-modular-separate.expected"
diff -u "$TMP/sanitizer-modular-separate.expected" "$TMP/sanitizer-modular-separate.out"

run_success_separate tests/native/sanitizer_memory.e \
'25
25
7
0
' sanitizer-memory-separate
run_success_separate tests/native/sanitizer_collection.e \
'20
32
500
25
7
3
2
0
' sanitizer-collection-separate
run_success_separate tests/native/sanitizer_math.e \
'12
256
3
-0
true
' sanitizer-math-separate
run_runtime_error_separate tests/native/sanitizer_memory_invalid_realloc.e E-R0014 sanitizer-memory-invalid-realloc-separate
run_runtime_error tests/native/modular/index_oob.e E-R0010 sanitizer-modular-index-oob
run_success tests/native/sanitizer_collection.e \
'20
32
500
25
7
3
2
0
' sanitizer-collection
run_runtime_error tests/native/collection_oob.e E-R0010 sanitizer-collection-oob
run_success tests/native/sanitizer_extended_memory.e \
'32
3
3
3
' sanitizer-extended-memory
run_runtime_error tests/native/extended_memory_overlap.e E-R0024 sanitizer-extended-memory-overlap
run_runtime_error tests/native/extended_memory_range.e E-R0023 sanitizer-extended-memory-range

"$EC" translate tests/native/sanitizer_file.e --to c -o "$TMP/sanitizer-file.c"
compile "$TMP/sanitizer-file.c" "$TMP/sanitizer-file"
mkdir -p "$TMP/sanitizer-file.dir"
(cd "$TMP/sanitizer-file.dir" && ASAN_OPTIONS=detect_leaks=0 UBSAN_OPTIONS=halt_on_error=1 "$TMP/sanitizer-file") >"$TMP/sanitizer-file.out" 2>"$TMP/sanitizer-file.err"
printf 'file ok\n' >"$TMP/sanitizer-file.expected"
diff -u "$TMP/sanitizer-file.expected" "$TMP/sanitizer-file.out"
printf 'sanitize\n' >"$TMP/sanitizer-file.content"
diff -u "$TMP/sanitizer-file.content" "$TMP/sanitizer-file.dir/sanitizer-output.txt"

"$EC" translate tests/native/sanitizer_file_resources.e --to c -o "$TMP/sanitizer-file-resources.c"
compile "$TMP/sanitizer-file-resources.c" "$TMP/sanitizer-file-resources"
mkdir -p "$TMP/sanitizer-file-resources.dir"
(cd "$TMP/sanitizer-file-resources.dir" && ASAN_OPTIONS=detect_leaks=0 UBSAN_OPTIONS=halt_on_error=1 "$TMP/sanitizer-file-resources") >"$TMP/sanitizer-file-resources.out" 2>"$TMP/sanitizer-file-resources.err"
printf 'resource ok\n' >"$TMP/sanitizer-file-resources.expected"
diff -u "$TMP/sanitizer-file-resources.expected" "$TMP/sanitizer-file-resources.out"
printf 'resource' >"$TMP/sanitizer-file-resources.content"
diff -u "$TMP/sanitizer-file-resources.content" "$TMP/sanitizer-file-resources.dir/sanitizer-resource.txt"

"$EC" translate tests/native/sanitizer_file_reading.e --to c -o "$TMP/sanitizer-file-reading.c"
compile "$TMP/sanitizer-file-reading.c" "$TMP/sanitizer-file-reading"
mkdir -p "$TMP/sanitizer-file-reading.dir"
printf 'Bonjour Easy C' >"$TMP/sanitizer-file-reading.dir/sanitizer-read.txt"
(cd "$TMP/sanitizer-file-reading.dir" && ASAN_OPTIONS=detect_leaks=0 UBSAN_OPTIONS=halt_on_error=1 "$TMP/sanitizer-file-reading") >"$TMP/sanitizer-file-reading.out" 2>"$TMP/sanitizer-file-reading.err"
printf 'Bonjour Easy C\n14\n' >"$TMP/sanitizer-file-reading.expected"
diff -u "$TMP/sanitizer-file-reading.expected" "$TMP/sanitizer-file-reading.out"

"$EC" translate tests/native/sanitizer_input.e --to c -o "$TMP/sanitizer-input.c"
compile "$TMP/sanitizer-input.c" "$TMP/sanitizer-input"
printf 'café\r\nsecond\n' >"$TMP/sanitizer-input.stdin"
ASAN_OPTIONS=detect_leaks=0 UBSAN_OPTIONS=halt_on_error=1 \
    "$TMP/sanitizer-input" <"$TMP/sanitizer-input.stdin" >"$TMP/sanitizer-input.out" 2>"$TMP/sanitizer-input.err"
printf 'café\n5\nsecond\n6\n' >"$TMP/sanitizer-input.expected"
diff -u "$TMP/sanitizer-input.expected" "$TMP/sanitizer-input.out"

"$EC" translate tests/native/sanitizer_strings.e --to c -o "$TMP/sanitizer-strings.c"
compile "$TMP/sanitizer-strings.c" "$TMP/sanitizer-strings"
ASAN_OPTIONS=detect_leaks=0 UBSAN_OPTIONS=halt_on_error=1 \
    "$TMP/sanitizer-strings" >"$TMP/sanitizer-strings.out" 2>"$TMP/sanitizer-strings.err"
printf 'A\0B\n3\nagain\n' >"$TMP/sanitizer-strings.expected"
diff -u "$TMP/sanitizer-strings.expected" "$TMP/sanitizer-strings.out"

"$EC" translate tests/native/sanitizer_dynamic_writing.e --to c -o "$TMP/sanitizer-dynamic-writing.c"
compile "$TMP/sanitizer-dynamic-writing.c" "$TMP/sanitizer-dynamic-writing"
mkdir -p "$TMP/sanitizer-dynamic-writing.dir"
(cd "$TMP/sanitizer-dynamic-writing.dir" && ASAN_OPTIONS=detect_leaks=0 UBSAN_OPTIONS=halt_on_error=1 "$TMP/sanitizer-dynamic-writing") >"$TMP/sanitizer-dynamic-writing.out" 2>"$TMP/sanitizer-dynamic-writing.err"
printf '8\n' >"$TMP/sanitizer-dynamic-writing.expected"
diff -u "$TMP/sanitizer-dynamic-writing.expected" "$TMP/sanitizer-dynamic-writing.out"
printf 'caf\303\251\000ok' >"$TMP/sanitizer-dynamic-writing.content"
diff -u "$TMP/sanitizer-dynamic-writing.content" "$TMP/sanitizer-dynamic-writing.dir/sanitizer-dynamic.txt"
diff -u "$TMP/sanitizer-dynamic-writing.content" "$TMP/sanitizer-dynamic-writing.dir/sanitizer-dynamic-advanced.txt"

"$EC" translate tests/native/sanitizer_native_interop.e --to c -o "$TMP/sanitizer-native-interop.c"
compile_native "$TMP/sanitizer-native-interop.c" tests/native/sanitizer_native_interop.c "$TMP/sanitizer-native-interop"
ASAN_OPTIONS=detect_leaks=0 UBSAN_OPTIONS=halt_on_error=1 \
    "$TMP/sanitizer-native-interop" >"$TMP/sanitizer-native-interop.out" 2>"$TMP/sanitizer-native-interop.err"
printf '42\n1\n' >"$TMP/sanitizer-native-interop.expected"
diff -u "$TMP/sanitizer-native-interop.expected" "$TMP/sanitizer-native-interop.out"

"$EC" translate tests/native/sanitizer_math.e --to c -o "$TMP/sanitizer-math.c"
compile "$TMP/sanitizer-math.c" "$TMP/sanitizer-math"
ASAN_OPTIONS=detect_leaks=0 UBSAN_OPTIONS=halt_on_error=1 \
    "$TMP/sanitizer-math" >"$TMP/sanitizer-math.out" 2>"$TMP/sanitizer-math.err"
printf '12\n256\n3\n-0\ntrue\n' >"$TMP/sanitizer-math.expected"
diff -u "$TMP/sanitizer-math.expected" "$TMP/sanitizer-math.out"

"$EC" translate tests/native/sanitizer_portable.e --to c -o "$TMP/sanitizer-portable.c"
compile_portable "$TMP/sanitizer-portable.c" "$TMP/sanitizer-portable"
ASAN_OPTIONS=detect_leaks=0 UBSAN_OPTIONS=halt_on_error=1 \
    "$TMP/sanitizer-portable" >"$TMP/sanitizer-portable.out" 2>"$TMP/sanitizer-portable.err"
printf '%s' '2147395600
-2147395600
-2147483648
0
9223372030926249001
' >"$TMP/sanitizer-portable.expected"
diff -u "$TMP/sanitizer-portable.expected" "$TMP/sanitizer-portable.out"

"$EC" translate tests/native/sanitizer_control_flow.e --to c -o "$TMP/sanitizer-control-flow.c"
compile "$TMP/sanitizer-control-flow.c" "$TMP/sanitizer-control-flow"
ASAN_OPTIONS=detect_leaks=0 UBSAN_OPTIONS=halt_on_error=1 \
    "$TMP/sanitizer-control-flow" >"$TMP/sanitizer-control-flow.out" 2>"$TMP/sanitizer-control-flow.err"
printf '%s' '8
2
4
120
true
' >"$TMP/sanitizer-control-flow.expected"
diff -u "$TMP/sanitizer-control-flow.expected" "$TMP/sanitizer-control-flow.out"

run_runtime_error tests/native/sanitizer_overflow.e E-R0001 sanitizer-overflow
run_runtime_error tests/native/sanitizer_loop_overflow.e E-R0003 sanitizer-loop-overflow-portable compile_portable
run_runtime_error tests/native/sanitizer_mul_overflow.e E-R0003 sanitizer-mul-overflow-portable compile_portable
run_runtime_error tests/native/sanitizer_neg_overflow.e E-R0008 sanitizer-neg-overflow-portable compile_portable

echo "sanitizers: ASan/UBSan checks passed with $CC_BIN"
