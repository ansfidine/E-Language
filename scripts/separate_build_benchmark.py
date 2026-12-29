#!/usr/bin/env python3
"""DO025.1 clean-build benchmark: single-unit vs selected separate backend.

Generates equivalent projects with 1, 10, 50 and 100 modules, validates the
program output, and reports median/min/max over five measured runs per profile.
No cache reuse is involved.
"""

from __future__ import annotations

import os
import pathlib
import shutil
import statistics
import subprocess
import tempfile
import time

ROOT = pathlib.Path(__file__).resolve().parents[1]
EC = ROOT / "target" / "debug" / "ec"
RUNS = 5
COUNTS = [1, 10, 50, 100]


def project(directory: pathlib.Path, count: int) -> None:
    includes = []
    for index in range(1, count + 1):
        (directory / f"m{index}.eh").write_text(
            f"@lang en;\nfunction integer f{index}(integer value);\n"
        )
        (directory / f"m{index}.e").write_text(
            f'@lang en;\n#include "m{index}.eh"\n'
            f"function integer f{index}(integer value) {{ return value + {index}; }}\n"
        )
        includes.append(f'#include "m{index}.eh"')
    calls = " + ".join(f"f{index}(0)" for index in range(1, count + 1))
    (directory / "main.e").write_text(
        "@lang en;\n" + "\n".join(includes) + f"\nfunction main() {{ display {calls}; return 0; }}\n"
    )


def run(ec: pathlib.Path, directory: pathlib.Path, count: int, separate: bool, release: bool, run: int) -> float:
    output = directory / f"p-{count}-{int(separate)}-{int(release)}-{run}"
    env = dict(os.environ)
    env.pop("EC_SEPARATE_COMPILATION", None)
    if separate:
        env["EC_SEPARATE_COMPILATION"] = "1"
    command = [str(ec), "build", "main.e", "-o", str(output)]
    if release:
        command.append("--release")
    start = time.perf_counter()
    result = subprocess.run(command, cwd=directory, env=env, capture_output=True, text=True)
    elapsed = time.perf_counter() - start
    if result.returncode != 0:
        raise SystemExit(f"build failed ({count}, separate={separate}, release={release}):\n{result.stderr}")
    program = subprocess.run([str(output)], capture_output=True, text=True)
    if program.returncode != 0 or program.stdout.strip() != str(sum(range(1, count + 1))):
        raise SystemExit(f"output mismatch ({count}, separate={separate}): {program.stdout!r}")
    return elapsed


def main() -> None:
    if not EC.is_file():
        raise SystemExit("build target/debug/ec first")
    print("modules\tprofile\tbackend\truns\tmedian_s\tmin_s\tmax_s\tstdev_s")
    for count in COUNTS:
        with tempfile.TemporaryDirectory(prefix=f"do025-build-{count}-") as directory:
            directory = pathlib.Path(directory)
            project(directory, count)
            for release, profile in [(False, "debug"), (True, "release")]:
                for separate, backend in [(False, "single"), (True, "separate")]:
                    # Warm-up excluded from measurements.
                    run(EC, directory, count, separate, release, 0)
                    times = [run(EC, directory, count, separate, release, index + 1) for index in range(RUNS)]
                    stdev = statistics.stdev(times) if len(times) > 1 else 0.0
                    print(
                        f"{count}\t{profile}\t{backend}\t{RUNS}\t"
                        f"{statistics.median(times):.4f}\t{min(times):.4f}\t{max(times):.4f}\t{stdev:.4f}"
                    )


if __name__ == "__main__":
    main()
