#!/usr/bin/env python3
"""Verify that a Trunk distribution is self-contained and itch.io-ready.

That includes holding no path of the machine that built it, which
`machine_paths.py` checks.
"""

from __future__ import annotations

import argparse
from html.parser import HTMLParser
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile
from urllib.parse import unquote, urlsplit

import machine_paths


RESOURCE_ATTRIBUTES = {
    # A link out of the page is held to the same rule as a resource: it may
    # only lead to a file of the distribution.
    "a": ("href",),
    "audio": ("src",),
    "embed": ("src",),
    "iframe": ("src",),
    "img": ("src", "srcset"),
    "input": ("src",),
    "link": ("href",),
    "object": ("data",),
    "script": ("src", "data-bindings", "data-wasm"),
    "source": ("src", "srcset"),
    "track": ("src",),
    "video": ("poster", "src"),
}
CSS_URL = re.compile(r"url\(\s*(['\"]?)(.*?)\1\s*\)", re.IGNORECASE)
JS_ROOT_URL = re.compile(
    r"(?:fetch|import|new\s+URL)\s*\(\s*(['\"])/(?!/)",
    re.IGNORECASE,
)
JS_NETWORK_URL = re.compile(
    r"(?:fetch|import|new\s+URL)\s*\(\s*(['\"])(?:https?:)?//",
    re.IGNORECASE,
)
# The page's icon: the one file a browser asks for that the game never loads
# itself, so nothing but this check would notice it missing.
FAVICON = "web/favicon.ico"
# The notices of everything in the build that the game's own license does
# not cover: generated at the repository's root, copied beside the page, and
# linked from it.
NOTICES = "THIRD-PARTY-NOTICES.txt"
BYTE_ORDER_MARK = b"\xef\xbb\xbf"
# The game's sounds, as the generator writes them into the repository. They
# are compiled into the WebAssembly, and no copy of them is uploaded beside it.
SOUNDS = "assets/audio"


def resource_candidates(value: str, attribute: str) -> list[str]:
    if attribute != "srcset":
        return [value]
    return [candidate.strip().split()[0] for candidate in value.split(",") if candidate.strip()]


def local_resource_path(url: str) -> str | None:
    value = url.strip()
    if not value or value.startswith("#"):
        return None
    if value.startswith(("/", "\\")):
        raise ValueError(f"root-absolute resource URL: {value}")

    parsed = urlsplit(value)
    if parsed.scheme or parsed.netloc:
        raise ValueError(f"network or scheme-qualified resource URL: {value}")
    return unquote(parsed.path)


class DistributionHTMLParser(HTMLParser):
    def __init__(self, document: Path, distribution: Path) -> None:
        super().__init__(convert_charrefs=True)
        self.document = document
        self.distribution = distribution
        self.errors: list[str] = []
        self.icons: list[str] = []
        # Every <a href> that leads to a file of the distribution, with the
        # tag's attributes: the path is relative to the distribution.
        self.links: dict[str, dict[str, str | None]] = {}

    def handle_starttag(
        self,
        tag: str,
        attrs: list[tuple[str, str | None]],
    ) -> None:
        attributes = {name.lower(): value for name, value in attrs}
        tag = tag.lower()

        if tag == "style":
            self.errors.append("inline <style> element")
        if "style" in attributes:
            self.errors.append(f"inline style attribute on <{tag}>")
        if tag == "script" and not attributes.get("src"):
            self.errors.append("inline <script> element")

        for attribute in RESOURCE_ATTRIBUTES.get(tag, ()):
            value = attributes.get(attribute)
            if value is None:
                continue
            for candidate in resource_candidates(value, attribute):
                try:
                    path = local_resource_path(candidate)
                except ValueError as error:
                    self.errors.append(str(error))
                    continue
                if path is None:
                    continue
                if tag == "link" and "icon" in (attributes.get("rel") or "").lower().split():
                    self.icons.append(path)

                resolved = (self.document.parent / path).resolve()
                try:
                    resolved.relative_to(self.distribution.resolve())
                except ValueError:
                    self.errors.append(f"resource escapes dist: {candidate}")
                    continue
                if not resolved.is_file():
                    self.errors.append(f"missing resource: {candidate}")
                elif tag == "a":
                    inside = resolved.relative_to(self.distribution.resolve())
                    self.links[inside.as_posix()] = attributes


