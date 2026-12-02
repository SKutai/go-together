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
  and a text kept from a crate's repository has to come from the commit
  that version of the crate was published from;
- no text may carry a field that a license template leaves to be filled
  in, wherever the text came from: a list of the spellings templates are
  known to use, not a proof;
- every file in a crate that is named like license or notice material has
  to be printed or be listed in `notices.toml` with the reason it is left
  out, because the tool prints the chosen license's text and drops
  everything else. One kind of file needs no entry: the whole Apache
  License and nothing else, at the top of a crate that offers it and was
  taken under another license;
- a file that is left out has to be printed after all when it carries a
  copyright line that nothing printed for its crate carries: a crate's
  only copyright line can be in the text of a license it was not taken
  under;
- a notice that a crate needs and does not carry is asked for by the
  crate's name, so that the need outlives the version it was first met for;
- every crate has to be printed under each license the tool took it
  under, and under none that its manifest does not offer;
- every font file in a crate has to be listed in `notices.toml`, so that a
  dependency cannot start embedding one unnoticed;
- a part of the notices written by hand from files in crates has to name
  them, each with its SHA-256, so that a crate's upgrade cannot change one
  under a part that still describes the old file;
- `about.toml` and `deny.toml` have to name the same licenses and targets,
  and every target has to be one the compiler knows: a misspelled one is no
  error to either tool, which then reads the graph without that platform;
- `cargo-about` has to be the version the file was written with.

The file is UTF-8 and begins with a byte-order mark, which is what makes a
browser read it as UTF-8 when a server sends it as plain text and names no
character set.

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
    python3 tools/generate_notices.py --print-targets
                                                   the targets of about.toml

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
# The version of `cargo-about` the committed file was written with. Another
# version can find or recognise license texts differently, so the script
# asks which one is installed before it compares anything.
CARGO_ABOUT = "0.9.3"
# The file begins with a UTF-8 byte-order mark. A `.txt` has nowhere else to
# say how it is encoded, and a browser given one as plain text with no
# character set reads it as Windows-1252 without the mark: every copyright
# sign and accented letter in other people's names then comes out wrong.
BOM = "\ufeff"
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

# A field that a license template leaves for its user to fill in: a year, a
# name or a notice, in angle, square or curly brackets. A text that still
# has one names nobody. This is a list of the words templates are known to
# use, not a proof that a text has been filled in: a template with a field
# of its own invention gets past it. An address in angle brackets is not a
# field.
TEMPLATE_FIELD = re.compile(
    r"[<\[{]\s*(?:"
    r"years?|yyyy|dates?"
    r"|(?:full ?)?names?(?: of (?:the )?(?:authors?|copyright (?:owner|holder)s?))?"
    r"|(?:copyright )?(?:owner|holder)s?|copyright (?:notice|years?|dates?)"
    r"|authors?|organi[sz]ation|company"
    r")\s*[>\]}]"
    r"|(?-i:Copyright(?: \([cC]\)| ©)? (?:YEAR|YYYY)\b)",
    re.IGNORECASE,
)
# Two licenses' own published texts end with an appendix on how to apply
# them, whose boilerplate has such a line: the Apache License 2.0 and the GNU
# Lesser General Public License 2.1. There the line is part of the license as
# its steward publishes it, and it is the only place a template field is
# allowed: the line itself, after the appendix's heading, with the words the
# appendix puts after it on the next line that is not blank.
APPENDIX_LINES = (
    (
        "APPENDIX: How to apply the Apache License to your work",
        re.compile(r"^\s*Copyright (\[yyyy\] \[name of copyright owner\]|\{yyyy\} \{name of copyright owner\})\s*$"),
        "Licensed under the Apache License, Version 2.0",
    ),
    (
        "How to Apply These Terms to Your New Libraries",
        re.compile(r"^\s*Copyright \(C\) <year>\s+<name of author>\s*$"),
        "This library is free software; you can redistribute it",
    ),
)

