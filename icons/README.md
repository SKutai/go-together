# The icon

A white, a gray and a black stone around the one empty point of a 2 by 2
patch of board: the game's three kinds of stone, each on its intersection,
and the board showing where the fourth would go.

## Origin and license

The icon is original to this project. `go-together.svg` was written by hand
for Go Together in 2026, as shapes and gradients: it holds no bitmap, traces
no photograph or other image, and uses no third-party artwork, clip art or
font. Every other file here is rendered from it. All of it is distributed
with the rest of the project under the repository's
[MIT License](../LICENSE), Copyright (c) 2026 SKutai.

## The files

| File | What it holds | What uses it |
| --- | --- | --- |
| `go-together.svg` | The source: twelve drawings, described in a comment at its top | `tools/render_icons.py` |
| `png/go-together-<size>.png` | The full square at 16, 20, 24, 32, 40, 48, 64, 128, 256 and 512 pixels | The window's pixels, the favicon and the `.ico` are made from these. The Linux archive carries them for its desktop entry at each of their sizes that the hicolor icon theme has a folder for, all but the 20 and the 40, and `install-desktop-entry.sh` installs them with the entry |
| `window/go-together-<size>.rgba` | The same pictures up to 128 pixels as raw pixels: four bytes each, red, green, blue and alpha, rows from the top | Compiled into the game, which sets its window's icon from them on Windows and under X11 (`src/platform/window_icon.rs`) |
| `../web/favicon.ico` | 16, 32 and 48 pixels | The browser page, `index.html` |
| `go-together.ico` | 16, 20, 24, 32, 40, 48, 64 and 256 pixels | The Windows executable, which carries every image of it as a resource from the build (`build/main.rs`) |
| `go-together.icns` | A Mac's shape at 16, 32, 64, 128, 256, 512 and 1024 pixels, from renders of its own that are kept in no other file | The macOS application bundle, which `scripts/package_macos.py` makes |
| `manifest.json` | The SHA-256 of the SVG and of every rendered file | `tools/render_icons.py --check` |

The [distribution guide](../docs/DISTRIBUTION.md#icons) says how each is
used, how the PNGs go into the Linux archive and are installed with its
desktop entry, and what macOS made of the `.icns` in the bundle.

"The full square" means that the artwork reaches all four edges, where a
Mac's shape stands inside a margin. Its corners are still rounded, by about
a tenth of the side, so the very corners are not opaque in any of these
files, the window's pixels, the two `.ico` files and the favicon included:
the corner pixel is partly clear from 16 to 32 pixels and wholly clear from
40 up.

## Why there are twelve drawings

One hard rule shaped the icon: all three stones are visible at every size
it is shown at, down to 16 pixels, where each stone is seven pixels across.
A detailed drawing scaled down that far does not keep the rule. Its grid
lines fade to a smear, and a stone's edge lands between pixels and blurs.

So each size from 16 to 64 pixels has a drawing of its own, laid out on that
size's pixel grid with one unit to a pixel: every stone a whole number of
pixels across, every gap and margin whole, and every grid line one or two
whole pixels wide and centred on its stones. The grain of the board is left
out below 128 pixels, where it would only be noise. From 128 pixels up, one
detailed drawing serves every size.

That makes eight drawings of the full square: the detailed one, and one
fitted to each of 64, 48, 40, 32, 24, 20 and 16 pixels. The other four are
a Mac's shape, below: a detailed one, and one fitted to each of 64, 32 and
16 pixels, the three small sizes an `.icns` holds.

The three stones and the board are four steps of lightness, so that the
stones stay apart without colour. Measured in the rendered PNGs on
2026-12-01, at each stone's centre and on bare board, by WCAG's
relative-luminance ratio: white to board 2.1 to 1, board to gray 2.1 to 1
and gray to black 2.9 to 1, within a tenth or so at every size from 16 to
256 pixels. The gray is a slate, a little blue, as the game's own gray
stone is. The white stone has the least margin over the board, which is
lighter than the game's own; at small sizes the shadow on its lower right
carries its edge.

## A Mac's shape

`go-together.icns` holds the same artwork inside a rounded square with a
margin, where the other files fill their square. The tile is 824 pixels
across in a 1024-pixel canvas with corners of radius 185, the size and
corner radius of Apple's template for an application's icon from macOS 11
on. In the three fitted drawings it is 56 pixels across of 64, 28 of 32 and
14 of 16. A soft shadow lies under the tile in the detailed drawing, and a
plain darker edge below it at 64 and 32 pixels; at 16 there is no room for
one, and none is drawn.

It is a plain rounded rectangle, which is close to the continuous curve
Apple draws its own corners with and is not that curve, and it is one flat
picture, not a layered icon of the kind macOS 26 introduced. macOS 26 does
not show it as it is; the
[distribution guide](../docs/DISTRIBUTION.md#icons) records what it did
with it.

## Rendering and checking

```sh
python3 tools/render_icons.py           # render every file, and the manifest
python3 tools/render_icons.py --check   # verify the committed files
```

Rendering needs [Inkscape](https://inkscape.org/) 1.x; these files were
drawn by Inkscape 1.4.4. Nothing else is needed: the script strips each PNG
to its picture and writes the `.ico` files, the `.icns`, the raw pixels and
the manifest itself. It is not a build step. The game builds from the
committed files, and no build runs Inkscape or this script.

Change the SVG and the rendered files in the same pull request. `--check` is
one of the [required checks](../CONTRIBUTING.md#required-checks) and needs
only Python: it fails if the SVG or a rendered file is not the one whose
checksum the manifest records, if a file made from a PNG no longer matches
it, if the `.icns` holds two different images of one size, if a PNG carries
anything but its picture, such as the renderer's name, a time or a comment,
or if a file the script did not render stands in `png/` or `window/`. A file
whose name begins with a dot is passed over there, since a file manager
leaves its own when a folder is opened. Because a renderer's output differs
from one machine to the next, it compares checksums and does not render
again. So a manifest written again without rendering lets through a changed
SVG, and some hand edits, such as one to the 512-pixel PNG or to an image
the `.icns` holds once; nor does the check look at the drawing. The script's
own documentation says how the pieces hold each other and what they leave to
the person reviewing a change.

A file here is published as it is, so nothing in one may say where it was
made. Besides `--check`, run
`python3 scripts/machine_paths.py check icons web/favicon.ico` after
rendering, as for anything that will be downloaded.
