"""Build a download-and-play package for this platform, or check one by starting it.

    python scripts/package.py build --desktop BINARY --headless BINARY --target TRIPLE [--target TRIPLE]
    python scripts/package.py check PACKAGE

Nothing is signed with a developer identity or uploaded. See docs/packaging.md.
"""
import argparse
from collections import defaultdict
import json
import os
from pathlib import Path
import plistlib
import re
import shutil
import stat
import subprocess
import sys
import tarfile
import tempfile
import time
import tomllib
import zipfile

from build_map_atlas import OUT as ATLAS, validate as validate_atlas
from check_native_launch import check_launch

ROOT = Path(__file__).resolve().parents[1]
ASSETS = ROOT / "crates/desktop/assets"
VERSION = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))["workspace"]["package"]["version"]
SYSTEM = {"win32": "windows", "darwin": "macos"}.get(sys.platform, "linux")
NAME = f"statecraft-{VERSION}-" + {"windows": "windows-x64", "macos": "macos-universal", "linux": "linux-x64"}[SYSTEM]
EXE = ".exe" if SYSTEM == "windows" else ""
OLDEST_MACOS = "11.0"
LICENCE_FILE = re.compile(r"(licen[cs]e|copying|copyright|notice|unlicense|ofl|ufl|.*[-_.]licen[cs]e)([-_.].*)?$", re.I)
START = {
    "windows": "Open Statecraft.exe. If Windows says it protected your PC, choose More info, then Run anyway.",
    "macos": "Open Statecraft. If macOS blocks it, use System Settings > Privacy & Security > Open Anyway.",
    "linux": "Open statecraft. To add it to your applications menu, run add-to-menu.sh.",
}
SAVES = {
    "windows": r"%APPDATA%\Statecraft\saves",
    "macos": "~/Library/Application Support/Statecraft/saves",
    "linux": "~/.local/share/statecraft/saves",
}


def output(*command):
    return subprocess.run(command, cwd=ROOT, check=True, stdout=subprocess.PIPE, encoding="utf-8").stdout


def shipped_crates(targets):
    """Third-party crates linked into either program, without build and test tools."""
    crates = {}
    for target in targets:
        data = json.loads(output("cargo", "metadata", "--locked", "--format-version", "1", "--filter-platform", target))
        packages = {package["id"]: package for package in data["packages"]}
        nodes = {node["id"]: node for node in data["resolve"]["nodes"]}
        waiting, seen = list(data["workspace_members"]), set()
        while waiting:
            crate = waiting.pop()
            if crate in seen:
                continue
            seen.add(crate)
            if packages[crate]["source"]:
                crates[crate] = packages[crate]
            waiting += [dep["pkg"] for dep in nodes[crate]["deps"]
                        if any(kind["kind"] is None for kind in dep["dep_kinds"])]
    return sorted(crates.values(), key=lambda crate: (crate["name"], crate["version"]))


def write_licences(folder, targets):
    folder.mkdir()
    texts, summary, bare = defaultdict(list), [], []
    for crate in shipped_crates(targets):
        label = f"{crate['name']} {crate['version']}"
        source = Path(crate["manifest_path"]).parent
        found = [path for path in sorted(source.rglob("*"))
                 if path.is_file() and path.suffix.lower() not in {".rs", ".toml", ".html", ".ttf", ".json"}
                 and (LICENCE_FILE.match(path.name)
                      or (path.parent.name == "fonts" and path.suffix == ".txt"))]
        if not crate["license"] and not found:
            raise SystemExit(f"{label} declares no licence")
        summary.append(f"{label}: {crate['license'] or 'see its text below'}  {crate['repository'] or ''}".rstrip())
        for path in found:
            text = path.read_text(encoding="utf-8", errors="replace").replace("\r\n", "\n").strip()
            texts[text].append(label)
        if not found:
            bare.append(label)
    parts = ["Statecraft contains these Rust crates. Their licence texts follow.\n", *summary]
    if bare:
        parts += ["\nThese ship no licence file; the standard texts in the rust folder apply to them:", ", ".join(bare)]
    for text, users in sorted(texts.items(), key=lambda item: item[1]):
        parts += ["\n" + "=" * 79, ", ".join(dict.fromkeys(users)), "=" * 79 + "\n", text]
    (folder / "rust-crates.txt").write_text("\n".join(parts) + "\n", encoding="utf-8")
    # The Rust standard library is linked in as well; this folder also holds standard texts.
    toolchain = Path(output("rustc", "--print", "sysroot").strip()) / "share/doc/rust"
    (folder / "rust").mkdir()
    shutil.copy2(toolchain / "COPYRIGHT-library.html", folder / "rust")
    for name in ["Apache-2.0", "MIT", "BSD-2-Clause", "ISC", "LLVM-exception", "Unicode-3.0"]:
        shutil.copy2(toolchain / "licenses" / f"{name}.txt", folder / "rust")
    for path in [*ASSETS.glob("fonts/*.txt"), ASSETS / "flags/LICENSE-flag-icons.txt"]:
        shutil.copy2(path, folder)
    shutil.copy2(ROOT / "data/README.md", folder / "data-sources.md")
    print(f"Licences: {len(summary)} crates, {len(texts)} different texts, {len(bare)} without a file")


