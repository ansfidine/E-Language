#!/bin/sh
# Build generated C with AddressSanitizer and UndefinedBehaviorSanitizer and run
# the applicable runtime fixtures through both compilation backends.
#
# Supported on Linux and macOS with GCC or Clang. Windows sanitizer coverage is
# documented as a platform limitation in the M05 report and is not claimed.
#
# DO025.2 additions:
#   * every fixture in the differential matrix is executed through the default
#     single-unit backend (A) and through the experimental separate-compilation
#     backend (B), and stdout, stderr and exit status are compared byte for byte;
#   * embedded NUL bytes are compared with `cmp`, never with shell command
#     substitution or text normalisation;
#   * the harness compiles the controlled (`test-support`) binary so it can prove
#     from the build trace that backend B produced and linked separate native
#     compilation units instead of silently falling back to backend A.
#
# `test-support` keeps the trace hook out of ordinary compiler builds; see
# `compiler/cli/tests/separate_compilation.rs` for the proof that an ordinary
# binary ignores every test-only variable.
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

cargo build --quiet -p ec-cli --features ec-cli/test-support
EC="$ROOT/target/debug/ec"
TMP=$(mktemp -d "${TMPDIR:-/tmp}/ec-sanitize.XXXXXX")
trap 'rm -rf "$TMP"' EXIT INT TERM

ASAN_ENV="detect_leaks=0"
UBSAN_ENV="halt_on_error=1"

# The single-unit side is compiled with the same debug profile that `ec build`
# uses for the separate side (-O0 -g -DEC_DEBUG=1, see compiler/cli/src/
# toolchain.rs). Without this flag parity the two "backends" would run different
# programs and every differential comparison would be meaningless (DO025 finding
# N08).
C_FLAGS="-std=c17 -Wall -Wextra -Werror -pedantic -ffp-contract=off -O0 -g -DEC_DEBUG=1"
SAN_FLAGS="-fno-omit-frame-pointer -fsanitize=address,undefined"

compile() {
    # shellcheck disable=SC2086
    "$CC_BIN" $C_FLAGS $SAN_FLAGS "$1" -o "$2" -lm
}

compile_native() {
    # shellcheck disable=SC2086
    "$CC_BIN" $C_FLAGS $SAN_FLAGS "$1" "$2" -o "$3" -lm
}

compile_portable() {
    # shellcheck disable=SC2086
    "$CC_BIN" $C_FLAGS $SAN_FLAGS -DEC_FORCE_PORTABLE_ARITH "$1" -o "$2" -lm
}

fail() {
    echo "sanitizers: $*" >&2
    exit 1
}

compare_bytes() {
    # compare_bytes <expected> <actual> <description>
    local expected=$1
    local actual=$2
    local description=$3
    if ! cmp -s "$expected" "$actual"; then
        echo "sanitizers: $description does not match" >&2
        echo "--- expected ---" >&2
        od -An -c "$expected" >&2 || true
        echo "--- actual ---" >&2
        od -An -c "$actual" >&2 || true
        exit 1
    fi
}

run_success() {
    local source=$1
    local expected=$2
    local name=$3
    "$EC" translate "$source" --to c -o "$TMP/$name.c"
    compile "$TMP/$name.c" "$TMP/$name"
    ASAN_OPTIONS=$ASAN_ENV UBSAN_OPTIONS=$UBSAN_ENV \
        "$TMP/$name" >"$TMP/$name.out" 2>"$TMP/$name.err"
    printf '%b' "$expected" >"$TMP/$name.expected"
    compare_bytes "$TMP/$name.expected" "$TMP/$name.out" "$name stdout"
}

