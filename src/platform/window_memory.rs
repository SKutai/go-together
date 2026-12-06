//! What a desktop gives the game to remember its window by: one reading of
//! the system's own state of the window, the document that state is kept
//! in between runs, and what this host gives back as the window opens.
//!
//! Only desktop builds have this module. A browser build remembers nothing
//! of its window, which is the page's canvas, sized by the page. What is
//! kept and how a remembered window opens is `crate::app::window`'s; this is
//! the part that touches the windowing library and the disk.
//!
//! # Reading the window
//!
//! Bevy's own copy of a window is not enough to remember one by. It keeps
//! no maximised or minimised state, it never writes `Window::mode` back, so
//! a fullscreen the system entered is unknown to it, it leaves
//! `Window::position` unset until the window's first move, and its
//! `Monitor` entities come and go with the screens but are never brought up
//! to date while a screen stays. So [`read`] asks winit, through
//! `bevy::winit::WINIT_WINDOWS` as
//! `super::window_icon` does, and answers in plain numbers
//! ([`HostWindow`]).
//!
//! # Places, and their unit
//!
//! winit calls a window's place and a monitor's "physical", and on Windows
//! and under X11 they are: true pixels in one space that every monitor
//! shares. On a Mac they are not one space. A window's place there is its
//! frame's corner in points, counted from the main display's top-left
//! corner, multiplied by the scale of the screen the window stands on, and
//! a monitor's is its corner in points multiplied by that monitor's own
//! scale. With a screen at a scale of 2 beside one at a scale of 1, a
//! window on the second and the first screen's rectangle are in different
//! units, and a test of one against the other is wrong. Points are what a
//! Mac's screens share, so there each number is divided by the scale it was
//! multiplied by ([`DESKTOP_UNIT`], [`in_desktop_units`]). A monitor's size
//! is left in its own pixels on every host, which with its scale is what
//! the game knows a screen by.
//!
//! Under Wayland a program is told no place at all, and [`HostWindow::place`]
//! is `None`: that is also how the game tells Wayland from X11, which are
//! one executable, chosen between by winit from the environment as the game
//! starts.
//!
//! # Screens that change under X11
//!
//! winit 0.30.13 keeps the list of X11 screens it read first, and reads it
//! again on an event of the X server's RandR extension, the one that tells of
//! screens joining, leaving, changing mode or made primary, and otherwise only
//! where something else drops the list, as a change of an XSETTINGS manager's
//! settings does (read in winit's source and not tried). It asks the server
//! for those events, but it reads events through Xlib, and Xlib turns an
//! extension's events into events only once a library has told it how; winit's
//! own X11 libraries never tell it for RandR. So Xlib drops each of them, and
//! a running game would see the screens change only where something else made
//! winit read the list again. On Linux, `hear_screen_changes` tells it, once,
//! the first time a window of an X11 session is read: it calls
//! `XRRQueryExtension` from libXrandr on the Xlib display winit opened. Under
//! Wayland it does nothing, and other hosts do not have it. Where libXrandr
//! cannot be loaded, the game says so once in the log and reads the screens as
//! it starts, as it would without the call. It is the crate's one `unsafe`
//! block, and `docs/SECURITY.md`'s "Unsafe code" gives why it is sound. If
//! winit comes to convert RandR's events itself, the call has nothing left to
//! do and can go.
//!
//! # The document
//!
//! [`NativeWindowStateStorage`] keeps the document as `window.json` in the
//! application-data root, beside `controls.json`
//! ([`WINDOW_STATE_FILE_NAME`]).

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError, mpsc};
use std::thread;
use std::time::Duration;

use bevy::math::{IVec2, UVec2};
use bevy::prelude::Entity;
use winit::monitor::MonitorHandle;
use winit::window::{Fullscreen, Window};

use super::native::{app_data_dir, atomic_write};