# A line that names who holds the copyright: "Copyright" at its start, after
# any comment marks, or "(c)" or the sign with a year. The words a license's
# own sentences begin with ("Copyright notice", "Copyright holders") are not
# such a line, and neither is one that a template still leaves to fill in.
COPYRIGHT_LINE = re.compile(
    r"^[\s/*#;>-]*(?:Copyright\b(?! (?:notice|holders?|owners?|license|law|and|or)\b)"
    r"|\([cC]\) ?[12]\d{3}|© ?[12]\d{3})"
)


def names_a_holder(text: str) -> bool:
    """Whether a text carries a copyright line that is filled in."""
    return any(COPYRIGHT_LINE.match(line) and not TEMPLATE_FIELD.search(line) for line in text.split("\n"))


# Names that mark license or notice material, at any depth of a crate. A
# file's name is split at its dots, dashes, underscores and spaces, and one
# of these words among the pieces is enough; so is any file in a folder
# named for such material. Rust sources are left out: `copying.rs` is code
# about copying.
MATERIAL_WORDS = frozenset(
    "license licence licenses licences licensing copying copyright copyrights notice notices"
    " authors attribution attributions credits patents unlicense unlicence contributors"
    " legal ofl eula thirdparty acknowledgements acknowledgments".split()
)
MATERIAL_FOLDERS = frozenset(("licenses", "licences", "license", "licence", "legal", "notices"))
NOT_MATERIAL_SUFFIX = (".rs", ".stderr")


def is_material(name: str, folders: tuple[str, ...]) -> bool:
    """Whether a file's name, or a folder it lies in, marks it as license or notice material."""
    lowered = name.lower()
    if lowered.endswith(NOT_MATERIAL_SUFFIX):
        return False
    if any(folder.lower() in MATERIAL_FOLDERS for folder in folders):
        return True
    if "third-party" in lowered or "third_party" in lowered:
        return True
    return not MATERIAL_WORDS.isdisjoint(re.split(r"[-_. ]+", lowered))


