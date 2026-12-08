//! Remembering the window while the game runs: what is read, what counts
//! as the player's doing, and when the document is written.
//!
//! [`WindowMemory`] holds what the game last read from its document, the
//! host's way of reading the window and the storage the document goes to.
//! Once the window has opened it is armed ([`WindowMemory::arm`]), and from
//! then on [`remember_the_window`] reads the window from the system once
//! every [`SAMPLE_EVERY`] and hands the reading to
//! [`WindowMemory::sample`], and un-maximises the window where the tracker
//! asks it to: the one thing the tracker ever does to the window.
//!
//! This module says when the window has come to rest, on which screen and
//! in which states, and whose doing that rest was. What a rest writes is
//! `super::rest`'s: one screen's arrangement, and the choice between
//! screens it makes.
//!
//! # Coming to rest
//!
//! Nothing is written at the first reading of a change. The window comes
//! to rest in one of two ways:
//!
//! - **An ordinary window** has settled when a reading of it, its size,
//!   place and screen together, has stood unchanged for [`SETTLE`], and
//!   [`SETTLE`] has passed since either flag last changed. A reading is of
//!   the ordinary window only when all of this holds: the window is
//!   neither maximised, fullscreen nor minimised; it has a size; it does
//!   not cover its whole screen; and it stands on a listed screen. A window
//!   that covers its screen is left out because a fullscreen window covers
//!   it on most screens, and under X11 winit reports a fullscreen the
//!   window manager entered by itself as an ordinary window. A Mac's
//!   animation into and out of fullscreen is kept out by the standing
//!   still: winit changes its answer at one end of the animation, and on a
//!   screen with a camera housing a fullscreen window stops below it and
//!   covers less than the whole screen, but nothing in an animation stands
//!   unchanged for a second. The wait after a flag's change holds the same
//!   thing a second time, and at the game's end, where nothing can stand
//!   and be waited for, [`CLOSING_GUARD`] holds it.
//! - **A state** has come to rest when the two flags, as the game holds
//!   them, and the window's screen have stood for [`SETTLE`], whatever the
//!   window's frame does meanwhile.
//!
//! The window's **screen** is the listed screen holding most of it
//! (`super::fit`, "The screen a window is on"), with the window's turn
//! among the screens alike it; under X11 the primary screen, and whether
//! the window stands on one alike it; under Wayland the one arrangement
//! that belongs to no screen. A window that lies on no listed screen
//! stands on none, and nothing of it is written.
//!
//! The **flags** as the game holds them are what the system last said of
//! each while it could be asked:
//!
//! - **Fullscreen**, when the system's answer flips.
//! - **Maximised**, when the system's answer flips, read only while the
//!   window is not fullscreen and not within [`SETTLE`] of a change of
//!   fullscreen, since a fullscreen window answers this either way, and by
//!   winit's source a window on a Mac's way out of fullscreen may answer
//!   maximised. macOS 26.6.2 gave no such reading by either way out, even
//!   where filming the screen held the way out for a second and a half
//!   (2026-12-05): by the game's key the reading went in one frame to the
//!   ordinary window, and by the green button it reached the ordinary
//!   frame while still saying fullscreen. So a maximise beneath a
//!   fullscreen is held through it.
//!
//! # Only what the player does
//!
//! Nothing the opening itself does is written. Arming takes the opening's
//! own results as the starting point on the screen it opened on, with
//! whatever the system shows of the window as the opening ends, and a rest
//! is written only where it is the player's doing (`super::rest`). A window
//! the opening fitted to its own screen leaves the document as it was but
//! for the order of use, and one opened on a screen with no arrangement,
//! from the one used last, leaves it exactly as it was, so that each
//! screen's own arrangement is still there when the window can stand there
//! again; so does a state that could not be entered, and so does a first
//! run nobody touched, which writes no document at all. (Under X11 and
//! Wayland the window is on screen while a remembered state is still
//! awaited, so a fullscreen key pressed in that time is part of the
//! starting point too, and is not written.)
//!
//! A state the opening asked for and that had not arrived when the tracker
//! was armed is the opening's own when it does arrive, and is not written.
//! A fullscreen the opening saw arrive and that is gone within [`SETTLE`] of
//! the arming was the system's to refuse and not the player's to leave: a
//! Mac whose screen was locked put the hidden window at the fullscreen
//! frame for 19 ms and took it back (2026-12-05).
//!
//! Where the opening knew the ordinary window (`super::restore`), that is
//! the starting point. Where it did not, the first settled reading on the
//! screen the window opened on, at the turn it opened at among screens
//! alike, becomes it unwritten if the window has been in neither state
//! since it opened, and is written if it has: a first run's window that
//! opened maximised and was then dragged out of it is where the player put
//! it. So on a first run, and under X11 and Wayland at a start that enters
//! no state, a move or a resize begun before the window has stood for
//! [`SETTLE`] - within about a second and a quarter of its appearing - is
//! taken with the starting point and not written where it comes to rest on
//! that screen at that turn; one that comes to rest on another screen, or
//! at another turn among screens alike, is a carry or a use, and is
//! written. And where the opening entered a
//! remembered state before it could read the window, as it does under X11
//! and Wayland, the first settled reading on the way out of that state
//! becomes the starting point, unwritten: it is the size the desktop gives
//! a window the player has not touched, which under a tiling window manager
//! is the tile's (i3 gave 1916x1008 where 1040x900 was asked for, on
//! 2026-12-05), and under a compositor that never saw the window ordinary
//! may be a size of the compositor's own (labwc 0.7.1 gave 640x480, the
//! same day).
//!
//! **A maximise of the opening's own is not the player's either.** On a
//! Mac the opening maximises the window for itself as its way into a
//! remembered fullscreen, and asks for the maximise back while the window
//! is fullscreen (`super::restore`), which winit carries out as fullscreen
//! is first left. That maximise is the opening's until [`TAKING_BACK`],
//! two seconds, has passed since fullscreen last changed and a reading
//! clear of fullscreen shows the window no longer maximised. Until then
//! nothing is read of maximised, nor of the ordinary window, at the game's
//! end as well, where the fullscreen the player left is written alone,
//! over the screen's own window or, where it has none, the filling
//! (`super::rest`). A fullscreen comes to rest under the mark
//! as it would without it, with the maximise not among its states. The
//! two seconds count from the first reading in which winit no longer says
//! fullscreen: by the green button that is the end of the system's way
//! out, by the game's own key its beginning. Where the fullscreen never
//! came, they count from the arming, the opening having asked for the
//! maximise back already. Where the window is still maximised when they
//! are over, the game asks the system to un-maximise it, once
//! ([`WindowMemory::take_unmaximise`], carried out by
//! [`remember_the_window`]), and writes nothing; a maximise still the
//! opening's when fullscreen is entered again is judged at the next way
//! out, whenever that comes. On macOS 26 the maximise was gone at the end
//! of every first way out, so the game's own asking is held by its tests
//! and has not been seen on a Mac.
//!
//! The price, on any Mac, is that a maximise the player makes within those
//! two seconds is taken back too, once, and not written. And on a macOS
//! that left the opening's maximise standing, a window dragged within them
//! would no longer be maximised when they end, and its maximised size at
//! the place it was dragged to would be written as the player's ordinary
//! window: no such macOS was seen, and nothing here keeps the maximised
//! size to tell the two apart.
//!
//! A maximise a first run made for itself, on a screen too small for its
//! window, is the opening's too, and is not written by itself. But it is
//! among the states the game holds, so where the player then changes a
//! state alone, the screen's two states are written with it, and the screen
//! keeps opening maximised (`super::rest`). Not where that screen has an
//! arrangement of its own that the start did not open, as where a
//! remembered window too large to draw opened a first run
//! (`super::restore`): there the maximise is never among the states held
//! ([`Opened::maximise_its_own`]). A state the player changes alone writes
//! the screen's two states without it, a rest in it after leaving a
//! fullscreen writes neither, and it stands until the window is seen out of
//! it, or in it on another screen than it last rested on, where it is a
//! maximise held. One asked for and not yet seen is given up as the
//! window's own screen leaves, as any state the opening waits for is.
//!
//! **A change in the list of screens is the system's doing, and so is what
//! happens to the window with it.** Any change in the list - a screen
//! unplugged or plugged in, its resolution or scale changed, another made
//! primary - makes the window's next rest the system's: it becomes the
//! starting point on its screen, and nothing is written. The settling
//! counts afresh from the change, so for a window nobody moves that rest
//! comes a second after it; for one the system has put on no listed
//! screen, whenever it stands on one again. What the window does after
//! that rest is the player's, but for one thing. Where the change put the
//! window in its state where it rests - the window's own screen left, and
//! the system carried it in its state to another, or a screen joined and
//! the window was first read on it within [`SETTLE`] of its joining, at
//! another turn among screens alike, on one whose corner moved or newly in
//! a state, as when the system enters a state again on a screen that came
//! back - the ordinary window the player first comes to on leaving that
//! state is the system's too, since it is the window the system put beneath
//! the state; a second change in the list before that rest leaves it so.
//! The game never brings an arrangement back while it runs, so a screen
//! unplugged while the game is open takes the window to another unwritten,
//! and the arrangement of the screen that went is there when it comes back
//! at the next start. The list is read while the window is minimised too,
//! when nothing else is. Where the window's own screen left - under X11,
//! where the primary screen changed or any screen left, and under Wayland
//! where any screen left - a state the opening still waited for is given
//! up. And since the next rest is the system's, a state the player left
//! that had not come to rest when the list changed stays kept for its
//! screen.
//!
//! **Under X11 the running game sees no change in the list until winit
//! reads it again.** The screens are read through winit, and winit 0.30.13
//! keeps the list it read first under X11 until something makes it read the
//! list again: an output switched off, a changed resolution and another
//! output made primary were all seen at the next start, and not before
//! (seen under Xvfb and under sway's Xwayland, 2026-12-06; no cable was
//! pulled). winit lists every output that has a mode, whether or not a
//! monitor is connected to it, so a monitor unplugged where nothing
//! switches its output off may stay listed at the next start too (read in
//! winit's source and not tried). On a desktop that runs an XSETTINGS
//! manager, one already running as the game starts, a change of its
//! settings makes winit read the list again (read in winit's source and not
//! tried); no setup the game was tried on runs one, and whether a desktop
//! changes those settings as its screens change is not seen. So under X11
//! the game reads the screens as it starts, and until the list is read
//! again what the window does after such a change is the player's, written
//! to the arrangement of the screen that was primary at the start and
//! measured against the screens listed then. The rules for X11 above are
//! written, and tested, for a list that changes, and apply from the moment
//! the list is read again.
//!
//! How long the system is given is therefore one rest. A move it makes
//! within [`SETTLE`] of the change is its own, and one made later than that
//! is taken as the player's. No system was seen to take that long. macOS
//! 26.6.2 moved the window in the same reading as the change in the list,
//! at every unplugging and plugging-in tried (2026-12-05). Windows 11, in a
//! virtual machine whose second display was switched off and on, moved it
//! 30 to 809 ms after the change (2026-12-05 and 2026-12-07), the longest a
//! maximise given back as the display returned, which its "Remember window
//! locations based on monitor connection" does; no cable was pulled from a
//! Windows machine. With Windows 11's "Minimize windows when a monitor is
//! disconnected" on, it minimised the window as its display left instead of
//! moving it (2026-12-07), and a minimised window is never read (below). A
//! longer wait would take a player's own drag onto a screen just plugged in
//! for the system's, which is the likelier case, and as it is, a player who
//! moves the window in the same moment as the system has to move it once
//! more for the move to count.
//!
//! A minimised window is never read: while the system says the window is
//! minimised nothing is taken from it, flags included, since Windows
//! reports a minimised window at no size, far off every screen and not
//! maximised (seen on 2026-12-07: 0 by 0 at (-32000,-32000); what followed
//! was not, since the game ends when minimised in the virtual machine it
//! was seen in), and it counts as on the screen it last rested on. An
//! ordinary window still settling as the window is first seen minimised is
//! taken then, without having settled, as it is at the game's end and under
//! the same guard: a window moved and minimised straight away is remembered
//! where it was moved to.
//!
//! # When the document is written
//!
//! At each rest that changes it, by handing it to the storage, which on a
//! desktop writes it on a thread of its own
//! (`crate::platform::WindowStateStorage`): what the main thread pays at a
//! reading of a window at rest is the document's serialising, at most
//! 3,445 bytes, and where it changed, the handing over. A drag or a resize
//! is a run of readings that differ, so nothing is written until it has
//! ended and [`SETTLE`] has passed. A window maximised or put fullscreen
//! before its new size or place has stood for [`SETTLE`] keeps the older
//! ordinary window in the document, since the last reading before a state
//! may be of a window on its way there, as a drag to a screen's top edge
//! is. Leaving the state in the same run writes the newer one.
//!
//! The game's end is the one place the main thread waits for a write. A
//! close request - the close button, Alt-F4 - leaves one more frame, and
//! [`remember_the_window_as_it_closes`] reads the window a last time in
//! it. That last reading decides what is still to write:
//!
//! - An ordinary window, with no flag changed within [`CLOSING_GUARD`] and
//!   no maximise of the opening's still held, is taken without waiting for
//!   it to settle, for the screen the reading names: a carry, where that
//!   is another than the window last rested on.
//! - A state entered or left that has not come to rest is written only
//!   where the reading names the screen the window last rested on: that
//!   screen's two states as the game holds them, and not the window
//!   itself. A minimised window counts as on the screen it last rested on.
//! - Where the reading names another screen, nothing is written for
//!   either.
//!
//! Then it waits up to [`FLUSH_LIMIT`] for the writing to finish. A quit
//! that runs no frame, as Command-Q on a Mac, reaches the same through
//! `Drop`, with the last reading taken in place of a new one: the tracker
//! keeps that reading's screen, flags and ordinary window for it.
//!
//! A game that is killed has what was written before, which lacks at most
//! what the player changed in its last moments: a change that came to rest
//! less than [`SETTLE`] plus [`SAMPLE_EVERY`] before, a second and a
//! quarter, an ordinary window and a state entered or left alike, or whose
//! write was still under way; and where a Mac leaves a fullscreen the game
//! opened in, about three and a quarter seconds after the key, since
//! nothing of the window is read until [`TAKING_BACK`] has passed. That is
//! the price of writing a state only once it has come to rest: a state
//! written at its first reading would be written for whichever screen that
//! reading caught the window on, and a window carried between screens in
//! its state, or on its way into one, is caught there mid-way. A quit is
//! not a kill: the close writes what was pending.

use std::time::Duration;

use bevy::ecs::system::NonSendMarker;
use bevy::prelude::*;
use bevy::window::{PrimaryWindow, WindowCloseRequested};

use super::fit::{self, HostKind};
use super::remembered::{Arrangements, ScreenKind, ScreenMark, ScreenUsed};
use super::rest::{self, Rests, States};
use crate::platform::{
    HostScreen, HostWindow, WINDOW_STATE_FILE_NAME, WindowMemoryHost, WindowStateStorage,
};

/// How often the window is read from the system: four times a second.
pub(crate) const SAMPLE_EVERY: Duration = Duration::from_millis(250);

/// How long a reading must stand unchanged before the window counts as at
/// rest, and how long after a flag last changed an ordinary window is
/// taken: a second, longer than any pause in a drag worth keeping, and
/// than a Mac's animation out of fullscreen ran unfilmed, 0.53 to 0.55 s,
/// or the first way out of a fullscreen the opening entered from its own
/// maximise, 0.86 to 0.93 s (macOS 26.6.2, 2026-12-05). Filming the screen
/// held most ways out for 1.52 to 1.55 s, and the game's frames stopped for
/// about a second of it, so that nothing was read in that second: see the
/// module docs.
pub(crate) const SETTLE: Duration = Duration::from_secs(1);

/// How long after a flag last changed a reading of the ordinary window is
/// taken at the game's end without having settled: two seconds, twice
/// [`SETTLE`], since there is no later reading to correct it.
pub(crate) const CLOSING_GUARD: Duration = Duration::from_secs(2);

/// How long after fullscreen is left a maximise of the opening's own is
/// given to go by itself before the game takes it back, and nothing of the
/// window is read: two seconds, counted as the module docs say. The
/// system's way out of fullscreen and the un-maximise after it took 0.86 to
/// 0.93 s together where they were measured (macOS 26.6.2, 2026-12-05), and
/// a request made while that way out is still running would land in the
/// middle of it.
pub(crate) const TAKING_BACK: Duration = Duration::from_secs(2);

/// How long the game's end waits for the document's last write: two
/// seconds, where a write of this kind - a Replay's, put in place of the
/// file before it and waited for on the disk - was measured at 13 to
/// 17 ms (`docs/ARCHITECTURE.md`, "Replay-save timing").
pub(crate) const FLUSH_LIMIT: Duration = Duration::from_secs(2);

/// The ordinary window as one reading shows it, and the screen it stands
/// on as the document knows screens.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Ordinary {
    /// Its size, and its place from its screen's corner where the host
    /// keeps a place.
    pub(crate) window: rest::Window,
    /// Its screen, where the reading shows one.
    pub(crate) on: Option<ScreenUsed>,
}

/// What became of a state the opening could have asked for.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) enum Asked {
    /// The opening did not ask for it.
    #[default]
    No,
    /// It was asked for and had not been seen when the opening ended.
    Awaited,
    /// It was asked for and seen.
    Entered,
}

/// How the window opened, for the tracker to start from.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Opened {
    /// The ordinary window as the opening left it, where it knows: beneath
    /// a maximised or fullscreen window too.
    pub(crate) ordinary: Option<Ordinary>,
    /// Whether `ordinary` is only what the opening asked for, on a host
    /// where it entered a state before the window could be read: the
    /// window the system then gives on the way out of that state is the
    /// system's own, and no change the player made.
    pub(crate) ordinary_unread: bool,
    pub(crate) maximised: Asked,
    pub(crate) fullscreen: Asked,
    /// Whether the opening maximised the window for itself, as its way
    /// into a remembered fullscreen, and asked for that back beneath the
    /// fullscreen: `maximised` then says [`Asked::No`], and a window still
    /// maximised once fullscreen has been left is the opening's doing.
    pub(crate) borrowed_maximise: bool,
    /// The index in the document of the screen whose own arrangement
    /// opened, where one did: the start counts as a use of it.
    pub(crate) own: Option<usize>,
    /// Under Wayland, the size the opening asked for: a state the player
    /// changes alone is written over it until they size the window.
    pub(crate) asked: Option<UVec2>,
    /// Whether the reading `ordinary` was taken from measures the window
    /// on another screen than the one the opening planned it for, as where
    /// most of a window placed across two lies on the other: that window
    /// is known there, but it is not one the opening fitted there.
    pub(crate) off_its_screen: bool,
    /// Whether the maximise asked for is a first run's, on a screen with
    /// an arrangement of its own that did not open: the opening's own, and
    /// never among the states held, so `maximised` says what became of it
    /// but nothing of it is written. It stands until the window is seen
    /// out of it, or in it on another screen.
    pub(crate) maximise_its_own: bool,
}

/// What has become of a maximise the opening borrowed
/// ([`Opened::borrowed_maximise`]).
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
enum Borrowed {
    /// There is none, or it is gone.
    #[default]
    No,
    /// The window may still be maximised beneath its fullscreen.
    Held,
    /// The window was still maximised [`TAKING_BACK`] after fullscreen was
    /// left, and the game has asked the system to un-maximise it.
    AskedBack,
}

/// What has become of a maximise that is the opening's own
/// ([`Opened::maximise_its_own`]).
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
enum ItsOwn {
    /// There is none, or it is gone.
    #[default]
    No,
    /// It was asked for and has not been seen.
    Coming,
    /// It has been seen, and the window has not been seen out of it since.
    Standing,
}

/// What the tracker knows once the window has opened.
#[derive(Debug)]
struct Tracker {
    /// When the window is next read.
    next_sample: Duration,
    /// When it was last read, minimised or not.
    last_sample: Duration,
    /// What the system last said of each flag, while it could be asked:
    /// the states as the game holds them.
    seen: States,
    /// The states the opening asked for that have not been seen yet.
    awaited: States,
    /// When fullscreen last changed.
    fullscreen_changed: Option<Duration>,
    /// When either flag last changed.
    flag_changed: Option<Duration>,
    /// The ordinary window as the latest readings show it, and since when
    /// they have shown it so.
    settling: Option<(Ordinary, Duration)>,
    /// The window in a state as the latest readings show it, its flags and
    /// its screen, and since when they have stood.
    standing: Option<(States, Option<ScreenUsed>, Duration)>,
    /// The screens the system last listed and which of them was primary,
    /// once a reading has listed them.
    screens: Option<(Vec<HostScreen>, Option<usize>)>,
    /// The screens that joined the list within [`SETTLE`], each with when
    /// it joined: a window first read on one of them within [`SETTLE`] of
    /// its joining was put there by the system.
    joined: Vec<(ScreenMark, Duration)>,
    /// The screen the last reading showed the window on, and the ordinary
    /// window it showed, if it was of one: what the game's end goes by
    /// where it has no frame to read in.
    last_on: Option<ScreenUsed>,
    /// The corner of the listed screen the last reading showed the window
    /// on, where the host keeps a place: a screen alike another can be told
    /// from it by its corner alone. `None` at the arming and while the
    /// window is minimised.
    last_corner: Option<IVec2>,
    last_ordinary: Option<Ordinary>,
    /// A maximise the opening borrowed, until it is seen gone.
    borrowed: Borrowed,
    /// A maximise that is the opening's own, until it is seen gone.
    its_own: ItsOwn,
    /// Until when a fullscreen the opening saw arrive may still turn out
    /// not to have: one reading at the fullscreen frame was its arrival,
    /// and one gone within [`SETTLE`] of the arming is not the player's
    /// leaving it.
    opening_fullscreen_until: Option<Duration>,
    /// Where the window last came to rest, and what each rest writes.
    rests: Rests,
}

/// The line for the log when the document is not used, for `reason`.
pub(crate) fn not_used(reason: &str) -> String {
    format!(
        "The window's remembered state ({WINDOW_STATE_FILE_NAME}) is not used, and the window \
         opens as on a first run: {reason}"
    )
}

/// The window's memory: what the document held, and what has changed since.
/// See the module docs.
#[derive(Resource)]
pub(crate) struct WindowMemory {
    host: WindowMemoryHost,
    storage: Box<dyn WindowStateStorage>,
    /// What the document held when the game started, where it was usable.
    saved: Option<Arrangements>,
    /// The document as the game last knew or wrote it; one with no
    /// arrangement where there was none.
    record: Arrangements,
    /// The document's text as last read or handed to the storage.
    written: String,
    /// Whether the window has opened: the tracker is started once.
    opened: bool,
    tracker: Option<Tracker>,
    /// Whether the window is to be un-maximised, for whoever holds the
    /// window to carry out ([`Self::take_unmaximise`]).
    unmaximise: bool,
    /// Whether a failed write has been handed over for the log
    /// ([`Self::take_failure`]): once a run.
    failure_taken: bool,
}

impl WindowMemory {
    /// The memory for `host`, read from `storage`, and where a document was
    /// there and could not be used, why, for the log.
    pub(crate) fn load(
        host: WindowMemoryHost,
        storage: Box<dyn WindowStateStorage>,
    ) -> (Self, Option<String>) {
        let read = storage.load().and_then(|json| match json {
            Some(json) => Arrangements::from_json(&json).map(Some),
            None => Ok(None),
        });
        let (saved, warning) = match read {
            Ok(saved) => (saved, None),
            Err(reason) => (None, Some(not_used(&reason))),
        };
        let record = saved.clone().unwrap_or_default();
        let memory = Self {
            host,
            storage,
            saved,
            written: record.to_json(),
            record,
            opened: false,
            tracker: None,
            unmaximise: false,
            failure_taken: false,
        };
        (memory, warning)
    }

    /// Gives up the document read at the start as one the game cannot
    /// use after all, before the window has opened: from here the start is
    /// a first run's, and the document on disk stays as it is until the
    /// player changes the window.
    pub(crate) fn forget_the_document(&mut self) {
        if !self.opened {
            self.saved = None;
            self.record = Arrangements::default();
            self.written = self.record.to_json();
        }
    }

    /// The host's way of remembering.
    pub(crate) fn host(&self) -> WindowMemoryHost {
        self.host
    }

    /// What the document held when the game started.
    pub(crate) fn saved(&self) -> Option<&Arrangements> {
        self.saved.as_ref()
    }

    /// Whether the window has opened, and the tracker been started.
    pub(crate) fn has_opened(&self) -> bool {
        self.opened
    }

    /// Whether the window is being read: from its opening to the game's
    /// end.
    pub(crate) fn is_armed(&self) -> bool {
        self.tracker.is_some()
    }

    /// One reading of the window `entity` names, from the host, with the
    /// screens outside the document's bounds left out
    /// ([`fit::within_bounds`]).
    pub(crate) fn read(&self, entity: Entity) -> Option<HostWindow> {
        (self.host.read)(entity).map(fit::within_bounds)
    }

