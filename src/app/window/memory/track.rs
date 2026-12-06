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
//! # Only what the player does
//!
//! Nothing the opening itself does is recorded, and what changes after it
//! is. A window that opened on another screen than it was saved on, cut to
//! fit and centred, leaves the document as it was, so that the saved window
//! is still there when its own screen comes back; so does a state that
//! could not be entered, and so does a first run nobody touched, which
//! writes no document at all.
//!
//! So arming takes the opening's own results as the starting point, with
//! whatever the system shows of the window as the opening ends, and each
//! of three things is recorded only when it changes from there. (Under X11
//! and Wayland the window is on screen while a remembered state is still
//! awaited, so a fullscreen key pressed in that time is part of the
//! starting point too, and is not recorded.)
//!
//! - **Fullscreen**, when the system's answer flips. A fullscreen the
//!   opening saw arrive and that is gone within [`SETTLE`] of the arming
//!   was the system's to refuse and not the player's to leave: a Mac whose
//!   screen was locked put the hidden window at the fullscreen frame for
//!   19 ms and took it back (2026-12-05).
//! - **Maximised**, when the system's answer flips, read only while the
//!   window is not fullscreen and not within [`SETTLE`] of a change of
//!   fullscreen, since a fullscreen window answers this either way, and by
//!   winit's source a window on a Mac's way out of fullscreen may answer
//!   maximised. macOS 26.6.2 gave no such reading by either way out, even
//!   where filming the screen held the way out for a second and a half
//!   (2026-12-05): by the game's key the reading went in one frame to the
//!   ordinary window, and by the green button it reached the ordinary
//!   frame while still saying fullscreen. A state the opening asked for and
//!   that had not arrived when the tracker was armed is the opening's own
//!   when it does arrive, and is not recorded.
//! - **The ordinary window**, its size, place and screen together, when a
//!   reading of it that has stood unchanged for [`SETTLE`] differs from the
//!   last one known. A reading is of the ordinary window only when all of
//!   this holds: the window is neither maximised, fullscreen nor
//!   minimised; it has a size; it does not cover its whole screen; and
//!   [`SETTLE`] has passed since either flag last changed. A window that
//!   covers its screen is left out because a fullscreen window covers it
//!   on most screens, and under X11 winit reports a fullscreen the window
//!   manager entered by itself as an ordinary window. A Mac's animation
//!   into and out of fullscreen is kept out by the standing still: winit
//!   changes its answer at one end of the animation, and on a screen with
//!   a camera housing a fullscreen window stops below it and covers less
//!   than the whole screen, but nothing in an animation stands unchanged
//!   for a second. The wait after a flag's change holds the same thing a
//!   second time, and at the game's end, where nothing can stand and be
//!   waited for, [`CLOSING_GUARD`] holds it. Where the opening knew the
//!   ordinary window (`super::restore`), that is the last one known. Where
//!   it did not, the first settled reading becomes it unrecorded if the
//!   window has been in neither state since it opened, and is recorded if
//!   it has: a first run's window that opened maximised and was then
//!   dragged out of it is where the player put it. So on a first run, and
//!   under X11 and Wayland at a start that enters no state, a move or a
//!   resize begun before the window has stood for [`SETTLE`] - within
//!   about a second and a quarter of its appearing - is taken with the
//!   starting point and not recorded. And where the opening entered a remembered
//!   state before it could read the window, as it does under X11 and
//!   Wayland, the first settled reading on the way out of that state
//!   becomes the last one known, unrecorded: it is the size the desktop
//!   gives a window the player has not touched, which under a tiling
//!   window manager is the tile's (i3 gave 1916x1008 where 1040x900 was
//!   asked for, on 2026-12-05), and under a compositor that never saw the
//!   window ordinary may be a size of the compositor's own (labwc 0.7.1
//!   gave 640x480, the same day).
//!
//!   One window the opening made is the player's all the same. Where a
//!   state returned on its own screen, another than the ordinary window's,
//!   the opening put the ordinary window on that screen (`super::fit`'s
//!   third rule). The player chose that screen for the window, and both
//!   screens are still there, so the ordinary window the player comes to
//!   on leaving the state is recorded once it has settled, size, place
//!   and screen, though it is the one the opening made. Left as the
//!   opening's own, the next start would put the window back on the other
//!   screen with no screen having changed.
//!
//! With a flag goes **the state's screen**: the screen the window stands
//! on when the player puts it in a state, kept while either flag is set,
//! and recorded again when the player carries the window to another screen
//! in that state, as Win+Shift+Arrow does on Windows. A carry is from one
//! screen the system names to another: a reading that names none, and the
//! first to name one after it, carry nothing. Only a host that keeps a
//! place keeps a state's screen.
//!
//! **A maximise of the opening's own is not the player's either.** On a
//! Mac the opening maximises the window for itself as its way into a
//! remembered fullscreen, and asks for the maximise back while the window
//! is fullscreen (`super::restore`), which winit carries out as fullscreen
//! is first left. That maximise is the opening's until [`TAKING_BACK`],
//! two seconds, has passed since fullscreen last changed and a reading
//! clear of fullscreen shows the window no longer maximised. Until then
//! nothing is read of maximised, nor of the ordinary window, at the game's
//! end as well. The two seconds count from the first reading in which
//! winit no longer says fullscreen: by the green button that is the end of
//! the system's way out, by the game's own key its beginning. Where the
//! fullscreen never came, they count from the arming, the opening having
//! asked for the maximise back already. Where the window is still
//! maximised when they are over, the game asks the system to un-maximise
//! it, once ([`WindowMemory::take_unmaximise`], carried out by
//! [`remember_the_window`]), and records nothing; a maximise still the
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
//! **A change in the list of screens is the system's doing, and so is what
//! happens to the window with it.** A screen unplugged while the game is
//! open takes the window to another, and plugging it in again should bring
//! the arrangement back, so none of that is recorded: a flag or a state's
//! screen that changes within [`SETTLE`] of a change in the list is
//! followed and not written, and the next ordinary window to settle after
//! one becomes the last one known, unrecorded.
//!
//! How long the system is given is therefore one settled reading. A move
//! it makes within [`SETTLE`] of the change in the list is its own. One
//! first read later than that - at the next reading, a second and a
//! quarter after the change - is recorded as the player's, over the
//! arrangement kept for the screen that went. No system was seen to take
//! that long: macOS 26.6.2 moved the window in the same reading as the
//! change in the list, and Windows 11 30 to 340 ms after it, at every
//! unplugging and plugging-in tried (2026-12-05). A longer wait would take a player's own drag onto a
//! screen just plugged in for the system's, which is the likelier case,
//! and as it is, a player who moves the window within that second has to
//! move it once more for the move to count.
//!
//! While the window is maximised or fullscreen no ordinary window comes to
//! be read, and what the system did shows only when the state is left,
//! which may be hours later. So there the next ordinary window is the
//! system's only where the change touched the window: where the screen
//! the state stands on, or the screen of the last ordinary window known,
//! is no longer listed as it was. A screen that comes or goes beside them
//! changes nothing, and the window the player then drags out of the state
//! is recorded. That test needs a place to find the screens by, so where
//! none is kept, under X11 and Wayland, any change in the list while the
//! window is in a state makes the next ordinary window the system's,
//! however much later it comes.
//!
//! Each change is applied to the document as it stood, field by field: a
//! player who only switches fullscreen on a borrowed screen changes that
//! flag, the state's screen, and nothing else. Where there was no usable
//! document the changes are applied to a first run's window said as a
//! document ([`RememberedWindow::FIRST_RUN`]).
//!
//! A minimised window is never read: while the system says the window is
//! minimised nothing is taken from it, flags included, since Windows
//! reports a minimised window at no size, far off every screen and not
//! maximised (read, not tried). What the last readings before it showed
//! of the ordinary window is taken as the window is first seen minimised,
//! without having settled, as it is at the game's end and under the same
//! guard: a window moved and minimised straight away is remembered where
//! it was moved to.
//!
//! # When the document is written
//!
//! At each recorded change, by handing it to the storage, which on a
//! desktop writes it on a thread of its own
//! (`crate::platform::WindowStateStorage`): what the main thread pays is
//! the document's serialising, under 250 bytes, and the handing over. A
//! drag or a resize is a run of readings that differ, so nothing is
//! recorded until it has ended and [`SETTLE`] has passed. One thing ends
//! that wait unrecorded: a window maximised or put fullscreen before its
//! new size or place has stood for [`SETTLE`] keeps the older ordinary
//! window in the document, since the last reading before a state may be
//! of a window on its way there, as a drag to a screen's top edge is.
//! Leaving the state in the same run records the newer one.
//!
//! The game's end is the one place the main thread waits for a write. A
//! close request - the close button, Alt-F4 - leaves one more frame, and
//! [`remember_the_window_as_it_closes`] reads the window a last time in it,
//! takes a reading of the ordinary window without waiting for it to settle
//! unless a flag changed within [`CLOSING_GUARD`], and waits up to
//! [`FLUSH_LIMIT`] for the writing to finish. A quit that runs no frame, as
//! Command-Q on a Mac, reaches the same through `Drop`, with the last
//! reading taken in place of a new one.
//!
//! A process that is killed has what was written before, which lacks what
//! changed in its last moments. Ordinarily that is one change at most, one
//! that ended less than [`SETTLE`] plus [`SAMPLE_EVERY`] before, a second
//! and a quarter, or whose write was still under way. Straight after
//! fullscreen is left it can be two, the maximised flag and the ordinary
//! window, the older of them up to twice [`SETTLE`] plus [`SAMPLE_EVERY`]
//! old: the maximised flag is read only once [`SETTLE`] has passed since
//! fullscreen changed, and the ordinary window waits [`SETTLE`] again from
//! that flag's change.

