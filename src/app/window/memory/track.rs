//! Remembering the window while the game runs: what is read, what counts
//! as the player's doing, and when the document is written.
//!
//! [`WindowMemory`] holds what the game last read from its document, the
//! host's way of reading the window and the storage the document goes to.
//! Once the window has opened it is armed ([`WindowMemory::arm`]), and from
//! then on [`remember_the_window`] reads the window from the system
//! [`SAMPLE_EVERY`] and hands the reading to [`WindowMemory::sample`].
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
//! So arming takes the opening's own results as the starting point, and
//! each of three things is recorded only when it changes from there:
//!
//! - **Fullscreen**, when the system's answer flips.
//! - **Maximised**, when the system's answer flips, read only while the
//!   window is not fullscreen and not within [`SETTLE`] of a change of
//!   fullscreen, since a fullscreen window answers this either way. A state
//!   the opening asked for and that had not arrived when the tracker was
//!   armed is the opening's own when it does arrive, and is not recorded.
//! - **The ordinary window**, its size, place and screen together, when a
//!   reading of it that has stood unchanged for [`SETTLE`] differs from the
//!   last one known. A reading is of the ordinary window only when the
//!   window is neither maximised, fullscreen nor minimised, is not of no
//!   size, does not cover its whole screen - which a fullscreen window
//!   does on most screens, also one the system reports as a window, as
//!   winit does under X11 for a fullscreen the window manager entered by
//!   itself - and when [`SETTLE`] has passed since either flag last
//!   changed. That wait is what keeps a Mac's animation into and out of
//!   fullscreen from being read as the ordinary window: winit changes its
//!   answer at one end of the animation, and on a screen with a camera
//!   housing a fullscreen window stops below it and covers less than the
//!   whole screen. Where the opening knew the ordinary window
//!   (`super::restore`), that is the last one known. Where it did not, the
//!   first settled reading becomes it unrecorded if the window has been in
//!   neither state since it opened, and is recorded if it has: a first
//!   run's window that opened maximised and was then dragged out of it is
//!   where the player put it. And where the opening entered a remembered
//!   state before it could read the window, as it does under X11 and
//!   Wayland, the first settled reading on the way out of that state
//!   becomes the last one known, unrecorded: it is the size the desktop
//!   gives a window the player has not touched, which under a tiling
//!   window manager is the tile's (i3 gave 1916x1008 where 1040x900 was
//!   asked for, on 2026-12-05), and under a compositor that never saw the
//!   window ordinary may be a size of the compositor's own (labwc 0.7.1
//!   gave 640x480, the same day).
//!
//! **A maximise the opening borrowed is not the player's either.** On a
//! Mac the opening maximises the window for itself as its way into a
//! remembered fullscreen, and asks for the maximise back beneath the
//! fullscreen (`super::restore`), which winit carries out as fullscreen is
//! left. So after such an opening nothing is read of maximised until a
//! reading clear of fullscreen shows the window no longer maximised. And
//! where the window is still maximised [`TAKING_BACK`] after fullscreen
//! was left, the game asks the system to un-maximise it, once
//! ([`WindowMemory::take_unmaximise`]), and records nothing. The price is
//! that a player who maximises the window in the first moments after
//! leaving such a fullscreen, before a reading has shown it without the
//! borrowed maximise, may see their own taken back, once. On the macOS
//! this was tried on the system took the maximise back itself, so the
//! game's own asking is held by a test and has not been seen on a Mac.
//!
//! With a flag goes **the state's screen**: the screen the window stands
//! on when the player puts it in a state, kept while either flag is set,
//! and recorded again when the player carries the window to another screen
//! in that state, as Win+Shift+Arrow does on Windows. Only a host that
//! keeps a place keeps it.
//!
//! **A change in the list of screens is the system's doing, and so is what
//! happens to the window with it.** A screen unplugged while the game is
//! open takes the window to another, and plugging it in again should bring
//! the arrangement back, so none of that is recorded: a flag that changes
//! within [`SETTLE`] of a change in the list is followed and not written,
//! and the next ordinary window to settle after one becomes the last one
//! known, unrecorded. Where the window was in a state at the time, that is
//! the ordinary window it shows on leaving the state, which is where the
//! system put it; a player who drags the window in the same moment has to
//! move it once more for the move to count.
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
//! maximised.
//!
//! # When the document is written
//!
//! At each recorded change, by handing it to the storage, which on a
//! desktop writes it on a thread of its own
//! (`crate::platform::WindowStateStorage`): what the main thread pays is
//! the document's serialising, under 200 bytes, and the handing over. A
//! drag or a resize is a run of readings that differ, so nothing is
//! recorded until it has ended and [`SETTLE`] has passed.
//!
//! The game's end is the one place the main thread waits for a write. A
//! close request - the close button, Alt-F4 - leaves one more frame, and
//! [`remember_the_window_as_it_closes`] reads the window a last time in it,
//! takes a reading of the ordinary window without waiting for it to settle
//! unless a flag changed within [`CLOSING_GUARD`], and waits up to
//! [`FLUSH_LIMIT`] for the writing to finish. A quit that runs no frame, as
//! Command-Q on a Mac, reaches the same through `Drop`, with the last
//! reading taken in place of a new one. A process that is killed has what
//! was written before, which lacks at most the last change: one less than
//! [`SETTLE`] plus [`SAMPLE_EVERY`] old, and the time its write took.