    /// The screen `reading` shows the window on, as the document knows
    /// screens: on a host that keeps a place, the listed screen holding
    /// most of the window ([`fit::screen_to_keep`]), with the window's turn
    /// among screens alike; under X11 the primary screen, and whether the
    /// window stands on one alike it; under Wayland the one arrangement that
    /// belongs to no screen. `None` where the window lies on no listed
    /// screen.
    fn on<'a>(&self, reading: &'a HostWindow) -> Option<(ScreenUsed, Option<&'a HostScreen>)> {
        let size = logical(reading);
        let holding = |unit| {
            reading.place.and_then(|corner| {
                fit::screen_to_keep(unit, corner, size, reading.scale, &reading.screens)
            })
        };
        let mark = |screen: &HostScreen| ScreenMark::of(screen.pixels, screen.scale);
        match HostKind::of(self.host.place, reading.place) {
            HostKind::Placed(unit) => {
                let index = holding(unit)?;
                let screen = &reading.screens[index];
                let on = ScreenUsed {
                    kind: ScreenKind::Placed,
                    mark: Some(mark(screen)),
                    turn: fit::turn_of(&reading.screens, index),
                    on_its_screen: true,
                };
                Some((on, Some(screen)))
            }
            HostKind::Centred => {
                let primary = reading
                    .primary
                    .and_then(|index| reading.screens.get(index))
                    .or(reading.screens.first())?;
                let measured = holding(crate::platform::DesktopUnit::Pixels)
                    .map(|index| mark(&reading.screens[index]));
                let on = ScreenUsed {
                    kind: ScreenKind::X11,
                    mark: Some(mark(primary)),
                    turn: 0,
                    on_its_screen: measured == Some(mark(primary)),
                };
                Some((on, None))
            }
            HostKind::Unplaced => Some((
                ScreenUsed {
                    kind: ScreenKind::Wayland,
                    mark: None,
                    turn: 0,
                    on_its_screen: true,
                },
                None,
            )),
        }
    }

    /// The ordinary window `reading` shows, as it would be kept, whether or
    /// not the reading is of an ordinary window: its logical size, its
    /// place from its screen's corner where the host keeps one, and its
    /// screen ([`Self::on`]).
    pub(crate) fn as_kept(&self, reading: &HostWindow) -> Ordinary {
        let on = self.on(reading);
        let place = on
            .and_then(|(_, screen)| screen)
            .zip(reading.place)
            .map(|(screen, corner)| corner - screen.origin);
        Ordinary {
            window: rest::Window {
                size: logical(reading),
                place,
            },
            on: on.map(|(on, _)| on),
        }
    }

    /// The ordinary window `reading` shows, or `None` where the reading is
    /// not of an ordinary window, or is of one the game could not use: one
    /// on no listed screen, or on a host that keeps a place, with none.
    fn ordinary_in(&self, reading: &HostWindow) -> Option<Ordinary> {
        if reading.maximised || reading.fullscreen || reading.minimised == Some(true) {
            return None;
        }
        if reading.pixels.x == 0 || reading.pixels.y == 0 {
            return None;
        }
        if let Some(screen) = reading.screen
            && reading.pixels.x >= screen.pixels.x
            && reading.pixels.y >= screen.pixels.y
        {
            return None;
        }
        let kept = self.as_kept(reading);
        if kept.on.is_none() || (self.host.place.is_some() && kept.window.place.is_none()) {
            return None;
        }
        Some(kept)
    }

    /// Starts the tracker `now`, real time into the run, from how the
    /// window `opened` and what the system says of it as the opening ends.
    /// Nothing is recorded but the start itself, as a use of the screen
    /// whose own arrangement opened: see the module docs. Once only: the
    /// tracker is not started again after the game's end has stopped it.
    pub(crate) fn arm(&mut self, now: Duration, opened: Opened, reading: Option<&HostWindow>) {
        if self.opened {
            return;
        }
        self.opened = true;
        let fullscreen = opened.fullscreen == Asked::Entered
            || reading.is_some_and(|reading| reading.fullscreen);
        let fullscreen_awaited = opened.fullscreen == Asked::Awaited && !fullscreen;
        // A fullscreen window says nothing of maximised, so there the
        // opening's own word is all there is.
        let maximised = if fullscreen || fullscreen_awaited {
            opened.maximised == Asked::Entered
        } else {
            opened.maximised == Asked::Entered || reading.is_some_and(|reading| reading.maximised)
        };
        // A maximise that is the opening's own is followed apart, and is
        // never among the states held.
        let its_own = match (opened.maximise_its_own, maximised) {
            (false, _) => ItsOwn::No,
            (true, true) => ItsOwn::Standing,
            (true, false) => ItsOwn::Coming,
        };
        let maximised = maximised && its_own == ItsOwn::No;
        let seen = States {
            maximised,
            fullscreen,
        };
        let on = opened
            .ordinary
            .and_then(|ordinary| ordinary.on)
            .or_else(|| {
                reading
                    .and_then(|reading| self.on(reading))
                    .map(|(on, _)| on)
            });
        let window = opened.ordinary.map(|ordinary| ordinary.window);
        self.tracker = Some(Tracker {
            next_sample: now,
            last_sample: now,
            seen,
            awaited: States {
                maximised: opened.maximised != Asked::No && !maximised && its_own == ItsOwn::No,
                fullscreen: fullscreen_awaited,
            },
            // Where the fullscreen a maximise was borrowed for had not come,
            // the opening has already asked for that maximise back: the
            // tracker's wait before asking again runs from here.
            fullscreen_changed: (opened.borrowed_maximise && fullscreen_awaited).then_some(now),
            flag_changed: None,
            settling: None,
            standing: None,
            screens: reading.map(|reading| (reading.screens.clone(), reading.primary)),
            joined: Vec::new(),
            last_on: on,
            last_corner: None,
            last_ordinary: None,
            borrowed: if opened.borrowed_maximise {
                Borrowed::Held
            } else {
                Borrowed::No
            },
            its_own,
            opening_fullscreen_until: (opened.fullscreen == Asked::Entered).then_some(now + SETTLE),
            rests: Rests::start(
                on,
                window,
                seen,
                opened.ordinary_unread,
                opened.asked,
                !opened.off_its_screen,
            ),
        });
        if let Some(own) = opened.own
            && self.record.started_on(own)
        {
            self.keep();
        }
    }

    /// Whether the window is to be un-maximised now, once: `true` where a
    /// maximise the opening borrowed outlived the fullscreen it was
    /// borrowed for. See the module docs.
    pub(crate) fn take_unmaximise(&mut self) -> bool {
        std::mem::take(&mut self.unmaximise)
    }

    /// Whether the window is due to be read `now`.
    pub(crate) fn sample_due(&self, now: Duration) -> bool {
        self.tracker
            .as_ref()
            .is_some_and(|tracker| now >= tracker.next_sample)
    }

    /// Takes one reading of the window, made `now`. See the module docs.
    pub(crate) fn sample(&mut self, now: Duration, reading: &HostWindow) {
        let Some(tracker) = self.tracker.as_mut() else {
            return;
        };
        tracker.next_sample = now + SAMPLE_EVERY;
        tracker.last_sample = now;
        self.take_the_screens(now, reading);
        if reading.minimised == Some(true) {
            // What was settling as the window was minimised is taken now,
            // as at the game's end: there may be no later reading of it.
            // Only on the first such sample, since `settling` is empty
            // from here until the window is back.
            let Some(tracker) = self.tracker.as_mut() else {
                return;
            };
            tracker.standing = None;
            tracker.last_ordinary = None;
            tracker.last_on = tracker.rests.rested();
            tracker.last_corner = None;
            let guarded = tracker.guarded(now);
            if let Some((ordinary, _)) = tracker.settling.take()
                && !guarded
            {
                self.rest_ordinary(ordinary);
            }
            return;
        }
        let seen_before = self.tracker.as_ref().map(|tracker| tracker.seen);
        self.take_the_flags(now, reading);
        let (on, corner) = match self.on(reading) {
            Some((on, screen)) => (Some(on), screen.map(|screen| screen.origin)),
            None => (None, None),
        };
        let ordinary = self.ordinary_in(reading);
        let connected = self.connected();
        let Some(tracker) = self.tracker.as_mut() else {
            return;
        };
        let before = std::mem::replace(&mut tracker.last_on, on);
        let corner_before = std::mem::replace(&mut tracker.last_corner, corner);
        // A screen alike the window's own is found by its size and scale
        // alone: the system put the window on a joined screen only where
        // the reading moved, onto another screen, to another turn among
        // screens alike, or onto a screen whose corner is not the last
        // one's, or where the window went from neither state into one. The
        // corner also counts a join that lays the window's own screen out
        // again, and the state counts the player entering a state just as a
        // screen alike joins: the game can tell neither from the system's
        // doing. The state counts where the corner cannot: an alike screen
        // coming back as the main or primary one on the left takes the
        // desktop's corner the other held while it was away, at the same
        // turn.
        let moved = before.map(|before| (before.mark, before.turn))
            != on.map(|on| (on.mark, on.turn))
            || corner_before
                .zip(corner)
                .is_some_and(|(before, now)| before != now);
        let entered = seen_before.is_some_and(|before| !before.any()) && tracker.seen.any();
        let on_a_joined_screen = (moved || entered)
            && tracker.joined.iter().any(|&(joined, at)| {
                now.saturating_sub(at) <= SETTLE && on.is_some_and(|on| on.mark == Some(joined))
            });
        if on_a_joined_screen {
            tracker.rests.systems_put_it();
        }
        // The opening's own maximise is its own on the screen the window
        // last rested on alone: the window maximised on another, carried
        // there by the player or the system, is in a maximise held. Screens
        // alike share one arrangement, so a maximise at another turn among
        // them, as where one joins or leaves on the left, is still its own.
        let where_it_was = |on: Option<ScreenUsed>| on.map(|on| (on.kind, on.mark));
        let in_its_own = tracker.its_own == ItsOwn::Standing
            && reading.maximised
            && !reading.fullscreen
            && on.is_some();
        let elsewhere = tracker
            .rests
            .rested()
            .is_some_and(|rested| where_it_was(Some(rested)) != where_it_was(on));
        if in_its_own && elsewhere {
            tracker.its_own = ItsOwn::No;
            tracker.seen.maximised = true;
            tracker.flag_changed = Some(now);
        }
        let ordinary = ordinary.filter(|_| !tracker.holding_the_mark(now));
        tracker.last_ordinary = ordinary;
        let settled =
            |from: Option<Duration>| from.is_none_or(|from| now.saturating_sub(from) >= SETTLE);
        if let Some(ordinary) = ordinary {
            tracker.standing = None;
            let since = match tracker.settling {
                Some((settling, since)) if settling == ordinary => since,
                _ => now,
            };
            tracker.settling = Some((ordinary, since));
            if settled(Some(since)) && settled(tracker.flag_changed) {
                self.rest_ordinary(ordinary);
            }
            return;
        }
        tracker.settling = None;
        let seen = tracker.seen;
        // Under the mark too: the states seen never hold the borrowed
        // maximise, so a rest there is of the fullscreen alone. Nor do they
        // hold the opening's own: a rest in it is a rest in neither state,
        // which writes both where one was held at the last rest, as where
        // the player left a fullscreen entered from it.
        let in_its_own = tracker.its_own == ItsOwn::Standing && reading.maximised;
        if !(seen.any() || in_its_own) || on.is_none() {
            tracker.standing = None;
            return;
        }
        let since = match tracker.standing {
            Some((states, standing_on, since)) if states == seen && standing_on == on => since,
            _ => now,
        };
        tracker.standing = Some((seen, on, since));
        if let Some(on) = on
            && settled(Some(since))
        {
            tracker
                .rests
                .in_state(on, seen, &mut self.record, &connected);
            self.keep();
        }
    }

    /// The marks of the screens last listed: those connected now.
    fn connected(&self) -> Vec<ScreenMark> {
        self.tracker
            .as_ref()
            .and_then(|tracker| tracker.screens.as_ref())
            .map(|(screens, _)| fit::marks_of(screens))
            .unwrap_or_default()
    }

    /// An ordinary window came to rest: see `super::rest`.
    fn rest_ordinary(&mut self, ordinary: Ordinary) {
        let connected = self.connected();
        let Some((tracker, on)) = self.tracker.as_mut().zip(ordinary.on) else {
            return;
        };
        tracker
            .rests
            .ordinary(on, ordinary.window, &mut self.record, &connected);
        self.keep();
    }

    /// Reads the list of screens from `reading`, made `now`. What the
    /// system does to the window as a screen leaves or joins is its doing,
    /// not the player's: see the module docs.
    fn take_the_screens(&mut self, now: Duration, reading: &HostWindow) {
        let wayland = HostKind::of(self.host.place, reading.place) == HostKind::Unplaced;
        let Some(tracker) = self.tracker.as_mut() else {
            return;
        };
        let unchanged = tracker.screens.as_ref().is_some_and(|(screens, primary)| {
            *screens == reading.screens && *primary == reading.primary
        });
        if unchanged {
            return;
        }
        if let Some((before, primary_before)) = tracker.screens.as_ref() {
            // Any change in the list makes the window's next rest the
            // system's, and the settling counts afresh.
            tracker.rests.systems_next();
            tracker.settling = None;
            tracker.standing = None;
            // Where the window's own screen left, a state the opening still
            // waited for is given up.
            let count = |screens: &[HostScreen], mark: ScreenMark| {
                screens
                    .iter()
                    .filter(|screen| ScreenMark::of(screen.pixels, screen.scale) == mark)
                    .count()
            };
            let fewer = |mark| count(&reading.screens, mark) < count(before, mark);
            let more = |mark: &ScreenMark| count(&reading.screens, *mark) > count(before, *mark);
            // Each join is kept with its own time until SETTLE has passed,
            // so a second change soon after does not hide it.
            tracker
                .joined
                .retain(|&(_, at)| now.saturating_sub(at) <= SETTLE);
            for mark in fit::marks_of(&reading.screens).into_iter().filter(more) {
                tracker.joined.push((mark, now));
            }
            let primary_mark = |screens: &[HostScreen], primary: Option<usize>| {
                primary
                    .and_then(|index| screens.get(index))
                    .or(screens.first())
                    .map(|screen| ScreenMark::of(screen.pixels, screen.scale))
            };
            let on = tracker.last_on.or(tracker.rests.rested());
            let left = match on.map(|on| on.kind) {
                Some(ScreenKind::Placed) => on.and_then(|on| on.mark).is_some_and(fewer),
                // Under X11, where the document knows the window only by
                // the primary screen, a change of the primary screen is the
                // window's own screen leaving, and so is any screen leaving.
                // winit 0.30.13 shows the running game neither under X11
                // until it reads the list again (the module docs), so this
                // is for when it does, and for a winit that shows them.
                // Under Wayland, where the game is told nothing of the
                // window's screen and winit names no primary one, any
                // screen leaving is, and nothing else: a screen joining at
                // the head of the list is not.
                _ => {
                    let primary_changed = !wayland
                        && primary_mark(before, *primary_before)
                            != primary_mark(&reading.screens, reading.primary);
                    primary_changed || fit::marks_of(before).into_iter().any(fewer)
                }
            };
            if left {
                tracker.awaited = States::default();
                if tracker.its_own == ItsOwn::Coming {
                    tracker.its_own = ItsOwn::No;
                }
                tracker.rests.systems_put_it();
            }
        }
        tracker.screens = Some((reading.screens.clone(), reading.primary));
    }

    /// Reads the two flags from `reading`. A state the opening asked for
    /// that arrives, and a fullscreen of the opening's that falls away, are
    /// part of the starting point; the borrowed maximise is followed and
    /// taken back. See the module docs.
    fn take_the_flags(&mut self, now: Duration, reading: &HostWindow) {
        let Some(tracker) = self.tracker.as_mut() else {
            return;
        };
        if reading.fullscreen != tracker.seen.fullscreen {
            tracker.seen.fullscreen = reading.fullscreen;
            tracker.fullscreen_changed = Some(now);
            tracker.flag_changed = Some(now);
            let the_openings_falls_away = !reading.fullscreen
                && tracker
                    .opening_fullscreen_until
                    .is_some_and(|until| now < until);
            if reading.fullscreen && tracker.awaited.fullscreen {
                tracker.awaited.fullscreen = false;
                tracker.rests.openings_fullscreen(true);
            } else if the_openings_falls_away {
                tracker.rests.openings_fullscreen(false);
            }
        }
        let clear_of_fullscreen = !reading.fullscreen
            && tracker
                .fullscreen_changed
                .is_none_or(|changed| now.saturating_sub(changed) >= SETTLE);
        if clear_of_fullscreen && tracker.borrowed != Borrowed::No {
            // The maximise the opening borrowed: nothing of it is the
            // player's, and nothing is read of maximised until it is gone.
            let long_enough = tracker
                .fullscreen_changed
                .is_none_or(|changed| now.saturating_sub(changed) >= TAKING_BACK);
            // Only once the system has had the whole wait: on a Mac that
            // leaves the maximise standing, the game's own way out shows
            // the window neither fullscreen nor maximised until the
            // maximise comes back at its end.
            if !reading.maximised && long_enough {
                tracker.borrowed = Borrowed::No;
            } else if reading.maximised && tracker.borrowed == Borrowed::Held && long_enough {
                tracker.borrowed = Borrowed::AskedBack;
                self.unmaximise = true;
            }
        } else if clear_of_fullscreen && tracker.its_own != ItsOwn::No {
            // The maximise that is the opening's own: never held, so the
            // states seen do not change as it comes or goes, though the
            // window seen out of it is a flag's change all the same.
            if reading.maximised {
                tracker.its_own = ItsOwn::Standing;
            } else if tracker.its_own == ItsOwn::Standing {
                tracker.its_own = ItsOwn::No;
                tracker.flag_changed = Some(now);
            }
        } else if clear_of_fullscreen && reading.maximised != tracker.seen.maximised {
            tracker.seen.maximised = reading.maximised;
            tracker.flag_changed = Some(now);
            if reading.maximised && tracker.awaited.maximised {
                tracker.awaited.maximised = false;
                tracker.rests.openings_maximise();
            }
        }
    }

    /// Hands the document to the storage where it differs from what was
    /// last read or handed over.
    fn keep(&mut self) {
        let json = self.record.to_json();
        if json != self.written {
            self.storage.save(json.clone());
            self.written = json;
        }
    }

    /// The game's end, `now`: with a last `reading` where there is a frame
    /// to take one in, and from the last one taken where there is not.
    /// Records what is still to record, waits for the document's last
    /// write, and stops the tracker. See the module docs.
    pub(crate) fn close(&mut self, now: Option<Duration>, reading: Option<&HostWindow>) {
        let Some(tracker) = self.tracker.as_ref() else {
            return;
        };
        let now = now.unwrap_or(tracker.last_sample);
        match reading {
            // A minimised window counts as on the screen it last rested
            // on. The list is read all the same, as at every sample.
            Some(reading) if reading.minimised == Some(true) => {
                self.take_the_screens(now, reading);
                if let Some(tracker) = self.tracker.as_mut() {
                    tracker.last_ordinary = None;
                    tracker.last_on = tracker.rests.rested();
                }
            }
            Some(reading) => {
                self.take_the_screens(now, reading);
                self.take_the_flags(now, reading);
                let (on, ordinary) = (
                    self.on(reading).map(|(on, _)| on),
                    self.ordinary_in(reading),
                );
                if let Some(tracker) = self.tracker.as_mut() {
                    tracker.last_on = on;
                    tracker.last_ordinary = ordinary;
                }
            }
            None => {}
        }
        let connected = self.connected();
        if let Some(tracker) = self.tracker.as_mut() {
            let guarded = tracker.guarded(now) || tracker.holding_the_mark(now);
            match tracker.last_ordinary {
                Some(ordinary) if !guarded => self.rest_ordinary(ordinary),
                // Under the mark too: the states the game holds never
                // include the borrowed maximise, so what is pending is the
                // flag the player left, over the screen's own window or,
                // where it has none, the filling.
                _ => {
                    let (on, seen) = (tracker.last_on, tracker.seen);
                    tracker
                        .rests
                        .unrested_states(on, seen, &mut self.record, &connected);
                    self.keep();
                }
            }
        }
        self.tracker = None;
        self.storage.flush(FLUSH_LIMIT);
    }

    /// Why a write of the document failed, for the log: the first failure
    /// of the run, once. A folder that cannot be written fails every
    /// write, and one line says so.
    pub(crate) fn take_failure(&mut self) -> Option<String> {
        if self.failure_taken {
            return None;
        }
        let failure = self.storage.take_failure();
        self.failure_taken = failure.is_some();
        failure
    }

    /// The document as the game last knew or wrote it.
    #[cfg(test)]
    pub(crate) fn record(&self) -> &Arrangements {
        &self.record
    }
}

/// A reading's size in logical pixels.
fn logical(reading: &HostWindow) -> UVec2 {
    (reading.pixels.as_dvec2() / reading.scale)
        .round()
        .as_uvec2()
}

impl Drop for WindowMemory {
    /// A quit that runs no frame, as Command-Q on a Mac, still drops the
    /// game's resources: what is still to record is recorded from the last
    /// reading taken, and the last write is waited for. Whether that write
    /// failed is not asked: nothing runs after this to log it, so a
    /// failure at such a quit leaves no line.
    fn drop(&mut self) {
        self.close(None, None);
    }
}

impl Tracker {
    /// Whether a reading of the ordinary window made `now` is too close
    /// to a flag's change to be taken without having settled: within
    /// [`CLOSING_GUARD`] of it.
    fn guarded(&self, now: Duration) -> bool {
        self.flag_changed
            .is_some_and(|changed| now.saturating_sub(changed) < CLOSING_GUARD)
    }

    /// Whether a maximise the opening borrowed may still be on its way
    /// back, `now`: within [`TAKING_BACK`] of fullscreen's last change,
    /// where nothing is read of the ordinary window either.
    fn holding_the_mark(&self, now: Duration) -> bool {
        self.borrowed == Borrowed::Held
            && self
                .fullscreen_changed
                .is_none_or(|changed| now.saturating_sub(changed) < TAKING_BACK)
    }
}

/// Writes to the log why a write of the document failed, where one has:
/// once a run ([`WindowMemory::take_failure`]).
fn log_a_failed_write(memory: &mut WindowMemory) {
    if let Some(failure) = memory.take_failure() {
        warn!(
            "The window's state was not saved, and the window may open as it did this time: \
             {failure}"
        );
    }
}

/// Reads the window once every [`SAMPLE_EVERY`] from the moment the
/// tracker is armed, un-maximises it where the tracker takes back a
/// maximise of the opening's own ([`WindowMemory::take_unmaximise`]), and
/// logs a write that failed. winit's windows live on the main thread, so
/// this runs there.
pub(crate) fn remember_the_window(
    mut windows: Query<(Entity, &mut Window), With<PrimaryWindow>>,
    mut memory: ResMut<WindowMemory>,
    time: Res<Time<Real>>,
    _main_thread: NonSendMarker,
) {
    let now = time.elapsed();
    if !memory.sample_due(now) {
        return;
    }
    if let Ok((entity, mut window)) = windows.single_mut()
        && let Some(reading) = memory.read(entity)
    {
        memory.sample(now, &reading);
        if memory.take_unmaximise() {
            window.set_maximized(false);
        }
    }
    log_a_failed_write(&mut memory);
}

/// On a request to close the primary window, reads it a last time and
/// waits for the document's last write ([`WindowMemory::close`]), and logs
/// that write's failure: the tracker has stopped by then, so nothing later
/// would. The window is still the system's in the frame its close is asked
/// for.
pub(crate) fn remember_the_window_as_it_closes(
    mut requests: MessageReader<WindowCloseRequested>,
    windows: Query<Entity, With<PrimaryWindow>>,
    mut memory: ResMut<WindowMemory>,
    time: Res<Time<Real>>,
    _main_thread: NonSendMarker,
) {
    let Ok(entity) = windows.single() else {
        return;
    };
    if requests
        .read()
        .filter(|request| request.window == entity)
        .count()
        == 0
    {
        return;
    }
    if memory.is_armed() {
        let reading = memory.read(entity);
        memory.close(Some(time.elapsed()), reading.as_ref());
        log_a_failed_write(&mut memory);
    }
}

/// An in-memory storage and scripted readings, for tests of the window's
/// memory here and in `super::restore`.
#[cfg(test)]
pub(crate) mod testing {
    use std::cell::{Cell, RefCell};
    use std::sync::{Arc, Mutex};

    use super::*;
    use crate::platform::{DesktopUnit, HostScreen, StateReturn};

    /// What a load answers: the document's text, nothing where there is no
    /// document, or why it could not be read.
    type Loaded = Result<Option<String>, String>;

    /// A storage that keeps what it is handed, in order.
    #[derive(Clone, Default)]
    pub(crate) struct Kept {
        pub(crate) held: Arc<Mutex<Option<Loaded>>>,
        pub(crate) saves: Arc<Mutex<Vec<String>>>,
        pub(crate) flushes: Arc<Mutex<Vec<Duration>>>,
        pub(crate) failure: Arc<Mutex<Option<String>>>,
    }

    impl Kept {
        /// A storage holding `json` as its document.
        pub(crate) fn holding(json: &str) -> Self {
            let kept = Self::default();
            *kept.held.lock().unwrap() = Some(Ok(Some(json.into())));
            kept
        }

        /// A storage whose document cannot be read, for `reason`.
        pub(crate) fn unreadable(reason: &str) -> Self {
            let kept = Self::default();
            *kept.held.lock().unwrap() = Some(Err(reason.into()));
            kept
        }

        /// Every document saved so far, read back.
        pub(crate) fn documents(&self) -> Vec<Arrangements> {
            self.saves
                .lock()
                .unwrap()
                .iter()
                .map(|json| Arrangements::from_json(json).expect("a document that reads back"))
                .collect()
        }

        /// What every document saved so far holds for the screen used
        /// last.
        pub(crate) fn saved(&self) -> Vec<UsedLast> {
            self.documents().iter().map(UsedLast::of).collect()
        }
    }

    /// The arrangement a document holds for the screen used last, and that
    /// screen: what a start with that screen alone connected opens.
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub(crate) struct UsedLast {
        pub(crate) size: UVec2,
        /// From the screen's corner.
        pub(crate) place: Option<IVec2>,
        pub(crate) maximised: bool,
        pub(crate) fullscreen: bool,
        pub(crate) screen: Option<ScreenMark>,
    }

    impl UsedLast {
        /// What `document` holds for the screen used last.
        pub(crate) fn of(document: &Arrangements) -> Self {
            let index = document.used_last().expect("a document with a window");
            let known = document.screen(index);
            let arrangement = known.arrangement.expect("the arrangement used last");
            Self {
                size: arrangement.size,
                place: arrangement.place,
                maximised: arrangement.maximised,
                fullscreen: arrangement.fullscreen,
                screen: known.mark,
            }
        }

        /// What the document `json` holds for the screen used last.
        pub(crate) fn of_json(json: &str) -> Self {
            Self::of(&Arrangements::from_json(json).expect("a usable document"))
        }
    }

