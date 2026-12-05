#!/usr/bin/env bash
# The part of scripts/build-linux-release.sh that runs in its container.
#
# Started as root, it installs what the build needs from AlmaLinux's own
# repositories, makes an account for the build, and runs itself again as that
# account with the argument `build` and the time SOURCE_DATE_EPOCH holds,
# which installs Rust, builds, checks what the executable links, packages and
# checks the archive. Root then copies the archive to the output folder. It is
# not meant to run anywhere else: it installs packages and makes an account.

set -euo pipefail

SOURCE=/build/src
OUTPUT=/build/out

# The account the build runs as. Its name is what scripts/machine_paths.py
# looks for as the builder's name, so it is one that no file holds by chance
# and that names nobody.
BUILDER=gtbuild

# rustup-init, which installs Rust's toolchains, at the address of one release
# and held to the SHA-256 recorded here for each architecture. rustup then
# downloads the toolchain that rust-toolchain.toml names from Rust's own
# servers and checks each part against the checksums the release's manifest
# gives. To move to a newer rustup, read the new release's `rustup-init.sha256`
# beside each file and replace all three lines together.
RUSTUP_VERSION=1.29.3
RUSTUP_SHA256_x86_64=b1c8cb14e30889e7e2999e6b69e62d9e9b9ffc0f4df8180564d306d9680e6c55
RUSTUP_SHA256_aarch64=9f608c142e0e38a78957d0661ba1dfaf0b6fb37184cfaa4b9a0aa57af6184282

# The newest glibc version the executable may ask for: AlmaLinux 8's own.
# Built in this image, it cannot ask for a newer one, so the check below can
# fail only if the image changes.
GLIBC_FLOOR=2.28

# The icon sizes a desktop entry's icon is installed at: those of the PNGs in
# icons/png/ that the hicolor theme has a folder for. It has none for 20 or 40.
ICON_SIZES='16 24 32 48 64 128 256 512'

# The libraries the executable names to the dynamic loader, which will not
# start it without every one of them: ALSA's, libudev, GCC's runtime library
# and glibc's own. Everything else the game uses on Linux is opened while it
# runs, and only if it is there. The list is checked against what was built,
# so a dependency that starts to link another library stops the build here,
# and docs/DISTRIBUTION.md, which names these to players, is changed with
# this list.
linked_libraries() {
  printf '%s\n' libasound.so.2 libudev.so.1 libgcc_s.so.1 libpthread.so.0 libm.so.6 libdl.so.2 libc.so.6
  # On x86-64 the dynamic loader is one of them as well, for the one function
  # it lends for thread-local variables, `__tls_get_addr`, which arm64 does
  # without.
  if [ "$(uname -m)" = x86_64 ]; then
    echo ld-linux-x86-64.so.2
  fi
}

fail() {
  echo "error: $*" >&2
  exit 1
}

# The time every member of the archive carries, which
# scripts/build-linux-release.sh passes in: whole seconds since 1970.
check_time() {
  case "$1" in
    '' | *[!0-9]*) fail "SOURCE_DATE_EPOCH is not a whole number of seconds: scripts/build-linux-release.sh passes it in" ;;
  esac
}

as_root() {
  if [ "$(id -u)" -ne 0 ] || ! grep -qs '^AlmaLinux release 8\.' /etc/almalinux-release; then
    fail "this runs as root in the container that scripts/build-linux-release.sh starts"
  fi
  check_time "${SOURCE_DATE_EPOCH:-}"

  # A C compiler for the crates that build C code and for linking, pkg-config
  # and the headers of the two libraries the game links (ALSA, and libudev,
  # which systemd-devel holds), Python 3.11 for the scripts (the system's own
  # python3 is 3.6), and the desktop entry's validator. All from AlmaLinux's
  # own repositories, whose packages dnf checks against their signing key.
  dnf --assumeyes --setopt=install_weak_deps=False install \
    gcc pkgconf-pkg-config alsa-lib-devel systemd-devel python3.11 desktop-file-utils
  rpm --query glibc gcc python3.11

  useradd --create-home "$BUILDER"
  # A login shell, so that the build starts from the account's own environment.
  # It keeps no variable of root's, so the time goes to it as an argument.
  runuser --login "$BUILDER" \
    --command "bash $SOURCE/scripts/build-linux-release-in-container.sh build $SOURCE_DATE_EPOCH"

  local archive
  archive=$(cat "/home/$BUILDER/package/name")
  # Owned by whoever owns the output folder, as if they had written it.
  install --owner="$(stat -c %u "$OUTPUT")" --group="$(stat -c %g "$OUTPUT")" --mode=0644 \
    "/home/$BUILDER/package/$archive" "$OUTPUT/$archive"
  echo "Wrote $archive ($(stat -c %s "$OUTPUT/$archive") bytes, SHA-256 $(sha256sum "$OUTPUT/$archive" | cut -d ' ' -f 1))."
}