def apache_recogniser(standard: str):
    """A test for "this file is the Apache License 2.0 and nothing else".

    Most crates offer that license beside the one they are taken under, and
    ship its text, so hundreds of files would otherwise each want an entry
    saying so. The test is of the whole text, in lower case with its white
    space squeezed, against the license as its steward publishes it. Three
    things may differ, because they differ among honest copies: the address
    is written with http or https, the appendix's brackets are square or
    curly, and the appendix's copyright line is filled in or not, with up
    to a hundred characters and no sentence ending inside them. The
    appendix may be absent, and a file may be the appendix's notice alone,
    with or without a copyright line above it.

    A file that holds anything more - a second license, the notices of
    other people's code, a sentence of its own - does not pass, and has to
    be printed or explained in the table like any other.

    The test answers None for a text that is not the license, and otherwise
    the copyright line the text fills in, or "" when it fills in none. That
    line can be the only place a crate names its copyright holder.
    """
    text = squeeze(standard)
    head = "apache license version 2.0, january 2004 http://www.apache.org/licenses/ "
    end = "end of terms and conditions"
    line = "copyright [yyyy] [name of copyright owner] "
    if not text.startswith(head) or text.count(end) != 1 or text.count(line) != 1:
        raise Problems(
            "- the kept Apache License 2.0 is not laid out as the script expects, so nothing can be compared with it"
        )
    terms = text[len(head) : text.index(end) + len(end)]
    appendix = text[text.index(end) + len(end) :].strip()
    intro, notice = appendix[: appendix.index(line)], appendix[appendix.index(line) + len(line) :]

    def allowing(piece: str) -> str:
        pattern = re.escape(piece)
        pattern = pattern.replace(re.escape("http://www.apache.org/"), r"https?://www\.apache\.org/")
        return pattern.replace(re.escape('brackets "[]"'), r'brackets "(?:\[\]|\{\})"')

    # A copyright line as people fill it in: short, and one statement, which
    # may end with a full stop.
    owner = r"(?P<owner>copyright (?:(?!\. )(?!licensed under the apache license).){1,100}?\.?) "
    whole = re.compile(allowing(head + terms) + "(?: " + allowing(intro) + owner + allowing(notice) + ")?")
    alone = re.compile("(?:" + owner + ")?" + allowing(notice))

    def test(squeezed: str) -> str | None:
        found = whole.fullmatch(squeezed) or alone.fullmatch(squeezed)
        if found is None:
            return None
        line = found.group("owner") or ""
        return "" if TEMPLATE_FIELD.search(line) else line

    return test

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
    """Lower case, typewriter quotes, every run of white space one space."""
    for curly, plain in (("‘", "'"), ("’", "'"), ("“", '"'), ("”", '"')):
        text = text.replace(curly, plain)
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
        version = subprocess.run(["cargo", "about", "--version"], capture_output=True, text=True, encoding="utf-8")
    except FileNotFoundError:
        sys.exit("cargo was not found: this script runs `cargo about`.")
    installed = version.stdout.split()[-1] if version.returncode == 0 and version.stdout.split() else None
    if installed != CARGO_ABOUT:
        sys.exit(
            f"The notices are written with cargo-about {CARGO_ABOUT}, and "
            + (f"this is cargo-about {installed}." if installed else "`cargo about --version` did not run.")
            + f" Install the pinned one: `cargo install cargo-about --locked --features cli --version {CARGO_ABOUT}`."
            " Another version can find or recognise license texts differently, so its listing is not compared"
            " with the committed file; a difference would not mean the file is out of date."
        )
    done = subprocess.run(command, capture_output=True, text=True, encoding="utf-8")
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
        return json.loads(info.read_text(encoding="utf-8"))["git"]["sha1"]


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
    lines = text.split("\n")
    for index, line in enumerate(lines):
        if not TEMPLATE_FIELD.search(line):
            continue
        following = next((later.strip() for later in lines[index + 1 :] if later.strip()), "")
        before = "\n".join(lines[:index])
        if any(
            pattern.match(line) and heading in before and following.startswith(follows)
            for heading, pattern, follows in APPENDIX_LINES
        ):
            continue
        problems.append(f"{what}: line {index + 1} is an unfilled template line: {line.strip()!r}")


