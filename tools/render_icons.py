#!/usr/bin/env python3
"""Render or verify Go Together's icon files from `icons/go-together.svg`.

    python3 tools/render_icons.py           render every file and the manifest
    python3 tools/render_icons.py --check   verify the committed files

Rendering needs Inkscape 1.x, which draws the SVG; the files committed here
were drawn by Inkscape 1.4.4. It is found as `$INKSCAPE`, as `inkscape` on
`PATH`, or where the macOS application keeps it. Everything else - reading
and cleaning each PNG, and writing the `.ico` files, the `.icns`, the raw
pixels and the manifest - is this script and Python's standard library, 3.9
or newer. `--check` needs only that, so it runs anywhere, and it is what
keeps the rendered files in step with their source.

This is not a build step. The game builds from the committed files and
never runs this script.

A renderer's output is not the same byte for byte on every machine or in
every version, so `--check` cannot render again and compare, as the check
of the generated audio does. It holds the files together another way:

- `icons/manifest.json` records the SHA-256 of the SVG and of every
  rendered file. A source that has changed since the files were rendered
  fails, and so does a rendered file that has changed since.
- Everything this script makes from a PNG is made again and compared: each
  file of raw pixels with the PNG of its size, and each `.ico` with the
  PNGs it holds. The `.icns` holds PNGs that are in no other file, so there
  each image it holds twice must agree with its twin. An image changed by
  hand in one place and not in another fails even when the manifest has
  been written again to match.
- Every PNG, alone or inside another file, must hold only what a picture
  needs: its header, its pixels and its end. A renderer adds its own name
  and a resolution, and other tools add times and comments; rendering
  strips them, and the check refuses a file that carries any.

A check that had quietly stopped failing would pass everything it was
shown, so `--check` ends by planting each of those faults in a copy of the
files and failing itself if any of them goes unnoticed, or if it fails a
copy with nothing wrong in it.

What `--check` cannot catch is a manifest written again without rendering.
The checksums are all that tie the SVG to what was rendered from it, so a
changed SVG then passes, and so does a hand edit to an image held in one
place only - the 512-pixel PNG, and the `.icns`'s 16, 64, 128 and
1024-pixel images - or one made alike in every place that holds an image.
The 256 and 512-pixel PNGs, and the PNGs in the `.icns` but its 32-pixel
one, are never decoded: the check reads their header and chunks alone, so
it would pass pixel data that does not even decompress. Telling a render
from a hand edit is left to whoever reviews the change, and nothing here
looks at the drawing: the game's tests ask only that each image it compiles
in for its window be mostly opaque and show a near-white and a near-black
pixel.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import re
import shutil
import struct
import subprocess
import sys
import tempfile
import xml.etree.ElementTree as ET
import zlib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SOURCE = "icons/go-together.svg"
MANIFEST = "icons/manifest.json"
RENDERED_WITH = "Inkscape 1.4"
MACOS_INKSCAPE = "/Applications/Inkscape.app/Contents/MacOS/inkscape"

# Which drawing in the SVG makes which size. A size from 16 to 64 pixels has
# a drawing fitted to its own pixel grid; larger ones share the detailed one.
FULL = {16: "full-16", 20: "full-20", 24: "full-24", 32: "full-32", 40: "full-40",
        48: "full-48", 64: "full-64", 128: "full", 256: "full", 512: "full"}
MAC = {16: "mac-16", 32: "mac-32", 64: "mac-64", 128: "mac", 256: "mac",
       512: "mac", 1024: "mac"}

# What is written, and from which sizes.
PNG_PATH = "icons/png/go-together-{size}.png"
WINDOW_PATH = "icons/window/go-together-{size}.rgba"
WINDOW_SIZES = (16, 20, 24, 32, 40, 48, 64, 128)
ICO_PATH = "icons/go-together.ico"
ICO_SIZES = (16, 20, 24, 32, 40, 48, 64, 256)
# The largest image the `.ico` stores as a bitmap. The 256-pixel one is a
# PNG, which every Windows since Vista reads, and the smaller ones are
# bitmaps, which everything reads.
ICO_LARGEST_BITMAP = 64
FAVICON_PATH = "web/favicon.ico"
FAVICON_SIZES = (16, 32, 48)
ICNS_PATH = "icons/go-together.icns"
# An `.icns` entry is a four-letter type and an image. These are the types,
# in the order, that Apple's `iconutil` writes for the same ten images.
ICNS_ENTRIES = (("ic12", 64), ("ic07", 128), ("ic13", 256), ("ic08", 256),
                ("ic04", 16), ("ic14", 512), ("ic09", 512), ("ic05", 32),
                ("ic10", 1024), ("ic11", 32))
ICNS_PLANES = ("ic04", "ic05")  # not PNG: alpha, red, green and blue planes
# Folders that hold nothing but rendered files, where a stray one is a fault.
RENDERED_FOLDERS = ("icons/png", "icons/window")

PNG_SIGNATURE = b"\x89PNG\r\n\x1a\n"
PNG_KEPT = (b"IHDR", b"IDAT", b"IEND")


class Problem(Exception):
    """Something a person has to put right; its text says what."""


def sha256(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


# --- PNG ------------------------------------------------------------------


def png_chunk(kind: bytes, body: bytes) -> bytes:
    return struct.pack(">I", len(body)) + kind + body + struct.pack(">I", zlib.crc32(kind + body))


def png_chunks(data: bytes, name: str) -> list[tuple[bytes, bytes]]:
    if data[:8] != PNG_SIGNATURE:
        raise Problem(f"{name} is not a PNG")
    chunks = []
    at = 8
    while at < len(data):
        (length,) = struct.unpack(">I", data[at:at + 4])
        kind = data[at + 4:at + 8]
        body = data[at + 8:at + 8 + length]
        crc = data[at + 8 + length:at + 12 + length]
        if len(crc) != 4 or struct.pack(">I", zlib.crc32(kind + body)) != crc:
            raise Problem(f"{name} is damaged")
        chunks.append((kind, body))
        at += 12 + length
    if len(chunks) < 3 or chunks[0][0] != b"IHDR" or chunks[-1][0] != b"IEND":
        raise Problem(f"{name} is not a whole PNG")
    return chunks


def png_strip(data: bytes, name: str) -> bytes:
    """`data` with nothing but its header, its pixels and its end."""
    return PNG_SIGNATURE + b"".join(
        png_chunk(kind, body) for kind, body in png_chunks(data, name) if kind in PNG_KEPT)


def png_picture(data: bytes, name: str, size: int) -> list[tuple[bytes, bytes]]:
    """The chunks of a PNG that is `size` square, eight bits a channel with
    alpha, and carries nothing but its picture; a `Problem` otherwise."""
    chunks = png_chunks(data, name)
    extra = sorted({kind.decode("latin-1") for kind, _ in chunks if kind not in PNG_KEPT})
    if extra:
        raise Problem(f"{name} carries more than its picture: {', '.join(extra)}")
    width, height, depth, colour, _, _, interlace = struct.unpack(">IIBBBBB", chunks[0][1])
    if (width, height) != (size, size):
        raise Problem(f"{name} is {width}x{height}, not {size}x{size}")
    if (depth, colour, interlace) != (8, 6, 0):
        raise Problem(f"{name} is not eight-bit RGBA without interlacing")
    return chunks


def png_pixels(data: bytes, name: str, size: int) -> bytes:
    """The picture as rows of red, green, blue and alpha bytes, top row
    first, held to what `png_picture` asks."""
    chunks = png_picture(data, name, size)
    stride = size * 4
    try:
        raw = zlib.decompress(b"".join(body for kind, body in chunks if kind == b"IDAT"))
    except zlib.error:
        raw = b""
    if len(raw) != size * (stride + 1):
        raise Problem(f"{name} does not hold {size}x{size} pixels")
    rows = bytearray()
    previous = bytes(stride)
    for y in range(size):
        start = y * (stride + 1)
        method = raw[start]
        row = bytearray(raw[start + 1:start + 1 + stride])
        if method > 4:
            raise Problem(f"{name} uses a row filter PNG does not define")
        # Each byte was stored as its difference from an estimate made of
        # the byte one pixel to the left, the one above, and the one above
        # and to the left.
        for x in range(stride):
            left = row[x - 4] if x >= 4 else 0
            up = previous[x]
            corner = previous[x - 4] if x >= 4 else 0
            if method == 1:
                estimate = left
            elif method == 2:
                estimate = up
            elif method == 3:
                estimate = (left + up) // 2
            elif method == 4:
                sum_ = left + up - corner
                estimate = min((abs(sum_ - left), 0, left), (abs(sum_ - up), 1, up),
                               (abs(sum_ - corner), 2, corner))[2]
            else:
                break
            row[x] = (row[x] + estimate) & 255
        rows += row
        previous = bytes(row)
    return bytes(rows)


# --- The files made from the PNGs -------------------------------------------


def ico_bitmap(pixels: bytes, size: int) -> bytes:
    """A 32-bit bitmap as an `.ico` holds one: a header that claims twice
    the height, the rows bottom first as blue, green, red and alpha, and a
    one-bit mask of the pixels that are fully clear."""
    stride = size * 4
    colour = bytearray()
    mask = bytearray()
    mask_stride = ((size + 31) // 32) * 4
    for y in range(size - 1, -1, -1):
        row = pixels[y * stride:(y + 1) * stride]
        bits = bytearray(mask_stride)
        for x in range(size):
            red, green, blue, alpha = row[x * 4:x * 4 + 4]
            colour += bytes((blue, green, red, alpha))
            if alpha == 0:
                bits[x // 8] |= 0x80 >> (x % 8)
        mask += bits
    header = struct.pack("<IiiHHIIiiII", 40, size, size * 2, 1, 32, 0,
                         len(colour) + len(mask), 0, 0, 0, 0)
    return header + bytes(colour) + bytes(mask)


def ico_file(images: list[tuple[int, bytes]]) -> bytes:
    """An `.ico` of `images`, each a size and the bytes stored for it. A
    side of 256 is written as 0, the format's way of saying so in a byte."""
    out = bytearray(struct.pack("<HHH", 0, 1, len(images)))
    at = 6 + 16 * len(images)
    for size, data in images:
        out += struct.pack("<BBBBHHII", size % 256, size % 256, 0, 0, 1, 32, len(data), at)
        at += len(data)
    for _, data in images:
        out += data
    return bytes(out)


