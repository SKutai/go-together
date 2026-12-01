#!/usr/bin/env python3
"""Write or verify THIRD-PARTY-NOTICES.txt: the notices of everything in a
build of Go Together that the game's own license does not cover.

`cargo-about` lists the crates the game is built from and finds each one's
license text. This script takes that listing and writes the text file from
it, and refuses to write one that would be wrong in a way the tool reports
as success:

- a crate for which the tool finds no text gets the license's standard text
  with a blank copyright line, at exit 0, so every such crate has to be
  settled in `tools/notices/notices.toml`, with where its text really is;
- no text may carry an unfilled template line, wherever it came from;
- every file in a crate that is named like license or notice material has
  to be printed, be the text of a license the crate was not taken under, or
  be listed in `notices.toml` with the reason it is left out, because the
  tool prints the chosen license's text and drops everything else;
- every font file in a crate has to be listed in `notices.toml`, so that a
  dependency cannot start embedding one unnoticed;
- a part of the notices written by hand from files in crates has to name
  them, each with its SHA-256, so that a crate's upgrade cannot change one
  under a part that still describes the old file;
- `about.toml` and `deny.toml` have to name the same licenses and targets,
  and every target has to be one the compiler knows: a misspelled one is no
  error to either tool, which then reads the graph without that platform.

Nothing here reads the network. `cargo about` runs with `--locked
--offline` (run `cargo fetch --locked` first on a machine that has not
downloaded the crates), and every text that does not come from a crate is
a file under `tools/notices/`, checked against its recorded SHA-256.

    python3 tools/generate_notices.py              write the file
    python3 tools/generate_notices.py --check      regenerate and compare
    python3 tools/generate_notices.py --check-std  compare the standard
                                                   library's crates with the
                                                   list its section rests on
                                                   (--every-target: and fail
                                                   if a target is missing)

It needs Python 3.11 or newer, for `tomllib`, and `cargo-about` at the
version CONTRIBUTING.md names. docs/DISTRIBUTION.md, "Third-party notices",
says what the file is for and how each kind of entry is decided.
"""

from __future__ import annotations

import sys

if sys.version_info < (3, 11):
    sys.exit(
        "tools/generate_notices.py needs Python 3.11 or newer (it reads TOML with the standard library's"
        f" tomllib); this is Python {sys.version_info.major}.{sys.version_info.minor}."
    )

import argparse
import hashlib
import json
import os
import re
import subprocess
import textwrap
import tomllib
from collections import defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
KEPT = ROOT / "tools" / "notices"
WIDTH = 78
RULE = "=" * WIDTH
THIN = "-" * WIDTH

LICENSE_NAMES = {
    "MIT": "MIT License",
    "Apache-2.0": "Apache License 2.0",
    "BSD-2-Clause": 'BSD 2-Clause "Simplified" License',
    "BSD-3-Clause": 'BSD 3-Clause "New" or "Revised" License',
    "ISC": "ISC License",
    "Zlib": "zlib License",
    "Unicode-3.0": "Unicode License v3",
    "MIT-0": "MIT No Attribution",
}

# Lines that a license template leaves for its user to fill in. A text that
# still has one names nobody.
TEMPLATE_LINE = re.compile(
    r"<year>|<copyright holders?>|<owner>|<name of author>|\[year\]|\[fullname\]"
    r"|\[yyyy\]|\[name of copyright owner\]|\{yyyy\}|\{name of copyright owner\}",
    re.IGNORECASE,
)
# Two licenses' own published texts end with an appendix on how to apply
# them, whose boilerplate has such a line: the Apache License 2.0 and the GNU
# Lesser General Public License 2.1. Inside a text that holds the appendix,
# by its heading, the line is part of the license as its steward publishes
# it. These are the only template lines allowed anywhere.
APPENDIX_LINES = {
    "APPENDIX: How to apply the Apache License to your work": re.compile(
        r"^\s*Copyright (\[yyyy\] \[name of copyright owner\]|\{yyyy\} \{name of copyright owner\})\s*$"
    ),
    "How to Apply These Terms to Your New Libraries": re.compile(
        r"^\s*Copyright \(C\) <year>\s+<name of author>\s*$"
    ),
}