run_runtime_error() {
    local source=$1
    local code=$2
    local name=$3
    local compiler=${4:-compile}
    local status
    "$EC" translate "$source" --to c -o "$TMP/$name.c"
    "$compiler" "$TMP/$name.c" "$TMP/$name"
    set +e
    ASAN_OPTIONS=$ASAN_ENV UBSAN_OPTIONS=$UBSAN_ENV \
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

# --- Separate-compilation backend (B) -------------------------------------

# The wrapper injects the sanitizer runtime into both object compilation and
# final linking.
cat > "$TMP/cc-asan" <<EOF
#!/bin/sh
case "\${1:-}" in
    --version|/nologo|/Bv) exec "$CC_BIN" "\$@" ;;
esac
exec "$CC_BIN" -fsanitize=address,undefined -fno-omit-frame-pointer "\$@"
EOF
chmod +x "$TMP/cc-asan"

assert_separate_trace() {
    # assert_separate_trace <trace label> <trace file> [expect-module-units]
    local label=$1
    local trace=$2
    local expect_modules=${3:-no}
    local link
    grep -q '^backend=separate$' "$trace" || fail "$label did not select the separate backend"
    grep -q '^unit=ec_entry.c$' "$trace" || fail "$label did not compile a dedicated entry unit"
    grep -q '^unit=ec_runtime.c$' "$trace" || fail "$label did not compile the shared runtime unit"
    if [ "$expect_modules" = "yes" ]; then
        grep -q '^unit=ec_module_' "$trace" || fail "$label produced no module compilation unit"
    fi
    link=$(sed -n 's/^link=//p' "$trace" | head -n 1)
    if [ -z "$link" ]; then
        fail "$label recorded no link inputs"
    fi
    # Approved order: entry object, canonically ordered module objects, shared
    # runtime object, then native source objects and libraries.
    printf '%s' "$link" | awk -F',' '
        {
            for (i = 1; i <= NF; i++) {
                if ($i ~ /^ec_entry\./ && entry == 0) entry = i
                if ($i ~ /^ec_module_/ && module == 0) module = i
                if ($i ~ /^ec_runtime\./ && runtime == 0) runtime = i
                if ($i ~ /^native_/ && native == 0) native = i
            }
        }
        END {
            if (entry != 1) exit 1
            if (runtime == 0) exit 2
            if (module != 0 && module < entry) exit 3
            if (module != 0 && module > runtime) exit 4
            if (native != 0 && runtime > native) exit 5
            exit 0
        }' || fail "$label link order is not entry, modules, runtime, native objects ($link)"
    echo "sanitizers: $label trace verified (backend=separate, dedicated entry unit, shared runtime unit, approved link order)"
}

separate_build() {
    # separate_build <trace label> <ec build arguments...>
    local label=$1
    shift
    EC_SEPARATE_COMPILATION=1 EC_CC="$TMP/cc-asan" EC_BUILD_TRACE="$TMP/$label.trace" \
        "$EC" build "$@" || fail "$label separate build failed"
}

unit_build() {
    # unit_build <fixture> <binary label>
    local fixture=$1
    local label=$2
    "$EC" translate "$fixture" --to c -o "$TMP/$label.c"
    compile "$TMP/$label.c" "$TMP/$label"
}

capture() {
    # capture <binary> <label> [stdin] [working directory]
    local binary=$1
    local label=$2
    local stdin=${3:-}
    local directory=${4:-}
    local status
    set +e
    if [ -n "$directory" ]; then
        if [ -n "$stdin" ]; then
            (cd "$directory" && ASAN_OPTIONS=$ASAN_ENV UBSAN_OPTIONS=$UBSAN_ENV \
                "$binary" <"$stdin" >"$TMP/$label.out" 2>"$TMP/$label.err")
        else
            (cd "$directory" && ASAN_OPTIONS=$ASAN_ENV UBSAN_OPTIONS=$UBSAN_ENV \
                "$binary" >"$TMP/$label.out" 2>"$TMP/$label.err")
        fi
    else
        if [ -n "$stdin" ]; then
            ASAN_OPTIONS=$ASAN_ENV UBSAN_OPTIONS=$UBSAN_ENV \
                "$binary" <"$stdin" >"$TMP/$label.out" 2>"$TMP/$label.err"
        else
            ASAN_OPTIONS=$ASAN_ENV UBSAN_OPTIONS=$UBSAN_ENV \
                "$binary" >"$TMP/$label.out" 2>"$TMP/$label.err"
        fi
    fi
    status=$?
    set -e
    printf '%s\n' "$status" >"$TMP/$label.status"
}