def add_program(source, destination):
    shutil.copy2(source, destination)
    destination.chmod(0o755)


def build(desktop, headless, targets, out):
    validate_atlas()
    out.mkdir(parents=True, exist_ok=True)
    folder = out / NAME
    if folder.exists():
        shutil.rmtree(folder)
    folder.mkdir()
    write_licences(folder / "licenses", targets)
    shutil.copy2(ROOT / "LICENSE", folder / "LICENSE.txt")
    (folder / "README.txt").write_text(
        f"Statecraft {VERSION}, a grand-strategy game that starts on 1 January 2000.\n"
        f"{START[SYSTEM]}\n"
        f"Your campaigns and settings are kept in {SAVES[SYSTEM]}\n"
        f"statecraft-terminal{EXE} is the text version: run it in a terminal with --interactive.\n"
        "MIT licence, see LICENSE.txt. Fonts, flags, map data and Rust crates: see licenses.\n",
        encoding="utf-8", newline="\r\n" if SYSTEM == "windows" else "\n")
    add_program(headless, folder / f"statecraft-terminal{EXE}")
    if SYSTEM == "macos":
        contents = folder / "Statecraft.app/Contents"
        resources = contents / "Resources"
        (contents / "MacOS").mkdir(parents=True)
        resources.mkdir()
        add_program(desktop, contents / "MacOS/Statecraft")
        shutil.copy2(ASSETS / "icon/statecraft.icns", resources)
        shutil.copytree(ATLAS, resources / "map-atlas")
        # People keep only the app, so it carries its own notices.
        shutil.copytree(folder / "licenses", resources / "licenses")
        shutil.copy2(ROOT / "LICENSE", resources / "LICENSE.txt")
        with (contents / "Info.plist").open("wb") as file:
            plistlib.dump({
                "CFBundleName": "Statecraft",
                "CFBundleDisplayName": "Statecraft",
                "CFBundleIdentifier": "io.github.timborovkov.statecraft",
                "CFBundleExecutable": "Statecraft",
                "CFBundleIconFile": "statecraft",
                "CFBundlePackageType": "APPL",
                "CFBundleInfoDictionaryVersion": "6.0",
                "CFBundleShortVersionString": VERSION,
                "CFBundleVersion": VERSION,
                "LSMinimumSystemVersion": OLDEST_MACOS,
                "LSApplicationCategoryType": "public.app-category.strategy-games",
                "NSHighResolutionCapable": True,
            }, file)
        # Apple silicon refuses programs without any signature. "-" is an ad-hoc seal: it
        # names no developer and does not satisfy Gatekeeper.
        for program in [folder / "statecraft-terminal", folder / "Statecraft.app"]:
            subprocess.run(["codesign", "--force", "--sign", "-", str(program)], check=True)
    else:
        add_program(desktop, folder / ("Statecraft.exe" if SYSTEM == "windows" else "statecraft"))
        shutil.copytree(ATLAS, folder / "map-atlas")
    if SYSTEM == "linux":
        shutil.copy2(ASSETS / "icon/statecraft.png", folder)
        shutil.copy2(ROOT / "packaging/linux/statecraft.desktop", folder)
        add_program(ROOT / "packaging/linux/add-to-menu.sh", folder / "add-to-menu.sh")

    package = out / (NAME + (".tar.gz" if SYSTEM == "linux" else ".zip"))
    package.unlink(missing_ok=True)
    if SYSTEM == "linux":
        def anonymous(entry):
            entry.uid = entry.gid = 0
            entry.uname = entry.gname = ""
            return entry
        with tarfile.open(package, "w:gz") as archive:
            archive.add(folder, NAME, filter=anonymous)
    elif SYSTEM == "macos":
        subprocess.run(["ditto", "-c", "-k", "--keepParent", str(folder), str(package)], check=True)
    else:
        with zipfile.ZipFile(package, "w", zipfile.ZIP_DEFLATED) as archive:
            for path in sorted(folder.rglob("*")):
                archive.write(path, path.relative_to(out))
    unpacked = sum(path.stat().st_size for path in folder.rglob("*") if path.is_file())
    shutil.rmtree(folder)
    print(f"{package}: {package.stat().st_size / 1e6:.1f} MB, {unpacked / 1e6:.1f} MB unpacked")


