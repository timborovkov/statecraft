"""Run repository checks with Python 3.11+ and the pinned Rust toolchain."""

import argparse
import csv
import os
from pathlib import Path
import re
import subprocess
import sys
from urllib.parse import unquote, urlsplit

from country_check import check_countries
from parallel_recovery import Result, is_recovery, run_recovery_batch
from unused_check import check_unused

ROOT = Path(__file__).resolve().parents[1]


def read_register(name, columns):
    with (ROOT / "docs" / name).open(encoding="utf-8", newline="") as handle:
        reader = csv.DictReader(handle)
        if reader.fieldnames != columns:
            raise ValueError(f"{name}: unexpected columns")
        rows = list(reader)
    if not rows or any(None in row or any(value is None for value in row.values()) for row in rows):
        raise ValueError(f"{name}: empty register or inconsistent columns")
    identifiers = [row[columns[0]] for row in rows]
    if not all(identifiers) or len(identifiers) != len(set(identifiers)):
        raise ValueError(f"{name}: missing or duplicate IDs")
    return rows


def check_documents():
    requirements = read_register(
        "implementation-register.csv",
        ["requirement_id", "priority", "subsystem", "requirement", "status"],
    )
    sources = read_register(
        "source-register.csv",
        ["source_id", "title", "product", "edition", "url", "evidence_kind", "coverage_status", "notes"],
    )
    spec = (ROOT / "docs/implementation-order.md").read_text(encoding="utf-8")
    expected = []
    priorities = []
    for section in re.split(r"^## ", spec, flags=re.MULTILINE):
        heading = re.match(r"Priority (\d+) — (.+)\n", section)
        if not heading:
            continue
        priority, subsystem = heading.groups()
        priorities.append(int(priority))
        for number, requirement in enumerate(re.findall(r"^- (.+)$", section, re.MULTILINE), 1):
            expected.append((f"P{int(priority):02}-{number:02}", str(int(priority)), subsystem, requirement))
    actual = [tuple(row[key] for key in ["requirement_id", "priority", "subsystem", "requirement"]) for row in requirements]
    if expected != actual:
        raise ValueError("Markdown requirements and CSV IDs, order or text differ")
    if priorities != list(range(1, len(priorities) + 1)):
        raise ValueError("Priority headings must be sequential")
    summary = f"{len(requirements)} proposed requirements across {len(priorities)} ordered systems"
    for name in ["README.md", "docs/implementation-order.md"]:
        if summary not in (ROOT / name).read_text(encoding="utf-8"):
            raise ValueError(f"{name}: requirement summary is out of date")
    if f"records {len(sources)} references" not in spec:
        raise ValueError("Implementation order: source count is out of date")

    paths = subprocess.check_output(
        ["git", "ls-files", "--cached", "--others", "--exclude-standard", "-z", "--", "*.md"],
        cwd=ROOT,
    ).decode().split("\0")
    for name in filter(None, paths):
        path = ROOT / name
        for target in re.findall(r"\[[^\]]*\]\(([^\s)]+)\)", path.read_text(encoding="utf-8")):
            url = urlsplit(target)
            if not url.scheme and not url.netloc and url.path:
                if not (path.parent / unquote(url.path)).exists():
                    raise ValueError(f"{name}: broken local link {target}")
    print(f"Documents OK: {len(requirements)} requirements, {len(priorities)} systems, {len(sources)} sources.", flush=True)


