#!/usr/bin/env python3
"""Times the same programs in Isimud and in other languages, and checks that all agree.

    benchmarks/run.py                      every benchmark, five runs each
    benchmarks/run.py sort maps            only some
    benchmarks/run.py --save out.json      also keeps the numbers
    benchmarks/run.py --against out.json   and compares them with these
    benchmarks/run.py --check              fails if Isimud got much slower, or its programs larger

Isimud compiles with `--release` unless there is a `--debug`.

The time is the median, and next to it is how much slower the slowest run was. Python runs at most three times.
Languages that are not installed are left out, and the output says so.
"""

import argparse
import json
import os
import platform
import shutil
import statistics
import subprocess
import sys
import tempfile
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent


def compilers(isimud, options):
    """What turns each file into a program. `None` runs it as it is."""
    return {
        "high.imud": ("Isimud high", [isimud, "build", *options, "{source}", "-o", "{program}"]),
        "low.imud": ("Isimud low", [isimud, "build", *options, "{source}", "-o", "{program}"]),
        "c.c": ("C -O2", ["clang", "-O2", "{source}", "-o", "{program}", "-lm"]),
        "cpp.cpp": ("C++ -O2", ["clang++", "-std=c++20", "-O2", "{source}", "-o", "{program}"]),
        "rust.rs": ("Rust -O", ["rustc", "--edition=2021", "-O", "{source}", "-o", "{program}"]),
        # With the checks of overflow that Isimud always has.
        "rust.rs checked": (
            "Rust +check",
            ["rustc", "--edition=2021", "-O", "-Coverflow-checks=on", "{source}", "-o", "{program}"],
        ),
        "go.go": ("Go", ["go", "build", "-o", "{program}", "{source}"]),
        "python.py": ("Python", None),
    }


def measure(command, folder):
    """Seconds, processor seconds and the most memory in KiB of one run, and what it printed."""
    numbers = Path(folder) / "numbers"
    out = subprocess.run([str(Path(folder) / "measure"), str(numbers), *command], stdout=subprocess.PIPE, cwd=folder)
    if out.returncode:
        sys.exit(f"{command} ended with {out.returncode}")
    seconds, processor, memory = numbers.read_text().split()
    return float(seconds), float(processor), int(memory), out.stdout.decode()


def version(command):
    try:
        out = subprocess.run(command, capture_output=True, text=True, check=True).stdout
        return out.splitlines()[0]
    except (OSError, subprocess.CalledProcessError, IndexError):
        return "not installed"


def processor():
    try:
        for line in Path("/proc/cpuinfo").read_text().splitlines():
            if line.startswith("model name"):
                return line.split(":", 1)[1].strip()
    except OSError:
        pass
    return platform.processor()


def check(results, limits):
    """Fails if a program takes too long next to the one in Rust, on this same machine."""
    problems = []
    for key, most in limits["times_of_rust"].items():
        rust = f"{key.split('/')[0]}/rust.rs"
        if key in results and rust in results:
            ratio = results[key]["fastest"] / results[rust]["fastest"]
            print(f"{key:18} {ratio:5.2f} times the one in Rust, at most {most}")
            if ratio > most:
                problems.append(f"{key} takes {ratio:.2f} times as long as Rust, more than {most}")
    for key, found in results.items():
        if key.endswith(".imud") and found["size"] > limits["bytes"]:
            problems.append(f"{key} has {found['size']} bytes, more than {limits['bytes']}")
    if problems:
        sys.exit("\n".join(problems))


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawTextHelpFormatter)
    parser.add_argument("names", nargs="*")
    parser.add_argument("--runs", type=int, default=5)
    parser.add_argument("--isimud", default=str(ROOT / "target/release/isimud"))
    parser.add_argument("--debug", action="store_true", help="compile Isimud without `--release`")
    parser.add_argument("--check", action="store_true", help="compare with `limits.json`")
    parser.add_argument("--only-isimud", action="store_true")
    parser.add_argument("--save", type=Path)
    parser.add_argument("--against", type=Path)
    given = parser.parse_args()

    options = [] if given.debug else ["--release"]
    limits = json.loads((HERE / "limits.json").read_text())
    before = json.loads(given.against.read_text())["results"] if given.against else {}
    names = given.names or sorted(p.name for p in HERE.iterdir() if p.is_dir() and list(p.glob("*.imud")))
    machine = {
        "processor": processor(),
        "cores": os.cpu_count(),
        "system": f"{platform.system()} {platform.release()}",
        "isimud": f"{version([given.imud, '--version'])} {' '.join(options)}".strip(),
        "clang": version(["clang", "--version"]),
        "rustc": version(["rustc", "--version"]),
        "go": version(["go", "version"]),
        "python": version(["python3", "--version"]),
    }
    for key, value in machine.items():
        print(f"{key:10} {value}")
    results = {}
    (ROOT / "build").mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(dir=ROOT / "build") as folder:
        subprocess.run(["clang", "-O2", str(HERE / "measure.c"), "-o", f"{folder}/measure"], check=True)
        for name in names:
            print(f"\n{name:14}{'time':>10}{'slowest':>9}{'processor':>11}{'memory':>11}{'compile':>10}{'size':>10}")
            answers = {}
            for file, (language, compiler) in compilers(given.imud, options).items():
                source = HERE / name / file.split()[0]
                if not source.exists() or (given.only_isimud and not file.endswith(".imud")):
                    continue
                if given.check and not file.endswith((".imud", ".rs")):
                    continue
                program = Path(folder) / f"{name}-{file.replace('.', '-').replace(' ', '-')}"
                command, compiling, size = [str(program)], None, None
                if compiler is None:
                    command = ["python3", str(source)]
                else:
                    if not shutil.which(compiler[0]):
                        print(f"  {language:12} not installed")
                        continue
                    line = [part.format(source=source, program=program) for part in compiler]
                    start = time.perf_counter()
                    subprocess.run(line, check=True, cwd=folder, capture_output=True)
                    compiling = time.perf_counter() - start
                    size = program.stat().st_size
                count = given.runs if compiler else min(given.runs, 3)
                runs = [measure(command, folder) for _ in range(count)]
                answers[language] = runs[0][3]
                found = {
                    "seconds": statistics.median(run[0] for run in runs),
                    "fastest": min(run[0] for run in runs),
                    "slowest": max(run[0] for run in runs),
                    "deviation": statistics.pstdev(run[0] for run in runs),
                    "processor": statistics.median(run[1] for run in runs),
                    "memory": max(run[2] for run in runs),
                    "compile": compiling,
                    "size": size,
                }
                key = f"{name}/{file}"
                results[key] = found
                line = f"  {language:12}{found['seconds'] * 1000:7.0f} ms"
                line += f"{found['slowest'] / found['seconds'] * 100 - 100:+8.0f}%{found['processor'] * 1000:8.0f} ms"
                line += f"{found['memory'] / 1024:7.1f} MB"
                if compiling is not None:
                    line += f"{compiling * 1000:7.0f} ms{size / 1024:7.0f} KB"
                if key in before:
                    line += f"   {found['seconds'] / before[key]['seconds']:.2f}x the time before"
                print(line, flush=True)
            if len(set(answers.values())) > 1:
                sys.exit(f"{name}: the programs do not agree: {answers}")
    if given.check:
        check(results, limits)
    if given.save:
        given.save.write_text(json.dumps({"machine": machine, "results": results}, indent=2) + "\n")


if __name__ == "__main__":
    main()