use std::time::Duration;

use bevy::ecs::system::NonSendMarker;
use bevy::prelude::*;
use bevy::window::{PrimaryWindow, WindowCloseRequested};

use super::fit;
use super::remembered::{RememberedWindow, ScreenMark, ScreenPlace};
use crate::platform::{
    HostScreen, HostWindow, WINDOW_STATE_FILE_NAME, WindowMemoryHost, WindowStateStorage,
};

/// How often the window is read from the system: four times a second.
pub(crate) const SAMPLE_EVERY: Duration = Duration::from_millis(250);

/// How long a reading of the ordinary window must stand unchanged, and how
/// long after a flag last changed, before it is taken: a second, longer
/// than any pause in a drag worth keeping, and than a Mac's animation out
/// of fullscreen ran unfilmed, 0.53 to 0.55 s, or the first way out of a
/// fullscreen the opening entered from its own maximise, 0.86 to 0.93 s
/// (macOS 26.6.2, 2026-12-05). Filming the screen held most ways out for
/// 1.52 to 1.55 s, and the game's frames stopped for about a second of it,
/// so that nothing was read in that second: see the module docs.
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

/// The ordinary window as one reading shows it: what of a reading is kept.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Ordinary {
    /// Its inside, in logical pixels.
    pub(crate) size: UVec2,
    /// The screen it stands on, where the host says where its windows
    /// are: on a host that keeps a place, the screen holding most of it by
    /// `super::fit`'s own test.
    pub(crate) screen: Option<ScreenMark>,
    /// Its frame's corner, where the host keeps a place.
    pub(crate) place: Option<IVec2>,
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
    /// Whether the opening put the ordinary window on the screen kept for
    /// its state, another than the one it is remembered on: the window
    /// the player comes to on leaving that state is then theirs, though
    /// `ordinary` is the opening's own.
    pub(crate) on_the_states_screen: bool,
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

/// The two flags.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
struct Flags {
    maximised: bool,
    fullscreen: bool,
}

