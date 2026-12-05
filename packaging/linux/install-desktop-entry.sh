#!/bin/sh
# Adds Go Together to your applications menu, with its icon, or takes it out.
#
#   ./install-desktop-entry.sh              add it
#   ./install-desktop-entry.sh --uninstall  take it out again
#
# This copies the desktop entry and the icons in share/, beside this script,
# into your own data folder ($XDG_DATA_HOME, or ~/.local/share when that is not
# set), with the entry pointing at the go-together beside this script. That
# is all it does: the game stays in this folder, nothing needs root, and
# nothing outside those two places is touched. If you move this folder, run
# this again from its new place. The entry is also how a Wayland desktop knows
# which icon to show for the game's window.

set -eu

fail() {
  echo "install-desktop-entry.sh: $*" >&2
  exit 1
}

case "${1:-}" in
  "") action=install ;;
  --uninstall) action=uninstall ;;
  -h | --help)
    sed -n '2,/^$/s/^# \{0,1\}//p' "$0"
    exit 0
    ;;
  *) fail "unknown argument $1 (try --help)" ;;
esac
[ "$#" -le 1 ] || fail "one argument at most (try --help)"

# Installed for root, the entry would be in root's own menu, which is not the
# one you see.
[ "$(id -u)" -ne 0 ] || fail "run this as yourself, not as root or with sudo"

here=$(cd "$(dirname "$0")" && pwd -P)
set -- "$here"/share/applications/*.desktop
[ "$#" -eq 1 ] && [ -f "$1" ] || fail "no desktop entry in $here/share/applications"
entry=$1
id=$(basename "$entry" .desktop)

# The specification ignores a relative XDG_DATA_HOME.
case "${XDG_DATA_HOME:-}" in
  /*) data=$XDG_DATA_HOME ;;
  *) data=$HOME/.local/share ;;
esac
applications=$data/applications
hicolor=$data/icons/hicolor

if [ "$action" = uninstall ]; then
  rm -f "$applications/$id.desktop"
  for icon in "$hicolor"/*/apps/"$id".png; do
    [ ! -e "$icon" ] || rm -f "$icon"
  done
  # A desktop reads a theme folder again once it has changed.
  [ ! -d "$hicolor" ] || touch "$hicolor"
  echo "Took Go Together out of your applications menu ($applications/$id.desktop and its icons)."
  exit 0
fi

executable=$here/go-together
[ -x "$executable" ] || fail "no go-together beside this script"
case $executable in
  *[[:cntrl:]]*) fail "this folder's path holds a control character, which a desktop entry cannot" ;;
  # The specification does not allow an = in the path of the program an entry
  # starts, though desktop-file-validate does not look for one.
  *=*) fail "this folder's path holds an =, which a desktop entry cannot start a program from: rename or move the folder, then run this again" ;;
  # The specification allows a % written as %%, but GLib, which GNOME's menus
  # are built on, looks for the program before it undoes that, finds nothing,
  # and leaves the entry out.
  *%*) fail "this folder's path holds a %, which some desktops cannot start a program from: rename or move the folder, then run this again" ;;
esac

# How the Desktop Entry Specification asks for a path in Exec: in double
# quotes, with a backslash before each ", `, $ and \, and then, as in any
# value, each backslash doubled. TryExec is a plain value.
exec_path=$(printf '%s\n' "$executable" | sed -e 's/[\\"`$]/\\&/g' -e 's/\\/\\\\/g')
try_exec_path=$(printf '%s\n' "$executable" | sed -e 's/\\/\\\\/g')

for icon in "$here"/share/icons/hicolor/*/apps/"$id".png; do
  [ -f "$icon" ] || fail "no icons in $here/share/icons"
  size=$(basename "$(dirname "$(dirname "$icon")")")
  mkdir -p "$hicolor/$size/apps"
  cp "$icon" "$hicolor/$size/apps/$id.png"
done
touch "$hicolor"

mkdir -p "$applications"
written=$applications/.$id.desktop.$$
while IFS= read -r line || [ -n "$line" ]; do
  case $line in
    Exec=*) printf 'Exec="%s"\n' "$exec_path" ;;
    TryExec=*) printf 'TryExec=%s\n' "$try_exec_path" ;;
    *) printf '%s\n' "$line" ;;
  esac
done <"$entry" >"$written"
mv -f "$written" "$applications/$id.desktop"

echo "Added Go Together to your applications menu: $applications/$id.desktop, starting $executable."