def known_targets() -> set[str]:
    """Every target triple this compiler knows, installed or not."""
    try:
        listed = subprocess.run(
            ["rustc", "--print", "target-list"], capture_output=True, text=True, encoding="utf-8", check=True
        )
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
    deny = tomllib.loads(deny_path.read_text(encoding="utf-8"))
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
    about = tomllib.loads(args.config.read_text(encoding="utf-8"))
    table = tomllib.loads(args.table.read_text(encoding="utf-8"))
    kept = args.table.parent
    check_configurations_agree(about, args.deny, problems)
    # A wrong configuration makes everything read after it wrong as well:
    # with a platform missing, entries for its crates look stale. Stop here,
    # so that nobody is told to remove them.
    if problems:
        raise Problems("\n".join(f"- {problem}" for problem in problems))

    if args.listing:
        listing = json.loads(args.listing.read_text(encoding="utf-8"))
    else:
        listing = run_cargo_about(args.config, args.manifest)
    graph = Graph(listing)

    def crates_of(entry: dict, kind: str) -> list[str]:
        for name in entry["crates"]:
            if name not in graph.packages:
                problems.append(f"notices.toml [[{kind}]] names {name}, which is in no build: remove it")
        return [name for name in entry["crates"] if name in graph.packages]

    # A license as its steward publishes it, where every work under it has
    # the same text: the Apache License 2.0.
    standard: dict[str, str | None] = {}
    for license_id, entry in table.get("standard", {}).items():
        what = f"[standard.{license_id}]"
        standard[license_id] = read_checked(kept / entry["path"], entry["sha256"], what, problems)
    if standard.get("Apache-2.0") is None:
        problems.append("notices.toml has no readable [standard.\"Apache-2.0\"] text, which files are compared with")
        raise Problems("\n".join(f"- {problem}" for problem in problems))
    is_apache_text = apache_recogniser(standard["Apache-2.0"])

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
            # The checksum says the file is the one that was read. Only the
            # commit says it was read for this version of the crate.
            commit = graph.published_commit(crate)
            if commit is None or commit not in entry.get("source", ""):
                problems.append(
                    f"{what}: {crate} was published from commit {commit}, which the entry's `source` does not name."
                    " A kept file has to be read from the crate's repository at the commit this version was"
                    " published from: read it there, keep it, and record where it came from."
                )
                return None
            # The folder a kept file lies in is named for the commit it was
            # read at, so that `path` cannot point at another commit's copy.
            if f"@{commit[:12]}/" not in entry["path"]:
                problems.append(
                    f"{what}: `source` names commit {commit[:12]}, and `path` ({entry['path']}) is not in a folder"
                    " named for it. Keep the file under tools/notices/upstream/<owner>__<repository>@<first twelve"
                    " digits of the commit>/."
                )
                return None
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
    failed_settlements: set[tuple[str, str]] = set()
    # (crate, license the tool chose) -> the license the crate is printed under.
    wanted: dict[tuple[str, str], str] = {}
    license_terms: dict[str, str | None] = {}
    # license -> statement -> the crates that statement is about.
    under_standard: dict[str, dict[str, set[str]]] = defaultdict(lambda: defaultdict(set))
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
        wanted[(crate, license_id)] = shown_as
        # Reported below if anything stops this entry, so that the crate's
        # missing text is not put down to something else as well.
        failed_settlements.add((crate, license_id))
        if shown_as not in graph.expression_ids(crate):
            problems.append(
                f"{what}: `list_as` puts the crate under {shown_as}, which its manifest"
                f" ({graph.packages[crate]['license']}) does not offer"
            )
            continue
        if entry["from"] == "license":
            # One group for all of them, so that the license is printed once:
            # each entry's statement, then why they are here, then the text.
            if standard.get(shown_as) is None:
                problems.append(f"{what}: notices.toml holds no [standard.{shown_as}] text to print")
                continue
            under_standard[shown_as][wrap(entry["statement"])].add(crate)
            listed_under[crate].add(shown_as)
            failed_settlements.discard((crate, license_id))
            continue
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
        failed_settlements.discard((crate, license_id))
    for crate, license_id in sorted(set(settlements) - used_settlements):
        problems.append(f"notices.toml [[settle]] for {crate} ({license_id}) is not needed any more: remove it")
    for license_id, statements in under_standard.items():
        note = wrap(table["standard"][license_id]["listed_note"])
        text = "\n\n".join(sorted(statements, key=lambda statement: sorted(statements[statement]))) + "\n\n" + note
        crates = set().union(*statements.values())
        groups[(license_id, normalise(text + "\n\n" + standard[license_id]))] |= crates

    # 3. Further notices that belong with crates, which the tool leaves out.
    extras: dict[str, tuple[dict, set[str]]] = {}
    printed_extra: set[tuple[str, str]] = set()
    for entry in table.get("extra", []):
        for crate in crates_of(entry, "extra"):
            what = f"[[extra]] {crate} {entry['path']}"
            text = source_text(entry, crate, what)
            if text is None:
                continue
            check_template_lines(text, what, problems)
            extras.setdefault(normalise(text), (entry, set()))[1].add(crate)
            printed_extra.add((crate, entry["path"].rsplit("/", 1)[-1]))
    # A notice that a crate needs and does not carry is in no crate's folder,
    # so the rule below, which asks about every file a crate holds, never
    # asks for it. What remembers it is this table, which names crates
    # without a version: when a crate moves on, its old [[extra]] entry goes
    # stale and is removed, and this still asks for the notice.
    versions: dict[str, list[str]] = defaultdict(list)
    for crate, package in graph.packages.items():
        versions[package["name"]].append(crate)
    for need in table.get("needs", []):
        for name in need["crates"]:
            if name not in versions:
                problems.append(
                    f"notices.toml [[needs]] {need['file']} names {name}, which is in no build: remove the name"
                )
            for crate in sorted(versions.get(name, [])):
                if (crate, need["file"]) not in printed_extra:
                    problems.append(
                        f"{crate} needs the notice {need['file']}, which the crate does not carry. {need['reason']}"
                        " Read the file in the crate's repository at the commit this version was published from,"
                        " keep it under tools/notices/upstream/, and add an [[extra]] entry for it. If this"
                        " version no longer needs it, remove the crate's name from that [[needs]] entry."
                    )
    # crate -> SHA-256 of a file left out on purpose -> the entry that says so.
    left_out: dict[str, dict[str, dict]] = defaultdict(dict)
    for entry in table.get("unprinted", []):
        for crate in crates_of(entry, "unprinted"):
            path = graph.root(crate) / entry["path"]
            if read_checked(path, entry["sha256"], f"[[unprinted]] {crate}", problems) is not None:
                left_out[crate][entry["sha256"]] = entry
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

    # What is printed for each crate, and whether any of it names a
    # copyright holder. A file of the crate that is left out may be the only
    # place the crate names one.
    names_holder: set[str] = set()
    printed_for: dict[str, list[str]] = defaultdict(list)
    for (_, text), crates in groups.items():
        for crate in crates:
            printed_for[crate].append(text)
        if names_a_holder(text):
            names_holder |= crates
    for text, (_, crates) in extras.items():
        for crate in crates:
            printed_for[crate].append(text)
        if names_a_holder(text):
            names_holder |= crates

    def words(line: str) -> str:
        """A copyright line with its signs and punctuation taken out, for comparing."""
        return " ".join(re.sub(r"[^a-z0-9]+", " ", re.sub(r"\(c\)|©", " ", line.lower())).split())

    def only_line(crate: str, relative: str, line: str) -> None:
        problems.append(
            f"{crate}: {relative} is left out, and it carries a copyright line ({line.strip()!r}) that nothing"
            " printed for the crate carries. Print it: add an [[extra]] entry for the file. If the file is"
            " listed as [[unprinted]] and the line is not the crate's own, say so there with"
            " `not_the_crates = true`."
        )

    # 4. Every license-like file of every crate is accounted for, and
    # 5. every font file in a crate is known.
    fonts_found = {}
    for crate in sorted(graph.packages):
        root = graph.root(crate)
        offered = graph.expression_ids(crate) - listed_under[crate]
        for folder, folders, files in os.walk(root):
            folders.sort()
            above = Path(folder).relative_to(root).parts
            for name in sorted(files):
                path = Path(folder, name)
                relative = path.relative_to(root).as_posix()
                with path.open("rb") as handle:
                    head = handle.read(16)
                if head.startswith(FONT_SIGNATURES) or name.lower().endswith(FONT_SUFFIXES):
                    fonts_found[(crate, relative)] = sha256(path.read_bytes())
                if not is_material(name, above):
                    continue
                data = path.read_bytes()
                digest = sha256(data)
                try:
                    text = data.decode("utf-8")
                except UnicodeDecodeError:
                    text = ""
                if digest in left_out[crate]:
                    # Left out on purpose. If it holds the only copyright
                    # line the crate ships, it is printed all the same.
                    line = next((each for each in text.split("\n") if names_a_holder(each)), None)
                    if line and crate not in names_holder and not left_out[crate][digest].get("not_the_crates"):
                        only_line(crate, relative, line)
                    continue
                if digest in accounted[crate]:
                    continue
                # The one kind of file passed without an entry: the whole
                # Apache License and nothing else, at the top of a crate
                # that offers it and was taken under another. Only its place
                # says whose license it is, the text being the same for
                # every work, so a copy deeper in the crate is not passed.
                filled = is_apache_text(squeeze(text)) if "Apache-2.0" in offered and not above else None
                if filled is not None:
                    # A copy that fills in the appendix names somebody. That
                    # is passed when the same line is printed for the crate.
                    if filled and not any(words(filled) in words(each) for each in printed_for[crate]):
                        only_line(crate, relative, filled)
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

    # Every crate is printed under each license the tool chose for it (two,
    # where its expression joins them with AND), and under none that its
    # manifest does not offer. A crate whose text is missing for a reason
    # already given above is not reported again.
    unsettled = {pair for pair in fallbacks if pair not in used_settlements}
    dropped = {crate for crate, _ in used_drops}
    for crate, license_id in sorted(graph.found):
        if (crate, license_id) in unsettled or (crate, license_id) in failed_settlements:
            continue
        if wanted.get((crate, license_id), license_id) not in listed_under[crate]:
            problems.append(
                f"{crate} has no {license_id} text printed, which its license ({graph.packages[crate]['license']})"
                " calls for"
                + (": a [[drop]] entry drops the only one found for it." if crate in dropped else ".")
                + " The contents list would still count the crate."
            )
    for crate in sorted(graph.packages):
        for license_id in sorted(listed_under[crate] - graph.expression_ids(crate)):
            problems.append(
                f"{crate} is listed under {license_id}, which its manifest ({graph.packages[crate]['license']})"
                " does not offer"
            )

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
    out.append(f"      Further notices that belong with crates: {count(len(extras), 'text')}")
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
    out += ["", RULE, "Further notices that belong with crates", RULE, "", wrap(table["extras_intro"])]
    for text, (entry, crates) in sorted(extras.items(), key=lambda item: (sorted(item[1][1]), item[1][0]["path"])):
        # A crate's own file is named by its path in the crate. A file that
        # only the repository holds is said to be that.
        file_name = entry["path"].rsplit("/", 1)[-1]
        if entry["from"] == "crate":
            label = f"(the file {entry['path']} in the crate)"
        elif len(crates) == 1:
            label = f"(the file {file_name} of the crate's repository, which the crate does not carry)"
        else:
            label = f"(the file {file_name} of the crates' repository, which the crates do not carry)"
        out += ["", THIN, name_list(sorted(crates)), wrap(label), THIN, "", text.rstrip("\n")]

    out += ["", "", RULE, "PART 2. FONTS", RULE, "", wrap(table["fonts_intro"])]
    for font, text in font_parts:
        out += ["", THIN, font["title"], THIN, "", wrap(font["about"]), "", text.rstrip("\n")]
    for number, (title, text) in enumerate(hand_parts, 3):
        out += ["", "", RULE, f"PART {number}. {title.upper()}", RULE, "", text.rstrip("\n")]

    result = "\n".join(out) + "\n"
    if "\r" in result:
        raise Problems("- the result has a carriage return in it")
    if BOM in result:
        raise Problems("- a text has a byte-order mark inside it, which belongs at the start of the file only")
    return BOM + result


def check_std(args: argparse.Namespace) -> int:
    """Compare the crates the standard library is built from with the list
    that the hand-written part of the notices was written against.

    The toolchain keeps one compiled library per crate, for each target it
    has installed, and their names are all this reads. A name that is not
    on the list means the standard library has gained a part that the
    section has not considered. A name on the list that no target has any
    more means the section may describe a part that is gone; that is only
    judged when every target was read, since a target left out may be the
    one that has it. It cannot see a notice change inside a crate that
    keeps its name, and it does not read the files beside the libraries
    that are not Rust's: the start files of the GNU Windows target.
    """
    about = tomllib.loads(args.config.read_text(encoding="utf-8"))
    known = set(tomllib.loads(args.table.read_text(encoding="utf-8"))["std"]["crates"])
    rustc = subprocess.run(
        ["rustc", "--print", "sysroot"], capture_output=True, text=True, encoding="utf-8", check=True
    )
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
    mode.add_argument(
        "--print-targets",
        action="store_true",
        help="print about.toml's targets on one line, for `rustup target add`",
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
    if args.print_targets:
        print(" ".join(tomllib.loads(args.config.read_text(encoding="utf-8"))["targets"]))
        return 0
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