/// What the tracker knows once the window has opened.
#[derive(Debug)]
struct Tracker {
    /// When the window is next read.
    next_sample: Duration,
    /// When it was last read, minimised or not.
    last_sample: Duration,
    /// What the system last said of each flag.
    seen: Flags,
    /// The states the opening asked for that have not been seen yet.
    awaited: Flags,
    /// Whether the window has been maximised or fullscreen since it opened.
    been_in_a_state: bool,
    /// When fullscreen last changed.
    fullscreen_changed: Option<Duration>,
    /// When either flag last changed.
    flag_changed: Option<Duration>,
    /// The last ordinary window known.
    ordinary: Option<Ordinary>,
    /// The ordinary window as the latest readings show it, and since when
    /// they have shown it so.
    settling: Option<(Ordinary, Duration)>,
    /// The screen the window was last seen on while in a state.
    state_screen: Option<ScreenPlace>,
    /// The screens the system last listed and which of them was primary,
    /// once a reading has listed them.
    screens: Option<(Vec<HostScreen>, Option<usize>)>,
    /// When that list last changed.
    screens_changed: Option<Duration>,
    /// Whether the next ordinary window to settle is the system's: where
    /// it put the window after a change of screens, or the one it gives on
    /// the way out of a state the opening entered before it could read the
    /// window. Taken as known, and not recorded.
    next_is_the_systems: bool,
    /// Whether the next ordinary window to settle once the window has
    /// been in a state is the player's, whether or not it differs from
    /// the last one known: [`Opened::on_the_states_screen`], until that
    /// window has settled or the system has moved the window.
    leaving_is_the_players: bool,
    /// A maximise the opening borrowed, until it is seen gone.
    borrowed: Borrowed,
    /// Until when a fullscreen the opening saw arrive may still turn out
    /// not to have: one reading at the fullscreen frame was its arrival,
    /// and one gone within [`SETTLE`] of the arming is not the player's
    /// leaving it.
    opening_fullscreen_until: Option<Duration>,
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
    saved: Option<RememberedWindow>,
    /// The document as the game last knew or wrote it; a first run's
    /// window where there was none.
    record: RememberedWindow,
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
            Some(json) => RememberedWindow::from_json(&json).map(Some),
            None => Ok(None),
        });
        let (saved, warning) = match read {
            Ok(saved) => (saved, None),
            Err(reason) => (None, Some(not_used(&reason))),
        };
        let memory = Self {
            host,
            storage,
            saved,
            record: saved.unwrap_or(RememberedWindow::FIRST_RUN),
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
            self.record = RememberedWindow::FIRST_RUN;
        }
    }

    /// The host's way of remembering.
    pub(crate) fn host(&self) -> WindowMemoryHost {
        self.host
    }

    /// What the document held when the game started.
    pub(crate) fn saved(&self) -> Option<RememberedWindow> {
        self.saved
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

    /// One reading of the window `entity` names, from the host.
    pub(crate) fn read(&self, entity: Entity) -> Option<HostWindow> {
        (self.host.read)(entity)
    }

    /// The ordinary window `reading` shows, as it would be kept, whether or
    /// not the reading is of an ordinary window: its logical size, its
    /// place where the host keeps one, and its screen where the host says
    /// where its windows are, which under Wayland it does not.
    ///
    /// On a host that keeps a place the screen is the one holding most of
    /// the window by the test the next start puts to the same place and
    /// size ([`fit::screen_to_keep`]), and the system's own word for it
    /// only where no screen holds any of the window: the two differ for a
    /// window lying half and half across two screens, and the next start
    /// goes by the first.
    pub(crate) fn as_kept(&self, reading: &HostWindow) -> Ordinary {
        let size = (reading.pixels.as_dvec2() / reading.scale)
            .round()
            .as_uvec2();
        let under = self
            .host
            .place
            .zip(reading.place)
            .and_then(|(unit, corner)| {
                fit::screen_to_keep(unit, corner, size, reading.scale, &reading.screens)
            })
            .and_then(|index| reading.screens.get(index));
        Ordinary {
            size,
            screen: reading
                .place
                .and(under.or(reading.screen.as_ref()))
                .map(|screen| ScreenMark::of(screen.pixels, screen.scale)),
            place: self.host.place.and(reading.place),
        }
    }

    /// The ordinary window `reading` shows, or `None` where the reading is
    /// not of an ordinary window, or is of one the game could not use: on a
    /// host that keeps a place, one with no place or on no screen, with
    /// nothing to test it against at the next start.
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
        if self.host.place.is_some() && (kept.place.is_none() || kept.screen.is_none()) {
            return None;
        }
        Some(kept)
    }

    /// The screen `reading` shows the window on, as a state's screen is
    /// kept: only on a host that keeps a place.
    fn state_screen_in(&self, reading: &HostWindow) -> Option<ScreenPlace> {
        self.host.place.and(reading.place)?;
        reading.screen.map(|screen| ScreenPlace {
            mark: ScreenMark::of(screen.pixels, screen.scale),
            origin: screen.origin,
        })
    }

    /// Starts the tracker `now`, real time into the run, from how the
    /// window `opened` and what the system says of it as the opening ends.
    /// Nothing is recorded: see the module docs. Once only: the tracker is
    /// not started again after the game's end has stopped it.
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
        self.tracker = Some(Tracker {
            next_sample: now,
            last_sample: now,
            seen: Flags {
                maximised,
                fullscreen,
            },
            awaited: Flags {
                maximised: opened.maximised != Asked::No && !maximised,
                fullscreen: fullscreen_awaited,
            },
            been_in_a_state: maximised || fullscreen,
            // Where the fullscreen a maximise was borrowed for had not come,
            // the opening has already asked for that maximise back: the
            // tracker's wait before asking again runs from here.
            fullscreen_changed: (opened.borrowed_maximise && fullscreen_awaited).then_some(now),
            flag_changed: None,
            ordinary: opened.ordinary,
            settling: None,
            state_screen: reading
                .filter(|_| maximised || fullscreen)
                .and_then(|reading| self.state_screen_in(reading)),
            screens: reading.map(|reading| (reading.screens.clone(), reading.primary)),
            screens_changed: None,
            next_is_the_systems: opened.ordinary_unread,
            leaving_is_the_players: opened.on_the_states_screen,
            borrowed: if opened.borrowed_maximise {
                Borrowed::Held
            } else {
                Borrowed::No
            },
            opening_fullscreen_until: (opened.fullscreen == Asked::Entered).then_some(now + SETTLE),
        });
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
        if reading.minimised == Some(true) {
            // What was settling as the window was minimised is taken now,
            // as at the game's end: there may be no later reading of it.
            // Only on the first such sample, since `settling` is empty
            // from here until the window is back.
            let guarded = tracker.guarded(now);
            if let Some((ordinary, _)) = tracker.settling.take()
                && !guarded
            {
                self.take_the_ordinary_window(ordinary);
            }
            return;
        }
        self.take_the_screens(now, reading);
        self.take_the_flags(now, reading);
        let ordinary = self.ordinary_in(reading);
        let Some(tracker) = self.tracker.as_mut() else {
            return;
        };
        let Some(ordinary) = ordinary.filter(|_| !tracker.holding_the_mark(now)) else {
            tracker.settling = None;
            return;
        };
        let since = match tracker.settling {
            Some((settling, since)) if settling == ordinary => since,
            _ => now,
        };
        tracker.settling = Some((ordinary, since));
        let settled = |from: Option<Duration>, by: Duration| {
            from.is_none_or(|from| now.saturating_sub(from) >= by)
        };
        if settled(Some(since), SETTLE) && settled(tracker.flag_changed, SETTLE) {
            self.take_the_ordinary_window(ordinary);
        }
    }

    /// Reads the list of screens from `reading`. A change in it is the
    /// system's doing, and so is what the system does to the window with
    /// it: see the module docs.
    fn take_the_screens(&mut self, now: Duration, reading: &HostWindow) {
        let unit = self.host.place;
        let Some(tracker) = self.tracker.as_mut() else {
            return;
        };
        let unchanged = tracker.screens.as_ref().is_some_and(|(screens, primary)| {
            *screens == reading.screens && *primary == reading.primary
        });
        if unchanged {
            return;
        }
        if let Some((before, _)) = tracker.screens.as_ref() {
            // While the window is in a state the change is the window's
            // business only where it touched one of the window's screens:
            // see the module docs.
            let in_a_state = tracker.seen.maximised || tracker.seen.fullscreen;
            let touched = match unit {
                Some(unit) if in_a_state => {
                    !tracker.the_states_screen_stays(&reading.screens)
                        || !tracker.the_ordinary_windows_screen_stays(
                            unit,
                            before,
                            &reading.screens,
                        )
                }
                _ => true,
            };
            tracker.screens_changed = Some(now);
            if touched {
                tracker.next_is_the_systems = true;
                tracker.leaving_is_the_players = false;
            }
            tracker.settling = None;
        }
        tracker.screens = Some((reading.screens.clone(), reading.primary));
    }

    /// Reads the two flags and the state's screen from `reading`, and
    /// records each that changed and was neither the opening's own nor the
    /// system's.
    fn take_the_flags(&mut self, now: Duration, reading: &HostWindow) {
        let on = self.state_screen_in(reading);
        let Some(tracker) = self.tracker.as_mut() else {
            return;
        };
        let mut record = self.record;
        let the_systems = tracker
            .screens_changed
            .is_some_and(|changed| now.saturating_sub(changed) < SETTLE);
        // Whether a state was entered that the player asked for, and
        // whether one changed that the player did not ask for.
        let (mut entered, mut not_the_players) = (false, false);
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
                not_the_players = true;
            } else if the_systems || the_openings_falls_away {
                not_the_players = true;
            } else {
                record.fullscreen = reading.fullscreen;
                entered |= reading.fullscreen;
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
        } else if clear_of_fullscreen && reading.maximised != tracker.seen.maximised {
            tracker.seen.maximised = reading.maximised;
            tracker.flag_changed = Some(now);
            if reading.maximised && tracker.awaited.maximised {
                tracker.awaited.maximised = false;
                not_the_players = true;
            } else if the_systems {
                not_the_players = true;
            } else {
                record.maximised = reading.maximised;
                entered |= reading.maximised;
            }
        }
        let in_a_state = tracker.seen.maximised || tracker.seen.fullscreen;
        tracker.been_in_a_state |= in_a_state;

        // The state's screen: the one the window stands on when the player
        // puts it in a state, and the one the player carries it to in that
        // state.
        let on = on.filter(|_| in_a_state);
        // A carry is from one named screen to another: a screen first
        // named after a reading that named none was not carried to.
        let moved = on
            .zip(tracker.state_screen)
            .is_some_and(|(now_on, before)| now_on != before);
        let carried = in_a_state && moved && !the_systems && !not_the_players;
        tracker.state_screen = on;
        if entered || carried {
            record.state_screen = on;
        }
        if !record.maximised && !record.fullscreen {
            record.state_screen = None;
        }
        self.keep(record);
    }

    /// Takes `ordinary` as the ordinary window now, and records it where it
    /// is a change the player made.
    fn take_the_ordinary_window(&mut self, ordinary: Ordinary) {
        let Some(tracker) = self.tracker.as_mut() else {
            return;
        };
        let known = tracker.ordinary.replace(ordinary);
        // The window the player comes to on leaving a state that returned
        // on its own screen: theirs, though the opening made it.
        let left_to_the_player =
            tracker.been_in_a_state && std::mem::take(&mut tracker.leaving_is_the_players);
        let changed = match known {
            _ if std::mem::take(&mut tracker.next_is_the_systems) => false,
            _ if left_to_the_player => true,
            Some(known) => known != ordinary,
            None => tracker.been_in_a_state,
        };
        if changed {
            self.keep(RememberedWindow {
                size: ordinary.size,
                screen: ordinary.screen,
                place: ordinary.place,
                ..self.record
            });
        }
    }

    /// Makes `record` the document, and hands it to the storage, where it
    /// differs from the document as it stands and is one the game would
    /// read back.
    fn keep(&mut self, record: RememberedWindow) {
        if record == self.record || record.out_of_bounds().is_some() {
            return;
        }
        self.record = record;
        self.storage.save(record.to_json());
    }

    /// The game's end, `now`: with a last `reading` where there is a frame
    /// to take one in, and from the last one taken where there is not.
    /// Records what is still to record, waits for the document's last
    /// write, and stops the tracker. See the module docs.
    pub(crate) fn close(&mut self, now: Option<Duration>, reading: Option<&HostWindow>) {
        let Some(tracker) = self.tracker.as_ref() else {
            return;
        };
        let (now, settling) = (now.unwrap_or(tracker.last_sample), tracker.settling);
        let last = match reading {
            Some(reading) if reading.minimised == Some(true) => None,
            Some(reading) => {
                self.take_the_screens(now, reading);
                self.take_the_flags(now, reading);
                self.ordinary_in(reading)
            }
            None => settling.map(|(ordinary, _)| ordinary),
        };
        let guarded = self
            .tracker
            .as_ref()
            .is_some_and(|tracker| tracker.guarded(now) || tracker.holding_the_mark(now));
        if let Some(last) = last
            && !guarded
        {
            self.take_the_ordinary_window(last);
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
    pub(crate) fn record(&self) -> RememberedWindow {
        self.record
    }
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

    /// Whether the screen the window is in its state on is among
    /// `listed`, where it lay. `false` where the tracker knows of none.
    fn the_states_screen_stays(&self, listed: &[HostScreen]) -> bool {
        self.state_screen.is_some_and(|kept| {
            listed.iter().any(|screen| {
                ScreenMark::of(screen.pixels, screen.scale) == kept.mark
                    && screen.origin == kept.origin
            })
        })
    }

    /// Whether the screen of the last ordinary window known, found among
    /// the screens listed `before` as the next start would find it, is
    /// among `listed` as it was. `true` where no ordinary window is known,
    /// and `false` where one is and its screen cannot be found.
    fn the_ordinary_windows_screen_stays(
        &self,
        unit: crate::platform::DesktopUnit,
        before: &[HostScreen],
        listed: &[HostScreen],
    ) -> bool {
        let Some(ordinary) = self.ordinary else {
            return true;
        };
        ordinary
            .place
            .zip(ordinary.screen)
            .and_then(|(corner, kept)| {
                fit::screen_to_keep(unit, corner, ordinary.size, kept.scale(), before)
            })
            .and_then(|index| before.get(index))
            .is_some_and(|screen| listed.contains(screen))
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

        /// Every document saved so far, read back as windows.
        pub(crate) fn saved(&self) -> Vec<RememberedWindow> {
            self.saves
                .lock()
                .unwrap()
                .iter()
                .map(|json| RememberedWindow::from_json(json).expect("a document that reads back"))
                .collect()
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
    use super::testing::*;
    use super::*;
    use crate::platform::{DesktopUnit, StateReturn};

    const WINDOWS: Option<DesktopUnit> = Some(DesktopUnit::Pixels);

    fn secs(seconds: f32) -> Duration {
        Duration::from_secs_f32(seconds)
    }

    fn mark() -> Option<ScreenMark> {
        Some(ScreenMark::of(UVec2::new(2560, 1440), 1.0))
    }

    /// `screen` as a state's screen is kept.
    fn on(screen: HostScreen) -> Option<ScreenPlace> {
        Some(ScreenPlace {
            mark: ScreenMark::of(screen.pixels, screen.scale),
            origin: screen.origin,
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

    const SAVED: &str = r#"{"version":1,"width":1200,"height":800,"maximised":false,"fullscreen":false,"screen":{"width":2560,"height":1440,"scale":1000},"place":{"x":300,"y":200}}"#;

    fn saved_ordinary() -> Ordinary {
        Ordinary {
            size: UVec2::new(1200, 800),
            screen: mark(),
            place: Some(IVec2::new(300, 200)),
        }
    }

    /// The document is read once, as the game starts; a missing one is no
    /// warning, and one that cannot be read or used is a warning and no
    /// saved window.
    #[test]
    fn the_document_is_read_at_the_start_and_an_unusable_one_is_a_first_run() {
        let whole = memory(&Kept::holding(SAVED));
        assert_eq!(whole.saved(), RememberedWindow::from_json(SAVED).ok());
        assert_eq!(whole.record(), whole.saved().unwrap());

        let absent = memory(&Kept::default());
        assert_eq!(absent.saved(), None);
        assert_eq!(absent.record(), RememberedWindow::FIRST_RUN);

        let host = host(WINDOWS, StateReturn::BeforeShown);
        for (kept, expected) in [
            (Kept::holding("{}"), "does not parse"),
            (Kept::holding(&SAVED.replace(":1,", ":7,")), "version is 7"),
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
            [RememberedWindow {
                place: Some(IVec2::new(500, 260)),
                ..memory.saved().unwrap()
            }]
        );
        // And once: the same reading again is no change.
        stand(&mut memory, &moved, now + SETTLE + SAMPLE_EVERY, secs(5.0));
        assert_eq!(kept.saves.lock().unwrap().len(), 1);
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

    /// An opening that changed the window for itself - another screen, the
    /// size cut, centred - is the starting point, so the saved window
    /// stands in the document. What the player then changes is written,
    /// field by field: fullscreen alone leaves the saved size, place and
    /// screen as they were, and adds the screen it was entered on.
    #[test]
    fn what_the_opening_changed_for_itself_is_not_written_back() {
        let kept = Kept::holding(SAVED);
        let mut memory = memory(&kept);
        // Opened on a smaller screen, cut and centred, and maximised as a
        // first run there is.
        let mut laptop = window_at((0, 0), (1366, 705));
        laptop.maximised = true;
        let beneath = Ordinary {
            size: UVec2::new(1200, 608),
            screen: Some(ScreenMark::of(UVec2::new(1366, 768), 1.0)),
            place: Some(IVec2::new(83, 80)),
        };
        memory.arm(
            Duration::ZERO,
            Opened {
                ordinary: Some(beneath),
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
        assert_eq!(
            kept.saved(),
            [RememberedWindow {
                fullscreen: true,
                state_screen: on(one_screen()),
                ..memory.saved().unwrap()
            }],
            "the saved window, with the one flag and its screen"
        );
        // And leaves it again, back to the maximised window the opening
        // made: the flag goes back, and nothing else was the player's.
        laptop.fullscreen = false;
        laptop.maximised = true;
        laptop.pixels = UVec2::new(1366, 705);
        stand(&mut memory, &laptop, now, secs(5.0));
        assert_eq!(kept.saved().len(), 2);
        assert_eq!(kept.saved()[1], memory.saved().unwrap());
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
            [RememberedWindow {
                size: UVec2::new(1040, 900),
                maximised: false,
                fullscreen: false,
                screen: mark(),
                place: Some(IVec2::new(900, 120)),
                state_screen: None,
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
        assert!(memory.record().fullscreen);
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
            [RememberedWindow {
                size: UVec2::new(1300, 1000),
                maximised: false,
                fullscreen: false,
                screen: mark(),
                place: Some(IVec2::new(760, 270)),
                state_screen: None,
            }]
        );
    }

    /// The state's screen is the one the window stands on when the player
    /// puts it in a state, and the one the player carries it to in that
    /// state; it goes when the last flag does. The ordinary window beneath
    /// stays the one that was known.
    #[test]
    fn a_states_screen_is_where_the_player_entered_it_and_carried_it() {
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
        let saved = memory.saved().unwrap();

        // Dragged to the top edge of the television: maximised there,
        // without ever resting on it as an ordinary window.
        let mut maximised = on_the_television(window_at((2552, -8), (3840, 2097)));
        maximised.maximised = true;
        let now = stand(&mut memory, &maximised, now, secs(5.0));
        assert_eq!(
            kept.saved(),
            [RememberedWindow {
                maximised: true,
                state_screen: on(television()),
                ..saved
            }]
        );

        // Carried back to the first screen, still maximised.
        let mut carried = with_both(window_at((-8, -8), (2560, 1377)));
        carried.maximised = true;
        let now = stand(&mut memory, &carried, now, secs(5.0));
        assert_eq!(kept.saved().len(), 2);
        assert_eq!(
            kept.saved()[1],
            RememberedWindow {
                maximised: true,
                state_screen: on(one_screen()),
                ..saved
            }
        );

        // Fullscreen over it, and out of both: the state's screen goes
        // with the last flag.
        let mut fullscreen = with_both(window_at((0, 0), (2560, 1440)));
        fullscreen.fullscreen = true;
        let now = stand(&mut memory, &fullscreen, now, secs(5.0));
        assert_eq!(kept.saved().len(), 3);
        assert!(kept.saved()[2].fullscreen && kept.saved()[2].maximised);
        assert_eq!(kept.saved()[2].state_screen, on(one_screen()));
        let now = stand(&mut memory, &carried, now, secs(5.0));
        assert_eq!(kept.saved().len(), 4);
        assert_eq!(kept.saved()[3].state_screen, on(one_screen()));
        stand(&mut memory, &resting, now, secs(5.0));
        assert_eq!(kept.saved().len(), 5);
        assert_eq!(kept.saved()[4], saved);
    }

    /// A state the opening entered for itself, on another screen than the
    /// one kept for it, leaves the kept one in the document: at once where
    /// the state had arrived as the opening ended, and when it arrives
    /// where it had not. Maximised and fullscreen alike.
    #[test]
    fn the_openings_own_state_leaves_the_kept_screen_in_the_document() {
        for fullscreen in [false, true] {
            let flag = if fullscreen {
                r#""fullscreen":false"#
            } else {
                r#""maximised":false"#
            };
            let saved = SAVED
                .replace(flag, &flag.replace("false", "true"))
                .replace(
                    r#""place":{"x":300,"y":200}}"#,
                    r#""place":{"x":300,"y":200},"state_screen":{"width":3840,"height":2160,"scale":1500,"x":2560,"y":0}}"#,
                );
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
                assert_eq!(memory.saved().unwrap().state_screen, on(television()));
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
                assert_eq!(memory.record().state_screen, on(television()), "{case}");

                // The control: the same state entered by the player is
                // written, on the screen the window stands on. Over a
                // maximised window that is fullscreen; a fullscreen is left
                // first, and entered again.
                if fullscreen {
                    let ordinary = window_at((300, 200), (1200, 800));
                    let now = stand(&mut memory, &ordinary, now, secs(3.0));
                    assert_eq!(kept.saved().len(), 1, "{case}");
                    assert!(!kept.saved()[0].fullscreen, "{case}");
                    stand(&mut memory, &over_it, now, secs(3.0));
                    assert_eq!(kept.saved().len(), 2, "{case}");
                    assert_eq!(kept.saved()[1].state_screen, on(one_screen()), "{case}");
                } else {
                    stand(&mut memory, &over_it, now, secs(3.0));
                    assert_eq!(kept.saved().len(), 1, "{case}");
                    assert_eq!(kept.saved()[0].state_screen, on(one_screen()), "{case}");
                }
            }
        }
    }

    /// A screen unplugged while the game is open takes the window to
    /// another, and none of that is the player's: the arrangement stays in
    /// the document, so that the screen's return brings it back. What the
    /// player does afterwards is written. The control is the same move
    /// with no change in the list of screens.
    #[test]
    fn what_the_system_does_as_screens_come_and_go_is_not_written() {
        const ON_THE_TELEVISION: &str = r#"{"version":1,"width":1600,"height":1000,"maximised":false,"fullscreen":false,"screen":{"width":3840,"height":2160,"scale":1500},"place":{"x":3000,"y":300}}"#;
        let resting = on_the_television(window_at((3000, 300), (2400, 1500)));
        let known = Ordinary {
            size: UVec2::new(1600, 1000),
            screen: Some(ScreenMark::of(UVec2::new(3840, 2160), 1.5)),
            place: Some(IVec2::new(3000, 300)),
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
        assert_eq!(kept.saved()[0].place, Some(IVec2::new(3300, 500)));

        // A flag that changes with the list is the system's too: the
        // television goes while the window is fullscreen on it, and the
        // system brings the window out of fullscreen on the other screen.
        let kept = Kept::holding(ON_THE_TELEVISION);
        let (mut memory, now) = start(&kept);
        let mut fullscreen = on_the_television(window_at((2560, 0), (3840, 2160)));
        fullscreen.fullscreen = true;
        let now = stand(&mut memory, &fullscreen, now, secs(5.0));
        assert_eq!(kept.saved().len(), 1, "the player's fullscreen");
        let now = stand(&mut memory, &moved, now, secs(10.0));
        assert_eq!(kept.saved().len(), 1, "unplugged while fullscreen");
        let last = kept.saved()[0];
        assert!(last.fullscreen);
        assert_eq!(last.state_screen, on(television()));
        assert_eq!(last.place, Some(IVec2::new(3000, 300)));
        // Closing then writes nothing either.
        memory.close(Some(now), Some(&moved));
        assert_eq!(kept.saved().len(), 1);

        // The control: the same move with both screens still listed.
        let kept = Kept::holding(ON_THE_TELEVISION);
        let (mut memory, now) = start(&kept);
        stand(&mut memory, &with_both(moved.clone()), now, secs(10.0));
        assert_eq!(kept.saved().len(), 1);
        assert_eq!(kept.saved()[0].place, Some(IVec2::new(440, 300)));
        assert_eq!(kept.saved()[0].screen, mark());
    }

    /// A minimised window is never read: Windows reports it far off every
    /// screen, at no size and not maximised, and none of that is taken.
    /// Nor is a window of no size the host does not call minimised.
    #[test]
    fn a_minimised_window_is_not_read() {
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
        let mut minimised = window_at((-32000, -32000), (0, 0));
        minimised.minimised = Some(true);
        minimised.screen = None;
        let now = stand(&mut memory, &minimised, now, secs(10.0));
        memory.close(Some(now), Some(&minimised));
        assert!(kept.saves.lock().unwrap().is_empty());
        assert!(memory.record().maximised);

        // The control: the same readings without the host's word that the
        // window is minimised read as a window no longer maximised.
        let kept = Kept::holding(&maximised);
        let mut memory = self::memory(&kept);
        memory.arm(
            Duration::ZERO,
            Opened {
                ordinary: Some(saved_ordinary()),
                maximised: Asked::Entered,
                ..default()
            },
            Some(&window),
        );
        minimised.minimised = Some(false);
        stand(&mut memory, &minimised, Duration::ZERO, secs(10.0));
        assert_eq!(kept.saved().len(), 1);
        assert!(!kept.saved()[0].maximised);
        // Its size and place are still not taken: a window of no size is
        // not an ordinary one.
        assert_eq!(kept.saved()[0].size, UVec2::new(1200, 800));
        assert_eq!(kept.saved()[0].place, Some(IVec2::new(300, 200)));
    }

    /// Leaving fullscreen on a Mac when the game itself asks to, as
    /// winit's source can report it: winit says at once that the window is
    /// not fullscreen, while for the length of the animation it may still
    /// cover the screen and answer zoomed. Neither is taken: the flag is,
    /// and the ordinary window stays the one before. macOS 26.6.2 gave no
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
        assert_eq!(kept.saved().len(), 1, "the flag alone");
        assert!(!kept.saved()[0].fullscreen && !kept.saved()[0].maximised);
        // It ends on the window that was there before.
        let back = window_at((300, 200), (1200, 800));
        let now = stand(&mut memory, &back, now, secs(5.0));
        assert_eq!(kept.saved().len(), 1, "the ordinary window did not change");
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
        let saved = RememberedWindow::from_json(&fullscreen_saved).unwrap();
        let left = RememberedWindow {
            fullscreen: false,
            ..saved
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
        assert_eq!(kept.saved(), [left], "the flag alone, and no maximise");
        let now = stand(&mut memory, &ordinary, now, secs(5.0));
        assert_eq!(kept.saved(), [left], "back where it was remembered");
        stand(&mut memory, &maximised, now, secs(5.0));
        assert!(!memory.take_unmaximise());
        assert_eq!(kept.saved().len(), 2, "the player's own maximise");
        assert!(kept.saved()[1].maximised);

        // The control: nothing borrowed.
        let kept = Kept::holding(&fullscreen_saved);
        let (mut memory, now) = start(&kept, false);
        stand(&mut memory, &maximised, now, secs(5.0));
        assert!(!memory.take_unmaximise());
        assert_eq!(kept.saved().len(), 2);
        assert!(kept.saved()[1].maximised && !kept.saved()[1].fullscreen);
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
        let saved = RememberedWindow::from_json(&fullscreen_saved).unwrap();
        let left = RememberedWindow {
            fullscreen: false,
            ..saved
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

    /// The borrowed maximise is asked back once, whatever fullscreen does
    /// in between. Maximised for less than [`TAKING_BACK`] after leaving,
    /// then fullscreen again: the wait starts again from the second
    /// leaving, and the asking comes once, after it. And once asked,
    /// fullscreen again and maximised for three times the wait asks
    /// nothing more. Neither writes a maximise.
    #[test]
    fn a_borrowed_maximise_is_asked_back_once_across_later_fullscreens() {
        let fullscreen_saved = SAVED.replace(r#""fullscreen":false"#, r#""fullscreen":true"#);
        let mut fullscreen = window_at((0, 0), (2560, 1440));
        fullscreen.fullscreen = true;
        let mut maximised = window_at((0, 25), (2560, 1375));
        maximised.maximised = true;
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
        let no_maximise_written = |kept: &Kept| {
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
        stand(&mut memory, &maximised, now, secs(5.0));
        assert!(memory.take_unmaximise());
        assert!(!memory.take_unmaximise(), "once");
        no_maximise_written(&kept);

        // Fullscreen again once it has been asked back.
        let kept = Kept::holding(&fullscreen_saved);
        let (mut memory, now) = start(&kept);
        let now = stand(&mut memory, &maximised, now, TAKING_BACK * 2);
        assert!(memory.take_unmaximise());
        let now = stand(&mut memory, &fullscreen, now, secs(5.0));
        stand(&mut memory, &maximised, now, TAKING_BACK * 3);
        assert!(!memory.take_unmaximise(), "no second asking");
        no_maximise_written(&kept);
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
            let last = kept.saved().last().copied().unwrap();
            assert_eq!(last.maximised, !taken_back, "{back_for:?}");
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
            let saved = RememberedWindow::from_json(&both).unwrap();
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
            let left = RememberedWindow {
                fullscreen: false,
                ..saved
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

    /// Where the opening entered a remembered state before it could read
    /// the window, the ordinary window the desktop gives on the way out is
    /// the desktop's: under a tiling window manager it is the tile, and it
    /// is not written. What the player does to it afterwards is. The
    /// control is the same from an opening that had read the window.
    #[test]
    fn the_window_a_desktop_gives_beneath_an_unread_opening_is_not_written() {
        const UNDER_X11: &str = r#"{"version":1,"width":1200,"height":800,"maximised":false,"fullscreen":true,"screen":{"width":2560,"height":1440,"scale":1000}}"#;
        let asked = Ordinary {
            size: UVec2::new(1200, 800),
            screen: mark(),
            place: None,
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
        let saved = RememberedWindow::from_json(UNDER_X11).unwrap();

        let kept = Kept::holding(UNDER_X11);
        let (mut memory, now) = start(&kept, true);
        let now = stand(&mut memory, &tile, now, secs(5.0));
        assert_eq!(
            kept.saved(),
            [RememberedWindow {
                fullscreen: false,
                ..saved
            }],
            "the flag alone"
        );
        // The player then floats the window and makes it smaller.
        let floated = window_at((400, 300), (1100, 700));
        stand(&mut memory, &floated, now, secs(5.0));
        assert_eq!(kept.saved().len(), 2);
        assert_eq!(kept.saved()[1].size, UVec2::new(1100, 700));

        let kept = Kept::holding(UNDER_X11);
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
    /// [`CLOSING_GUARD`] of a flag's change it is not, and the flag is.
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
            [RememberedWindow {
                fullscreen: false,
                ..memory.saved().unwrap()
            }]
        );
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
        assert_eq!(
            on(WINDOWS).ordinary_in(&reading),
            Some(Ordinary {
                size: UVec2::new(1042, 800),
                screen: mark(),
                place: Some(IVec2::new(40, 60)),
            })
        );
        // X11: the screen, and no place.
        assert_eq!(
            on(None).ordinary_in(&reading),
            Some(Ordinary {
                size: UVec2::new(1042, 800),
                screen: mark(),
                place: None,
            })
        );
        // Wayland: neither.
        let unplaced = HostWindow {
            place: None,
            minimised: None,
            ..reading.clone()
        };
        assert_eq!(
            on(None).ordinary_in(&unplaced),
            Some(Ordinary {
                size: UVec2::new(1042, 800),
                screen: None,
                place: None,
            })
        );
        // A host that keeps a place has no use for a window on no screen:
        // one the system names on none, and that no listed screen holds
        // any of.
        let nowhere = HostWindow {
            screen: None,
            place: Some(IVec2::new(9000, 9000)),
            ..reading.clone()
        };
        assert_eq!(on(WINDOWS).ordinary_in(&nowhere), None);
        assert!(on(None).ordinary_in(&nowhere).is_some());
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
    /// screens, and a hidden window may be named on none. Where no screen
    /// holds any of the window, the system's word is all there is.
    #[test]
    fn the_screen_kept_is_the_one_holding_most_of_the_window() {
        let memory = memory(&Kept::default());
        let the_televisions = Some(ScreenMark::of(UVec2::new(3840, 2160), 1.5));
        // 760 of its 1200 pixels across are on the first screen, and the
        // system names the television.
        let across = HostWindow {
            screen: Some(television()),
            ..with_both(window_at((1800, 200), (1200, 800)))
        };
        assert_eq!(memory.as_kept(&across).screen, mark());
        // The control: 1040 of them on the television, named on the first.
        let mostly = with_both(window_at((2400, 200), (1200, 800)));
        assert_eq!(memory.as_kept(&mostly).screen, the_televisions);
        // Named on no screen, and found on one.
        let hidden = HostWindow {
            screen: None,
            ..with_both(window_at((300, 200), (1200, 800)))
        };
        assert_eq!(memory.as_kept(&hidden).screen, mark());
        // Off every screen: the system's word, where it has one.
        let nowhere = HostWindow {
            screen: Some(television()),
            ..with_both(window_at((9000, 9000), (1200, 800)))
        };
        assert_eq!(memory.as_kept(&nowhere).screen, the_televisions);
        let unnamed = HostWindow {
            screen: None,
            ..nowhere
        };
        assert_eq!(memory.as_kept(&unnamed).screen, None);
    }

    /// While the window is maximised or fullscreen there is no ordinary
    /// window to see the system move, so after a change in the list of
    /// screens the next one is taken as the system's: but only where the
    /// change touched the screen the state stands on or the screen of the
    /// ordinary window beneath. A screen that is neither can come and go,
    /// and the window the player then leaves the state for is theirs. On a
    /// host that keeps no screen for a state, any change counts.
    #[test]
    fn only_a_change_to_the_windows_own_screens_makes_the_next_window_the_systems() {
        let resting = window_at((300, 200), (1200, 800));
        let mut maximised = window_at((-8, -8), (2560, 1377));
        maximised.maximised = true;
        // Where the player drops the window, dragging it out of maximise.
        let dropped = window_at((500, 300), (1100, 700));

        // The television comes and goes while the window is maximised on
        // the first screen, where its ordinary window is too.
        let comes_and_goes = |place: Option<DesktopUnit>| {
            let kept = Kept::holding(SAVED);
            let (mut memory, _) = WindowMemory::load(
                host(place, StateReturn::BeforeShown),
                Box::new(kept.clone()),
            );
            let known = Ordinary {
                place: place.and(saved_ordinary().place),
                ..saved_ordinary()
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
            let now = stand(&mut memory, &with_both(maximised.clone()), now, secs(3.0));
            let now = stand(&mut memory, &maximised, now, secs(3.0));
            assert_eq!(kept.saved().len(), 1);
            stand(&mut memory, &dropped, now, secs(3.0));
            kept.saved()
        };
        let on_windows = comes_and_goes(WINDOWS);
        let last = on_windows.last().unwrap();
        assert!(!last.maximised);
        assert_eq!(last.size, UVec2::new(1100, 700), "the player's window");
        assert_eq!(last.place, Some(IVec2::new(500, 300)));
        let on_linux = comes_and_goes(None);
        let last = on_linux.last().unwrap();
        assert!(!last.maximised);
        assert_eq!(last.size, UVec2::new(1200, 800), "taken as the system's");

        // The control: the screen the state stands on goes. The system
        // carries the maximised window to the first screen, and the
        // window the player then leaves the state for is not written.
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
        assert_eq!(kept.saved()[0].state_screen, on(television()));
        let now = stand(&mut memory, &maximised, now, secs(3.0));
        assert_eq!(kept.saved().len(), 1, "carried by the system");
        stand(&mut memory, &dropped, now, secs(3.0));
        assert_eq!(kept.saved().len(), 2, "the flag, which the player changed");
        let last = kept.saved()[1];
        assert!(!last.maximised);
        assert_eq!(last.size, UVec2::new(1200, 800));
        assert_eq!(last.place, Some(IVec2::new(300, 200)));
    }

    /// A carry is from one screen the system names to another. A hidden
    /// window may be named on no screen as the opening ends, and the screen
    /// first named for it afterwards was not carried to: the document's
    /// own screen for the state stays. The control is the same readings
    /// after one that named the kept screen.
    #[test]
    fn a_state_first_named_on_a_screen_was_not_carried_there() {
        let saved = SAVED
            .replace(r#""maximised":false"#, r#""maximised":true"#)
            .replace(
                r#""place":{"x":300,"y":200}}"#,
                r#""place":{"x":300,"y":200},"state_screen":{"width":3840,"height":2160,"scale":1500,"x":2560,"y":0}}"#,
            );
        let mut here = with_both(window_at((-8, -8), (2560, 1377)));
        here.maximised = true;
        let mut there = on_the_television(window_at((2552, -8), (3840, 2097)));
        there.maximised = true;

        for named in [false, true] {
            let kept = Kept::holding(&saved);
            let mut memory = memory(&kept);
            let first = HostWindow {
                screen: named.then(television),
                ..there.clone()
            };
            memory.arm(
                Duration::ZERO,
                Opened {
                    ordinary: Some(saved_ordinary()),
                    maximised: Asked::Entered,
                    ..default()
                },
                Some(&first),
            );
            let now = stand(&mut memory, &first, Duration::ZERO, secs(3.0));
            assert!(kept.saves.lock().unwrap().is_empty());
            stand(&mut memory, &here, now, secs(3.0));
            if named {
                assert_eq!(kept.saved().len(), 1, "carried");
                assert_eq!(kept.saved()[0].state_screen, on(one_screen()));
            } else {
                assert!(kept.saves.lock().unwrap().is_empty(), "first named");
                assert_eq!(memory.record().state_screen, on(television()));
            }
        }
    }

    /// A move still settling when the window is minimised is taken with
    /// the first minimised reading, as it would be at the game's end: no
    /// later reading of it may come. Not so within [`CLOSING_GUARD`] of a
    /// flag's change, when the reading may be of the system's own way out
    /// of a state.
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
        stand(&mut memory, &minimised, now + 2 * SAMPLE_EVERY, secs(5.0));
        assert_eq!(kept.saved().len(), 1, "the flag alone");
        assert!(!kept.saved()[0].maximised);
        assert_eq!(kept.saved()[0].size, UVec2::new(1200, 800));
        assert_eq!(kept.saved()[0].place, Some(IVec2::new(300, 200)));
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
        assert_eq!(memory.record(), RememberedWindow::FIRST_RUN);
        assert!(kept.saves.lock().unwrap().is_empty(), "the file is left");

        let mut memory = self::memory(&kept);
        memory.arm(Duration::ZERO, Opened::default(), None);
        memory.forget_the_document();
        assert!(memory.saved().is_some());
        assert_eq!(memory.record(), memory.saved().unwrap());
    }
}
