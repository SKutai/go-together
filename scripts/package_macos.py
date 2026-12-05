#!/usr/bin/env python3
"""Make the macOS download: a universal `Go Together.app`, signed ad hoc, in a zip.

    python3 scripts/package_macos.py [--output FOLDER] [--name-is-a-word]

It builds the release executable for Apple silicon and for Intel with
`scripts/build_native.py`, both for the same oldest macOS, and joins the two
with `lipo` into one universal executable. It makes the application bundle
around that: an `Info.plist` written from `Cargo.toml` and `LICENSE`, the
icon, and the game's `LICENSE` and `THIRD-PARTY-NOTICES.txt`, which go inside
the bundle so that they travel with every copy of it. Then it signs the
bundle ad hoc as a whole and checks the signature, archives the bundle as a
zip, extracts the zip again and checks that copy's signature, and reads the
bundle and the zip with `scripts/machine_paths.py check`. It stops at the
first step that fails.

It needs macOS with the Xcode command-line tools, Python 3.9 or newer, and
Rust's standard library for both targets
(`rustup target add aarch64-apple-darwin x86_64-apple-darwin`). It writes
`Go Together.app` and `go-together-v<version>-macos.zip` into FOLDER, by
default the `macos` folder of Cargo's build directory, replacing what an
earlier run left there under those two names. `--name-is-a-word` is passed on
to the check, for an account whose name is an ordinary word, as `runner` is
on a GitHub runner.

Nothing is signed with a Developer ID or notarized. `docs/DISTRIBUTION.md`,
"The macOS application", says what the bundle holds, why its oldest macOS is
the one below, and what a player who downloads it meets.
"""

from __future__ import annotations

import argparse
import hashlib
import os
from pathlib import Path
import plistlib
import re
import shutil
import struct
import subprocess
import sys
import tempfile
import time
import zipfile

import machine_paths


SCRIPTS = Path(__file__).resolve().parent
REPOSITORY = machine_paths.REPOSITORY

# What the player sees: the bundle's name, the name in the menu bar and the
# Dock, and the name of the executable inside the bundle. The executable is
# named after the game, and not after the Cargo binary, because winit titles
# the application menu's items with the process's name, which is the
# executable's file name: "About Go Together" and "Quit Go Together".
NAME = "Go Together"
# The owner's choice, matching the keys the browser build stores under.
BUNDLE_IDENTIFIER = "io.github.skutai.go-together"
ICON = REPOSITORY / "icons" / "go-together.icns"
DOCUMENTS = (REPOSITORY / "LICENSE", REPOSITORY / "THIRD-PARTY-NOTICES.txt")
CATEGORY = "public.app-category.board-games"

# The oldest macOS the download is built for. Both halves are built for it,
# which is what each records as its minimum, and Info.plist states it. It is
# the oldest macOS an Apple silicon Mac runs, so the arm64 half cannot record
# less, and the Intel half is held to the same so that one version is true
# of the whole bundle. `docs/DISTRIBUTION.md` has the reasoning.
MINIMUM_MACOS = "11.0"

# The package whose binary the bundle holds.
PACKAGE = "go-together"

# Each half of the universal executable: lipo's name for its architecture,
# and the Rust target that builds it.
HALVES = (("arm64", "aarch64-apple-darwin"), ("x86_64", "x86_64-apple-darwin"))

# The tools the script runs. lipo and vtool come with the Xcode command-line
# tools, and `/usr/bin` holds a stand-in for each whether or not those are
# installed, so they are looked for with `xcrun --find`. The others are part
# of macOS.
DEVELOPER_TOOLS = ("lipo", "vtool")
SYSTEM_TOOLS = ("codesign", "ditto", "plutil")

# A version as Cargo allows it: three numbers, then perhaps a pre-release
# and build metadata.
VERSION = re.compile(r"(\d+)\.(\d+)\.(\d+)(?:-[0-9A-Za-z.-]+)?(?:\+[0-9A-Za-z.-]+)?")

# The zip's members: folders and the executable open to everyone, every
# other file readable by everyone, as an ordinary download's are.
FOLDER_MODE = 0o755
EXECUTABLE_MODE = 0o755
FILE_MODE = 0o644

# The times a zip can give its members, in seconds since 1970: none before
# 1980, which its own field cannot hold, and none from 03:14:08 UTC on
# 19 January 2038, since the extended-timestamp field holds a signed 32-bit
# count of seconds.
EARLIEST_TIME = 315532800
LATEST_TIME = 2**31