use std::time::Duration;

use bevy::ecs::system::NonSendMarker;
use bevy::prelude::*;
use bevy::window::{PrimaryWindow, WindowCloseRequested};

use super::remembered::{RememberedWindow, ScreenMark, ScreenPlace};
use crate::platform::{
    HostScreen, HostWindow, WINDOW_STATE_FILE_NAME, WindowMemoryHost, WindowStateStorage,
};

/// How often the window is read from the system: four times a second.
pub(crate) const SAMPLE_EVERY: Duration = Duration::from_millis(250);

/// How long a reading of the ordinary window must stand unchanged, and how
/// long after a flag last changed, before it is taken: a second, which is
/// longer than a Mac's animation into or out of fullscreen ran when it was
/// measured (`FULLSCREEN_HOLD`), and than any pause in a drag worth
/// keeping.
pub(crate) const SETTLE: Duration = Duration::from_secs(1);

/// How long after a flag last changed a reading of the ordinary window is
/// taken at the game's end without having settled: two seconds, twice
/// [`SETTLE`], since there is no later reading to correct it.
pub(crate) const CLOSING_GUARD: Duration = Duration::from_secs(2);

/// How long after fullscreen is left a maximise the opening borrowed is
/// given to go by itself before the game takes it back: two seconds. The
/// system's way out of fullscreen and the un-maximise after it took 0.85 to
/// 0.93 s together where they were measured (macOS 26, 2026-12-05), and a
/// request made while that way out is still running would land in the
/// middle of it.
pub(crate) const TAKING_BACK: Duration = Duration::from_secs(2);

/// How long the game's end waits for the document's last write: two
/// seconds, where a write was measured at 12 to 17 ms.
pub(crate) const FLUSH_LIMIT: Duration = Duration::from_secs(2);