def icns_planes(pixels: bytes) -> bytes:
    """A 16- or 32-pixel `.icns` image: the letters ARGB, then the alpha,
    red, green and blue of every pixel, each as one plane, colour not
    multiplied by alpha. The format lets a plane be run-length packed; these
    are written as plain runs of up to 128 bytes, each behind a byte one
    less than its length, which every reader takes."""
    out = bytearray(b"ARGB")
    for channel in (3, 0, 1, 2):
        plane = pixels[channel::4]
        for start in range(0, len(plane), 128):
            run = plane[start:start + 128]
            out.append(len(run) - 1)
            out += run
    return bytes(out)


def icns_file(entries: list[tuple[str, bytes]]) -> bytes:
    body = b"".join(kind.encode("ascii") + struct.pack(">I", len(data) + 8) + data
                    for kind, data in entries)
    return b"icns" + struct.pack(">I", len(body) + 8) + body


def icns_entries(data: bytes, name: str) -> list[tuple[str, bytes]]:
    if data[:4] != b"icns" or struct.unpack(">I", data[4:8])[0] != len(data):
        raise Problem(f"{name} is not an .icns")
    entries = []
    at = 8
    while at + 8 <= len(data):
        (length,) = struct.unpack(">I", data[at + 4:at + 8])
        if length < 8:
            raise Problem(f"{name} is damaged")
        entries.append((data[at:at + 4].decode("latin-1"), data[at + 8:at + length]))
        at += length
    return entries