class Failure(Exception):
    """A step that did not do what the download needs; its text says which."""


def say(line: str) -> None:
    print(f"package_macos: {line}", file=sys.stderr, flush=True)


def run(command: list, cwd: Path | None = None) -> subprocess.CompletedProcess:
    """Run a tool and return what it printed, or fail with what it said."""
    try:
        result = subprocess.run(command, cwd=cwd, capture_output=True, text=True)
    except OSError as error:
        raise Failure(f"cannot run {command[0]}: {error}") from error
    if result.returncode != 0:
        said = (result.stderr or result.stdout).strip()
        raise Failure(f"`{' '.join(map(str, command))}` failed ({result.returncode}): {said}")
    return result


def check_host() -> None:
    if sys.platform != "darwin":
        raise Failure("the macOS application can only be made on macOS")
    missing = [tool for tool in SYSTEM_TOOLS if shutil.which(tool) is None]
    if missing:
        raise Failure(f"{', '.join(missing)} not found, though macOS comes with them")
    for tool in DEVELOPER_TOOLS:
        try:
            run(["xcrun", "--find", tool])
        except Failure as failure:
            raise Failure(
                f"{tool} not found: install the Xcode command-line tools "
                f"(xcode-select --install). {failure}"
            ) from failure
    rustc = os.environ.get("RUSTC", "rustc")
    for _, target in HALVES:
        # Asked from the checkout, so that rust-toolchain.toml chooses the
        # toolchain, as it will for the build.
        asked = run([rustc, "--print", "target-libdir", "--target", target], cwd=REPOSITORY)
        folder = Path(asked.stdout.strip())
        if not any(folder.glob("libstd-*.rlib")):
            raise Failure(
                f"Rust's standard library for {target} is not installed: "
                f"rustup target add {target}"
            )


def read_package() -> tuple:
    """Return the game's version, its executable's name and Cargo's build directory."""
    metadata, why = machine_paths.cargo_metadata()
    if metadata is None:
        raise Failure(f"cannot read the package from Cargo.toml, since {why}")
    packages = [package for package in metadata["packages"] if package["name"] == PACKAGE]
    binaries = [
        target["name"]
        for package in packages
        for target in package["targets"]
        if "bin" in target["kind"]
    ]
    if len(packages) != 1 or len(binaries) != 1:
        raise Failure(f"Cargo.toml does not describe one package `{PACKAGE}` with one binary")
    return packages[0]["version"], binaries[0], Path(metadata["target_directory"])


def bundle_version(version: str) -> str:
    """Return the three numbers of a version, which is all Info.plist may hold.

    Both `CFBundleShortVersionString` and `CFBundleVersion` allow digits and
    periods only, so a pre-release such as 1.0.0-rc.1 is given as the version
    it leads to, 1.0.0. The archive's name and the Home screen keep it whole.
    """
    match = VERSION.fullmatch(version)
    if match is None:
        raise Failure(f"Cargo.toml's version {version!r} is not MAJOR.MINOR.PATCH")
    return ".".join(match.groups())


def copyright_line() -> str:
    """Return LICENSE's copyright line, so that the bundle states the same one."""
    lines = [
        line.strip()
        for line in DOCUMENTS[0].read_text(encoding="utf-8").splitlines()
        if line.startswith("Copyright")
    ]
    if len(lines) != 1:
        raise Failure(f"LICENSE has {len(lines)} copyright lines where one was expected")
    return lines[0]


def info_plist(version: str) -> dict:
    """Return what the bundle's Info.plist holds.

    `docs/DISTRIBUTION.md` says why each key is here and why some usual ones
    are not.
    """
    numbers = bundle_version(version)
    return {
        "CFBundleDevelopmentRegion": "en",
        "CFBundleExecutable": NAME,
        "CFBundleIconFile": ICON.name,
        "CFBundleIdentifier": BUNDLE_IDENTIFIER,
        "CFBundleInfoDictionaryVersion": "6.0",
        "CFBundleName": NAME,
        "CFBundlePackageType": "APPL",
        "CFBundleShortVersionString": numbers,
        "CFBundleVersion": numbers,
        "LSApplicationCategoryType": CATEGORY,
        "LSMinimumSystemVersion": MINIMUM_MACOS,
        "LSSupportsGameMode": False,
        "NSHighResolutionCapable": True,
        "NSHumanReadableCopyright": copyright_line(),
    }


