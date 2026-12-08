# Seeing the screens change under X11 while the game runs

Status: **considered and declined 2026-12-07 by the project owner.** A fix
of one call was written, argued sound and tried in a container, and then
dropped: it would have been the crate's first `unsafe` code, and the crate
has forbidden such code since
([`../SECURITY.md`](../SECURITY.md#unsafe-code)). The limit it would have
lifted stands, and the fix that remains is winit's, below. Nothing here is
the record of current behaviour: that is in the settled documents, as
[`README.md`](README.md) says.

## The limit

Under X11 a running game does not see a change in the list of screens - a
monitor joining or leaving, a changed resolution, another screen made
primary - until its next start, or until something else makes winit read
the list again; and until then what the window does after such a change is
written to the arrangement of the screen that was primary at the start. The
record of it, with what was seen and where, is the list of known limits
under
[The window's size, and what answers to it](../ARCHITECTURE.md#the-windows-size-and-what-answers-to-it)
in `docs/ARCHITECTURE.md` and the module docs of
`src/app/window/memory/track.rs`; the rules those give for a list that
changes are written and tested, and apply from the moment the list is read
again. This file says only why it is so, what would lift it, and why that
was not done.

## The cause, in winit

winit 0.30.13, the version Bevy 0.20 builds with, asks the X server for
RandR's events and never receives one.

- As its X11 event loop starts, `select_xrandr_input`
  (`src/platform_impl/linux/x11/monitor.rs`) asks the server, over the XCB
  connection winit shares with Xlib, for RandR's `CrtcChange`,
  `OutputProperty` and `ScreenChange` events on the root window, and keeps
  the extension's first event number. winit stops if the server has no
  RandR (`mod.rs`, "Failed to query XRandR extension").
- Its loop reads events through Xlib, with `XPending` and `XCheckIfEvent`
  on Xlib's queue (`event_processor.rs`), and runs `process_dpi_change` for
  an event whose type is that number. That function reloads the Xft
  database, drops winit's list of monitors and reads it again, and rescales
  each window whose monitor's scale has changed. It runs as well when the
  `_XSETTINGS_SETTINGS` property of an XSETTINGS manager's window changes,
  which such a manager does as its settings change, since winit asks that
  window for its property changes: that is the one other way a running game
  would see a new list, read in winit's source and not tried. The function's
  other branch, for the root window's `RESOURCE_MANAGER` property, never
  runs for it, since winit asks for property changes on its own windows and
  the XSETTINGS window alone, never on the root (`window.rs`,
  `xdisplay.rs`): under Xvfb on 2026-12-06, `xrdb -merge`, which changes
  that property, left a running game's list as it was.
- Xlib turns an extension's wire event into an `XEvent` only through a
  converter the extension's library has registered with it
  (`XESetWireToEvent`), and discards an event of a type that has none.
  libXrandr registers its converters in `XRRQueryExtension`, which winit no
  longer calls, and no library winit opens registers RandR's. So the server
  sends each event winit asked for, and Xlib drops it before the loop can
  see it.
- winit 0.28.7 queried and selected RandR through libXrandr itself, with
  `XRRQueryExtension` and `XRRSelectInput` (its
  `src/platform_impl/linux/x11/monitor.rs`, lines 328 to 337), and the
  first call registered the converters as it went. winit's pull request
  2968, "Implement X11 extensions using x11rb instead of Xlib", merged on
  2023-08-29, moved that selection to x11rb and dropped the call with it.
  winit's `master` and its 0.31 betas, `v0.31.0-beta.4` the newest on
  2026-12-07, select the events over XCB and read them through Xlib in the
  same way (`winit-x11/src/monitor.rs`, `event_loop.rs` and
  `event_processor.rs`). winit's issue 3405, "Allow user to disable
  monitor caching on X11", open since 2024-01-17, reports a stale list of
  monitors on X11; as of 2026-12-07 nothing in it names this cause, and a
  search of winit's issues that day found none that does.

## The fix considered

One call from the game, so that Xlib converts RandR's events for winit:
libXrandr's `XRRQueryExtension`, on the display winit opened, once in a run.
As it was written, in outline, for whoever has to write it again:

- `x11-dl`, winit's own bindings to the X11 libraries, as a Linux-only
  optional dependency behind the `client` feature, at the version
  `Cargo.lock` resolves for winit (2.21.0 on 2026-12-07; winit itself asks
  for 2.19.1 or later in the same major), so that the two requirements unify
  and it adds no crate to any build. It opens libXrandr at run time, as
  winit opens its X11 libraries, so no build needs the library's headers and
  the game still starts without it.
- In `src/platform/window_memory.rs`, where the game reads one of winit's
  windows (`read`), a function compiled for Linux alone and called before
  the reading:

  ```rust
  #[cfg(target_os = "linux")]
  fn hear_screen_changes(window: &winit::window::Window) {
      use std::sync::Once;
      use winit::raw_window_handle::{HasDisplayHandle, RawDisplayHandle};
      use x11_dl::xrandr::Xrandr;

      static TOLD: Once = Once::new();
      let Ok(handle) = window.display_handle() else { return };
      // Under Wayland the display is not Xlib's, and there is nothing to do.
      let RawDisplayHandle::Xlib(xlib) = handle.as_raw() else { return };
      let Some(display) = xlib.display else { return };
      TOLD.call_once(|| {
          let Ok(xrandr) = Xrandr::open() else {
              // Say so once in the log: the screens then stay those read at
              // the start, as without the call.
              return;
          };
          let (mut event_base, mut error_base) = (0, 0);
          unsafe {
              (xrandr.XRRQueryExtension)(display.as_ptr().cast(), &mut event_base, &mut error_base);
          }
      });
  }
  ```

- Why the call was argued sound. The display is Xlib's own and open for the
  whole call, since winit's window lends its handle for that long. The call
  runs on the thread winit runs its event loop on, the game's main thread,
  where alone winit's windows are reached, from a system of the game's frame
  and never inside a call of winit's into Xlib - and winit called
  `XInitThreads` before it opened the display, so Xlib locks the display
  around each call besides. The arguments are what the function asks for: a
  display and two places to write an integer, which the game never reads.
  And libXrandr stays loaded for the rest of the run, as it must, since Xlib
  calls back into it for each event and as the display closes: `x11-dl`
  keeps each library it opens in a static, which is never dropped.
- Where libXrandr cannot be loaded - neither `libXrandr.so.2` nor
  `libXrandr.so` opens, or the one that opens lacks a function the bindings
  expect, as a libXrandr older than 1.5 lacks `XRRGetMonitors` - the game
  logs one line and goes on as now.
- With it, `docs/DISTRIBUTION.md`'s table of the libraries a Linux build
  opens gained a row for `libXrandr.so.2`, opened when present and done
  without when not, and the X11 items of the settled documents and module
  docs were reworded to what a running game then does; a rewrite does the
  same.
- What it switches on: from the call on, winit's own `process_dpi_change`
  runs at each RandR event, as it never had with this game.
- What was seen of it, in a container on 2026-12-06: under sway's Xwayland
  with two outputs, a running game with the call saw another output made
  primary, an output leave and join, and an output's mode change; under
  Xvfb it saw its one screen change mode and change back; and it went on
  running through each. Every output there reported no physical size, so
  winit's scale was 1 throughout, and nothing shows the rescaling in
  `process_dpi_change` running: it runs for a monitor whose scale differs
  from the one last read, or for one newly listed, and no probe watched for
  it. No X11 desktop with a monitor was tried.

## Why it was declined

Three reasons, weighed together on 2026-12-07:

1. **It would have been the crate's first `unsafe` code, and the owner
   wants none.** The call is one call into C, and no safe code does what it
   does: the events are dropped in Xlib's own tables, and only Xlib's own
   registration, made through libXrandr, changes them.
2. **The limit is narrow.** X11 alone; while the game runs; mended at the
   next start; no crash and nothing lost - at worst what the player does to
   the window after the screens change is kept for the screen that was
   primary at the start. Wayland, macOS and Windows see the change as it
   happens.
3. **The call switches on code that has never run with this game.** From
   the call on, winit's `process_dpi_change` handles each change: it reads
   the monitors again and rescales windows whose screen's scale changed,
   and where a request to the X server fails during it - as one can when a
   screen leaves at that moment - winit ends the game, by the `expect`s in
   its source (`event_processor.rs`, "failed to reload Xft database" and
   "Failed to get monitor list"; `window.rs`, "Failed to update normal
   hints"). The trial above was not seen to reach the rescaling. Before
   shipping, the call would have needed a hand check on a real X11 desktop
   with a laptop and a monitor - unplugging and replugging, changing the
   resolution and the main display while the game ran, and once with two
   screens of different density - and none was made.

The routes without `unsafe` code were weighed too: leaving the limit as it
is, which was chosen; the fix in winit, below; and a fork of winit carrying
the call, which was not recommended: a fork puts a windowing library's
upkeep on this project.

## The route that remains

The fix is winit's: to convert RandR's events itself, by making the one
call, or by reading them from its XCB connection where it selects them. It
reaches the game with a winit update, and only so. Bevy 0.20 pins winit
0.30, and `Cargo.toml` names winit at Bevy's version for a few types and one
feature, so it takes a 0.30.x release with the fix, or Bevy's next move to
another winit.
This project had not reported the cause to winit as of 2026-12-07; a report,
with the cause above and pull request 2968 and issue 3405 as its references,
is what starts the route, and whoever files it should look first for a newer
issue or fix than this file knows.

## When to look again

At a move to another winit - Bevy's next version, or a 0.30.x release taken
for another reason - read `monitor.rs`, `event_loop.rs` and
`event_processor.rs` in winit's `winit-x11` crate (under
`src/platform_impl/linux/x11/` in winit 0.30, where the loop's start is in
`mod.rs`) for whether RandR's events are still selected over XCB and read
through Xlib with no `XRRQueryExtension`. If winit converts them, the limit
is gone: try it in the setups the settled documents name, Xvfb and sway's
Xwayland in a container, and correct the X11 items in those documents. If
not, the question comes back to the owner with this file, and nothing here
needs rediscovering.

Two things nobody has seen are worth knowing before then. Whether a desktop
that runs an XSETTINGS manager changes its settings as its screens change,
which would make winit read the list again with no fix at all: no setup the
game has been tried on runs one. And what winit's rescaling does with this
game on two screens of different density: nothing has run it.