/// The ordinary window as one reading shows it: what of a reading is kept.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Ordinary {
    /// Its inside, in logical pixels.
    pub(crate) size: UVec2,
    /// The screen it stands on, where the host says where its windows are.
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
    /// A maximise the opening borrowed, until it is seen gone.
    borrowed: Borrowed,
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
            Err(reason) => (
                None,
                Some(format!(
                    "The window's remembered state ({WINDOW_STATE_FILE_NAME}) is not used, and \
                     the window opens as on a first run: {reason}"
                )),
            ),
        };
        let memory = Self {
            host,
            storage,
            saved,
            record: saved.unwrap_or(RememberedWindow::FIRST_RUN),
            opened: false,
            tracker: None,
            unmaximise: false,
        };
        (memory, warning)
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
    pub(crate) fn as_kept(&self, reading: &HostWindow) -> Ordinary {
        Ordinary {
            size: (reading.pixels.as_dvec2() / reading.scale)
                .round()
                .as_uvec2(),
            screen: reading
                .place
                .and(reading.screen)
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
            fullscreen_changed: None,
            flag_changed: None,
            ordinary: opened.ordinary,
            settling: None,
            state_screen: reading
                .filter(|_| maximised || fullscreen)
                .and_then(|reading| self.state_screen_in(reading)),
            screens: reading.map(|reading| (reading.screens.clone(), reading.primary)),
            screens_changed: None,
            next_is_the_systems: opened.ordinary_unread,
            borrowed: if opened.borrowed_maximise {
                Borrowed::Held
            } else {
                Borrowed::No
            },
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
            tracker.settling = None;
            return;
        }
        self.take_the_screens(now, reading);
        self.take_the_flags(now, reading);
        let ordinary = self.ordinary_in(reading);
        let Some(tracker) = self.tracker.as_mut() else {
            return;
        };
        let Some(ordinary) = ordinary else {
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
        let Some(tracker) = self.tracker.as_mut() else {
            return;
        };
        let unchanged = tracker.screens.as_ref().is_some_and(|(screens, primary)| {
            *screens == reading.screens && *primary == reading.primary
        });
        if unchanged {
            return;
        }
        if tracker.screens.is_some() {
            tracker.screens_changed = Some(now);
            tracker.next_is_the_systems = true;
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
            if reading.fullscreen && tracker.awaited.fullscreen {
                tracker.awaited.fullscreen = false;
                not_the_players = true;
            } else if the_systems {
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
            if !reading.maximised {
                tracker.borrowed = Borrowed::No;
            } else if tracker.borrowed == Borrowed::Held && long_enough {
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
        let carried = in_a_state && on != tracker.state_screen && !the_systems && !not_the_players;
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
        let changed = match known {
            _ if std::mem::take(&mut tracker.next_is_the_systems) => false,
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
            .and_then(|tracker| tracker.flag_changed)
            .is_some_and(|changed| now.saturating_sub(changed) < CLOSING_GUARD);
        if let Some(last) = last
            && !guarded
        {
            self.take_the_ordinary_window(last);
        }
        self.tracker = None;
        self.storage.flush(FLUSH_LIMIT);
    }

    /// Why the document's last write failed, once, where one has.
    pub(crate) fn take_failure(&self) -> Option<String> {
        self.storage.take_failure()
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
    /// reading taken, and the last write is waited for.
    fn drop(&mut self) {
        self.close(None, None);
    }
}

/// Reads the window [`SAMPLE_EVERY`] once the tracker is armed, and writes
/// a failed write's reason to the log, once a run. winit's windows live on
/// the main thread, so this runs there.
pub(crate) fn remember_the_window(
    mut windows: Query<(Entity, &mut Window), With<PrimaryWindow>>,
    mut memory: ResMut<WindowMemory>,
    time: Res<Time<Real>>,
    mut logged: Local<bool>,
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
    if !*logged && let Some(failure) = memory.take_failure() {
        *logged = true;
        warn!(
            "The window's state was not saved, and the window may open as it did this time: \
             {failure}"
        );
    }
}

/// On a request to close the primary window, reads it a last time and
/// waits for the document's last write ([`WindowMemory::close`]). The
/// window is still the system's in the frame its close is asked for.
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
    /// where it had not.
    #[test]
    fn the_openings_own_state_leaves_the_kept_screen_in_the_document() {
        let saved = SAVED
            .replace(r#""maximised":false"#, r#""maximised":true"#)
            .replace(
                r#""place":{"x":300,"y":200}}"#,
                r#""place":{"x":300,"y":200},"state_screen":{"width":3840,"height":2160,"scale":1500,"x":2560,"y":0}}"#,
            );
        let mut maximised = window_at((-8, -8), (2560, 1377));
        maximised.maximised = true;

        for arrived in [true, false] {
            let kept = Kept::holding(&saved);
            let mut memory = memory(&kept);
            assert_eq!(memory.saved().unwrap().state_screen, on(television()));
            let opened = Opened {
                ordinary: Some(saved_ordinary()),
                maximised: if arrived {
                    Asked::Entered
                } else {
                    Asked::Awaited
                },
                ..default()
            };
            let mut now = Duration::ZERO;
            if arrived {
                memory.arm(now, opened, Some(&maximised));
            } else {
                let ordinary = window_at((300, 200), (1200, 800));
                memory.arm(now, opened, Some(&ordinary));
                now = stand(&mut memory, &ordinary, now, secs(0.5));
            }
            let now = stand(&mut memory, &maximised, now, secs(10.0));
            assert!(kept.saves.lock().unwrap().is_empty(), "arrived: {arrived}");
            assert_eq!(memory.record().state_screen, on(television()));

            // The control: the player's own fullscreen over it is written,
            // on the screen the window stands on.
            let mut fullscreen = window_at((0, 0), (2560, 1440));
            fullscreen.fullscreen = true;
            stand(&mut memory, &fullscreen, now, secs(3.0));
            assert_eq!(kept.saved().len(), 1);
            assert_eq!(kept.saved()[0].state_screen, on(one_screen()));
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

    /// Leaving fullscreen on a Mac when the game itself asks to: winit says
    /// at once that the window is not fullscreen, while for the length of
    /// the animation it still covers the screen, and a zoomed answer in that
    /// time means nothing. Neither is taken: the flag is, and the ordinary
    /// window stays the one before. (Left by the green button, winit goes on
    /// saying fullscreen until the animation ends, and there is nothing to
    /// guard against.)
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
        let short = TAKING_BACK - SAMPLE_EVERY;
        let now = stand(&mut memory, &maximised, now, short - SAMPLE_EVERY);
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

    /// Only the opening's own maximise is taken back. A window remembered
    /// maximised beneath its fullscreen leaves fullscreen maximised and is
    /// left so, however long it stands and however often fullscreen is
    /// entered and left again. So is a window the player maximised, also
    /// after a start that borrowed a maximise, whichever of the two took
    /// that one back.
    #[test]
    fn a_maximise_that_is_the_players_is_never_taken_back() {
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
    /// pixels.
    #[test]
    fn a_reading_is_kept_as_the_host_allows() {
        let reading = HostWindow {
            pixels: UVec2::new(1304, 1000),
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
                size: UVec2::new(1043, 800),
                screen: mark(),
                place: Some(IVec2::new(40, 60)),
            })
        );
        // X11: the screen, and no place.
        assert_eq!(
            on(None).ordinary_in(&reading),
            Some(Ordinary {
                size: UVec2::new(1043, 800),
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
                size: UVec2::new(1043, 800),
                screen: None,
                place: None,
            })
        );
        // A host that keeps a place has no use for a window on no screen.
        let nowhere = HostWindow {
            screen: None,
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
}