def build(architecture: str, target: str, binary: str, build_directory: Path) -> Path:
    """Build one half with `scripts/build_native.py`, and return where Cargo put it."""
    executable = build_directory / target / "release" / binary
    if executable.is_file():
        clear_other_build(architecture, target, executable)
    say(f"building {target} for macOS {MINIMUM_MACOS} and later")
    environment = dict(os.environ, MACOSX_DEPLOYMENT_TARGET=MINIMUM_MACOS)
    status = subprocess.call(
        [sys.executable, str(SCRIPTS / "build_native.py"), "--target", target],
        cwd=REPOSITORY,
        env=environment,
    )
    if status != 0:
        raise Failure(f"scripts/build_native.py --target {target} failed ({status})")
    if not executable.is_file():
        raise Failure(f"the build reported success and left no executable at {executable}")
    return executable


def clear_other_build(architecture: str, target: str, executable: Path) -> None:
    """Make Cargo build a half again if the build it would reuse is for an older macOS.

    Cargo does not build again when only `MACOSX_DEPLOYMENT_TARGET` changes,
    so a half built earlier for another macOS would otherwise be reused as it
    is: `scripts/build_native.py --target x86_64-apple-darwin` builds that
    half for macOS 10.12, Rust's default for the target. The oldest macOS is
    written when the executable is linked, so for an older one it is enough
    to remove the game's own crate, since what the other crates were compiled
    for runs on a later macOS too. A build for a later macOS, or one whose
    macOS cannot be read, may hold crates compiled for a macOS later than
    this download's, and the script stops rather than remove all of it.
    """
    try:
        recorded = recorded_minimum(executable, architecture)
    except Failure:
        recorded = None
    if recorded == MINIMUM_MACOS:
        return
    if recorded is None or not is_older(recorded, MINIMUM_MACOS):
        found = f"macOS {recorded}" if recorded else "a macOS that vtool cannot read"
        raise Failure(
            f"the {target} build in Cargo's build directory is for {found}, and may hold "
            f"crates compiled for a macOS later than {MINIMUM_MACOS}: run `cargo clean`, "
            "then this script again"
        )
    say(f"the {target} build here is for macOS {recorded}: building the game's crate again")
    run(
        ["cargo", "clean", "--locked", "--release", "--target", target, "--package", PACKAGE],
        cwd=REPOSITORY,
    )


def is_older(version: str, than: str) -> bool:
    """Whether one macOS version, such as 10.12, is older than another, such as 11.0."""
    try:
        return tuple(map(int, version.split("."))) < tuple(map(int, than.split(".")))
    except ValueError:
        return False


def recorded_minimum(executable: Path, architecture: str) -> str | None:
    """Return the oldest macOS that one architecture of an executable records.

    The linker records it in `LC_BUILD_VERSION`, as `minos`, for macOS 10.14
    and later, and in `LC_VERSION_MIN_MACOSX`, as `version`, for an older
    one. None if the executable records neither.
    """
    shown = run(["vtool", "-arch", architecture, "-show-build", str(executable)]).stdout
    for command in re.split(r"^Load command \d+$", shown, flags=re.MULTILINE)[1:]:
        fields = {}
        for line in command.splitlines():
            parts = line.split(None, 1)
            if len(parts) == 2:
                # The first of each name, since a tool listed after the
                # build version has a `version` of its own.
                fields.setdefault(parts[0], parts[1].strip())
        if fields.get("cmd") == "LC_BUILD_VERSION" and fields.get("platform") == "MACOS":
            return fields.get("minos")
        if fields.get("cmd") == "LC_VERSION_MIN_MACOSX":
            return fields.get("version")
    return None


def join(halves: dict, universal: Path) -> None:
    """Join the two halves with lipo, and check what each half of the result records."""
    for architecture, executable in halves.items():
        found = run(["lipo", "-archs", str(executable)]).stdout.split()
        if found != [architecture]:
            raise Failure(f"{executable} holds {' '.join(found)} where {architecture} was expected")
    run(["lipo", "-create", "-output", str(universal), *map(str, halves.values())])
    found = sorted(run(["lipo", "-archs", str(universal)]).stdout.split())
    if found != sorted(halves):
        raise Failure(f"the universal executable holds {' '.join(found)}")
    for architecture in halves:
        minimum = recorded_minimum(universal, architecture)
        if minimum != MINIMUM_MACOS:
            found = f"macOS {minimum}" if minimum else "no macOS"
            raise Failure(
                f"the {architecture} half records {found} as its oldest where "
                f"{MINIMUM_MACOS} was asked for"
            )