no_sanitizer_report() {
    if grep -q "Sanitizer" "$TMP/$1.err" 2>/dev/null; then
        echo "sanitizers: $1 produced a sanitizer report" >&2
        cat "$TMP/$1.err" >&2
        exit 1
    fi
}

assert_same_backends() {
    # assert_same_backends <label> : compare stdout, stderr and exit status
    local label=$1
    compare_bytes "$TMP/$label-single.out" "$TMP/$label-separate.out" "$label stdout"
    compare_bytes "$TMP/$label-single.err" "$TMP/$label-separate.err" "$label stderr"
    compare_bytes "$TMP/$label-single.status" "$TMP/$label-separate.status" "$label exit status"
    no_sanitizer_report "$label-single"
    no_sanitizer_report "$label-separate"
    echo "sanitizers: $label stdout, stderr and exit status identical across backends"
}

assert_same_binary_output() {
    # assert_same_binary_output <label> <relative file> : produced file parity
    local label=$1
    local artifact=$2
    compare_bytes "$TMP/$label-single.dir/$artifact" \
        "$TMP/$label-separate.dir/$artifact" \
        "$label produced file $artifact"
    echo "sanitizers: $label produced file $artifact identical across backends"
}

diff_success() {
    # diff_success <fixture> <label> [module-units]
    local fixture=$1
    local label=$2
    local modules=${3:-yes}
    unit_build "$fixture" "$label-single"
    separate_build "$label-separate" "$fixture" -o "$TMP/$label-separate"
    assert_separate_trace "$label-separate" "$TMP/$label-separate.trace" "$modules"
    capture "$TMP/$label-single" "$label-single"
    capture "$TMP/$label-separate" "$label-separate"
    assert_same_backends "$label"
}

diff_runtime_error() {
    # diff_runtime_error <fixture> <code> <label> [module-units]
    local fixture=$1
    local code=$2
    local label=$3
    local modules=${4:-yes}
    local single_status
    unit_build "$fixture" "$label-single"
    separate_build "$label-separate" "$fixture" -o "$TMP/$label-separate"
    assert_separate_trace "$label-separate" "$TMP/$label-separate.trace" "$modules"
    capture "$TMP/$label-single" "$label-single"
    capture "$TMP/$label-separate" "$label-separate"
    assert_same_backends "$label"
    single_status=$(cat "$TMP/$label-single.status")
    if [ "$single_status" -eq 0 ]; then
        fail "$label unexpectedly succeeded on the single-unit backend"
    fi
    grep -q "$code" "$TMP/$label-single.err" || fail "$label did not report $code (single-unit)"
    grep -q "$code" "$TMP/$label-separate.err" || fail "$label did not report $code (separate)"
}

# --- Single-unit backend (A): retained DO023/DO024 coverage ----------------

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
ASAN_OPTIONS=$ASAN_ENV UBSAN_OPTIONS=$UBSAN_ENV \
    "$TMP/sanitizer-control-flow" >"$TMP/sanitizer-control-flow.out" 2>"$TMP/sanitizer-control-flow.err"
