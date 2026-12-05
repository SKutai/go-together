#!/usr/bin/env bash
# Build the Linux download in a container, and check it there.
#
#   scripts/build-linux-release.sh [--platform linux/amd64|linux/arm64] [OUTPUT_FOLDER]
#
# A Linux program asks for the glibc it was built against or a newer one, so
# the executable is built in AlmaLinux 8, whose glibc 2.28 is older than any
# current desktop distribution's. Everything happens in that container:
# installing the build's packages and Rust, building with
# scripts/build_native.py, checking what the executable links, packaging, and
# checking the archive with scripts/machine_paths.py, which knows only the
# machine it runs on. The checkout is mounted read-only, and nothing from this
# machine is passed in but one time, which every member of the archive
# carries: SOURCE_DATE_EPOCH when it is set, and otherwise the time of the
# commit being built. What comes out is one archive,
# go-together-vVERSION-linux-ARCH.tar.gz, written to OUTPUT_FOLDER
# (target/linux-release unless given).
#
# The release is built for linux/amd64, x86_64. linux/arm64 builds the same
# recipe for arm64, which is quicker to try on an arm64 machine; no arm64
# build is published. It needs Docker and nothing else; the image and every
# package come from the network. See "The Linux archive" in
# docs/DISTRIBUTION.md.

set -euo pipefail

# AlmaLinux's official image, by the digest of its index, which covers both
# platforms. The tag is a reminder of which build that is; the digest decides.
# The release workflow reads the name and tag from this line, for a draft
# release's notes, so keep it one line in this form.
IMAGE='almalinux:8.10-20261114@sha256:768bedc30fe0a536adb0a65d2eddb7caad364e514fbddd0ae9e026975f590342'

platform=linux/amd64
output=
while [ "$#" -gt 0 ]; do
  case "$1" in
    --platform)
      [ "$#" -ge 2 ] || { echo "error: --platform needs linux/amd64 or linux/arm64" >&2; exit 2; }
      platform=$2
      shift 2
      ;;
    -h | --help)
      sed -n '2,/^$/s/^# \{0,1\}//p' "$0"
      exit 0
      ;;
    -*)
      echo "error: unknown option $1" >&2
      exit 2
      ;;
    *)
      [ -z "$output" ] || { echo "error: one output folder only" >&2; exit 2; }
      output=$1
      shift
      ;;
  esac
done
case "$platform" in
  linux/amd64 | linux/arm64) ;;
  *) echo "error: the platform is linux/amd64 or linux/arm64, not $platform" >&2; exit 2 ;;
esac

repository=$(cd "$(dirname "$0")/.." && pwd -P)
output=${output:-"$repository/target/linux-release"}
mkdir -p "$output"
output=$(cd "$output" && pwd -P)

if ! command -v docker >/dev/null 2>&1; then
  echo "error: this needs Docker, and \`docker\` is not on PATH" >&2
  exit 1
fi

# The one time every member of the archive carries, so that the archive
# depends on what it holds and not on when it was made: SOURCE_DATE_EPOCH when
# it is set, as reproducible builds agree, otherwise the time of the commit
# being built, and the current time only where git can read no commit here.
if [ -n "${SOURCE_DATE_EPOCH:-}" ]; then
  time_from='SOURCE_DATE_EPOCH'
elif SOURCE_DATE_EPOCH=$(git -C "$repository" log -1 --format=%ct 2>/dev/null) &&
  [ -n "$SOURCE_DATE_EPOCH" ]; then
  time_from="the time of commit $(git -C "$repository" rev-parse --short HEAD)"
else
  SOURCE_DATE_EPOCH=$(date +%s)
  time_from='the current time, since git can read no commit here'
fi
case "$SOURCE_DATE_EPOCH" in
  '' | *[!0-9]*)
    echo "error: SOURCE_DATE_EPOCH is a whole number of seconds since 1970, not $SOURCE_DATE_EPOCH" >&2
    exit 2
    ;;
esac
echo "Every member of the archive carries $time_from, $SOURCE_DATE_EPOCH seconds since 1970."

# The container's own paths, which are what the build can record, are the same
# wherever this runs: /build/src for the checkout and /build/out for the folder
# the archive is written to.
exec docker run --rm \
  --platform "$platform" \
  --env "SOURCE_DATE_EPOCH=$SOURCE_DATE_EPOCH" \
  --volume "$repository:/build/src:ro" \
  --volume "$output:/build/out" \
  "$IMAGE" \
  bash /build/src/scripts/build-linux-release-in-container.sh