def place(source: Path, destination: Path, mode: int) -> None:
    """Copy a file's bytes alone, with none of its attributes, and set its mode."""
    destination.parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(source, destination)
    os.chmod(destination, mode)


def make_bundle(bundle: Path, universal: Path, version: str) -> None:
    contents = bundle / "Contents"
    place(universal, contents / "MacOS" / NAME, EXECUTABLE_MODE)
    place(ICON, contents / "Resources" / ICON.name, FILE_MODE)
    for document in DOCUMENTS:
        place(document, contents / "Resources" / document.name, FILE_MODE)
    plist = contents / "Info.plist"
    with plist.open("wb") as file:
        plistlib.dump(info_plist(version), file, fmt=plistlib.FMT_XML, sort_keys=True)
    os.chmod(plist, FILE_MODE)
    run(["plutil", "-lint", str(plist)])
    for folder in [bundle, *[path for path in bundle.rglob("*") if path.is_dir()]]:
        os.chmod(folder, FOLDER_MODE)


def verify(bundle: Path) -> None:
    """Fail unless the bundle's signature is whole and is the ad-hoc one made here."""
    run(["codesign", "--verify", "--strict", "--deep", "--verbose=2", str(bundle)])
    shown = run(["codesign", "--display", "--verbose=2", str(bundle)]).stderr
    fields = dict(line.split("=", 1) for line in shown.splitlines() if "=" in line)
    if fields.get("Identifier") != BUNDLE_IDENTIFIER or fields.get("Signature") != "adhoc":
        raise Failure(f"{bundle} is not signed ad hoc as {BUNDLE_IDENTIFIER}: {shown.strip()}")


def archive_time() -> int:
    """Return the time to give every member of the zip, in seconds since 1970.

    One time, so that the zip's bytes depend on what it holds and not on when
    it was made: `SOURCE_DATE_EPOCH` if it is set, as reproducible builds
    agree, and otherwise the time of the checkout's HEAD commit, which is the
    commit the bundle was built from unless the checkout holds changes not
    yet committed.
    """
    given = os.environ.get("SOURCE_DATE_EPOCH")
    if not given:
        try:
            given = run(["git", "log", "-1", "--format=%ct"], cwd=REPOSITORY).stdout.strip()
        except Failure:
            given = str(int(time.time()))
    try:
        seconds = int(given)
    except ValueError as error:
        raise Failure(f"{given!r} is not a time in seconds since 1970") from error
    if seconds >= LATEST_TIME:
        raise Failure(f"{given} seconds since 1970 is later than the zip's time fields can hold")
    return max(seconds, EARLIEST_TIME)


def members(bundle: Path) -> list:
    """List the bundle's folders and files, each with its name in the zip and its mode."""
    found = []
    for path in [bundle, *sorted(bundle.rglob("*"))]:
        name = path.relative_to(bundle.parent).as_posix()
        if path.is_symlink() or not (path.is_dir() or path.is_file()):
            raise Failure(f"{name} is neither a file nor a folder, which this zip does not hold")
        if path.is_dir():
            found.append((path, name + "/", FOLDER_MODE))
        else:
            found.append((path, name, EXECUTABLE_MODE if path.stat().st_mode & 0o111 else FILE_MODE))
    return found


def make_archive(bundle: Path, archive: Path) -> None:
    """Archive the bundle, with nothing in the zip but its folders and files.

    A zip made by `ditto` with its defaults carries each file's extended
    attributes as `._` members, which a tool that does not know that
    convention extracts as files inside the bundle, where the signature does
    not cover them. This one holds each file's name, bytes and mode and one
    time, and nothing else: nothing of the machine that made it, and nothing
    that changes what a copy extracted from it holds.

    A zip's own field for the time holds a date and a time of day in no time
    zone, which this fills in as UTC. Each member also holds the moment
    itself in Info-ZIP's extended-timestamp field, which Archive Utility and
    `unzip` read, so that the copy a player extracts shows the moment in
    their own zone.
    """
    seconds = archive_time()
    stamp = time.gmtime(seconds)[:6]
    extended_timestamp = struct.pack("<HHBi", 0x5455, 5, 1, seconds)
    with zipfile.ZipFile(archive, "w") as zip_file:
        for path, name, mode in members(bundle):
            member = zipfile.ZipInfo(name, date_time=stamp)
            member.extra = extended_timestamp
            member.create_system = 3  # Unix, so that the mode below is read.
            if name.endswith("/"):
                member.external_attr = ((0o040000 | mode) << 16) | 0x10
                zip_file.writestr(member, b"")
            else:
                member.external_attr = (0o100000 | mode) << 16
                member.compress_type = zipfile.ZIP_DEFLATED
                zip_file.writestr(member, path.read_bytes(), compresslevel=9)