def writable(folder, allowed):
    """Best effort: Windows ignores this for folders."""
    for path in [folder, *folder.rglob("*")]:
        mode = stat.S_IMODE(path.stat().st_mode)
        path.chmod(mode | 0o200 if allowed else mode & ~0o222)


def ordinary_start(program, scratch):
    """Start as a double click would, and require the per-user save folder to appear."""
    home = scratch / "home"
    data = home / {"windows": "AppData/Roaming", "macos": "Library/Application Support"}.get(SYSTEM, "data")
    data.mkdir(parents=True)
    saves = data / ("statecraft" if SYSTEM == "linux" else "Statecraft") / "saves"
    environment = dict(os.environ, HOME=str(home), APPDATA=str(data), XDG_DATA_HOME=str(data))
    log = scratch / "ordinary-start.log"
    with log.open("wb") as sink:
        game = subprocess.Popen([str(program)], cwd=program.parent, env=environment, stdout=sink, stderr=sink)
        try:
            for _ in range(60):
                if saves.is_dir() or game.poll() is not None:
                    break
                time.sleep(0.5)
            time.sleep(5)  # Long enough for the renderer to fail if it is going to.
            code = game.poll()
        finally:
            game.kill()
            game.wait()
    text = log.read_text(encoding="utf-8", errors="replace")
    if code is not None:
        raise SystemExit(f"The game ended by itself with {code}:\n{text}")
    if not saves.is_dir():
        raise SystemExit(f"The game did not create {saves}:\n{text}")


def check(package):
    package = package.resolve(strict=True)
    with tempfile.TemporaryDirectory(prefix="statecraft package ") as directory:
        scratch = Path(directory).resolve()
        if SYSTEM == "linux":
            subprocess.run(["tar", "-xzf", str(package), "-C", str(scratch)], check=True)
        elif SYSTEM == "macos":
            subprocess.run(["ditto", "-x", "-k", str(package), str(scratch)], check=True)
        else:
            with zipfile.ZipFile(package) as archive:
                archive.extractall(scratch)
        folder = scratch / NAME
        app = folder / "Statecraft.app"
        program = {"windows": folder / "Statecraft.exe", "linux": folder / "statecraft"}.get(
            SYSTEM, app / "Contents/MacOS/Statecraft")
        atlas = (app / "Contents/Resources" if SYSTEM == "macos" else folder) / "map-atlas"
        validate_atlas(atlas)
        for name in ["README.txt", "LICENSE.txt", "licenses/rust-crates.txt", "licenses/OFL-Archivo.txt"]:
            if not (folder / name).is_file():
                raise SystemExit(f"The package lacks {name}")
        before = sorted(folder.rglob("*"))
        writable(folder, False)
        try:
            print(json.dumps(check_launch(program), indent=2))
            if SYSTEM == "macos":
                subprocess.run(["codesign", "--verify", "--strict", str(app)], check=True)
                report = scratch / "opened.json"
                subprocess.run(["open", "-n", "-W", str(app), "--args", "--developer",
                                "--native-launch-check", str(report)], check=True, timeout=120)
                print("Opened as an application:", json.loads(report.read_text(encoding="utf-8"))["adapter"])
            ordinary_start(program, scratch)
            subprocess.run([str(folder / f"statecraft-terminal{EXE}"), "--days", "30"], cwd=scratch,
                           check=True, stdout=subprocess.DEVNULL)
            if sorted(folder.rglob("*")) != before:
                raise SystemExit("Playing changed the program folder")
        finally:
            writable(folder, True)
    size = f"{package.name}: {package.stat().st_size / 1e6:.1f} MB, starts from a read-only folder on {SYSTEM}"
    print(size)
    if summary := os.environ.get("GITHUB_STEP_SUMMARY"):
        with open(summary, "a", encoding="utf-8") as file:
            file.write(f"- {size}\n")


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    commands = parser.add_subparsers(dest="command", required=True)
    make = commands.add_parser("build")
    make.add_argument("--desktop", type=Path, required=True)
    make.add_argument("--headless", type=Path, required=True)
    make.add_argument("--target", action="append", required=True, help="Rust target the programs were built for")
    make.add_argument("--out", type=Path, default=ROOT / "target/packages")
    test = commands.add_parser("check")
    test.add_argument("package", type=Path)
    args = parser.parse_args()
    if args.command == "build":
        build(args.desktop, args.headless, args.target, args.out.resolve())
    else:
        check(args.package)


if __name__ == "__main__":
    main()
