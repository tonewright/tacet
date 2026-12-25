# SPDX-FileCopyrightText: 2026 stringwright
# SPDX-License-Identifier: GPL-3.0-or-later
"""Measure production Rust line coverage with the toolchain's LLVM tools."""
import json
import os
import re
from pathlib import Path
import shutil
import subprocess
import tempfile

FLOOR = 93


def output(*args):
    return subprocess.check_output(args, text=True).strip()


root = Path(__file__).resolve().parents[1]
os.chdir(root)
host = next(line.split()[1] for line in output("rustc", "-vV").splitlines() if line.startswith("host:"))
bindir = Path(output("rustc", "--print", "sysroot")) / "lib/rustlib" / host / "bin"


def llvm(name):
    exe = shutil.which(name, path=str(bindir)) or shutil.which(name)
    if not exe:
        raise SystemExit("Install LLVM tools with rustup component add llvm-tools-preview")
    return exe


target = root / "target/coverage"
target.mkdir(parents=True, exist_ok=True)
os.environ.update(CARGO_TARGET_DIR=str(target), RUSTFLAGS="-C instrument-coverage")
with tempfile.TemporaryDirectory(dir=target) as run:
    os.environ["LLVM_PROFILE_FILE"] = str(Path(run) / "%p-%m.profraw")
    log = output("cargo", "test", "--locked", "--workspace", "--all-features", "--lib", "--tests", "--message-format=json")
    objects = []
    for line in log.splitlines():
        if line.startswith("{"):
            item = json.loads(line)
            if item["reason"] == "compiler-artifact" and item["profile"]["test"] and item["executable"]:
                if objects:
                    objects.append("-object")
                objects.append(item["executable"])
    profile = target / "tests.profdata"
    subprocess.run([llvm("llvm-profdata"), "merge", "-sparse", *Path(run).glob("*.profraw"),
                    "-o", profile], check=True)

files = sorted(p for p in (root / "crates").glob("*/src/**/*.rs") if not p.name.endswith("tests.rs"))
args = [*objects, "-instr-profile=" + str(profile), *files]
print(output(llvm("llvm-cov"), "report", *args))
report = json.loads(output(llvm("llvm-cov"), "export", "-summary-only", *args))["data"][0]
(target / "summary.json").write_text(json.dumps(report, indent=2), encoding="utf-8")
total = report["totals"]["lines"]["percent"]
if total < FLOOR:
    raise SystemExit(f"Line coverage {total:.2f}% is below {FLOOR}%")

lcov = output(llvm("llvm-cov"), "export", "-format=lcov", *args)
(target / "lines.lcov").write_text(lcov + "\n", encoding="utf-8")
if base := os.getenv("COVERAGE_BASE"):
    changed = {}
    for path in files:
        diff = output("git", "diff", "--no-color", "--unified=0", base, "--", path)
        ranges = re.findall(r"^@@ .*? \+(\d+)(?:,(\d+))? @@", diff, re.M)
        changed[path] = {i for start, count in ranges
                              for i in range(int(start), int(start) + int(count or 1))}
    hits = {}
    for line in lcov.splitlines():
        if line.startswith("SF:"):
            filename = Path(line[3:])
        elif line.startswith("DA:"):
            number, count = map(int, line[3:].split(",")[:2])
            if number in changed.get(filename, ()):
                hits[f"{filename.relative_to(root).as_posix()}:{number}"] = count
    uncovered = sorted(key for key, count in hits.items() if not count)
    result = {"covered": len(hits) - len(uncovered), "lines": len(hits), "uncovered": uncovered}
    (target / "changed.json").write_text(json.dumps(result, indent=2), encoding="utf-8")
    print(f"Changed executable lines covered: {result['covered']}/{len(hits)}")
    if len(hits) >= 20 and result["covered"] < 0.80 * len(hits):
        raise SystemExit("Changed-line coverage is below 80%")