printf '%s' '8
2
4
120
true
' >"$TMP/sanitizer-control-flow.expected"
compare_bytes "$TMP/sanitizer-control-flow.expected" "$TMP/sanitizer-control-flow.out" "sanitizer-control-flow stdout"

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
(cd "$TMP/sanitizer-file.dir" && ASAN_OPTIONS=$ASAN_ENV UBSAN_OPTIONS=$UBSAN_ENV "$TMP/sanitizer-file") >"$TMP/sanitizer-file.out" 2>"$TMP/sanitizer-file.err"
printf 'file ok\n' >"$TMP/sanitizer-file.expected"
compare_bytes "$TMP/sanitizer-file.expected" "$TMP/sanitizer-file.out" "sanitizer-file stdout"
printf 'sanitize\n' >"$TMP/sanitizer-file.content"
compare_bytes "$TMP/sanitizer-file.content" "$TMP/sanitizer-file.dir/sanitizer-output.txt" "sanitizer-file content"

"$EC" translate tests/native/sanitizer_file_resources.e --to c -o "$TMP/sanitizer-file-resources.c"
compile "$TMP/sanitizer-file-resources.c" "$TMP/sanitizer-file-resources"
mkdir -p "$TMP/sanitizer-file-resources.dir"
(cd "$TMP/sanitizer-file-resources.dir" && ASAN_OPTIONS=$ASAN_ENV UBSAN_OPTIONS=$UBSAN_ENV "$TMP/sanitizer-file-resources") >"$TMP/sanitizer-file-resources.out" 2>"$TMP/sanitizer-file-resources.err"
printf 'resource ok\n' >"$TMP/sanitizer-file-resources.expected"
compare_bytes "$TMP/sanitizer-file-resources.expected" "$TMP/sanitizer-file-resources.out" "sanitizer-file-resources stdout"
printf 'resource' >"$TMP/sanitizer-file-resources.content"
compare_bytes "$TMP/sanitizer-file-resources.content" "$TMP/sanitizer-file-resources.dir/sanitizer-resource.txt" "sanitizer-file-resources content"

"$EC" translate tests/native/sanitizer_file_reading.e --to c -o "$TMP/sanitizer-file-reading.c"
compile "$TMP/sanitizer-file-reading.c" "$TMP/sanitizer-file-reading"
mkdir -p "$TMP/sanitizer-file-reading.dir"
printf 'Bonjour Easy C' >"$TMP/sanitizer-file-reading.dir/sanitizer-read.txt"
(cd "$TMP/sanitizer-file-reading.dir" && ASAN_OPTIONS=$ASAN_ENV UBSAN_OPTIONS=$UBSAN_ENV "$TMP/sanitizer-file-reading") >"$TMP/sanitizer-file-reading.out" 2>"$TMP/sanitizer-file-reading.err"
printf 'Bonjour Easy C\n14\n' >"$TMP/sanitizer-file-reading.expected"
compare_bytes "$TMP/sanitizer-file-reading.expected" "$TMP/sanitizer-file-reading.out" "sanitizer-file-reading stdout"

"$EC" translate tests/native/sanitizer_input.e --to c -o "$TMP/sanitizer-input.c"
compile "$TMP/sanitizer-input.c" "$TMP/sanitizer-input"
printf 'café\r\nsecond\n' >"$TMP/sanitizer-input.stdin"
ASAN_OPTIONS=$ASAN_ENV UBSAN_OPTIONS=$UBSAN_ENV \
    "$TMP/sanitizer-input" <"$TMP/sanitizer-input.stdin" >"$TMP/sanitizer-input.out" 2>"$TMP/sanitizer-input.err"
printf 'café\n5\nsecond\n6\n' >"$TMP/sanitizer-input.expected"
compare_bytes "$TMP/sanitizer-input.expected" "$TMP/sanitizer-input.out" "sanitizer-input stdout"

# Embedded NUL output is compared as raw bytes.
"$EC" translate tests/native/sanitizer_strings.e --to c -o "$TMP/sanitizer-strings.c"
compile "$TMP/sanitizer-strings.c" "$TMP/sanitizer-strings"
ASAN_OPTIONS=$ASAN_ENV UBSAN_OPTIONS=$UBSAN_ENV \
    "$TMP/sanitizer-strings" >"$TMP/sanitizer-strings.out" 2>"$TMP/sanitizer-strings.err"
