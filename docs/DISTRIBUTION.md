# Distribution

Go Together does not currently publish release artifacts. No binaries or
archives have been uploaded, signed, or notarized, and no release checksums have
been published. This guide records a future maintainer workflow; none of the
commands below imply that a release happened.

## Versioning and release inputs

Use a `vMAJOR.MINOR.PATCH` Git tag that matches the package version in
`Cargo.toml`. Build from a clean, reviewed tag with the locked dependency graph,
record the Rust and Trunk versions, and keep the resulting checksums with the
release notes.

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

The number speaks for the game and for what it saves, and for nothing else. The
crate is also a library, with a headless core that other programs can build on:
[Headless core and Bevy client](ARCHITECTURE.md#headless-core-and-bevy-client)
describes it. Cargo's convention reads a 1.0 as a promise about a library's Rust
API. This one makes no such promise: the crate is not published, with
`publish = false` in `Cargo.toml`, and its Rust API may change in any version.

To change the version, change `version` in `Cargo.toml` and then the game's own
entry in `Cargo.lock`, which records the same number: the required checks run
Cargo with `--locked`, and it refuses to run that way until the two agree.
`cargo update --workspace` rewrites that entry and, on 2026-12-01, nothing else;
read the lockfile's diff all the same, and take that one line only. A
pre-release for rehearsing a release, such as `1.0.0-rc.1`, is written the same
way.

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
distribution built there as CI builds it. No Windows build has been made with
these scripts yet, and the parts of the check that exist for Windows - either
slash, either case, a drive letter - have not run there either. The check
plants its own cases on every run (see
[Checking what is published](#checking-what-is-published)), Windows paths
among them, so the first build there tests both: the build by the check, and
the check by its cases.

The stand-ins are modelled on those of Cargo's `trim-paths` profile setting,
which would do all of this from `Cargo.toml`, with no script. It is not stable
in Rust 1.98, where Cargo refuses a manifest that uses it. They differ in one
place: `trim-paths` records a registry crate as
`/cargo/registry/<hash>/<crate>-<version>/...`, with a short name for the
registry that only Cargo can compute, where these flags replace Cargo's home
as a whole and so keep `registry/src/index.crates.io-<hash>/` in the path.
Once the setting is stable, set it in `[profile.release]` and remove the flags
from `scripts/machine_paths.py`; the check below stays.

The flags reach rustc through the environment, added to whatever `RUSTFLAGS`
already holds, so CI's `-D warnings` still applies to the web build. Cargo
takes rustflags from its configuration only when the environment gives none,
so a maintainer's own `build.rustflags` or `target.<triple>.rustflags` do not
apply to these two builds, whether a configuration file sets them or
`CARGO_BUILD_RUSTFLAGS` or `CARGO_TARGET_<TRIPLE>_RUSTFLAGS` does. If yours
change how a program is linked - a static C runtime on Windows, say - these
builds differ from your own. Each script prints a line saying so as it starts,
and names those two variables when they are set.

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
are noted by the two build scripts, which every contributor and CI run: a
user name may be an ordinary word (`runner`, on a GitHub runner, is in a
winit file name), and a build script reads text that nobody here wrote. Two
things follow for a maintainer. If your user name is an ordinary word,
`--name-is-a-word` makes this command note it too; an archive member owned by
your account fails regardless, since an owner is never a word. And a signed
file carries its signer's name, so where your user name is part of that name
this command fails on every signed file, and `--name-is-a-word` is the way
through. There is no such switch for the shape of a home folder: one that is
not a leak is text some dependency carries, and the way to pass it is to add
that exact text, and where it comes from, to the check itself.

Before it reads anything, the check plants cases of its own in a temporary
folder. Most belong to an invented machine, so that they come out the same
whatever this machine is called and wherever it keeps things: its locations
and names in each form the check claims to find, and beside everything the
check passes over, the nearest thing it must not. The rest are this machine's
own locations and names, plainly. Each case is judged by whether the command
would fail on it - this command, this command with `--name-is-a-word`, and a
build script - and if one comes out wrong the check stops with "the check
cannot be trusted". A check that had quietly stopped failing would otherwise
pass every build it was shown, and CI only ever shows it builds that are meant
to be clean.

Its last line says what it read and looked for, and names anything it could
not look for. It knows this machine as it is when it runs, so run it where the
build was made and with the environment the build had. It finds text, not
meaning: a path written another way - with JSON's escaped slashes,
percent-encoded in a URL, or compressed inside a file format it does not open
- is not found as a path, though the builder's user name in it usually is.

Both build scripts run the check, on what they have just built:
`scripts/build_native.py` on the executable, and `scripts/build-web.sh` on
every file in `dist/`, through `scripts/verify_web_build.py`. That script
then runs the scripts themselves on what they must refuse: itself on a copy
of the distribution with a path planted in it, and this command on a file
that names this account and on an archive the account owns. So CI's `web` job
fails if the web build loses the property, if the check stops failing on one
of its planted cases, or if a script stops failing when the check does. No CI
job builds a native release, and packaging adds files and archives of its
own, which is why the [release testing checklist](#release-testing-checklist)
runs the check on the files that are published.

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
elsewhere inside Bevy's shaders, and, in the Linux build, the protocol
descriptions that one crate is generated from. Their licenses allow all of it
to be redistributed, and most ask one thing in return: that the copyright
notice and the license text travel with every copy.
[`THIRD-PARTY-NOTICES.txt`](../THIRD-PARTY-NOTICES.txt), at the top of the
repository beside `LICENSE`, is those notices in one text file, and it goes
into every package: `index.html` has Trunk copy it into `dist/`, where the page
links to it, and each native package carries it beside `LICENSE` (the layouts
below show both). One file serves every platform. It lists what any build
contains, so a given build contains less than it lists.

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

Where a crate offers a choice of licenses it is taken under MIT when it offers
that. MIT is the game's own license, and a crate's MIT text is its own, with
its own copyright line. Taken under Apache-2.0 first, the same graph gave a
file twice the size, most of it one license repeated.

The script, not the tool, writes the file, because the tool reports success
in several cases where its output would be wrong. Each is something the script
checks, and each was seen on this graph:

- **A crate for which the tool finds no text gets the license's standard text
  with a blank copyright line**, `Copyright (c) <year> <copyright holders>`,
  and the tool exits 0. That happened to 68 of the 469: 43 ship no license
  file at all, 18 ship one under a name the tool does not read (`license-mit`),
  4 ship the Apache License without its appendix, which the tool takes for
  another license, and 3 keep the text inside a larger file. The script stops
  on any such crate until `tools/notices/notices.toml` says where its text
  really is.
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

Three parts of the file come from no tool, and are kept as text under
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

### What the file does not cover

It collects the license and notice files that crates carry, and what those
files point to. **A copyright line kept only in a comment inside a source
file**, above code taken from elsewhere, is found by none of the checks. The
shader files and the standard library's sources were read for such lines by
hand, as above; the other source files of 469 crates were not, and the owner
decided on 2026-12-01 that this stays a stated limit and is not audited now.

How much lies behind that limit was counted once, on 2026-12-01, by one
method. Of the 14,433 Rust, C, C++, assembly and shader files of the 469
crates, outside each crate's top-level `tests`, `benches`, `examples`, `fuzz`
and documentation folders, 1,411 files in 101 crates hold a comment line that
begins with "Copyright" and a year, "(c)" or the sign, or one of a handful of
phrases that open or name a license (the MIT grant, the BSD conditions, the
Apache header and the like). Most repeat the crate's own notice file by file
(`winapi` alone has 400). Some are somebody else's: Tailwind Labs' MIT notice
above the palette in `bevy_color`, the Android Open Source Project's lines
that `tiny-skia` keeps from Skia. Which are which was not sorted. The figure
is that search's count and not a property of the crates: a rougher search by
another reader found 1,662 files in 103 crates.

It covers what the builds are compiled from. It says nothing yet about
anything a package might add beside the executable, such as a runtime library
shipped with a Windows download: whoever adds one adds its notice. The same
goes for what a toolchain links in that is not Rust's: the standard library's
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
| macOS Apple silicon | `aarch64-apple-darwin` | `go-together` |
| macOS Intel | `x86_64-apple-darwin` | `go-together` |
| Windows 64-bit | `x86_64-pc-windows-msvc` | `go-together.exe` |
| Linux 64-bit | `x86_64-unknown-linux-gnu` | `go-together` |

Every native package must bundle the complete `assets/` directory **next to the
executable**:

```text
Go Together/
├── go-together[.exe]
├── LICENSE
├── THIRD-PARTY-NOTICES.txt
└── assets/
    └── audio/
        ├── README.md
        └── *.wav
```

Installed releases resolve this adjacent `assets/` first. A current-working-
directory fallback exists for development runs, but a package must not depend on
the directory from which a player launches it.

`LICENSE` and `THIRD-PARTY-NOTICES.txt` are the two files of those names at the
top of the repository, copied as they are. The second holds the notices of
everything in the executable that the first does not cover; see
[Third-party notices](#third-party-notices).

Copy `assets/` into the package folder instead of linking it, and archive the
folder so that the archive itself names nobody. A zip made with `zip -r`
records no owner. A tar records the name and group of whoever made it, on
every member, unless it is told not to:

```sh
# macOS (bsdtar). --no-mac-metadata also leaves out the `._` members that
# would carry each file's extended attributes.
tar --no-mac-metadata --uname '' --gname '' --uid 0 --gid 0 \
  -czf go-together-vMAJOR.MINOR.PATCH-macos.tar.gz "Go Together"

# Linux (GNU tar), as scripts/build-linux-release.sh makes it, from a folder
# named go-together, with one time on every member and none in the gzip
# header: see "The Linux archive" below.
tar --format=gnu --sort=name --owner=0 --group=0 --numeric-owner \
  --mtime="@$SOURCE_DATE_EPOCH" -cf - go-together |
  gzip -n >go-together-vMAJOR.MINOR.PATCH-linux-x86_64.tar.gz
```

Then check the archive, not only the folder it was made from:
`python3 scripts/machine_paths.py check go-together-vMAJOR.MINOR.PATCH-*`
reads into it and fails on an owner's name as it does on a path. See
[Checking what is published](#checking-what-is-published).

Platform finishing remains future work:

- **macOS:** package an `.app` with `icons/go-together.icns` as its icon (see
  [Icons](#icons)), sign its nested code and bundle with a Developer
  ID certificate, submit it to Apple notarization, staple the ticket, and test
  Gatekeeper on a clean machine. Asset resolution looks for `assets/` only in
  the directory holding the executable (`src/platform/native.rs`), so an `.app`
  must ship `assets/` inside `Contents/MacOS/` beside the binary rather than
  under the conventional `Contents/Resources/`, unless that resolution is first
  taught about bundle layouts. A universal build requires both macOS targets
  and a tested universal executable.
- **Windows:** give the executable `icons/go-together.ico` as its icon (see
  [Icons](#icons)), then sign the executable and final installer/archive with an
  Authenticode certificate and timestamp the signature. Test SmartScreen and
  launch from a standard user account.
- **Linux:** `scripts/build-linux-release.sh` builds the executable in
  AlmaLinux 8, for an old enough glibc, and makes the archive, with a
  desktop entry and the icons it names: see
  [The Linux archive](#the-linux-archive). Packaging as AppImage, Flatpak,
  or distribution packages, and an arm64 build, would be separate future
  work.

Do not describe a native package as signed or notarized until the final,
downloadable bytes have been verified.

## The Linux archive

The Linux download, `go-together-vMAJOR.MINOR.PATCH-linux-x86_64.tar.gz`, is
made by one script, which needs Docker and nothing else:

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
the container itself with `docker run`, so a CI job runs it as a step on its
runner, and not as the job's `container:`, where GitHub's own actions would
have to run inside the image as well.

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
byte for byte. What a build fetches can still differ from one day to the
next: AlmaLinux's packages, which its repositories update, and Rust's stable
toolchain, which `rust-toolchain.toml` names by its channel; the log records
the versions of both. Everything else is fixed: the image by its digest,
rustup by its checksum, the crates by `Cargo.lock`, and the archive's order,
owners, modes and times by the script. A run builds the checkout as it
stands, so a change not yet committed, or any file left under `assets/`,
goes into the archive, which then carries the time of a commit that does not
hold it.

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
├── assets/                     its sounds, as in every native package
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
an entry that `desktop-file-validate` passed. The game keeps its settings
and Replays in `~/.config/go-together` (`$XDG_CONFIG_HOME/go-together` where
that is set), which neither touches.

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
seen. Nothing here looked at a desktop's own menus, dock or panel, at a GPU,
or at sound: the containers had no sound device, and the game went on
without one, saying so in its log.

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
checked. Three are in use, and two wait for packaging that does not exist
yet.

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
the game learned to set its icon a second and a third time. The reading that fits is that the taskbar asks a window
for its icon once, gives up on one that is slow to answer, and falls back
to the icon of the executable, which has none yet; `app::window`'s
documentation has the account.
Under X11 it is one 64-pixel image that each panel and switcher scales: on
2026-12-01, under Xvfb in an Ubuntu 24.04 container, the game's window
carried a 64 by 64 `_NET_WM_ICON` whose pixels were the compiled-in
image's, read back with `xprop`. No desktop's panel was looked at. A
Wayland desktop takes a window's icon from the window's desktop entry,
which the Linux archive carries, below. A Mac takes it from the
application's bundle, and shows none of the game's until the packaging
there is done.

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

**Ready, not yet used:**

- **`icons/go-together.ico`, for the Windows executable.** Explorer, the
  Start menu, a shortcut and a pinned taskbar button show the icon stored
  in the `.exe` as a resource, which is not the window's icon: until one is
  stored, they show Windows' own default. Storing it is a step for the
  packaging work to choose, either a resource compiled in when the game is
  built for Windows or a tool that writes it into the finished file, and
  that step comes before signing.
- **`icons/go-together.icns`, for the macOS application bundle.** Copy it
  to `Contents/Resources/` and name it in `Info.plist` as
  `CFBundleIconFile`. It holds the artwork in a Mac's rounded square;
  `icons/README.md` says what that shape is held to and what it is not. On
  2026-12-01 `iconutil` read the file back and unpacked all ten of its
  images, and macOS 26.6.2 was asked for the icon of a bare bundle that
  carried it. It did not draw the file's images as they are. At 128 and 512
  points it drew the artwork in its own shape, a tile 87% of the canvas
  across where the file's is 80%, with the three stones whole inside it. At
  16 and 32 points it set the image, smaller, on a pale tile of its own,
  and did the same to a file whose small images kept the large one's
  proportions. An icon made for macOS 26 is a layered file built with
  Apple's Icon Composer and Xcode, which the packaging work may weigh;
  earlier versions of macOS draw an `.icns` as it is. It has not been seen
  in the Finder or the Dock themselves, since nothing here builds the
  game's bundle.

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
assets/
└── audio/
    ├── README.md
    └── *.wav
web/
├── favicon.ico
├── shell.js
└── styles.css
```

All runtime paths are relative so this layout works at itch.io's generated game
URL. It has no CDN dependency, analytics, PWA manifest, or service worker. For a
manual archive after verification, a maintainer may run:

```sh
(cd dist && zip -r ../go-together-vMAJOR.MINOR.PATCH-html5.zip .)
python3 scripts/machine_paths.py check go-together-vMAJOR.MINOR.PATCH-html5.zip
```

The second command reads the archive that will be uploaded. It matters
because `dist/` is also where `trunk serve` writes: a development session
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
the status line and asks for a new tab; nothing the game does depends on it.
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

**Native** (`[profile.release]`: `codegen-units = 1`, `lto = "thin"`,
`opt-level = 3`, `strip = "symbols"`): a release build of the `go-together`
binary is currently ~53.2 MiB. `opt-level = "z"` was measured on native too and
rejected: this project is not CPU-bound in a way that would make the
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

## Optional Butler uploads

Butler can be added later as a deliberate, authenticated maintainer step. Keep
credentials outside the repository and replace every placeholder:

```sh
butler push dist <itch-account>/<itch-project>:html5 --userversion MAJOR.MINOR.PATCH
butler push "Go Together Windows" <itch-account>/<itch-project>:windows --userversion MAJOR.MINOR.PATCH
butler push "Go Together Linux" <itch-account>/<itch-project>:linux --userversion MAJOR.MINOR.PATCH
butler push "Go Together.app" <itch-account>/<itch-project>:mac --userversion MAJOR.MINOR.PATCH
```

These are examples only. The repository automation does not invoke Butler and
no upload has been performed by this project. Butler uploads a folder as it
is, with no archive of the maintainer's making in between, so the folder is
the last thing there is to check: run
`python3 scripts/machine_paths.py check <folder>` on each one immediately
before pushing it.

## Checksums

Generate checksums only after signing and creating the final archives, because
either operation changes the bytes:

```sh
shasum -a 256 go-together-vMAJOR.MINOR.PATCH-*
```

On Windows PowerShell:

```powershell
Get-FileHash .\go-together-vMAJOR.MINOR.PATCH-* -Algorithm SHA256
```

Publish the exact filenames, sizes, and SHA-256 values together. Checksums detect
accidental or malicious replacement; they do not replace code signing or a
trusted download channel.

## Release testing checklist

- [ ] The tag and Cargo package version agree, and the checkout is clean.
- [ ] Each build's Home screen shows that version in its bottom-left corner.
- [ ] Both CI jobs pass on the tagged commit: `native` (documentation links,
      formatting, Clippy with warnings denied and tests for both the default and
      `--no-default-features` configurations, private-item rustdoc,
      `cargo build`, and the generated-audio and icon checks) and `web` (the
      dependency license and source check, the third-party notices check,
      WASM Clippy, WASM private-item rustdoc, and `scripts/build-web.sh`). CI
      runs on a push to `main` and on a pull request; where the commit has no
      run, start one by hand from the Actions tab's *Run workflow* button.
- [ ] The advisory scan's result for the tagged commit has been read: dispatch
      `.github/workflows/audit.yml` on it, or run
      `cargo deny --locked check -D warnings advisories` with `CARGO_HOME` set
      to an empty folder. An ordinary local run reads Cargo's existing copy of
      the registry index, and can miss a version yanked since that copy was
      made. A failure is a finding to settle before publishing, and each entry
      `deny.toml` lists as accepted is something the release ships with. The
      scan runs weekly and on no commit, so a green CI run says nothing about
      it; see [SECURITY.md](SECURITY.md#the-advisory-scan).
- [ ] Each native executable was built by `scripts/build_native.py`, the
      Linux one inside `scripts/build-linux-release.sh`, and `dist/` by
      `scripts/build-web.sh`.
- [ ] `python3 scripts/machine_paths.py check` passes on every file that will
      be downloaded - each archive, the ones the checksums are made from - and
      on each folder pushed with Butler, run on the machine that built it,
      after the last change to it. Its last line counts the archives it
      opened and names nothing it could not look for, or each thing named has
      been judged. For a file it refuses or does not open, such as a disk
      image or an installer, the folder the file was made from passed
      immediately before it was made, and the release notes say that the file
      itself was not read (see
      [Checking what is published](#checking-what-is-published)).
- [ ] Every package holds `THIRD-PARTY-NOTICES.txt` beside `LICENSE`, and it is
      the tagged commit's file byte for byte. If a package ships anything
      beside the executable that the file does not cover, such as a runtime
      library, its notice has been added (see
      [Third-party notices](#third-party-notices)).
- [ ] Each native package starts with `assets/` beside the executable.
- [ ] Each platform shows the game's icon where it has one to show: the
      browser tab, the window on Windows and under X11, a Linux desktop's
      list of applications and the window under Wayland once
      `install-desktop-entry.sh` has run, and, once packaging stores them,
      the `.exe` and the `.app` (see [Icons](#icons)).
- [ ] Home, Settings, Match, Replay Library, and Replay Viewer work on each OS.
- [ ] Keyboard and two-controller behavior are tested where supported.
- [ ] Native settings and Replays survive restart; corrupt data fails safely.
- [ ] `dist/index.html` starts from an extracted HTML5 archive with no network CDN.
- [ ] Embedded and fullscreen web layouts fill the frame, and a frame too
      small for a 1040x600 canvas shows the whole game scaled down.
- [ ] Web keyboard input, supported standard-mapped gamepads, storage limits, and
      interaction-gated audio are tested in Chrome, Firefox, and Safari (see
      [Starting in a browser](#starting-in-a-browser)).
- [ ] Final native artifacts have the intended permissions and signatures.
- [ ] The Linux archive, extracted as a player would on the oldest and the
      newest distribution it is meant for, has every library `ldd` lists
      found, reaches Home, and installs a desktop entry that
      `desktop-file-validate` passes (see
      [The Linux archive](#the-linux-archive)).
- [ ] SHA-256 checksums were made from the final downloadable bytes.
- [ ] A clean machine/browser can download, verify, extract, start, and remove the release.
