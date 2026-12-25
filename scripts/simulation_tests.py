"""Build the long simulation test programs once, then run them in equal parts on several machines.

`build FOLDER` compiles the test programs and copies them to FOLDER.
`run FOLDER 2/4` runs the second of four parts. Every test is in exactly one part.
`learn LOG...` updates simulation_test_seconds.json from the output of all parts.

The parts are balanced by the seconds in that file, which lists the tests of five seconds
or more. It only has to be roughly right: a missing or outdated entry makes the parts less
even, never skips a test.
"""
import argparse
from concurrent.futures import ThreadPoolExecutor
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import time

ROOT = Path(__file__).resolve().parents[1]
PROGRAMS = ["foundation", "strategy"]
SECONDS = Path(__file__).with_name("simulation_test_seconds.json")
LONG = 5
SHORT_TEST = 0.5  # What the unlisted tests take on average.
BATCH = 25


def split(tests, seconds, parts):
    """Deal (program, name) pairs into parts: the longest first, each to the emptiest part."""
    dealt = [[] for _ in range(parts)]
    load = [0.0] * parts
    for test in sorted(tests, key=lambda test: (-seconds.get(test[1], SHORT_TEST), test)):
        emptiest = load.index(min(load))
        dealt[emptiest].append(test)
        load[emptiest] += seconds.get(test[1], SHORT_TEST)
    return dealt


def jobs_of(tests, seconds):
    """Every long test alone, the longest first so that none is left for last, then batches."""
    jobs = [(program, [name]) for program, name in tests if name in seconds]
    for program in PROGRAMS:
        short = [name for owner, name in tests if owner == program and name not in seconds]
        jobs += [(program, short[start:start + BATCH]) for start in range(0, len(short), BATCH)]
    return jobs


def parse_part(text):
    part, parts = (int(number) for number in text.split("/"))
    if not 1 <= part <= parts:
        raise argparse.ArgumentTypeError(f"{text}: expected 1/4, 2/4 and so on")
    return part, parts


def build(folder):
    command = ["cargo", "test", "-p", "sim-tests", "--locked", "--no-run", "--message-format=json-render-diagnostics"]
    for program in PROGRAMS:
        command += ["--test", program]
    output = subprocess.run(command, cwd=ROOT, stdout=subprocess.PIPE, encoding="utf-8", check=True).stdout
    built = {}
    for line in output.splitlines():
        message = json.loads(line)
        if message.get("executable") and message["target"]["name"] in PROGRAMS:
            built[message["target"]["name"]] = message["executable"]
    if sorted(built) != PROGRAMS:
        raise ValueError(f"expected test programs {PROGRAMS}, built {sorted(built)}")
    folder.mkdir(parents=True, exist_ok=True)
    for program, path in built.items():
        shutil.copy2(path, folder / program)


def run(folder, part, parts):
    paths = {program: (folder / program).resolve() for program in PROGRAMS}
    crate = ROOT / "crates/sim-core"
    tests = []
    for program, path in paths.items():
        path.chmod(0o755)
        listing = subprocess.run([path, "--list", "--format", "terse"], cwd=crate,
                                 stdout=subprocess.PIPE, encoding="utf-8", check=True).stdout
        names = [line.removesuffix(": test") for line in listing.splitlines() if line.endswith(": test")]
        if not names:
            raise ValueError(f"{program}: no tests found")
        tests += [(program, name) for name in names]
    seconds = json.loads(SECONDS.read_text(encoding="utf-8"))
    chosen = split(tests, seconds, parts)[part - 1]
    print(f"{len(chosen)} of {len(tests)} tests in part {part} of {parts}", flush=True)

    def execute(job):
        program, names = job
        lines, ran = [], 0
        last = time.monotonic()
        # One thread, so the time between two results is the time of a test.
        with subprocess.Popen([paths[program], "--test-threads=1", "--exact", *names], cwd=crate,
                              stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                              encoding="utf-8", errors="replace") as process:
            for line in process.stdout:
                line = line.rstrip("\n")
                if re.match(r"test \S+ .*\.\.\. ", line):
                    now = time.monotonic()
                    line += f" [{now - last:.1f} s]"
                    last, ran = now, ran + 1
                if line and not re.match(r"running \d+ tests?$|test result: ok", line):
                    lines.append(line)
        failed = process.returncode != 0 or ran != len(names)
        if failed:
            lines.append(f"FAILED: {program}: exit code {process.returncode}, {ran} of {len(names)} tests reported")
        print("\n".join(lines), flush=True)
        return failed

    with ThreadPoolExecutor(os.cpu_count()) as pool:
        failures = sum(pool.map(execute, jobs_of(chosen, seconds)))
    if failures:
        raise ValueError(f"{failures} groups of tests failed; search this log for FAILED")
    print(f"All {len(chosen)} tests passed.", flush=True)


def learn(logs):
    found = {}
    for log in logs:
        for name, taken in re.findall(r"test (\S+) .*\[([\d.]+) s\]", log.read_text(encoding="utf-8", errors="replace")):
            found[name] = round(float(taken))
    if not found:
        raise ValueError("no test times in these logs")
    long = {name: taken for name, taken in sorted(found.items()) if taken >= LONG}
    SECONDS.write_text(json.dumps(long, indent=1) + "\n", encoding="utf-8")
    print(f"{len(long)} of {len(found)} tests take {LONG} seconds or more.")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)
    commands.add_parser("build").add_argument("folder", type=Path)
    runner = commands.add_parser("run")
    runner.add_argument("folder", type=Path)
    runner.add_argument("part", type=parse_part)
    commands.add_parser("learn").add_argument("logs", type=Path, nargs="+")
    args = parser.parse_args()
    if args.command == "build":
        build(args.folder)
    elif args.command == "learn":
        learn(args.logs)
    else:
        run(args.folder, *args.part)


if __name__ == "__main__":
    try:
        main()
    except (ValueError, OSError, subprocess.CalledProcessError) as error:
        print(f"Simulation tests failed: {error}", file=sys.stderr)
        sys.exit(1)