printf '%b' 'A\0B\n3\nagain\n' >"$TMP/sanitizer-strings.expected"
compare_bytes "$TMP/sanitizer-strings.expected" "$TMP/sanitizer-strings.out" "sanitizer-strings stdout"

"$EC" translate tests/native/sanitizer_dynamic_writing.e --to c -o "$TMP/sanitizer-dynamic-writing.c"
compile "$TMP/sanitizer-dynamic-writing.c" "$TMP/sanitizer-dynamic-writing"
mkdir -p "$TMP/sanitizer-dynamic-writing.dir"
(cd "$TMP/sanitizer-dynamic-writing.dir" && ASAN_OPTIONS=$ASAN_ENV UBSAN_OPTIONS=$UBSAN_ENV "$TMP/sanitizer-dynamic-writing") >"$TMP/sanitizer-dynamic-writing.out" 2>"$TMP/sanitizer-dynamic-writing.err"
printf '8\n' >"$TMP/sanitizer-dynamic-writing.expected"
compare_bytes "$TMP/sanitizer-dynamic-writing.expected" "$TMP/sanitizer-dynamic-writing.out" "sanitizer-dynamic-writing stdout"
printf 'caf\303\251\000ok' >"$TMP/sanitizer-dynamic-writing.content"
compare_bytes "$TMP/sanitizer-dynamic-writing.content" "$TMP/sanitizer-dynamic-writing.dir/sanitizer-dynamic.txt" "sanitizer-dynamic-writing content"
compare_bytes "$TMP/sanitizer-dynamic-writing.content" "$TMP/sanitizer-dynamic-writing.dir/sanitizer-dynamic-advanced.txt" "sanitizer-dynamic-writing advanced content"

"$EC" translate tests/native/sanitizer_native_interop.e --to c -o "$TMP/sanitizer-native-interop.c"
compile_native "$TMP/sanitizer-native-interop.c" tests/native/sanitizer_native_interop.c "$TMP/sanitizer-native-interop"
ASAN_OPTIONS=$ASAN_ENV UBSAN_OPTIONS=$UBSAN_ENV \
    "$TMP/sanitizer-native-interop" >"$TMP/sanitizer-native-interop.out" 2>"$TMP/sanitizer-native-interop.err"
printf '42\n1\n' >"$TMP/sanitizer-native-interop.expected"
compare_bytes "$TMP/sanitizer-native-interop.expected" "$TMP/sanitizer-native-interop.out" "sanitizer-native-interop stdout"

"$EC" translate tests/native/sanitizer_math.e --to c -o "$TMP/sanitizer-math.c"
compile "$TMP/sanitizer-math.c" "$TMP/sanitizer-math"
ASAN_OPTIONS=$ASAN_ENV UBSAN_OPTIONS=$UBSAN_ENV \
    "$TMP/sanitizer-math" >"$TMP/sanitizer-math.out" 2>"$TMP/sanitizer-math.err"
printf '12\n256\n3\n-0\ntrue\n' >"$TMP/sanitizer-math.expected"
compare_bytes "$TMP/sanitizer-math.expected" "$TMP/sanitizer-math.out" "sanitizer-math stdout"

"$EC" translate tests/native/sanitizer_portable.e --to c -o "$TMP/sanitizer-portable.c"
compile_portable "$TMP/sanitizer-portable.c" "$TMP/sanitizer-portable"
ASAN_OPTIONS=$ASAN_ENV UBSAN_OPTIONS=$UBSAN_ENV \
    "$TMP/sanitizer-portable" >"$TMP/sanitizer-portable.out" 2>"$TMP/sanitizer-portable.err"
printf '%s' '2147395600
-2147395600
-2147483648
0
9223372030926249001
' >"$TMP/sanitizer-portable.expected"
compare_bytes "$TMP/sanitizer-portable.expected" "$TMP/sanitizer-portable.out" "sanitizer-portable stdout"