def made_from(pngs: dict[int, bytes]) -> dict[str, bytes]:
    """Every file made from the full-square PNGs, by path: the raw pixels
    the game embeds for its window, and the two `.ico` files."""
    pixels = {size: png_pixels(pngs[size], PNG_PATH.format(size=size), size)
              for size in set(WINDOW_SIZES) | {s for s in ICO_SIZES if s <= ICO_LARGEST_BITMAP}}
    files = {WINDOW_PATH.format(size=size): pixels[size] for size in WINDOW_SIZES}
    files[ICO_PATH] = ico_file([
        (size, ico_bitmap(pixels[size], size) if size <= ICO_LARGEST_BITMAP else pngs[size])
        for size in ICO_SIZES])
    files[FAVICON_PATH] = ico_file([(size, pngs[size]) for size in FAVICON_SIZES])
    return files


def icns_from(mac_pngs: dict[int, bytes]) -> bytes:
    """The `.icns`, from the Mac shape's PNG at each size."""
    return icns_file([
        (kind, icns_planes(png_pixels(mac_pngs[size], f"the {size}-pixel Mac image", size))
         if kind in ICNS_PLANES else mac_pngs[size])
        for kind, size in ICNS_ENTRIES])


def rendered_paths() -> list[str]:
    return sorted([PNG_PATH.format(size=size) for size in FULL]
                  + [WINDOW_PATH.format(size=size) for size in WINDOW_SIZES]
                  + [ICO_PATH, FAVICON_PATH, ICNS_PATH])