# File names that mark license or notice material, at any depth of a crate.
# Rust sources are left out: `copying.rs` is code about copying.
MATERIAL_NAME = re.compile(
    r"^(licen[cs]es?|copying|copyright|notices?|authors|attribution|credits|patents"
    r"|unlicen[cs]e|contributors)([-_.].*)?$"
    r"|[-_.](licen[cs]e|notice|third-party)([-_.].*)?$",
    re.IGNORECASE,
)
NOT_MATERIAL_SUFFIX = (".rs", ".stderr")

# How to recognise the text of a license that a crate offers and was not
# taken under, so that the hundreds of such files need no entry each. Each
# test reads the text in lower case with its white space squeezed.
ALTERNATIVE_TEXT = {
    "Apache-2.0": lambda t: "apache license version 2.0, january 2004" in t
    or 'licensed under the apache license, version 2.0 (the "license")' in t,
    "LLVM-exception": lambda t: "llvm exceptions to the apache 2.0 license" in t,
    "Zlib": lambda t: "this software is provided 'as-is', without any express or implied warranty" in t,
    "Unlicense": lambda t: "this is free and unencumbered software released into the public domain" in t,
    "0BSD": lambda t: "permission to use, copy, modify, and/or distribute this software for any purpose"
    " with or without fee is hereby granted." in t
    and "provided that the above copyright notice" not in t,
    "CC0-1.0": lambda t: "cc0 1.0 universal" in t,
    "BSD-2-Clause": lambda t: "redistribution and use in source and binary forms" in t,
    "BSD-3-Clause": lambda t: "redistribution and use in source and binary forms" in t,
    "MIT": lambda t: "permission is hereby granted, free of charge, to any person obtaining a copy" in t
    and "the above copyright notice and this permission notice" in t,
    "MIT-0": lambda t: "permission is hereby granted, free of charge" in t
    and "the above copyright notice and this permission notice" not in t,
}

# A font is known by how its file begins, and by its name as well, so that
# one under an unusual name is still found.
FONT_SIGNATURES = (
    b"\x00\x01\x00\x00",  # TrueType outlines
    b"OTTO",  # OpenType with CFF outlines
    b"true",  # TrueType, as Apple wrote it
    b"typ1",  # Type 1 in an sfnt wrapper
    b"ttcf",  # a collection
    b"wOFF",
    b"wOF2",
    b"\x01fcp",  # PCF bitmap
    b"%!PS-AdobeFont",  # Type 1
    b"%!FontType",
    b"STARTFONT ",  # BDF bitmap
)
FONT_SUFFIXES = (
    ".ttf", ".otf", ".ttc", ".otc", ".otb", ".woff", ".woff2", ".pfb", ".pfa",
    ".bdf", ".pcf", ".fon", ".fnt", ".dfont", ".eot",
)  # fmt: skip


class Problems(Exception):
    """Everything that makes the notices wrong, reported together."""