run_runtime_error tests/native/sanitizer_loop_overflow.e E-R0003 sanitizer-loop-overflow-portable compile_portable
run_runtime_error tests/native/sanitizer_mul_overflow.e E-R0003 sanitizer-mul-overflow-portable compile_portable
run_runtime_error tests/native/sanitizer_neg_overflow.e E-R0008 sanitizer-neg-overflow-portable compile_portable

# --- Two-backend differential matrix (DO025.2 C03) -------------------------

# Memory: allocation, reallocation, release, cross-module and failure paths.
diff_success tests/native/sanitizer_memory.e memory no
diff_success tests/native/sanitizer_extended_memory.e extended-memory no
diff_runtime_error tests/native/sanitizer_memory_invalid_realloc.e E-R0014 memory-invalid-realloc no
diff_runtime_error tests/native/sanitizer_memory_bad_count.e E-R0015 memory-bad-count no
diff_runtime_error tests/native/extended_memory_overlap.e E-R0024 extended-memory-overlap no
diff_runtime_error tests/native/extended_memory_range.e E-R0023 extended-memory-range no

# Dynamic strings, including the restored separate fixture with embedded NUL.
diff_success tests/native/sanitizer_strings.e strings no
printf '%b' 'A\0B\n3\nagain\n' >"$TMP/strings.expected"
compare_bytes "$TMP/strings.expected" "$TMP/strings-single.out" "restored strings fixture (single-unit) stdout"
compare_bytes "$TMP/strings.expected" "$TMP/strings-separate.out" "restored strings fixture (separate) stdout"

# Collections and bounds.
diff_success tests/native/sanitizer_collection.e collection no
diff_runtime_error tests/native/collection_oob.e E-R0010 collection-oob no

# File resources with prepared working directories and produced-file parity.
"$EC" translate tests/native/sanitizer_file.e --to c -o "$TMP/file-single.c"
compile "$TMP/file-single.c" "$TMP/file-single"
separate_build file-separate tests/native/sanitizer_file.e -o "$TMP/file-separate"
assert_separate_trace file-separate "$TMP/file-separate.trace" no
mkdir -p "$TMP/file-single.dir" "$TMP/file-separate.dir"
capture "$TMP/file-single" file-single "" "$TMP/file-single.dir"
capture "$TMP/file-separate" file-separate "" "$TMP/file-separate.dir"
assert_same_backends file
assert_same_binary_output file sanitizer-output.txt

"$EC" translate tests/native/sanitizer_file_resources.e --to c -o "$TMP/file-resources-single.c"
compile "$TMP/file-resources-single.c" "$TMP/file-resources-single"
separate_build file-resources-separate tests/native/sanitizer_file_resources.e -o "$TMP/file-resources-separate"
assert_separate_trace file-resources-separate "$TMP/file-resources-separate.trace" no
mkdir -p "$TMP/file-resources-single.dir" "$TMP/file-resources-separate.dir"
capture "$TMP/file-resources-single" file-resources-single "" "$TMP/file-resources-single.dir"
capture "$TMP/file-resources-separate" file-resources-separate "" "$TMP/file-resources-separate.dir"
assert_same_backends file-resources
assert_same_binary_output file-resources sanitizer-resource.txt

