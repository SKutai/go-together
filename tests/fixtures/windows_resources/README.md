# Resource fixtures

Objects made by LLVM's resource compiler and resource converter, `llvm-rc`
and `llvm-cvtres`, from two resource scripts. `tests/windows_resources.rs`
compares the object that `build/windows_resources.rs` writes for the same
icon and version information with each of them, byte for byte.

| File | What it is |
| --- | --- |
| `two-images.ico` | The game's icon cut down to its first two images, 16 and 20 pixels square, so that the objects stay small and stay the same when the game's icon is drawn again |
| `release.rc` | A resource script giving that icon and the version information of version 1.0.0, as the build script gives them |
| `pre-release.rc` | The same for version 1.0.0-rc.1, a pre-release |
| `x86_64.obj` | `release.rc`, converted for x86-64 |
| `x86_64-pre-release.obj` | `pre-release.rc`, converted for x86-64 |
| `aarch64.obj` | `release.rc`, converted for Arm64 |
| `x86.obj` | `release.rc`, converted for 32-bit x86 |

The scripts give the description that the test's `FIXTURE_DESCRIPTION`
holds, which is kept apart from the one taken from `LICENSE`, so that a
change to the license does not mean making these again. The two versions
together cover what the layout depends on: with 1.0.0 every block of the
version information happens to end on a four-byte boundary, and with
1.0.0-rc.1 some do not. With two images rather than the game's eight, the
relocations end four bytes short of an eight-byte boundary, and the data
that follows them starts on the next one.

`.gitattributes` marks the `.ico` and the objects as binary, so that they
check out as the same bytes everywhere.

## Making them again

The objects were made with LLVM 22.1.2, from this folder:

```sh
llvm-rc -no-preprocess -l 0x409 -fo release.res release.rc
llvm-rc -no-preprocess -l 0x409 -fo pre-release.res pre-release.rc
llvm-cvtres -machine:x64 -timestamp:0 -out:x86_64.obj release.res
llvm-cvtres -machine:x64 -timestamp:0 -out:x86_64-pre-release.obj pre-release.res
llvm-cvtres -machine:arm64 -timestamp:0 -out:aarch64.obj release.res
llvm-cvtres -machine:x86 -timestamp:0 -out:x86.obj release.res
rm release.res pre-release.res
```

`-timestamp:0` leaves the time stamp out, as the build script does.

Make them again when the resources the build script writes are meant to
change, after changing the scripts to match, and never only to make the
test pass: the comparison is how the test knows that the object is laid out
as a converter lays it out, which no reading of it by the test alone can
show.