def sha256(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def shown(path: Path) -> str:
    """A path as a message names it: from the repository's top where it can be."""
    try:
        return path.resolve().relative_to(ROOT).as_posix()
    except ValueError:
        return str(path)


def normalise(text: str) -> str:
    """LF line endings, no trailing spaces, no blank lines at either end."""
    lines = [line.rstrip() for line in text.replace("\r\n", "\n").replace("\r", "\n").split("\n")]
    while lines and not lines[0]:
        lines.pop(0)
    while lines and not lines[-1]:
        lines.pop()
    return "\n".join(lines) + "\n"


def squeeze(text: str) -> str:
    text = text.replace("‘", "'").replace("’", "'")
    return " ".join(text.lower().split())


def wrap(text: str) -> str:
    paragraphs = [" ".join(part.split()) for part in textwrap.dedent(text).strip().split("\n\n")]
    return "\n\n".join(textwrap.fill(part, WIDTH) for part in paragraphs)


def name_list(names: list[str]) -> str:
    """A wrapped list of `name version` pairs, never broken inside a pair."""
    joined = ", ".join(name.replace(" ", "\x00") for name in names)
    filled = textwrap.fill(joined, WIDTH, break_long_words=False, break_on_hyphens=False)
    return filled.replace("\x00", " ")


def count(number: int, noun: str) -> str:
    return f"{number} {noun}" if number == 1 else f"{number} {noun}s"


def run_cargo_about(config: Path, manifest: Path) -> dict:
    command = [
        "cargo", "about", "generate", "--locked", "--offline", "--all-features",
        "--config", str(config), "--manifest-path", str(manifest), "--format", "json",
    ]  # fmt: skip
    try:
        done = subprocess.run(command, capture_output=True, text=True)
    except FileNotFoundError:
        sys.exit("cargo was not found: this script runs `cargo about`.")
    if done.returncode != 0:
        sys.exit(
            f"`{' '.join(command[:3])}` failed with status {done.returncode}:\n{done.stderr.strip()}\n"
            "If it says there is no such command, install the pinned cargo-about (CONTRIBUTING.md, Setup)."
            " If it could not find a crate offline, run `cargo fetch --locked` first."
        )
    # At its default level the tool prints warnings and errors only: a crate
    # with no license field, a setting it does not know. Each is a reason
    # not to trust the listing.
    if done.stderr.strip():
        sys.exit(f"cargo about reported:\n{done.stderr.strip()}")
    return json.loads(done.stdout)


class Graph:
    """The crates of the builds, as `cargo-about` reports them."""

    def __init__(self, listing: dict):
        self.packages = {}
        for entry in listing["crates"]:
            package = entry["package"]
            self.packages[f"{package['name']} {package['version']}"] = package
        # (crate, license id) -> the texts found; None is the tool's
        # standard text, printed when it found none. That is the only case
        # in which it reports no file for a text.
        self.found: dict[tuple[str, str], list[str | None]] = defaultdict(list)
        for license in listing["licenses"]:
            fallback = license["source_path"] is None
            for user in license["used_by"]:
                key = f"{user['crate']['name']} {user['crate']['version']}"
                self.found[(key, license["id"])].append(None if fallback else license["text"])

    def root(self, crate: str) -> Path:
        return Path(self.packages[crate]["manifest_path"]).parent

    def expression_ids(self, crate: str) -> set[str]:
        words = re.findall(r"[A-Za-z0-9.+-]+", self.packages[crate]["license"] or "")
        return {word for word in words if word not in ("OR", "AND", "WITH")}

    def published_commit(self, crate: str) -> str | None:
        info = self.root(crate) / ".cargo_vcs_info.json"
        if not info.is_file():
            return None
        return json.loads(info.read_text())["git"]["sha1"]


def read_checked(path: Path, expected: str, what: str, problems: list[str]) -> str | None:
    if not path.is_file():
        problems.append(f"{what}: {shown(path)} does not exist")
        return None
    data = path.read_bytes()
    if sha256(data) != expected:
        problems.append(f"{what}: {shown(path)} has SHA-256 {sha256(data)}, and notices.toml records {expected}")
        return None
    return data.decode("utf-8")


def check_template_lines(text: str, what: str, problems: list[str]) -> None:
    allowed = [line for heading, line in APPENDIX_LINES.items() if heading in text]
    for number, line in enumerate(text.split("\n"), 1):
        if not TEMPLATE_LINE.search(line):
            continue
        if any(pattern.match(line) for pattern in allowed):
            continue
        problems.append(f"{what}: line {number} is an unfilled template line: {line.strip()!r}")


def known_targets() -> set[str]:
    """Every target triple this compiler knows, installed or not."""
    try:
        listed = subprocess.run(["rustc", "--print", "target-list"], capture_output=True, text=True, check=True)
    except (FileNotFoundError, subprocess.CalledProcessError) as error:
        sys.exit(f"`rustc --print target-list` did not run, so the targets cannot be checked: {error}")
    return set(listed.stdout.split())


def check_configurations_agree(about: dict, deny_path: Path, problems: list[str]) -> None:
    """`about.toml` and `deny.toml` each list the licenses and the targets.

    Both lists of targets are also held to the triples the compiler knows.
    A misspelled one is not an error to either tool: each reads the graph
    as if that platform were not there, reports success, and leaves the
    platform's own crates unread. The same slip in both files would pass
    the comparison too.
    """
    if not deny_path.is_file():
        problems.append(f"{shown(deny_path)} does not exist, so about.toml cannot be compared with it")
        return
    deny = tomllib.loads(deny_path.read_text())
    pairs = [
        ("accepted licenses", about.get("accepted", []), deny.get("licenses", {}).get("allow", [])),
        ("targets", about.get("targets", []), deny.get("graph", {}).get("targets", [])),
    ]
    known = known_targets()
    for file_name, targets in (("about.toml", pairs[1][1]), (shown(deny_path), pairs[1][2])):
        for target in sorted(set(targets) - known):
            problems.append(
                f"{file_name} names the target {target!r}, which `rustc --print target-list` does not have."
                " A target the tools do not know is read as no platform at all, without an error."
            )
    for name, ours, theirs in pairs:
        if sorted(ours) != sorted(theirs):
            only_about = sorted(set(ours) - set(theirs))
            only_deny = sorted(set(theirs) - set(ours))
            problems.append(
                f"about.toml and deny.toml disagree on the {name}: only in about.toml {only_about},"
                f" only in deny.toml {only_deny}. Change both in the same pull request."
            )


def build(args: argparse.Namespace) -> str:
    problems: list[str] = []
    about = tomllib.loads(args.config.read_text())
    table = tomllib.loads(args.table.read_text())
    kept = args.table.parent
    check_configurations_agree(about, args.deny, problems)
    # A wrong configuration makes everything read after it wrong as well:
    # with a platform missing, entries for its crates look stale. Stop here,
    # so that nobody is told to remove them.
    if problems:
        raise Problems("\n".join(f"- {problem}" for problem in problems))

    listing = json.loads(args.listing.read_text()) if args.listing else run_cargo_about(args.config, args.manifest)
    graph = Graph(listing)

    def crates_of(entry: dict, kind: str) -> list[str]:
        for name in entry["crates"]:
            if name not in graph.packages:
                problems.append(f"notices.toml [[{kind}]] names {name}, which is in no build: remove it")
        return [name for name in entry["crates"] if name in graph.packages]

    # crate -> SHA-256 of every one of its own files that is accounted for.
    accounted: dict[str, set[str]] = defaultdict(set)
    # (license a crate is listed under, text) -> the crates listed there.
    groups: dict[tuple[str, str], set[str]] = defaultdict(set)
    listed_under: dict[str, set[str]] = defaultdict(set)

    def source_text(entry: dict, crate: str, what: str) -> str | None:
        origin = entry["from"]
        if origin == "crate":
            text = read_checked(graph.root(crate) / entry["path"], entry["sha256"], what, problems)
            if text is not None:
                accounted[crate].add(entry["sha256"])
            return text
        if origin == "sibling":
            sibling = entry["sibling"]
            if sibling not in graph.packages:
                problems.append(f"{what}: the sibling {sibling} is in no build")
                return None
            ours, theirs = graph.published_commit(crate), graph.published_commit(sibling)
            if ours is None or ours != theirs:
                problems.append(f"{what}: {crate} was published from {ours} and {sibling} from {theirs}")
                return None
            return read_checked(graph.root(sibling) / entry["path"], entry["sha256"], what, problems)
        if origin == "kept":
            return read_checked(kept / entry["path"], entry["sha256"], what, problems)
        problems.append(f"{what}: unknown source {origin!r}")
        return None

    # 1. The texts the tool found, less the ones notices.toml drops.
    drops = {}
    for entry in table.get("drop", []):
        for crate in crates_of(entry, "drop"):
            drops[(crate, entry["sha256"])] = entry
    used_drops = set()
    fallbacks: list[tuple[str, str]] = []
    for (crate, license_id), texts in sorted(graph.found.items()):
        for text in texts:
            if text is None:
                fallbacks.append((crate, license_id))
                continue
            digest = sha256(text.encode("utf-8"))
            accounted[crate].add(digest)
            if (crate, digest) in drops:
                used_drops.add((crate, digest))
                continue
            check_template_lines(text, f"{crate}, the {license_id} text with SHA-256 {digest[:12]}", problems)
            groups[(license_id, normalise(text))].add(crate)
            listed_under[crate].add(license_id)
    for crate, digest in sorted(set(drops) - used_drops):
        problems.append(f"notices.toml [[drop]] for {crate} ({digest[:12]}) matches no text: remove it")

    # 2. Every crate the tool gave a standard text has to be settled.
    settlements = {}
    for entry in table.get("settle", []):
        for crate in crates_of(entry, "settle"):
            settlements[(crate, entry["license"])] = entry
    used_settlements = set()
    license_terms: dict[str, str | None] = {}
    for crate, license_id in fallbacks:
        entry = settlements.get((crate, license_id))
        if entry is None:
            problems.append(
                f"{crate}: cargo-about found no {license_id} text and would print the standard one with a blank"
                " copyright line. Find the crate's own text and add a [[settle]] entry to"
                " tools/notices/notices.toml; the top of that file says how."
            )
            continue
        used_settlements.add((crate, license_id))
        what = f"[[settle]] {crate}"
        shown_as = entry.get("list_as", license_id)
        if entry["from"] == "declared":
            if license_id not in license_terms:
                terms = table["terms"][license_id]
                license_terms[license_id] = read_checked(kept / terms["path"], terms["sha256"], what, problems)
            if license_terms[license_id] is None:
                continue
            text = wrap(entry["statement"]) + "\n\n" + license_terms[license_id]
        else:
            text = source_text(entry, crate, what)
            if text is None:
                continue
        check_template_lines(text, what, problems)
        groups[(shown_as, normalise(text))].add(crate)
        listed_under[crate].add(shown_as)
    for crate, license_id in sorted(set(settlements) - used_settlements):
        problems.append(f"notices.toml [[settle]] for {crate} ({license_id}) is not needed any more: remove it")

    # 3. Further notices that crates carry, which the tool leaves out.
    extras: dict[str, tuple[dict, set[str]]] = {}
    for entry in table.get("extra", []):
        for crate in crates_of(entry, "extra"):
            what = f"[[extra]] {crate} {entry['path']}"
            text = source_text(entry, crate, what)
            if text is None:
                continue
            check_template_lines(text, what, problems)
            extras.setdefault(normalise(text), (entry, set()))[1].add(crate)
    for entry in table.get("unprinted", []):
        for crate in crates_of(entry, "unprinted"):
            path = graph.root(crate) / entry["path"]
            if read_checked(path, entry["sha256"], f"[[unprinted]] {crate}", problems) is not None:
                accounted[crate].add(entry["sha256"])
    # A part written by hand from files in crates names them. If one has
    # changed, or its crate has left the builds, the part describes
    # something that is no longer there, and only a reader can say what.
    for section in table.get("section", []):
        for source in section.get("rests_on", []):
            crate, what = source["crate"], f"[[section]] {section['title']}"
            if crate not in graph.packages:
                problems.append(
                    f"{what} was written from {source['path']} of {crate}, which is in no build. Read"
                    f" tools/notices/{section['path']} again against the crate that is, then correct `rests_on`."
                )
            elif read_checked(graph.root(crate) / source["path"], source["sha256"], what, problems) is None:
                problems.append(
                    f"{what} was written from that file. Read tools/notices/{section['path']} again against"
                    " it, correct the part, then record the file's new checksum."
                )
            else:
                accounted[crate].add(source["sha256"])

    # 4. Every license-like file of every crate is accounted for, and
    # 5. every font file in a crate is known.
    fonts_found = {}
    for crate in sorted(graph.packages):
        root = graph.root(crate)
        offered = graph.expression_ids(crate) - listed_under[crate]
        for folder, folders, files in os.walk(root):
            folders.sort()
            in_licenses_folder = "LICENSES" in Path(folder).relative_to(root).parts
            for name in sorted(files):
                path = Path(folder, name)
                relative = path.relative_to(root).as_posix()
                with path.open("rb") as handle:
                    head = handle.read(16)
                if head.startswith(FONT_SIGNATURES) or name.lower().endswith(FONT_SUFFIXES):
                    fonts_found[(crate, relative)] = sha256(path.read_bytes())
                if not (MATERIAL_NAME.search(name) or in_licenses_folder) or name.endswith(NOT_MATERIAL_SUFFIX):
                    continue
                data = path.read_bytes()
                if sha256(data) in accounted[crate]:
                    continue
                try:
                    squeezed = squeeze(data.decode("utf-8"))
                except UnicodeDecodeError:
                    squeezed = ""
                if any(ALTERNATIVE_TEXT[name](squeezed) for name in offered if name in ALTERNATIVE_TEXT):
                    continue
                problems.append(
                    f"{crate}: {relative} looks like license or notice material and is neither printed nor"
                    " explained. Read it, then add it to tools/notices/notices.toml as [[extra]] (to print it)"
                    " or [[unprinted]] (with the reason it is left out)."
                )
    fonts_listed = {(font["crate"], font["path"]): font for font in table.get("font", [])}
    for crate, relative in sorted(set(fonts_found) - set(fonts_listed)):
        problems.append(
            f"{crate}: {relative} is a font file that tools/notices/notices.toml does not list. Find out whether"
            " a build embeds it. If one does, its license belongs in the notices; either way add a [[font]] entry."
        )
    for key, font in sorted(fonts_listed.items()):
        if key not in fonts_found:
            problems.append(f"notices.toml [[font]] {key[0]} {key[1]} is not there any more: remove the entry")
        elif fonts_found[key] != font["sha256"]:
            problems.append(
                f"notices.toml [[font]] {key[0]} {key[1]} has changed: its SHA-256 is now {fonts_found[key]}."
                " Check that its license still applies before recording the new one."
            )

    # 6. The parts that are not crates.
    font_parts = []
    for font in table.get("font", []):
        if not font["embedded"]:
            continue
        what = f"[[font]] {font['title']}"
        text = read_checked(kept / font["text"], font["text_sha256"], what, problems)
        if text is not None:
            check_template_lines(text, what, problems)
            font_parts.append((font, normalise(text)))
    hand_parts = []
    for section in table.get("section", []):
        what = f"[[section]] {section['title']}"
        text = read_checked(kept / section["path"], section["sha256"], what, problems)
        if text is not None:
            check_template_lines(text, what, problems)
            hand_parts.append((section["title"], normalise(text)))

    by_license: dict[str, list[tuple[list[str], str]]] = defaultdict(list)
    for (license_id, text), crates in groups.items():
        by_license[license_id].append((sorted(crates), text))
    order = list(about["accepted"])
    for license_id in sorted(set(by_license) - set(order)):
        problems.append(f"a crate is listed under {license_id}, which about.toml does not accept")

    if problems:
        raise Problems("\n".join(f"- {problem}" for problem in problems))

    # 7. Write it. Every order below is this script's own: the tool's
    # depends on which thread finished first.
    out: list[str] = [RULE, "THIRD-PARTY NOTICES FOR GO TOGETHER", RULE, "", wrap(table["opening"]), ""]
    out += ["Contents", "", f"  Part 1. Rust crates ({len(graph.packages)})"]
    for license_id in order:
        if license_id in by_license:
            by_license[license_id].sort()
            crates = {crate for names, _ in by_license[license_id] for crate in names}
            texts = len(by_license[license_id])
            out.append(f"      {LICENSE_NAMES[license_id]}: {count(len(crates), 'crate')}, {count(texts, 'text')}")
    out.append(f"      Further notices that crates carry: {count(len(extras), 'text')}")
    out.append(f"  Part 2. Fonts ({len(font_parts)})")
    for number, (title, _) in enumerate(hand_parts, 3):
        out.append(f"  Part {number}. {title}")
    out.append("")

    out += ["", RULE, f"PART 1. RUST CRATES ({len(graph.packages)})", RULE, "", wrap(table["crates_intro"])]
    for license_id in order:
        if license_id not in by_license:
            continue
        out += ["", RULE, f"{LICENSE_NAMES[license_id]} ({license_id})", RULE]
        for crates, text in by_license[license_id]:
            out += ["", THIN, name_list(crates), THIN, "", text.rstrip("\n")]
    out += ["", RULE, "Further notices that crates carry", RULE, "", wrap(table["extras_intro"])]
    for text, (entry, crates) in sorted(extras.items(), key=lambda item: (sorted(item[1][1]), item[1][0]["path"])):
        file_name = entry["path"].rsplit("/", 1)[-1]
        out += ["", THIN, name_list(sorted(crates)), f"(the file {file_name})", THIN, "", text.rstrip("\n")]

    out += ["", "", RULE, "PART 2. FONTS", RULE, "", wrap(table["fonts_intro"])]
    for font, text in font_parts:
        out += ["", THIN, font["title"], THIN, "", wrap(font["about"]), "", text.rstrip("\n")]
    for number, (title, text) in enumerate(hand_parts, 3):
        out += ["", "", RULE, f"PART {number}. {title.upper()}", RULE, "", text.rstrip("\n")]

    result = "\n".join(out) + "\n"
    if "\r" in result:
        raise Problems("- the result has a carriage return in it")
    return result


def check_std(args: argparse.Namespace) -> int:
    """Compare the crates the standard library is built from with the list
    that the hand-written part of the notices was written against.

    The toolchain keeps one compiled library per crate, for each target it
    has installed, and their names are all this reads. A name that is not
    on the list means the standard library has gained a part that the
    section has not considered. It cannot see a notice change inside a
    crate that keeps its name.
    """
    about = tomllib.loads(args.config.read_text())
    known = set(tomllib.loads(args.table.read_text())["std"]["crates"])
    rustc = subprocess.run(["rustc", "--print", "sysroot"], capture_output=True, text=True, check=True)
    sysroot = Path(rustc.stdout.strip())
    seen: set[str] = set()
    read, missing = [], []
    for target in about["targets"]:
        folder = sysroot / "lib" / "rustlib" / target / "lib"
        names = {path.name[3:].rsplit("-", 1)[0] for path in folder.glob("lib*.rlib")} if folder.is_dir() else set()
        if not names:
            missing.append(target)
            continue
        read.append(target)
        seen |= names
    if not read:
        print("None of about.toml's targets is installed in this toolchain: nothing to compare.", file=sys.stderr)
        return 1
    print(f"Read the standard library's crates for: {', '.join(read)}.")
    failed = False
    if missing:
        print(f"Not installed here, so not read: {', '.join(missing)}.")
        if args.every_target:
            failed = True
            print("--every-target was given, so that is a failure: `rustup target add` them.", file=sys.stderr)
    for name in sorted(seen - known):
        failed = True
        print(
            f"The standard library is built from `{name}`, which tools/notices/notices.toml does not list. Find what"
            " it is and under what notice, bring tools/notices/sections/rust-std.txt up to date, then add the name.",
            file=sys.stderr,
        )
    # Only with every target read is a name that nothing has a stale one.
    if not missing:
        for name in sorted(known - seen):
            failed = True
            print(
                f"tools/notices/notices.toml lists `{name}`, which the standard library is no longer built from."
                " Bring tools/notices/sections/rust-std.txt up to date, then remove the name.",
                file=sys.stderr,
            )
    if not failed:
        print("The standard library is built from the crates its section was written against.")
    return 1 if failed else 0


def main() -> int:
    parser = argparse.ArgumentParser(
        description="Write or verify THIRD-PARTY-NOTICES.txt.",
        epilog="With no option, the file is written. See the top of this script for what it refuses and why.",
    )
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument(
        "--check",
        action="store_true",
        help="regenerate, compare with the file, and exit 1 if it is stale",
    )
    mode.add_argument(
        "--check-std",
        action="store_true",
        help="compare the crates the installed standard library is built from with the list in notices.toml",
    )
    parser.add_argument(
        "--every-target",
        action="store_true",
        help="with --check-std: fail if the toolchain lacks one of about.toml's targets",
    )
    parser.add_argument("--manifest-path", dest="manifest", type=Path, default=ROOT / "Cargo.toml")
    parser.add_argument("--config", type=Path, default=ROOT / "about.toml")
    parser.add_argument("--deny", type=Path, default=ROOT / "deny.toml")
    parser.add_argument("--table", type=Path, default=KEPT / "notices.toml")
    parser.add_argument("--output", type=Path, default=ROOT / "THIRD-PARTY-NOTICES.txt")
    parser.add_argument("--listing", type=Path, help="read cargo-about's JSON from this file instead of running it")
    args = parser.parse_args()
    if args.check_std:
        return check_std(args)
    try:
        text = build(args)
    except Problems as problems:
        print(f"The third-party notices cannot be written:\n{problems}", file=sys.stderr)
        return 1
    data = text.encode("utf-8")
    if args.check:
        if not args.output.is_file():
            print(f"{shown(args.output)} does not exist: run `python3 tools/generate_notices.py`.", file=sys.stderr)
            return 1
        if args.output.read_bytes() != data:
            print(
                f"{shown(args.output)} is out of date: run `python3 tools/generate_notices.py`, read what changed,"
                " and commit the result.",
                file=sys.stderr,
            )
            return 1
        print(f"{shown(args.output)} is up to date.")
        return 0
    args.output.write_bytes(data)
    print(f"wrote {shown(args.output)}: {len(data)} bytes")
    return 0


if __name__ == "__main__":
    sys.exit(main())