    impl WindowStateStorage for Kept {
        fn load(&self) -> Result<Option<String>, String> {
            self.held.lock().unwrap().clone().unwrap_or(Ok(None))
        }

        fn save(&self, json: String) {
            self.saves.lock().unwrap().push(json);
        }

        fn flush(&self, limit: Duration) {
            self.flushes.lock().unwrap().push(limit);
        }

        fn take_failure(&self) -> Option<String> {
            self.failure.lock().unwrap().take()
        }
    }

    thread_local! {
        /// What the scripted host says of the window, on this test's thread.
        static READING: RefCell<Option<HostWindow>> = const { RefCell::new(None) };
        /// How often the scripted host was asked for a maximised window
        /// and fullscreen over it at once, on this test's thread.
        static BOTH_AT_ONCE: Cell<u32> = const { Cell::new(0) };
    }

    /// Sets what the scripted host says of the window from now on.
    pub(crate) fn system_shows(reading: Option<HostWindow>) {
        READING.with_borrow_mut(|shown| *shown = reading);
    }

    /// Changes what the scripted host says of the window.
    pub(crate) fn system_changes(change: impl FnOnce(&mut HostWindow)) {
        READING.with_borrow_mut(|shown| change(shown.as_mut().expect("a window to change")));
    }

    fn scripted(_window: Entity) -> Option<HostWindow> {
        READING.with_borrow(Clone::clone)
    }

    fn scripted_both(_window: Entity) {
        BOTH_AT_ONCE.set(BOTH_AT_ONCE.get() + 1);
    }

    /// How often the scripted host was asked for a maximised window and
    /// fullscreen over it at once, since this was last asked.
    pub(crate) fn both_asked_at_once() -> u32 {
        BOTH_AT_ONCE.replace(0)
    }

    /// A host read from the script, keeping a place in `place` and
    /// returning both states as `states`.
    pub(crate) fn host(place: Option<DesktopUnit>, states: StateReturn) -> WindowMemoryHost {
        WindowMemoryHost {
            read: scripted,
            maximised_and_fullscreen: scripted_both,
            place,
            maximised: states,
            fullscreen: states,
        }
    }

    /// One 2560x1440 screen at a scale of 1, at the origin.
    pub(crate) fn one_screen() -> HostScreen {
        HostScreen {
            origin: IVec2::ZERO,
            pixels: UVec2::new(2560, 1440),
            scale: 1.0,
        }
    }

