# SPDX-FileCopyrightText: 2026 stringwright
# SPDX-License-Identifier: GPL-3.0-or-later

"""Time this working tree beside an older commit, both built into one program."""
import argparse
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile

BASELINE = "764c544efc4351ff5cc1d0b185f3debdc78d0bd2"

root = Path(__file__).resolve().parents[1]
args = argparse.ArgumentParser(description=__doc__)
args.add_argument("--baseline", default=BASELINE, help="the older commit")
args.add_argument("--runs", type=int, default=1)
args = args.parse_args()


def git(*command):
    return subprocess.check_output(["git", *command], cwd=root)


target = root / "target/history"
target.mkdir(parents=True, exist_ok=True)
with tempfile.TemporaryDirectory(dir=target) as scratch:
    work = Path(scratch)
    old = work / "old"
    for path in git("ls-tree", "-r", "--name-only", args.baseline, "crates", "Cargo.toml").decode().splitlines():
        if "/benches/" in path or "/tests/" in path:
            continue
        dest = old / path
        dest.parent.mkdir(parents=True, exist_ok=True)
        dest.write_bytes(git("show", f"{args.baseline}:{path}"))
    # One lockfile cannot hold two local packages of one name and version.
    manifest = old / "Cargo.toml"
    manifest.write_text(re.sub(r'(?m)^version = ".*"$', 'version = "0.0.0"', manifest.read_text(encoding="utf-8")), encoding="utf-8")
    project = work / "compare"
    for side in ["new", "old"]:
        (project / "src" / side).mkdir(parents=True)
        shutil.copy(root / "crates/tacet/benches/work/mod.rs", project / "src" / side / "work.rs")
    shutil.copy(root / "Cargo.lock", project)
    shutil.copy(root / "tools/history.rs", project / "src/main.rs")
    (project / "Cargo.toml").write_text("""
[workspace]
[package]
name = "history"
version = "0.0.0"
edition = "2021"
publish = false
[dependencies]
tacet = { path = "../../../../crates/tacet" }
oldtacet = { package = "tacet", path = "../old/crates/tacet" }
""", encoding="utf-8")
    subprocess.run(["cargo", "build", "--release", "--target-dir", str(target)], cwd=project, check=True)
    for run in range(1, args.runs + 1):
        print(f"run {run} beside {args.baseline}", flush=True)
        command = [str(target / "release" / "history")]
        if taskset := shutil.which("taskset"):
            command = [taskset, "-c", "0-7", *command]
        subprocess.run(command, check=True, **({"creationflags": subprocess.HIGH_PRIORITY_CLASS} if os.name == "nt" else {}))
