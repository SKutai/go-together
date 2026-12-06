# Distribution

Go Together has not published a release yet: no download of the game has been
released, here or on itch.io, and no release's checksums have been published. A
release is to be built by the release workflow, on GitHub's runners, from a
version tag, into a draft that is then published by hand;
[The release workflow](#the-release-workflow) says how, and nothing in this
guide implies that a release has happened. The workflow has been through one
rehearsal, a `v1.0.0-rc.1` tag on 2026-12-05 whose draft has not been published.
That left three things where others can reach them: the tag, with the page
GitHub makes for any tag; an attestation, which names five files of that
pre-release by their SHA-256, its four downloads and their sums file; and, until
2026-12-19, the files themselves, which the tag's run of the workflow keeps as
its artifacts, where anyone signed in to GitHub can fetch them.
[The rehearsal of 2026-12-05](#the-rehearsal-of-2026-12-05) says what it made
and what was checked of it. By the owner's decision of 2026-11-26, no download
is signed with a certificate that Windows or macOS recognises, and none is
notarized; the macOS one is signed ad hoc, a signature that names nobody (see
[The macOS application](#the-macos-application)).

## Versioning and release inputs

A release is a `vMAJOR.MINOR.PATCH` Git tag on `main` whose version is the
package version in `Cargo.toml`; a pre-release's tag carries the rest of its
version too, as `v1.0.0-rc.1` did. Pushing it starts the release workflow, which
refuses a tag that does not match that version, is not on `main`, or has
workflows that differ from `main`'s newest, builds from the tagged commit with
the locked dependency graph, and writes into the draft release's notes the
versions of the tools and the runner image each download was built with, and
each file's SHA-256.

The first public version is 1.0.0, which the owner decided on 2026-11-30. It is
a 1.0, and not the 0.1.0 a new Cargo package begins at, for two reasons. On a
store page a 0.x reads as an early-access build, and this is the whole game. And
what a 1.0 promises in practice is that what players have saved keeps loading,
which the game already holds itself to: every Settings and Replay schema since
the first is still read, as
[Changing persisted data](../CONTRIBUTING.md#changing-persisted-data) requires.

That gives every later number a plain meaning. The last part moves for a fix, as
in 1.0.1, and the middle one when something is added, as in 1.1.0. The first
moves only if Settings or Replays that players already have could no longer be
read, which is what a 2.0.0 would mean, and nothing plans one.

The promise covers what a player chose and would have to redo: their Settings,
and with them the Replays of what they played. It does not cover
`window.json`, in which a desktop build remembers how its window was left. A
later version may change that file's format with no migration, and a window
that then opens once as on a first run is all it costs:
[Persistence boundaries](ARCHITECTURE.md#persistence-boundaries) has the
reasons.

The number speaks for the game and for what it saves, and for nothing else. The
crate is also a library, with a headless core that other programs can build on:
[Headless core and Bevy client](ARCHITECTURE.md#headless-core-and-bevy-client)
describes it. Cargo's convention reads a 1.0 as a promise about a library's Rust
API. This one makes no such promise: the crate is not published, with
`publish = false` in `Cargo.toml`, and its Rust API may change in any version.

To change the version, change `version` in `Cargo.toml` and then the game's own
entry in `Cargo.lock`, which records the same number: the required checks run
Cargo with `--locked`, and it refuses to run that way until the two agree.
`cargo update --workspace` rewrites that entry and, on 2026-12-01 and twice on
2026-12-05, nothing else; read the lockfile's diff all the same, and take that
one line only. A pre-release for rehearsing a release is written the same way,
as `1.0.0-rc.1` was on 2026-12-05; that one is spent, and
[Making a release](#making-a-release) says which is next. Cargo words what it
did by which of the two versions orders first, and a pre-release orders before
the version it leads to: on 2026-12-05 Cargo 1.100.0 reported the move from
`1.0.0` to `1.0.0-rc.1` as "Downgrading" the game, and the move back as
"Updating" it. Neither word is about a dependency, and the diff is still the one
line.

That version is also what a player sees, and what a bug report names its
build by: the Home screen shows it in its bottom-left corner as `Version`
and the number, read from Cargo when the game is compiled and shown as
written, a pre-release included. The line has room for a version of 15
characters, and `cargo test` fails on a longer one: see `ui::home::geometry`
for what sets that. It is the version alone, with no commit, so two builds
made from different commits of one version show the same line, which is why
the bug report form asks someone who built the game for the commit as well.

The Cargo release profile uses thin LTO, one code-generation unit, and stripped
symbols. Those size-oriented choices trade longer builds and less useful crash
diagnostics for smaller downloads. Re-measure that tradeoff before changing the
profile rather than treating the settings as universally optimal.

## Paths of the build machine

A release build must not carry the paths of the machine that built it. A
compiled Rust program records the path of every source file a panic could
name, and built the ordinary way those paths are absolute: each dependency's
files under Cargo's home, the standard library's under the toolchain when its
source is installed there (the `rust-src` component, which rust-analyzer
needs), and any generated file under the build directory. Measured on
2026-11-26 on a macOS host, a plain `cargo build --locked --release` left the
builder's home folder in the executable 1,687 times and a plain Trunk build
left it in the `.wasm` 1,456 times. `strip = "symbols"` does not remove them:
they are text the program can print, not symbols. Uploading either file would
publish the builder's user name and folder layout, and not only to someone who
opens the file: Bevy's logger names the source file of every line it writes,
so a web build made that way prints the home folder in each player's browser
console as it starts.

So `scripts/build_native.py` and `scripts/build-web.sh` build with rustc's
`--remap-path-prefix`, which records a stand-in for each location:

| On the build machine | Recorded as |
| --- | --- |
| Cargo's home: `CARGO_HOME`, or `.cargo` in the home folder | `/cargo` |
| The standard library's source, `lib/rustlib/src/rust` in the toolchain | `/rustc/<commit>`, the name the precompiled standard library already uses |
| The build directory, wherever Cargo's configuration puts it (`target/` unless told otherwise) | `/cargo/build-dir` |
| A dependency kept in a folder outside the checkout | `/cargo/deps/<name>-<version>` |
| The checkout | `.` |

Built that way on the same day, neither file held the home folder at all. A
panic still names the crate and the file it came from. Two of the locations
the executable records, before and after:

```text
<home>/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/bevy_ecs-0.20.0/src/system/system_param.rs
/cargo/registry/src/index.crates.io-1949cf8c6b5b557f/bevy_ecs-0.20.0/src/system/system_param.rs

<home>/.rustup/toolchains/<toolchain>/lib/rustlib/src/rust/library/std/src/sync/once.rs
/rustc/88d9e12ae178fab0fb5cc050a94da85685d449ea/library/std/src/sync/once.rs
```

The game's own files are recorded relative to the checkout (`src/...`) either
way, so a panic in the game's code reads the same in every build.

A Linux build measured the same way the next day, in an arm64 container with
Rust 1.98.1 whose Cargo home is `/usr/local/cargo`, held 1,631 paths of that
machine in a plain executable and none in a scripted one, and none in a web
distribution built there as CI builds it. Two Windows executables built with
these scripts on 2026-12-04 held none of their machines' paths either: one for
`x86_64-pc-windows-gnu`, made on a macOS host with MinGW-w64's tools, and one
made with Microsoft's tools on GitHub's `windows-2025` runner by the
[release workflow](#the-release-workflow), with the zip made from it (see
[The Windows executable](#the-windows-executable)). On the runner the check ran
on Windows itself, where it gathers the machine's locations as Windows gives
them and looks for each with either slash and in either case. The cases it
plants for Windows paths, with a drive letter, either slash and either case, run
on every platform and on every run (see
[Checking what is published](#checking-what-is-published)).

The stand-ins are modelled on those of Cargo's `trim-paths` profile setting,
which would do all of this from `Cargo.toml`, with no script. It is not stable
yet: the stable Cargo this project builds with refuses a manifest that uses it,
as Cargo 1.100.0 did on 2026-12-04, and Cargo's changelog lists its
stabilization for Cargo 1.101, due on 2026-12-24. They differ in one place:
`trim-paths` records a registry crate as
`/cargo/registry/<hash>/<crate>-<version>/...`, with a short name for the
registry that only Cargo can compute, where these flags replace Cargo's home as
a whole and so keep `registry/src/index.crates.io-<hash>/` in the path. Once the
setting is stable, set it in `[profile.release]` and remove the flags from
`scripts/machine_paths.py`; the check below stays.

The flags reach rustc through the environment, added to whatever `RUSTFLAGS`
already holds, so CI's `-D warnings` still applies to the web build. Cargo
takes rustflags from its configuration only when the environment gives none,
so a maintainer's own `build.rustflags` or `target.<triple>.rustflags` do not
apply to these two builds, whether a configuration file sets them or
`CARGO_BUILD_RUSTFLAGS` or `CARGO_TARGET_<TRIPLE>_RUSTFLAGS` does. If yours
change how a program is linked, these builds differ from your own. Each script
prints a line saying so as it starts, and names those two variables when they
are set. The flags of that kind a release needs, those that give a Windows
executable built with Microsoft's tools its C runtime, `scripts/build_native.py`
adds itself (see [The C runtime](#the-c-runtime)).

Cargo gives flags from the environment to the target's crates only, once it
has a `--target`, which the web build always has and a native build may be
given. Build scripts and procedural macros are then compiled without them, so
a macro that writes its own source path into the code it generates is recorded
as it is. Nothing in the game's dependencies does that today, and the check
reports it if one starts to.

Nothing else changes. Development builds, tests and the other required checks
set no such flag, and a failing test still reports the real path it panicked
at. Cargo keeps the two kinds of release build apart under `target/`, so
neither rebuilds the other, and each costs its own disk space: about 1.8 GB
for a native release build and 1.2 GB for a web one on that host. (A web
build's further 0.2 GB of build scripts and macros is shared, since the flags
do not reach them.)

What a build leaves in place is not kept apart. `target/release/go-together`
is whichever kind was built last, so a `cargo run --release` after the script
puts the paths back, and `trunk serve` replaces all of `dist/` with a
development build: measured on 2026-11-27, its `.wasm` held the home folder
13,928 times. So the check that counts is the one on what is published.

### Checking what is published

```sh
python3 scripts/machine_paths.py check go-together-vMAJOR.MINOR.PATCH-*
```

Run it on the files that will be downloaded, on the machine that built them.
It reads every file at or under each path it is given, through symbolic links,
whose own targets it reads as well. It reads into zip archives, one behind the
program that unpacks it included; into tar archives, with or without the
`ustar` mark and joined end to end; and through gzip, bzip2, xz, the older
lzma format and zstd, where the Python running it has the module for the
format (zstd came with Python 3.14). In a tar it also reads the owner and
group recorded for each member.

It refuses what it knows it cannot read: a folder with no file in it, a link
to nothing, an archive that will not open or lies more than four deep in
others, a compressed file whose module this Python lacks, and the formats it
recognises and has no reader for. Those are 7z and RAR, also behind an
unpacking program; cpio, cabinet, xar and pkg; an installer database; RPM and
Debian packages; squashfs, an AppImage and a disk image; LZ4, lzip and `.Z`.
For one of these, check the folder it was made from immediately before it is
made, and record that the file itself was not read. Any other file is read as
the bytes it is, an installer made by some other tool among them, so what
such a file has compressed inside it is not seen. The last line of a result
says how many archives were opened, which is how to tell.

It looks for four things:

- **This machine's locations**: the home folder, Cargo's home, rustup's home,
  the toolchain, the checkout, the build directory and any dependency kept
  outside the checkout, as `cargo metadata`, `rustc` and the environment give
  them when it runs. Each is looked for wherever it occurs, as UTF-8, UTF-16
  and UTF-32, and on Windows with either slash and in either case. One thing
  is passed over: a location's text inside one of the game's own relative
  paths, or inside a source path under one of the stand-ins, where it stops
  part-way through a name. `src/ui/home/mod.rs` is in every build, and is not
  the home folder of a contributor called `mo`. A location directly under the
  filesystem root, such as a checkout at `/src` in a container, is too short
  to tell from part of another path, and is not looked for.
- **A path in a shape the flags would have removed**, whatever machine
  recorded it: a registry or git dependency's source that is not under
  `/cargo`, the standard library's source under `lib/rustlib/src/rust`, a
  rustup toolchain folder. This is what finds a build made on another
  machine, or with `CARGO_HOME` set differently from now. It has one blind
  spot: a Cargo home that is itself a folder called `cargo`, as
  `/usr/local/cargo` is in the official Rust image, records
  `.../cargo/registry/src/...`, which nothing tells from the stand-in.
  Checked where it was built, that home is one of the locations above and is
  found.
- **A path in the shape of a home folder**: `/Users/<name>/`, `/home/<name>/`
  or `\Users\<name>\`. It covers what nothing above does: a file made on
  another machine by another tool, as an asset may be. One that begins inside
  one of the game's own paths, or inside a source path under a stand-in, is
  that path and is passed over: the game has a folder called `src/ui/home/`.
- **The builder's user name**: the name of the account the check runs as, as
  the system gives it, in lower case, in upper case and capitalised, which for
  a name of plain letters is any case. It is what a path would have given
  away, and it travels without one: an ordinary `tar czf` records it as the
  owner of every member (see [Native packages](#native-packages) for a
  command that does not).

The first two fail wherever they are found. The last two fail this command and
are noted by `scripts/build_native.py` and `scripts/build-web.sh`, which every
contributor and CI run: a user name may be an ordinary word (`runner`, on a
GitHub runner, is in a winit file name), and those two scripts read builds full
of text that nobody here has written. Two things follow for a maintainer. If
your user name is an ordinary word, `--name-is-a-word` makes this command note
it too; an archive member owned by your account fails regardless, since an owner
is never a word. And a signed file carries its signer's name, so where your user
name is part of that name this command fails on every signed file, and
`--name-is-a-word` is the way through. The
[release workflow](#the-release-workflow) gives it on GitHub's Linux and macOS
runners, whose account is `runner`, and not on their Windows runners, whose
account is `runneradmin`, a name no build holds; the Linux download is checked
without it in its container, as an account named so that no file holds its name
by chance (see [What the build does](#what-the-build-does)). There is no such
switch for the shape of a home folder: one that is not a leak is text some
dependency carries, and the way to pass it is to add that exact text, and where
it comes from, to the check itself.

Before it reads anything, the check plants cases of its own in a temporary
folder. Most belong to an invented machine, so that they come out the same
whatever this machine is called and wherever it keeps things: its locations
and names in each form the check claims to find, and beside everything the
check passes over, the nearest thing it must not. The rest are this machine's
own locations and names, plainly. Each case is judged by whether the command
would fail on it - this command, this command with `--name-is-a-word`, and
`scripts/build_native.py` and `scripts/build-web.sh` - and if one comes out
wrong the check stops with "the check cannot be trusted". A check that had
quietly stopped failing would otherwise pass every build it was shown, and CI
only ever shows it builds that are meant to be clean.

Its last line says what it read and looked for, and names anything it could
not look for. It knows this machine as it is when it runs, so run it where the
build was made and with the environment the build had. It finds text, not
meaning: a path written another way - with JSON's escaped slashes,
percent-encoded in a URL, or compressed inside a file format it does not open
- is not found as a path, though the builder's user name in it usually is.

The scripts that build what is published run the check on what they have just
built: `scripts/build_native.py` on the executable, `scripts/package_macos.py`
on the macOS application and its zip, `scripts/build-linux-release.sh` on the
Linux archive, in its container, and `scripts/build-web.sh` on every file in
`dist/`, through `scripts/verify_web_build.py`. That last script then runs the
scripts themselves on what they must refuse: itself on a copy of the
distribution with a path planted in it, and this command on a file that names
this account and on an archive the account owns. So CI's `web` job fails if the
web build loses the property, if the check stops failing on one of its planted
cases, or if a script stops failing when the check does. Neither CI job builds a
native release, and packaging adds files and archives of its own. The
[release workflow](#the-release-workflow) does both, on every pull request as on
a tag, and runs this command on every archive it makes, where it was built - on
its runner, or for the Linux download in its container - which is what the
[release testing checklist](#release-testing-checklist) asks of the files that
are published.

The check is more than a test of the flags. A dependency can keep a path as
data instead of as a source location - `env!("CARGO_MANIFEST_DIR")` stored in
a string is the usual way - and no rustc flag rewrites that. None of the
game's dependencies does today; the check is what would say so if one began
to.

### If the check reports a path

The text after "such as" is what was found, and usually names the crate.

- **Thousands, under Cargo's home or as registry paths with no stand-in.**
  The file was not built by the scripts: a plain `cargo build --release` or
  `trunk serve` has replaced it. Build again with `scripts/build_native.py`
  or `scripts/build-web.sh`.
- **A few `.rs` paths in a build that is otherwise clean.** The flags did not
  reach one compilation. With a `--target` that is a build script's or a
  macro's own path, written into the code it generates, and only changing or
  replacing the dependency removes it.
- **A folder, not a `.rs` file.** A dependency keeps a path as data:
  `env!("CARGO_MANIFEST_DIR")` or `env!("OUT_DIR")` in a string. No flag
  rewrites data, so the dependency has to change or go.
- **Under the home folder and nothing more exact.** The build read something
  from a place the scripts do not know of. Find what the excerpt names, and
  move it into the checkout or leave it out.
- **"Cargo wrote to ..., which is not where it said it would build".** A
  `--target-dir` or `--config` argument moved the build after the flags were
  made. Give the build directory in `CARGO_TARGET_DIR` or a configuration
  file, where Cargo can be asked about it first.
- **The builder's user name, or the shape of a home folder.** In a tar,
  archive again with the command under [Native packages](#native-packages).
  In a file, read the excerpt, and see the two switches described above.
- **A file the check refuses.** Check the folder it was made from, immediately
  before it is made, and record that the file itself was not read.
- **"the check cannot be trusted".** The check came out wrong on one of its
  own cases, on this system or after a change to it. Nothing it says about a
  build means anything until that is fixed.

If what is reported is plainly not a path of yours - other text that happens
to hold a short folder name - that is a fault in the check, and worth an
issue. Read the line before posting it: it names a file by its full path
when the file is outside the folder the check was run from. The check already
passes over the game's own source paths and the stand-ins for this reason,
and a new case belongs beside them.

## Third-party notices

A copy of the game contains other people's work: the crates it is built from,
two fonts that two of those crates embed, the Rust standard library, code from
elsewhere inside Bevy's shaders, in the Linux build the protocol descriptions
that one crate is generated from, and in the Windows build the code of
Microsoft's that its linker adds. Their licenses allow all of it to be
redistributed, and most ask one thing in return: that the copyright notice and
the license text travel with every copy. Microsoft's terms ask more of whoever
distributes the Windows build than a notice: [The C runtime](#the-c-runtime)
says what. [`THIRD-PARTY-NOTICES.txt`](../THIRD-PARTY-NOTICES.txt), at the top
of the repository beside `LICENSE`, is those notices in one text file, and it
goes into every package: `index.html` has Trunk copy it into `dist/`, where the
page links to it, and each native package carries it beside `LICENSE` (the
layouts below show both). One file serves every platform. It lists every crate
that goes into making any build, and a few that go into none
([How the file is made](#how-the-file-is-made) says why), so a given build
contains less than it lists.

The file is generated, committed, and held to what the generator writes:

```sh
python3 tools/generate_notices.py           # write the file
python3 tools/generate_notices.py --check   # fail if the file is stale
```

`--check` is one of the [required checks](../CONTRIBUTING.md#required-checks),
so a change to `Cargo.lock` that does not bring the notices along cannot be
merged. The script needs Python 3.11 or newer, `cargo-about` at exactly the
pinned version, and the crates already downloaded (`cargo fetch --locked`); it
reads nothing from the network. It took about 20 seconds on an Apple silicon
Mac on 2026-12-01, nearly all of it `cargo-about` reading the crates, and 40
seconds as a step of CI's `web` job, where the file came out byte for byte as
that Mac had written it.

The file is UTF-8 and **begins with a byte-order mark**, on purpose. A `.txt`
has nowhere else to say how it is encoded, and a static host may send it as
plain text and name no character set. Served that way on 2026-12-01 without the
mark, Chrome 158, Firefox 161 and Safari 26.6 each read it as Windows-1252, and
every copyright sign and accented letter in other people's names came out
wrong ("Â©", "GrÃ¤ÃŸlin"). With the mark, all three read it as UTF-8. The
generator writes the mark, `.editorconfig` tells an editor to keep it, and
`scripts/verify_web_build.py` refuses a distribution whose copy lacks it.

### How the file is made

[`cargo-about`](https://github.com/EmbarkStudios/cargo-about) lists the crates
and finds each one's license text. It reads [`about.toml`](../about.toml),
which names the same eight licenses and the same six targets as `deny.toml`,
and the script refuses to run if the two files differ, so **a new release
target, or a ninth license, is added to both in the same pull request**. It
also refuses a target that `rustc --print target-list` does not have, in
either file. Neither tool treats a misspelled target as an error: each reads
the graph as if that platform were not there and reports success, and with
one letter wrong in the Linux target `cargo-about` listed 431 crates instead
of 469 and exited 0. The notices leave out the crates that only the tests use
and keep the ones that only build scripts use; `about.toml` says why. On
2026-12-01 that was 469 crates.

Six of them go into no build. `cargo-about` reads the six targets in one pass,
over Cargo's graph for every platform at once: each crate has every feature that
any platform switches on, and a crate's dependency is kept when any of the
targets would compile it, even a target that does not compile that crate. Only
the browser build switches on `wgpu-hal`'s GL backend, and with it on, the tool
lists what the backend uses in a native build: `khronos-egl`, and on Windows
`glutin_wgl_sys`, with the three crates that `glutin_wgl_sys`'s build script
uses (`gl_generator`, `khronos_api` and `xml-rs`). And `rustix` 0.38, which only
the macOS and Linux builds compile, uses `windows-sys` 0.59 on Windows alone.
Run for one target at a time on 2026-12-04, the tool listed exactly the crates
Cargo compiles for that target, 463 between the six. The license check reads the
same six crates, for the same reason.

Where a crate offers a choice of licenses it is taken under MIT when it offers
that. MIT is the game's own license, and a crate's MIT text is its own, with
its own copyright line. Taken under Apache-2.0 first, the same graph gave a
file twice the size, most of it one license repeated.

The script, not the tool, writes the file, because the tool reports success
in several cases where its output would be wrong. Each is something the script
checks, and each was seen on this graph:

- **A crate for which the tool finds no text gets the license's standard text
  with a blank copyright line**, `Copyright (c) <year> <copyright holders>`, and
  the tool exits 0. That happened to 68 of the 469: 43 ship no license file at
  all, 18 ship one under a name the tool does not read (17 name it
  `license-mit`, and `blake3` names its copy `LICENSE_A2`), 4 ship the Apache
  License without its appendix, which the tool takes for another license, and 3
  keep the text inside a larger file. The script stops on any such crate until
  `tools/notices/notices.toml` says where its text really is.
- **A blank line can come from a crate's own files.** One crate carries the
  unfilled MIT template in a folder of license texts, and the tool prints it.
  So the script reads every text, wherever it came from, for a field that a
  template leaves to be filled in: a year, a name, an owner or a notice in
  angle, square or curly brackets. That is a list of the spellings templates
  are known to use, not a proof that a text was filled in. Two such lines are
  allowed, each only as the license that has it prints it: the Apache License
  and the GNU Lesser General Public License both end with an appendix on how
  to apply them, with a line to fill in.
- **The tool prints the chosen license's text and nothing else a crate
  ships.** A `NOTICE`, an `AUTHORS` file, the notices of other projects whose
  code a crate includes: all dropped without a word. So every file in a crate
  that is named like license or notice material, at any depth, has to be
  printed or be listed in `notices.toml` with the reason it is left out. The
  name counts if one of its words is one of about two dozen (`license`,
  `copying`, `notice`, `authors`, `third-party`, `legal`, `OFL` and the
  like), or if the file lies in a folder named for such material. One kind of
  file needs no entry, because there are hundreds: the whole Apache License
  and nothing else, at the top of a crate that offers it and was taken under
  another license. The script compares such a file with the license as the
  Apache Software Foundation publishes it, whole. A file that holds the
  Apache License and anything more, such as the license file of the six
  `lexical` crates, which is where the Boost license's text comes from, does
  not pass that way. Nor does a copy deeper in a crate: the text is the same
  for every work, so only its place says whose license it is.
- **A crate's only copyright line can be in a file that is left out.**
  `ctrlc` and `glam` ship an MIT text that names nobody, and name their
  holder only where their copy of the Apache License fills in its appendix;
  `adler2` does the same in the text of a third license. So a filled-in
  appendix line passes only when the same line is printed for the crate, and
  a file listed as left out is asked for when it carries a copyright line
  and nothing printed for the crate names a holder. Those three files are
  printed whole for the line they carry.
- **A notice can belong to a crate that does not carry it.** Source files of
  four AccessKit crates say they are governed by a file that only their
  repository holds, and two families of crates keep their copyright statement
  there. Nothing in the crate's folder asks for such a file, so
  `notices.toml` names the crates that need one, without a version: when a
  crate moves on, the entry that met the need for the old version goes stale,
  and the script stops until the file has been read again at the new
  version's commit.
- **A manifest does not mention a font.** `bevy_text` embeds a subset of Fira
  Mono and `sctk-adwaita` embeds Cantarell, both under the SIL Open Font
  License, and both crates declare `MIT`. The script finds font files by how
  they begin as well as by name, in every crate, and stops if one is not in
  `notices.toml`'s list. It cannot see a font written into source code as an
  array of numbers.

It also stops if a crate would lack a text for a license the tool took it
under (two, where its expression joins them with AND) or be printed under one
its manifest does not offer, if a text kept from a repository does not come from
the commit the crate was published from, and if the installed `cargo-about` is
not the pinned version: another version can find texts differently, and "the
file is out of date" would be the wrong thing to say about that.

### When the check fails

After a change to `Cargo.lock`, run `python3 tools/generate_notices.py`. If it
writes the file, read the difference and commit it with the dependency change.
If it stops, each line says what it found and which table of
`tools/notices/notices.toml` wants an entry; the top of that file describes
the tables. The rule for every entry is the same: **read the file before
deciding about it, and never settle a crate with a text from another version
or one you have not read.** When the script says an entry names a crate that
is in no build, the crate has usually changed version: remove the entry, run
again, and settle what the script then asks for from the new version's files.
For a crate that ships no license text, look for it in this order:

1. in the crate, under a name or in a shape the tool did not recognise;
2. in a sibling crate published from the same commit of the same repository
   (`.cargo_vcs_info.json` in each crate names the commit);
3. in the crate's repository at that commit. Read the one file, check that it
   is what the repository holds (`git hash-object` on your copy gives the blob
   hash the host shows), and keep it under `tools/notices/upstream/`, in a
   folder named for the repository and the commit, with where it came from
   in the entry's `source`. The script holds both to the commit the crate
   names;
4. nowhere. Some crates declare a license and publish no text of it anywhere,
   and one records no commit that its repository's text could be tied to.
   If the crate also offers Apache-2.0, it is listed under that, since the
   Apache License is the same text for every work and has no line of the
   crate's own to fill in; the file says so above those crates, which is the
   one place a crate offering MIT is not taken under it. If MIT is all it
   offers, the file prints the license's terms under a statement that the
   crate and its repository give no text and no copyright line. Nothing is
   ever invented to fill the gap.

A license that is not one of the eight is not something this file can accept
by itself: `deny.toml` says who decides.

If `--check` passes for you and fails in CI, or the other way round, two
things differ between machines. The script refuses any `cargo-about` but the
pinned one, so that is ruled out first. The other is where Cargo keeps the
crates: `cargo-about` searches each crate's folder with a tool that obeys
ignore files in the folders above it, so a Cargo home that lies inside a git
work tree, or below an `.ignore` file, can make it miss license files that the
runner finds. Nobody has seen that happen here; it is where to look.

### What is written by hand

Four parts of the file come from no tool, and are kept as text under
`tools/notices/sections/`, each with its checksum in `notices.toml` so that an
edit is deliberate. The two written from files in crates also list those
files there, each with its checksum, and the script stops when one changes
or its crate leaves the builds: the part is then read again against the files
as they are. That catches a change to a file a part was written from, not a
new file that should have been read as well.

- **The Rust standard library**, which the compiler adds to every program.
  The Rust project ships a list of the library's copyright notices with its
  documentation (`share/doc/rust/COPYRIGHT-library.html` in a toolchain that
  has the `rust-docs` component). The part does not rest on it: the list
  covers every platform Rust supports and the tools the library is built and
  tested with, 141 crates in Rust 1.100.0, without saying which of them a
  program contains, and in that release it has no entry for four crates the
  library is in fact built from on the game's platforms (`addr2line`,
  `adler2`, `miniz_oxide`, `object`). So the part is written from the crates
  each target's library is built from and from the library's own sources,
  which were searched for copyright lines and statements of origin on
  2026-12-01. It names no versions, so that it stays true from one release of
  Rust to the next, and says which builds contain what.
  `python3 tools/generate_notices.py --check-std` compares the crates the
  installed toolchain's standard library is built from with the list the part
  was written against. It fails on a name the list does not have, and, when
  every target was read, on a name the list has and no target has any more.
  Rust moves on its own timetable, so that comparison is not a required
  check: it runs weekly, as the `std-notices` job of
  `.github/workflows/audit.yml`, which installs the targets `about.toml`
  names. There it is given `--every-target`, which fails the run when a
  target's libraries are not installed, where the plain form reads the
  targets it finds.
- **Code from elsewhere inside Bevy's shaders.** Bevy keeps its shaders as
  text, and a build carries that text, comments included. Five shader files
  in `bevy_core_pipeline` and `bevy_render` say that code in them came from a
  named source file or repository: AMD's FidelityFX, Khronos' PBR Neutral
  tone mapper and one of its Vulkan samples, Baking Lab's ACES fit, Tony
  McMapface, AgX, and Björn Ottosson's Oklab code by way of a Rust file of
  Bevy's own. The text of all five, comments included, was looked for on
  2026-12-01 in the browser build's WebAssembly file and in a macOS release
  executable, and is whole in both; the Windows and Linux builds were not
  looked at. The part reproduces the notice of each source that publishes
  one, and says so where a source publishes none. One comment names no file:
  it says the colour grading's formulas "are taken from Blender's compositor",
  whose source is under the GNU General Public License, version 2 or later.
  The part states that, reproduces nothing for it and claims nothing either
  way, as the owner decided on 2026-12-01. Where a shader cites an article, a
  paper, a talk or a specification for a method, nothing is reproduced: the
  citation is in the shader's text, which the build carries. The statements
  were found by reading the comments of every shader file in the builds'
  crates on 2026-12-01. The script holds the files the part was written from
  to their checksums; a new shader with a source of its own would be in none
  of them, so search the shaders again when Bevy is upgraded.
- **Wayland protocol descriptions from KDE, in the Linux build.**
  `wayland-protocols-plasma` declares MIT and is generated, when it is
  compiled, from thirty protocol descriptions that it carries, each with
  copyright lines and a license tag of its own: seventeen
  `LGPL-2.1-or-later`, ten `MIT-CMU`, one `BSD-3-Clause`, one `MIT`, and one
  with neither lines nor tag. Only `winit` depends on the crate, and it uses
  the bindings from one description, `blur.xml`. What of the rest survives
  into an executable was not established, so the part reproduces the lines
  of all thirty and the four license texts their tags name, as the crate
  holds them. It says nothing either way about whether code generated from
  a description carries the description's license: that question is not
  answered here. The crate's `src/lib.rs` names the descriptions it is
  generated from and is one of the files held to a checksum, so a
  description added upstream stops the script.
- **Microsoft's Visual C++ runtime, in the Windows build.** Microsoft's linker
  adds code of Microsoft's to every program it links: the start-up code always,
  and, in the release build, the parts of the Visual C++ runtime the game uses,
  which the build links in for the reasons [The C runtime](#the-c-runtime)
  gives. The rest of Microsoft's C runtime, the Universal C Runtime, is Windows'
  own and not in the download. Microsoft licenses that code with Visual Studio,
  whose license terms let a program carry it on conditions. The part says what
  the code is, that neither the game's license nor any other in the file covers
  it, and which of those conditions pass to whoever receives the game, as this
  guide reads the terms, and points to Microsoft's terms; the conditions that
  fall on whoever distributes the game are under
  [The C runtime](#the-c-runtime). It names the terms it was written from,
  Visual Studio 2026's as read on 2026-12-04, and it rests on no file of a
  crate, so nothing stops the script when the terms change: read them again when
  the Windows runner moves to another Visual Studio.

### What the file does not cover

It collects the license and notice files that crates carry, and what those
files point to. **A copyright line kept only in a comment inside a source
file**, above code taken from elsewhere, is found by none of the checks. The
shader files and the standard library's sources were read for such lines by
hand, as above; the other source files of 469 crates were not, and the owner
decided on 2026-12-01 that this stays a stated limit and is not audited now.

How much lies behind that limit was counted on 2026-12-01, by one method. Of the
14,433 Rust, C, C++, assembly and shader files of the 469 crates, outside each
crate's top-level `tests`, `benches`, `examples`, `fuzz` and documentation
folders, 1,411 files in 101 crates hold a comment line that begins with
"Copyright" and a year, "(c)" or the sign, or one of a handful of phrases that
open or name a license (the MIT grant, the BSD conditions, the Apache header and
the like). Most repeat the crate's own notice file by file (`winapi` alone has
400). Some are somebody else's: Tailwind Labs' MIT notice above the palette in
`bevy_color`, the Android Open Source Project's lines that `tiny-skia` keeps
from Skia. Which are which was not sorted. The figure is that search's count and
not a property of the crates: a rougher search, by another method, found 1,662
files in 103 crates.

It covers what the builds are compiled from. It says nothing yet about
anything a package might add beside the executable, such as a runtime library
shipped with a Windows download: whoever adds one adds its notice. The same
goes for what a toolchain links in that is not Rust's, but for the code of
Microsoft's in the Windows build, which part 6 covers: the standard library's
part does not cover the start files that the GNU Windows target links
(`crt2.o` and `dllcrt2.o`, from MinGW-w64), and where it says which builds
contain a crate it leaves that target out: no package is built for it
today. Bevy's crate also carries three lookup tables for tone mapping
that no build of the game contains, because the feature that compiles them in
(`tonemapping_luts`) is off; switching it on would bring them into the build,
and their sources' notices would then belong here.

And it is a record of what was found and reproduced, made with care, not
legal advice.

## Native packages

Build native releases on each target operating system rather than assuming that
an untested cross-build is distributable:

```sh
python3 scripts/build_native.py
```

The script runs `cargo build --locked --release` with the flags described under
[Paths of the build machine](#paths-of-the-build-machine), then fails if the
executable holds one of this machine's paths. Arguments are passed on to Cargo,
so `python3 scripts/build_native.py --target x86_64-apple-darwin` builds another
target the same way. Give a build directory in `CARGO_TARGET_DIR` or a
configuration file, not as `--target-dir` or `--config` on the command line:
the flags are made from where Cargo says it will build before it sees those,
and the script fails after the build if Cargo wrote anywhere else. It needs
Python 3.9 or newer and nothing outside the standard library; where Windows
installs Python as `py` rather than `python3`, run
`py scripts\build_native.py`. A plain `cargo build --locked --release` still
builds the game, but not an executable to publish.

Expected release targets are:

| Platform | Typical Rust target | Executable |
| --- | --- | --- |
| macOS, Apple silicon and Intel | `aarch64-apple-darwin` and `x86_64-apple-darwin`, joined | `Go Together` in `Go Together.app` |
| Windows 64-bit | `x86_64-pc-windows-msvc` | `go-together.exe` |
| Linux 64-bit | `x86_64-unknown-linux-gnu` | `go-together` |

Every native package holds the executable and two text files. The macOS
application keeps the two files inside its bundle, in `Contents/Resources/`, as
[The macOS application](#the-macos-application) describes; the Windows package
lays all three out in a folder:

```text
Go Together/
├── go-together.exe
├── LICENSE
└── THIRD-PARTY-NOTICES.txt
```

The Linux archive's folder is `go-together/`. It holds the same three files,
the executable without `.exe`, and adds `install-desktop-entry.sh` and a
`share/` folder holding a desktop entry and its icons: see
[What the archive holds](#what-the-archive-holds).

The game's sounds are compiled into the executable, as Bevy's own shaders and
font are, so the executable needs no file of the game's beside it: a player can
move it anywhere and start it from any directory, and it plays the same. The
only files of its own that it reads are the settings, the Replays and what it
remembers of its window, all kept in the player's application-data folder; an
`assets/` folder put beside it is never read.

`LICENSE` and `THIRD-PARTY-NOTICES.txt` are the two files of those names at the
top of the repository, copied as they are. The second holds the notices of
everything in the executable that the first does not cover; see
[Third-party notices](#third-party-notices).

Archive the folder so that the archive itself names nobody. A zip made with
`zip -r` records owners by number at most, never by name, and one written by
Python's `zipfile`, as the release workflow writes the Windows download, records
no owner at all. A tar records the name and group of whoever made it, on every
member, unless it is told not to, so the Linux download's tar is told:

```sh
# Linux (GNU tar), as scripts/build-linux-release.sh makes it, from a folder
# named go-together, with one time on every member and none in the gzip
# header: see "The Linux archive" below.
tar --format=gnu --sort=name --owner=0 --group=0 --numeric-owner \
  --mtime="@$SOURCE_DATE_EPOCH" -cf - go-together |
  gzip -n >go-together-vMAJOR.MINOR.PATCH-linux-x86_64.tar.gz
```

The macOS download is a zip that `scripts/package_macos.py` makes and checks
itself, as [The macOS application](#the-macos-application) describes.

Each archive records permissions too, and two of the three are chosen. The macOS
zip gives the executable and the folders 755 and every other file 644, which its
script sets and checks. The Linux archive gives the executable,
`install-desktop-entry.sh` and the folders 755 and every other file 644, which
`scripts/build-linux-release-in-container.sh` sets as it lays the folder out.
The Windows zip's are not chosen. The release workflow writes it with Python's
`zipfile` on the Windows runner, where a file has no such permissions, and it
records what Python reports there: 777 for the folder and the executable, 666
for the two text files, in entries marked as made on a FAT file system.
(`zipinfo` lists the executable there as `-rwx---`, which is how it reads a FAT
entry and not what is recorded. What is recorded is the upper half of each
entry's external attributes, which Python's `zipfile` gives as
`external_attr >> 16`: `0o100777` for the executable. In the other two archives
`zipinfo` and `tar -tvzf` list the permissions as they are.) Windows reads none
of it. Elsewhere it depends on the tool. On macOS 26.6.2, on 2026-12-05, copies
of the zip of the [rehearsal](#the-rehearsal-of-2026-12-05) came out as below.
The last three rows are command-line tools, run in a shell whose umask was 022;
Archive Utility is no child of that shell, and was started on the zip with
`open -W -g -a "Archive Utility"`, not by a double-click.

| Extracted with | Folder | Executable | Text files |
| --- | --- | --- | --- |
| Archive Utility, which extracts a zip opened in the Finder | 775 | 664 | 664 |
| macOS's `unzip` 6.00 | 777 | 644 | 666 |
| `ditto -x -k` | 777 | 777 | 666 |
| bsdtar 3.5.3, and Python's `zipfile` | 755 | 644 | 644 |

So a copy of the Windows download unpacked on a Mac can be writable by that
Mac's other accounts, which matters to whoever keeps it there and to nobody who
runs it on Windows. It was not extracted on Linux.

Then check the archive, not only the folder it was made from:
`python3 scripts/machine_paths.py check go-together-vMAJOR.MINOR.PATCH-*`
reads into it and fails on an owner's name as it does on a path. See
[Checking what is published](#checking-what-is-published).

What each platform's package is, and what remains to do. No download is to be
signed with a certificate that Windows or macOS recognises, so the certificate
signing named below is work for if that is ever taken up:

- **macOS:** a universal application bundle, `Go Together.app`, in a zip,
  which `scripts/package_macos.py` makes, signs ad hoc and checks; see
  [The macOS application](#the-macos-application). It is not notarized, so
  the first time a player opens a downloaded copy, macOS declines to open it
  until they choose Open Anyway in System Settings > Privacy & Security.
  Signing it with a Developer ID and having Apple notarize it would remove
  that step, and needs an Apple Developer account, which the owner decided
  against on 2026-11-26.
- **Windows:** the executable opens no console window, carries its icon and its
  version information, and needs no runtime library that Windows lacks, all from
  the build itself (see [The Windows executable](#the-windows-executable)). The
  download is not signed, so Windows may warn before the game first runs: test
  what SmartScreen does with a downloaded copy, and a launch from a standard
  user account. Signing the executable and the final archive with an
  Authenticode certificate, and timestamping the signature, would come only with
  signing.
- **Linux:** `scripts/build-linux-release.sh` builds the executable in
  AlmaLinux 8, for an old enough glibc, and makes the archive, with a
  desktop entry and the icons it names: see
  [The Linux archive](#the-linux-archive). Packaging as AppImage, Flatpak,
  or distribution packages, and an arm64 build, would be separate future
  work.

Do not describe a native package as signed or notarized until the final,
downloadable bytes have been verified.

## The macOS application

The macOS download is a zip that holds one application bundle,
`Go Together.app`, which runs on Apple silicon and on Intel Macs. One script
makes it and checks it, on a Mac with the Xcode command-line tools and Rust's
standard library for both of the Mac's targets:

```sh
rustup target add aarch64-apple-darwin x86_64-apple-darwin
python3 scripts/package_macos.py
```

It builds the release executable twice with `scripts/build_native.py`, once
for each target, and joins the two with `lipo` into one universal executable,
of which a Mac runs the half that is its own. Around it, it makes the bundle:

```text
Go Together.app/
└── Contents/
    ├── Info.plist
    ├── MacOS/
    │   └── Go Together
    ├── Resources/
    │   ├── go-together.icns
    │   ├── LICENSE
    │   └── THIRD-PARTY-NOTICES.txt
    └── _CodeSignature/
        └── CodeResources
```

Then it signs the bundle ad hoc and checks the signature, archives it as
`go-together-vMAJOR.MINOR.PATCH-macos.zip`, extracts that zip again and
checks the signature of what comes out, and runs
[the check of what is published](#checking-what-is-published) on the bundle
and on the zip. It stops at the first step that fails. Both are written to
the `macos` folder of Cargo's build directory (`target/macos/` unless Cargo is
told otherwise), or to the folder given with `--output`, replacing what an
earlier run left there under the same two names. On a GitHub runner, whose
account is called `runner`, give it `--name-is-a-word`, which it passes on to
the check, as the [release workflow](#the-release-workflow) does on its
`macos-26` runner. Each half is a release build with link-time optimization, so
a first run takes as long as two of those: on 2026-12-04, on an Apple M4 that
was building other things too, about 18 minutes for the arm64 half and 23 for
the Intel one, from a clean build directory. A run whose two builds were current
took two minutes that day, and 15 seconds on 2026-12-05.

Three things in that layout are choices:

- **`LICENSE` and the notices are inside the bundle**, in
  `Contents/Resources/`, and nothing lies beside it in the zip. The bundle is
  what a player keeps: it is the copy they drag to Applications, and a file
  beside it would stay behind in Downloads. A zip that holds one item is also
  one that Archive Utility extracts as it is, where several would come out in
  a folder of their own. A player finds the two files with the Finder's Show
  Package Contents, in `Contents/Resources/`.
- **The executable is called `Go Together`**, not `go-together` as Cargo
  names it. winit makes the application menu and titles its items with the
  process's name, which is the executable's file name: "About Go Together",
  "Hide Go Together" and "Quit Go Together", where Cargo's name would give
  "Quit go-together".
- **There is no `assets/`.** The game's sounds are compiled into the executable,
  as in every native package, so the executable needs no file of the game's
  beside it (see [Native packages](#native-packages)).

**`Info.plist`** is written from `Cargo.toml` and `LICENSE` each time the
script runs, so that the version and the copyright line are kept in one place
each, and `plutil -lint` checks it:

| Key | Value | What it is for |
| --- | --- | --- |
| `CFBundleIdentifier` | `io.github.skutai.go-together` | Names the application to macOS; the same name the browser build's storage keys begin with |
| `CFBundleName` | `Go Together` | The name in the menu bar and in the About window |
| `CFBundleExecutable` | `Go Together` | The executable in `Contents/MacOS/` |
| `CFBundleIconFile` | `go-together.icns` | The icon in `Contents/Resources/` (see [Icons](#icons)) |
| `CFBundleShortVersionString` and `CFBundleVersion` | `1.0.0` | The version in `Cargo.toml`, as three numbers |
| `LSMinimumSystemVersion` | `11.0` | The oldest macOS it is built for, below |
| `NSHighResolutionCapable` | true | Drawing at a Retina display's full resolution |
| `NSHumanReadableCopyright` | `Copyright (c) 2026 SKutai` | `LICENSE`'s copyright line, which the About window shows |
| `LSApplicationCategoryType` | `public.app-category.board-games` | The kind of application, from Apple's list of categories |
| `LSSupportsGameMode` | false | That Game Mode is not wanted, below |
| `CFBundlePackageType` | `APPL` | That the bundle is an application |
| `CFBundleInfoDictionaryVersion` | `6.0` | The version of the file's format, which every bundle states |
| `CFBundleDevelopmentRegion` | `en` | The language the bundle is written in; it has no translations |

Apple allows digits and periods only in the two version keys: three numbers
in `CFBundleShortVersionString`, one to three in `CFBundleVersion`. So a
pre-release such as `1.0.0-rc.1` is written `1.0.0` in both, the version it
leads to, and the zip's name and the Home screen keep it whole.

Some keys that bundles often carry are left out on purpose:
`CFBundleDisplayName`, which is for a name that differs from the bundle's or is
translated; `NSPrincipalClass`, which only `NSApplicationMain` reads, and the
game never calls it, since winit makes the application object itself; the `DT`
keys and `BuildMachineOSBuild`, in which Xcode records its SDK and the system it
ran on, which tell a player nothing and would describe the build machine; and
usage descriptions such as `NSMicrophoneUsageDescription`, the reasons macOS
shows when an application asks for the microphone, the camera, a protected
folder and the like, none of which the game asks for.

**It declines Game Mode.** macOS reads `LSApplicationCategoryType` to tell that
an application is a game, and from macOS 14 on it can turn Game Mode on while a
game is full screen and in front, keeping background activity down for steadier
frame rates. From macOS 26 on it also reads
[`LSSupportsGameMode`](https://developer.apple.com/documentation/bundleresources/information-property-list/lssupportsgamemode),
which Apple asks a game that is not demanding enough to benefit from Game Mode
to set to NO. A board game that waits on its players is such a game, so the
bundle sets it to false, which is NO in an `Info.plist`. Whether Game Mode turns
on, with the key or without it, was not tried here.

**It is built for macOS 11 and later.** Both halves are built with
`MACOSX_DEPLOYMENT_TARGET=11.0`, which the linker records in each as the oldest
macOS it runs on, and `LSMinimumSystemVersion` says the same, so that an older
macOS refuses to open the bundle rather than start it and fail. The script reads
what each half of the universal executable records (`vtool -show-build`) and
fails if it is not 11.0. Cargo does not build again when only
`MACOSX_DEPLOYMENT_TARGET` changes, so before it builds a half, the script reads
what the build Cargo would reuse records. A build for an older macOS loses the
game's own crate, so that the executable is linked again for 11.0;
`build_native.py --target x86_64-apple-darwin`, run on its own, leaves one for
macOS 10.12. A build for a later macOS may hold crates compiled for one, and
there the script stops and asks for `cargo clean`.

11.0 is the first macOS that runs on Apple silicon, so the arm64 half can record
nothing older, and it is Rust's own default for that target. The Intel half
could go lower. Rust's default for `x86_64-apple-darwin` is 10.12, and of the
crates that open the window and draw in it, as `Cargo.lock` pinned them on
2026-12-04, winit 0.30.13 states macOS 10.11 or later and wgpu-hal 30.0.1 states
that its Metal back end's minimum is 10.13. It is held at 11.0 all the same, so
that one `LSMinimumSystemVersion` is true of the whole bundle and only one
oldest macOS needs to be borne in mind. What that leaves out is the Intel Macs
that cannot run macOS 11, all of them made in 2013 or earlier, as Apple's list
[macOS Big Sur is compatible with these computers](https://support.apple.com/en-us/HT211238)
shows. The game has been tried on macOS 26 only, on Apple silicon, with the
Intel half under Rosetta: 11.0 is what the build records and states, not a
version it has been seen to run on, and no Intel Mac has run it.

**It is signed ad hoc, as a whole.** An Apple silicon Mac runs no arm64 code
that has no signature, though Intel code under Rosetta needs none, and an ad-hoc
signature is one that names nobody: it holds the hashes of what it covers and no
certificate. The linker gives each arm64 executable one as it links it, but that
one covers the executable alone. A bundle's signature also covers its
`Info.plist`, which is bound into the executable's signature, and every file in
`Contents/Resources/`, whose hashes are kept in
`Contents/_CodeSignature/CodeResources`: change any of them afterwards and the
bundle no longer verifies. So the script signs the bundle once everything is in
it (`codesign --force --sign -`) and checks it with
`codesign --verify --strict --deep`, where `--deep` also checks any code nested
in the bundle, of which there is none today. It asks for no hardened runtime and
no entitlements, which notarization and the App Sandbox need and the game does
not. Call the download signed ad hoc, never signed: it carries no one's
identity.

On 2026-12-04, on macOS 26.6.2, a bundle laid out as above whose executable
carried only the linker's signature failed `codesign --verify --strict --deep`
with "code has no resources but signature indicates they must be present". A
copy of it with the quarantine attribute, extracted by Archive Utility, was
refused as damaged, where the same bundle signed as a whole was reported as
unverified, which the next paragraph describes.

**What a player meets.** A browser gives what it downloads the quarantine
attribute, and Archive Utility, which extracts a zip opened in the Finder, gives
it to the bundle and to every file in it. macOS checks a quarantined application
the first time it is opened, and this one, neither notarized nor signed with a
Developer ID, does not pass. On 2026-12-04, on macOS 26.6.2, a copy of the zip
given that attribute and extracted by Archive Utility still verified with
`codesign --verify --strict --deep`; `spctl --assess -vv --type execute` said
"rejected", and `syspolicy_check distribution` reported it as signed ad hoc (a
warning) and as having no notarization ticket (fatal). Opened, it showed no
window, and a dialog said "Go Together.app" Not Opened, that Apple could not
verify that it is free of malware that may harm the Mac or compromise the
player's privacy, and offered Done and Move to Trash. That is the message for an
application nobody vouches for. A copy whose signature no longer matches what it
holds is called damaged instead, with no way offered to open it. While the
dialog was open, a process for the game existed, started from a read-only copy
of the bundle in a hidden folder of macOS's own, App Translocation, which is how
macOS runs a quarantined application that has not been moved. Done ended it and
left the copy where it was, still quarantined.

From there, Apple's guide
[Open a Mac app from an unknown developer](https://support.apple.com/guide/mac-help/open-a-mac-app-from-an-unknown-developer-mh40616/mac)
has the player go to Security in System Settings > Privacy & Security and click
Open Anyway, a button that is there for about an hour after they tried to open
the application, then enter their login password and click OK. macOS keeps the
application as an exception to its security settings, and it opens with a
double-click after that. The guide's pages for macOS 11 and 12 put Open Anyway
in System Preferences > Security & Privacy > General, there for about an hour
too, and also have the player Control-click the application and choose Open.
Apple's [Safely open apps on your Mac](https://support.apple.com/en-us/102445)
has the player click Open Anyway in Privacy & Security too, after which the
warning appears again and they click Open; it mentions no password and no hour.
That part is Apple's account and was not clicked through here.

**The zip** holds the bundle's folders and files, each with its name, its
permissions (the executable and the folders 755, every other file 644) and one
time, and nothing else. A zip made by `ditto` with its defaults carries each
file's extended attributes as `._` members beside the file, or, with
`--sequesterRsrc`, in a `__MACOSX` folder; extracted by a tool that does not
know that convention they become files inside the bundle, which its signature
does not cover. This zip records no owner, so it cannot name the account that
made it. The time is that of the checkout's HEAD commit, which is the commit the
bundle was built from unless the checkout holds changes not yet committed, or
`SOURCE_DATE_EPOCH` when it is set, so that two zips of the same bundle are the
same bytes. The script checks that the zip holds exactly the bundle's files,
byte for byte and with those permissions, extracts it with `ditto`, and checks
the signature of the copy.

A zip's own field for a member's time holds a date and a time of day and no
time zone, so the script fills it in as UTC, and gives every member the same
moment again in Info-ZIP's extended-timestamp field. Archive Utility and
`unzip` read that field, so a copy extracted by either shows the commit's
time in the player's own zone; `ditto` reads only the first and shows the
UTC time of day as local. On 2026-12-04 a zip of a signed bundle made by
`ditto` with its defaults, extracted by `unzip`, left ten `._` files inside
the bundle, which then failed `codesign --verify` with "a sealed resource is
missing or invalid".

**Seen** on macOS 26.6.2 on an Apple M4, with bundles and zips that the script
made, on 2026-12-04 unless a line gives another day:

- Opened with `open` and through the Finder, the game showed its window,
  titled Go Together, at Home: macOS's accessibility interface listed its
  Play, Replays, Settings and Help buttons. The application menu read About
  Go Together, Hide Go Together and Quit Go Together, Quit Go Together ended
  it, and the Dock listed it while it ran.
- Started with `open --env HOME=<folder>`, it looked for its settings and its
  Replays in that folder's `Library/Application Support/Go Together`, where
  the bare executable keeps them. A folder put where `controls.json` goes and
  a file put where `replays/` goes were both reported, the first by its
  path.
- `open --arch x86_64` started the Intel half under Rosetta: the kernel
  marked the process as translated, Rosetta's runtime was loaded into it,
  and it reached Home as the arm64 half did.
- On 2026-12-05, with `LSSupportsGameMode` added, the bundle again reached Home
  when started with `open --env HOME=<folder>`.
- On 2026-12-05, with the game's sounds compiled into the executable, the bundle
  from a zip that the release workflow made on its `macos-26` runner logged no
  missing file when started with `open --env HOME=<folder>`, and Core Audio
  reported its audio output running. No sound was listened to.

## The Windows executable

A build for Windows differs from the others in three ways. It opens no console
window, and the executable carries the game's icon and version information, both
settled as it is built; and the build that `scripts/build_native.py` makes with
Microsoft's tools, as the release workflow does, needs no runtime library that
Windows lacks, since it links the Visual C++ runtime in and takes the Universal
C Runtime from Windows. None of it reaches a build for another target.

**It is built for 64-bit x86 Windows 10 and later.** That is what Rust supports
for its `x86_64-pc-windows-msvc` target: Windows 10 and Windows Server 2016 and
later, as Rust's
[platform support](https://doc.rust-lang.org/rustc/platform-support.html) page
says. Windows 7 and older are turned away by what the executable imports, and so
are Windows 8 and 8.1 without an update of Windows that brings the Universal C
Runtime, as read from its import table and not tried. The six DLLs of the
Universal C Runtime that it imports are part of Windows from Windows 10 on, and
Windows 8.1, 8 and 7 have them only through such an update, the first of which
was KB2999226. It imports `WaitOnAddress`, `WakeByAddressSingle` and
`WakeByAddressAll` from `api-ms-win-core-synch-l1-2-0.dll`, and
`RoGetActivationFactory` from `api-ms-win-core-winrt-l1-1-0.dll`, and
Microsoft's documentation gives each of those functions as needing Windows 8 or
later, so Windows 7's loader refuses the executable before the game starts, with
that update or without it. Whether Windows 8 or 8.1 with the update starts the
game is not shown by its imports, and was not tried: for one of them,
`ProcessPrng` from `bcryptprimitives.dll`, Microsoft's documentation gives
Windows 8, but [the change](https://github.com/rust-lang/rust/pull/121337) that
brought it into Rust's standard library says that Windows 10 introduced it. Its
header turns nothing away: the subsystem version in it, which Windows reads as
the oldest version that may start it, is 6.00, Windows Vista's, as Microsoft's
linker sets it by default. The game has been seen only in the virtual machine
described under [Icons](#icons), on Windows 11 on an Arm machine, which runs the
x86-64 executable under emulation: Windows 10 is what Rust supports, not a
version the game has been seen to run on, and no x86-64 machine has run it.

### No console window

`src/main.rs` makes a release build for Windows a program of Windows' graphical
subsystem (`windows_subsystem = "windows"`) rather than of the console's.
Started from Explorer, a shortcut or the Start menu, the game opens its own
window and nothing else, where a console program also gets a console window,
which stays behind the game for as long as it runs. A debug build keeps the
console, where its log is wanted while working on the game: the attribute is
given only when `debug_assertions` is off, and other targets ignore it.

What a player gives up is the console's text: Bevy's log, warnings included,
and the message of a panic, all of which go to standard error. A program of
the graphical subsystem started from Explorer has no standard error, and what
is written there is lost.

Started from a terminal, it shows nothing there either. On 2026-12-04, in the
virtual machine described under [Icons](#icons), the game was started from
Command Prompt and from Windows PowerShell, and nothing of the game's appeared
in either terminal, while it ran or after. The log can still be kept, by
sending standard error to a file as the game starts: from Command Prompt,
`go-together.exe 2> go-together-log.txt`, and from PowerShell,
`Start-Process .\go-together.exe -RedirectStandardError go-together-log.txt`.
Both wrote the log to the file there, with the escape codes that colour it in
a terminal. Windows PowerShell's own `2>` does not: given the game, it left
the file empty.

The game writes no log file of its own. One would keep the log for a player
who did not start the game from a terminal, to send with a bug report; it is
not part of this build. The bug report form asks for the log where the game
was started from a terminal, and tells a player on Windows how to keep it
with one of the commands above.

### Icon and version information

Cargo's build script, `build/main.rs`, runs before the game is compiled. For a
Windows target it writes an object file holding the executable's resources into
the build's output folder and has Cargo give it to the linker for the binary
target alone - the executable, and the test harness Cargo builds from it - not
for the library or the integration tests; for any other target it does nothing.
The resources are:

- **The icon:** every image of `icons/go-together.ico`, in the file's order,
  and a group that lists them, from which Windows picks the image for the size
  it draws. Explorer shows it, for the file and for a shortcut to it. The
  running game's taskbar button shows the window's icon instead (see
  [Icons](#icons)).
- **The version information,** which the Details tab of the file's Properties
  shows:

  | Field | Value |
  | --- | --- |
  | `FileDescription` | `Go Together` |
  | `ProductName` | `Go Together` |
  | `FileVersion`, `ProductVersion` | `Cargo.toml`'s `version` as written: `1.0.0`, or `1.0.0-rc.1` |
  | `InternalName` | `go-together` |
  | `OriginalFilename` | `go-together.exe` |
  | `LegalCopyright` | the copyright line of `LICENSE` |

  Windows shows `FileDescription` as the program's name, in Task Manager among
  other places, so it holds the game's name and not a description. The numeric
  versions beside the text hold four numbers of up to 65,535 each: the version's
  three, then 0, since the game has no build number. The Details tab gives the
  file version from those numbers, 1.0.0.0, and the product version as written.
  A pre-release keeps its three numbers and is marked as a pre-release, so
  `1.0.0-rc.1` is 1.0.0.0 with that flag set, and build metadata after a `+` is
  left out of the numbers. A version with a number above 65,535 stops the build
  with a message that says so. There is no `CompanyName`. Microsoft's
  documentation of the resource calls that field required, but Windows runs a
  program without it and shows it only where it is set; no company publishes the
  game, and `LegalCopyright` names whose it is. The fields `Comments`,
  `LegalTrademarks`, `PrivateBuild` and `SpecialBuild` have nothing to say.

No resource compiler runs. `build/windows_resources.rs` writes the object
itself, in the form that a resource converter, Microsoft's `cvtres` or LLVM's
`llvm-cvtres`, gives it: a COFF object whose sections `.rsrc$01` and `.rsrc$02`
hold the resources' directory and their data. Microsoft's linker merges those
into the executable's `.rsrc` section, and GNU ld's default linker script does
the same. The alternatives were Microsoft's `rc.exe`, which the Windows SDK puts
on `PATH` only in a developer prompt, MinGW-w64's `windres`, or a crate that
finds and runs one of them, such as `embed-resource` or `winresource`. Each
needs a tool found on each machine that builds the game, and a crate adds a
dependency with its notices. Written directly, the object needs neither, is the
same bytes wherever it is built, carries no timestamp, and names no path: it
holds the icon's bytes, not its file name. `tests/windows_resources.rs` reads
the object back on every host. It also has the writer make the object for a copy
of the icon cut down to two images, and compares that byte for byte with what
`llvm-rc` and `llvm-cvtres` make of a resource script giving the same resources;
[docs/TESTING.md](TESTING.md#icon-tests) says what the game's own object was
compared with, and what was not.

### The C runtime

A program built for an `*-windows-msvc` target uses Microsoft's C runtime, which
comes in two parts: the Visual C++ runtime, with the start-up code that every
program linked with Microsoft's tools carries, which comes with Visual Studio;
and the Universal C Runtime, the C standard library itself, which is part of
every Windows from 10 on and kept up to date by Windows Update. Rust links both
dynamically unless told otherwise. The executable then needs `VCRUNTIME140.dll`,
which comes with Visual Studio's redistributable package and not with Windows,
and a player who never installed that package would be told that the DLL was not
found, and get no game.

So `scripts/build_native.py` gives a build for such a target three flags.
`-Ctarget-feature=+crt-static` links the whole runtime into the executable, and
two arguments to Microsoft's linker, `/NODEFAULTLIB:libucrt.lib` and
`/DEFAULTLIB:ucrt.lib`, take the Universal C Runtime back out: they drop its
static library, which `crt-static` asks for, and link its import library in its
place. The Visual C++ runtime and the start-up code are then in the executable,
and the Universal C Runtime's functions come from Windows' own `ucrtbase.dll`,
through the `api-ms-win-crt-*` DLLs that stand for it. Microsoft links its
Windows App SDK the same way. The owner chose this on 2026-12-05. The Windows
job of the [release workflow](#the-release-workflow) fails unless the executable
imports those DLLs and neither `VCRUNTIME*.dll`, the Visual C++ runtime's, nor
`MSVCP*.dll`, the C++ standard library's, and names the Windows GUI subsystem.

Cargo ignores `rustflags` from a configuration file once the script has set its
own (see [Paths of the build machine](#paths-of-the-build-machine)), so the
script adds these itself. It takes the target from `--target`, from
`CARGO_BUILD_TARGET` or, failing both, from the host, and it refuses to build
for an MSVC target and another at once, since the flags would reach both. A
plain `cargo build --release` on Windows still links the runtime dynamically.

The choices not taken, each with its reason:

- **The whole runtime linked in**, as the builds were until 2026-12-05. The
  download then carries the Universal C Runtime's code, under the license terms
  of the Windows SDK, which ask more of whoever distributes the game than Visual
  Studio's do: an indemnity of Microsoft with no exception for claims based on
  Microsoft's own code, a copyright notice of the program's own, and that the
  code not be distributed to run on a platform other than Microsoft's operating
  system. And that code's fixes would reach players only with a new release of
  the game.
- **MinGW-w64's tools**, the `x86_64-pc-windows-gnu` target. The download would
  carry none of Microsoft's code, but the release would be built with another
  toolchain, and would need a notices part for MinGW-w64's runtime, for no
  difference a player would see.
- **The runtime linked dynamically**, Rust's default. The game would not start
  on a Windows without Visual Studio's redistributable package.
- **A copy of `vcruntime140.dll` beside the executable.** The game would start,
  but the copy is one more file in the download, to be kept in step with the
  runner's Visual Studio and not serviced by Windows Update, under the same
  terms as the runtime linked in.

Microsoft advises against linking the runtime into a program, because the
runtime's fixes then reach the program only when it is built again. What is
linked in now is the Visual C++ runtime and the start-up code, and a download of
the game is built again for each release. The one crate that compiles C code for
Windows, `blake3`, does it through the `cc` crate, which compiles for the
linked-in runtime when `crt-static` is set, as every object in the executable
has to; the two linker arguments are what Microsoft's Windows App SDK gives code
compiled that way.

The code that is linked in is Microsoft's, under the license terms of Visual
Studio, which it comes with. They let a program carry what they call
"Distributable Code", on conditions. Their list of it names the runtime's DLLs
and not its static libraries; Microsoft documents linking the runtime in as one
way of deploying a program, and part 6 of `THIRD-PARTY-NOTICES.txt` takes what
is linked in to be Distributable Code, the stricter reading.

Like every program linked with Microsoft's tools, the executable is also linked
with import libraries of the Windows SDK: `ucrt.lib`, and those of Windows' own
DLLs, such as `kernel32.lib`. What an import library gives an executable is the
names of a DLL's functions and small stubs that call them, not the functions'
code. The Windows SDK's list of Distributable Code names its import libraries
beside its static ones, and its terms do not say whether a program linked with
them distributes them. This guide reads it as not, so that none of the SDK's
conditions come with the download. That is a reading, and the license text does
not settle it. If the reading is wrong, the Windows SDK's conditions come with
every build made with Microsoft's tools, the one described here included, and
only a build made with MinGW-w64's tools is free of them; the reasons given
above against linking the whole runtime in, and against MinGW-w64's tools, lean
on this reading.

This guide reads two of Visual Studio's conditions as passing to whoever
receives the game, and part 6 states them: whoever distributes the game must
require those who pass it on, and those who use it, to agree to terms that
protect Microsoft's code at least as much as Microsoft's own terms do, and may
not use Microsoft's trademarks in the game's name or so as to suggest that
Microsoft made or endorses it. Part 6 is written to meet the first, by saying
that Microsoft's code comes to whoever receives the game under Microsoft's terms
and not the game's; that a notice can meet that condition is a reading too. The
others fall on whoever distributes the game, and no notice can meet them:

- The terms ask that the program add significant primary functionality to
  Microsoft's code, and forbid putting that code under a license that would
  require it to be disclosed in source form, or let others modify it.
- They ask whoever distributes the program to indemnify, defend and hold
  Microsoft harmless from any claims, including attorneys' fees, related to its
  distribution or use, except a claim based solely on Microsoft's code.
- They forbid distributing Visual Studio's unreleased components, or a program
  developed with its preview releases or that depends on such components.

Visual Studio's terms were read on 2026-12-04, in the version for Visual Studio
Enterprise 2026, which GitHub's `windows-2025` runner has, with the list of
Distributable Code they point to. The Windows SDK's were read on 2026-12-05 in
the text Microsoft publishes on its Learn site, the terms of the Windows SDK for
Windows 10, with their list; the runner has version 10.0.26100 of the SDK, and
the copy of the terms that version installs was not read. The Windows job of the
release workflow names the versions in its log, in the step "Show the Visual
Studio and Windows SDK the build used". The build does not run in a Visual
Studio developer prompt, so rustc finds Microsoft's tools itself, and the job
has it write down the command it runs to link the executable: the step names the
linker in that command, and the MSVC tools and the Visual Studio installation
that hold it. The import libraries of the Windows SDK and the Universal C
Runtime reach the linker through a variable that rustc sets and does not write
down, so for those the step lists the versions of the SDK installed and names
the ones chosen by the rule of the crate that rustc finds the tools with, a
crate the step's comment names with its version. Read both sets of terms again
when those versions change, and correct this section and part 6 if the terms
have.

A build for `x86_64-pc-windows-gnu`, made with MinGW-w64's tools rather than
Microsoft's, links MinGW-w64's runtime instead, and the script adds no flag for
it. One built on 2026-12-04, on a macOS host with Homebrew's MinGW-w64, needed
no DLL that Windows lacks: its C runtime was the Universal C Runtime, which that
MinGW-w64 builds against, and nothing of GCC's or MinGW-w64's own was left to a
DLL of theirs. No package is built for that target, and part 6 does not speak of
it (see [What the file does not cover](#what-the-file-does-not-cover)).

### What has been seen, and what has not

Built with Microsoft's tools on GitHub's `windows-2025` runner on 2026-12-04,
before the attribute and the flags were added, the executable imported
`VCRUNTIME140.dll` and six of the Universal C Runtime's DLLs, and its header
named the console subsystem: what this section changes, seen where the Windows
release is built. The path check found nothing of the runner in it.

A build for `x86_64-pc-windows-gnu` with all of it in, made on 2026-12-04 on a
macOS host, was run the same day in the Windows 11 virtual machine described
under [Icons](#icons). Started from Explorer, it opened its window and reached
Home, and no console came with it: its process had no child process, where
`cmd.exe` started the same way had a `conhost.exe`, and no console window
appeared. Explorer showed its icon, and the Details tab the version information
above. What a terminal showed of it is under
[No console window](#no-console-window).

Built with all of it in by the [release workflow](#the-release-workflow), with
Microsoft's tools on the same runner on 2026-12-05, and with the whole C runtime
linked in, as the builds then were, the executable imported none of the C
runtime's DLLs: `dumpbin /dependents` named the same twenty-one of Windows' own
as the build of the day before, and neither `VCRUNTIME140.dll` nor any of the
Universal C Runtime's. `dumpbin /headers` named the Windows GUI subsystem.
Microsoft's linker took the build script's object: the executable's resource
section, which the build of the day before did not have, came to 0x1C000 bytes,
the 0x1B618 bytes of the object's directory and data rounded up to a page. The
path check found nothing of the runner in the executable or in the zip made from
it.

Nothing on the runner shows what Windows makes of the resources. A later run of
the workflow that day, 47508881329, built commit 48a9b39 and showed the same,
and its zip was extracted the same day in the virtual machine above by Windows'
own zip folder, as Explorer's Extract All does. The zip reached the machine
without the mark a browser gives a download, so SmartScreen had no part in the
check, which says nothing of what a player sees on the game's first start (see
[Native packages](#native-packages)). Started from Explorer, the executable
reached Home, and no console came with it: its process had no child process, and
no console window appeared. Explorer showed its icon on the file and on a
shortcut to it, and the Details tab the version information above. From Command
Prompt, `2>` kept its log in a file. The
[release checklist](#release-testing-checklist) has these looked at again for
each release.

In that machine the game draws with WARP, the software renderer that Windows
provides for Direct3D 12, and not with the machine's own display adapter. On
2026-12-05, with the executable of run 47508881329, Home drew whole under it,
and a Match drew its interface and its board's intersections and star points,
but neither the board's wood nor its grid lines. Nothing about it was logged,
even with `RUST_LOG` letting wgpu's warnings through. On the board, what did not
draw is drawn with sprites, and what did with meshes; Home's diamond, two
sprites on a screen with no meshes, drew.

Built with the Universal C Runtime taken from Windows, as above, by run
47531854537 of the workflow, from commit 9dd7220 on 2026-12-05, the executable
imported twenty-seven DLLs: the same twenty-one of Windows' own, and six of the
Universal C Runtime's `api-ms-win-crt-*` DLLs. It imported no `VCRUNTIME140.dll`
and named the Windows GUI subsystem, and at 68,598,784 bytes it was 196,608
bytes smaller than the same code built with the whole runtime linked in. Its
zip, extracted in the virtual machine in the same way, and like that one without
the mark of a download, showed the same as run 47508881329's: started from
Explorer, the executable reached Home with no console, Explorer showed its icon
on the file and on a shortcut, and the Details tab its version information.
Windows' peak meter for the game's audio session read nothing while the pointer
rested on Home, and rose when the pointer moved onto Play and again when Play
was clicked, the two moments the game plays a sound there. No sound was listened
to. Under WARP, a Match drew what it had drawn with run 47508881329's
executable, pixel for pixel.

## The Linux archive

The Linux download, `go-together-vMAJOR.MINOR.PATCH-linux-x86_64.tar.gz`, is
made by one script, which needs Docker and nothing else, and which the
[release workflow](#the-release-workflow) runs on its Linux runner:

```sh
scripts/build-linux-release.sh
```

It writes the archive to `target/linux-release/`, or to the folder given as
its argument, and writes nothing else outside the container it starts.

### Why AlmaLinux 8

A Linux program asks for the glibc it was built against or a newer one, so
the system it is built on sets the oldest system it runs on: built on a
current distribution, the game would run on almost nothing older. The
archive is built in AlmaLinux 8, whose glibc 2.28 is older than any current
desktop distribution's, and which AlmaLinux supports with security updates
until 31 May 2029. Built there on 2026-12-04, the newest glibc version the
executable asked for was 2.28 itself, and the build fails if it ever asks
for a newer one.

The image is AlmaLinux's official one on Docker Hub, named in
`scripts/build-linux-release.sh` by a tag and by the digest of that tag's
index, which covers both x86-64 and arm64. The digest decides, so every
build uses the same image until the script names another. The script starts
the container itself with `docker run`, so the release workflow runs it as a
step on its runner, and not as the job's `container:`, where GitHub's own
actions would have to run inside the image as well.

### What the build does

The checkout is mounted read-only, the one variable passed in from the
machine running Docker is the time the archive's members carry (below), and
`scripts/build-linux-release-in-container.sh` does the rest inside the
container:

1. It installs the build's packages from AlmaLinux's own repositories, whose
   signatures dnf checks: `gcc`, `pkgconf-pkg-config`, the headers of the
   two libraries the game links (`alsa-lib-devel`, and `systemd-devel` for
   libudev), `python3.11` for the scripts (the system's `python3` is 3.6),
   and `desktop-file-utils` to check the desktop entry.
2. It makes an account for the build, `gtbuild`, and does the build, the
   checks and the packaging as that account; root then copies the archive
   out, owned by whoever owns the output folder. `scripts/machine_paths.py`
   looks for the name of whoever runs it in what it checks, and an account
   of its own gives it a name that no file holds by chance.
3. It installs rustup 1.29.3 from that release's own address, held to the
   SHA-256 the script records for each architecture, turns rustup's
   self-update off, and installs the toolchain `rust-toolchain.toml` names.
4. It builds with `scripts/build_native.py`.
5. It checks the executable: the newest glibc version it asks for, and the
   libraries it names to the dynamic loader, which must be the ones the
   script lists, no more and no fewer (see
   [What a player's system needs](#what-a-players-system-needs)). So a
   dependency that starts to link another library stops the build.
6. It puts the folder below together, checks the desktop entry with
   `desktop-file-validate`, archives the folder with numeric owners (see
   [Native packages](#native-packages)) and its members in order and at one
   time, compresses it with `gzip -n`, extracts it again, and checks that
   the executable is the one built and that both programs kept their
   executable bit.
7. It runs `scripts/machine_paths.py check` on the archive, in the
   container that made it, since the check knows only the machine it runs
   on.

Every member of the archive carries one time, and `gzip -n` leaves the time
and the name out of the gzip header. The time is `SOURCE_DATE_EPOCH` when
that is set, as reproducible builds agree, and otherwise the time of the
commit being built, which `scripts/build-linux-release.sh` reads with `git`
and passes in; where git can read no commit, it is the current time. So the
archive depends on what it holds and not on when it was made: on 2026-12-05,
two x86-64 builds of one commit, each from nothing, made the same archive,
byte for byte. Two builds on two machines did too, that day: the release
workflow's, for a pull request, on GitHub's x86-64 runner, and a rebuild of
the same files on an arm64 Mac by the same script, under Docker Desktop's
emulation, with `SOURCE_DATE_EPOCH` set to the time of the commit the runner
had built; the two archives were compared whole. Two builds of the same
files, for the same architecture and given the same time, make the same
archive as long as they fetch the same versions of AlmaLinux's packages and
of Rust, as both pairs did, and what a build fetches can still differ from
one day to the next: AlmaLinux's packages, which its repositories update,
and Rust's stable toolchain, which `rust-toolchain.toml` names by its
channel; the log records the versions of both. Everything else is fixed: the
image by its digest, rustup by its checksum, the crates by `Cargo.lock`, and
the archive's order, owners, modes and times by the script. A run builds the
checkout as it stands, so a change not yet committed goes into the archive,
which then carries the time of a commit that does not hold it.

`--platform linux/arm64` builds the same recipe for arm64, which is quicker
for trying a change to it on an arm64 machine; no arm64 build is published.
On an arm64 Mac on 2026-12-04, the arm64 build took 9 minutes, and the
x86-64 one 18 under Docker Desktop's emulation, which is Rosetta, each
from nothing: fetching the packages and the toolchain, then compiling.

Since 1.90, Rust links an x86-64 Linux program with its own `rust-lld`, by
passing `-fuse-ld=lld` to the C compiler, an option upstream GCC took on only
in version 9. AlmaLinux 8's GCC 8.5 carries it: there, on 2026-12-04, it
refused an unknown `-fuse-ld=` value and took `lld`, and the executable's
`.comment` section names LLD 23.1.5 as its linker. So the release is linked
as any newer system would link it, and needs no other toolchain.

### What the archive holds

```text
go-together/
├── go-together                 the game
├── LICENSE
├── THIRD-PARTY-NOTICES.txt
├── install-desktop-entry.sh
└── share/
    ├── applications/
    │   └── io.github.skutai.go-together.desktop
    └── icons/hicolor/<size>x<size>/apps/
        └── io.github.skutai.go-together.png
```

The archive's name says the architecture as well as the system, since an
arm64 Linux machine cannot run it, and an arm64 build could be published
beside it under a name of its own. The folder is `go-together`, with no
version and no space, so that a later version unpacked over it keeps a
desktop entry that points into it working, and so that it is easy to type.

A player extracts the archive anywhere and starts `go-together/go-together`.
To add the game to the desktop's list of applications, with its icon, they
run `go-together/install-desktop-entry.sh` as themselves, never as root. It
copies the entry and the icons under `share/` into `~/.local/share`
(`$XDG_DATA_HOME` where that is set), with the entry's `Exec` and `TryExec`
rewritten to the executable beside the script, quoted as the Desktop Entry
Specification asks, and touches the icon theme's folder so that a desktop
that caches icons reads them again. Run again after the folder moves, it
points the entry at the new place, and `--uninstall` takes the entry and
the icons out. It refuses a folder whose path holds an `=` or a `%`. The
specification does not allow an `=` in the path of the program an entry
starts, though `desktop-file-validate` 0.26 and 0.28 passed one on
2026-12-05. It allows a `%`, written `%%`, but GLib, which GNOME's menus are
built on, looks for the program before it undoes the doubling, finds
nothing, and leaves the entry out: on 2026-12-04 `gio launch` refused such
an entry that `desktop-file-validate` passed. The game keeps its settings,
its Replays and what it remembers of its window in `~/.config/go-together`
(`$XDG_CONFIG_HOME/go-together` where that is set), which neither touches.

### The window's name

A Linux desktop finds the desktop entry for a window by the window's name,
which has to equal the entry's file name without `.desktop`: under Wayland
the window's application ID, and under X11 the class in its `WM_CLASS`, or
the class an entry names as its `StartupWMClass`. Through the entry the
window gets its icon under Wayland, and its name and its place in a dock or
a list of running applications.

On Linux the game names its window `io.github.skutai.go-together`
(`platform::APP_ID`, given to Bevy as `Window::name`): the reverse-DNS form
the Desktop Entry Specification recommends, from the address of the game's
repository, and the name the browser build's storage keys already begin
with. The specification allows a hyphen in such a name but recommends
against one, because some related uses of reverse-DNS names do not allow it:
D-Bus object paths and interface names, and Flatpak application IDs.
Neither applies to the game: nothing starts it through D-Bus, and it is not
packaged as a Flatpak. The hyphen stays so that the window, the entry and
the browser build's storage keys share one name, since those keys cannot
change without leaving players' saved settings and Replays behind.

Bevy hands the name to winit, which makes it the window's application ID
under Wayland, where it had none before, and under X11 the class in
`WM_CLASS`, with an empty instance. Unnamed, the window's `WM_CLASS` was the
executable's file name, `go-together`, twice over. On 2026-12-04 `xprop`
read the named window's `WM_CLASS` as `"", "io.github.skutai.go-together"`
under Xvfb, and sway, a Wayland compositor, run without a screen, listed
the window with the same name as its `app_id`. The entry names the class
as its `StartupWMClass` too, for desktops that match by it.

Bevy gives the name to winit on Windows as well, where it becomes the name
of the window's class, and nothing about the game wants that changed; a Mac
does not use it. So the window is named only where the operating system is
neither Windows nor macOS, and tests in `app::window` and `platform::native`
hold the window's name and the entry's file, icon and class to one another.

### What a player's system needs

glibc 2.28 or newer, and the libraries below. The executable names the
first group to the dynamic loader, which will not start it without every
one of them; nearly every installation has them. The game opens the rest
while it runs: a Vulkan loader and a driver always, since wgpu draws only
with Vulkan on Linux, and then the libraries of the display server it
finds, Wayland's where `WAYLAND_DISPLAY` is set and X11's otherwise.

| Library | When | For | Debian, Ubuntu | Fedora, RHEL | Arch |
| --- | --- | --- | --- | --- | --- |
| `libc.so.6`, `libm.so.6`, `libpthread.so.0`, `libdl.so.2`, and on x86-64 `ld-linux-x86-64.so.2` | linked | glibc | `libc6` | `glibc` | `glibc` |
| `libgcc_s.so.1` | linked | GCC's runtime library, which Rust unwinds with | `libgcc-s1` | `libgcc` | `libgcc` |
| `libasound.so.2` | linked | sound, through ALSA | `libasound2t64`, and `libasound2` before Ubuntu 24.04 and Debian 13 | `alsa-lib` | `alsa-lib` |
| `libudev.so.1` | linked | finding gamepads | `libudev1` | `systemd-libs` | `systemd-libs` |
| `libvulkan.so.1` | always | the Vulkan loader | `libvulkan1` | `vulkan-loader` | `vulkan-icd-loader` |
| a Vulkan driver | always | drawing | `mesa-vulkan-drivers` | `mesa-vulkan-drivers` | `vulkan-radeon`, `vulkan-intel`, `vulkan-nouveau` or `vulkan-swrast` |
| `libxkbcommon.so.0` | X11 and Wayland | the keyboard | `libxkbcommon0` | `libxkbcommon` | `libxkbcommon` |
| `libX11.so.6`, `libX11-xcb.so.1` | X11 | the window | `libx11-6`, `libx11-xcb1` | `libX11`, `libX11-xcb` | `libx11` |
| `libXcursor.so.1` | X11 | the pointer | `libxcursor1` | `libXcursor` | `libxcursor` |
| `libXi.so.6` | X11 | input | `libxi6` | `libXi` | `libxi` |
| `libxkbcommon-x11.so.0` | X11 | the keyboard | `libxkbcommon-x11-0` | `libxkbcommon-x11` | `libxkbcommon-x11` |
| `libXrandr.so.2` | X11, if present | seeing the screens change while the game runs | `libxrandr2` | `libXrandr` | `libxrandr` |
| `libwayland-client.so.0` | Wayland | the window | `libwayland-client0` | `libwayland-client` | `wayland` |

Each package named there is the one that held the library in the
distributions below; Debian's names are Ubuntu's, which takes these packages
from Debian. What the libraries need in turn, such as `libxcb`, comes with
them. Mesa's Vulkan drivers cover AMD's and Intel's GPUs, and recent ones
NVIDIA's, whose own driver brings its own. Mesa also has a driver that draws
with the CPU, slowly, for a machine with no other: it is in
`mesa-vulkan-drivers`, and on Arch in `vulkan-swrast`. On RHEL 8 and its
rebuilds it answers only when `RH_SW_VULKAN=1` is set, so a machine there
with no GPU driver, such as a virtual one, starts the game only with that
set.

The game does without libXrandr: under X11 without it, the game says so once
in its log and sees a change in the screens at its next start, or when
something else makes winit read the list again
([Unsafe code](SECURITY.md#unsafe-code) says why it opens the library). Its
package was seen in Ubuntu 24.04 alone, in a container on 2026-12-06; the
names given for Fedora's and Arch's were not looked at there.

### Where it has been tried

On 2026-12-04 the x86-64 archive was tried as a player would try it, in the
official images of five distributions, from the oldest glibc it allows to
the newest. In each, an ordinary account extracted it into a folder whose
path held a space, an apostrophe, double quotes, a `$`, a backslash and
accented letters; `ldd` found every library the executable links;
`install-desktop-entry.sh` installed the entry and the icons,
`desktop-file-validate` passed the installed entry everywhere but in Ubuntu
20.04 (below), and `--uninstall` took them out again; and the game reached
Home under Xvfb, drawn by Mesa's software Vulkan driver, with `xprop`
reading the window's class and its 64-pixel icon. Where GLib has
`gio launch`, which starts an application from its desktop entry as a
desktop's menu does, it started the game from the installed entry. Under
Wayland, sway, run without a screen, showed the window with its application
ID, and the game opened Wayland's client library itself.

| Distribution | glibc | Mesa | Started from the entry | Under Wayland |
| --- | --- | --- | --- | --- |
| AlmaLinux 8.10 | 2.28 | 23.1.4 | no `gio launch` | not tried |
| Ubuntu 20.04 | 2.31 | 21.2.6 | no `gio launch` | not tried |
| Ubuntu 26.04 | 2.43 | 26.2.4 | yes | application ID read |
| Fedora 45 | 2.44 | 26.2.8 | yes | application ID read |
| Arch Linux | 2.44 | 26.3.1 | yes | application ID read |

The arm64 archive, built by the same recipe, passed the same steps in
AlmaLinux 8's arm64 image, which ran natively. On AlmaLinux 8, on either
architecture, the game ran with `RH_SW_VULKAN=1` set, without which Mesa's
software driver does not answer there (above).

Docker Desktop ran the x86-64 images under Rosetta on an arm64 Mac, and one
thing there was the emulation's and not the archive's: Ubuntu 26.04's and
Fedora 45's GNU tar extract through the `openat2` system call since a
security fix (CVE-2025-45582), and Rosetta does not provide that call, so
there tar could extract no archive with a folder in it, and the archive was
extracted with bsdtar, from libarchive, instead.

Ubuntu 20.04's `desktop-file-validate`, 0.24, knows the specification's
versions up to 1.2, and refused the entry's `Version=1.5`; the key is
optional, and the entry leaves it out. It also misread the escaped double
quotes of the test folder's path in `Exec`, which GLib and the newer
validators read as the specification does. The headless sway had no
keyboard, so that under Wayland winit opens `libxkbcommon.so.0` once there
is one, and stops the game if it cannot, was read in winit's source and not
seen. Nothing here looked at a desktop's own menus, dock or panel, or at a
GPU, and on 2026-12-04 the containers had no sound device: the game went on
without one, saying so in its log.

On 2026-12-05, with the game's sounds compiled into the executable, the
archive was tried again in AlmaLinux 8 and Ubuntu 26.04 with a sound server:
PulseAudio, whose only output was a null sink, and ALSA's PulseAudio plugin
as ALSA's default device, which the game plays through. The executable,
copied alone into an empty folder and started from another, reached Home,
and there 25 key presses sent through XTest played 25 notes on the marimba,
which letter and digit keys play on Home: a recording of the sink showed a
note begin with each press, at the presses' intervals.

### Moving to a newer image or rustup

`scripts/build-linux-release.sh` names the image as
`almalinux:<tag>@sha256:<digest>`. `docker buildx imagetools inspect
almalinux:8` prints the digest of the index that tag names today, on its
`Digest:` line; replace the tag and the digest together.

rustup's version and its checksum for each architecture are three lines of
`scripts/build-linux-release-in-container.sh`. Each release's `rustup-init`
is at
`https://static.rust-lang.org/rustup/archive/<version>/<triple>/rustup-init`,
with its SHA-256 beside it in `rustup-init.sha256`: read it for
`x86_64-unknown-linux-gnu` and `aarch64-unknown-linux-gnu`, and replace the
three lines together.

## Icons

The icon is drawn once, in `icons/go-together.svg`, and
`tools/render_icons.py` renders every file a platform wants from it;
[`icons/README.md`](../icons/README.md) lists them and says how they are
checked. Five are in use.

**In use: the browser page.** `index.html` names `web/favicon.ico`, which
holds the icon at 16, 32 and 48 pixels. Trunk copies it into `dist/web/`
with the rest of `web/`, `scripts/verify_web_build.py` fails a distribution
that lacks it or a page that does not name it, and the page's Content
Security Policy needed no change, since it already allows an image from the
page's own origin. A browser shows the icon of the page in its tab, not of
a frame inside that page: on itch.io the tab keeps itch.io's icon, and the
game's shows where `index.html` is opened on its own.

**In use: the window, on Windows and under X11.** The game sets its own
window's icon there, from pixels compiled into the executable
(`src/platform/window_icon.rs`), so a package carries nothing extra for it.
On Windows that is the title bar's icon and the running game's taskbar
button and Alt-Tab entry, each at the size the monitor's scale asks for.
On 2026-12-01, in a Windows 11 virtual machine at a scale of 200%, the
title bar showed the 32-pixel image and the taskbar the 64-pixel one on six
runs of six. The Alt-Tab list was not looked at. That machine is a slow
one, on an Arm host and running the x86-64 build under emulation, and there
the taskbar had shown Windows' default icon on four runs of eight before
the game learned to set its icon a second and a third time. The reading
that fits is that the taskbar asks a window for its icon once and gives up
on one that is slow to answer. What it shows then is Windows' default icon,
not the executable's: on 2026-12-04, with the icon stored in the executable
as well, a trial build that set it only once showed the default on five
runs of six while that machine was slowed far below its usual pace, and the
game's icon on every run once it was not. `app::window`'s documentation has
the account.
Under X11 it is one 64-pixel image that each panel and switcher scales: on
2026-12-01, under Xvfb in an Ubuntu 24.04 container, the game's window
carried a 64 by 64 `_NET_WM_ICON` whose pixels were the compiled-in
image's, read back with `xprop`. No desktop's panel was looked at. A
Wayland desktop takes a window's icon from the window's desktop entry, which
the Linux archive carries, below, and a Mac from the application bundle.

**In use: the macOS application.** `scripts/package_macos.py` copies
`icons/go-together.icns` into the bundle's `Contents/Resources/` and names it
in `Info.plist` as `CFBundleIconFile`, and macOS takes the application's icon
from there for the Finder and the Dock. The file holds the artwork in a Mac's
rounded square; `icons/README.md` says what that shape is held to and what it
is not. On 2026-12-01 `iconutil` read the file back and unpacked all ten of
its images, and macOS 26.6.2 was asked for the icon of a bare bundle that
carried it. It did not draw the file's images as they are. At 128 and 512
points it drew the artwork in its own shape, a tile 87% of the canvas across
where the file's is 80%, with the three stones whole inside it. At 16 and 32
points it set the image, smaller, on a pale tile of its own, and did the same
to a file whose small images kept the large one's proportions. An icon made
for macOS 26 is a layered file built with Apple's Icon Composer and Xcode,
which this bundle does not carry; earlier versions of macOS draw an `.icns` as
it is. On 2026-12-04 the bundle that `scripts/package_macos.py` made was given
the same treatment: asked for that bundle's icon, macOS drew the artwork in
its own shape at 512 points and the image on its pale tile at 32.

**In use: the Linux desktop entry.** The Linux archive carries the PNGs of
`icons/png/` as
`share/icons/hicolor/<size>x<size>/apps/io.github.skutai.go-together.png`
at each of their sizes that the hicolor icon theme has a folder for: 16, 24,
32, 48, 64, 128, 256 and 512, all but the 20 and the 40. Its desktop entry
names them as `Icon=io.github.skutai.go-together`, and
`install-desktop-entry.sh`, beside the executable, puts both where a desktop
looks for them (see [The Linux archive](#the-linux-archive)). A desktop
finds the entry for a window by the window's name, which has to equal the
entry's file name without `.desktop`, and on Linux the game names its window
so: see [The window's name](#the-windows-name). For this game as it is built,
the entry is the only way a Wayland desktop shows its icon: Wayland has a
protocol by which a window hands over an icon of its own,
`xdg-toplevel-icon`, and winit does not use it.

**In use: the Windows executable.** The icon stored in the `.exe` as a
resource, which is not the window's icon, is the one Explorer shows for the
file and for a shortcut to it. The build stores `icons/go-together.ico`
there, all eight of its images, from which Windows picks the one for the
size it draws (see [The Windows executable](#the-windows-executable)). Both
were seen in the virtual machine above, on 2026-12-04 in a build made with
MinGW-w64's tools and on 2026-12-05 in one made with Microsoft's. The Start menu
and a button pinned to the taskbar, which show a shortcut's icon, were not
looked at.

## HTML5 build for itch.io

Install the pinned builder and create the verified distribution. The script
also needs `python3` on `PATH` - it starts Trunk through
`scripts/machine_paths.py`, then runs `scripts/verify_web_build.py` over
`dist/` - and exits early when `python3` is missing:

```sh
cargo install trunk --locked --version 0.21.14
scripts/build-web.sh
```

The script builds only `dist/`; it does not zip, upload, publish, or access an
account. It builds with the same flags as the native script and its
verification reads every file in `dist/` for a path of this machine; see
[Paths of the build machine](#paths-of-the-build-machine). The archive contents
must begin with `index.html`, not a wrapping `dist/` directory:

```text
index.html
go-together-<hash>.js
go-together-<hash>_bg.wasm
LICENSE
THIRD-PARTY-NOTICES.txt
web/
├── favicon.ico
├── shell.js
└── styles.css
```

All runtime paths are relative so this layout works at itch.io's generated game
URL. It has no CDN dependency, analytics, PWA manifest, or service worker. The
game's sounds are compiled into the `.wasm`, so from page load to Home the page
asks for nothing but the files above: six requests in Chrome and Firefox and
seven in Safari, which fetches the `.wasm` twice, measured on 2026-12-04. The
build before made 24 more, for the twelve sounds and for a `.meta` file beside
each, which does not exist and was answered 404. The
[release workflow](#the-release-workflow) archives the contents of `dist/`
straight after the build, and checks the archive:

```sh
(cd dist && zip -r -X -9 ../go-together-vMAJOR.MINOR.PATCH-html5.zip .)
python3 scripts/machine_paths.py check go-together-vMAJOR.MINOR.PATCH-html5.zip
```

`-X` leaves out the fields in which `zip` records each file's owner and group
by number. The workflow gives the check `--name-is-a-word`, for the reason
[Checking what is published](#checking-what-is-published) gives. The check
reads the archive that is uploaded, which matters wherever an archive is made
by hand: `dist/` is also where `trunk serve` writes, and a development session
between the build and the archive replaces every file in it.

Create an itch.io **HTML** project, mark the archive as playable in the browser,
and give it a viewport of at least 1056x650. The canvas fills the frame less the
page's padding and the status line under the canvas, 16 px across and about 49
px down - measured in Chrome on 2026-11-28, where a 1056x949 frame gave the
canvas the game's opening 1040x900 - and the game lays itself out at the
canvas's size from 1040x600 up, so a frame of any shape at least that large is
used whole. A smaller frame still works: the canvas is laid out at the frame's
size raised to the minimum and drawn scaled down to fit. Enable itch.io's
fullscreen control and test both the embedded and fullscreen layouts. Do not
require a top-level navigation or popup: the game is designed to remain inside
the itch iframe. The one link on the page, to the third-party notices, sits in
its own paragraph and asks for a new tab; nothing the game does depends on it.
What it does depends on the browser, and on 2026-12-01 it was tried in two
places only. In Chrome 158, with the page at the top level, it opened the
notices in a second tab and left the game running. In an embedded browser pane
that has no tabs, it loaded the notices in place of the game, which would end
any Match in progress. It has not been tried inside itch.io's frame or in
itch.io's desktop app, so try it there before publishing, and wherever else
the build is to be played. Keyboard play is supported; browser gamepads are
best-effort and require the browser/device to expose a standard mapping.

The web build stores settings and at most the newest three completed Replays in
browser storage. Test quota failure and blocked/private storage before
publishing. Settings v1-v6 and Replay v1-v6 are compatibility inputs on both
web and native builds. Packaging must not bypass normal validation of immutable
Replay v5+ rule snapshots, integer-second bounds, timeout frames, or end
reasons. Replay v6 additionally omits an event's board on disk when it is
unchanged from the previous event (see
[Replay size](ARCHITECTURE.md#replay-size)); it is resolved back transparently
on load, so the in-memory frame always carries a complete board and packaging
has no influence on either side of that transform.

### Starting in a browser

`web/shell.js` downloads and compiles the WebAssembly module while the page
loads, then shows "Click or press a key to start." and waits for a pointer press
on the canvas, or a key press while the canvas has focus. That gesture starts
the app: the handler awaits wasm-bindgen's asynchronous initializer with the
compiled module, which instantiates it and runs `main`. Bevy's audio output is
built during that start-up, and cpal creates and resumes its `AudioContext`
there.

The instantiation must stay asynchronous. Chromium refuses to instantiate a
module larger than 8 MB synchronously on the main thread ("WebAssembly.Instance
is disallowed on the main thread, if the buffer size is larger than 8MB"), and
the release `.wasm` is about three times that. Until 2026-10-27 the shell called
wasm-bindgen's synchronous `initSync`, and desktop Chrome 156 then showed "The
game could not start" after a click and after a key alike; Firefox 158 and
Safari 26.6 accepted it.

Audio still starts from that first gesture, because the `AudioContext` is
created while the gesture's activation is live. Measured on an M1 Mac on
2026-10-27, the context was created 0.13-0.38 s after the gesture (Firefox
0.13-0.38 s, Safari 0.17-0.20 s, Chrome 0.21-0.32 s). In all three it was
running, and sound reached its output once Home's Play was pressed, whether
the first gesture was a click or a key. What each browser requires differs, and
Safari is the strict one:

| Browser | Lets an `AudioContext` start once the page has had | Context created 6 s after the gesture |
| --- | --- | --- |
| Chrome 156 | any user activation (sticky) | runs |
| Firefox 158 | any user activation (sticky) | runs |
| Safari 26.6 | a gesture within about the last 5 s (transient) | stays suspended |

In Safari a context created 4.5 s after the gesture ran, and one created at
5.5 s stayed suspended for good: cpal resumes it once, when it creates it, and
nothing resumes it later. So keep the path from the gesture to the app's start
short. The module is compiled before the prompt appears so that only the
instantiation is left; do not put a download or other slow work between the
gesture and the instantiation.

Before publishing, start the game by a click and by a key in Chrome, Firefox and
Safari, both at the top level and inside itch.io's frame, and check that a
button's cue is heard after each. A change here can work in one browser and
fail in another. The measurements above were taken at the top level only.

## Build profiles

Measured on this project's own dependency tree (a native `aarch64-apple-darwin`
host, Rust 1.98, Bevy 0.20.0, on 2026-10-27); a different platform or Bevy
version would give different absolute numbers, but the relative comparisons
should hold. The upgrade from Bevy 0.19.1 to 0.20.0 grew both builds: the
same code measured the same day on 0.19.1 gave ~48.7 MiB native and
~24.6 MiB of `.wasm`.

The flags that keep the build machine's paths out (see
[Paths of the build machine](#paths-of-the-build-machine)) move none of these
figures. Measured on the same host on 2026-11-26, with and without them: the
native executable was 16 KB smaller with them (55,749,424 bytes against
55,765,936, ~53.2 MiB either way), the `.wasm` 24 KB smaller (27,334,182
against 27,358,523, ~26.1 MiB either way), and the JS glue the same 124,287
bytes. A clean build took the same time: 3 min 5 s for the native executable
and 1 min 45 s for the web distribution, each within 2 s of the build without
the flags.

Compiling the game's sounds into it grew both builds by about the 462,696
bytes of its twelve WAV files. Measured on the same host on 2026-12-04, with
Rust 1.100 and the two scripts, before and after that change: the native
executable went from 56,120,096 to 56,582,288 bytes (~53.5 to ~54.0 MiB), the
`.wasm` from 27,373,139 to 27,824,993 bytes (~26.1 to ~26.5 MiB), and the JS
glue stayed 124,587 bytes. Counting the files' own sizes, a browser now
fetches about 11 KB less before Home, since the sounds no longer travel as
files of their own, and makes 24 fewer requests; see
[HTML5 build for itch.io](#html5-build-for-itchio).

**Native** (`[profile.release]`: `codegen-units = 1`, `lto = "thin"`,
`opt-level = 3`, `strip = "symbols"`): a release build of the `go-together`
binary is ~54.0 MiB (2026-12-04). `opt-level = "z"` was measured on native
too and rejected: this project is not CPU-bound in a way that would make the
runtime-speed tradeoff worthwhile, and a local desktop install has no
comparable download-size pressure to a browser player - unlike the WASM case
below, so the existing settings (already balancing runtime responsiveness,
size, and build time reasonably) are kept as-is. `panic = "abort"` was not
adopted: it would trade away Rust's default unwind-based panic diagnostics
(useful during active development and for a player's crash report) for a
build-size reduction not large enough, relative to Bevy's own footprint, to
justify losing that.

**WASM** (`[profile.wasm-release]`, used only for `scripts/build-web.sh`'s
`trunk build --release --cargo-profile wasm-release` - never for local `trunk
serve` development, which stays on Cargo's ordinary fast `dev` profile):
inherits the native release profile but overrides `opt-level = "z"`. Measured
result: the built `.wasm` drops from ~47.7 MiB (`opt-level = 3`, i.e. sharing
the native profile) to ~26.1 MiB - a ~45% reduction - with the JS glue size
unchanged (~121 KB either way, since that dimension isn't affected by Rust
optimization level at all). For a browser player, download and WASM
instantiation time scale with this size directly, so the tradeoff (slightly
slower generated code, in exchange for a dramatically smaller download) was
judged clearly worth it for the one build where players actually experience
download size as a real wait. `opt-level = "s"` was not separately measured
in detail once "z" showed this large a win; a future maintainer curious about
the middle ground can measure it the same way: edit `opt-level` in
`[profile.wasm-release]`, re-run `scripts/build-web.sh`, and compare the
`dist/*_bg.wasm` size, which is the artifact the figures above describe. A
bare `cargo build --release --target wasm32-unknown-unknown` is not
comparable - it selects `[profile.release]` rather than
`[profile.wasm-release]`, and leaves the larger pre-`wasm-bindgen` `.wasm`
under `target/` rather than the file Trunk emits.

**`wasm-opt` remains deliberately not enabled.** Trunk can invoke it
automatically, but doing so means Trunk downloads a `wasm-opt` binary release
from GitHub with no pinned version or verified checksum in this project's
configuration today - see `docs/SECURITY.md`'s note that "the checked-in
build does not enable an automatically downloaded WebAssembly optimizer;
adding a native build tool requires an immutable source and verified
checksum." That supply-chain bar, not a measured lack of benefit, is why it
stays off; a maintainer who wants to revisit this would need to pin an exact
`wasm-opt` version/checksum first, not just flip a Trunk config flag. The
setting that keeps it off is `data-wasm-opt="0"` on the `<link data-trunk
rel="rust">` element in `index.html`; `Trunk.toml` carries no `wasm_opt`
entry.

Fat LTO (`lto = "fat"` instead of `"thin"`) and higher/lower `codegen-units`
were not separately re-measured for the figures above: the `thin`/`1`
combination is set explicitly in `[profile.release]` rather than left at
Cargo's defaults, and the figures were measured to choose an `opt-level`.
Revisiting it is reasonable future work.

## The release workflow

The downloads are built by `.github/workflows/release.yml`, on GitHub's runners.
The owner decided on 2026-12-04 that releases are built there and nowhere else:
a build on a maintainer's own machine is for testing, and for checking what the
workflow made. Each download is to be built on a runner of its own platform by
the repository's scripts, and packaged and checked where it was built: the Linux
one in AlmaLinux 8's container on its runner, for the reason
[The Linux archive](#the-linux-archive) gives. The browser, Windows, macOS and
Linux downloads are made that way:

| Download | Runner | Built and packaged by |
| --- | --- | --- |
| `go-together-vMAJOR.MINOR.PATCH-html5.zip` | `ubuntu-26.04` | `scripts/build-web.sh`, then `zip`, as [HTML5 build for itch.io](#html5-build-for-itchio) shows |
| `go-together-vMAJOR.MINOR.PATCH-windows.zip` | `windows-2025` | `scripts/build_native.py --target x86_64-pc-windows-msvc`, then the workflow zips the folder [Native packages](#native-packages) lays out |
| `go-together-vMAJOR.MINOR.PATCH-macos.zip` | `macos-26` | `scripts/package_macos.py --name-is-a-word`, which builds with `scripts/build_native.py` and makes and zips the application [The macOS application](#the-macos-application) describes |
| `go-together-vMAJOR.MINOR.PATCH-linux-x86_64.tar.gz` | `ubuntu-26.04` | `scripts/build-linux-release.sh`, which builds with `scripts/build_native.py` and packages in AlmaLinux 8's container, as [The Linux archive](#the-linux-archive) says |

The Linux job builds nothing on the runner itself: an executable needs the C
library of the system it was built on or a newer one, and that runner's is newer
than most players'.

Every archive is checked with `scripts/machine_paths.py check` where it was
built, after the last change to it: on its runner, or for the Linux download in
its container, since the check knows only the machine it runs on (see
[Checking what is published](#checking-what-is-published)). A last job then
gathers the archives, checks that each carries `LICENSE` and
`THIRD-PARTY-NOTICES.txt` exactly as the commit has them, and writes their
SHA-256 into `go-together-vMAJOR.MINOR.PATCH-SHA256SUMS.txt`, which it checks in
the same way. The run's summary page lists each file with its size and its sum.

Nothing is cached, so every run follows one recipe, as a release must: the
crates `Cargo.lock` names, every action pinned to a commit, Trunk,
`wasm-bindgen` and `cargo-deny` at fixed versions, the two tools fetched as
prebuilt files from other projects' GitHub releases, actionlint and butler,
checked against a SHA-256 written in the workflow, and the Linux download's
image and rustup, held to the digest and the SHA-256 its script records. The
rest moves by itself. Rust is the current stable release, which rustup installs
as `rust-toolchain.toml` asks, and the Linux download's system packages are
AlmaLinux 8's current ones. Each runner is named by its operating system's
version rather than by a `-latest` label, so a release is built on the same
system as its pull requests, but GitHub rebuilds the image under a label,
usually every week, with newer tools in it; moving to a newer system is a change
to the workflow like any other. A tag's run can therefore meet a newer compiler
or image than its pull requests did, and with them a new warning, which fails
the build here as it would in CI. The draft's notes record the toolchain and the
runner image that built each download, and for the Linux one the container's
image. The browser build's `wasm-bindgen`, the tool that writes the page's
JavaScript and the WebAssembly beside it, is built from source at the version
`Cargo.lock` names, and Trunk runs offline so that it can fetch nothing: left to
itself, as in CI or a local `scripts/build-web.sh`, Trunk downloads that tool
prebuilt and checks it against nothing (see
[SECURITY.md](SECURITY.md#dependencies-and-automation)).

### On a pull request

Every pull request runs the workflow as far as the sums, and keeps the archives
and the sums file as the run's artifacts for 14 days, to be downloaded from the
run's page and tried. (Each file is uploaded as it is, not in a zip of its own,
and gh 2.106.0's `gh run download` unzips whatever it fetches: on 2026-12-05 it
unpacked the browser and Windows zips into the files they hold, and failed on
the Linux archive and the sums file with "zip: not a valid zip file".
`gh api repos/SKutai/go-together/actions/artifacts/ID/zip > FILE`, with the ID
from the run's page, fetches a file as it was uploaded.) Nothing is attested or
released, and nothing is sent to itch.io: the files stay the run's artifacts,
which anyone signed in to GitHub can download while they are kept, so one from a
pull request, a fork's included, is a build to try and never a release. As those
files are there for anyone to fetch, the repository's Actions settings require
approval for all external contributors, as GitHub calls everyone but the
repository's owner and its members, so that no run on a pull request of theirs
starts until the owner has read the change and approved the run, at every push.
None of this workflow's jobs is a required check, so a pull request can merge
without them, but they are the only thing that compiles the game's Windows-only
code and the only place the packaging runs: read their result before merging a
change to the build, its scripts or the packaging. A run started from the
Actions tab's *Run workflow* button, on any branch, does the same.

Two jobs run only then, for mistakes that would otherwise first show on a tag.
`actionlint` reads every workflow, the jobs that run only on a tag among them,
for what GitHub finds only when a job runs, and runs `shellcheck` on each
script. `butler` fetches butler exactly as the
[itch.io upload](#uploading-to-itchio) does and runs it without a key, so that a
pull request learns if that file has gone or changed.

### On a tag

Pushing a tag `vMAJOR.MINOR.PATCH`, or one with a pre-release, as `v1.0.0-rc.1`
was, runs every job a pull request runs except the two above, from the tagged
commit, and then the ones only a tag has:

1. Before anything is built, the first job refuses the tag unless its version is
   the one `Cargo.toml` and `Cargo.lock` give, its commit is on `main`, and that
   commit's `.github/workflows/` is the same as on `main`'s newest. The last is
   GitHub's rule, not the project's: a workflow's own token may not create a
   release whose commit adds or changes a workflow compared with the default
   branch. Each of the three prints a line only when it fails, so when they hold
   the job's log has one line to show for them, the step's last. That line is
   the proof: the step reaches it only when none of the three failed, and only
   then does it say `release: true`. For the first tag it was
   `Version 1.0.0-rc.1; release: true; pre-release: true.`, where a pull
   request's run has `release: false`.
2. The [advisory scan](SECURITY.md#the-advisory-scan), as `audit.yml` runs it
   every week, on the tagged commit and with an empty registry. A finding that
   `deny.toml` does not list stops the release before anything is attested, and
   [Making a release](#making-a-release) says how to tag the same version again
   once the finding is settled.
3. The sums job stops the release if any of the four downloads is missing.
4. An attestation of build provenance, naming each archive and the sums file by
   its SHA-256. It is made only here, once the scan and the sums have passed,
   because an attestation is public and permanent from the moment it is made,
   whether or not the release is ever published.
   [Checksums and attestations](#checksums-and-attestations) says what it states
   and how a download is checked against it.
5. A draft release for the tag, holding the four archives and the sums file. Its
   notes name the commit and the run, give each file's SHA-256 and the command
   that checks its attestation, and name the toolchain and the runner image that
   built each download. It is marked a pre-release when the version has one.
   Only people who can push to the repository see a draft, and it holds every
   file from the start, as a repository whose releases are immutable requires:
   publishing locks a release's files, so nothing could be added after. The job
   stops if the tag already has a release or a draft, and never creates a tag:
   `gh release create` is given `--verify-tag`.

The draft is not the only place its files are. A tag's run keeps the same five
files as its artifacts for 14 days, as a pull request's run does, and
[On a pull request](#on-a-pull-request) says who can fetch those, anyone signed
in to GitHub, and how one is fetched as it was uploaded. They are the bytes that
were attested, so a copy fetched that way passes both checks in
[Checking a download](#checking-a-download) whether or not the draft is ever
published.

Nor is the draft what the release's address shows. From the moment a tag is
pushed, GitHub gives anyone a page for it at the address the release will have,
the repository's followed by `/releases/tag/` and the tag's name. The page's
title calls it a release, and it has the tag's message and GitHub's own two
archives of the source. The draft's notes and files appear there only when the
draft is published; until then the draft has an address of its own, which only
people who can push to the repository are shown.

Publishing the draft is a person's step, once it has been checked.

### Making a release

1. Change the version in a pull request, as
   [Versioning and release inputs](#versioning-and-release-inputs) says, and
   merge it once its required checks and its release jobs have passed. Then run
   the [advisory scan](SECURITY.md#the-advisory-scan) on `main`, with
   `audit.yml`'s *Run workflow* button on the Actions tab. It starts from an
   empty registry, as the tag's run will, where a scan on a machine that already
   has the crates can miss a version yanked since that machine last read the
   registry's index. A finding met then is settled before any tag exists.
2. Tag `main`'s newest commit, and push the tag. `-s` signs the tag with the
   key Git signs your commits with, so that GitHub can show it as verified:

   ```sh
   git fetch origin
   git tag -s -m "Go Together MAJOR.MINOR.PATCH" vMAJOR.MINOR.PATCH origin/main
   git push origin vMAJOR.MINOR.PATCH
   ```

   The repository's rules let nobody create a tag. Lift that rule for the push,
   and put it back the same day. It is the ruleset `tags: none until a release`,
   and its switch is in the repository's Settings > Rules > Rulesets, as the
   ruleset's *Enforcement status*: Disabled for the push, and Active again after
   it. The list of rulesets that anyone can open, at the repository's address
   followed by `/rules`, shows the rule and changes nothing. Merge no change to
   a workflow until the run is done, or the draft release cannot be made, for
   the reason step 1 of [On a tag](#on-a-tag) gives.
3. When the run has finished, check the draft against the
   [release testing checklist](#release-testing-checklist), then publish it. The
   rehearsal's run, on 2026-12-05, took 20 minutes 28 seconds, set by its
   Windows and macOS builds, and twelve runs on pull requests that day took from
   19 minutes 53 seconds to 30 minutes 38 seconds (see
   [The rehearsal of 2026-12-05](#the-rehearsal-of-2026-12-05)).

If a job fails for a reason outside the commit, such as a runner or a network
fault, re-run it from the run's page. A fault in the commit needs a fix on
`main`, through a pull request, and a new tag. `git tag` refuses a name that
already exists, so what becomes of the old one depends on how far its run went:

- If the run stopped before *Attest the downloads* began, at the version check,
  the advisory scan, a build or the sums, nothing was attested or drafted, and
  the same version can be tagged again. The repository's rules stop a tag's
  creation but not its deletion, so delete the tag in your clone and on GitHub:

  ```sh
  git tag -d vMAJOR.MINOR.PATCH
  git push origin --delete refs/tags/vMAJOR.MINOR.PATCH
  ```

  Once any fix has merged, run the advisory scan on `main` again, as step 1
  says, and tag `main`'s newest commit as step 2 does, lifting the rule again
  for that push. Another clone that fetched the first tag keeps it until
  `git tag -d` deletes it there too: `git fetch` leaves it as it is, and
  `git fetch --tags` refuses the new one as "would clobber existing tag".
- If *Attest the downloads* began, whether or not it or the draft after it
  passed, take that version's files as attested for good, and release the fix
  under a new version: a pull request that moves the version on, to the next
  patch or the next pre-release, and a tag for that. The draft can be deleted,
  and the tag too, but that version is never tagged again. Deleting them leaves
  the attestation, and the same files as the run's artifacts for what is left of
  their 14 days. GitHub keeps the attestation with the repository's attestations
  until it is deleted there, from the Actions tab's *Attestations* page, and
  Sigstore's public transparency log keeps its entry for good. Were the version
  tagged again, that log would hold two different builds under one tag, and
  while GitHub keeps both attestations, the files of either would pass the
  attestation check in [Checking a download](#checking-a-download): its
  `--source-ref` names the tag, not the commit.

A pre-release is the way to rehearse all of this. It is tagged, built, attested
and drafted as a release is, and its draft and its tag can be deleted once the
draft has been checked. A rehearsal is two pull requests: one moves the version
to the pre-release, and the other moves it back to the version being rehearsed.
From the first one's merge until the second's, `main` builds as the pre-release
and shows it on Home. On 2026-12-05 `1.0.0-rc.1` was rehearsed that way, and the
next section is its record. Being attested, `1.0.0-rc.1` is not tagged again:
the next rehearsal is `1.0.0-rc.2`. That is a rule to keep by hand, since
nothing in the workflow refuses a version a second time once its tag and its
draft are deleted.

### The rehearsal of 2026-12-05

A `v1.0.0-rc.1` tag first ran the jobs that only a tag has, on 2026-12-05, as a
rehearsal of the first release:
[run 47572561932](https://github.com/SKutai/go-together/actions/runs/47572561932),
from commit 4bf4789. All nine jobs passed, and the two that a tag leaves out
showed as skipped. The run took 20 minutes 28 seconds. The Windows and macOS
builds set that, at just under twenty minutes each, side by side; the browser
build took under ten minutes and the Linux one about eleven, and the sums, the
attestation and the draft followed in half a minute. It was among the quickest
runs of its day. Twelve runs on pull requests that day built the same four
downloads and stopped at the sums: they took from 19 minutes 53 seconds to 30
minutes 38 seconds, eight of them over 25 minutes, and one was quicker than the
tag's.

It made two things. One is an attestation, a single statement naming five files
by their SHA-256: the four downloads and the sums file. It is public, and stays
so whatever becomes of the draft: GitHub lists it as
[attestation 76928515](https://github.com/SKutai/go-together/attestations/76928515)
and gave it to a request with no credentials, and Sigstore's transparency log
holds its entry. The other is a draft pre-release, "Go Together 1.0.0-rc.1",
holding the same five files, with the notes that step 5 of [On a tag](#on-a-tag)
describes.

On 2026-12-05 the draft had not been published, and a request with no
credentials found none of it. The draft's own page, at the address GitHub gives
a draft until it is published, which ends in `untagged-` and a row of
hexadecimal digits, was "not found", and so was each of the five files at the
address a published release would give it; the repository's list of releases was
empty. The tag's address,
[releases/tag/v1.0.0-rc.1](https://github.com/SKutai/go-together/releases/tag/v1.0.0-rc.1),
did answer, with the page that [On a tag](#on-a-tag) says GitHub makes for any
tag: titled "Release v1.0.0-rc.1", with the tag's message, "Go Together
1.0.0-rc.1", and the two archives of the source, and with none of the draft's
notes or files. That page is there for as long as the tag is, and it is no
release.

The files are within reach all the same. The run lists the same five as its
artifacts until 2026-12-19, each with the SHA-256 the attestation names; that
list answered a request with no credentials, and a download asked for the same
way was refused for want of a sign-in. Signed in as the repository's owner, all
five were fetched from the run as they were uploaded, the way
[On a pull request](#on-a-pull-request) gives. Each was the same byte for byte
as the draft's file of that name, the four archives matched the sums file, and
`gh attestation verify` passed on each of the five. No second account was tried,
for the artifacts or for the draft's files: that anyone signed in to GitHub can
fetch a run's artifacts is what [On a pull request](#on-a-pull-request) says of
every run, and it was not put to the test here.

The same day the draft's five files were downloaded with `gh release download`
and checked against the [release testing checklist](#release-testing-checklist):

- Each archive matched its line in the sums file, and `gh attestation verify`
  passed on each of the five as [Checking a download](#checking-a-download)
  writes it. It refused a file it had passed when `--source-ref` named
  `refs/tags/v1.0.0` or `refs/heads/main`, and when `--signer-workflow` named
  `ci.yml`; it found no attestation for a copy with one byte changed, nor for
  the file of the same name that a pull request's run had kept as an artifact.
- Each archive held what this guide lays out for it, with `LICENSE` and
  `THIRD-PARTY-NOTICES.txt` as the tagged commit has them.
- Each build reached Home and showed `Version 1.0.0-rc.1` in its corner: the
  macOS application on macOS 26.6.2 on Apple silicon, and its Intel half there
  under Rosetta; the Windows executable in the Windows 11 virtual machine
  described under [Icons](#icons); the Linux one in containers of AlmaLinux 8.10
  and Fedora 45, under Xvfb with Mesa's software renderer; and the browser build
  served from `localhost` to a Chromium browser, version 156, where the page
  asked no other host for anything. Each native executable was started alone in
  an empty folder, from another folder.
- The Windows executable's version information read `1.0.0-rc.1` for the file
  and product versions as written, 1.0.0.0 for both sets of numbers, and marked
  a pre-release; the macOS bundle's `Info.plist` read `1.0.0` for both of its
  versions. That is what
  [Icon and version information](#icon-and-version-information) and
  [The macOS application](#the-macos-application) say a pre-release gets.
- In both Linux containers `ldd` found every library, and
  `install-desktop-entry.sh` installed an entry that `desktop-file-validate`
  passed and `--uninstall` took out again.

Beside the files a pull request's run had built from the same source earlier
that day, the Linux executable was the same byte for byte, and so was every file
of the macOS bundle. The Windows executables differed in 23 bytes of 68,598,784:
the time the linker writes, in four places, and the identifier it gives the
build for its debugging symbols. The browser builds were not compared.

So the jobs that only a tag runs have run once, and passed, and each build was
started and stopped at Home. What follows was not done with these files, and
each part of it is still to do for `1.0.0`:

- No sound was listened to, and the Linux containers had no sound device.
- No file was downloaded with a browser, so neither Gatekeeper nor SmartScreen
  was met, and the macOS zip was not opened in the Finder.
- In no build was anything opened past Home, and no key or controller was tried.
  So nothing was saved: no Settings or Replays were carried across a restart,
  and no corrupt data was put in their place.
- The browser build was seen in its own page at one size: not embedded, not in
  fullscreen, and not in a frame too small for its canvas. Chrome, Firefox and
  Safari were not used.
- The icons were not looked at in Explorer, the Finder, the Dock or a browser's
  tab.
- The Windows executable was started with PowerShell's `Start-Process` and not
  from Explorer, and its version information was read with PowerShell and not by
  eye from the Details tab of its Properties.
- No Linux desktop with a graphics card was used.
- No machine was a clean one from the download to the removal. The Mac is one
  the game is built on, and the Windows virtual machine had run earlier builds.
  The two Linux containers were new, and took their files from that Mac and not
  from GitHub.

## Uploading to itch.io

The upload to itch.io is written and switched off. `.github/workflows/itch.yml`
pushes a release's four downloads with [butler](https://itch.io/docs/butler/),
into the channels `windows`, `mac`, `linux` and `html5`, each with
`--userversion` set to the release's version. It is a reusable workflow, and
nothing in this repository calls it yet.

It is off because of where its key is kept. The key is a secret of an
environment called `itch-io`, and a run whose job names an environment that does
not exist makes GitHub create one of that name, with no protection and no
secret. GitHub's documentation does not say whether a job that its `if:` skips
counts, so nothing may name the environment before it exists. To switch the
upload on, once the game's itch.io page exists:

1. In the repository's settings, create the environment `itch-io`. Limit it to
   tags matching `v*.*.*`, make yourself its required reviewer, so that the
   upload waits until you have checked the draft release, and give it the secret
   `BUTLER_API_KEY`: the API key that `butler login` makes, which the itch.io
   account's API keys page lists with the source `wharf`.
2. In a pull request, add the job written out at the end of `release.yml`, with
   the page's address in place of `<user>/<game>`, and make the first item of
   the [release testing checklist](#release-testing-checklist) count the job it
   adds to a tag's run: a tenth, *Upload to itch.io*, which waits for your
   approval while you check the draft.

Once it is on, a tag's run uploads after it has made the draft release, and
only for a version without a pre-release, so that a rehearsal never reaches
the page. The job checks the archives against the sums before it pushes them,
so that what it pushes is what the release holds. butler pushes what a zip
holds, so each zip is pushed as it is; any other file it would push as that
one file, so the Linux tarball is unpacked first.

The key acts for the whole itch.io account, every game on it, and lasts until it
is revoked on that API keys page, which is the thing to do at once if it ever
leaks. So it is read in that job only, and given only to the steps that push.
Nothing from outside GitHub and the runner image runs in that job but butler,
and GitHub's own artifact action is pinned to a commit. butler is fetched as
version 15.32.0, from its GitHub release, and checked against a SHA-256 written
in the workflow. Its publisher gives no checksum or signature to check it by, so
that digest is the one GitHub's API reported for the file on 2026-12-04: the pin
trusts the file as it was first read, and fails if it is ever replaced. The
`butler` job of every pull request fetches the same file the same way. To move
to a newer butler, read the new file's digest from GitHub's API in the same way,
and change both.

Nothing is uploaded by hand: a build from a maintainer's machine is not a
download, and an upload from one would pass by every check above.

## Checksums and attestations

A release carries `go-together-vMAJOR.MINOR.PATCH-SHA256SUMS.txt`, which lists
each download's SHA-256 in the form `sha256sum` writes and reads, and its notes
give the same sums. They are made on a runner from the archives as built, after
the last change to them, and nothing changes a file after that.

The downloads and the sums file also have an attestation of build provenance,
which `actions/attest` makes in the tag's run: a statement that the files with
those SHA-256 sums were built by this repository's `release.yml`, from the tag
and commit it names, on GitHub's own runners. One statement names all five, and
`gh attestation verify` finds it from any one of them. It is signed with a
short-lived certificate that Sigstore's public-good instance issues to that
run, recorded in Sigstore's public transparency log, and kept by GitHub with
the repository's attestations.

### Checking a download

A matching SHA-256 says that a file is the one the release lists. Put the sums
file in the folder that holds the download, and run, on macOS:

```sh
shasum -a 256 -c --ignore-missing go-together-vMAJOR.MINOR.PATCH-SHA256SUMS.txt
```

on Linux:

```sh
sha256sum -c --ignore-missing go-together-vMAJOR.MINOR.PATCH-SHA256SUMS.txt
```

and in Windows PowerShell, which prints `True` for a match:

```powershell
$line = Get-Content .\go-together-vMAJOR.MINOR.PATCH-SHA256SUMS.txt | Where-Object { $_ -like '*-windows.zip' }
(Get-FileHash .\go-together-vMAJOR.MINOR.PATCH-windows.zip).Hash -eq $line.Split(' ')[0]
```

A verified attestation says, without relying on the release page, that a run
of this repository's release workflow on GitHub's runners made a file with
exactly these bytes. With the [GitHub CLI](https://cli.github.com/):

```sh
gh attestation verify go-together-vMAJOR.MINOR.PATCH-windows.zip \
  --repo SKutai/go-together \
  --signer-workflow SKutai/go-together/.github/workflows/release.yml \
  --source-ref refs/tags/vMAJOR.MINOR.PATCH \
  --deny-self-hosted-runners
```

`--repo` alone accepts an attestation that any workflow of the repository made,
on any runner. `--signer-workflow` and `--source-ref` hold it to the release
workflow and to that version's tag, and `--deny-self-hosted-runners` to GitHub's
own runners, which is otherwise not checked.

Two things about that command were learned from the files of the
[rehearsal](#the-rehearsal-of-2026-12-05), with gh 2.106.0 on 2026-12-05. `gh`
has to be signed in to a GitHub account, though the attestation is public: with
no account it stopped at "To get started with GitHub CLI, please run: gh auth
login", with exit status 4, before it looked anything up. It was tried two ways
only: signed in as the repository's owner, and signed in to nothing. An account
with no rights in the repository should do as well, since the attestation is
public, and none was tried. And what it prints depends on where its output goes.
To a terminal it prints "Verification succeeded!" and what it held the file to.
To a pipe or a file it prints nothing when the file passes, so there the exit
status is the whole answer: 0 for a file that passed, and 1 each time it refused
one.

A matching sum says which file it is, and a verified attestation what built it,
and neither says more. The sums are only as good as the page they were read
from, since whoever could replace a release's files could replace its sums file
too, which is what the attestation is for. Neither says that the code at the
commit is safe, only what the file was built from and where. Neither is a code
signature: Windows and macOS know nothing of either, and since no download is
signed with a certificate that either system recognises, Windows may warn before
the game first runs all the same, and macOS will not open it the first time
until the player chooses Open Anyway in System Settings > Privacy & Security, or
on macOS 11 and 12 in System Preferences > Security & Privacy > General, as
[The macOS application](#the-macos-application) describes. And both are about
the files of the GitHub release. itch.io compresses each build it is given into
a download of its own, so a file downloaded from the itch.io page has other
bytes, and neither check applies to it.

## Release testing checklist

Before publishing a draft release:

- [ ] The tag is `v` followed by the version in `Cargo.toml`, on `main`'s newest
      commit, and the release workflow's run for it passed all nine jobs a tag
      runs: *Version*, *Advisory scan of the tagged commit*, *Browser download*,
      *Windows download*, *macOS download*, *Linux download*, *SHA-256 sums*,
      *Attest the downloads* and *Draft release*. It shows the two that run only
      for a pull request or by hand, *Workflow lint (actionlint)* and
      *butler (fetched as the itch.io upload does)*, as skipped. The draft's
      notes link that run. The *Version* job's log has one line to show for the
      tag's three checks, and it reads `release: true`, as step 1 of
      [On a tag](#on-a-tag) says.
- [ ] The rule that lets nobody create a tag is back in force, put back the day
      the tag was pushed, as step 2 of [Making a release](#making-a-release)
      says.
- [ ] Each build's Home screen shows that version in its bottom-left corner.
- [ ] Both CI jobs pass on the tagged commit: `native` (documentation links,
      formatting, Clippy with warnings denied and tests for both the default and
      `--no-default-features` configurations, private-item rustdoc,
      `cargo build`, and the generated-audio and icon checks) and `web` (the
      dependency license and source check, the third-party notices check,
      WASM Clippy, WASM private-item rustdoc, and `scripts/build-web.sh`). CI
      runs on a push to `main` and on a pull request; where the commit has no
      run, start one by hand from the Actions tab's *Run workflow* button.
- [ ] The advisory scan of the tagged commit passed in that run, and each entry
      `deny.toml` lists as accepted has been read, since each is something the
      release ships with; see [SECURITY.md](SECURITY.md#the-advisory-scan).
- [ ] Every file in the draft was made by that run, which builds each native
      executable with `scripts/build_native.py`, the Linux one inside
      `scripts/build-linux-release.sh`, the macOS application and its zip with
      `scripts/package_macos.py`, and `dist/` with `scripts/build-web.sh`; none
      was added by hand.
- [ ] The run's log shows `scripts/machine_paths.py check` passing on every
      archive where it was built - on its runner, or for the Linux download in
      its container - and on the sums file. Its last line counts the archives it
      opened and names nothing it could not look for, or each thing named has
      been judged. For a file it refuses or does not open, such as a disk image
      or an installer, the folder the file was made from passed immediately
      before it was made, and the release notes say that the file itself was not
      read (see [Checking what is published](#checking-what-is-published)).
- [ ] Every package holds `THIRD-PARTY-NOTICES.txt` beside `LICENSE`, and it is
      the tagged commit's file byte for byte, which the run's sums job checks.
      If a package ships anything beside the executable that the file does not
      cover, such as a runtime library, its notice has been added (see
      [Third-party notices](#third-party-notices)).
- [ ] Each native executable (on macOS, the `.app`), moved alone to an empty
      folder and started from another one, reaches Home and plays its sounds.
- [ ] Each platform shows the game's icon where it has one to show: the browser
      tab, the window on Windows and under X11, the `.exe` in Explorer, the
      `.app` in the Finder and the Dock, and a Linux desktop's list of
      applications and the window under Wayland once `install-desktop-entry.sh`
      has run (see [Icons](#icons)).
- [ ] The Windows executable opens no console window when started from Explorer,
      and the Details tab of its Properties gives the tag's version as its
      product version. Nothing in the run reads the version information out of
      the built executable; `tests/windows_resources.rs` reads it from the
      object the build script writes, before the linker has it. Where there is
      no Explorer to look in, PowerShell reads it from the file:
      `(Get-Item .\go-together.exe).VersionInfo` gives `ProductVersion`,
      `FileVersion` and `IsPreRelease`.
- [ ] The log of the run's Windows job shows the two things it checks in the
      executable: `dumpbin /dependents` names the Universal C Runtime's
      `api-ms-win-crt-*` DLLs and no `VCRUNTIME140.dll`, and `dumpbin /headers`
      names the Windows GUI subsystem (see
      [The Windows executable](#the-windows-executable)).
- [ ] Home, Settings, Match, Replay Library, and Replay Viewer work on each OS.
- [ ] Keyboard and two-controller behavior are tested where supported.
- [ ] Native settings and Replays survive restart; corrupt data fails safely.
- [ ] A desktop window opens as it was left on its screen, as step 10
      of [TESTING.md](TESTING.md#manual-smoke-checks)'s manual smoke checks
      sets out for each system: its size, maximised or fullscreen if it was,
      and on macOS and Windows its place. With `window.json` deleted, or
      holding something the game cannot read, the window opens as on a first
      run.
- [ ] `dist/index.html` starts from an extracted HTML5 archive with no network CDN.
- [ ] Embedded and fullscreen web layouts fill the frame, and a frame too
      small for a 1040x600 canvas shows the whole game scaled down.
- [ ] Web keyboard input, supported standard-mapped gamepads, storage limits, and
      interaction-gated audio are tested in Chrome, Firefox, and Safari (see
      [Starting in a browser](#starting-in-a-browser)).
- [ ] Final native artifacts have the permissions that
      [Native packages](#native-packages) gives for each archive, read from the
      archive with the tool that section names for it, and the signatures this
      guide says they have: an ad hoc one on the macOS application, and none on
      the Windows executable.
- [ ] The macOS zip, downloaded with a browser from the draft's page and opened
      in the Finder, gives a `Go Together.app` that
      `codesign --verify --strict --deep` accepts. Opening it is refused as
      unverified, not as damaged, and it starts after Open Anyway in System
      Settings > Privacy & Security (see
      [The macOS application](#the-macos-application)). Only someone signed in
      who can push sees a draft's page, and on 2026-12-05 nobody had yet
      downloaded a draft's file that way. If `xattr` on the downloaded zip lists
      no `com.apple.quarantine`, macOS has not treated it as a download: give a
      copy of the zip that attribute, with the `xattr -w` command in
      [TESTING.md](TESTING.md#manual-smoke-checks)'s manual smoke checks,
      which stands before their list for the web build, and open that copy
      in the Finder. A copy marked by hand stands in for a
      browser's download, and the first opening is confirmed after publishing,
      below.
- [ ] `plutil -p` on the application's `Contents/Info.plist` gives the tag's
      version as `CFBundleShortVersionString` and as `CFBundleVersion`: for a
      pre-release, the version it leads to, as three numbers. No job prints
      them.
- [ ] The Linux archive, extracted as a player would on the oldest and the
      newest distribution it is meant for, has every library `ldd` lists
      found, reaches Home, and installs a desktop entry that
      `desktop-file-validate` passes (see
      [The Linux archive](#the-linux-archive)).
- [ ] Each file in the draft matches its line in the sums file, and
      `gh attestation verify` passes on each, held to the release workflow, the
      tag and GitHub's own runners, as
      [Checking a download](#checking-a-download) shows.
- [ ] On a machine that has never had the game, its saved data or its build
      tools, the draft's files can be checked against the sums file, extracted,
      started and removed. Someone who cannot see the draft can fetch the same
      files as the artifacts of the tag's run, signed in to GitHub, while the
      run keeps them; [On a pull request](#on-a-pull-request) says how a file is
      fetched as it was uploaded.

After publishing it:

- [ ] A browser signed in to nothing can download each file from the release's
      page, and each matches its line in the sums file. Nothing before
      publishing can show this: signed out, the release's address has only the
      page GitHub makes for the tag, with none of the draft's files (see
      [On a tag](#on-a-tag)), each file's own address is not found, and a run's
      artifacts are refused.
- [ ] The macOS zip that browser downloaded carries `com.apple.quarantine`, and
      the application it gives when opened in the Finder is refused as
      unverified, not as damaged, and starts after Open Anyway. This is the
      first opening as a player meets it, which a copy marked by hand could only
      stand in for.
- [ ] Once the [itch.io upload](#uploading-to-itchio) is switched on: its job
      passed, and each channel's download from the itch.io page starts on its
      platform.
