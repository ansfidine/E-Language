#!/usr/bin/env python3
"""DO020 file-resource microbenchmarks.

Translates fixed workloads once, compiles the generated C with the native
compiler, then measures executable wall time. Filesystem variability is kept
separate from compiler timing by excluding translation/compilation from the
reported runtime.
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

PROGRAMS = {
    "beginner-write-1000": r'''@lang en;
#include<file.eh>
function main() {
    loop (from 0 to 999) {
        if (not write("bench-beginner.txt", "x")) { return 1; }
    }
    return 0;
}
''',
    "open-close-1000": r'''@lang en;
#include<file.eh>
function main() {
    define long bytes = 0;
    loop (from 0 to 999) {
        define File file = FileInit();
        if (FileOpen(PointerAddress(file), "bench-small.txt", WriteMode) != FileSuccess) { return 1; }
        if (FileWrite(PointerAddress(file), "x", PointerAddress(bytes)) != FileSuccess) { return 2; }
        if (FileClose(PointerAddress(file)) != FileSuccess) { return 3; }
    }
    return 0;
}
''',
    "write-10000": r'''@lang en;
#include<file.eh>
function main() {
    define File file = FileInit();
    define long bytes = 0;
    if (FileOpen(PointerAddress(file), "bench-writes.txt", WriteMode) != FileSuccess) { return 1; }
    loop (from 0 to 9999) {
        if (FileWrite(PointerAddress(file), "x", PointerAddress(bytes)) != FileSuccess) { return 2; }
    }
    if (FileClose(PointerAddress(file)) != FileSuccess) { return 3; }
    return 0;
}
''',
    "megabyte-1024x1024": r'''@lang en;
#include<file.eh>
function main() {
    define File file = FileInit();
    define long bytes = 0;
    define string block = "''' + "x" * 1024 + r'''";
    if (FileOpen(PointerAddress(file), "bench-megabyte.txt", WriteMode) != FileSuccess) { return 1; }
    loop (from 0 to 1023) {
        if (FileWrite(PointerAddress(file), block, PointerAddress(bytes)) != FileSuccess) { return 2; }
    }
    if (FileClose(PointerAddress(file)) != FileSuccess) { return 3; }
    return 0;
}
''',
    "queries-10000": r'''@lang en;
#include<file.eh>
function main() {
    define File file = FileInit();
    define long size = 0;
    define boolean exists = false;
    if (FileOpen(PointerAddress(file), "bench-queries.txt", WriteMode) != FileSuccess) { return 1; }
    if (FileClose(PointerAddress(file)) != FileSuccess) { return 2; }
    loop (from 0 to 9999) {
        if (FileExists("bench-queries.txt", PointerAddress(exists)) != FileSuccess) { return 3; }
        if (FileOpen(PointerAddress(file), "bench-queries.txt", ReadMode) != FileSuccess) { return 4; }
        if (FileSize(PointerAddress(file), PointerAddress(size)) != FileSuccess) { return 5; }
        if (FileClose(PointerAddress(file)) != FileSuccess) { return 6; }
    }
    return 0;
}
''',
}


def run(command, cwd, capture=False):
    return subprocess.run(
        command,
        cwd=cwd,
        check=True,
        stdout=subprocess.PIPE if capture else None,
        stderr=subprocess.PIPE if capture else None,
        text=True,
    )


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--repeat", type=int, default=3)
    parser.add_argument("--only", choices=sorted(PROGRAMS))
    args = parser.parse_args()
    if not EC.is_file():
        raise SystemExit(f"missing compiler: {EC}")
    results = []
    for name, source in PROGRAMS.items():
        if args.only and args.only != name:
            continue
        with tempfile.TemporaryDirectory(prefix=f"ec-file-bench-{name}-") as directory:
            work = pathlib.Path(directory)
            source_path = work / "main.e"
            c_path = work / "main.c"
            program = work / ("main.exe" if os.name == "nt" else "main")
            source_path.write_text(source, encoding="utf-8")
            run([str(EC), "translate", str(source_path), "--to", "c", "-o", str(c_path)], ROOT)
            compile_command = [CC, "-std=c17", "-O2", "-o", str(program), str(c_path)]
            run(compile_command, work)
            times = []
            for _ in range(args.repeat):
                start = time.perf_counter()
                run([str(program)], work, capture=True)
                times.append((time.perf_counter() - start) * 1000.0)
            results.append(
                (
                    name,
                    statistics.median(times),
                    min(times),
                    max(times),
                    c_path.stat().st_size,
                    program.stat().st_size,
                )
            )
            print(
                f"{name}: median={results[-1][1]:.2f} ms "
                f"min={results[-1][2]:.2f} max={results[-1][3]:.2f} "
                f"generatedC={results[-1][4]} bytes executable={results[-1][5]} bytes"
            )
    print("file-resource benchmark complete")


if __name__ == "__main__":
    main()