/// How a host lets the game remember its window: a way of reading what the
/// system itself says of the window, and what the game gives back as the
/// window opens. The rule that uses them is `crate::app::window`'s.
#[derive(Clone, Copy, Debug)]
pub(crate) struct WindowMemoryHost {
    /// Reads the system's own state of the window an entity names, or
    /// `None` where there is no such window yet. On the main thread only,
    /// where winit's windows live.
    pub(crate) read: fn(Entity) -> Option<HostWindow>,
    /// Asks the system to maximise the window an entity names and then to
    /// make it fullscreen, one request straight after the other and now,
    /// not at the frame's end as a request made through Bevy is. For a
    /// window that is to be both as it appears: Bevy sends a frame's
    /// fullscreen before its maximise, and a desktop may take no maximise
    /// of a fullscreen window; and a maximise sent now with a fullscreen
    /// left to the frame's end reaches the desktop as two changes a frame's
    /// work apart. The fullscreen is asked for on the screen Bevy's own
    /// `MonitorSelection::Current` names, so that Bevy, told of the mode
    /// in the same frame, finds winit there already and asks for nothing.
    /// Under Wayland winit answers from the compositor's last word, which
    /// has not come yet, so Bevy asks once more, to no effect. On the main
    /// thread only.
    pub(crate) maximised_and_fullscreen: fn(Entity),
    /// The unit the window's place is kept in, where its place comes back:
    /// on a Mac and on Windows. `None` on Linux, where the desktop places
    /// every window and the game keeps no place.
    pub(crate) place: Option<DesktopUnit>,
    /// When a window remembered maximised is made so again.
    pub(crate) maximised: StateReturn,
    /// When a window remembered fullscreen is made so again.
    pub(crate) fullscreen: StateReturn,
}

/// The unit a desktop's places are measured in, which is the one in which
/// its screens lie side by side without gaps or overlaps.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum DesktopUnit {
    /// A Mac's points. winit's "physical" numbers there are points times
    /// the scale of whichever screen is asked about, so a window on a
    /// screen of one density and a screen of another do not share them.
    Points,
    /// True pixels, as on Windows and under X11.
    Pixels,
}

/// When a remembered state, maximised or fullscreen, is given back to the
/// window as it opens.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum StateReturn {
    /// Before the game shows the window, so that it is never seen
    /// ordinary first. On Windows winit's own maximise of a hidden window
    /// has the maximised window on screen for a moment all the same.
    BeforeShown,
    /// While the window is still hidden, by a way of the system's own
    /// that ends with the system showing the window: a Mac's fullscreen.
    /// AppKit plays an animation from the hidden window's frame to the
    /// screen's and ends it by putting the window on screen. So the
    /// opening enters such a state from a maximised window, where the
    /// animation had next to nowhere to go on the Mac it was tried on,
    /// maximising the window for itself where no maximise is remembered,
    /// and shows the window itself, as [`Self::BeforeShown`] has it
    /// (`crate::app::window::memory::restore`). Where that maximise does
    /// not arrive the state is entered from the ordinary window: the game
    /// then shows nothing before the system does, and waits for
    /// [`HostWindow::shown`] before it treats the window as shown.
    ShownByTheSystem,
    /// Once the window is shown, where a hidden window cannot take the
    /// state: it may be seen at its ordinary size for a moment first.
    AsShown,
}

/// One screen as a host lists it. It carries no name: what the game reads
/// of a screen is its size, its scale and where it lies.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct HostScreen {
    /// Its top-left corner, in the host's [`DesktopUnit`].
    pub(crate) origin: IVec2,
    /// Its size in its own pixels.
    pub(crate) pixels: UVec2,
    /// Its scale factor: pixels to a logical pixel.
    pub(crate) scale: f64,
}

/// What the system itself says of the window at one moment.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct HostWindow {
    /// The top-left corner of the window's frame, in the host's
    /// [`DesktopUnit`]. `None` where the host tells a program no place, as
    /// Wayland does, which is also where a window can be neither placed nor
    /// hidden.
    pub(crate) place: Option<IVec2>,
    /// The size of the window's inside, in its own pixels.
    pub(crate) pixels: UVec2,
    /// The window's scale factor.
    pub(crate) scale: f64,
    /// Whether the window is maximised. Not asked of a fullscreen window,
    /// where the answer means nothing, and `false` there.
    pub(crate) maximised: bool,
    /// Whether the window is minimised; `None` where the host cannot say,
    /// as under Wayland.
    pub(crate) minimised: Option<bool>,
    /// Whether the window is fullscreen.
    pub(crate) fullscreen: bool,
    /// Whether the system has the window on screen, whatever the game last
    /// asked; `None` where the host cannot say, as under Wayland.
    pub(crate) shown: Option<bool>,
    /// The screen the window stands on, where it stands on one.
    pub(crate) screen: Option<HostScreen>,
    /// Every screen the host lists.
    pub(crate) screens: Vec<HostScreen>,
    /// Which of `screens` is the primary one, where the host names one.
    pub(crate) primary: Option<usize>,
}