def fail(errors: list[str]) -> None:
    if not errors:
        return
    for error in errors:
        print(f"error: {error}", file=sys.stderr)
    raise SystemExit(1)


def verify(distribution: Path, prove: bool) -> None:
    errors: list[str] = []
    if not distribution.is_dir():
        fail([f"distribution directory not found: {distribution}"])

    index = distribution / "index.html"
    if not index.is_file():
        errors.append("dist/index.html is missing")

    root_js = sorted(path for path in distribution.glob("*.js") if path.is_file())
    root_wasm = sorted(path for path in distribution.glob("*.wasm") if path.is_file())
    if not root_js:
        errors.append("no generated JavaScript file exists at the dist root")
    if not root_wasm:
        errors.append("no generated WebAssembly file exists at the dist root")

    repository = Path(__file__).resolve().parents[1]
    # The page requests no file for a sound: each is compiled into the
    # WebAssembly, so each must be found there byte for byte, and a sound
    # file in the distribution is one nothing reads.
    sounds = sorted((repository / SOUNDS).glob("*.wav"))
    if not sounds:
        errors.append(f"no WAV files were found under {SOUNDS} in the repository")
    modules = [path.read_bytes() for path in root_wasm]
    for sound in sounds:
        if modules and not any(sound.read_bytes() in module for module in modules):
            errors.append(f"the WebAssembly does not hold {SOUNDS}/{sound.name}")
    if (distribution / "assets").exists():
        errors.append("dist/assets/ exists, but nothing reads it: the sounds are compiled in")
    for stray in sorted(distribution.rglob("*.wav")):
        stray = stray.relative_to(distribution)
        errors.append(f"a sound file nothing reads is in the distribution: {stray}")

    for resource in ("styles.css", "shell.js", Path(FAVICON).name):
        if not (distribution / "web" / resource).is_file():
            errors.append(f"copied web shell resource is missing: web/{resource}")
    if not (distribution / "LICENSE").is_file():
        errors.append("copied MIT license is missing: LICENSE")
    # The notices of everything in the build that the MIT license does not
    # cover travel with every copy of it, and must be the file that
    # `tools/generate_notices.py --check` holds current, not an older one.
    notices = distribution / NOTICES
    if not notices.is_file():
        errors.append(f"copied third-party notices are missing: {NOTICES}")
    else:
        if notices.read_bytes() != (repository / NOTICES).read_bytes():
            errors.append(f"{NOTICES} in the distribution differs from the repository's")
        # A host may send a .txt as plain text and name no character set,
        # and a browser then takes it for Windows-1252 unless the file
        # itself begins with this mark: every copyright sign and accented
        # letter in other people's names comes out wrong without it.
        if not notices.read_bytes().startswith(BYTE_ORDER_MARK):
            errors.append(f"{NOTICES} does not begin with a UTF-8 byte-order mark")

    if index.is_file():
        parser = DistributionHTMLParser(index, distribution)
        parser.feed(index.read_text(encoding="utf-8"))
        parser.close()
        errors.extend(f"index.html: {error}" for error in parser.errors)
        # A page with no icon of its own sends the browser to the site's
        # root for one, which is somebody else's on a shared host.
        if not any(Path(icon).as_posix().lstrip("./") == FAVICON for icon in parser.icons):
            errors.append(f'index.html: no <link rel="icon"> names {FAVICON}')
        # A file nobody is pointed at is not much of a notice, so the page
        # links to it; and the link opens a new tab, because following it
        # in place would end a Match in progress.
        link = parser.links.get(NOTICES)
        if link is None:
            errors.append(f"index.html has no link to {NOTICES}")
        else:
            if link.get("target") != "_blank":
                errors.append(
                    f'index.html: the link to {NOTICES} lacks target="_blank"'
                )
            if "noopener" not in (link.get("rel") or "").split():
                errors.append(
                    f'index.html: the link to {NOTICES} lacks rel="noopener"'
                )

    for css in distribution.rglob("*.css"):
        text = css.read_text(encoding="utf-8")
        for match in CSS_URL.finditer(text):
            try:
                path = local_resource_path(match.group(2))
            except ValueError as error:
                errors.append(f"{css.relative_to(distribution)}: {error}")
                continue
            if path:
                resolved = (css.parent / path).resolve()
                try:
                    resolved.relative_to(distribution.resolve())
                except ValueError:
                    errors.append(
                        f"{css.relative_to(distribution)}: resource escapes dist: {path}"
                    )
                    continue
                if not resolved.is_file():
                    errors.append(
                        f"{css.relative_to(distribution)}: missing resource: {path}"
                    )

    for javascript in distribution.rglob("*.js"):
        text = javascript.read_text(encoding="utf-8")
        if JS_ROOT_URL.search(text):
            errors.append(
                f"{javascript.relative_to(distribution)} contains a root-absolute generated URL"
            )
        if JS_NETWORK_URL.search(text):
            errors.append(
                f"{javascript.relative_to(distribution)} contains a runtime network URL"
            )

    # Everything in dist/ is uploaded, so every file is read: the WebAssembly
    # file is where a build records source paths, but nothing else may carry
    # one either. The account's name is noted and not failed on, since this
    # runs for every contributor and in CI, where that name is often a word.
    paths = machine_paths.examine([distribution])
    for note in paths.notes:
        print(f"note: {note}", file=sys.stderr)
    errors.extend(paths.errors)

    if errors:
        fail(errors)

    # A distribution that passes says nothing if nothing could have failed, so
    # the scripts are then run on what they must refuse.
    if prove:
        doubts = machine_paths.prove(distribution) + prove_page(distribution)
        fail([f"the check cannot be trusted: {line}" for line in doubts])

    print(
        "Verified web distribution: "
        f"index.html, {len(root_js)} root JS, {len(root_wasm)} root WASM, "
        f"{len(sounds)} sounds inside the WebAssembly and none beside it, the page's "
        "icon, the third-party notices and the page's link to them, relative local "
        f"resources only, no path of this machine. {paths.summary}"
    )