def manifest_text(root: Path, version: str) -> str:
    """The manifest for the files under `root`, as this script writes it."""
    manifest = {
        "about": "Written by tools/render_icons.py, and read by its --check. "
                 "Do not edit by hand.",
        "rendered_with": version,
        "source": {SOURCE: sha256((root / SOURCE).read_bytes())},
        "rendered": {path: sha256((root / path).read_bytes()) for path in rendered_paths()},
    }
    return json.dumps(manifest, indent=2) + "\n"


def write_manifest(root: Path, version: str) -> None:
    (root / MANIFEST).write_text(manifest_text(root, version), encoding="utf-8")


def rendered_folders(root: Path) -> list[str]:
    """What stands in the folders that hold nothing but rendered files. A
    name that begins with a dot is passed over: a file manager leaves its
    own there, `.DS_Store` on a Mac, when someone opens the folder to look."""
    return sorted(found.relative_to(root).as_posix()
                  for folder in RENDERED_FOLDERS for found in (root / folder).glob("*")
                  if not found.name.startswith("."))


# --- Rendering ----------------------------------------------------------------


def find_inkscape() -> tuple[str, str]:
    """The Inkscape to run, and the version it gives."""
    for candidate in (os.environ.get("INKSCAPE"), shutil.which("inkscape"), MACOS_INKSCAPE):
        if candidate and Path(candidate).is_file():
            result = subprocess.run([candidate, "--version"], capture_output=True, text=True)
            match = re.search(r"Inkscape (\d+)\.\d+(?:\.\d+)?", result.stdout)
            if not match:
                raise Problem(f"{candidate} did not give an Inkscape version")
            if int(match.group(1)) < 1:
                raise Problem(f"{candidate} is {match.group(0)}; this needs 1.0 or newer, "
                              "which measures an area from the top of the page")
            return candidate, match.group(0)
    raise Problem("Inkscape was not found: set INKSCAPE to its executable, or put "
                  "`inkscape` on PATH. `--check` does not need it.")


def drawings(source: Path) -> dict[str, tuple[float, float, int]]:
    """Where each drawing stands in the SVG: its corner, and its side."""
    found = {}
    for group in ET.parse(source).getroot().iter("{http://www.w3.org/2000/svg}g"):
        if "data-box" not in group.attrib:
            continue
        match = re.fullmatch(r"translate\(([\d.]+)[ ,]+([\d.]+)\)",
                             group.attrib.get("transform", "translate(0 0)"))
        if not match:
            raise Problem(f"the drawing {group.attrib.get('id')} is not placed by a "
                          "plain translate(x y)")
        found[group.attrib["id"]] = (float(match.group(1)), float(match.group(2)),
                                     int(group.attrib["data-box"]))
    missing = sorted((set(FULL.values()) | set(MAC.values())) - set(found))
    if missing:
        raise Problem(f"{SOURCE} has no drawing called {', '.join(missing)}")
    return found


def render(root: Path) -> None:
    source = root / SOURCE
    inkscape, version = find_inkscape()
    if not version.startswith(RENDERED_WITH):
        print(f"note: rendering with {version}; the committed files were drawn by "
              f"{RENDERED_WITH}, so expect every one of them to change", file=sys.stderr)
    boxes = drawings(source)

    def draw(name: str, size: int, scratch: Path) -> bytes:
        x, y, side = boxes[name]
        out = scratch / f"{name}-{size}.png"
        subprocess.run(
            [inkscape, "--export-type=png",
             f"--export-area={x:g}:{y:g}:{x + side:g}:{y + side:g}",
             f"--export-width={size}", f"--export-height={size}", "-o", str(out), str(source)],
            check=True, capture_output=True)
        return png_strip(out.read_bytes(), out.name)

    with tempfile.TemporaryDirectory(prefix="go-together-icons-") as scratch:
        pngs = {size: draw(name, size, Path(scratch)) for size, name in FULL.items()}
        mac_pngs = {size: draw(name, size, Path(scratch)) for size, name in MAC.items()}

    files = {PNG_PATH.format(size=size): data for size, data in pngs.items()}
    files.update(made_from(pngs))
    files[ICNS_PATH] = icns_from(mac_pngs)
    for stale in rendered_folders(root):
        if stale not in files:
            (root / stale).unlink()
    for path, data in sorted(files.items()):
        (root / path).parent.mkdir(parents=True, exist_ok=True)
        (root / path).write_bytes(data)
    write_manifest(root, version)
    print(f"rendered {len(files)} files from {SOURCE} with {version}")