as_builder() {
  check_time "$1"
  # The build sees the time too, as reproducible builds agree, for any tool in
  # it that would otherwise record the time it ran.
  export SOURCE_DATE_EPOCH=$1
  umask 022
  export PYTHONDONTWRITEBYTECODE=1
  local architecture expected_sha
  architecture=$(uname -m)
  case "$architecture" in
    x86_64) expected_sha=$RUSTUP_SHA256_x86_64 ;;
    aarch64) expected_sha=$RUSTUP_SHA256_aarch64 ;;
    *) fail "no rustup-init is recorded for $architecture" ;;
  esac

  cd "$HOME"
  curl --proto '=https' --tlsv1.2 --fail --silent --show-error --output rustup-init \
    "https://static.rust-lang.org/rustup/archive/$RUSTUP_VERSION/$architecture-unknown-linux-gnu/rustup-init"
  echo "$expected_sha  rustup-init" | sha256sum --check --strict
  chmod +x rustup-init
  ./rustup-init -y --no-modify-path --profile minimal --default-toolchain none
  rm rustup-init
  export PATH="$HOME/.cargo/bin:$PATH"
  # Left to itself, rustup replaces itself with its newest release when it
  # installs a toolchain, which would be a rustup nobody checked.
  rustup set auto-self-update disable

  cd "$SOURCE"
  # With no name given, the toolchain rust-toolchain.toml names, with its
  # components and targets.
  rustup toolchain install
  # The first line is `rustc --version`'s, which the release workflow reads
  # from this log to name the toolchain in a draft release's notes.
  rustc --version --verbose
  cargo --version

  export CARGO_TARGET_DIR="$HOME/target"
  python3.11 scripts/build_native.py
  local executable=$CARGO_TARGET_DIR/release/go-together

  local glibc newest
  glibc=$(objdump --dynamic-syms "$executable" | grep -o 'GLIBC_[0-9][0-9.]*' | sed 's/^GLIBC_//' | sort -u -V | tail -n 1)
  newest=$(printf '%s\n%s\n' "$glibc" "$GLIBC_FLOOR" | sort -V | tail -n 1)
  echo "The newest glibc version the executable asks for is $glibc."
  [ "$newest" = "$GLIBC_FLOOR" ] || fail "that is newer than $GLIBC_FLOOR"

  local linked expected
  linked=$(readelf --dynamic "$executable" | sed -n 's/^.*(NEEDED).*\[\(.*\)\]$/\1/p' | LC_ALL=C sort)
  expected=$(linked_libraries | LC_ALL=C sort)
  echo "It is linked against: $(paste --serial --delimiters=' ' <<<"$linked")."
  if [ "$linked" != "$expected" ]; then
    echo "Linked but not listed: $(LC_ALL=C comm -13 <(echo "$expected") <(echo "$linked") | xargs)" >&2
    echo "Listed but not linked: $(LC_ALL=C comm -23 <(echo "$expected") <(echo "$linked") | xargs)" >&2
    fail "the executable is not linked against the libraries listed in this script. Change the list here and the libraries docs/DISTRIBUTION.md names, together"
  fi

  local version name app_id stage folder size
  version=$(cargo metadata --locked --no-deps --format-version 1 |
    python3.11 -c 'import json, sys; print(next(p["version"] for p in json.load(sys.stdin)["packages"] if p["name"] == "go-together"))')
  name="go-together-v$version-linux-$architecture.tar.gz"
  # The desktop entry's file name is the application ID the window gives a
  # desktop, without `.desktop`: the one file in packaging/linux that ends so.
  app_id=$(basename packaging/linux/*.desktop .desktop)

  stage="$HOME/package/stage"
  folder="$stage/go-together"
  rm -rf "$HOME/package"
  install -D --mode=0755 "$executable" "$folder/go-together"
  install --mode=0644 LICENSE THIRD-PARTY-NOTICES.txt "$folder/"
  # The sounds, which the game reads from the assets folder beside the
  # executable: every file the checkout holds under assets/, but no dotfile a
  # file manager may have left there.
  (cd assets && find . -mindepth 1 -name '.*' -prune -o -type f -print) | while IFS= read -r file; do
    install -D --mode=0644 "assets/$file" "$folder/assets/$file"
  done
  install --mode=0755 packaging/linux/install-desktop-entry.sh "$folder/"
  install -D --mode=0644 "packaging/linux/$app_id.desktop" "$folder/share/applications/$app_id.desktop"
  for size in $ICON_SIZES; do
    install -D --mode=0644 "icons/png/go-together-$size.png" \
      "$folder/share/icons/hicolor/${size}x$size/apps/$app_id.png"
  done
  desktop-file-validate "$folder/share/applications/$app_id.desktop"

  # Numeric owners, so that the archive names nobody, and its members in order
  # and at one time, with none in gzip's header either, so that it depends only
  # on what it holds: see "Native packages" and "The Linux archive" in
  # docs/DISTRIBUTION.md. GNU's format, named so that no other default can add
  # the times a file was read or changed.
  tar --create --format=gnu --file - --directory "$stage" --sort=name \
    --owner=0 --group=0 --numeric-owner --mtime="@$SOURCE_DATE_EPOCH" go-together |
    gzip --no-name >"$HOME/package/$name"
  tar --list --verbose --gzip --file "$HOME/package/$name"

  # What a player gets: extracted again, the executable is the one built, and
  # both programs keep their executable bit.
  mkdir "$HOME/package/extracted"
  tar --extract --gzip --file "$HOME/package/$name" --directory "$HOME/package/extracted"
  [ "$(sha256sum <"$executable")" = "$(sha256sum <"$HOME/package/extracted/go-together/go-together")" ] ||
    fail "the executable in the archive is not the one built"
  [ -x "$HOME/package/extracted/go-together/go-together" ] || fail "the executable lost its executable bit"
  [ -x "$HOME/package/extracted/go-together/install-desktop-entry.sh" ] || fail "the installer lost its executable bit"

  python3.11 scripts/machine_paths.py check "$HOME/package/$name"
  echo "$name" > "$HOME/package/name"
}

case "${1:-}" in
  "") as_root ;;
  build) as_builder "${2:-}" ;;
  *) fail "unknown argument $1" ;;
esac