def check_archive(archive: Path, bundle: Path) -> None:
    """Fail unless the zip holds the bundle as it is, and a copy from it verifies."""
    expected = {name: (path, mode) for path, name, mode in members(bundle)}
    with zipfile.ZipFile(archive) as zip_file:
        held = {member.filename: member for member in zip_file.infolist()}
        if set(held) != set(expected):
            strays = sorted(set(held) ^ set(expected))
            raise Failure(f"the zip and the bundle differ in what they hold: {', '.join(strays[:5])}")
        for name, member in held.items():
            path, mode = expected[name]
            if member.external_attr >> 16 & 0o7777 != mode:
                raise Failure(f"{name} has mode {member.external_attr >> 16 & 0o7777:o} in the zip")
            if not name.endswith("/") and zip_file.read(member) != path.read_bytes():
                raise Failure(f"{name} in the zip is not the bundle's file")
    with tempfile.TemporaryDirectory() as folder:
        run(["ditto", "-x", "-k", str(archive), folder])
        copy = Path(folder) / bundle.name
        verify(copy)
        executable = copy / "Contents" / "MacOS" / NAME
        if not os.access(executable, os.X_OK):
            raise Failure("the executable extracted from the zip cannot be run")


def check_paths(paths: list, name_is_a_word: bool) -> None:
    command = [sys.executable, str(SCRIPTS / "machine_paths.py"), "check"]
    if name_is_a_word:
        command.append("--name-is-a-word")
    status = subprocess.call(command + [str(path) for path in paths])
    if status != 0:
        raise Failure("scripts/machine_paths.py check failed on what is to be published")


def package(output: Path | None, name_is_a_word: bool) -> tuple:
    check_host()
    version, binary, build_directory = read_package()
    bundle_version(version)  # Fail on a version Info.plist cannot hold before building.
    halves = {
        architecture: build(architecture, target, binary, build_directory)
        for architecture, target in HALVES
    }

    folder = (output or build_directory / "macos").resolve()
    folder.mkdir(parents=True, exist_ok=True)
    bundle = folder / f"{NAME}.app"
    archive = folder / f"go-together-v{version}-macos.zip"
    if bundle.exists():
        shutil.rmtree(bundle)
    archive.unlink(missing_ok=True)

    say("joining the two halves")
    with tempfile.TemporaryDirectory() as scratch:
        universal = Path(scratch) / binary
        join(halves, universal)
        say(f"making {bundle.name}")
        make_bundle(bundle, universal, version)

    say("signing it ad hoc")
    run(["codesign", "--force", "--sign", "-", "--timestamp=none", str(bundle)])
    verify(bundle)

    say(f"archiving it as {archive.name}")
    make_archive(bundle, archive)
    check_archive(archive, bundle)

    say("reading both for this machine's paths and name")
    check_paths([bundle, archive], name_is_a_word)
    return bundle, archive


def main() -> int:
    parser = argparse.ArgumentParser(
        description="Make the macOS download: a universal Go Together.app, signed ad hoc, in a zip."
    )
    parser.add_argument(
        "--output",
        type=Path,
        metavar="FOLDER",
        help="where to write the bundle and the zip (default: the macos folder of Cargo's "
        "build directory)",
    )
    parser.add_argument(
        "--name-is-a-word",
        action="store_true",
        help="passed on to scripts/machine_paths.py check, for an account whose name is an "
        "ordinary word",
    )
    arguments = parser.parse_args()
    try:
        bundle, archive = package(arguments.output, arguments.name_is_a_word)
    except Failure as failure:
        print(f"error: {failure}", file=sys.stderr)
        return 1
    digest = hashlib.sha256(archive.read_bytes()).hexdigest()
    print(
        f"Made {machine_paths.path_search.shown(bundle)}, universal, built for macOS "
        f"{MINIMUM_MACOS} and later and signed ad hoc, and "
        f"{machine_paths.path_search.shown(archive)} "
        f"({archive.stat().st_size} bytes, SHA-256 {digest})."
    )
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except KeyboardInterrupt:
        raise SystemExit(130)