# --- Checking -----------------------------------------------------------------


def check(root: Path) -> list[str]:
    """What is wrong with the files under `root`; nothing, if they are in
    step with their source."""
    try:
        manifest = json.loads((root / MANIFEST).read_text(encoding="utf-8"))
        recorded_source = manifest["source"][SOURCE]
        recorded = dict(manifest["rendered"])
    except (OSError, ValueError, KeyError, TypeError):
        return [f"{MANIFEST} is missing, or is not what this script writes"]

    problems = []
    again = "run tools/render_icons.py and commit what it writes"
    source = root / SOURCE
    if not source.is_file():
        return [f"{SOURCE} is missing"]
    if b"\r" in source.read_bytes():
        problems.append(f"{SOURCE} has carriage returns: it is checked out with LF line "
                        "endings, as .gitattributes asks, so that its checksum is one")
    elif sha256(source.read_bytes()) != recorded_source:
        problems.append(f"{SOURCE} has changed since the icons were rendered: {again}")

    expected = rendered_paths()
    if sorted(recorded) != expected:
        problems.append(f"{MANIFEST} does not list the files this script renders: {again}")
    files = {}
    for path in expected:
        if not (root / path).is_file():
            problems.append(f"{path} is missing: {again}")
            continue
        files[path] = (root / path).read_bytes()
        if path in recorded and sha256(files[path]) != recorded[path]:
            problems.append(f"{path} is not the file that was rendered: {again}")
    for found in rendered_folders(root):
        if found not in expected:
            problems.append(f"{found} is not a file this script renders: remove it")
    if len(files) != len(expected):
        return problems
    # With every checksum right, the file is this script's own or it is not:
    # a line reworded by hand would otherwise wait for the next render to
    # change it back.
    if not problems and (root / MANIFEST).read_text(encoding="utf-8") != manifest_text(
            root, str(manifest.get("rendered_with"))):
        problems.append(f"{MANIFEST} is not as this script writes it: {again}")

    try:
        pngs = {size: files[PNG_PATH.format(size=size)] for size in FULL}
        for size, data in pngs.items():
            png_picture(data, PNG_PATH.format(size=size), size)
        for path, data in made_from(pngs).items():
            if files[path] != data:
                problems.append(f"{path} does not match the PNGs it is made from: {again}")
        check_icns(files[ICNS_PATH])
    except Problem as problem:
        problems.append(str(problem))
    return problems


def check_icns(data: bytes) -> None:
    """Holds the `.icns` to what this script writes. Its PNGs are in no
    other file, so it cannot be made again and compared; instead each PNG
    in it is read, and the images it holds twice must agree."""
    entries = icns_entries(data, ICNS_PATH)
    if [kind for kind, _ in entries] != [kind for kind, _ in ICNS_ENTRIES]:
        raise Problem(f"{ICNS_PATH} does not hold the images this script writes")
    pngs: dict[int, bytes] = {}
    for (kind, image), (_, size) in zip(entries, ICNS_ENTRIES):
        if kind in ICNS_PLANES:
            continue
        png_picture(image, f"{ICNS_PATH}'s {kind}", size)
        if pngs.setdefault(size, image) != image:
            raise Problem(f"{ICNS_PATH} holds two different {size}-pixel images")
    held = dict(entries)
    # The 32-pixel image is there as a PNG and as planes, and the two must
    # show one picture. The 16-pixel one is there as planes alone.
    if held["ic05"] != icns_planes(png_pixels(pngs[32], f"{ICNS_PATH}'s ic11", 32)):
        raise Problem(f"{ICNS_PATH} holds two different 32-pixel images")
    if len(held["ic04"]) != len(icns_planes(bytes(16 * 16 * 4))):
        raise Problem(f"{ICNS_PATH}'s 16-pixel image is not 16 pixels square")