def passes(copy: Path, naming: str) -> bool:
    """Whether this script, run on `copy`, fails to refuse it naming `naming`."""
    result = subprocess.run(
        [sys.executable, str(Path(__file__).resolve()), "--without-proof", str(copy)],
        capture_output=True,
        text=True,
    )
    return result.returncode == 0 or naming not in result.stderr


def prove_page(distribution: Path) -> list[str]:
    """Run this script on what it must refuse, and say what it did not refuse.

    A distribution that passes has everything the page must have, so a
    passing run never shows that any of it is required. This takes one copy
    of the distribution and breaks one thing in it at a time; each function
    below puts back what it broke.
    """
    with tempfile.TemporaryDirectory() as folder:
        copy = Path(folder) / "dist"
        shutil.copytree(distribution, copy)
        return prove_favicon(copy) + prove_notices(copy) + prove_sounds(copy)


def prove_favicon(copy: Path) -> list[str]:
    """The icon: first without its file, then with the page not naming it."""
    failures = []

    icon = copy / FAVICON
    kept = icon.read_bytes()
    icon.unlink()
    if passes(copy, f"missing: {FAVICON}"):
        failures.append(f"verify_web_build.py passes a distribution without {FAVICON}")
    icon.write_bytes(kept)

    page = copy / "index.html"
    text = page.read_text(encoding="utf-8")
    without = re.sub(r"<link\b[^>]*\brel=\"icon\"[^>]*>", "", text)
    page.write_text(without, encoding="utf-8")
    if without == text or passes(copy, 'no <link rel="icon">'):
        failures.append("verify_web_build.py passes a distribution whose page names no icon")
    page.write_text(text, encoding="utf-8")
    return failures


