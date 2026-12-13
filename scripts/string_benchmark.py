#!/usr/bin/env python3
"""DO021 dynamic-string microbenchmarks.

Translates fixed E workloads once, compiles with the native compiler, and times
executable runs. Compiler timing is deliberately excluded from runtime results.
"""

import argparse
import os
import pathlib
import statistics
import subprocess
import tempfile
import time

ROOT = pathlib.Path(__file__).resolve().parents[1]
EC = pathlib.Path(os.environ.get("EC", ROOT / "target/debug/ec"))
CC = os.environ.get("EC_CC") or os.environ.get("CC") or "cc"

BLOCK = "x" * 1024
PROGRAMS = {
    "create-free-100000": r'''@lang en;
#include<string.eh>
function main() {
    define long total = 0;
    loop (from 0 to 99999) {
        define DynamicString value = StringCreate();
        total = total + StringLength(value);
        StringFree(PointerAddress(value));
    }
    display total;
    return 0;
}
''',
    "append-10000": r'''@lang en;
#include<string.eh>
function main() {
    define DynamicString value = StringCreate();
    loop (from 0 to 9999) {
        if (not StringAppend(PointerAddress(value), "x")) { return 1; }
    }
    display StringLength(value);
    StringFree(PointerAddress(value));
    return 0;
}
''',
    "append-100000": r'''@lang en;
#include<string.eh>
function main() {
    define DynamicString value = StringCreate();
    loop (from 0 to 99999) {
        if (not StringAppend(PointerAddress(value), "x")) { return 1; }
    }
    display StringLength(value);
    StringFree(PointerAddress(value));
    return 0;
}
''',
    "megabyte-1024x1024": r'''@lang en;
#include<string.eh>
function main() {
    define DynamicString value = StringCreate();
    define string block = "''' + BLOCK + r'''";
    loop (from 0 to 1023) {
        if (not StringAppend(PointerAddress(value), block)) { return 1; }
    }
    display StringLength(value);
    StringFree(PointerAddress(value));
    return 0;
}
''',
    "reserved-append-100000": r'''@lang en;
#include<string.eh>
function main() {
    define DynamicString value = StringCreate();
    if (not StringReserve(PointerAddress(value), 100000)) { return 1; }
    loop (from 0 to 99999) {
        if (not StringAppend(PointerAddress(value), "x")) { return 1; }
    }
    display StringLength(value);
    StringFree(PointerAddress(value));
    return 0;
}
''',
    "append100k-compare10k": r'''@lang en;
#include<string.eh>
function main() {
    define DynamicString value = StringCreate();
    define DynamicString left = StringCreate();
    define DynamicString right = StringCreate();
    define long total = 0;
    loop (from 0 to 99999) {
        if (not StringAppend(PointerAddress(value), "x")) { return 1; }
    }
    if (not StringAppend(PointerAddress(left), "Bonjour")) { return 2; }
    if (not StringAppend(PointerAddress(right), "Bonjourx")) { return 3; }
    loop (from 0 to 9999) {
        total = total + StringCompare(left, right);
    }
    display StringLength(value);
    display total;
    StringFree(PointerAddress(value));
    StringFree(PointerAddress(left));
    StringFree(PointerAddress(right));
    return 0;
}
''',
    "compare-10000": r'''@lang en;
#include<string.eh>
function main() {
    define DynamicString left = StringCreate();
    define DynamicString right = StringCreate();
    define long total = 0;
    if (not StringAppend(PointerAddress(left), "Bonjour")) { return 1; }
    if (not StringAppend(PointerAddress(right), "Bonjourx")) { return 2; }
    loop (from 0 to 9999) {
        total = total + StringCompare(left, right);
    }
    display total;
    StringFree(PointerAddress(left));
    StringFree(PointerAddress(right));
    return 0;
}
''',
}


def run(command, cwd):
    return subprocess.run(command, cwd=cwd, check=True, stdout=subprocess.PIPE,
                          stderr=subprocess.PIPE, text=True)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--repeat", type=int, default=5)
    parser.add_argument("--only", choices=sorted(PROGRAMS))
    args = parser.parse_args()
    if not EC.is_file():
        raise SystemExit(f"missing compiler: {EC}")
    for name, source in PROGRAMS.items():
        if args.only and args.only != name:
            continue
        with tempfile.TemporaryDirectory(prefix=f"ec-string-bench-{name}-") as directory:
            work = pathlib.Path(directory)
            source_path = work / "main.e"
            c_path = work / "main.c"
            program = work / ("main.exe" if os.name == "nt" else "main")
            source_path.write_text(source, encoding="utf-8")
            run([str(EC), "translate", str(source_path), "--to", "c", "-o", str(c_path)], ROOT)
            run([CC, "-std=c17", "-O2", "-o", str(program), str(c_path)], work)
            times = []
            for _ in range(args.repeat):
                start = time.perf_counter()
                run([str(program)], work)
                times.append((time.perf_counter() - start) * 1000.0)
            print(f"{name}: median={statistics.median(times):.2f} ms "
                  f"min={min(times):.2f} max={max(times):.2f} "
                  f"generatedC={c_path.stat().st_size} executable={program.stat().st_size}")
    print("string benchmark complete")


if __name__ == "__main__":
    main()