def check_test_lists():
    """Every file in tests/ must be a module of exactly one of the two test programs."""
    folder = ROOT / "crates/sim-core/tests"
    programs = ["foundation", "strategy"]
    listed = []
    for program in programs:
        listed += re.findall(r"^mod (\w+);$", (folder / f"{program}.rs").read_text(encoding="utf-8"), re.MULTILINE)
    present = [path.stem for path in folder.glob("*.rs") if path.stem not in programs]
    if sorted(listed) != sorted(present):
        wrong = ", ".join(sorted(set(listed) ^ set(present))) or "a file listed twice"
        raise ValueError(f"crates/sim-core/tests: list every file once in foundation.rs or strategy.rs ({wrong})")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    scope = parser.add_mutually_exclusive_group()
    scope.add_argument("--docs-only", action="store_true", help="skip Rust checks")
    scope.add_argument("--quick", action="store_true", help="skip release builds and long replay/recovery checks")
    parser.add_argument("--skip-tests", action="store_true", help="leave out the Rust tests, which CI runs in parallel jobs")
    parser.add_argument("--recovery-workers", type=int, choices=range(1, 5), default=4, help="parallel independent replay commands (1..4; default 4)")
    args = parser.parse_args()
    if hasattr(sys.stdout, "reconfigure"):
        sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    check_documents()
    check_test_lists()
    check_countries()
    check_unused()
    commands = [["git", "diff", "--check"]]
    if not args.docs_only:
        commands += [
            [sys.executable, "scripts/test_parallel_recovery.py"],
            [sys.executable, "scripts/test_native_launch.py"],
            [sys.executable, "scripts/test_simulation_tests.py"],
            [sys.executable, "scripts/test_country_check.py"],
            [sys.executable, "scripts/test_unused_check.py"],
            [sys.executable, "scripts/test_hydrology.py"],
            [sys.executable, "scripts/test_map_atlas.py"],
            [sys.executable, "scripts/test_administrative_geometry.py"],
            [sys.executable, "scripts/build_movements_data.py", "--check"],
            [sys.executable, "scripts/build_constitution_data.py", "--check"],
            [sys.executable, "scripts/build_economy_tables.py", "--check"],
            [sys.executable, "scripts/build_sounds.py", "--validate"],
            [sys.executable, "scripts/import_country_geometry.py", "--validate"],
            [sys.executable, "scripts/import_hydrology.py", "--validate"],
            [sys.executable, "scripts/build_cities.py", "--validate"],
            [sys.executable, "scripts/import_administrative_geometry.py", "--validate"],
            ["cargo", "fmt", "--all", "--", "--check"],
            ["cargo", "clippy", "--workspace", "--all-targets", "--locked", "--", "-D", "warnings"],
            ["cargo", "test", "--workspace", "--locked"],
            ["cargo", "doc", "--workspace", "--no-deps", "--locked"],
            ["cargo", "build", "--workspace", "--release", "--locked"],
            ["cargo", "run", "-p", "headless", "--release", "--locked", "--", "--verify"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--country", "KEN"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--country", "BRA"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--country", "FJI"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--contested-transition", "--content", "data/synthetic-constitution-test.json"],
        ]
    env = dict(os.environ, RUSTDOCFLAGS="-D warnings")
    if args.quick:
        commands = [command for command in commands if "--release" not in command]

    if args.skip_tests:
        commands = [command for command in commands if command[:2] != ["cargo", "test"]]

    independent = []
    for command in commands:
        if is_recovery(command):
            independent.append(command)
        else:
            if independent:
                raise ValueError("Recovery examples must follow all dependent validation commands")
            print(f"+ {' '.join(command)}", flush=True)
            subprocess.run(command, cwd=ROOT, env=env, check=True)

    def execute(command):
        result = subprocess.run(command, cwd=ROOT, env=env, stdout=subprocess.PIPE,
                                stderr=subprocess.STDOUT, encoding="utf-8", errors="replace", check=False)
        return Result(tuple(command), result.returncode, result.stdout)

    def emit(result):
        print(f"+ {' '.join(result.command)}", flush=True)
        print(result.output, end="" if result.output.endswith("\n") else "\n", flush=True)

    if independent:
        print(f"Checking {len(independent)} independent recovery commands with {args.recovery_workers} workers; all command/output blocks are retained in input order.", flush=True)
        run_recovery_batch(independent, args.recovery_workers, execute, emit)


if __name__ == "__main__":
    try:
        main()
    except (ValueError, OSError, subprocess.CalledProcessError) as error:
        print(f"Validation failed: {error}", file=sys.stderr)
        sys.exit(1)