def prove_notices(copy: Path) -> list[str]:
    """The third-party notices: the copied file, then the page's link to it.

    The file is taken away, then made a byte longer, then left without the
    byte-order mark it begins with. The link then loses its `target`, loses
    its `rel`, leads out of the distribution, and goes.
    """
    failures = []

    notices = copy / NOTICES
    kept = notices.read_bytes()
    notices.unlink()
    if passes(copy, f"notices are missing: {NOTICES}"):
        failures.append(f"verify_web_build.py passes a distribution without {NOTICES}")
    notices.write_bytes(kept + b"\n")
    if passes(copy, f"{NOTICES} in the distribution differs"):
        failures.append(
            f"verify_web_build.py passes a distribution whose {NOTICES} is not the repository's"
        )
    notices.write_bytes(kept.removeprefix(BYTE_ORDER_MARK))
    if passes(copy, f"{NOTICES} does not begin with a UTF-8 byte-order mark"):
        failures.append(
            f"verify_web_build.py passes a distribution whose {NOTICES} has no byte-order mark"
        )
    notices.write_bytes(kept)

    page = copy / "index.html"
    text = page.read_text(encoding="utf-8")
    link = re.search(r"<a\b[^>]*\bhref=\"(?:\./)?" + re.escape(NOTICES) + r"\"[^>]*>", text)
    if link is None:
        return failures + [f"the page's link to {NOTICES} was not found, to break it"]
    tag = link.group(0)
    href = re.search(r"\bhref=\"[^\"]*\"", tag).group(0)
    broken = (
        (tag.replace(' target="_blank"', ""), 'lacks target="_blank"', "opens in place"),
        (tag.replace(' rel="noopener"', ""), 'lacks rel="noopener"', "has no rel=noopener"),
        (
            tag.replace(href, f'href="https://example.invalid/{NOTICES}"'),
            "network or scheme-qualified resource URL",
            "leads out of the distribution",
        ),
        ("<a>", f"no link to {NOTICES}", "is not there"),
    )
    for changed, naming, fault in broken:
        page.write_text(text.replace(tag, changed), encoding="utf-8")
        if changed == tag or passes(copy, naming):
            failures.append(
                f"verify_web_build.py passes a distribution whose link to {NOTICES} {fault}"
            )
    page.write_text(text, encoding="utf-8")
    return failures


def prove_sounds(copy: Path) -> list[str]:
    """The sounds: one changed inside the WebAssembly, then a copy beside it.

    The change is one byte in the middle of the sound, wherever the module
    holds it, so that the module is otherwise the one that was built. The
    copy goes where the page once fetched it from, in `assets/`, and then
    into `web/`, so that the check for a sound file anywhere in the
    distribution is shown to refuse one that is not in `assets/` either.
    """
    sounds = sorted((Path(__file__).resolve().parents[1] / SOUNDS).glob("*.wav"))
    modules = sorted(copy.glob("*.wasm"))
    if not sounds or not modules:
        return ["no sound or no WebAssembly was found, to take a sound out of it"]
    failures = []

    sound, module = sounds[0], modules[0]
    wav = sound.read_bytes()
    middle = len(wav) // 2
    changed = wav[:middle] + bytes([wav[middle] ^ 0xFF]) + wav[middle + 1 :]
    kept = module.read_bytes()
    if wav not in kept:
        return [f"{SOUNDS}/{sound.name} was not found in {module.name}, to change it"]
    module.write_bytes(kept.replace(wav, changed))
    if passes(copy, f"does not hold {SOUNDS}/{sound.name}"):
        failures.append(
            f"verify_web_build.py passes a distribution whose WebAssembly lacks {sound.name}"
        )
    module.write_bytes(kept)

    beside = copy / SOUNDS / sound.name
    beside.parent.mkdir(parents=True)
    beside.write_bytes(wav)
    if passes(copy, "dist/assets/ exists"):
        failures.append("verify_web_build.py passes a distribution with an assets/ folder")
    shutil.rmtree(copy / "assets")

    stray = copy / "web" / sound.name
    stray.write_bytes(wav)
    if passes(copy, f"a sound file nothing reads is in the distribution: web/{sound.name}"):
        failures.append("verify_web_build.py passes a distribution with a sound file in web/")
    stray.unlink()
    return failures


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "distribution",
        nargs="?",
        default="dist",
        type=Path,
        help="Trunk output directory (default: dist)",
    )
    parser.add_argument(
        "--without-proof",
        action="store_true",
        help="verify only: do not go on to run the scripts on what they must refuse "
        "(that run uses this itself)",
    )
    arguments = parser.parse_args()
    verify(arguments.distribution.resolve(), prove=not arguments.without_proof)


if __name__ == "__main__":
    main()