/// Where the window's remembered state is kept: one small document, read
/// once before the window is made and written while the game runs.
///
/// It deals in strings, as `SettingsStorage` does: what the document holds
/// is `crate::app::window`'s. Unlike settings it is written off the main
/// thread, so that no write ever costs a frame, and a failure to write it
/// is nothing a player is told of: [`Self::take_failure`] gives the reason
/// once, for the log.
pub(crate) trait WindowStateStorage: Send + Sync {
    /// The stored document, or `None` where there is none. `Err` is a file
    /// that is there and cannot be read as one, or no data folder to look
    /// for one in, with the reason: either way the log says the window's
    /// state is not used, and why.
    fn load(&self) -> Result<Option<String>, String>;
    /// Hands `json` over to be written and returns without waiting for it.
    /// Of several documents handed over faster than they can be written,
    /// the last is the one kept.
    fn save(&self, json: String);
    /// Waits until everything handed over has been written or has failed,
    /// for at most `limit`.
    fn flush(&self, limit: Duration);
    /// Why the first write to fail since this was last asked failed.
    fn take_failure(&self) -> Option<String>;
}

/// The unit this host's desktop is measured in: a Mac's points, and pixels
/// everywhere else.
const DESKTOP_UNIT: DesktopUnit = if cfg!(target_os = "macos") {
    DesktopUnit::Points
} else {
    DesktopUnit::Pixels
};

/// What the system says of the window `entity` names, or `None` where winit
/// has no window by that name yet. On the main thread only, where winit's
/// windows live.
fn read(entity: Entity) -> Option<HostWindow> {
    bevy::winit::WINIT_WINDOWS.with_borrow(|windows| {
        let window = windows.get_window(entity)?;
        #[cfg(target_os = "linux")]
        hear_screen_changes(window);
        Some(reading(window))
    })
}

/// Has Xlib turn the X server's RandR events into events, once, where
/// `window` belongs to an X11 session, so that winit reads the screens
/// again when they change: see the module docs. Where libXrandr cannot be
/// loaded it says so once in the log, and the screens stay those read as
/// the game started until something else makes winit read them again. On
/// the main thread only, as [`read`] is.
///
/// The one call, `XRRQueryExtension`, is sound for these reasons, which
/// `docs/SECURITY.md` gives at more length. Its display is the one winit
/// opened for its event loop, lent by winit's own window for as long as
/// the call takes. It runs on the thread winit runs that loop on, since
/// winit's windows are found only there, from the game's frame and never
/// inside a call of winit's into Xlib; and winit called `XInitThreads`
/// before it opened the display, so Xlib locks the display for each of its
/// own calls besides. It asks the server whether it has RandR and records
/// how RandR's events and errors are converted, in libXrandr's list of
/// displays and in Xlib's tables for this one; the only memory of the
/// game's it writes is the two numbers it answers, here two locals. From
/// then on Xlib calls into libXrandr for each RandR event and as the
/// display closes, so libXrandr has to stay loaded for the rest of the run,
/// and does: x11-dl keeps each library it opens in a static of its own,
/// which is never dropped.
#[cfg(target_os = "linux")]
fn hear_screen_changes(window: &Window) {
    use std::sync::Once;
    use winit::raw_window_handle::{HasDisplayHandle, RawDisplayHandle};
    use x11_dl::xrandr::Xrandr;

    static TOLD: Once = Once::new();
    let Ok(handle) = window.display_handle() else {
        return;
    };
    let RawDisplayHandle::Xlib(xlib) = handle.as_raw() else {
        return;
    };
    let Some(display) = xlib.display else {
        return;
    };
    TOLD.call_once(|| {
        let Ok(xrandr) = Xrandr::open() else {
            bevy::log::warn!(
                "libXrandr could not be loaded, so a screen that joins, leaves or changes \
                 while the game runs may not be seen until the next start"
            );
            return;
        };
        let (mut event_base, mut error_base) = (0, 0);
        // SAFETY: see this function's docs.
        unsafe {
            (xrandr.XRRQueryExtension)(display.as_ptr().cast(), &mut event_base, &mut error_base);
        }
    });
}

/// Asks winit to maximise the window `entity` names and then to make it
/// fullscreen on the screen it stands on, where winit has such a window.
fn maximised_and_fullscreen(entity: Entity) {
    bevy::winit::WINIT_WINDOWS.with_borrow(|windows| {
        if let Some(window) = windows.get_window(entity) {
            window.set_maximized(true);
            window.set_fullscreen(Some(Fullscreen::Borderless(window.current_monitor())));
        }
    });
}