"$EC" translate tests/native/sanitizer_file_reading.e --to c -o "$TMP/file-reading-single.c"
compile "$TMP/file-reading-single.c" "$TMP/file-reading-single"
separate_build file-reading-separate tests/native/sanitizer_file_reading.e -o "$TMP/file-reading-separate"
assert_separate_trace file-reading-separate "$TMP/file-reading-separate.trace" no
mkdir -p "$TMP/file-reading-single.dir" "$TMP/file-reading-separate.dir"
printf 'Bonjour Easy C' >"$TMP/file-reading-single.dir/sanitizer-read.txt"
printf 'Bonjour Easy C' >"$TMP/file-reading-separate.dir/sanitizer-read.txt"
capture "$TMP/file-reading-single" file-reading-single "" "$TMP/file-reading-single.dir"
capture "$TMP/file-reading-separate" file-reading-separate "" "$TMP/file-reading-separate.dir"
assert_same_backends file-reading
printf 'Bonjour Easy C\n14\n' >"$TMP/file-reading.expected"
compare_bytes "$TMP/file-reading.expected" "$TMP/file-reading-single.out" "file reading stdout"

# Console input: CRLF, UTF-8 and EOF handling with scripted stdin.
printf 'café\r\nsecond\n' >"$TMP/input.stdin"
"$EC" translate tests/native/sanitizer_input.e --to c -o "$TMP/input-single.c"
compile "$TMP/input-single.c" "$TMP/input-single"
separate_build input-separate tests/native/sanitizer_input.e -o "$TMP/input-separate"
assert_separate_trace input-separate "$TMP/input-separate.trace" no
capture "$TMP/input-single" input-single "$TMP/input.stdin"
capture "$TMP/input-separate" input-separate "$TMP/input.stdin"
assert_same_backends input
printf 'café\n5\nsecond\n6\n' >"$TMP/input.expected"
compare_bytes "$TMP/input.expected" "$TMP/input-single.out" "console input stdout"

# Mathematics: integer and decimal operations plus approved floating point.
diff_success tests/native/sanitizer_math.e math no

# Aggregates, ABI and control flow.
diff_success tests/native/sanitizer_aggregates.e aggregates no
diff_success tests/native/sanitizer_aggregate_abi.e aggregate-abi no
diff_success tests/native/sanitizer_control_flow.e control-flow no
diff_success tests/native/sanitizer_simplified_loops.e simplified-loops no

# Arithmetic, conversions, bounds and null/pointer paths.
diff_runtime_error tests/native/sanitizer_bounds.e E-R0010 bounds no
diff_runtime_error tests/native/sanitizer_conversion.e E-R0009 conversion no
diff_runtime_error tests/native/sanitizer_overflow.e E-R0001 overflow no
diff_runtime_error tests/native/sanitizer_neg_overflow.e E-R0008 neg-overflow no
diff_success tests/native/sanitizer_indexing.e indexing no
diff_runtime_error tests/native/sanitizer_index_oob.e E-R0010 index-oob no
diff_runtime_error tests/native/sanitizer_index_null.e E-R0012 index-null no
diff_runtime_error tests/native/sanitizer_index_unregistered.e E-R0017 index-unregistered no
diff_success tests/native/sanitizer_null.e null no
diff_runtime_error tests/native/sanitizer_null_deref.e E-R0012 null-deref no

# Native scalar interoperability: object isolation, include paths, linkage.
"$EC" translate tests/native/sanitizer_native_interop.e --to c -o "$TMP/native-single.c"
compile_native "$TMP/native-single.c" tests/native/sanitizer_native_interop.c "$TMP/native-single"
separate_build native-separate tests/native/sanitizer_native_interop.e \
    --c-source tests/native/sanitizer_native_interop.c \
    -o "$TMP/native-separate"
assert_separate_trace native-separate "$TMP/native-separate.trace" no
capture "$TMP/native-single" native-single
capture "$TMP/native-separate" native-separate
assert_same_backends native
printf '42\n1\n' >"$TMP/native.expected"
compare_bytes "$TMP/native.expected" "$TMP/native-single.out" "native interop stdout"

# Modules: shared registry state, cross-module calls and module-level faults.
diff_success tests/native/modular/main.e modular yes
diff_runtime_error tests/native/modular/index_oob.e E-R0010 modular-index-oob yes

echo "sanitizers: ASan/UBSan checks passed with $CC_BIN (single-unit and separate compilation)"
