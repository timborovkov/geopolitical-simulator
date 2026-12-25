"""Build the long simulation test programs once, then run them in equal parts on several machines.

`build FOLDER` compiles the test programs and copies them to FOLDER.
`run FOLDER 2/4` runs the second of four parts. Every test is in exactly one part.
"""
import argparse
import json
from pathlib import Path
import shutil
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
PROGRAMS = ["foundation", "strategy"]


def part_of(names, part, parts):
    """Deal the tests out like cards: neighbours share a topic and often its long runs."""
    return names[part - 1::parts]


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
    failed = []
    for program in PROGRAMS:
        path = (folder / program).resolve()
        path.chmod(0o755)
        listing = subprocess.run([path, "--list", "--format", "terse"], cwd=ROOT / "crates/sim-core",
                                 stdout=subprocess.PIPE, encoding="utf-8", check=True).stdout
        names = [line.removesuffix(": test") for line in listing.splitlines() if line.endswith(": test")]
        if not names:
            raise ValueError(f"{program}: no tests found")
        chosen = part_of(names, part, parts)
        print(f"{program}: {len(chosen)} of {len(names)} tests in part {part} of {parts}", flush=True)
        if chosen and subprocess.run([path, "--exact", *chosen], cwd=ROOT / "crates/sim-core").returncode:
            failed.append(program)
    if failed:
        raise ValueError(f"tests failed in {', '.join(failed)}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)
    commands.add_parser("build").add_argument("folder", type=Path)
    runner = commands.add_parser("run")
    runner.add_argument("folder", type=Path)
    runner.add_argument("part", type=parse_part)
    args = parser.parse_args()
    if args.command == "build":
        build(args.folder)
    else:
        run(args.folder, *args.part)


if __name__ == "__main__":
    try:
        main()
    except (ValueError, OSError, subprocess.CalledProcessError) as error:
        print(f"Simulation tests failed: {error}", file=sys.stderr)
        sys.exit(1)