/// One reading of `window`: each number asked of winit now, so that the
/// place, the size and the three states belong to the same moment.
fn reading(window: &Window) -> HostWindow {
    let scale = window.scale_factor();
    let pixels = window.inner_size();
    let fullscreen = window.fullscreen().is_some();
    let listed: Vec<MonitorHandle> = window.available_monitors().collect();
    // Under X11 with no monitor listed, winit's primary and current monitor
    // are a 1x1 stand-in that is not in the list: neither is a screen.
    let primary = window
        .primary_monitor()
        .and_then(|primary| listed.iter().position(|monitor| *monitor == primary));
    let screen = window
        .current_monitor()
        .filter(|current| listed.contains(current))
        .map(|current| host_screen(&current));
    HostWindow {
        place: window
            .outer_position()
            .ok()
            .map(|corner| in_desktop_units(DESKTOP_UNIT, IVec2::new(corner.x, corner.y), scale)),
        pixels: UVec2::new(pixels.width, pixels.height),
        scale,
        maximised: !fullscreen && window.is_maximized(),
        minimised: window.is_minimized(),
        fullscreen,
        shown: window.is_visible(),
        screen,
        screens: listed.iter().map(host_screen).collect(),
        primary,
    }
}

/// `monitor` as the game knows a screen.
fn host_screen(monitor: &MonitorHandle) -> HostScreen {
    let (corner, size, scale) = (monitor.position(), monitor.size(), monitor.scale_factor());
    HostScreen {
        origin: in_desktop_units(DESKTOP_UNIT, IVec2::new(corner.x, corner.y), scale),
        pixels: UVec2::new(size.width, size.height),
        scale,
    }
}

/// A corner winit gave as "physical", in `unit`: divided by the `scale` it
/// was multiplied by where the unit is points, and as it is where the unit
/// is pixels. See the module docs.
fn in_desktop_units(unit: DesktopUnit, physical: IVec2, scale: f64) -> IVec2 {
    match unit {
        DesktopUnit::Pixels => physical,
        DesktopUnit::Points => (physical.as_dvec2() / scale).round().as_ivec2(),
    }
}

/// The file the window's remembered state is kept in, beside the settings:
/// see [`NativeWindowStateStorage`].
pub(crate) const WINDOW_STATE_FILE_NAME: &str = "window.json";
/// The most a window state file may hold, checked before it is read and
/// before it is written: 4 KiB, where the longest the document's bounds
/// allow, sixteen screens' arrangements and every choice between them, is
/// 3,445 bytes.
const MAX_WINDOW_STATE_BYTES: usize = 4 * 1024;

/// The storage the game keeps its window's state in.
pub(crate) fn window_state_storage() -> Box<dyn WindowStateStorage> {
    Box::new(NativeWindowStateStorage::user())
}

/// The window's remembered state: `window.json` in the application-data
/// root, beside `controls.json`.
///
/// It is read as the Replay catalog cache is - a link or anything else that
/// is not a regular file is refused, and so is a file over
/// [`MAX_WINDOW_STATE_BYTES`], before a byte of it is read - and written
/// through [`atomic_write`]. It differs from that cache in three ways. It
/// cannot be rebuilt from anything else: it is the only record of what it
/// holds. Nothing about it is ever shown to the player: a file that cannot
/// be read is no file, and a write that fails is a line in the log. And it
/// is written while the game runs, whenever the window comes to rest after
/// a change, a Match included, where the cache is written once, before the
/// game has a window.
///
/// That last is why its writes leave the main thread. An atomic write waits
/// on the disk three times on a Mac and on Linux, for the file and two
/// folders ([`atomic_write`]), and a Replay's took 13 to 17 ms on the one
/// machine it was measured on, a Mac (`docs/ARCHITECTURE.md`, "Replay-save
/// timing"): a frame at 60 a second. So [`Self::save`] only hands the
/// document to a thread of its own, started at the first save, and
/// returns. Documents handed over faster than they are written are not
/// each written: the thread takes everything waiting and writes the last.
/// [`Self::flush`] is for the one moment that has to wait, the game's end,
/// when a write still under way would be lost with the process.
pub(crate) struct NativeWindowStateStorage {
    /// Where the document is, or why there is nowhere to keep one.
    path: Result<PathBuf, String>,
    writer: Mutex<Option<mpsc::Sender<WindowStateJob>>>,
    failure: Arc<Mutex<Option<String>>>,
    /// How the writing thread writes one document: [`write_window_state`],
    /// or in a test one that can be held.
    write: fn(&Path, &str) -> Result<(), String>,
}

/// What the writing thread is sent.
enum WindowStateJob {
    /// A document to write, unless a later one is already waiting.
    Write(String),
    /// A request to be told when everything sent before it is done with.
    Flush(mpsc::Sender<()>),
}

