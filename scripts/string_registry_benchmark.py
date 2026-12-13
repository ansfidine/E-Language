#!/usr/bin/env python3
"""Measure the linear dynamic-string registry at several active-resource sizes."""

import os
import pathlib
import subprocess
import tempfile

ROOT = pathlib.Path(__file__).resolve().parents[1]
EC = pathlib.Path(os.environ.get("EC", ROOT / "target/debug/ec"))
CC = os.environ.get("EC_CC") or os.environ.get("CC") or "cc"

def run(command, cwd):
    return subprocess.run(command, cwd=cwd, check=True, stdout=subprocess.PIPE,
                          stderr=subprocess.PIPE, text=True)

def main():
    with tempfile.TemporaryDirectory(prefix="ec-string-registry-bench-") as directory:
        work = pathlib.Path(directory)
        source = work / "program.e"
        generated = work / "program.c"
        source.write_text("@lang en;\n#include<string.eh>\nfunction main() { return 0; }\n")
        run([str(EC), "translate", str(source), "--to", "c", "-o", str(generated)], ROOT)
        harness = work / "harness.c"
        harness.write_text((ROOT / "tests/research/string_registry_benchmark.c").read_text())
        for mode, flags in [
            ("debug", ["-O0", "-g", "-DEC_DEBUG=1"]),
            ("release", ["-O2"]),
        ]:
            executable = work / f"bench-{mode}"
            run([CC, "-std=c17", "-I", str(work), *flags, "-o", str(executable),
                 str(harness)], work)
            for count in [1, 10, 100, 1000, 10000]:
                output = run([str(executable), str(count)], work).stdout.strip()
                print(f"{mode} {output}")
    print("string registry benchmark complete")

if __name__ == "__main__":
    main()