def prove(root: Path) -> list[str]:
    """Plant each fault the check exists to find in a copy of the files, and
    say which of them it did not find."""
    png = PNG_PATH.format(size=32)
    raw = WINDOW_PATH.format(size=32)
    # The largest PNG is in no other file, so only the rule about what a
    # PNG may carry can notice a comment in it.
    alone = PNG_PATH.format(size=max(FULL))

    def changed(path: Path, at: int = -1) -> None:
        data = bytearray(path.read_bytes())
        data[at] ^= 0xFF
        path.write_bytes(bytes(data))

    def with_a_comment(data: bytes) -> bytes:
        end = png_chunk(b"IEND", b"")
        return data[:-len(end)] + png_chunk(b"tEXt", b"Comment\0planted") + end

    def comment_in_the_icns(path: Path) -> None:
        # In the 1024-pixel image, which the file holds once.
        path.write_bytes(icns_file([
            (kind, with_a_comment(image) if kind == "ic10" else image)
            for kind, image in icns_entries(path.read_bytes(), ICNS_PATH)]))

    def covered(fault):
        """`fault`, with the manifest then written again to agree with it,
        as someone hiding a change made by hand would write it."""
        def planted(copy: Path) -> None:
            fault(copy)
            write_manifest(copy, "planted")
        return planted

    faults = [
        ("the source changed and nothing rendered again",
         lambda copy: (copy / SOURCE).write_bytes((copy / SOURCE).read_bytes() + b"\n")),
        ("a rendered file missing", lambda copy: (copy / png).unlink()),
        ("a file added beside the rendered ones",
         lambda copy: (copy / "icons/png/extra.png").write_bytes(b"extra")),
        ("a rendered file changed", lambda copy: changed(copy / raw)),
        ("a line of the manifest reworded by hand",
         lambda copy: (copy / MANIFEST).write_text(
             (copy / MANIFEST).read_text(encoding="utf-8").replace("Do not edit", "Don't edit"),
             encoding="utf-8")),
        ("raw pixels changed, and the manifest written again",
         covered(lambda copy: changed(copy / raw))),
        ("the favicon changed, and the manifest written again",
         covered(lambda copy: changed(copy / FAVICON_PATH))),
        ("a PNG carrying a comment, and the manifest written again",
         covered(lambda copy: (copy / alone).write_bytes(
             with_a_comment((copy / alone).read_bytes())))),
        ("a PNG in the .icns carrying a comment, and the manifest written again",
         covered(lambda copy: comment_in_the_icns(copy / ICNS_PATH))),
        ("one of the .icns's two 32-pixel images changed, and the manifest written again",
         covered(lambda copy: changed(
             copy / ICNS_PATH,
             (copy / ICNS_PATH).read_bytes().index(b"ic05") + 8 + len(b"ARGB") + 300))),
    ]
    # Two copies that must pass stand beside the faults: the files as they
    # are, and the same with what a file manager leaves behind.
    sound = [
        ("a plain copy of the files", lambda copy: None),
        ("a folder a file manager has left its own file in",
         lambda copy: (copy / RENDERED_FOLDERS[0] / ".DS_Store").write_bytes(b"left behind")),
    ]
    missed = []
    with tempfile.TemporaryDirectory(prefix="go-together-icons-") as scratch:
        for number, (what, fault) in enumerate(sound + faults):
            copy = Path(scratch) / str(number)
            for path in [SOURCE, MANIFEST] + rendered_paths():
                (copy / path).parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(root / path, copy / path)
            fault(copy)
            found = check(copy)
            if number < len(sound) and found:
                missed.append(f"it fails {what}: {found[0]}")
            elif number >= len(sound) and not found:
                missed.append(f"it passes {what}")
    return missed


def main() -> int:
    parser = argparse.ArgumentParser(
        description="Render or verify Go Together's icon files from icons/go-together.svg.")
    parser.add_argument("--check", action="store_true",
                        help="verify the committed files without changing them")
    parser.add_argument("--root", type=Path, default=ROOT,
                        help="the checkout to work in (default: this script's)")
    arguments = parser.parse_args()
    try:
        if not arguments.check:
            render(arguments.root)
        problems = check(arguments.root)
        if not problems:
            problems = [f"the check cannot be trusted: {line}" for line in prove(arguments.root)]
    except Problem as problem:
        problems = [str(problem)]
    for problem in problems:
        print(f"error: {problem}", file=sys.stderr)
    if problems:
        return 1
    print(f"icon files are in step with {SOURCE}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