impl NativeWindowStateStorage {
    pub(crate) fn user() -> Self {
        match app_data_dir() {
            Ok(root) => Self::new(root.join(WINDOW_STATE_FILE_NAME)),
            Err(error) => Self::at(Err(error)),
        }
    }

    pub(crate) fn new(path: PathBuf) -> Self {
        Self::at(Ok(path))
    }

    fn at(path: Result<PathBuf, String>) -> Self {
        Self {
            path,
            writer: Mutex::new(None),
            failure: Arc::new(Mutex::new(None)),
            write: write_window_state,
        }
    }

    /// The same storage, writing each document with `write`.
    #[cfg(test)]
    fn writing_with(self, write: fn(&Path, &str) -> Result<(), String>) -> Self {
        Self { write, ..self }
    }

    /// Keeps `reason` as the failure to report, unless an earlier one is
    /// still waiting to be reported.
    fn fail(failure: &Mutex<Option<String>>, reason: String) {
        failure
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get_or_insert(reason);
    }
}

impl WindowStateStorage for NativeWindowStateStorage {
    fn load(&self) -> Result<Option<String>, String> {
        let path = self.path.as_deref().map_err(Clone::clone)?;
        let metadata = match fs::symlink_metadata(path) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(error) => {
                return Err(format!(
                    "Could not inspect the window state at {}: {error}",
                    path.display()
                ));
            }
        };
        if metadata.file_type().is_symlink() || !metadata.is_file() {
            return Err(format!(
                "Window state path {} is not a regular file",
                path.display()
            ));
        }
        if metadata.len() > MAX_WINDOW_STATE_BYTES as u64 {
            return Err(format!(
                "Window state at {} exceeds the {MAX_WINDOW_STATE_BYTES}-byte limit",
                path.display()
            ));
        }
        fs::read_to_string(path).map(Some).map_err(|error| {
            format!(
                "Could not read the window state from {}: {error}",
                path.display()
            )
        })
    }

    fn save(&self, json: String) {
        let path = match &self.path {
            Ok(path) => path,
            Err(error) => return Self::fail(&self.failure, error.clone()),
        };
        if json.len() > MAX_WINDOW_STATE_BYTES {
            return Self::fail(
                &self.failure,
                format!("The window state exceeds the {MAX_WINDOW_STATE_BYTES}-byte limit"),
            );
        }
        let mut writer = self.writer.lock().unwrap_or_else(PoisonError::into_inner);
        if writer.is_none() {
            let (jobs, waiting) = mpsc::channel();
            let (path, failure, write) = (path.clone(), Arc::clone(&self.failure), self.write);
            match thread::Builder::new()
                .name("window state".into())
                .spawn(move || write_window_states(&path, &waiting, &failure, write))
            {
                Ok(_) => *writer = Some(jobs),
                Err(error) => {
                    return Self::fail(
                        &self.failure,
                        format!("Could not start the thread that saves the window state: {error}"),
                    );
                }
            }
        }
        if let Some(jobs) = writer.as_ref()
            && jobs.send(WindowStateJob::Write(json)).is_err()
        {
            // The thread is gone, which only a panic in it explains: the
            // next save starts another.
            *writer = None;
            Self::fail(
                &self.failure,
                "The thread that saves the window state has stopped".into(),
            );
        }
    }

    fn flush(&self, limit: Duration) {
        let writer = self.writer.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(jobs) = writer.as_ref() else {
            return;
        };
        let (done, finished) = mpsc::channel();
        if jobs.send(WindowStateJob::Flush(done)).is_ok() {
            // Either answer ends the wait: done, or not done in time.
            let _ = finished.recv_timeout(limit);
        }
    }

    fn take_failure(&self) -> Option<String> {
        self.failure
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()
    }
}

/// The writing thread: takes everything that is waiting, writes the last
/// document among it, and then answers every flush it took, until the
/// storage that feeds it is dropped.
fn write_window_states(
    path: &Path,
    waiting: &mpsc::Receiver<WindowStateJob>,
    failure: &Mutex<Option<String>>,
    write: fn(&Path, &str) -> Result<(), String>,
) {
    while let Ok(first) = waiting.recv() {
        let mut latest = None;
        let mut flushes = Vec::new();
        for job in std::iter::once(first).chain(waiting.try_iter()) {
            match job {
                WindowStateJob::Write(json) => latest = Some(json),
                WindowStateJob::Flush(done) => flushes.push(done),
            }
        }
        if let Some(json) = latest
            && let Err(error) = write(path, &json)
        {
            NativeWindowStateStorage::fail(failure, error);
        }
        for done in flushes {
            // Nobody is waiting any longer once the flush has timed out.
            let _ = done.send(());
        }
    }
}