    /// An ordinary window of `size` pixels at `place`, on [`one_screen`].
    pub(crate) fn window_at(place: (i32, i32), size: (u32, u32)) -> HostWindow {
        HostWindow {
            place: Some(IVec2::new(place.0, place.1)),
            pixels: UVec2::new(size.0, size.1),
            scale: 1.0,
            maximised: false,
            minimised: Some(false),
            fullscreen: false,
            shown: None,
            screen: Some(one_screen()),
            screens: vec![one_screen()],
            primary: Some(0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::remembered::Arrangement;
    use super::testing::*;
    use super::*;
    use crate::platform::{DesktopUnit, StateReturn};

    const WINDOWS: Option<DesktopUnit> = Some(DesktopUnit::Pixels);

    fn secs(seconds: f32) -> Duration {
        Duration::from_secs_f32(seconds)
    }

    /// What the game knows [`one_screen`] by.
    fn mark() -> Option<ScreenMark> {
        Some(ScreenMark::of(UVec2::new(2560, 1440), 1.0))
    }

    /// What the game knows [`television`] by.
    fn the_televisions() -> Option<ScreenMark> {
        Some(ScreenMark::of(UVec2::new(3840, 2160), 1.5))
    }

    /// The screen known by `mark`, on a host that keeps a place, as the
    /// only one of its size and scale.
    fn placed(mark: Option<ScreenMark>) -> Option<ScreenUsed> {
        Some(ScreenUsed {
            kind: ScreenKind::Placed,
            mark,
            turn: 0,
            on_its_screen: true,
        })
    }

    /// Under X11, the primary screen [`one_screen`], with the window on it.
    fn under_x11() -> Option<ScreenUsed> {
        Some(ScreenUsed {
            kind: ScreenKind::X11,
            mark: mark(),
            turn: 0,
            on_its_screen: true,
        })
    }

    /// A second screen to the right of [`one_screen`], larger and denser.
    fn television() -> HostScreen {
        HostScreen {
            origin: IVec2::new(2560, 0),
            pixels: UVec2::new(3840, 2160),
            scale: 1.5,
        }
    }

    /// `reading` on a desktop that lists both screens.
    fn with_both(reading: HostWindow) -> HostWindow {
        HostWindow {
            screens: vec![one_screen(), television()],
            ..reading
        }
    }

    /// `reading`, with the window on the television.
    fn on_the_television(reading: HostWindow) -> HostWindow {
        HostWindow {
            scale: 1.5,
            screen: Some(television()),
            ..with_both(reading)
        }
    }

    /// A memory on a host that keeps a place, over `kept`.
    fn memory(kept: &Kept) -> WindowMemory {
        let (memory, warning) = WindowMemory::load(
            host(WINDOWS, StateReturn::BeforeShown),
            Box::new(kept.clone()),
        );
        assert_eq!(warning, None);
        memory
    }

    /// Feeds `reading` to `memory` every [`SAMPLE_EVERY`] from `from` for
    /// `over`, as the system would, and answers when it stopped.
    fn stand(
        memory: &mut WindowMemory,
        reading: &HostWindow,
        from: Duration,
        over: Duration,
    ) -> Duration {
        let mut now = from;
        while now <= from + over {
            assert!(memory.sample_due(now));
            memory.sample(now, reading);
            now += SAMPLE_EVERY;
        }
        now
    }

    /// One arrangement, on [`one_screen`]: an ordinary window of 1200 by
    /// 800 at (300, 200) from its corner.
    const SAVED: &str = r#"{"version":1,"screens":[{"kind":"placed","width":2560,"height":1440,"scale":1000,"turn":0,"used":1,"size":[1200,800],"place":[300,200],"maximised":false,"fullscreen":false}]}"#;

    /// The same under X11, where the primary screen keeps no place.
    const SAVED_UNDER_X11: &str = r#"{"version":1,"screens":[{"kind":"x11","width":2560,"height":1440,"scale":1000,"used":1,"size":[1200,800],"maximised":false,"fullscreen":false,"on_its_screen":true}]}"#;

    fn saved_ordinary() -> Ordinary {
        Ordinary {
            window: rest::Window {
                size: UVec2::new(1200, 800),
                place: Some(IVec2::new(300, 200)),
            },
            on: placed(mark()),
        }
    }

    /// What the document read at the start holds for the screen used last.
    fn saved_last(memory: &WindowMemory) -> UsedLast {
        UsedLast::of(memory.saved().expect("a saved document"))
    }

    /// The arrangement `document` holds for the screen known by `mark`, on
    /// a host that keeps a place.
    fn arranged(document: &Arrangements, mark: Option<ScreenMark>) -> Option<Arrangement> {
        document
            .find(ScreenKind::Placed, mark)
            .and_then(|index| document.screen(index).arrangement)
    }

    /// The document is read once, as the game starts; a missing one is no
    /// warning, and one that cannot be read or used is a warning and no
    /// saved window.
    #[test]
    fn the_document_is_read_at_the_start_and_an_unusable_one_is_a_first_run() {
        let whole = memory(&Kept::holding(SAVED));
        assert_eq!(whole.saved(), Arrangements::from_json(SAVED).ok().as_ref());
        assert_eq!(Some(whole.record()), whole.saved());

        let absent = memory(&Kept::default());
        assert_eq!(absent.saved(), None);
        assert_eq!(absent.record(), &Arrangements::default());

        let host = host(WINDOWS, StateReturn::BeforeShown);
        for (kept, expected) in [
            (Kept::holding("{}"), "does not parse"),
            (
                Kept::holding(&SAVED.replace(r#""version":1"#, r#""version":7"#)),
                "version is 7",
            ),
            (Kept::unreadable("a link"), "a link"),
        ] {
            let (memory, warning) = WindowMemory::load(host, Box::new(kept));
            assert_eq!(memory.saved(), None);
            let warning = warning.expect("a warning for the log");
            assert!(warning.contains(expected), "{warning}");
            assert!(warning.contains("as on a first run"), "{warning}");
        }
    }

    /// An opening that ends on the saved window, left alone, writes
    /// nothing however long the game runs; the same window moved is
    /// written once it has stood for [`SETTLE`], and not before.
    #[test]
    fn nothing_is_written_until_the_player_changes_the_window() {
        let kept = Kept::holding(SAVED);
        let mut memory = memory(&kept);
        let opened = window_at((300, 200), (1200, 800));
        memory.arm(
            Duration::ZERO,
            Opened {
                ordinary: Some(saved_ordinary()),
                ..default()
            },
            Some(&opened),
        );
        let now = stand(&mut memory, &opened, Duration::ZERO, secs(30.0));
        assert!(kept.saves.lock().unwrap().is_empty(), "left alone");

        // The control: the player drags the window, and it is written.
        let moved = window_at((500, 260), (1200, 800));
        memory.sample(now, &moved);
        memory.sample(now + SETTLE - SAMPLE_EVERY, &moved);
        assert!(kept.saves.lock().unwrap().is_empty(), "not settled yet");
        memory.sample(now + SETTLE, &moved);
        assert_eq!(
            kept.saved(),
            [UsedLast {
                place: Some(IVec2::new(500, 260)),
                ..saved_last(&memory)
            }]
        );
        // And once: the same reading again is no change.
        stand(&mut memory, &moved, now + SETTLE + SAMPLE_EVERY, secs(5.0));
        assert_eq!(kept.saves.lock().unwrap().len(), 1);
    }

    /// A screen listed at a size or a scale outside the document's bounds,
    /// as a system might list one that is not really there, is neither
    /// known nor chosen over: the document written beside it reads back,
    /// and holds the window's screen alone.
    #[test]
    fn a_screen_listed_outside_the_bounds_is_not_known() {
        for (pixels, scale) in [(UVec2::ZERO, 1.0), (UVec2::new(1920, 1080), 100.0)] {
            let kept = Kept::holding(SAVED);
            let mut memory = memory(&kept);
            let beside = HostScreen {
                origin: IVec2::new(2560, 0),
                pixels,
                scale,
            };
            let listed = |reading: HostWindow| HostWindow {
                screens: vec![one_screen(), beside],
                ..reading
            };
            let resting = listed(window_at((300, 200), (1200, 800)));
            memory.arm(
                Duration::ZERO,
                Opened {
                    ordinary: Some(saved_ordinary()),
                    ..default()
                },
                Some(&resting),
            );
            let now = stand(&mut memory, &resting, Duration::ZERO, secs(3.0));
            let moved = listed(window_at((500, 300), (1200, 800)));
            stand(&mut memory, &moved, now, secs(3.0));
            let documents = kept.documents();
            assert_eq!(documents.len(), 1, "{pixels} at {scale}");
            assert_eq!(documents[0].screens().len(), 1, "{pixels} at {scale}");
        }
    }

    /// A drag is readings that differ: none of them is written, and the
    /// place it ends on is, a second after it ends.
    #[test]
    fn a_drag_is_written_once_when_it_has_ended() {
        let kept = Kept::holding(SAVED);
        let mut memory = memory(&kept);
        memory.arm(
            Duration::ZERO,
            Opened {
                ordinary: Some(saved_ordinary()),
                ..default()
            },
            None,
        );
        let mut now = Duration::ZERO;
        for step in 0..40 {
            memory.sample(
                now,
                &window_at((300 + step * 9, 200 + step * 3), (1200, 800)),
            );
            now += SAMPLE_EVERY;
        }
        assert!(
            kept.saves.lock().unwrap().is_empty(),
            "ten seconds of dragging"
        );
        let end = window_at((300 + 39 * 9, 200 + 39 * 3), (1200, 800));
        stand(&mut memory, &end, now, SETTLE);
        assert_eq!(kept.saved().len(), 1);
        assert_eq!(kept.saved()[0].place, Some(IVec2::new(651, 317)));
    }

    /// An opening that changed the window for itself - on another screen
    /// than the saved one's, cut and centred, and maximised there as a
    /// first run is - is the starting point: nothing of it is written, and
    /// the saved screen's arrangement stands. A state the player then
    /// changes there is written for that screen, over the window the
    /// opening fitted, and with the opening's own maximise, which is the
    /// game's.
    #[test]
    fn what_the_opening_changed_for_itself_is_not_written_back() {
        let laptop_screen = HostScreen {
            origin: IVec2::ZERO,
            pixels: UVec2::new(1366, 768),
            scale: 1.0,
        };
        let the_laptops = Some(ScreenMark::of(laptop_screen.pixels, 1.0));
        let kept = Kept::holding(SAVED);
        let mut memory = memory(&kept);
        let mut laptop = HostWindow {
            screen: Some(laptop_screen),
            screens: vec![laptop_screen],
            ..window_at((0, 0), (1366, 705))
        };
        laptop.maximised = true;
        let fitted = rest::Window {
            size: UVec2::new(1200, 608),
            place: Some(IVec2::new(83, 80)),
        };
        memory.arm(
            Duration::ZERO,
            Opened {
                ordinary: Some(Ordinary {
                    window: fitted,
                    on: placed(the_laptops),
                }),
                maximised: Asked::Entered,
                ..default()
            },
            Some(&laptop),
        );
        let now = stand(&mut memory, &laptop, Duration::ZERO, secs(10.0));
        assert!(kept.saves.lock().unwrap().is_empty());

        // The player goes fullscreen there.
        laptop.fullscreen = true;
        laptop.maximised = false;
        laptop.pixels = UVec2::new(1366, 768);
        let now = stand(&mut memory, &laptop, now, secs(5.0));
        let written = kept.documents();
        assert_eq!(written.len(), 1);
        assert_eq!(
            kept.saved()[0],
            UsedLast {
                size: fitted.size,
                place: fitted.place,
                maximised: true,
                fullscreen: true,
                screen: the_laptops,
            },
            "the fitted window, the game's maximise, and the player's flag"
        );
        assert_eq!(
            arranged(&written[0], mark()),
            arranged(memory.saved().unwrap(), mark()),
            "the saved screen's arrangement stands"
        );
        // And leaves it again, back to the maximised window the opening
        // made: the flag goes back.
        laptop.fullscreen = false;
        laptop.maximised = true;
        laptop.pixels = UVec2::new(1366, 705);
        stand(&mut memory, &laptop, now, secs(5.0));
        assert_eq!(kept.saved().len(), 2);
        assert_eq!(
            kept.saved()[1],
            UsedLast {
                fullscreen: false,
                ..kept.saved()[0]
            }
        );
    }

    /// A state the opening asked for and that arrives after the tracker is
    /// armed is the opening's own. One the player then leaves is theirs.
    #[test]
    fn a_state_that_arrives_late_is_the_openings_own() {
        let kept = Kept::default();
        let mut memory = memory(&kept);
        let mut window = window_at((760, 270), (1040, 900));
        memory.arm(
            Duration::ZERO,
            Opened {
                maximised: Asked::Awaited,
                ..default()
            },
            Some(&window),
        );
        memory.sample(Duration::ZERO, &window);
        window.maximised = true;
        window.pixels = UVec2::new(2560, 1377);
        let now = stand(&mut memory, &window, SAMPLE_EVERY, secs(5.0));
        assert!(kept.saves.lock().unwrap().is_empty(), "the first run's own");

        // The player leaves it, dragging the window out: the ordinary
        // window it becomes is where they put it, and is written with the
        // flag it never carried.
        window.maximised = false;
        window.pixels = UVec2::new(1040, 900);
        window.place = Some(IVec2::new(900, 120));
        stand(&mut memory, &window, now, secs(3.0));
        assert_eq!(
            kept.saved(),
            [UsedLast {
                size: UVec2::new(1040, 900),
                place: Some(IVec2::new(900, 120)),
                maximised: false,
                fullscreen: false,
                screen: mark(),
            }]
        );
    }

    /// A state that never arrives leaves the document as it was: the saved
    /// flag stands, to be tried again at the next start.
    #[test]
    fn a_state_that_fails_to_enter_keeps_the_document() {
        let fullscreen = SAVED.replace(r#""fullscreen":false"#, r#""fullscreen":true"#);
        let kept = Kept::holding(&fullscreen);
        let mut memory = memory(&kept);
        let window = window_at((300, 200), (1200, 800));
        memory.arm(
            Duration::ZERO,
            Opened {
                ordinary: Some(saved_ordinary()),
                fullscreen: Asked::Awaited,
                ..default()
            },
            Some(&window),
        );
        stand(&mut memory, &window, Duration::ZERO, secs(20.0));
        memory.close(Some(secs(21.0)), Some(&window));
        assert!(kept.saves.lock().unwrap().is_empty());
        assert!(UsedLast::of(memory.record()).fullscreen);
    }

    /// An untouched first run writes no document: the first settled
    /// reading of a window that has been in neither state is the starting
    /// point. The control is the same run with the window then resized.
    #[test]
    fn an_untouched_first_run_writes_nothing() {
        let kept = Kept::default();
        let mut memory = memory(&kept);
        let centred = window_at((760, 270), (1040, 900));
        memory.arm(Duration::ZERO, Opened::default(), Some(&centred));
        let now = stand(&mut memory, &centred, Duration::ZERO, secs(60.0));
        memory.close(Some(now), Some(&centred));
        assert!(kept.saves.lock().unwrap().is_empty());

        let kept = Kept::default();
        let mut memory = self::memory(&kept);
        memory.arm(Duration::ZERO, Opened::default(), Some(&centred));
        let now = stand(&mut memory, &centred, Duration::ZERO, secs(5.0));
        let resized = window_at((760, 270), (1300, 1000));
        stand(&mut memory, &resized, now, secs(2.0));
        assert_eq!(
            kept.saved(),
            [UsedLast {
                size: UVec2::new(1300, 1000),
                place: Some(IVec2::new(760, 270)),
                maximised: false,
                fullscreen: false,
                screen: mark(),
            }]
        );
    }

    /// A first run's move begun before the window has stood for a second
    /// and a quarter is taken with the starting point where it comes to
    /// rest on the screen the window opened on, at the turn it opened at,
    /// and is not written. Where it comes to rest on another screen, alike
    /// the first or not, it is a use or a carry, and is written.
    #[test]
    fn a_first_runs_early_move_is_written_only_off_its_screen() {
        let alike = HostScreen {
            origin: IVec2::new(2560, 0),
            ..one_screen()
        };
        let unlike = HostScreen {
            origin: IVec2::new(2560, 0),
            pixels: UVec2::new(1920, 1080),
            scale: 1.0,
        };
        let mut written = Vec::new();
        for (second, off_its_screen) in [(alike, false), (alike, true), (unlike, true)] {
            let kept = Kept::default();
            let mut memory = memory(&kept);
            let listed = |reading: HostWindow| HostWindow {
                screens: vec![one_screen(), second],
                ..reading
            };
            let first = listed(window_at((760, 270), (1040, 900)));
            memory.arm(Duration::ZERO, Opened::default(), Some(&first));
            let mut now = stand(&mut memory, &first, Duration::ZERO, secs(0.25));
            let to = if off_its_screen { 2900 } else { 1300 };
            for step in 1..=3 {
                let x = 760 + (to - 760) * step / 3;
                let dragging = listed(window_at((x, 270), (1040, 900)));
                now = stand(&mut memory, &dragging, now, Duration::ZERO);
            }
            let dropped = HostWindow {
                screen: Some(if off_its_screen { second } else { one_screen() }),
                ..listed(window_at((to, 100), (1040, 900)))
            };
            stand(&mut memory, &dropped, now, secs(3.0));
            written.push(kept.saves.lock().unwrap().len());
        }
        assert_eq!(written, [0, 1, 1]);
    }

    /// A state is written for the screen it comes to rest on. Carried to
    /// another screen it is that screen's, over the size last settled
    /// where that screen keeps no window of its own; carried back, it is
    /// the first screen's again, over the window that screen keeps. A
    /// state never changes the ordinary window a screen keeps.
    #[test]
    fn a_state_is_written_for_the_screen_it_rests_on() {
        let kept = Kept::holding(SAVED);
        let mut memory = memory(&kept);
        let resting = with_both(window_at((300, 200), (1200, 800)));
        memory.arm(
            Duration::ZERO,
            Opened {
                ordinary: Some(saved_ordinary()),
                ..default()
            },
            Some(&resting),
        );
        let now = stand(&mut memory, &resting, Duration::ZERO, secs(5.0));
        assert!(kept.saves.lock().unwrap().is_empty());
        let saved = saved_last(&memory);

        // Dragged to the top edge of the television: maximised there,
        // without ever resting on it as an ordinary window.
        let mut maximised = on_the_television(window_at((2552, -8), (3840, 2097)));
        maximised.maximised = true;
        let now = stand(&mut memory, &maximised, now, secs(5.0));
        assert_eq!(
            kept.saved(),
            [UsedLast {
                size: saved.size,
                place: None,
                maximised: true,
                fullscreen: false,
                screen: the_televisions(),
            }]
        );

        // Carried back to the first screen, still maximised.
        let mut carried = with_both(window_at((-8, -8), (2560, 1377)));
        carried.maximised = true;
        let now = stand(&mut memory, &carried, now, secs(5.0));
        assert_eq!(kept.saved().len(), 2);
        assert_eq!(
            kept.saved()[1],
            UsedLast {
                maximised: true,
                ..saved
            }
        );

        // Fullscreen over it, and out of both.
        let mut fullscreen = with_both(window_at((0, 0), (2560, 1440)));
        fullscreen.fullscreen = true;
        let now = stand(&mut memory, &fullscreen, now, secs(5.0));
        assert_eq!(kept.saved().len(), 3);
        assert_eq!(
            kept.saved()[2],
            UsedLast {
                maximised: true,
                fullscreen: true,
                ..saved
            }
        );
        let now = stand(&mut memory, &carried, now, secs(5.0));
        assert_eq!(kept.saved().len(), 4);
        assert_eq!(
            kept.saved()[3],
            UsedLast {
                maximised: true,
                ..saved
            }
        );
        stand(&mut memory, &resting, now, secs(5.0));
        assert_eq!(kept.saved().len(), 5);
        assert_eq!(kept.saved()[4], saved);
        // The television keeps its maximise.
        let last = kept.documents().pop().unwrap();
        let televisions = arranged(&last, the_televisions()).unwrap();
        assert!(televisions.maximised && !televisions.fullscreen);
    }

    /// A state the opening entered for itself is the starting point and
    /// not written: whether it had arrived as the opening ended or arrives
    /// after. Maximised and fullscreen alike. The control is the same state
    /// entered by the player: over a maximised window that is fullscreen; a
    /// fullscreen is left first, and entered again.
    #[test]
    fn the_openings_own_state_is_not_written() {
        for fullscreen in [false, true] {
            let flag = if fullscreen {
                r#""fullscreen":false"#
            } else {
                r#""maximised":false"#
            };
            let saved = SAVED.replace(flag, &flag.replace("false", "true"));
            let mut in_the_state = window_at((-8, -8), (2560, 1377));
            in_the_state.maximised = true;
            let mut over_it = window_at((0, 0), (2560, 1440));
            over_it.fullscreen = true;
            if fullscreen {
                in_the_state = over_it.clone();
            }

            for arrived in [true, false] {
                let case = format!("fullscreen: {fullscreen}, arrived: {arrived}");
                let kept = Kept::holding(&saved);
                let mut memory = memory(&kept);
                let asked = if arrived {
                    Asked::Entered
                } else {
                    Asked::Awaited
                };
                let opened = Opened {
                    ordinary: Some(saved_ordinary()),
                    maximised: if fullscreen { Asked::No } else { asked },
                    fullscreen: if fullscreen { asked } else { Asked::No },
                    ..default()
                };
                let mut now = Duration::ZERO;
                if arrived {
                    memory.arm(now, opened, Some(&in_the_state));
                } else {
                    let ordinary = window_at((300, 200), (1200, 800));
                    memory.arm(now, opened, Some(&ordinary));
                    now = stand(&mut memory, &ordinary, now, secs(0.5));
                }
                let now = stand(&mut memory, &in_the_state, now, secs(10.0));
                assert!(kept.saves.lock().unwrap().is_empty(), "{case}");

                // The control.
                if fullscreen {
                    let ordinary = window_at((300, 200), (1200, 800));
                    let now = stand(&mut memory, &ordinary, now, secs(3.0));
                    assert_eq!(kept.saved().len(), 1, "{case}");
                    assert!(!kept.saved()[0].fullscreen, "{case}");
                    stand(&mut memory, &over_it, now, secs(3.0));
                    assert_eq!(kept.saved().len(), 2, "{case}");
                    assert!(kept.saved()[1].fullscreen, "{case}");
                } else {
                    stand(&mut memory, &over_it, now, secs(3.0));
                    assert_eq!(kept.saved().len(), 1, "{case}");
                    let last = kept.saved()[0];
                    assert!(last.maximised && last.fullscreen, "{case}");
                }
            }
        }
    }

    /// A screen unplugged while the game is open takes the window to
    /// another, and none of that is the player's: the arrangement stays in
    /// the document, so that the screen's return brings it back, also
    /// where the system takes the window out of a state in the same
    /// reading, moves it a reading after the list changed, or the game
    /// closes on that reading. What the player does once the window has
    /// rested is written. The control is the same move with no change in
    /// the list of screens, which is the player's carry.
    #[test]
    fn what_the_system_does_as_screens_come_and_go_is_not_written() {
        const ON_THE_TELEVISION: &str = r#"{"version":1,"screens":[{"kind":"placed","width":3840,"height":2160,"scale":1500,"turn":0,"used":1,"size":[1600,1000],"place":[440,300],"maximised":false,"fullscreen":false}]}"#;
        let resting = on_the_television(window_at((3000, 300), (2400, 1500)));
        let known = Ordinary {
            window: rest::Window {
                size: UVec2::new(1600, 1000),
                place: Some(IVec2::new(440, 300)),
            },
            on: placed(the_televisions()),
        };
        let start = |kept: &Kept| {
            let mut memory = memory(kept);
            memory.arm(
                Duration::ZERO,
                Opened {
                    ordinary: Some(known),
                    ..default()
                },
                Some(&resting),
            );
            let now = stand(&mut memory, &resting, Duration::ZERO, secs(5.0));
            assert!(kept.saves.lock().unwrap().is_empty());
            (memory, now)
        };
        // Where the system puts the window when the television goes.
        let moved = window_at((440, 300), (1600, 1000));

        let kept = Kept::holding(ON_THE_TELEVISION);
        let (mut memory, now) = start(&kept);
        let now = stand(&mut memory, &moved, now, secs(10.0));
        assert!(kept.saves.lock().unwrap().is_empty(), "unplugged");
        // Plugged in again, and the system puts the window back.
        let now = stand(&mut memory, &resting, now, secs(10.0));
        assert!(kept.saves.lock().unwrap().is_empty(), "plugged in again");
        // The player's own move, on the television, is written.
        let dragged = on_the_television(window_at((3300, 500), (2400, 1500)));
        stand(&mut memory, &dragged, now, secs(3.0));
        assert_eq!(kept.saved().len(), 1);
        assert_eq!(kept.saved()[0].place, Some(IVec2::new(740, 500)));

        // A flag that changes with the list is the system's too: the
        // television goes while the window is fullscreen or maximised on
        // it, and the system brings the window out of that state on the
        // other screen in the same reading as the list's change.
        for fullscreen in [true, false] {
            let kept = Kept::holding(ON_THE_TELEVISION);
            let (mut memory, now) = start(&kept);
            let mut in_state = on_the_television(window_at((2560, 0), (3840, 2160)));
            in_state.fullscreen = fullscreen;
            in_state.maximised = !fullscreen;
            let now = stand(&mut memory, &in_state, now, secs(5.0));
            assert_eq!(kept.saved().len(), 1, "the player's state");
            let now = stand(&mut memory, &moved, now, secs(10.0));
            assert_eq!(kept.saved().len(), 1, "unplugged in the state");
            let last = kept.saved()[0];
            assert_eq!((last.fullscreen, last.maximised), (fullscreen, !fullscreen));
            assert_eq!(last.screen, the_televisions());
            assert_eq!(last.place, Some(IVec2::new(440, 300)));
            // Closing then writes nothing either.
            memory.close(Some(now), Some(&moved));
            assert_eq!(kept.saved().len(), 1);
        }

        // The system is given until the window's next rest. Here the list
        // loses the television a reading before the system moves the
        // window, and the move comes three quarters of a second later: it
        // is the system's. A move once the window has rested is the
        // player's.
        let kept = Kept::holding(ON_THE_TELEVISION);
        let (mut memory, now) = start(&kept);
        let gone = HostWindow {
            screens: vec![one_screen()],
            screen: None,
            ..resting.clone()
        };
        let now = stand(&mut memory, &gone, now, secs(0.75));
        let now = stand(&mut memory, &moved, now, secs(3.0));
        assert!(kept.saves.lock().unwrap().is_empty(), "the system's move");
        let later = window_at((600, 300), (1600, 1000));
        stand(&mut memory, &later, now, secs(3.0));
        assert_eq!(kept.saved().len(), 1, "the player's move");
        assert_eq!(kept.saved()[0].place, Some(IVec2::new(600, 300)));
        assert_eq!(kept.saved()[0].screen, mark());

        // A close whose last reading is the first to show the list
        // changed, with the window moved by the system, writes nothing:
        // that reading is the system's.
        let kept = Kept::holding(ON_THE_TELEVISION);
        let (mut memory, now) = start(&kept);
        memory.close(Some(now), Some(&moved));
        assert!(kept.saves.lock().unwrap().is_empty(), "closed as it moved");

        // The control: the same move with both screens still listed.
        let kept = Kept::holding(ON_THE_TELEVISION);
        let (mut memory, now) = start(&kept);
        stand(&mut memory, &with_both(moved.clone()), now, secs(10.0));
        assert_eq!(kept.saved().len(), 1);
        assert_eq!(kept.saved()[0].place, Some(IVec2::new(440, 300)));
        assert_eq!(kept.saved()[0].screen, mark());
    }

    /// A state first seen in the reading the close takes is written, for
    /// the screen the window last rested on and over its own window: the
    /// player pressed the key and quit with no reading between.
    #[test]
    fn a_state_first_seen_at_the_close_is_written() {
        let kept = Kept::holding(SAVED);
        let mut memory = memory(&kept);
        let resting = window_at((300, 200), (1200, 800));
        memory.arm(
            Duration::ZERO,
            Opened {
                ordinary: Some(saved_ordinary()),
                ..default()
            },
            Some(&resting),
        );
        let now = stand(&mut memory, &resting, Duration::ZERO, secs(3.0));
        assert!(kept.saves.lock().unwrap().is_empty());
        let mut fullscreen = window_at((0, 0), (2560, 1440));
        fullscreen.fullscreen = true;
        memory.close(Some(now), Some(&fullscreen));
        let saved = kept.saved();
        assert_eq!(saved.len(), 1);
        assert!(saved[0].fullscreen && !saved[0].maximised);
        assert_eq!(saved[0].size, UVec2::new(1200, 800));
        assert_eq!(saved[0].place, Some(IVec2::new(300, 200)));
    }

    /// A minimised window is never read: Windows reports it far off every
    /// screen, at no size and not maximised, and none of that is taken.
    /// Nor is a window of no size the host does not call minimised an
    /// ordinary one: when the window is shown again, what is written is
    /// the flag the player changed, with the saved size and place.
    #[test]
    fn a_minimised_window_is_not_read() {
        let maximised = SAVED.replace(r#""maximised":false"#, r#""maximised":true"#);
        let kept = Kept::holding(&maximised);
        let mut memory = memory(&kept);
        let mut window = window_at((-8, -8), (2560, 1377));
        window.maximised = true;
        let opened = Opened {
            ordinary: Some(saved_ordinary()),
            maximised: Asked::Entered,
            ..default()
        };
        memory.arm(Duration::ZERO, opened, Some(&window));
        let now = stand(&mut memory, &window, Duration::ZERO, secs(3.0));
        let mut minimised = window_at((-32000, -32000), (0, 0));
        minimised.minimised = Some(true);
        minimised.screen = None;
        let now = stand(&mut memory, &minimised, now, secs(10.0));
        memory.close(Some(now), Some(&minimised));
        assert!(kept.saves.lock().unwrap().is_empty());
        assert!(UsedLast::of(memory.record()).maximised);

        // The same readings without the host's word that the window is
        // minimised: the flag is read, and no window comes to rest.
        let kept = Kept::holding(&maximised);
        let mut memory = self::memory(&kept);
        memory.arm(Duration::ZERO, opened, Some(&window));
        minimised.minimised = Some(false);
        let now = stand(&mut memory, &minimised, Duration::ZERO, secs(10.0));
        assert!(kept.saves.lock().unwrap().is_empty(), "nothing at rest");
        let shown = window_at((300, 200), (1200, 800));
        stand(&mut memory, &shown, now, secs(3.0));
        assert_eq!(
            kept.saved(),
            [UsedLast {
                maximised: false,
                ..saved_last(&memory)
            }]
        );
    }

    /// Leaving fullscreen on a Mac when the game itself asks to, as
    /// winit's source can report it: winit says at once that the window is
    /// not fullscreen, while for the length of the animation it may still
    /// cover the screen and answer zoomed. Neither is taken: nothing comes
    /// to rest until the window does, and then the flag alone is written,
    /// the ordinary window staying the one before. macOS 26.6.2 gave no
    /// such reading by either way out (2026-12-05): by the game's key the
    /// reading went straight to the ordinary frame, and by the green button
    /// winit went on saying fullscreen while the frame was already the
    /// ordinary one. So this guards what the source allows, not what was
    /// seen.
    #[test]
    fn the_way_out_of_fullscreen_is_not_read_as_a_window() {
        let fullscreen = SAVED.replace(r#""fullscreen":false"#, r#""fullscreen":true"#);
        let kept = Kept::holding(&fullscreen);
        let mut memory = memory(&kept);
        let mut window = window_at((0, 0), (2560, 1440));
        window.fullscreen = true;
        memory.arm(
            Duration::ZERO,
            Opened {
                ordinary: Some(saved_ordinary()),
                fullscreen: Asked::Entered,
                ..default()
            },
            Some(&window),
        );
        let now = stand(&mut memory, &window, Duration::ZERO, secs(5.0));
        // The animation: not fullscreen, the screen's size, and zoomed.
        window.fullscreen = false;
        window.maximised = true;
        let now = stand(&mut memory, &window, now, secs(0.75));
        assert!(kept.saves.lock().unwrap().is_empty(), "nothing at rest");
        // It ends on the window that was there before.
        let back = window_at((300, 200), (1200, 800));
        let now = stand(&mut memory, &back, now, secs(5.0));
        assert_eq!(
            kept.saved(),
            [UsedLast {
                fullscreen: false,
                ..saved_last(&memory)
            }],
            "the flag alone"
        );
        memory.close(Some(now), Some(&back));
        assert_eq!(kept.saved().len(), 1);
    }

    /// A maximise the opening borrowed as its way into fullscreen is never
    /// the player's. Where the system takes it back as fullscreen is left,
    /// nothing is asked and the flag alone is written. Where the window is
    /// still maximised [`TAKING_BACK`] after fullscreen was left, the game
    /// asks for the un-maximise, once, and writes nothing of it. After
    /// either, a maximise is the player's again. The control is the same
    /// way out from an opening that borrowed nothing, where a window left
    /// maximised is written as maximised.
    #[test]
    fn a_maximise_the_opening_borrowed_is_taken_back_and_not_written() {
        let fullscreen_saved = SAVED.replace(r#""fullscreen":false"#, r#""fullscreen":true"#);
        let left = UsedLast {
            fullscreen: false,
            ..UsedLast::of_json(&fullscreen_saved)
        };
        let ordinary = window_at((300, 200), (1200, 800));
        let mut fullscreen = window_at((0, 0), (2560, 1440));
        fullscreen.fullscreen = true;
        let mut maximised = window_at((0, 25), (2560, 1375));
        maximised.maximised = true;
        let start = |kept: &Kept, borrowed_maximise: bool| {
            let mut memory = memory(kept);
            memory.arm(
                Duration::ZERO,
                Opened {
                    ordinary: Some(saved_ordinary()),
                    fullscreen: Asked::Entered,
                    borrowed_maximise,
                    ..default()
                },
                Some(&fullscreen),
            );
            let now = stand(&mut memory, &fullscreen, Duration::ZERO, secs(5.0));
            assert!(kept.saves.lock().unwrap().is_empty());
            assert!(!memory.take_unmaximise());
            (memory, now)
        };

        // The system takes the maximise back by itself.
        let kept = Kept::holding(&fullscreen_saved);
        let (mut memory, now) = start(&kept, true);
        let now = stand(&mut memory, &ordinary, now, secs(5.0));
        assert!(!memory.take_unmaximise(), "nothing to take back");
        assert_eq!(kept.saved(), [left]);
        stand(&mut memory, &maximised, now, secs(5.0));
        assert!(!memory.take_unmaximise());
        assert_eq!(kept.saved().len(), 2, "the player's own maximise");
        assert!(kept.saved()[1].maximised);

        // The system leaves the window maximised.
        let kept = Kept::holding(&fullscreen_saved);
        let (mut memory, now) = start(&kept, true);
        // The times are written out, so that the test holds the wait's two
        // seconds: not asked by 1.5 s, and asked by 2.5.
        let now = stand(&mut memory, &maximised, now, secs(1.5));
        assert!(!memory.take_unmaximise(), "not before the wait is over");
        let now = stand(&mut memory, &maximised, now, secs(1.0));
        assert!(memory.take_unmaximise(), "asked back");
        assert!(!memory.take_unmaximise(), "once");
        let now = stand(&mut memory, &maximised, now, secs(5.0));
        assert!(!memory.take_unmaximise(), "and not again while it stands");
        assert!(
            kept.saves.lock().unwrap().is_empty(),
            "no maximise, and nothing at rest"
        );
        let now = stand(&mut memory, &ordinary, now, secs(5.0));
        assert_eq!(kept.saved(), [left], "the flag alone, where it was");
        stand(&mut memory, &maximised, now, secs(5.0));
        assert!(!memory.take_unmaximise());
        assert_eq!(kept.saved().len(), 2, "the player's own maximise");
        assert!(kept.saved()[1].maximised);

        // The control: nothing borrowed.
        let kept = Kept::holding(&fullscreen_saved);
        let (mut memory, now) = start(&kept, false);
        stand(&mut memory, &maximised, now, secs(5.0));
        assert!(!memory.take_unmaximise());
        assert_eq!(kept.saved().len(), 1);
        assert!(kept.saved()[0].maximised && !kept.saved()[0].fullscreen);
    }

    /// A maximise that is the opening's own stands on the screen it opened
    /// on alone, and only while the opening could still be waiting for it.
    /// Here the window opens in it on a screen whose own window is 1200x800
    /// at (300, 200), with a second screen beside it. Carried to the second
    /// in it, as Windows does with Win+Shift+Arrow, the window is in a
    /// maximise held, and that screen's arrangement is written maximised,
    /// as at any carry in a state. Alike screens share one arrangement, so
    /// carried to a screen alike its own the maximise is still the
    /// opening's own: the turn alone is written, the arrangement's own
    /// states as saved, maximised, fullscreen or neither. It is still the
    /// opening's own where a screen alike its own joins or leaves on the
    /// left, which changes only the window's turn among them: nothing is
    /// written at the change, and the fullscreen key writes the fullscreen
    /// alone. Asked for and not yet seen when the window's own screen
    /// leaves, the maximise is given up, as any state the opening waits for
    /// is then: one that arrives after that is the player's, and written.
    /// The control is the same maximise arriving late with no screen
    /// leaving, which is the opening's own and written nowhere.
    #[test]
    fn the_openings_own_maximise_stands_on_its_own_screen_alone() {
        let l = one_screen();
        let m = HostScreen {
            origin: IVec2::new(2560, 0),
            pixels: UVec2::new(1920, 1080),
            scale: 1.0,
        };
        let on =
            |screen: HostScreen, screens: &[HostScreen], place: (i32, i32), size: (u32, u32)| {
                HostWindow {
                    screen: Some(screen),
                    screens: screens.to_vec(),
                    ..window_at(place, size)
                }
            };
        let maximised = |reading: HostWindow| HostWindow {
            maximised: true,
            ..reading
        };
        let ordinary_on_l = on(l, &[l, m], (300, 200), (1200, 800));
        let maximised_on_l = maximised(on(l, &[l, m], (0, 25), (2560, 1375)));
        // The window read as the opening ends, at its turn among screens
        // alike.
        let start_at = |kept: &Kept, asked: Asked, reading: &HostWindow, turn: u32| {
            let mut memory = memory(kept);
            memory.arm(
                Duration::ZERO,
                Opened {
                    ordinary: Some(Ordinary {
                        on: placed(mark()).map(|on| ScreenUsed { turn, ..on }),
                        ..saved_ordinary()
                    }),
                    maximised: asked,
                    maximise_its_own: true,
                    ..default()
                },
                Some(reading),
            );
            let now = stand(&mut memory, reading, Duration::ZERO, secs(5.0));
            assert!(kept.saves.lock().unwrap().is_empty());
            (memory, now)
        };
        let start =
            |kept: &Kept, asked: Asked, reading: &HostWindow| start_at(kept, asked, reading, 0);
        let m_mark = Some(ScreenMark::of(m.pixels, m.scale));

        // Carried in it to the other screen.
        let kept = Kept::holding(SAVED);
        let (mut memory, now) = start(&kept, Asked::Entered, &maximised_on_l);
        let maximised_on_m = maximised(on(m, &[l, m], (2560, 25), (1920, 1015)));
        stand(&mut memory, &maximised_on_m, now, secs(5.0));
        let saved = kept.saved();
        assert_eq!(saved.len(), 1);
        assert_eq!((saved[0].screen, saved[0].maximised), (m_mark, true));

        // Carried in it to a screen alike on the right: the turn alone, with
        // the arrangement's own states as saved, maximised, fullscreen or
        // neither.
        let alike_on_the_right = HostScreen {
            origin: IVec2::new(2560, 0),
            ..l
        };
        let both = [l, alike_on_the_right];
        for saved_states in [(false, false), (true, false), (false, true)] {
            let (saved_maximised, saved_fullscreen) = saved_states;
            let document = SAVED
                .replace(
                    r#""maximised":false"#,
                    &format!(r#""maximised":{saved_maximised}"#),
                )
                .replace(
                    r#""fullscreen":false"#,
                    &format!(r#""fullscreen":{saved_fullscreen}"#),
                );
            let kept = Kept::holding(&document);
            let reading = maximised(on(l, &both, (0, 25), (2560, 1375)));
            let (mut memory, now) = start(&kept, Asked::Entered, &reading);
            let carried = maximised(on(alike_on_the_right, &both, (2560, 25), (2560, 1375)));
            stand(&mut memory, &carried, now, secs(5.0));
            let written = kept.documents();
            assert_eq!(written.len(), 1, "saved {saved_states:?}");
            let shared = arranged(&written[0], mark()).expect("the screen's own");
            assert_eq!(
                (shared.size, shared.place, shared.turn),
                (UVec2::new(1200, 800), Some(IVec2::new(300, 200)), 1)
            );
            assert_eq!(
                (shared.maximised, shared.fullscreen),
                saved_states,
                "saved {saved_states:?}: its own states"
            );
        }

        // Awaited as its screen leaves, and the player's after that.
        let kept = Kept::holding(SAVED);
        let (mut memory, now) = start(&kept, Asked::Awaited, &ordinary_on_l);
        let now = stand(
            &mut memory,
            &on(m, &[m], (2660, 100), (1200, 800)),
            now,
            secs(5.0),
        );
        assert!(kept.saves.lock().unwrap().is_empty(), "the system's carry");
        let maximised_on_m = maximised(on(m, &[m], (2560, 25), (1920, 1015)));
        stand(&mut memory, &maximised_on_m, now, secs(5.0));
        let saved = kept.saved();
        assert_eq!(saved.len(), 1);
        assert_eq!((saved[0].screen, saved[0].maximised), (m_mark, true));

        // A screen alike its own joining on the left, and one leaving there:
        // the window stays where it is, at another turn, still in the
        // opening's own maximise, so the fullscreen key writes the
        // fullscreen alone.
        let alike_on_the_left = HostScreen {
            origin: IVec2::new(-2560, 0),
            ..l
        };
        let fullscreen_on_l = |screens: &[HostScreen]| HostWindow {
            fullscreen: true,
            ..on(l, screens, (0, 0), (2560, 1440))
        };
        for (before, turn, after) in [
            (vec![l], 0, vec![l, alike_on_the_left]),
            (vec![alike_on_the_left, l], 1, vec![l]),
        ] {
            let kept = Kept::holding(SAVED);
            let (mut memory, now) = start_at(
                &kept,
                Asked::Entered,
                &maximised(on(l, &before, (0, 25), (2560, 1375))),
                turn,
            );
            let now = stand(
                &mut memory,
                &maximised(on(l, &after, (0, 25), (2560, 1375))),
                now,
                secs(5.0),
            );
            assert!(
                kept.saves.lock().unwrap().is_empty(),
                "{} screens to {}: nothing at the change",
                before.len(),
                after.len()
            );
            stand(&mut memory, &fullscreen_on_l(&after), now, secs(5.0));
            let written = kept.documents().pop().expect("the fullscreen key");
            let shared = arranged(&written, mark()).expect("the screen's own");
            assert_eq!(
                (shared.maximised, shared.fullscreen),
                (false, true),
                "{} screens to {}: the fullscreen alone",
                before.len(),
                after.len()
            );
        }

        // The control: arriving late, its screen still there.
        let kept = Kept::holding(SAVED);
        let (mut memory, now) = start(&kept, Asked::Awaited, &ordinary_on_l);
        stand(&mut memory, &maximised_on_l, now, secs(5.0));
        assert!(kept.saves.lock().unwrap().is_empty());
    }

    /// Leaving the opening's own maximise is a change of a flag, as leaving
    /// any state is: a window dragged out of it is not written by a quit
    /// within [`CLOSING_GUARD`] of the change, since the window may not yet
    /// be where it is going. Here the window opens in it on a screen whose
    /// own window is 1200x800 at (300, 200), is dragged out to 1100x700 at
    /// (700, 400), and the game quits half a second later: nothing is
    /// written. The control is the same quit half a second after the
    /// screen's own window, opened ordinary, is moved and resized there,
    /// which changes no flag: the quit writes the window as that screen's
    /// own.
    #[test]
    fn a_quit_just_after_leaving_the_openings_own_maximise_writes_nothing() {
        let l = one_screen();
        let on_l = |place: (i32, i32), size: (u32, u32)| HostWindow {
            screen: Some(l),
            screens: vec![l],
            ..window_at(place, size)
        };
        let maximised_on_l = HostWindow {
            maximised: true,
            ..on_l((0, 25), (2560, 1375))
        };
        let ordinary_on_l = on_l((300, 200), (1200, 800));
        let dragged_out = on_l((700, 400), (1100, 700));
        let in_its_own = Opened {
            ordinary: Some(saved_ordinary()),
            maximised: Asked::Entered,
            maximise_its_own: true,
            ..default()
        };
        let ordinary = Opened {
            ordinary: Some(saved_ordinary()),
            ..default()
        };
        for (name, opened, from, written) in [
            (
                "out of the opening's own maximise",
                in_its_own,
                &maximised_on_l,
                false,
            ),
            ("the control", ordinary, &ordinary_on_l, true),
        ] {
            let kept = Kept::holding(SAVED);
            let mut memory = memory(&kept);
            memory.arm(Duration::ZERO, opened, Some(from));
            let now = stand(&mut memory, from, Duration::ZERO, secs(5.0));
            assert!(kept.saves.lock().unwrap().is_empty(), "{name}: the start");
            let now = stand(&mut memory, &dragged_out, now, secs(0.5));
            assert!(
                kept.saves.lock().unwrap().is_empty(),
                "{name}: before the quit"
            );
            memory.close(Some(now), Some(&dragged_out));
            let last = kept.documents().pop();
            assert_eq!(last.is_some(), written, "{name}: the quit");
            if let Some(last) = last {
                let own = arranged(&last, mark()).expect("the screen's own");
                assert_eq!(
                    (own.size, own.place, own.maximised, own.fullscreen),
                    (
                        UVec2::new(1100, 700),
                        Some(IVec2::new(700, 400)),
                        false,
                        false
                    )
                );
            }
        }
    }

    /// The game's own way out of fullscreen on a Mac that leaves the
    /// opening's maximise standing: winit stops saying fullscreen as the
    /// way out begins, the window answers neither fullscreen nor maximised
    /// at the fullscreen frame while it runs, and the maximise comes back
    /// at its end. However long that runs within [`TAKING_BACK`], here half
    /// a second and a second and a half, the mark is kept, nothing is read
    /// of the window, and the maximise is asked back once: the flag alone is
    /// written. The control is the same way out from an opening that
    /// borrowed nothing, where the maximise is the player's and written.
    #[test]
    fn a_borrowed_maximise_is_held_through_a_long_way_out() {
        let fullscreen_saved = SAVED.replace(r#""fullscreen":false"#, r#""fullscreen":true"#);
        let left = UsedLast {
            fullscreen: false,
            ..UsedLast::of_json(&fullscreen_saved)
        };
        // Below a camera housing, so short of covering the screen.
        let mut fullscreen = window_at((0, 34), (2560, 1406));
        fullscreen.fullscreen = true;
        let on_the_way_out = window_at((0, 34), (2560, 1406));
        let mut maximised = window_at((0, 25), (2560, 1375));
        maximised.maximised = true;
        let ordinary = window_at((300, 200), (1200, 800));
        let start = |kept: &Kept, borrowed_maximise: bool| {
            let mut memory = memory(kept);
            memory.arm(
                Duration::ZERO,
                Opened {
                    ordinary: Some(saved_ordinary()),
                    fullscreen: Asked::Entered,
                    borrowed_maximise,
                    ..default()
                },
                Some(&fullscreen),
            );
            let now = stand(&mut memory, &fullscreen, Duration::ZERO, secs(5.0));
            (memory, now)
        };

        for way_out in [secs(0.5), secs(1.5)] {
            let kept = Kept::holding(&fullscreen_saved);
            let (mut memory, left_at) = start(&kept, true);
            let now = stand(&mut memory, &on_the_way_out, left_at, way_out);
            // The last reading before the wait is over.
            let now = stand(
                &mut memory,
                &maximised,
                now,
                TAKING_BACK - SAMPLE_EVERY * 2 - way_out,
            );
            assert_eq!(now, left_at + TAKING_BACK, "{way_out:?}");
            assert!(!memory.take_unmaximise(), "not before the wait is over");
            let now = stand(&mut memory, &maximised, now, secs(5.0));
            assert!(memory.take_unmaximise(), "asked back, {way_out:?}");
            assert!(!memory.take_unmaximise(), "once");
            let now = stand(&mut memory, &ordinary, now, secs(5.0));
            assert_eq!(kept.saved(), [left], "the flag alone, {way_out:?}");
            memory.close(Some(now), Some(&ordinary));
            assert_eq!(kept.saved(), [left]);

            // The control.
            let kept = Kept::holding(&fullscreen_saved);
            let (mut memory, now) = start(&kept, false);
            let now = stand(&mut memory, &on_the_way_out, now, way_out);
            stand(&mut memory, &maximised, now, secs(5.0));
            assert!(!memory.take_unmaximise());
            let last = kept.saved().last().copied().unwrap();
            assert!(last.maximised && !last.fullscreen, "{way_out:?}");
        }
    }

    /// Where the fullscreen a maximise was borrowed for never came, the
    /// mark is held for [`TAKING_BACK`] from the arming, and at the game's
    /// end as well: a window read elsewhere and closed on within that time
    /// is not written. Closed on after it, the window is the player's.
    #[test]
    fn a_close_while_the_mark_is_held_takes_no_window() {
        let fullscreen_saved = SAVED.replace(r#""fullscreen":false"#, r#""fullscreen":true"#);
        let elsewhere = window_at((400, 300), (1200, 800));
        for (closed_at, written) in [(secs(1.5), false), (secs(2.5), true)] {
            let kept = Kept::holding(&fullscreen_saved);
            let mut memory = memory(&kept);
            memory.arm(
                Duration::ZERO,
                Opened {
                    ordinary: Some(saved_ordinary()),
                    fullscreen: Asked::Awaited,
                    borrowed_maximise: true,
                    ..default()
                },
                Some(&elsewhere),
            );
            memory.sample(Duration::ZERO, &elsewhere);
            memory.close(Some(closed_at), Some(&elsewhere));
            assert_eq!(kept.saved().len(), usize::from(written), "{closed_at:?}");
        }
    }

    /// A quit soon after the player leaves a fullscreen the opening entered
    /// from a borrowed maximise, within [`TAKING_BACK`], writes what was
    /// pending as any quit does: the flag alone, over the screen's own
    /// window, and not the window read, which may still be on its way back
    /// from the maximise. So with a frame to read the window in and with
    /// none (a drop), as without the borrow.
    #[test]
    fn a_quit_while_the_mark_is_held_writes_the_flag_left() {
        let fullscreen_saved = SAVED.replace(r#""fullscreen":false"#, r#""fullscreen":true"#);
        let mut fullscreen = window_at((0, 0), (2560, 1440));
        fullscreen.fullscreen = true;
        let ordinary = window_at((300, 200), (1200, 800));
        for borrowed in [true, false] {
            for with_a_frame in [false, true] {
                let label = format!("borrowed {borrowed}, with a frame {with_a_frame}");
                let kept = Kept::holding(&fullscreen_saved);
                let (mut memory, _) = WindowMemory::load(
                    host(Some(DesktopUnit::Points), StateReturn::BeforeShown),
                    Box::new(kept.clone()),
                );
                memory.arm(
                    Duration::ZERO,
                    Opened {
                        ordinary: Some(saved_ordinary()),
                        fullscreen: Asked::Entered,
                        borrowed_maximise: borrowed,
                        ..default()
                    },
                    Some(&fullscreen),
                );
                let now = stand(&mut memory, &fullscreen, Duration::ZERO, secs(5.0));
                let now = stand(&mut memory, &ordinary, now, secs(1.0));
                if with_a_frame {
                    memory.close(Some(now), Some(&ordinary));
                } else {
                    drop(memory);
                }
                assert_eq!(kept.saved(), vec![UsedLast::of_json(SAVED)], "{label}");
            }
        }
    }

    /// The television the game opened fullscreen on goes, and the system
    /// carries the window, still fullscreen, to the first screen, which has
    /// no arrangement; a minute later the player leaves fullscreen there.
    /// That screen gets one: neither state, the size of the window the
    /// system shows, and no place, since the window is the system's; the
    /// television's still says fullscreen. So also where the opening
    /// entered that fullscreen by way of a maximise it borrowed, whose mark
    /// keeps the ordinary window unread but not a fullscreen at rest.
    #[test]
    fn a_fullscreen_carried_to_a_screen_with_no_arrangement_gives_it_one() {
        const ON_THE_TELEVISION: &str = r#"{"version":1,"screens":[{"kind":"placed","width":3840,"height":2160,"scale":1500,"turn":0,"used":1,"size":[1600,1000],"place":[440,300],"maximised":false,"fullscreen":true}]}"#;
        for borrowed in [true, false] {
            let kept = Kept::holding(ON_THE_TELEVISION);
            let mut memory = memory(&kept);
            let mut there = on_the_television(window_at((2560, 0), (3840, 2160)));
            there.fullscreen = true;
            memory.arm(
                Duration::ZERO,
                Opened {
                    ordinary: Some(Ordinary {
                        window: rest::Window {
                            size: UVec2::new(1600, 1000),
                            place: Some(IVec2::new(440, 300)),
                        },
                        on: placed(the_televisions()),
                    }),
                    fullscreen: Asked::Entered,
                    borrowed_maximise: borrowed,
                    ..default()
                },
                Some(&there),
            );
            let now = stand(&mut memory, &there, Duration::ZERO, secs(5.0));
            let mut carried = window_at((0, 0), (2560, 1440));
            carried.fullscreen = true;
            let now = stand(&mut memory, &carried, now, secs(60.0));
            let left = window_at((480, 220), (1600, 1000));
            let now = stand(&mut memory, &left, now, secs(10.0));
            memory.close(Some(now), Some(&left));
            let last = kept.documents().pop().expect("a document written");
            let first = arranged(&last, mark()).expect("the first screen arranged");
            assert_eq!(
                (first.size, first.place, first.maximised, first.fullscreen),
                (UVec2::new(1600, 1000), None, false, false),
                "borrowed {borrowed}"
            );
            let televisions = arranged(&last, the_televisions()).unwrap();
            assert!(televisions.fullscreen, "borrowed {borrowed}");
        }
    }

    /// The borrowed maximise is asked back once, whatever fullscreen does
    /// in between. Maximised for less than [`TAKING_BACK`] after leaving,
    /// then fullscreen again: the wait starts again from the second
    /// leaving, and the asking comes once, after it. And once asked,
    /// fullscreen again and maximised for three times the wait asks
    /// nothing more. Neither writes a maximise: once the system has taken
    /// it back, the flag alone is written.
    #[test]
    fn a_borrowed_maximise_is_asked_back_once_across_later_fullscreens() {
        let fullscreen_saved = SAVED.replace(r#""fullscreen":false"#, r#""fullscreen":true"#);
        let mut fullscreen = window_at((0, 0), (2560, 1440));
        fullscreen.fullscreen = true;
        let mut maximised = window_at((0, 25), (2560, 1375));
        maximised.maximised = true;
        let ordinary = window_at((300, 200), (1200, 800));
        let start = |kept: &Kept| {
            let mut memory = memory(kept);
            memory.arm(
                Duration::ZERO,
                Opened {
                    ordinary: Some(saved_ordinary()),
                    fullscreen: Asked::Entered,
                    borrowed_maximise: true,
                    ..default()
                },
                Some(&fullscreen),
            );
            let now = stand(&mut memory, &fullscreen, Duration::ZERO, secs(5.0));
            (memory, now)
        };
        let no_maximise_written = |memory: &mut WindowMemory, kept: &Kept, from: Duration| {
            stand(memory, &ordinary, from, secs(5.0));
            assert!(!kept.saved().is_empty());
            assert!(kept.saved().iter().all(|saved| !saved.maximised));
        };

        // Fullscreen again before the wait is over.
        let kept = Kept::holding(&fullscreen_saved);
        let (mut memory, now) = start(&kept);
        let now = stand(&mut memory, &maximised, now, secs(1.0));
        let now = stand(&mut memory, &fullscreen, now, secs(5.0));
        assert!(!memory.take_unmaximise());
        let left_again = now;
        let now = stand(&mut memory, &maximised, now, TAKING_BACK - SAMPLE_EVERY);
        assert!(
            !memory.take_unmaximise(),
            "the wait runs from the second leaving"
        );
        assert_eq!(now, left_again + TAKING_BACK);
        let now = stand(&mut memory, &maximised, now, secs(5.0));
        assert!(memory.take_unmaximise());
        assert!(!memory.take_unmaximise(), "once");
        no_maximise_written(&mut memory, &kept, now);

        // Fullscreen again once it has been asked back.
        let kept = Kept::holding(&fullscreen_saved);
        let (mut memory, now) = start(&kept);
        let now = stand(&mut memory, &maximised, now, TAKING_BACK * 2);
        assert!(memory.take_unmaximise());
        let now = stand(&mut memory, &fullscreen, now, secs(5.0));
        let now = stand(&mut memory, &maximised, now, TAKING_BACK * 3);
        assert!(!memory.take_unmaximise(), "no second asking");
        no_maximise_written(&mut memory, &kept, now);
    }

    /// The price of the borrowed maximise, at its boundary: where the
    /// system took that maximise back by itself, a maximise the player
    /// makes before a reading at least [`TAKING_BACK`] after fullscreen was
    /// left has shown the window without it is taken for the borrowed one
    /// and asked back, once; one first read after such a reading is the
    /// player's and written.
    #[test]
    fn a_players_maximise_is_taken_back_only_within_the_wait() {
        let fullscreen_saved = SAVED.replace(r#""fullscreen":false"#, r#""fullscreen":true"#);
        let mut fullscreen = window_at((0, 0), (2560, 1440));
        fullscreen.fullscreen = true;
        let mut maximised = window_at((0, 25), (2560, 1375));
        maximised.maximised = true;
        let ordinary = window_at((300, 200), (1200, 800));
        for (back_for, taken_back) in [(TAKING_BACK, true), (TAKING_BACK + SAMPLE_EVERY, false)] {
            let kept = Kept::holding(&fullscreen_saved);
            let mut memory = memory(&kept);
            memory.arm(
                Duration::ZERO,
                Opened {
                    ordinary: Some(saved_ordinary()),
                    fullscreen: Asked::Entered,
                    borrowed_maximise: true,
                    ..default()
                },
                Some(&fullscreen),
            );
            let now = stand(&mut memory, &fullscreen, Duration::ZERO, secs(5.0));
            // Back at the ordinary window, read up to `back_for` after
            // leaving, and then maximised by the player.
            let now = stand(&mut memory, &ordinary, now, back_for - SAMPLE_EVERY);
            stand(&mut memory, &maximised, now, secs(5.0));
            assert_eq!(memory.take_unmaximise(), taken_back, "{back_for:?}");
            let maximise_written = kept.saved().iter().any(|saved| saved.maximised);
            assert_eq!(maximise_written, !taken_back, "{back_for:?}");
        }
    }

    /// One reading at the fullscreen frame is the opening's sign that a
    /// remembered fullscreen arrived, and a Mac whose screen is locked
    /// refuses fullscreen after a moment of it. A fullscreen the opening
    /// took as entered and that is gone within [`SETTLE`] of the arming is
    /// the system's doing, and the file keeps it. The control is the same
    /// fullscreen left after standing for longer, which is the player's.
    #[test]
    fn a_fullscreen_gone_as_the_window_opens_is_not_the_players() {
        let fullscreen_saved = SAVED.replace(r#""fullscreen":false"#, r#""fullscreen":true"#);
        let mut fullscreen = window_at((0, 0), (2560, 1440));
        fullscreen.fullscreen = true;
        let ordinary = window_at((300, 200), (1200, 800));
        for (stood, the_players) in [(Duration::ZERO, false), (secs(1.5), true)] {
            let kept = Kept::holding(&fullscreen_saved);
            let mut memory = memory(&kept);
            memory.arm(
                Duration::ZERO,
                Opened {
                    ordinary: Some(saved_ordinary()),
                    fullscreen: Asked::Entered,
                    ..default()
                },
                Some(&fullscreen),
            );
            let now = stand(&mut memory, &fullscreen, Duration::ZERO, stood);
            let now = stand(&mut memory, &ordinary, now, secs(5.0));
            memory.close(Some(now), Some(&ordinary));
            let written = kept.saved();
            assert_eq!(written.len(), usize::from(the_players), "{stood:?}");
            assert!(written.iter().all(|saved| !saved.fullscreen));
        }
    }

    /// Only the opening's own maximise is taken back, and only within the
    /// wait after fullscreen is left. A window remembered maximised
    /// beneath its fullscreen leaves fullscreen maximised and is left so,
    /// however long it stands and however often fullscreen is entered and
    /// left again. So is a window the player maximised after the wait,
    /// also after a start that borrowed a maximise, whichever of the two
    /// took that one back.
    #[test]
    fn a_remembered_or_later_maximise_is_left_alone() {
        let ordinary = window_at((300, 200), (1200, 800));
        let mut fullscreen = window_at((0, 0), (2560, 1440));
        fullscreen.fullscreen = true;
        let mut maximised = window_at((0, 25), (2560, 1375));
        maximised.maximised = true;
        // In and out of fullscreen twice from the maximised window, with
        // longer than the game waits before it takes a maximise back.
        let in_and_out = |memory: &mut WindowMemory, from: Duration| {
            let mut now = from;
            for _ in 0..2 {
                now = stand(memory, &fullscreen, now, secs(5.0));
                assert!(!memory.take_unmaximise());
                now = stand(memory, &maximised, now, TAKING_BACK * 3);
                assert!(!memory.take_unmaximise(), "left maximised");
            }
            now
        };

        // Remembered maximised beneath its fullscreen.
        {
            let both = SAVED
                .replace(r#""maximised":false"#, r#""maximised":true"#)
                .replace(r#""fullscreen":false"#, r#""fullscreen":true"#);
            let kept = Kept::holding(&both);
            let mut memory = memory(&kept);
            memory.arm(
                Duration::ZERO,
                Opened {
                    ordinary: Some(saved_ordinary()),
                    maximised: Asked::Entered,
                    fullscreen: Asked::Entered,
                    ..default()
                },
                Some(&fullscreen),
            );
            let now = stand(&mut memory, &fullscreen, Duration::ZERO, secs(5.0));
            assert!(kept.saves.lock().unwrap().is_empty());
            let now = stand(&mut memory, &maximised, now, TAKING_BACK * 3);
            assert!(!memory.take_unmaximise(), "left maximised");
            let left = UsedLast {
                fullscreen: false,
                ..UsedLast::of_json(&both)
            };
            assert_eq!(kept.saved(), [left], "the flag alone");
            in_and_out(&mut memory, now);
            let last = kept.saved().last().copied().unwrap();
            assert!(last.maximised && !last.fullscreen);
        }

        // The player's own maximise, after a start that borrowed one.
        let fullscreen_saved = SAVED.replace(r#""fullscreen":false"#, r#""fullscreen":true"#);
        for the_system_un_maximises in [true, false] {
            let kept = Kept::holding(&fullscreen_saved);
            let mut memory = memory(&kept);
            memory.arm(
                Duration::ZERO,
                Opened {
                    ordinary: Some(saved_ordinary()),
                    fullscreen: Asked::Entered,
                    borrowed_maximise: true,
                    ..default()
                },
                Some(&fullscreen),
            );
            let mut now = stand(&mut memory, &fullscreen, Duration::ZERO, secs(5.0));
            if !the_system_un_maximises {
                now = stand(&mut memory, &maximised, now, TAKING_BACK * 2);
                assert!(memory.take_unmaximise(), "the opening's own");
            }
            now = stand(&mut memory, &ordinary, now, secs(5.0));
            assert!(!memory.take_unmaximise());
            // The player maximises the window.
            now = stand(&mut memory, &maximised, now, TAKING_BACK * 3);
            assert!(!memory.take_unmaximise(), "the player's");
            let last = kept.saved().last().copied().unwrap();
            assert!(last.maximised && !last.fullscreen);
            in_and_out(&mut memory, now);
            let last = kept.saved().last().copied().unwrap();
            assert!(last.maximised && !last.fullscreen);
        }
    }

    /// Under X11 and Wayland the opening asks for a remembered state as the
    /// window appears, without reading the ordinary window beneath it.
    /// Where that state is still awaited when the tracker is armed, since
    /// it comes late, or never, as on a tiling desktop that maximises
    /// nothing, the window the desktop shows is the desktop's too: nothing
    /// is written where the state never comes, and where it comes and the
    /// player leaves it, the flag alone, over the window remembered. So for
    /// a maximise and for a fullscreen. The control is an opening that had
    /// read the window, whose later window is the player's.
    #[test]
    fn a_desktops_window_beneath_an_awaited_state_is_not_written() {
        let under_wayland = |reading: HostWindow| HostWindow {
            place: None,
            minimised: None,
            primary: None,
            ..reading
        };
        let asked = Ordinary {
            window: rest::Window {
                size: UVec2::new(1200, 800),
                place: None,
            },
            on: None,
        };
        // The state awaited is a maximise, or else a fullscreen.
        for (wayland, fullscreen) in [(false, false), (true, false), (false, true), (true, true)] {
            let state = if fullscreen {
                r#""fullscreen":true"#
            } else {
                r#""maximised":true"#
            };
            let saved = if wayland {
                r#"{"version":1,"screens":[{"kind":"wayland","used":1,"size":[1200,800],"maximised":false,"fullscreen":false}]}"#
                    .replace(&state.replace("true", "false"), state)
            } else {
                SAVED_UNDER_X11.replace(&state.replace("true", "false"), state)
            };
            let read = |reading: HostWindow| {
                if wayland {
                    under_wayland(reading)
                } else {
                    reading
                }
            };
            let tile = read(window_at((2, 50), (2556, 1368)));
            for unread in [true, false] {
                for arrives in [false, true] {
                    let label = format!(
                        "wayland {wayland}, fullscreen {fullscreen}, unread {unread}, arrives {arrives}"
                    );
                    let kept = Kept::holding(&saved);
                    let (mut memory, _) = WindowMemory::load(
                        host(None, StateReturn::AsShown),
                        Box::new(kept.clone()),
                    );
                    let first = if arrives {
                        read(window_at((680, 320), (1200, 800)))
                    } else {
                        tile.clone()
                    };
                    let awaited = |asked| if asked { Asked::Awaited } else { Asked::No };
                    memory.arm(
                        Duration::ZERO,
                        Opened {
                            ordinary: Some(asked),
                            ordinary_unread: unread,
                            maximised: awaited(!fullscreen),
                            fullscreen: awaited(fullscreen),
                            ..default()
                        },
                        Some(&first),
                    );
                    // The window stands for longer than it takes to come to
                    // rest before the state arrives.
                    let mut now = stand(&mut memory, &first, Duration::ZERO, secs(1.5));
                    if arrives {
                        let mut arrived = if fullscreen {
                            read(window_at((0, 0), (2560, 1440)))
                        } else {
                            read(window_at((0, 0), (2560, 1377)))
                        };
                        arrived.maximised = !fullscreen;
                        arrived.fullscreen = fullscreen;
                        now = stand(&mut memory, &arrived, now, secs(5.0));
                        assert!(kept.saves.lock().unwrap().is_empty(), "{label}");
                    }
                    now = stand(&mut memory, &tile, now, secs(5.0));
                    memory.close(Some(now), Some(&tile));
                    let saved = kept.saved();
                    match (unread, arrives) {
                        (true, false) => assert!(saved.is_empty(), "{label}: {saved:?}"),
                        (true, true) => {
                            assert_eq!(saved.len(), 1, "{label}");
                            assert_eq!(saved[0].size, UVec2::new(1200, 800), "{label}");
                            assert!(!saved[0].maximised && !saved[0].fullscreen, "{label}");
                        }
                        (false, _) => {
                            let last = saved.last().expect(&label);
                            assert_eq!(last.size, UVec2::new(2556, 1368), "{label}");
                            assert!(!last.maximised && !last.fullscreen, "{label}");
                        }
                    }
                }
            }
        }
    }

    /// Where the opening entered a remembered state before it could read
    /// the window, the ordinary window the desktop gives on the way out is
    /// the desktop's: under a tiling window manager it is the tile, and it
    /// is not written. What the player does to it afterwards is. The
    /// control is the same from an opening that had read the window.
    #[test]
    fn the_window_a_desktop_gives_beneath_an_unread_opening_is_not_written() {
        let fullscreen_saved =
            SAVED_UNDER_X11.replace(r#""fullscreen":false"#, r#""fullscreen":true"#);
        let asked = Ordinary {
            window: rest::Window {
                size: UVec2::new(1200, 800),
                place: None,
            },
            on: under_x11(),
        };
        let start = |kept: &Kept, ordinary_unread: bool| {
            let (mut memory, warning) =
                WindowMemory::load(host(None, StateReturn::AsShown), Box::new(kept.clone()));
            assert_eq!(warning, None);
            let mut fullscreen = window_at((0, 0), (2560, 1440));
            fullscreen.fullscreen = true;
            memory.arm(
                Duration::ZERO,
                Opened {
                    ordinary: Some(asked),
                    ordinary_unread,
                    fullscreen: Asked::Entered,
                    ..default()
                },
                Some(&fullscreen),
            );
            let now = stand(&mut memory, &fullscreen, Duration::ZERO, secs(5.0));
            assert!(kept.saves.lock().unwrap().is_empty());
            (memory, now)
        };
        // The tile a tiling window manager gives the window.
        let tile = window_at((2, 50), (2556, 1368));

        let kept = Kept::holding(&fullscreen_saved);
        let (mut memory, now) = start(&kept, true);
        let now = stand(&mut memory, &tile, now, secs(5.0));
        assert_eq!(
            kept.saved(),
            [UsedLast {
                fullscreen: false,
                ..UsedLast::of_json(&fullscreen_saved)
            }],
            "the flag alone"
        );
        // The player then floats the window and makes it smaller.
        let floated = window_at((400, 300), (1100, 700));
        stand(&mut memory, &floated, now, secs(5.0));
        assert_eq!(kept.saved().len(), 2);
        assert_eq!(kept.saved()[1].size, UVec2::new(1100, 700));

        let kept = Kept::holding(&fullscreen_saved);
        let (mut memory, now) = start(&kept, false);
        stand(&mut memory, &tile, now, secs(5.0));
        assert_eq!(
            kept.saved().last().map(|saved| saved.size),
            Some(UVec2::new(2556, 1368)),
            "the control"
        );
    }

    /// A window covering its whole screen is not an ordinary one, whatever
    /// the flags say: under X11 a fullscreen the window manager entered by
    /// itself is not reported as one.
    #[test]
    fn a_window_covering_its_screen_is_not_an_ordinary_one() {
        let kept = Kept::holding(SAVED);
        let mut memory = memory(&kept);
        let window = window_at((300, 200), (1200, 800));
        memory.arm(
            Duration::ZERO,
            Opened {
                ordinary: Some(saved_ordinary()),
                ..default()
            },
            Some(&window),
        );
        let covering = window_at((0, 0), (2560, 1440));
        let now = stand(&mut memory, &covering, Duration::ZERO, secs(10.0));
        assert!(kept.saves.lock().unwrap().is_empty());
        // The control: one pixel short of covering is a window.
        let nearly = window_at((0, 0), (2560, 1439));
        stand(&mut memory, &nearly, now, secs(2.0));
        assert_eq!(kept.saved().len(), 1);
        assert_eq!(kept.saved()[0].size, UVec2::new(2560, 1439));
    }

    /// At a close request the window is read once more, and a change not
    /// yet settled is taken, with the last write waited for. Within
    /// [`CLOSING_GUARD`] of a flag's change the ordinary window is not
    /// taken, and the flag is.
    #[test]
    fn a_close_takes_the_last_reading_and_waits_for_the_write() {
        let kept = Kept::holding(SAVED);
        let mut memory = memory(&kept);
        let window = window_at((300, 200), (1200, 800));
        memory.arm(
            Duration::ZERO,
            Opened {
                ordinary: Some(saved_ordinary()),
                ..default()
            },
            Some(&window),
        );
        let now = stand(&mut memory, &window, Duration::ZERO, secs(5.0));
        // Resized, and closed a tenth of a second later.
        let resized = window_at((300, 200), (1500, 900));
        memory.close(Some(now + secs(0.1)), Some(&resized));
        assert_eq!(kept.saved().len(), 1);
        assert_eq!(kept.saved()[0].size, UVec2::new(1500, 900));
        assert_eq!(*kept.flushes.lock().unwrap(), [FLUSH_LIMIT]);
        assert!(!memory.is_armed(), "nothing more is read");

        // Left fullscreen, and closed half a second later, in a reading
        // that looks like a small window on its way back.
        let fullscreen = SAVED.replace(r#""fullscreen":false"#, r#""fullscreen":true"#);
        let kept = Kept::holding(&fullscreen);
        let mut memory = self::memory(&kept);
        let mut covering = window_at((0, 0), (2560, 1440));
        covering.fullscreen = true;
        memory.arm(
            Duration::ZERO,
            Opened {
                ordinary: Some(saved_ordinary()),
                fullscreen: Asked::Entered,
                ..default()
            },
            Some(&covering),
        );
        let now = stand(&mut memory, &covering, Duration::ZERO, secs(5.0));
        let midway = window_at((150, 100), (1900, 1100));
        memory.sample(now, &midway);
        memory.close(Some(now + secs(0.5)), Some(&midway));
        assert_eq!(
            kept.saved(),
            [UsedLast {
                fullscreen: false,
                ..saved_last(&memory)
            }]
        );
    }

    /// At the game's end the last reading decides what has not come to
    /// rest. An ordinary window with no flag changed within
    /// [`CLOSING_GUARD`] is written for the screen the reading shows it on:
    /// a carry, where that is another than the one it last rested on. A
    /// state entered or left and not yet written is written only where the
    /// reading shows the window on the screen it last rested on: that
    /// screen's two states, over the window it keeps. Shown on another
    /// screen, nothing is written for either.
    #[test]
    fn a_close_writes_for_the_screen_its_last_reading_shows() {
        let resting = with_both(window_at((300, 200), (1200, 800)));
        let start = |kept: &Kept| {
            let mut memory = memory(kept);
            memory.arm(
                Duration::ZERO,
                Opened {
                    ordinary: Some(saved_ordinary()),
                    ..default()
                },
                Some(&resting),
            );
            let now = stand(&mut memory, &resting, Duration::ZERO, secs(5.0));
            assert!(kept.saves.lock().unwrap().is_empty());
            (memory, now)
        };

        // Dragged onto the television, and closed a tenth of a second
        // later.
        let kept = Kept::holding(SAVED);
        let (mut memory, now) = start(&kept);
        let dragged = on_the_television(window_at((3000, 300), (1800, 1200)));
        memory.sample(now, &dragged);
        memory.close(Some(now + secs(0.1)), Some(&dragged));
        let written = kept.documents();
        assert_eq!(written.len(), 1);
        assert_eq!(
            kept.saved()[0],
            UsedLast {
                size: UVec2::new(1200, 800),
                place: Some(IVec2::new(440, 300)),
                maximised: false,
                fullscreen: false,
                screen: the_televisions(),
            },
            "a carry"
        );
        assert_eq!(
            arranged(&written[0], mark()),
            arranged(memory.saved().unwrap(), mark()),
            "the first screen's stands"
        );

        // Maximised where it rested, and closed half a second later.
        let kept = Kept::holding(SAVED);
        let (mut memory, now) = start(&kept);
        let mut maximised = with_both(window_at((-8, -8), (2560, 1377)));
        maximised.maximised = true;
        memory.sample(now, &maximised);
        memory.close(Some(now + secs(0.5)), Some(&maximised));
        assert_eq!(
            kept.saved(),
            [UsedLast {
                maximised: true,
                ..saved_last(&memory)
            }]
        );

        // Maximised on the television, and closed half a second later.
        let kept = Kept::holding(SAVED);
        let (mut memory, now) = start(&kept);
        let mut there = on_the_television(window_at((2552, -8), (3840, 2097)));
        there.maximised = true;
        memory.sample(now, &there);
        memory.close(Some(now + secs(0.5)), Some(&there));
        assert!(kept.saves.lock().unwrap().is_empty(), "another screen");
        assert_eq!(*kept.flushes.lock().unwrap(), [FLUSH_LIMIT]);
    }

    /// A quit that runs no frame drops the memory, which records from the
    /// last reading taken and waits for the write.
    #[test]
    fn dropping_the_memory_takes_the_last_reading_and_waits_for_the_write() {
        let kept = Kept::holding(SAVED);
        let mut memory = memory(&kept);
        let window = window_at((300, 200), (1200, 800));
        memory.arm(
            Duration::ZERO,
            Opened {
                ordinary: Some(saved_ordinary()),
                ..default()
            },
            Some(&window),
        );
        let now = stand(&mut memory, &window, Duration::ZERO, secs(5.0));
        memory.sample(now, &window_at((640, 360), (1200, 800)));
        drop(memory);
        assert_eq!(kept.saved().len(), 1);
        assert_eq!(kept.saved()[0].place, Some(IVec2::new(640, 360)));
        assert_eq!(*kept.flushes.lock().unwrap(), [FLUSH_LIMIT]);

        // One never armed has nothing to record and nothing to wait for.
        let kept = Kept::holding(SAVED);
        drop(self::memory(&kept));
        assert!(kept.saves.lock().unwrap().is_empty());
        assert!(kept.flushes.lock().unwrap().is_empty());
    }

    /// Command-Q on a Mac runs no frame, and the memory is dropped: the
    /// screen and flags of the last reading taken decide as a close's
    /// would. A fullscreen entered where the window last rested, and not
    /// yet at rest, is written for that screen; one entered on another
    /// screen is not written at all.
    #[test]
    fn a_quit_on_a_mac_goes_by_the_last_reading_taken() {
        let resting = with_both(window_at((300, 200), (1200, 800)));
        let mut here = with_both(window_at((0, 0), (2560, 1440)));
        here.fullscreen = true;
        let mut there = on_the_television(window_at((2560, 0), (3840, 2160)));
        there.fullscreen = true;
        for (last, written) in [(&here, true), (&there, false)] {
            let kept = Kept::holding(SAVED);
            let (mut memory, warning) = WindowMemory::load(
                host(Some(DesktopUnit::Points), StateReturn::BeforeShown),
                Box::new(kept.clone()),
            );
            assert_eq!(warning, None);
            memory.arm(
                Duration::ZERO,
                Opened {
                    ordinary: Some(saved_ordinary()),
                    ..default()
                },
                Some(&resting),
            );
            let now = stand(&mut memory, &resting, Duration::ZERO, secs(5.0));
            memory.sample(now, last);
            memory.sample(now + SAMPLE_EVERY, last);
            drop(memory);
            assert_eq!(*kept.flushes.lock().unwrap(), [FLUSH_LIMIT]);
            if written {
                let fullscreen = UsedLast {
                    fullscreen: true,
                    ..UsedLast::of_json(SAVED)
                };
                assert_eq!(kept.saved(), [fullscreen]);
            } else {
                assert!(kept.saves.lock().unwrap().is_empty(), "another screen");
            }
        }
    }

    /// Where the desktop places the window no place is kept; under
    /// Wayland, where the game is told nothing of where its window is, no
    /// screen either. A fractional scale is brought back to logical
    /// pixels, rounded: 1302 pixels at 125% are 1041.6, kept as 1042, and
    /// a size cut short instead would lose a pixel at every start.
    #[test]
    fn a_reading_is_kept_as_the_host_allows() {
        let reading = HostWindow {
            pixels: UVec2::new(1302, 1000),
            scale: 1.25,
            ..window_at((40, 60), (0, 0))
        };
        let on = |place| {
            let (memory, _) =
                WindowMemory::load(host(place, StateReturn::AsShown), Box::new(Kept::default()));
            memory
        };
        let window = rest::Window {
            size: UVec2::new(1042, 800),
            place: Some(IVec2::new(40, 60)),
        };
        assert_eq!(
            on(WINDOWS).ordinary_in(&reading),
            Some(Ordinary {
                window,
                on: placed(mark()),
            })
        );
        // X11: the primary screen, whether the window stands on it, and no
        // place.
        let unplaced = rest::Window {
            place: None,
            ..window
        };
        assert_eq!(
            on(None).ordinary_in(&reading),
            Some(Ordinary {
                window: unplaced,
                on: under_x11(),
            })
        );
        // Wayland: the one arrangement that belongs to no screen.
        let unread = HostWindow {
            place: None,
            minimised: None,
            ..reading.clone()
        };
        assert_eq!(
            on(None).ordinary_in(&unread),
            Some(Ordinary {
                window: unplaced,
                on: Some(ScreenUsed {
                    kind: ScreenKind::Wayland,
                    mark: None,
                    turn: 0,
                    on_its_screen: true,
                }),
            })
        );
        // A host that keeps a place has no use for a window on no screen:
        // one that no listed screen holds any of. Under X11 it is on the
        // primary screen as the game keeps screens there, and not on one
        // alike it.
        let nowhere = HostWindow {
            screen: None,
            place: Some(IVec2::new(9000, 9000)),
            ..reading.clone()
        };
        assert_eq!(on(WINDOWS).ordinary_in(&nowhere), None);
        let under_x11 = on(None).ordinary_in(&nowhere).and_then(|kept| kept.on);
        assert_eq!(under_x11.map(|on| on.on_its_screen), Some(false));
    }

    /// A window past the document's bounds is not written: the game would
    /// refuse to read it back.
    #[test]
    fn a_window_past_the_bounds_is_not_written() {
        let kept = Kept::holding(SAVED);
        let mut memory = memory(&kept);
        memory.arm(
            Duration::ZERO,
            Opened {
                ordinary: Some(saved_ordinary()),
                ..default()
            },
            None,
        );
        let mut vast = window_at((300, 200), (9000, 800));
        vast.screen = Some(crate::platform::HostScreen {
            pixels: UVec2::new(20_000, 1440),
            ..one_screen()
        });
        let now = stand(&mut memory, &vast, Duration::ZERO, secs(3.0));
        assert!(kept.saves.lock().unwrap().is_empty());
        // The control: within them, it is.
        vast.pixels.x = 8192;
        stand(&mut memory, &vast, now, secs(3.0));
        assert_eq!(kept.saved().len(), 1);
    }

    /// The screen kept with an ordinary window is the one holding most of
    /// it by the next start's own test, whatever screen the system names
    /// for the window: the two can differ for a window lying across two
    /// screens, and a hidden window may be named on none. A window no
    /// listed screen holds any of is on none of them.
    #[test]
    fn the_screen_kept_is_the_one_holding_most_of_the_window() {
        let memory = memory(&Kept::default());
        let screen_of = |reading: &HostWindow| memory.as_kept(reading).on.and_then(|on| on.mark);
        // 760 of its 1200 pixels across are on the first screen, and the
        // system names the television.
        let across = HostWindow {
            screen: Some(television()),
            ..with_both(window_at((1800, 200), (1200, 800)))
        };
        assert_eq!(screen_of(&across), mark());
        // The control: 1040 of them on the television, named on the first.
        let mostly = with_both(window_at((2400, 200), (1200, 800)));
        assert_eq!(screen_of(&mostly), the_televisions());
        // Named on no screen, and found on one.
        let hidden = HostWindow {
            screen: None,
            ..with_both(window_at((300, 200), (1200, 800)))
        };
        assert_eq!(screen_of(&hidden), mark());
        // Off every screen, whatever the system names.
        let nowhere = HostWindow {
            screen: Some(television()),
            ..with_both(window_at((9000, 9000), (1200, 800)))
        };
        assert_eq!(memory.as_kept(&nowhere).on, None);
    }

    /// On Windows, Win+Shift+Left moved the game's fullscreen window, on a
    /// monitor above the laptop, to (0, -1033) at 3840 by 2160 pixels,
    /// across both screens and still fullscreen. The monitor holds 1033
    /// rows of 3735 pixels of it and the laptop 1127 rows of 3420:
    /// 3,858,255 pixels against 3,854,340. So the window stands on the
    /// monitor, where it rested, by a hair, and nothing is written. Three
    /// rows lower the laptop holds more of it, and the fullscreen is
    /// carried there and written for the laptop.
    #[test]
    fn a_fullscreen_window_across_two_screens_is_on_the_one_holding_most() {
        let laptop = HostScreen {
            origin: IVec2::ZERO,
            pixels: UVec2::new(3420, 2146),
            scale: 2.0,
        };
        let monitor = HostScreen {
            origin: IVec2::new(-105, -2160),
            pixels: UVec2::new(3840, 2160),
            scale: 1.0,
        };
        let the_monitors = Some(ScreenMark::of(monitor.pixels, 1.0));
        let the_laptops = Some(ScreenMark::of(laptop.pixels, 2.0));
        let fullscreen_at = |corner: (i32, i32)| HostWindow {
            fullscreen: true,
            screen: Some(monitor),
            screens: vec![laptop, monitor],
            ..window_at(corner, (3840, 2160))
        };
        const ON_THE_MONITOR: &str = r#"{"version":1,"screens":[{"kind":"placed","width":3840,"height":2160,"scale":1000,"turn":0,"used":1,"size":[1800,1000],"place":[605,360],"maximised":false,"fullscreen":true}]}"#;
        let start = |kept: &Kept| {
            let mut memory = memory(kept);
            let opened = fullscreen_at((-105, -2160));
            memory.arm(
                Duration::ZERO,
                Opened {
                    ordinary: Some(Ordinary {
                        window: rest::Window {
                            size: UVec2::new(1800, 1000),
                            place: Some(IVec2::new(605, 360)),
                        },
                        on: placed(the_monitors),
                    }),
                    fullscreen: Asked::Entered,
                    ..default()
                },
                Some(&opened),
            );
            let now = stand(&mut memory, &opened, Duration::ZERO, secs(5.0));
            (memory, now)
        };

        let kept = Kept::holding(ON_THE_MONITOR);
        let (mut memory, now) = start(&kept);
        let across = fullscreen_at((0, -1033));
        let on = memory.as_kept(&across).on.and_then(|on| on.mark);
        assert_eq!(on, the_monitors);
        let now = stand(&mut memory, &across, now, secs(5.0));
        memory.close(Some(now), Some(&across));
        assert!(kept.saves.lock().unwrap().is_empty());

        // The control: three rows lower.
        let kept = Kept::holding(ON_THE_MONITOR);
        let (mut memory, now) = start(&kept);
        let lower = fullscreen_at((0, -1030));
        assert_eq!(
            memory.as_kept(&lower).on.and_then(|on| on.mark),
            the_laptops
        );
        stand(&mut memory, &lower, now, secs(5.0));
        assert_eq!(
            kept.saved(),
            [UsedLast {
                size: UVec2::new(1800, 1000),
                place: None,
                maximised: false,
                fullscreen: true,
                screen: the_laptops,
            }]
        );
    }

    /// After any change in the list of screens the window's next rest is
    /// the system's. Where the change did not touch the window - a screen
    /// it was never on came and went - what the player does after that rest
    /// is theirs, the window they leave a state for included: the control
    /// is the same with no change in the list. Under X11, where the
    /// document knows the window only by the primary screen, any screen
    /// leaving is taken as the window's own; under Wayland, where the game
    /// knows nothing of the window's screen, so is any screen leaving, and
    /// a screen joining at the head of the list is not. Where the system
    /// carried the window in its state from a screen that went, or put it
    /// on a screen that came, the ordinary window beneath that state is the
    /// system's: the window the player then leaves the state for is not
    /// written, and the flag is, over the window the screen keeps. The X11
    /// legs test the logic alone: under X11 winit 0.30.13 shows the running
    /// game no change in the list until it reads the list again (the module
    /// docs).
    #[test]
    fn any_change_in_the_list_of_screens_makes_the_next_rest_the_systems() {
        let resting = window_at((300, 200), (1200, 800));
        let mut maximised = window_at((-8, -8), (2560, 1377));
        maximised.maximised = true;
        // Where the player drops the window, dragging it out of maximise.
        let dropped = window_at((500, 300), (1100, 700));

        // The television comes and goes while the window is maximised on
        // the first screen, where its ordinary window is too.
        let run = |place: Option<DesktopUnit>, comes_and_goes: bool| {
            let kept = Kept::holding(if place.is_some() {
                SAVED
            } else {
                SAVED_UNDER_X11
            });
            let (mut memory, _) = WindowMemory::load(
                host(place, StateReturn::BeforeShown),
                Box::new(kept.clone()),
            );
            let known = if place.is_some() {
                saved_ordinary()
            } else {
                Ordinary {
                    window: rest::Window {
                        place: None,
                        ..saved_ordinary().window
                    },
                    on: under_x11(),
                }
            };
            memory.arm(
                Duration::ZERO,
                Opened {
                    ordinary: Some(known),
                    ..default()
                },
                Some(&resting),
            );
            let now = stand(&mut memory, &resting, Duration::ZERO, secs(3.0));
            let now = stand(&mut memory, &maximised, now, secs(3.0));
            assert_eq!(kept.saved().len(), 1, "the player's maximise");
            let in_between = if comes_and_goes {
                with_both(maximised.clone())
            } else {
                maximised.clone()
            };
            let now = stand(&mut memory, &in_between, now, secs(3.0));
            let now = stand(&mut memory, &maximised, now, secs(3.0));
            assert_eq!(kept.saved().len(), 1);
            stand(&mut memory, &dropped, now, secs(3.0));
            kept.saved().last().copied().unwrap()
        };
        for (place, comes_and_goes, size) in [
            (WINDOWS, true, (1100, 700)),
            (WINDOWS, false, (1100, 700)),
            (None, true, (1200, 800)),
            (None, false, (1100, 700)),
        ] {
            let last = run(place, comes_and_goes);
            assert!(!last.maximised);
            assert_eq!(
                last.size,
                UVec2::new(size.0, size.1),
                "{place:?}, the television came and went: {comes_and_goes}"
            );
        }

        // The screen the state stands on goes. The system carries the
        // maximised window to the first screen, and the window the player
        // then leaves the state for is not written.
        let kept = Kept::holding(SAVED);
        let mut memory = memory(&kept);
        let both = with_both(resting.clone());
        memory.arm(
            Duration::ZERO,
            Opened {
                ordinary: Some(saved_ordinary()),
                ..default()
            },
            Some(&both),
        );
        let now = stand(&mut memory, &both, Duration::ZERO, secs(3.0));
        let mut there = on_the_television(window_at((2552, -8), (3840, 2097)));
        there.maximised = true;
        let now = stand(&mut memory, &there, now, secs(3.0));
        assert_eq!(kept.saved().len(), 1);
        assert_eq!(kept.saved()[0].screen, the_televisions());
        let now = stand(&mut memory, &maximised, now, secs(3.0));
        assert_eq!(kept.saved().len(), 1, "carried by the system");
        stand(&mut memory, &dropped, now, secs(3.0));
        assert_eq!(kept.saved().len(), 2, "the flag, which the player changed");
        assert_eq!(kept.saved()[1], UsedLast::of_json(SAVED));

        // The television comes back, and the system puts the window,
        // maximised, on it straight away, as Windows did when a display
        // came back. Leaving that maximise shows the system's window.
        drop(memory);
        let kept = Kept::holding(SAVED);
        let mut memory = self::memory(&kept);
        memory.arm(
            Duration::ZERO,
            Opened {
                ordinary: Some(saved_ordinary()),
                ..default()
            },
            Some(&resting),
        );
        let now = stand(&mut memory, &resting, Duration::ZERO, secs(3.0));
        let now = stand(&mut memory, &maximised, now, secs(3.0));
        assert_eq!(kept.saved().len(), 1, "the player's maximise");
        let now = stand(&mut memory, &with_both(maximised.clone()), now, secs(0.25));
        let now = stand(&mut memory, &with_both(there.clone()), now, secs(3.0));
        assert_eq!(kept.saved().len(), 1, "put there by the system");
        let left_there = on_the_television(window_at((3000, 400), (1100, 700)));
        stand(&mut memory, &left_there, now, secs(3.0));
        // The flag, which the player changed, over the size last settled,
        // since the television has no window of its own: the size of the
        // window the system showed, 733 by 467, written so and read back at
        // the minimum, and no place, since that window is the system's.
        let written = kept.saves.lock().unwrap()[1].clone();
        assert!(written.contains(r#""size":[733,467]"#), "{written}");
        let saved = kept.saved();
        assert_eq!(saved.len(), 2);
        assert_eq!(
            saved[1],
            UsedLast {
                size: UVec2::new(1040, 600),
                place: None,
                maximised: false,
                fullscreen: false,
                screen: the_televisions(),
            }
        );

        // Under Wayland, where the game is told nothing of the window's
        // screen and winit names no primary one, only a screen leaving is
        // the window's own. A television that joins at the head of the
        // list leaves the window the player then comes to theirs; once it
        // goes, the window beneath the maximise is the system's.
        let under_wayland = |reading: HostWindow| HostWindow {
            place: None,
            minimised: None,
            primary: None,
            ..reading
        };
        let television_first = |reading: HostWindow| HostWindow {
            screens: vec![television(), one_screen()],
            ..reading
        };
        let run = |television_goes: bool| {
            let kept = Kept::holding(
                r#"{"version":1,"screens":[{"kind":"wayland","used":1,"size":[1200,800],"maximised":false,"fullscreen":false}]}"#,
            );
            let (mut memory, _) =
                WindowMemory::load(host(None, StateReturn::BeforeShown), Box::new(kept.clone()));
            let resting = under_wayland(resting.clone());
            let maximised = under_wayland(maximised.clone());
            memory.arm(
                Duration::ZERO,
                Opened {
                    ordinary: memory.ordinary_in(&resting),
                    ..default()
                },
                Some(&resting),
            );
            let now = stand(&mut memory, &resting, Duration::ZERO, secs(3.0));
            let now = stand(&mut memory, &maximised, now, secs(3.0));
            assert_eq!(kept.saved().len(), 1, "the player's maximise");
            let mut now = stand(
                &mut memory,
                &television_first(maximised.clone()),
                now,
                secs(3.0),
            );
            let mut dropped = under_wayland(dropped.clone());
            if television_goes {
                now = stand(&mut memory, &maximised, now, secs(3.0));
            } else {
                dropped = television_first(dropped);
            }
            assert_eq!(kept.saved().len(), 1);
            stand(&mut memory, &dropped, now, secs(3.0));
            let saved = kept.saved();
            assert_eq!(saved.len(), 2, "the flag, which the player changed");
            assert!(!saved[1].maximised);
            saved[1].size
        };
        assert_eq!(run(false), UVec2::new(1100, 700), "the player's window");
        assert_eq!(run(true), UVec2::new(1200, 800), "the system's window");
    }

    /// Where the system put the window in its state with a change in the
    /// list, a second change before the window rests - another monitor, or
    /// the screens laid out again - leaves that so: the window beneath is
    /// still the system's. Once where the window's own screen left and the
    /// system carried it maximised to the first, and once where a screen
    /// joined and the system put it maximised there; each beside the same
    /// with no second change.
    #[test]
    fn a_second_change_in_the_list_keeps_the_window_beneath_the_systems() {
        let third = HostScreen {
            origin: IVec2::new(-1920, 0),
            pixels: UVec2::new(1920, 1080),
            scale: 1.0,
        };
        let with = |screens: &[HostScreen], reading: HostWindow| HostWindow {
            screens: screens.to_vec(),
            ..reading
        };
        let mut maximised = window_at((-8, -8), (2560, 1377));
        maximised.maximised = true;
        let mut on_it = on_the_television(window_at((2552, -8), (3840, 2097)));
        on_it.maximised = true;
        for second_change in [false, true] {
            // The television leaves while the window is maximised on it.
            let kept = Kept::holding(SAVED);
            let mut memory = memory(&kept);
            let resting = with_both(window_at((300, 200), (1200, 800)));
            memory.arm(
                Duration::ZERO,
                Opened {
                    ordinary: Some(saved_ordinary()),
                    ..default()
                },
                Some(&resting),
            );
            let now = stand(&mut memory, &resting, Duration::ZERO, secs(3.0));
            let now = stand(&mut memory, &on_it, now, secs(3.0));
            assert_eq!(kept.saved().len(), 1);
            memory.sample(now, &maximised);
            let now = now + SAMPLE_EVERY;
            let screens = if second_change {
                vec![one_screen(), third]
            } else {
                vec![one_screen()]
            };
            let now = stand(
                &mut memory,
                &with(&screens, maximised.clone()),
                now,
                secs(3.0),
            );
            assert_eq!(kept.saved().len(), 1, "the system's rest");
            let beneath = with(&screens, window_at((440, 300), (1600, 1000)));
            stand(&mut memory, &beneath, now, secs(3.0));
            let first = arranged(kept.documents().last().unwrap(), mark()).unwrap();
            assert_eq!(
                (first.size, first.place, first.maximised),
                (UVec2::new(1200, 800), Some(IVec2::new(300, 200)), false),
                "a screen left, second change {second_change}"
            );

            // The television joins while the window is maximised on the
            // first screen, and the system puts it maximised there.
            drop(memory);
            let kept = Kept::holding(SAVED);
            let mut memory = self::memory(&kept);
            let resting = window_at((300, 200), (1200, 800));
            memory.arm(
                Duration::ZERO,
                Opened {
                    ordinary: Some(saved_ordinary()),
                    ..default()
                },
                Some(&resting),
            );
            let now = stand(&mut memory, &resting, Duration::ZERO, secs(3.0));
            let now = stand(&mut memory, &maximised, now, secs(3.0));
            assert_eq!(kept.saved().len(), 1, "the player's maximise");
            let now = stand(&mut memory, &with_both(maximised.clone()), now, secs(0.25));
            let screens = if second_change {
                vec![one_screen(), television(), third]
            } else {
                vec![one_screen(), television()]
            };
            // The second change comes before the system's move, within a
            // second of the television joining.
            let now = stand(
                &mut memory,
                &with(&screens, maximised.clone()),
                now,
                secs(0.0),
            );
            let now = stand(&mut memory, &with(&screens, on_it.clone()), now, secs(3.0));
            assert_eq!(kept.saved().len(), 1, "put there by the system");
            let left_there = HostWindow {
                screens: screens.clone(),
                ..on_the_television(window_at((3000, 400), (1650, 1050)))
            };
            stand(&mut memory, &left_there, now, secs(3.0));
            let televisions = arranged(kept.documents().last().unwrap(), the_televisions());
            assert_eq!(
                televisions.map(|arranged| (arranged.place, arranged.maximised)),
                Some((None, false)),
                "a screen joined, second change {second_change}"
            );
        }
    }

    /// A screen alike the window's own joining is found by its size and
    /// scale alone, so what counts as the system putting the window there
    /// is a reading that moved: onto another screen, or to another turn
    /// among screens alike. The game sits maximised on the first screen
    /// and a monitor joins; ten seconds later the player drags the window
    /// out of the maximise. With an alike monitor to the right the window
    /// never moved, and the drag is the player's, as with a television.
    /// With one to the left the window's turn went from 0 to 1 as it
    /// joined, which is the system's doing: the window beneath is the
    /// system's, and only the flag is written.
    #[test]
    fn an_alike_screen_joining_puts_the_window_there_only_where_it_moved() {
        let right = HostScreen {
            origin: IVec2::new(2560, 0),
            ..one_screen()
        };
        let left = HostScreen {
            origin: IVec2::new(-2560, 0),
            ..one_screen()
        };
        for (monitor, name) in [
            (right, "alike, right"),
            (television(), "unlike"),
            (left, "alike, left"),
        ] {
            let kept = Kept::holding(SAVED);
            let mut memory = memory(&kept);
            let resting = window_at((300, 200), (1200, 800));
            memory.arm(
                Duration::ZERO,
                Opened {
                    ordinary: Some(saved_ordinary()),
                    ..default()
                },
                Some(&resting),
            );
            let now = stand(&mut memory, &resting, Duration::ZERO, secs(3.0));
            let mut maximised = window_at((-8, -8), (2560, 1377));
            maximised.maximised = true;
            let now = stand(&mut memory, &maximised, now, secs(3.0));
            assert_eq!(kept.saved().len(), 1, "the player's maximise");
            let both = |reading: HostWindow| HostWindow {
                screens: vec![one_screen(), monitor],
                ..reading
            };
            let now = stand(&mut memory, &both(maximised.clone()), now, secs(10.0));
            let last = if monitor == left {
                let dropped = both(window_at((500, 300), (1100, 700)));
                stand(&mut memory, &dropped, now, secs(3.0));
                let last = kept.documents().pop().unwrap();
                let first = arranged(&last, mark()).unwrap();
                assert_eq!(
                    (first.size, first.place, first.maximised, first.turn),
                    (UVec2::new(1200, 800), Some(IVec2::new(300, 200)), false, 1),
                    "{name}"
                );
                continue;
            } else {
                let scale = monitor.scale;
                let dropped = HostWindow {
                    scale,
                    screen: Some(monitor),
                    ..both(window_at(
                        (3000, 300),
                        ((1100.0 * scale) as u32, (700.0 * scale) as u32),
                    ))
                };
                stand(&mut memory, &dropped, now, secs(3.0));
                kept.documents().pop().unwrap()
            };
            let monitors = ScreenMark::of(monitor.pixels, monitor.scale);
            let arranged = arranged(&last, Some(monitors)).expect(name);
            assert_eq!(
                (
                    arranged.size,
                    arranged.place,
                    arranged.maximised,
                    arranged.turn
                ),
                (
                    UVec2::new(1100, 700),
                    Some(IVec2::new(440, 300)),
                    false,
                    u32::from(monitor == right)
                ),
                "{name}"
            );
        }
    }

    /// Two screens alike, a monitor and a laptop's panel. The window is
    /// zoomed on the monitor; the monitor is unplugged and the system
    /// un-zooms the window on the panel; the monitor is plugged back in and
    /// the system zooms the window on it again. The window the player first
    /// comes to on un-zooming it is the system's, so the arrangement keeps
    /// its own ordinary window and only the flag is written. The panel is
    /// the main screen, at the desktop's corner throughout. With the
    /// monitor to the left, the window stands first among the two screens
    /// alike both before the monitor comes back (on the panel) and after
    /// (on the monitor), and the screen's corner tells the two apart. With
    /// the monitor to the right its turn changes as well. Where the monitor
    /// is the main screen, the next test.
    #[test]
    fn an_alike_screen_coming_back_on_either_side_takes_the_window_beneath() {
        let panel = one_screen();
        for monitor_left in [false, true] {
            let monitor = HostScreen {
                origin: IVec2::new(if monitor_left { -2560 } else { 2560 }, 0),
                ..one_screen()
            };
            let turn = u32::from(!monitor_left);
            let held = format!(
                r#"{{"version":1,"screens":[{{"kind":"placed","width":2560,"height":1440,"scale":1000,"turn":{turn},"used":1,"size":[1800,1000],"place":[60,40],"maximised":true,"fullscreen":false}}]}}"#
            );
            let kept = Kept::holding(&held);
            let (mut memory, _) = WindowMemory::load(
                host(Some(DesktopUnit::Points), StateReturn::BeforeShown),
                Box::new(kept.clone()),
            );
            let reading = |on: HostScreen,
                           screens: &[HostScreen],
                           window: ((u32, u32), (i32, i32)),
                           maximised: bool| {
                let ((width, height), (x, y)) = window;
                HostWindow {
                    place: Some(on.origin + IVec2::new(x, y)),
                    pixels: UVec2::new(width, height),
                    maximised,
                    screen: Some(on),
                    screens: screens.to_vec(),
                    ..window_at((0, 0), (1, 1))
                }
            };
            let both = [panel, monitor];
            let zoomed = reading(monitor, &both, ((2560, 1415), (0, 25)), true);
            memory.arm(
                Duration::ZERO,
                Opened {
                    ordinary: Some(Ordinary {
                        window: rest::Window {
                            size: UVec2::new(1800, 1000),
                            place: Some(IVec2::new(60, 40)),
                        },
                        on: Some(ScreenUsed {
                            kind: ScreenKind::Placed,
                            mark: mark(),
                            turn,
                            on_its_screen: true,
                        }),
                    }),
                    maximised: Asked::Entered,
                    ..default()
                },
                Some(&zoomed),
            );
            let mut now = stand(&mut memory, &zoomed, Duration::ZERO, secs(3.0));
            assert!(
                kept.saved().is_empty(),
                "monitor left {monitor_left}: the start"
            );
            let on_the_panel = reading(panel, &[panel], ((1710, 1000), (0, 60)), false);
            now = stand(&mut memory, &on_the_panel, now, secs(3.0));
            now = stand(&mut memory, &zoomed, now, secs(3.0));
            assert!(
                kept.saved().is_empty(),
                "monitor left {monitor_left}: the system's"
            );
            let unzoomed = reading(monitor, &both, ((1700, 1000), (100, 40)), false);
            stand(&mut memory, &unzoomed, now, secs(3.0));
            let last = kept.documents().pop().expect("the flag written");
            let shared = arranged(&last, mark()).unwrap();
            assert_eq!(
                (shared.size, shared.place, shared.maximised),
                (UVec2::new(1800, 1000), Some(IVec2::new(60, 40)), false),
                "monitor left {monitor_left}"
            );
        }
    }

    /// As above, where the monitor that leaves and comes back is the main
    /// screen (a Mac) or the primary one (Windows), and so lies at the
    /// desktop's corner whenever it is listed. While it is away the panel
    /// is laid out at that corner, so with the monitor on the left the
    /// window reads at the same turn and the same corner before its return
    /// (on the panel) and after (on the monitor). What tells the two apart
    /// is the state: the window goes from neither into one within a second
    /// of a screen of its mark joining, and that is the system entering it
    /// again. So the window the player first comes to on leaving it is the
    /// system's, and only the flag is written. A Mac and Windows, with the
    /// monitor on either side.
    #[test]
    fn an_alike_main_screen_coming_back_takes_the_window_beneath() {
        for (mac, monitor_left) in [(true, true), (true, false), (false, true), (false, false)] {
            let label = format!("a Mac {mac}, the monitor on the left {monitor_left}");
            let monitor = one_screen();
            let panel = HostScreen {
                origin: IVec2::new(if monitor_left { 2560 } else { -2560 }, 0),
                ..one_screen()
            };
            // The panel alone, laid out at the corner while the monitor is
            // away.
            let alone = one_screen();
            let turn = u32::from(!monitor_left);
            let held = format!(
                r#"{{"version":1,"screens":[{{"kind":"placed","width":2560,"height":1440,"scale":1000,"turn":{turn},"used":1,"size":[1800,1000],"place":[60,40],"maximised":true,"fullscreen":false}}]}}"#
            );
            let kept = Kept::holding(&held);
            let unit = if mac {
                DesktopUnit::Points
            } else {
                DesktopUnit::Pixels
            };
            let (mut memory, _) = WindowMemory::load(
                host(Some(unit), StateReturn::BeforeShown),
                Box::new(kept.clone()),
            );
            let reading = |on: HostScreen,
                           screens: &[HostScreen],
                           window: ((u32, u32), (i32, i32)),
                           maximised: bool| {
                let ((width, height), (x, y)) = window;
                HostWindow {
                    place: Some(on.origin + IVec2::new(x, y)),
                    pixels: UVec2::new(width, height),
                    maximised,
                    screen: Some(on),
                    screens: screens.to_vec(),
                    ..window_at((0, 0), (1, 1))
                }
            };
            let both = [monitor, panel];
            let maximised_frame = if mac {
                ((2560, 1415), (0, 25))
            } else {
                ((2560, 1377), (-8, -8))
            };
            let zoomed = reading(monitor, &both, maximised_frame, true);
            memory.arm(
                Duration::ZERO,
                Opened {
                    ordinary: Some(Ordinary {
                        window: rest::Window {
                            size: UVec2::new(1800, 1000),
                            place: Some(IVec2::new(60, 40)),
                        },
                        on: Some(ScreenUsed {
                            kind: ScreenKind::Placed,
                            mark: mark(),
                            turn,
                            on_its_screen: true,
                        }),
                    }),
                    maximised: Asked::Entered,
                    ..default()
                },
                Some(&zoomed),
            );
            let mut now = stand(&mut memory, &zoomed, Duration::ZERO, secs(3.0));
            assert!(kept.saved().is_empty(), "{label}: the start");
            let brought = if mac {
                ((1710, 1000), (0, 60))
            } else {
                ((2560, 1377), (0, 0))
            };
            let on_the_panel = reading(alone, &[alone], brought, false);
            now = stand(&mut memory, &on_the_panel, now, secs(3.0));
            now = stand(&mut memory, &zoomed, now, secs(3.0));
            assert!(kept.saved().is_empty(), "{label}: the system's");
            let unzoomed = reading(monitor, &both, ((1700, 1000), (100, 40)), false);
            stand(&mut memory, &unzoomed, now, secs(3.0));
            let last = kept.documents().pop().expect("the flag written");
            let shared = arranged(&last, mark()).unwrap();
            assert_eq!(
                (shared.size, shared.place, shared.maximised),
                (UVec2::new(1800, 1000), Some(IVec2::new(60, 40)), false),
                "{label}"
            );
        }
    }

    /// The price of the test above. A maximise the player makes within a
    /// second of a screen alike the window's own joining, the window
    /// staying on its screen, comes to rest as the first rest after a
    /// change in the list, which is the system's and writes nothing; and it
    /// is taken as the system's entering it again, so the window the player
    /// first comes to on leaving it is not written either. A maximise made
    /// later than that is the player's, and so is the window they then
    /// leave it for.
    #[test]
    fn a_state_entered_as_a_screen_alike_joins_is_taken_as_the_systems() {
        for within_a_second in [true, false] {
            let kept = Kept::holding(SAVED);
            let mut memory = memory(&kept);
            let resting = window_at((300, 200), (1200, 800));
            memory.arm(
                Duration::ZERO,
                Opened {
                    ordinary: Some(saved_ordinary()),
                    ..default()
                },
                Some(&resting),
            );
            let mut now = stand(&mut memory, &resting, Duration::ZERO, secs(3.0));
            let monitor = HostScreen {
                origin: IVec2::new(2560, 0),
                ..one_screen()
            };
            let joined = |reading: HostWindow| HostWindow {
                screens: vec![one_screen(), monitor],
                ..reading
            };
            let before_the_maximise = if within_a_second { 0.5 } else { 2.0 };
            now = stand(
                &mut memory,
                &joined(resting.clone()),
                now,
                secs(before_the_maximise),
            );
            let mut maximised = joined(window_at((-8, -8), (2560, 1377)));
            maximised.maximised = true;
            now = stand(&mut memory, &maximised, now, secs(3.0));
            let left = joined(window_at((400, 260), (1100, 700)));
            stand(&mut memory, &left, now, secs(3.0));
            if within_a_second {
                assert!(kept.saved().is_empty(), "nothing of it written");
                continue;
            }
            let last = kept.documents().pop().expect("the player's window written");
            let first = arranged(&last, mark()).unwrap();
            assert_eq!(
                (first.size, first.place, first.maximised),
                (UVec2::new(1100, 700), Some(IVec2::new(400, 260)), false)
            );
        }
    }

    /// A join that lays the window's own screen out again. The window sits
    /// maximised on the only screen, and a monitor alike it joins and
    /// becomes primary, taking the desktop's corner, so that the window's
    /// screen now lies to its left. The window never left its screen, but
    /// its screen's corner moved as a screen alike joined, and that is all
    /// the game can see of the system carrying a window to a screen that
    /// came back: it is taken as the system's. So the window the player
    /// first comes to on leaving the maximise is not written, and the
    /// arrangement keeps its own ordinary window. That loses the player's
    /// window, which is the lesser fault: taken as the player's, the
    /// system's window would be written wherever such a screen did come
    /// back.
    #[test]
    fn a_join_that_lays_the_windows_own_screen_out_again_is_the_systems() {
        let kept = Kept::holding(SAVED);
        let mut memory = memory(&kept);
        let resting = window_at((300, 200), (1200, 800));
        memory.arm(
            Duration::ZERO,
            Opened {
                ordinary: Some(saved_ordinary()),
                ..default()
            },
            Some(&resting),
        );
        let now = stand(&mut memory, &resting, Duration::ZERO, secs(3.0));
        let mut maximised = window_at((-8, -8), (2560, 1377));
        maximised.maximised = true;
        let now = stand(&mut memory, &maximised, now, secs(3.0));
        assert_eq!(kept.saved().len(), 1, "the player's maximise");
        let monitor = one_screen();
        let laid_out_again = HostScreen {
            origin: IVec2::new(-2560, 0),
            ..one_screen()
        };
        let on_its_screen = |reading: HostWindow| HostWindow {
            screen: Some(laid_out_again),
            screens: vec![monitor, laid_out_again],
            ..reading
        };
        let mut carried_along = on_its_screen(window_at((-2568, -8), (2560, 1377)));
        carried_along.maximised = true;
        let now = stand(&mut memory, &carried_along, now, secs(10.0));
        assert_eq!(kept.saved().len(), 1, "the join wrote nothing");
        let dropped = on_its_screen(window_at((-2060, 300), (1100, 700)));
        stand(&mut memory, &dropped, now, secs(3.0));
        let last = kept.documents().pop().unwrap();
        let first = arranged(&last, mark()).unwrap();
        assert_eq!(
            (first.size, first.place, first.maximised, first.turn),
            (UVec2::new(1200, 800), Some(IVec2::new(300, 200)), false, 0)
        );
    }

    /// Two screens alike side by side on Windows. The window at rest on the
    /// left one is dragged to the right one's top edge and maximised there,
    /// and the game is closed a quarter of a second later, before the
    /// maximise has rested. The close writes the state with the turn it
    /// stands at, the right screen's, so the next start opens maximised
    /// there.
    #[test]
    fn a_close_writes_the_turn_a_state_stands_at() {
        let right = HostScreen {
            origin: IVec2::new(2560, 0),
            ..one_screen()
        };
        let kept = Kept::holding(SAVED);
        let mut memory = memory(&kept);
        let resting = HostWindow {
            screens: vec![one_screen(), right],
            ..window_at((300, 200), (1200, 800))
        };
        memory.arm(
            Duration::ZERO,
            Opened {
                ordinary: Some(saved_ordinary()),
                ..default()
            },
            Some(&resting),
        );
        let now = stand(&mut memory, &resting, Duration::ZERO, secs(3.0));
        let mut there = HostWindow {
            screen: Some(right),
            screens: vec![one_screen(), right],
            ..window_at((2552, -8), (2560, 1377))
        };
        there.maximised = true;
        let now = stand(&mut memory, &there, now, secs(0.25));
        memory.close(Some(now), Some(&there));
        let last = kept
            .documents()
            .pop()
            .expect("the state written at the close");
        let shared = arranged(&last, mark()).unwrap();
        assert_eq!((shared.maximised, shared.turn), (true, 1));
    }

    /// Between two screens alike side by side, a window moved from one to
    /// the other at the same size and place from the corner, as
    /// Win+Shift+Arrow moves it, or maximised on one and then the other, is
    /// a use of the screen it comes to: the turn is written, so the next
    /// start opens there. So is a maximise the system carried the window to
    /// one of them in, from a screen that left, carried on to the other:
    /// the turn is written with the maximise held, though the screen's own
    /// window was saved ordinary. The control is a turn changed by the list
    /// alone, a screen alike joining on the left, which writes nothing.
    #[test]
    fn a_move_between_screens_alike_writes_the_turn() {
        let right = HostScreen {
            origin: IVec2::new(2560, 0),
            ..one_screen()
        };
        let on_both = |reading: HostWindow| HostWindow {
            screens: vec![one_screen(), right],
            ..reading
        };
        for maximised in [false, true] {
            let kept = Kept::holding(SAVED);
            let mut memory = memory(&kept);
            let resting = on_both(window_at((300, 200), (1200, 800)));
            memory.arm(
                Duration::ZERO,
                Opened {
                    ordinary: Some(saved_ordinary()),
                    ..default()
                },
                Some(&resting),
            );
            let mut now = stand(&mut memory, &resting, Duration::ZERO, secs(3.0));
            let moved = if maximised {
                let mut here = on_both(window_at((-8, -8), (2560, 1377)));
                here.maximised = true;
                now = stand(&mut memory, &here, now, secs(3.0));
                let mut there = on_both(window_at((2552, -8), (2560, 1377)));
                there.maximised = true;
                there
            } else {
                on_both(window_at((2860, 200), (1200, 800)))
            };
            stand(&mut memory, &moved, now, secs(3.0));
            let last = kept.documents().pop().expect("a document written");
            let arranged = arranged(&last, mark()).unwrap();
            assert_eq!(
                (arranged.turn, arranged.maximised),
                (1, maximised),
                "maximised {maximised}"
            );
        }

        // Maximised by the player on a television that then leaves, and
        // carried maximised to the first screen by the system, which is
        // written nowhere: carried on to the second, the turn is written
        // with the maximise held, over the screen's own window saved
        // ordinary.
        {
            let television = HostScreen {
                origin: IVec2::new(5120, 0),
                ..television()
            };
            let kept = Kept::holding(SAVED);
            let mut memory = memory(&kept);
            let resting = HostWindow {
                screens: vec![one_screen(), right, television],
                ..window_at((300, 200), (1200, 800))
            };
            memory.arm(
                Duration::ZERO,
                Opened {
                    ordinary: Some(saved_ordinary()),
                    ..default()
                },
                Some(&resting),
            );
            let now = stand(&mut memory, &resting, Duration::ZERO, secs(3.0));
            let maximised_on =
                |screen: HostScreen, place: (i32, i32), size: (u32, u32)| HostWindow {
                    maximised: true,
                    screen: Some(screen),
                    ..on_both(window_at(place, size))
                };
            let on_the_television = HostWindow {
                screens: resting.screens.clone(),
                ..maximised_on(television, (5112, -8), (3840, 2097))
            };
            let now = stand(&mut memory, &on_the_television, now, secs(3.0));
            assert_eq!(kept.saves.lock().unwrap().len(), 1, "the player's maximise");
            let carried = maximised_on(one_screen(), (-8, -8), (2560, 1377));
            let now = stand(&mut memory, &carried, now, secs(3.0));
            assert_eq!(kept.saves.lock().unwrap().len(), 1, "the system's carry");
            let there = maximised_on(right, (2552, -8), (2560, 1377));
            stand(&mut memory, &there, now, secs(3.0));
            let last = kept.documents().pop().expect("a document written");
            let shared = arranged(&last, mark()).unwrap();
            assert_eq!(
                (shared.turn, shared.maximised, shared.size),
                (1, true, UVec2::new(1200, 800)),
                "the system's maximise carried on"
            );
        }

        let left = HostScreen {
            origin: IVec2::new(-2560, 0),
            ..one_screen()
        };
        let kept = Kept::holding(SAVED);
        let mut memory = memory(&kept);
        let resting = window_at((300, 200), (1200, 800));
        memory.arm(
            Duration::ZERO,
            Opened {
                ordinary: Some(saved_ordinary()),
                ..default()
            },
            Some(&resting),
        );
        let now = stand(&mut memory, &resting, Duration::ZERO, secs(3.0));
        let joined = HostWindow {
            screens: vec![one_screen(), left],
            ..resting.clone()
        };
        stand(&mut memory, &joined, now, secs(5.0));
        assert!(kept.saves.lock().unwrap().is_empty(), "the list's doing");
    }

    /// Of two screens alike, one leaving the list is taken as the window's
    /// own, whichever of the two the window stood on: the list holds fewer
    /// of its size and scale than before. The window the player then leaves
    /// the maximise for is the system's and not written, and the flag is.
    /// The control is a screen of another size leaving: the window then left
    /// for is the player's.
    #[test]
    fn one_of_two_alike_screens_leaving_is_the_windows_own() {
        let right = HostScreen {
            origin: IVec2::new(2560, 0),
            ..one_screen()
        };
        let television = HostScreen {
            origin: IVec2::new(5120, 0),
            ..television()
        };
        let on_the_right = |reading: HostWindow, screens: &[HostScreen]| HostWindow {
            screen: Some(right),
            screens: screens.to_vec(),
            ..reading
        };
        for alike_leaves in [true, false] {
            let before = [one_screen(), right, television];
            let after: &[HostScreen] = if alike_leaves {
                &[right, television]
            } else {
                &[one_screen(), right]
            };
            let kept = Kept::holding(SAVED);
            let mut memory = memory(&kept);
            let resting = HostWindow {
                screens: before.to_vec(),
                ..window_at((300, 200), (1200, 800))
            };
            memory.arm(
                Duration::ZERO,
                Opened {
                    ordinary: Some(saved_ordinary()),
                    ..default()
                },
                Some(&resting),
            );
            let now = stand(&mut memory, &resting, Duration::ZERO, secs(3.0));
            let mut maximised = on_the_right(window_at((2552, -8), (2560, 1377)), &before);
            maximised.maximised = true;
            let now = stand(&mut memory, &maximised, now, secs(3.0));
            assert_eq!(kept.saved().len(), 1, "the player's maximise");
            let now = stand(
                &mut memory,
                &HostWindow {
                    screens: after.to_vec(),
                    ..maximised.clone()
                },
                now,
                secs(3.0),
            );
            assert_eq!(kept.saved().len(), 1, "the system's rest");
            let dropped = on_the_right(window_at((2860, 300), (1100, 700)), after);
            stand(&mut memory, &dropped, now, secs(3.0));
            let saved = kept.saved();
            assert_eq!(saved.len(), 2, "alike left: {alike_leaves}");
            assert!(!saved[1].maximised);
            let size = if alike_leaves {
                (1200, 800)
            } else {
                (1100, 700)
            };
            assert_eq!(
                saved[1].size,
                UVec2::new(size.0, size.1),
                "alike left: {alike_leaves}"
            );
        }
    }

    /// A window first read on a screen that joined is the system's doing
    /// only within [`SETTLE`] of the joining. Dragged on the first screen as
    /// the television joins and brought to it maximised more than a second
    /// later, with no rest between, the window beneath that maximise is the
    /// player's: leaving it writes their window, with its place. Within the
    /// second, the system's: the flag is written, over no place.
    #[test]
    fn a_window_brought_to_a_joined_screen_after_a_second_is_the_players() {
        for late in [true, false] {
            let kept = Kept::holding(SAVED);
            let mut memory = memory(&kept);
            let resting = window_at((300, 200), (1200, 800));
            memory.arm(
                Duration::ZERO,
                Opened {
                    ordinary: Some(saved_ordinary()),
                    ..default()
                },
                Some(&resting),
            );
            let mut now = stand(&mut memory, &resting, Duration::ZERO, secs(3.0));
            // The television joins mid-drag: a new place at every reading.
            let dragged = if late { 7 } else { 2 };
            for step in 1..=dragged {
                let reading = with_both(window_at((300 + 10 * step, 200), (1200, 800)));
                now = stand(&mut memory, &reading, now, Duration::ZERO);
            }
            let mut there = on_the_television(window_at((2552, -8), (3840, 2097)));
            there.maximised = true;
            now = stand(&mut memory, &there, now, secs(3.0));
            assert!(kept.saves.lock().unwrap().is_empty(), "the system's rest");
            let left_there = on_the_television(window_at((3000, 400), (1100, 700)));
            stand(&mut memory, &left_there, now, secs(3.0));
            let saved = kept.saved();
            assert_eq!(saved.len(), 1, "late: {late}");
            assert_eq!(
                (
                    saved[0].screen,
                    saved[0].maximised,
                    saved[0].place.is_some()
                ),
                (the_televisions(), false, late),
                "late: {late}"
            );
        }
    }

    /// After a change in the list of screens the settling counts afresh. A
    /// window that has stood for seconds is not taken to rest by the
    /// reading that shows a screen joining, so where the system moves it
    /// onto that screen a reading later, the move is still the system's and
    /// is not written.
    #[test]
    fn the_settling_counts_afresh_after_a_change_in_the_list() {
        let kept = Kept::holding(SAVED);
        let mut memory = memory(&kept);
        let resting = window_at((300, 200), (1200, 800));
        memory.arm(
            Duration::ZERO,
            Opened {
                ordinary: Some(saved_ordinary()),
                ..default()
            },
            Some(&resting),
        );
        let now = stand(&mut memory, &resting, Duration::ZERO, secs(5.0));
        let now = stand(
            &mut memory,
            &with_both(resting.clone()),
            now,
            Duration::ZERO,
        );
        let moved = on_the_television(window_at((3000, 300), (1800, 1200)));
        stand(&mut memory, &moved, now, secs(3.0));
        assert!(kept.saves.lock().unwrap().is_empty(), "the system's move");
    }

    /// A maximise the opening asked for and was still waiting on is given
    /// up where the window's screen leaves: arriving after the system's
    /// rest on the screen that is left, it is the player's, and written.
    /// The control is the same maximise with no screen leaving, which is
    /// the opening's and never written.
    #[test]
    fn an_awaited_state_is_given_up_where_the_windows_screen_leaves() {
        for television_leaves in [true, false] {
            let kept = Kept::holding(SAVED);
            let mut memory = memory(&kept);
            let resting = on_the_television(window_at((3000, 300), (2400, 1500)));
            memory.arm(
                Duration::ZERO,
                Opened {
                    ordinary: Some(Ordinary {
                        window: rest::Window {
                            size: UVec2::new(1600, 1000),
                            place: Some(IVec2::new(440, 300)),
                        },
                        on: placed(the_televisions()),
                    }),
                    maximised: Asked::Awaited,
                    ..default()
                },
                Some(&resting),
            );
            let now = stand(&mut memory, &resting, Duration::ZERO, secs(3.0));
            let (carried, mut arrived) = if television_leaves {
                let mut maximised = window_at((-8, -8), (2560, 1377));
                maximised.maximised = true;
                (window_at((400, 250), (1100, 700)), maximised)
            } else {
                let mut maximised = on_the_television(window_at((2552, -8), (3840, 2097)));
                maximised.maximised = true;
                (resting.clone(), maximised)
            };
            let now = stand(&mut memory, &carried, now, secs(3.0));
            assert!(kept.saves.lock().unwrap().is_empty(), "the system's rest");
            arrived.maximised = true;
            stand(&mut memory, &arrived, now, secs(3.0));
            let saved = kept.saved();
            if television_leaves {
                assert_eq!(
                    saved,
                    [UsedLast {
                        maximised: true,
                        ..UsedLast::of_json(SAVED)
                    }]
                );
            } else {
                assert!(saved.is_empty(), "the opening's maximise");
            }
        }
    }

    /// The stories of screens that leave and come back while the game runs,
    /// told as readings, as the system gives them: a laptop's screen `L`
    /// and a monitor `M` to its right.
    ///
    /// - Fullscreen on `M`, `M` unplugged, and the system carries the window
    ///   to `L`, still fullscreen: nothing is written. The player then
    ///   leaves fullscreen there: `L`'s own arrangement stays, or where it
    ///   has none, it gets the system's window with no place.
    /// - Windows, maximised on `M`, the display goes: shown maximised on `L`
    ///   and restored there, or brought to `L` ordinary and maximised again
    ///   on `M` as it returns. Neither arrangement changes either way.
    /// - `M` unplugged, the system puts the window on `L`, and the player
    ///   presses the fullscreen key: `L`'s own window stays beneath.
    /// - A Mac, zoomed on `M`, the cable pulled and put back, so that the
    ///   system zooms it again on `M`; the player un-zooms there: `M`'s own
    ///   window stays.
    #[test]
    fn screens_that_leave_and_come_back_while_the_game_runs() {
        let l = one_screen();
        let m = HostScreen {
            origin: IVec2::new(2560, 0),
            pixels: UVec2::new(1920, 1080),
            scale: 1.0,
        };
        let marks = [ScreenMark::of(l.pixels, 1.0), ScreenMark::of(m.pixels, 1.0)];
        type Kept4 = (UVec2, Option<IVec2>, bool, bool);
        let entry = |screen: HostScreen,
                     used: u32,
                     window: ((u32, u32), (i32, i32)),
                     states: (bool, bool)| {
            let ((width, height), (x, y)) = window;
            format!(
                r#"{{"kind":"placed","width":{},"height":{},"scale":1000,"turn":0,"used":{used},"size":[{width},{height}],"place":[{x},{y}],"maximised":{},"fullscreen":{}}}"#,
                screen.pixels.x, screen.pixels.y, states.0, states.1
            )
        };
        let reading = |on: HostScreen,
                       screens: &[HostScreen],
                       window: ((u32, u32), (i32, i32)),
                       states: (bool, bool)| {
            let ((width, height), (x, y)) = window;
            HostWindow {
                place: Some(on.origin + IVec2::new(x, y)),
                pixels: UVec2::new(width, height),
                maximised: states.0,
                fullscreen: states.1,
                screen: Some(on),
                screens: screens.to_vec(),
                ..window_at((0, 0), (1, 1))
            }
        };
        // Starts on `M` with `entries`, in `states`, over `M`'s own window,
        // and feeds `steps` for three seconds each. Answers the arrangements
        // of `L` and `M` at the end, and how many documents were written.
        let run = |place: Option<DesktopUnit>,
                   entries: Vec<String>,
                   own: ((u32, u32), (i32, i32)),
                   states: (bool, bool),
                   first: HostWindow,
                   steps: Vec<HostWindow>| {
            let held = format!(r#"{{"version":1,"screens":[{}]}}"#, entries.join(","));
            let kept = Kept::holding(&held);
            let (mut memory, _) = WindowMemory::load(
                host(place, StateReturn::BeforeShown),
                Box::new(kept.clone()),
            );
            let asked = |state: bool| if state { Asked::Entered } else { Asked::No };
            let ((width, height), (x, y)) = own;
            memory.arm(
                Duration::ZERO,
                Opened {
                    ordinary: Some(Ordinary {
                        window: rest::Window {
                            size: UVec2::new(width, height),
                            place: Some(IVec2::new(x, y)),
                        },
                        on: placed(Some(marks[1])),
                    }),
                    maximised: asked(states.0),
                    fullscreen: asked(states.1),
                    ..default()
                },
                Some(&first),
            );
            let mut now = stand(&mut memory, &first, Duration::ZERO, secs(3.0));
            for step in &steps {
                now = stand(&mut memory, step, now, secs(3.0));
            }
            let documents = kept.documents();
            let last = documents
                .last()
                .cloned()
                .unwrap_or_else(|| Arrangements::from_json(&held).unwrap());
            let of = |mark| -> Option<Kept4> {
                arranged(&last, Some(mark))
                    .map(|kept| (kept.size, kept.place, kept.maximised, kept.fullscreen))
            };
            (of(marks[0]), of(marks[1]), documents.len())
        };
        let kept4 =
            |window: ((u32, u32), Option<(i32, i32)>), states: (bool, bool)| -> Option<Kept4> {
                let ((width, height), place) = window;
                Some((
                    UVec2::new(width, height),
                    place.map(|(x, y)| IVec2::new(x, y)),
                    states.0,
                    states.1,
                ))
            };
        let both = [l, m];
        let alone = [l];

        // Fullscreen on M, M unplugged, and left on L or not.
        let m_own = ((1800, 1000), (60, 40));
        for (laptop_arranged, leaves) in [(true, false), (true, true), (false, true)] {
            let mut entries = vec![entry(m, 2, m_own, (false, true))];
            if laptop_arranged {
                entries.push(entry(l, 1, ((1300, 800), (200, 100)), (false, false)));
            }
            let fullscreen = reading(m, &both, ((1920, 1080), (0, 0)), (false, true));
            let mut steps = vec![reading(l, &alone, ((2560, 1440), (0, 0)), (false, true))];
            if leaves {
                steps.push(reading(l, &alone, ((1710, 1070), (0, 37)), (false, false)));
            }
            let (on_l, on_m, written) =
                run(WINDOWS, entries, m_own, (false, true), fullscreen, steps);
            let case = format!("L arranged: {laptop_arranged}, left: {leaves}");
            assert_eq!(
                on_m,
                kept4(((1800, 1000), Some((60, 40))), (false, true)),
                "{case}"
            );
            match (laptop_arranged, leaves) {
                (_, false) => assert_eq!(written, 0, "{case}"),
                (true, true) => assert_eq!(
                    on_l,
                    kept4(((1300, 800), Some((200, 100))), (false, false)),
                    "{case}"
                ),
                (false, true) => {
                    assert_eq!(on_l, kept4(((1710, 1070), None), (false, false)), "{case}")
                }
            }
        }

        // Windows: maximised on M, the display goes.
        for restored in [true, false] {
            let entries = vec![
                entry(m, 2, m_own, (true, false)),
                entry(l, 1, ((1100, 700), (60, 40)), (false, false)),
            ];
            let maximised = reading(m, &both, ((1920, 1040), (0, 0)), (true, false));
            let steps = if restored {
                vec![
                    reading(l, &alone, ((2560, 1400), (0, 0)), (true, false)),
                    reading(l, &alone, ((1280, 640), (0, 0)), (false, false)),
                ]
            } else {
                vec![
                    reading(l, &alone, ((1920, 1040), (0, 0)), (false, false)),
                    maximised.clone(),
                ]
            };
            let (on_l, on_m, _) = run(WINDOWS, entries, m_own, (true, false), maximised, steps);
            assert_eq!(
                (on_l, on_m),
                (
                    kept4(((1100, 700), Some((60, 40))), (false, false)),
                    kept4(((1800, 1000), Some((60, 40))), (true, false))
                ),
                "restored: {restored}"
            );
        }

        // M unplugged, the system puts the window on L, the fullscreen key.
        let m_own = ((1200, 800), (380, 70));
        let entries = vec![
            entry(m, 2, m_own, (false, false)),
            entry(l, 1, ((1100, 700), (150, 90)), (false, false)),
        ];
        let resting = reading(m, &both, m_own, (false, false));
        let steps = vec![
            reading(l, &alone, ((1200, 800), (312, 82)), (false, false)),
            reading(l, &alone, ((2560, 1440), (0, 0)), (false, true)),
        ];
        let (on_l, _, _) = run(WINDOWS, entries, m_own, (false, false), resting, steps);
        assert_eq!(on_l, kept4(((1100, 700), Some((150, 90))), (false, true)));

        // A Mac: zoomed on M, the cable pulled and put back, un-zoomed on M.
        let m_own = ((1800, 1000), (60, 40));
        let entries = vec![
            entry(m, 2, m_own, (true, false)),
            entry(l, 1, ((1710, 947), (0, 90)), (false, false)),
        ];
        let zoomed = reading(m, &both, ((1920, 1055), (0, 25)), (true, false));
        let steps = vec![
            reading(l, &alone, ((1710, 1000), (0, 60)), (false, false)),
            zoomed.clone(),
            reading(m, &both, ((1700, 1000), (100, 40)), (false, false)),
        ];
        let (on_l, on_m, _) = run(
            Some(DesktopUnit::Points),
            entries,
            m_own,
            (true, false),
            zoomed,
            steps,
        );
        assert_eq!(
            (on_l, on_m),
            (
                kept4(((1710, 947), Some((0, 90))), (false, false)),
                kept4(((1800, 1000), Some((60, 40))), (false, false))
            )
        );
    }

    /// Fullscreen left on the television, minimised at once and closed from
    /// the taskbar, with the close's reading the first to show the
    /// television gone: the leaving had not come to rest, and the screen
    /// that left keeps its state. The control is the same close with the
    /// television still listed, which writes the leaving.
    #[test]
    fn a_minimised_close_reads_the_list_of_screens() {
        for gone in [true, false] {
            let kept = Kept::holding(SAVED);
            let mut memory = memory(&kept);
            let resting = on_the_television(window_at((3000, 300), (2400, 1500)));
            memory.arm(
                Duration::ZERO,
                Opened {
                    ordinary: Some(Ordinary {
                        window: rest::Window {
                            size: UVec2::new(1600, 1000),
                            place: Some(IVec2::new(440, 300)),
                        },
                        on: placed(the_televisions()),
                    }),
                    ..default()
                },
                Some(&resting),
            );
            let now = stand(&mut memory, &resting, Duration::ZERO, secs(3.0));
            let mut fullscreen = on_the_television(window_at((2560, 0), (3840, 2160)));
            fullscreen.fullscreen = true;
            let now = stand(&mut memory, &fullscreen, now, secs(3.0));
            assert_eq!(kept.saved().len(), 1, "the player's fullscreen");
            let now = stand(&mut memory, &resting, now, Duration::ZERO);
            let minimised = HostWindow {
                minimised: Some(true),
                ..resting.clone()
            };
            let now = stand(&mut memory, &minimised, now, Duration::ZERO);
            let last = if gone {
                HostWindow {
                    screens: vec![one_screen()],
                    ..minimised
                }
            } else {
                minimised
            };
            memory.close(Some(now), Some(&last));
            let saved = kept.saved();
            if gone {
                assert_eq!(saved.len(), 1, "the television keeps its fullscreen");
            } else {
                assert_eq!(saved.len(), 2, "the leaving");
                assert!(!saved[1].fullscreen);
            }
        }
    }

    /// The list of screens is read while the window is minimised too. A
    /// screen that leaves and comes back meanwhile is a change: the window
    /// restored maximised rests as the system's, and the window the player
    /// then leaves the maximise for is theirs.
    #[test]
    fn the_list_is_read_while_the_window_is_minimised() {
        let kept = Kept::holding(SAVED);
        let mut memory = memory(&kept);
        let resting = with_both(window_at((300, 200), (1200, 800)));
        memory.arm(
            Duration::ZERO,
            Opened {
                ordinary: Some(saved_ordinary()),
                ..default()
            },
            Some(&resting),
        );
        let now = stand(&mut memory, &resting, Duration::ZERO, secs(3.0));
        let minimised = HostWindow {
            minimised: Some(true),
            ..resting.clone()
        };
        let now = stand(&mut memory, &minimised, now, secs(1.0));
        let alone = HostWindow {
            screens: vec![one_screen()],
            ..minimised.clone()
        };
        let now = stand(&mut memory, &alone, now, secs(1.0));
        let now = stand(&mut memory, &minimised, now, secs(1.0));
        let mut maximised = with_both(window_at((-8, -8), (2560, 1377)));
        maximised.maximised = true;
        let now = stand(&mut memory, &maximised, now, secs(3.0));
        assert!(kept.saves.lock().unwrap().is_empty(), "the system's rest");
        stand(
            &mut memory,
            &with_both(window_at((500, 300), (1100, 700))),
            now,
            secs(3.0),
        );
        let saved = kept.saved();
        assert_eq!(saved.len(), 1);
        assert_eq!(
            (saved[0].size, saved[0].maximised),
            (UVec2::new(1100, 700), false)
        );
    }

    /// A close after a change in the list, with a state left and not yet
    /// at rest, writes nothing: the leaving is given up with the rest that
    /// would have been the system's. The control is the same close with
    /// no change in the list, which writes the leaving.
    #[test]
    fn a_close_after_a_change_in_the_list_gives_up_a_state_left() {
        for joined in [true, false] {
            let kept = Kept::holding(SAVED);
            let mut memory = memory(&kept);
            let resting = window_at((300, 200), (1200, 800));
            memory.arm(
                Duration::ZERO,
                Opened {
                    ordinary: Some(saved_ordinary()),
                    ..default()
                },
                Some(&resting),
            );
            let now = stand(&mut memory, &resting, Duration::ZERO, secs(3.0));
            let mut fullscreen = window_at((0, 0), (2560, 1440));
            fullscreen.fullscreen = true;
            let now = stand(&mut memory, &fullscreen, now, secs(3.0));
            assert_eq!(kept.saved().len(), 1, "the player's fullscreen");
            let listed = |reading: HostWindow| if joined { with_both(reading) } else { reading };
            let now = stand(
                &mut memory,
                &listed(fullscreen.clone()),
                now,
                Duration::ZERO,
            );
            let left = listed(resting.clone());
            let now = stand(&mut memory, &left, now, Duration::ZERO);
            memory.close(Some(now), Some(&left));
            let saved = kept.saved();
            if joined {
                assert_eq!(saved.len(), 1, "given up");
            } else {
                assert_eq!(saved.len(), 2, "the leaving");
                assert!(!saved[1].fullscreen);
            }
        }
    }

    /// A close 1.5 seconds after a flag's change, the window still moving
    /// as the system's way out of the maximise animates it, is within
    /// [`CLOSING_GUARD`]: the flag is written, over the screen's own
    /// window, and the last reading's window is not.
    #[test]
    fn a_close_within_the_guard_writes_the_flag_and_not_the_window() {
        let kept = Kept::holding(SAVED);
        let mut memory = memory(&kept);
        let resting = window_at((300, 200), (1200, 800));
        memory.arm(
            Duration::ZERO,
            Opened {
                ordinary: Some(saved_ordinary()),
                ..default()
            },
            Some(&resting),
        );
        let now = stand(&mut memory, &resting, Duration::ZERO, secs(3.0));
        let mut maximised = window_at((-8, -8), (2560, 1377));
        maximised.maximised = true;
        let mut now = stand(&mut memory, &maximised, now, secs(3.0));
        assert_eq!(kept.saved().len(), 1, "the player's maximise");
        let mut last = maximised.clone();
        for step in 0..7 {
            last = window_at((100 + 20 * step, 80), (2000 - 100 * step as u32, 1100));
            now = stand(&mut memory, &last, now, Duration::ZERO);
        }
        memory.close(Some(now - SAMPLE_EVERY), Some(&last));
        assert_eq!(
            kept.saved().last(),
            Some(&UsedLast::of_json(SAVED)),
            "the flag, over the screen's own window"
        );
    }

    /// Under Wayland a start asks for the size of the arrangement used last,
    /// of any kind: here an X11 session's, in a data folder X11 and Wayland
    /// share. A state the player then changes alone is written over that
    /// size, not over the Wayland arrangement's own older one, on the way
    /// in and on the way out, even where the compositor gave the window
    /// another size as it opened. A window the player sizes first is
    /// theirs, and a state after it goes over that.
    #[test]
    fn under_wayland_a_state_alone_goes_over_the_size_asked_for() {
        let shared = r#"{"version":1,"screens":[{"kind":"x11","width":2560,"height":1440,"scale":1000,"used":2,"size":[1600,900],"maximised":false,"fullscreen":false,"on_its_screen":true},{"kind":"wayland","used":1,"size":[1200,700],"maximised":false,"fullscreen":false}]}"#;
        let under_wayland = |size: (u32, u32), fullscreen: bool| HostWindow {
            place: None,
            minimised: None,
            primary: None,
            fullscreen,
            ..window_at((0, 0), size)
        };
        let waylands = |document: &Arrangements| {
            document
                .find(ScreenKind::Wayland, None)
                .and_then(|index| document.screen(index).arrangement)
                .expect("the Wayland arrangement")
        };
        // The size the window opens at, and the one the player sizes it
        // to first, if any.
        for (opened, resized) in [
            ((1600, 900), None),
            ((1600, 900), Some((1400, 800))),
            ((1592, 880), None),
        ] {
            let kept = Kept::holding(shared);
            let (mut memory, _) =
                WindowMemory::load(host(None, StateReturn::BeforeShown), Box::new(kept.clone()));
            let resting = under_wayland(opened, false);
            memory.arm(
                Duration::ZERO,
                Opened {
                    ordinary: memory.ordinary_in(&resting),
                    asked: Some(UVec2::new(1600, 900)),
                    ..default()
                },
                Some(&resting),
            );
            let mut now = stand(&mut memory, &resting, Duration::ZERO, secs(3.0));
            let ordinary = under_wayland(resized.unwrap_or(opened), false);
            now = stand(&mut memory, &ordinary, now, secs(3.0));
            let fullscreen = under_wayland((2560, 1440), true);
            now = stand(&mut memory, &fullscreen, now, secs(3.0));
            stand(&mut memory, &ordinary, now, secs(3.0));
            let documents = kept.documents();
            let written: Vec<_> = documents
                .iter()
                .map(|document| {
                    let arranged = waylands(document);
                    (arranged.size, arranged.fullscreen)
                })
                .collect();
            let (width, height) = resized.unwrap_or((1600, 900));
            let over = UVec2::new(width, height);
            let mut expected = vec![(over, true), (over, false)];
            if resized.is_some() {
                expected.insert(0, (over, false));
            }
            assert_eq!(written, expected, "opened {opened:?}, resized {resized:?}");
        }
    }

    /// Under Wayland a start asks for a state the arrangement used last was
    /// left in, here an X11 session's fullscreen, without reading the
    /// window beneath it. The window the compositor gives on the way out is
    /// its own, and the flag alone is written over the size asked for, not
    /// over the Wayland arrangement's own older window: at rest, and by a
    /// close before the way out has come to rest.
    #[test]
    fn under_wayland_leaving_the_openings_state_goes_over_the_size_asked_for() {
        let shared = r#"{"version":1,"screens":[{"kind":"x11","width":2560,"height":1440,"scale":1000,"used":2,"size":[1600,900],"maximised":false,"fullscreen":true,"on_its_screen":true},{"kind":"wayland","used":1,"size":[1200,700],"maximised":false,"fullscreen":false}]}"#;
        let under_wayland = |size: (u32, u32), fullscreen: bool| HostWindow {
            place: None,
            minimised: None,
            primary: None,
            fullscreen,
            ..window_at((0, 0), size)
        };
        for at_rest in [true, false] {
            let kept = Kept::holding(shared);
            let (mut memory, _) =
                WindowMemory::load(host(None, StateReturn::BeforeShown), Box::new(kept.clone()));
            let fullscreen = under_wayland((2560, 1440), true);
            memory.arm(
                Duration::ZERO,
                Opened {
                    ordinary: Some(Ordinary {
                        window: rest::Window {
                            size: UVec2::new(1600, 900),
                            place: None,
                        },
                        on: None,
                    }),
                    ordinary_unread: true,
                    fullscreen: Asked::Entered,
                    asked: Some(UVec2::new(1600, 900)),
                    ..default()
                },
                Some(&fullscreen),
            );
            let now = stand(&mut memory, &fullscreen, Duration::ZERO, secs(3.0));
            assert!(kept.saves.lock().unwrap().is_empty(), "at rest {at_rest}");
            // The compositor's own window, on the way out.
            let given = under_wayland((640, 480), false);
            if at_rest {
                stand(&mut memory, &given, now, secs(3.0));
            } else {
                let now = stand(&mut memory, &given, now, secs(0.5));
                memory.close(Some(now), Some(&given));
            }
            let documents = kept.documents();
            assert_eq!(documents.len(), 1, "at rest {at_rest}");
            let arranged = documents[0]
                .find(ScreenKind::Wayland, None)
                .and_then(|index| documents[0].screen(index).arrangement)
                .expect("the Wayland arrangement");
            assert_eq!(
                (arranged.size, arranged.maximised, arranged.fullscreen),
                (UVec2::new(1600, 900), false, false),
                "at rest {at_rest}"
            );
        }
    }

    /// A move still settling when the window is minimised is taken with
    /// the first minimised reading, as it would be at the game's end: no
    /// later reading of it may come. Not so within [`CLOSING_GUARD`] of a
    /// flag's change, when the reading may be of the system's own way out
    /// of a state: then nothing has come to rest, and a close while the
    /// window is minimised writes the flag alone, for the screen the
    /// window last rested on.
    #[test]
    fn a_move_still_settling_as_the_window_is_minimised_is_taken() {
        let mut minimised = window_at((-32000, -32000), (0, 0));
        minimised.minimised = Some(true);
        minimised.screen = None;
        {
            let kept = Kept::holding(SAVED);
            let mut memory = memory(&kept);
            let opened = window_at((300, 200), (1200, 800));
            memory.arm(
                Duration::ZERO,
                Opened {
                    ordinary: Some(saved_ordinary()),
                    ..default()
                },
                Some(&opened),
            );
            let now = stand(&mut memory, &opened, Duration::ZERO, secs(3.0));
            let moved = window_at((500, 260), (1200, 800));
            memory.sample(now, &moved);
            memory.sample(now + SAMPLE_EVERY, &moved);
            assert!(kept.saves.lock().unwrap().is_empty(), "not settled");
            let now = stand(&mut memory, &minimised, now + 2 * SAMPLE_EVERY, secs(5.0));
            assert_eq!(kept.saved().len(), 1, "taken, and once");
            assert_eq!(kept.saved()[0].place, Some(IVec2::new(500, 260)));
            // Back as it was left: nothing more.
            stand(&mut memory, &moved, now, secs(3.0));
            assert_eq!(kept.saved().len(), 1);
        }

        // Minimised half a second after leaving maximise, from a frame
        // the window was only passing through.
        let maximised = SAVED.replace(r#""maximised":false"#, r#""maximised":true"#);
        let kept = Kept::holding(&maximised);
        let mut memory = memory(&kept);
        let mut window = window_at((-8, -8), (2560, 1377));
        window.maximised = true;
        memory.arm(
            Duration::ZERO,
            Opened {
                ordinary: Some(saved_ordinary()),
                maximised: Asked::Entered,
                ..default()
            },
            Some(&window),
        );
        let now = stand(&mut memory, &window, Duration::ZERO, secs(3.0));
        let passing = window_at((120, 90), (2000, 1100));
        memory.sample(now, &passing);
        memory.sample(now + SAMPLE_EVERY, &passing);
        let now = stand(&mut memory, &minimised, now + 2 * SAMPLE_EVERY, secs(5.0));
        assert!(kept.saves.lock().unwrap().is_empty(), "nothing at rest");
        memory.close(Some(now), Some(&minimised));
        assert_eq!(kept.saved(), [UsedLast::of_json(SAVED)], "the flag alone");
    }

    /// A start that opened a screen's own arrangement is a use of that
    /// screen: where another was used last, the document is written at
    /// once with this one used last and nothing else changed. Where it was
    /// used last already, nothing is written.
    #[test]
    fn a_start_on_a_screens_own_arrangement_is_a_use_of_it() {
        // The television used last, the first screen before it.
        const TWO: &str = r#"{"version":1,"screens":[{"kind":"placed","width":2560,"height":1440,"scale":1000,"turn":0,"used":1,"size":[1200,800],"place":[300,200],"maximised":false,"fullscreen":false},{"kind":"placed","width":3840,"height":2160,"scale":1500,"turn":0,"used":2,"size":[1600,1000],"place":[440,300],"maximised":false,"fullscreen":false}]}"#;
        let opened = Opened {
            ordinary: Some(saved_ordinary()),
            own: Some(0),
            ..default()
        };
        let resting = window_at((300, 200), (1200, 800));
        let kept = Kept::holding(TWO);
        let mut memory = memory(&kept);
        assert_eq!(saved_last(&memory).screen, the_televisions());
        memory.arm(Duration::ZERO, opened, Some(&resting));
        assert_eq!(kept.saved(), [UsedLast::of_json(SAVED)]);
        let written = &kept.documents()[0];
        let saved = memory.saved().unwrap();
        assert_eq!(
            arranged(written, the_televisions()),
            arranged(saved, the_televisions())
        );
        assert_eq!(arranged(written, mark()), arranged(saved, mark()));
        stand(&mut memory, &resting, Duration::ZERO, secs(5.0));
        assert_eq!(kept.saves.lock().unwrap().len(), 1);

        let kept = Kept::holding(SAVED);
        let mut memory = self::memory(&kept);
        memory.arm(Duration::ZERO, opened, Some(&resting));
        assert!(kept.saves.lock().unwrap().is_empty());
    }

    /// A write that failed is told once a run, the first: a folder that
    /// cannot be written fails every write. It can still be asked for
    /// after the game's end has stopped the tracker, which is when the
    /// last write's failure is known.
    #[test]
    fn a_failed_write_is_told_once_a_run() {
        {
            let kept = Kept::default();
            let mut memory = memory(&kept);
            assert_eq!(memory.take_failure(), None);
            *kept.failure.lock().unwrap() = Some("the folder is read-only".into());
            assert_eq!(
                memory.take_failure().as_deref(),
                Some("the folder is read-only")
            );
            *kept.failure.lock().unwrap() = Some("and again".into());
            assert_eq!(memory.take_failure(), None, "one line a run");
        }
        let kept = Kept::holding(SAVED);
        let mut memory = memory(&kept);
        memory.arm(Duration::ZERO, Opened::default(), None);
        memory.close(Some(secs(1.0)), None);
        assert!(!memory.is_armed());
        *kept.failure.lock().unwrap() = Some("the last write".into());
        assert_eq!(memory.take_failure().as_deref(), Some("the last write"));
    }

    /// A document given up before the window opens leaves a first run
    /// behind it; once the window has opened there is nothing to give up.
    #[test]
    fn a_document_is_given_up_only_before_the_window_opens() {
        let kept = Kept::holding(SAVED);
        let mut memory = memory(&kept);
        memory.forget_the_document();
        assert_eq!(memory.saved(), None);
        assert_eq!(memory.record(), &Arrangements::default());
        assert!(kept.saves.lock().unwrap().is_empty(), "the file is left");

        let mut memory = self::memory(&kept);
        memory.arm(Duration::ZERO, Opened::default(), None);
        memory.forget_the_document();
        assert!(memory.saved().is_some());
        assert_eq!(Some(memory.record()), memory.saved());
    }
}