/// Writes one window state document, making the application-data root
/// where it is not there yet. Something that is not a regular file at the
/// document's path is left as it is and reported.
fn write_window_state(path: &Path, json: &str) -> Result<(), String> {
    let parent = path
        .parent()
        .ok_or_else(|| format!("Invalid window state path {}", path.display()))?;
    fs::create_dir_all(parent).map_err(|error| {
        format!(
            "Could not create the window state's directory {}: {error}",
            parent.display()
        )
    })?;
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.file_type().is_symlink() || !metadata.is_file() => {
            return Err(format!(
                "Window state path {} is not a regular file",
                path.display()
            ));
        }
        Ok(_) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => {
            return Err(format!(
                "Could not inspect the window state at {}: {error}",
                path.display()
            ));
        }
    }
    atomic_write(path, json).map_err(|error| {
        format!(
            "Could not save the window state to {}: {error}",
            path.display()
        )
    })
}

/// How a desktop lets the game remember its window. On a Mac and on Windows
/// the window's place comes back, and a window remembered maximised or
/// fullscreen is made so again before the game shows it. A Mac's fullscreen
/// is entered from a maximised window for that, and where the maximise
/// does not arrive the Mac shows the fullscreen window itself, as its own
/// animation into fullscreen ends; on Windows winit's maximise of a hidden
/// window has it on screen for a moment
/// (`crate::app::window::memory::restore` has what was seen of both). On
/// Linux the desktop places every window, and neither state can come before
/// the window appears: under X11 a window manager ignores a maximise asked
/// of a window not yet mapped and winit keeps a fullscreen back until the
/// window is visible, and under Wayland a window cannot be hidden at all.
/// So there each state is asked for as the window appears.
pub(crate) fn window_memory_host() -> WindowMemoryHost {
    let (place, maximised, fullscreen) = if cfg!(target_os = "macos") {
        (
            Some(DESKTOP_UNIT),
            StateReturn::BeforeShown,
            StateReturn::ShownByTheSystem,
        )
    } else if cfg!(target_os = "windows") {
        (
            Some(DESKTOP_UNIT),
            StateReturn::BeforeShown,
            StateReturn::BeforeShown,
        )
    } else {
        (None, StateReturn::AsShown, StateReturn::AsShown)
    };
    WindowMemoryHost {
        read,
        maximised_and_fullscreen,
        place,
        maximised,
        fullscreen,
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::super::native::unique_root;
    use super::*;

    /// A Mac's screens share points and not winit's "physical" numbers: a
    /// window at point (1800, 100) on a screen of scale 1 and a screen of
    /// scale 2 whose points run from 0 to 1710 are apart in points, where
    /// the second's "physical" rectangle, 0 to 3420, would hold the first's
    /// "physical" corner.
    #[test]
    fn a_macs_places_are_brought_back_to_points() {
        let points = |x, y, scale| in_desktop_units(DesktopUnit::Points, IVec2::new(x, y), scale);
        assert_eq!(points(1800, 100, 1.0), IVec2::new(1800, 100));
        assert_eq!(points(3420, 2214, 2.0), IVec2::new(1710, 1107));
        assert_eq!(points(-3840, -200, 2.0), IVec2::new(-1920, -100));
        // The same point reads the same whichever screen's scale carried
        // it, which is what makes points the unit to compare in.
        assert_eq!(points(600, 80, 1.0), points(1200, 160, 2.0));
    }

    /// Pixels are one space already, whatever the scale.
    #[test]
    fn pixels_are_left_as_they_are() {
        for scale in [1.0, 1.25, 1.5, 2.0] {
            assert_eq!(
                in_desktop_units(DesktopUnit::Pixels, IVec2::new(-7, 1403), scale),
                IVec2::new(-7, 1403)
            );
        }
    }

    const DOCUMENT: &str =
        r#"{"version":1,"width":1280,"height":800,"maximised":false,"fullscreen":false}"#;

    const LIMIT: Duration = Duration::from_secs(10);

    /// With no document there is none to load, and no folder is made by
    /// looking. A saved document is on disk once the flush returns, in a
    /// folder made for it, and loads back as it was written, with nothing
    /// else left beside it.
    #[test]
    fn a_saved_document_is_on_disk_when_the_flush_returns() {
        let root = unique_root("go-together-window-state");
        let storage = NativeWindowStateStorage::new(root.join(WINDOW_STATE_FILE_NAME));
        assert_eq!(storage.load(), Ok(None));
        assert!(!root.exists(), "loading makes nothing");
        // A flush with nothing saved has nothing to wait for.
        storage.flush(LIMIT);

        storage.save(DOCUMENT.into());
        storage.flush(LIMIT);
        assert_eq!(
            fs::read_to_string(root.join(WINDOW_STATE_FILE_NAME)).unwrap(),
            DOCUMENT
        );
        assert_eq!(storage.load(), Ok(Some(DOCUMENT.into())));
        assert_eq!(storage.take_failure(), None);
        let beside: Vec<_> = fs::read_dir(&root)
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        assert_eq!(beside, [WINDOW_STATE_FILE_NAME]);
        fs::remove_dir_all(root).unwrap();
    }

    /// Of documents handed over faster than they are written, the last is
    /// the one on disk after a flush, and a later one replaces it whole.
    #[test]
    fn the_last_document_handed_over_is_the_one_kept() {
        let root = unique_root("go-together-window-state-latest");
        let storage = NativeWindowStateStorage::new(root.join(WINDOW_STATE_FILE_NAME));
        let wide = |width: u32| DOCUMENT.replace("1280", &width.to_string());
        for width in 1100..1200 {
            storage.save(wide(width));
        }
        storage.flush(LIMIT);
        assert_eq!(storage.load(), Ok(Some(wide(1199))));
        storage.save(wide(1040));
        storage.flush(LIMIT);
        assert_eq!(storage.load(), Ok(Some(wide(1040))));
        assert_eq!(storage.take_failure(), None);
        fs::remove_dir_all(root).unwrap();
    }

    /// Saving hands the document over and returns. With the writing
    /// thread held, three saves return and nothing is on disk yet; let go,
    /// the thread takes everything waiting and writes the last. So the file
    /// is the third document, written once or twice (the thread may have
    /// taken the first before the others came) and never once for each.
    #[test]
    fn a_save_never_waits_for_the_write() {
        static HOLD: Mutex<()> = Mutex::new(());
        static WRITES: AtomicUsize = AtomicUsize::new(0);
        fn held_write(path: &Path, json: &str) -> Result<(), String> {
            let _held = HOLD.lock().unwrap_or_else(PoisonError::into_inner);
            WRITES.fetch_add(1, Ordering::SeqCst);
            write_window_state(path, json)
        }
        let root = unique_root("go-together-window-state-held");
        let path = root.join(WINDOW_STATE_FILE_NAME);
        let storage = NativeWindowStateStorage::new(path.clone()).writing_with(held_write);
        let wide = |width: u32| DOCUMENT.replace("1280", &width.to_string());
        let held = HOLD.lock().unwrap_or_else(PoisonError::into_inner);
        for width in [1100, 1200, 1300] {
            storage.save(wide(width));
        }
        assert!(
            !path.exists(),
            "nothing is written while the thread is held"
        );
        drop(held);
        storage.flush(LIMIT);
        assert_eq!(storage.load(), Ok(Some(wide(1300))));
        assert!(WRITES.load(Ordering::SeqCst) < 3, "not once for each");
        assert_eq!(storage.take_failure(), None);
        fs::remove_dir_all(root).unwrap();
    }

    /// A link where the document should be is neither read nor written
    /// through: the file it points at is not loaded, and a save leaves both
    /// the link and that file as they were and gives the reason, once. The
    /// control is the same save beside it, to a path with no link.
    #[cfg(unix)]
    #[test]
    fn a_link_is_neither_read_nor_written_through() {
        let root = unique_root("go-together-window-state-link");
        fs::create_dir_all(&root).unwrap();
        let elsewhere = root.join("elsewhere.json");
        fs::write(&elsewhere, DOCUMENT).unwrap();
        let path = root.join(WINDOW_STATE_FILE_NAME);
        std::os::unix::fs::symlink(&elsewhere, &path).unwrap();

        let storage = NativeWindowStateStorage::new(path.clone());
        let refused = storage.load().unwrap_err();
        assert!(refused.contains("not a regular file"), "{refused}");
        storage.save(DOCUMENT.replace("1280", "1500"));
        storage.flush(LIMIT);
        let failure = storage.take_failure().expect("the reason");
        assert!(failure.contains("not a regular file"), "{failure}");
        assert_eq!(storage.take_failure(), None, "given once");
        assert!(
            fs::symlink_metadata(&path)
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert_eq!(fs::read_to_string(&elsewhere).unwrap(), DOCUMENT);

        let plain = NativeWindowStateStorage::new(root.join("plain.json"));
        plain.save(DOCUMENT.replace("1280", "1500"));
        plain.flush(LIMIT);
        assert_eq!(plain.take_failure(), None);
        assert_eq!(plain.load(), Ok(Some(DOCUMENT.replace("1280", "1500"))));
        fs::remove_dir_all(root).unwrap();
    }

    /// A folder where the document should be is refused the same way, and
    /// is still a folder afterwards.
    #[test]
    fn a_folder_at_the_documents_path_is_refused() {
        let root = unique_root("go-together-window-state-folder");
        let path = root.join(WINDOW_STATE_FILE_NAME);
        fs::create_dir_all(&path).unwrap();
        let storage = NativeWindowStateStorage::new(path.clone());
        let refused = storage.load().unwrap_err();
        assert!(refused.contains("not a regular file"), "{refused}");
        storage.save(DOCUMENT.into());
        storage.flush(LIMIT);
        let failure = storage.take_failure().expect("the reason");
        assert!(failure.contains("not a regular file"), "{failure}");
        assert!(path.is_dir());
        fs::remove_dir_all(root).unwrap();
    }

    /// A file over the limit is refused by its size, before it is read; one
    /// of exactly the limit is read. A document over the limit is not
    /// written either.
    #[test]
    fn a_document_over_the_limit_is_neither_read_nor_written() {
        let root = unique_root("go-together-window-state-size");
        fs::create_dir_all(&root).unwrap();
        let path = root.join(WINDOW_STATE_FILE_NAME);
        let storage = NativeWindowStateStorage::new(path.clone());
        let padded = |bytes: usize| format!("{DOCUMENT}{}", " ".repeat(bytes - DOCUMENT.len()));

        fs::write(&path, padded(MAX_WINDOW_STATE_BYTES + 1)).unwrap();
        let refused = storage.load().unwrap_err();
        assert!(refused.contains("exceeds"), "{refused}");
        fs::write(&path, padded(MAX_WINDOW_STATE_BYTES)).unwrap();
        assert_eq!(storage.load(), Ok(Some(padded(MAX_WINDOW_STATE_BYTES))));

        storage.save(padded(MAX_WINDOW_STATE_BYTES + 1));
        storage.flush(LIMIT);
        let failure = storage.take_failure().expect("the reason");
        assert!(failure.contains("exceeds"), "{failure}");
        assert_eq!(storage.load(), Ok(Some(padded(MAX_WINDOW_STATE_BYTES))));
        // The control: at the limit it is written.
        storage.save(padded(MAX_WINDOW_STATE_BYTES).replace("1280", "1281"));
        storage.flush(LIMIT);
        assert_eq!(storage.take_failure(), None);
        assert!(storage.load().unwrap().unwrap().contains("1281"));
        fs::remove_dir_all(root).unwrap();
    }

    /// A file that is not text is a reason, not a panic.
    #[test]
    fn a_file_that_is_not_text_is_refused() {
        let root = unique_root("go-together-window-state-bytes");
        fs::create_dir_all(&root).unwrap();
        let path = root.join(WINDOW_STATE_FILE_NAME);
        fs::write(&path, [0xff, 0xfe, 0x00, 0x80]).unwrap();
        let refused = NativeWindowStateStorage::new(path).load().unwrap_err();
        assert!(refused.contains("Could not read"), "{refused}");
        fs::remove_dir_all(root).unwrap();
    }

    /// With no data folder to be found, nothing is loaded and nothing kept,
    /// and both give the reason.
    #[test]
    fn with_no_data_folder_nothing_is_kept() {
        let storage = NativeWindowStateStorage::at(Err("no home is set".into()));
        assert_eq!(storage.load(), Err("no home is set".into()));
        storage.save(DOCUMENT.into());
        storage.flush(LIMIT);
        assert_eq!(storage.take_failure().as_deref(), Some("no home is set"));
    }

    /// The host this build runs on: its place comes back on a Mac and on
    /// Windows, in that desktop's unit, and nowhere else; and neither state
    /// waits for the window to be shown where the window can be hidden.
    #[test]
    fn the_host_keeps_a_place_where_the_game_places_its_window() {
        let host = window_memory_host();
        let placed = cfg!(any(target_os = "macos", target_os = "windows"));
        assert_eq!(host.place, placed.then_some(DESKTOP_UNIT));
        assert_eq!(host.maximised == StateReturn::BeforeShown, placed);
        assert_eq!(host.maximised == StateReturn::AsShown, !placed);
        assert_eq!(host.fullscreen == StateReturn::AsShown, !placed);
        assert_eq!(
            host.fullscreen == StateReturn::ShownByTheSystem,
            cfg!(target_os = "macos")
        );
    }
}
