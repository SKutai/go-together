//! The window remembered from one run to the next, on a desktop.
//!
//! The game keeps one arrangement of its window for each screen it has
//! been used on: the ordinary window's size, on a Mac and on Windows its
//! place on that screen too, and whether it was maximised or fullscreen
//! there. A desktop window opens as the player last left it on the screen
//! it opens on: with several screens connected, the one the player last
//! chose among them, and where none of them has an arrangement, the
//! primary screen, as a first run would open there at the size used last.
//! Linux keeps no place, since there the desktop places every window:
//! under X11 an arrangement belongs to the screen that is primary, and
//! under Wayland, which tells a program nothing of its screens, one
//! arrangement serves them all. A minimised window is never remembered as
//! one, and a browser build remembers nothing: this module is not part of
//! it.
//!
//! The parts:
//!
//! - [`remembered`]: the arrangements kept, the choices between screens,
//!   and the document they are kept in, `window.json` beside the settings.
//! - [`fit`]: how the arrangement that opens is put on the screens found
//!   now, as functions of numbers - on its own screen as it was, centred
//!   and cut to fit where it cannot stand there, and on the primary screen
//!   as a first run would open there where no connected screen has one -
//!   and which screen a window is on.
//! - [`restore`]: the opening itself, in the order each host needs.
//! - [`track`]: reading the window while the game runs, saying when it has
//!   come to rest and whose doing that was; and on a Mac, taking back a
//!   maximise the opening made for itself where the system left it.
//! - [`rest`]: what each rest writes, and for which screen.
//!
//! # What a player can do about it
//!
//! Nothing in the game shows or resets what is remembered. Deleting
//! `window.json` from the game's data folder (`README.md` says where that
//! is on each system) makes the next start a first run's again, and so
//! does a document the game cannot read or use: it is never repaired, only
//! replaced the next time the player changes the window.
//!
//! # What does not come back
//!
//! - **An arrangement, while the game runs.** One is brought back only as
//!   the game starts. A window the player drags to another screen while the
//!   game runs becomes that screen's arrangement at the size it has, in
//!   place of the one it had: after docking with the game open, and the
//!   first time two screens that each have an arrangement are connected
//!   together, where the game opens on the one used last. The same the
//!   other way: when the window's screen goes while the game runs, the
//!   system brings the window to another, and nothing is kept there until
//!   the player moves, resizes or changes it (but under X11, where the
//!   running game sees no such change until winit reads the list again:
//!   below). A move or a resize then replaces that screen's own
//!   arrangement, and a change of state alone keeps it.
//! - **A place, on Linux.** The desktop places every window there. Under
//!   X11 the game asks for the centre of the primary screen, as a first run
//!   does, and a window manager may put the window elsewhere all the same:
//!   xfwm4 put it in the top-left corner, on a first run too (seen on
//!   2026-12-05). Under Wayland a program cannot ask for a place at all.
//! - **A fullscreen the game did not ask for, under X11.** winit reports
//!   there only the fullscreen it was asked for itself, so F11 is
//!   remembered and a fullscreen entered by a window manager's own key is
//!   not: the game never learns of it (`wmctrl -b add,fullscreen` under
//!   openbox, 2026-12-05). Under Wayland, on a Mac and on Windows the
//!   system's own way in is reported and remembered like the game's.
//! - **A window the desktop sized as it opened.** A tiling desktop's tile,
//!   and the window a compositor gives on the way out of a state the game
//!   opened in, are the desktop's and are not written; nor is where the
//!   system puts the window when the list of screens changes (`track`),
//!   but under X11, where the running game sees no such change until winit
//!   reads the list again (below). A size the desktop changes later for
//!   reasons of its own is written like the player's: the game cannot tell
//!   the two apart.
//!
//! # Limits
//!
//! - A window that rests a second on a screen, in passing or in the middle
//!   of a drag, becomes that screen's arrangement, in place of the one it
//!   had, and that screen is chosen over the one the drag began on.
//! - The first screen the player uses while two are connected stays chosen
//!   over the other until they carry the window from one to the other,
//!   however much they use the other with both connected: a first run kept
//!   on a laptop's screen at a desk keeps later starts there, and the first
//!   drag to the monitor then replaces the monitor's arrangement once.
//! - Screens alike in size and scale share one arrangement. For a laptop's
//!   panel and a monitor alike, docked and undocked bring back the same
//!   window, and after an undocked use the docked start is on the first of
//!   the two from the left. Of three or more alike, with one to the left of
//!   the window's own away, the game opens on the next one to the right. A
//!   screen alike the window's own that joins and lays the window's screen
//!   out again, as a monitor made primary on Windows does in taking the
//!   desktop's corner, looks like the system carrying the window to a
//!   screen that came back: the ordinary window the player first comes to
//!   on leaving the maximise or fullscreen it rested in is not written. And
//!   a maximise or fullscreen the player enters within a second of a screen
//!   alike the window's own joining is taken as the system's entering it
//!   again: it rests as the first rest after a change in the list, which
//!   writes nothing, and the ordinary window first come to on leaving it is
//!   not written either.
//! - A screen the game has an arrangement for that the system lists and
//!   that shows nothing - a monitor switched off that stays listed, a
//!   television on another input - takes the start where it is the one
//!   chosen, and the window opens where nobody sees it. Deleting
//!   `window.json` is the way back from that as well.
//! - A changed resolution or scale makes a monitor another screen: with
//!   another arranged screen connected the game opens there, and one drag
//!   gives the changed monitor an arrangement at the size dragged.
//! - A game that is killed has what was written before, which lacks at
//!   most what the player changed in its last moments: about a second and
//!   a quarter, and about three and a quarter seconds after the key where
//!   a Mac leaves a fullscreen the game opened in (`track`). A quit is not
//!   a kill.
//! - A window dragged out of a state to another screen, with the game
//!   closed before it has rested there, opens next as before the drag. A
//!   state left within a second of its screen being unplugged stays kept
//!   for that screen.
//! - On a Mac a window left lying partly beyond its screen, across two
//!   screens or past an edge, opens shifted onto the screen that held most
//!   of it, as near to where it was left as that screen allows: wholly on
//!   it, or with its title bar at the screen's top where its frame is
//!   taller than the screen (`fit`). macOS would otherwise show it wholly
//!   on a screen of its own choosing, which on 2026-12-07 was not that one.
//!   A title bar low on the upper of two screens may be reached on neither,
//!   so the window opens centred there.
//! - Under X11 an arrangement belongs to the primary screen, so where
//!   docking does not change which screen is primary, docked and undocked
//!   share one, and a state left on a second monitor comes back on the
//!   primary one. Asking for the centre of another screen could be tried
//!   and has not been.
//! - Under X11 the game reads the screens as it starts. winit 0.30.13 keeps
//!   the list it read first until something makes it read the list again,
//!   so an output switched off, a changed resolution and another screen
//!   made primary are seen at the next start (seen under Xvfb and under
//!   sway's Xwayland, 2026-12-06; `track`). On a desktop that runs an
//!   XSETTINGS manager, one already running as the game starts, a change of
//!   its settings makes winit read the list again (read in winit's source
//!   and not tried), and whether a desktop changes them as its screens
//!   change is not seen. Until the list is read again, what the window does
//!   after such a change is taken as the player's and written to the
//!   arrangement of the screen that was primary at the start: where docking
//!   makes the monitor primary while the game runs, what the player then
//!   does to the window is written to the laptop's screen's arrangement,
//!   and where the window's screen goes, what the system then does to the
//!   window is taken as the player's too.
//! - Under Wayland the game cannot tell whether a screen leaving the list
//!   was the window's own, so it takes any that leaves to be. After that,
//!   the ordinary window the player first comes to on leaving the maximise
//!   or fullscreen the window rested in is taken as the system's and not
//!   written, even where the system left the window alone, and a state the
//!   opening still waited for is given up.
//! - Sixteen screens: a screen goes when sixteen others have been used
//!   after it.
//! - Not seen on a machine: a cable pulled from a Windows 11 machine
//!   (Microsoft says such a window is minimised until asked for; a virtual
//!   machine's display switch moved it within 0.81 s, or minimised it
//!   where Windows 11's "Minimize windows when a monitor is disconnected"
//!   was on: `track`); Windows' displays side by side but as arranged
//!   inside a virtual machine; sleep and wake with a monitor connected, and
//!   mirroring; a Mac with "Displays have separate Spaces" off; how a Mac
//!   carries a fullscreen window between screens (a zoomed one went to the
//!   laptop's screen as the monitor's cable was pulled and came back zoomed
//!   as it was put back, and un-zoomed then to the window beneath the zoom,
//!   2026-12-07); X11 with two outputs, but for two headless outputs of
//!   sway's Xwayland in a container; a monitor unplugged under X11; an X11
//!   desktop that runs an XSETTINGS manager.
//!
//! # A first run stays a first run
//!
//! With no usable document the window opens exactly as it did before any
//! of this existed: `super::place_the_opening_window` places it, and
//! [`start_remembering_after_a_first_run`] only starts the tracker once
//! that has shown the window. The tracker starts from what the first run
//! did, so a first run nobody touches writes no document.

mod fit;
mod remembered;
mod rest;
mod restore;
mod track;

use bevy::ecs::system::NonSendMarker;
use bevy::prelude::*;
use bevy::window::{Monitor, PrimaryWindow, WindowCloseRequested};

use self::remembered::ScreenMark;
use self::restore::{RememberedOpening, open_the_remembered_window};
use self::track::{Asked, Opened, remember_the_window, remember_the_window_as_it_closes};
use super::{
    Opening, WindowOpening, opening_on, place_the_opening_window, switch_fullscreen_on_its_keys,
};
use crate::platform::{HostWindow, window_memory_host, window_state_storage};

pub(crate) use self::track::WindowMemory;

/// Reads the window's remembered state from this host's storage into
/// `app`, as a [`WindowMemory`], before the window is made. Answers why a
/// document that was there could not be used, for the log.
pub(crate) fn load(app: &mut App) -> Option<String> {
    let (memory, warning) = WindowMemory::load(window_memory_host(), window_state_storage());
    app.insert_resource(memory);
    warning
}

/// The size of the arrangement used last, in logical pixels, where `app`
/// holds a remembered window: the size the window is made at, before the
/// game knows which arrangement opens.
pub(crate) fn saved_size(app: &App) -> Option<UVec2> {
    let saved = app.world().get_resource::<WindowMemory>()?.saved()?;
    Some(saved.last_arrangement()?.size)
}

/// Adds the systems that remember the window, where `app` holds a
/// [`WindowMemory`], and answers whether the opening of a remembered window
/// takes the place of a first run's. Without a memory, as in a test of the
/// first run, it adds nothing.
pub(crate) fn add_systems(app: &mut App) -> bool {
    let Some(memory) = app.world().get_resource::<WindowMemory>() else {
        return false;
    };
    let restores = memory.saved().is_some();
    let still_opening = |opening: Res<WindowOpening>| *opening != WindowOpening::Shown;
    app.add_message::<WindowCloseRequested>();
    if restores {
        app.init_resource::<RememberedOpening>().add_systems(
            PreUpdate,
            open_the_remembered_window
                .run_if(still_opening)
                .after(switch_fullscreen_on_its_keys),
        );
    } else {
        app.add_systems(
            PreUpdate,
            start_remembering_after_a_first_run
                .run_if(|memory: Res<WindowMemory>| !memory.has_opened())
                .after(place_the_opening_window),
        );
    }
    app.add_systems(
        PreUpdate,
        (remember_the_window, remember_the_window_as_it_closes)
            .chain()
            .after(open_the_remembered_window)
            .after(start_remembering_after_a_first_run),
    );
    restores
}

/// Whether `monitor` is within the bounds of what is kept of a screen, as
/// every screen a reading lists is judged (`fit::within_bounds`): the
/// first run's opening counts no other monitor, so that it judges its
/// maximise from the same list as [`a_first_run_maximises`].
pub(crate) fn within_bounds(monitor: &Monitor) -> bool {
    let pixels = UVec2::new(monitor.physical_width, monitor.physical_height);
    ScreenMark::of(pixels, monitor.scale_factor).within_bounds()
}

/// Whether a first run maximises its window on the screens `reading`
/// lists, by the first run's own rule ([`opening_on`]).
fn a_first_run_maximises(reading: &HostWindow) -> bool {
    let logical =
        |screen: &crate::platform::HostScreen| screen.pixels.as_vec2() / screen.scale as f32;
    let listed: Vec<Vec2> = reading.screens.iter().map(logical).collect();
    let primary = reading
        .primary
        .and_then(|index| reading.screens.get(index))
        .map(logical);
    opening_on(primary, &listed) == Some(Opening::Maximised)
}

/// Starts the tracker once a first run's opening has shown the window. A
/// first run that maximises its window asked for that itself, so the
/// maximised state is the opening's own whether it has arrived yet or
/// not. winit's windows live on the main thread, so this runs there.
fn start_remembering_after_a_first_run(
    opening: Res<WindowOpening>,
    mut memory: ResMut<WindowMemory>,
    windows: Query<Entity, With<PrimaryWindow>>,
    time: Res<Time<Real>>,
    _main_thread: NonSendMarker,
) {
    if *opening != WindowOpening::Shown {
        return;
    }
    let reading = windows.single().ok().and_then(|entity| memory.read(entity));
    let maximised = if reading.as_ref().is_some_and(a_first_run_maximises) {
        Asked::Awaited
    } else {
        Asked::No
    };
    let opened = Opened {
        maximised,
        ..default()
    };
    memory.arm(time.elapsed(), opened, reading.as_ref());
}

/// An app with the game's window plugin and a window memory, for tests
/// here and in the modules below.
#[cfg(test)]
pub(crate) mod testing {
    use bevy::window::PrimaryWindow;

    use super::track::testing::Kept;
    use super::*;
    use crate::app::window::{GameWindowPlugin, opening_window};
    use crate::platform::{WindowMemoryHost, window_platform_config};

    /// An app as the game builds its window's part: a memory for `host`
    /// read from `kept`, the window plugin, and the primary window made as
    /// the game makes it.
    pub(crate) fn memory_app(host: WindowMemoryHost, kept: &Kept) -> App {
        let platform = window_platform_config();
        let mut app = App::new();
        let (memory, _) = WindowMemory::load(host, Box::new(kept.clone()));
        app.init_resource::<Time<Real>>()
            .init_resource::<ButtonInput<KeyCode>>()
            .insert_resource(memory)
            .add_plugins(GameWindowPlugin::new(&platform));
        let window = opening_window(&app, &platform);
        app.world_mut().spawn((window, PrimaryWindow));
        app
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::window::{Monitor, MonitorSelection, PrimaryMonitor, WindowPosition};

    use super::testing::memory_app;
    use super::track::testing::*;
    use super::*;
    use crate::app::window::primary_window;
    use crate::platform::{DesktopUnit, HostScreen, StateReturn, window_platform_config};

    fn window(app: &mut App) -> Mut<'_, Window> {
        let world = app.world_mut();
        let mut windows = world.query_filtered::<&mut Window, With<PrimaryWindow>>();
        windows.single_mut(world).unwrap()
    }

    fn monitor(app: &mut App, size: UVec2) {
        app.world_mut().spawn((
            Monitor {
                name: None,
                physical_width: size.x,
                physical_height: size.y,
                physical_position: IVec2::ZERO,
                refresh_rate_millihertz: None,
                scale_factor: 1.0,
                video_modes: Vec::new(),
            },
            PrimaryMonitor,
        ));
    }

    fn run_for(app: &mut App, quarters: u32) {
        for _ in 0..quarters {
            app.world_mut()
                .resource_mut::<Time<Real>>()
                .advance_by(Duration::from_millis(250));
            app.update();
        }
    }

    /// With a memory and no document, the window is made and opened as
    /// with no memory at all - the same window, centred and shown on the
    /// first frame by the first run's own system - and a run nobody
    /// touches writes nothing. The control is the same run with the
    /// window then moved.
    #[test]
    fn with_no_document_the_window_opens_as_a_first_run_and_writes_nothing() {
        let kept = Kept::default();
        let host = host(Some(DesktopUnit::Pixels), StateReturn::BeforeShown);
        system_shows(Some(window_at((30, 30), (1040, 900))));
        let mut app = memory_app(host, &kept);
        monitor(&mut app, UVec2::new(2560, 1440));
        let made = window(&mut app).clone();
        let first_run = primary_window(&window_platform_config());
        assert_eq!(made.resolution, first_run.resolution);
        assert_eq!(made.visible, first_run.visible);
        assert_eq!(made.position, first_run.position);
        assert!(app.world().get_resource::<RememberedOpening>().is_none());

        app.update();
        let opened = window(&mut app);
        assert!(opened.visible);
        assert_eq!(
            opened.position,
            WindowPosition::Centered(MonitorSelection::Primary)
        );
        assert!(app.world().resource::<WindowMemory>().is_armed());
        system_changes(|shown| shown.place = Some(IVec2::new(760, 270)));
        run_for(&mut app, 240);
        assert!(kept.saves.lock().unwrap().is_empty());

        system_changes(|shown| shown.place = Some(IVec2::new(900, 300)));
        run_for(&mut app, 8);
        assert_eq!(kept.saved().len(), 1);
        assert_eq!(kept.saved()[0].place, Some(IVec2::new(900, 300)));
        assert_eq!(kept.saved()[0].size, UVec2::new(1040, 900));
    }

    /// A first run on a screen with no room maximises its window, and that
    /// is the first run's own doing whenever it arrives: nothing is
    /// written, not even when the maximised state comes after the window
    /// was shown without it.
    #[test]
    fn a_first_runs_own_maximise_is_not_written() {
        let small = HostScreen {
            origin: IVec2::ZERO,
            pixels: UVec2::new(1366, 768),
            scale: 1.0,
        };
        let on_the_small_screen = HostWindow {
            screen: Some(small),
            screens: vec![small],
            ..window_at((30, 30), (1040, 900))
        };
        assert!(a_first_run_maximises(&on_the_small_screen));
        assert!(!a_first_run_maximises(&window_at((30, 30), (1040, 900))));

        let kept = Kept::default();
        let host = host(None, StateReturn::AsShown);
        system_shows(Some(on_the_small_screen));
        let mut app = memory_app(host, &kept);
        monitor(&mut app, UVec2::new(1366, 768));
        app.update();
        assert_eq!(
            window(&mut app).internal.take_maximize_request(),
            Some(true)
        );
        // No maximised size comes: after the first run's wait the window
        // is shown as it is, and asked again.
        run_for(&mut app, 3);
        assert!(window(&mut app).visible);
        assert!(app.world().resource::<WindowMemory>().is_armed());
        run_for(&mut app, 8);
        // Now it arrives.
        system_changes(|shown| {
            shown.maximised = true;
            shown.pixels = UVec2::new(1366, 700);
        });
        run_for(&mut app, 40);
        assert!(kept.saves.lock().unwrap().is_empty());
    }

    /// A monitor outside the bounds of what is kept of a screen, here one
    /// of 0 by 0 pixels listed as the primary monitor, is counted neither
    /// by the first run's opening nor by the memory, which leaves such a
    /// screen out of every reading. With a monitor of room beside it, the
    /// window is shown at once where the platform puts it, and the memory
    /// agrees that the first run maximised nothing. Counted, the monitor of
    /// no size would have had no room, and the window would have been
    /// maximised by an opening the memory did not take for a first run's.
    /// So too where it is the only monitor listed and none is primary.
    #[test]
    fn a_first_run_counts_no_monitor_outside_the_bounds() {
        let nothing = HostScreen {
            origin: IVec2::new(5000, 5000),
            pixels: UVec2::ZERO,
            scale: 1.0,
        };
        let reading = HostWindow {
            screens: vec![nothing, one_screen()],
            primary: Some(0),
            ..window_at((30, 30), (1040, 900))
        };
        assert!(a_first_run_maximises(&reading), "counted");
        assert!(!a_first_run_maximises(&fit::within_bounds(reading.clone())));

        let kept = Kept::default();
        let host = host(Some(DesktopUnit::Pixels), StateReturn::BeforeShown);
        system_shows(Some(reading));
        let mut app = memory_app(host, &kept);
        let listed = |pixels: UVec2| Monitor {
            name: None,
            physical_width: pixels.x,
            physical_height: pixels.y,
            physical_position: IVec2::ZERO,
            refresh_rate_millihertz: None,
            scale_factor: 1.0,
            video_modes: Vec::new(),
        };
        app.world_mut().spawn((listed(UVec2::ZERO), PrimaryMonitor));
        app.world_mut().spawn(listed(UVec2::new(2560, 1440)));
        app.update();
        let mut opened = window(&mut app);
        assert!(opened.visible);
        assert_eq!(opened.position, WindowPosition::Automatic);
        assert_eq!(opened.internal.take_maximize_request(), None);
        assert!(app.world().resource::<WindowMemory>().is_armed());
        run_for(&mut app, 12);
        assert!(kept.saves.lock().unwrap().is_empty());

        // No primary monitor, and none listed but the one of no size: no
        // monitor counted, so the window is shown at once and not
        // maximised, as with none listed at all.
        let alone = HostWindow {
            screens: vec![nothing],
            primary: None,
            ..window_at((30, 30), (1040, 900))
        };
        assert!(a_first_run_maximises(&alone), "counted");
        assert!(!a_first_run_maximises(&fit::within_bounds(alone.clone())));
        let kept = Kept::default();
        system_shows(Some(alone));
        let mut app = memory_app(host, &kept);
        app.world_mut().spawn(listed(UVec2::ZERO));
        app.update();
        let mut opened = window(&mut app);
        assert!(opened.visible);
        assert_eq!(opened.internal.take_maximize_request(), None);
    }

    /// A close request reads the window a last time and waits for the
    /// write; nothing is read after it.
    #[test]
    fn a_close_request_takes_the_last_reading() {
        let kept = Kept::default();
        let host = host(Some(DesktopUnit::Pixels), StateReturn::BeforeShown);
        system_shows(Some(window_at((760, 270), (1040, 900))));
        let mut app = memory_app(host, &kept);
        monitor(&mut app, UVec2::new(2560, 1440));
        run_for(&mut app, 12);
        assert!(kept.saves.lock().unwrap().is_empty());

        system_changes(|shown| shown.pixels = UVec2::new(1400, 1000));
        let entity = {
            let world = app.world_mut();
            let mut windows = world.query_filtered::<Entity, With<PrimaryWindow>>();
            windows.single(world).unwrap()
        };
        app.world_mut()
            .write_message(WindowCloseRequested { window: entity });
        app.update();
        assert_eq!(kept.saved().len(), 1);
        assert_eq!(kept.saved()[0].size, UVec2::new(1400, 1000));
        assert_eq!(kept.flushes.lock().unwrap().len(), 1);

        // The frames between the request and the exit read nothing more.
        system_changes(|shown| shown.pixels = UVec2::new(1100, 700));
        run_for(&mut app, 12);
        assert_eq!(kept.saved().len(), 1);
        assert!(!app.world().resource::<WindowMemory>().is_armed());
    }

    /// A write that failed is taken for the log by a frame that reads the
    /// window, once a run, and by the frame the window's close is asked
    /// in: the tracker has stopped by then, and no later frame would take
    /// it.
    #[test]
    fn a_failed_write_is_taken_while_the_game_runs_and_as_its_window_closes() {
        let failed = |kept: &Kept| kept.failure.lock().unwrap().is_some();
        for as_it_closes in [false, true] {
            let kept = Kept::default();
            let host = host(Some(DesktopUnit::Pixels), StateReturn::BeforeShown);
            system_shows(Some(window_at((760, 270), (1040, 900))));
            let mut app = memory_app(host, &kept);
            monitor(&mut app, UVec2::new(2560, 1440));
            run_for(&mut app, 4);
            assert!(app.world().resource::<WindowMemory>().is_armed());

            *kept.failure.lock().unwrap() = Some("the folder is read-only".into());
            // No time has passed, so no reading of the window is due.
            app.update();
            assert!(failed(&kept), "nothing asks between readings");
            if as_it_closes {
                let entity = {
                    let world = app.world_mut();
                    let mut windows = world.query_filtered::<Entity, With<PrimaryWindow>>();
                    windows.single(world).unwrap()
                };
                app.world_mut()
                    .write_message(WindowCloseRequested { window: entity });
                app.update();
                assert!(!failed(&kept), "taken as the window closes");
            } else {
                run_for(&mut app, 1);
                assert!(!failed(&kept), "taken with a reading");
                *kept.failure.lock().unwrap() = Some("and again".into());
                run_for(&mut app, 8);
                assert!(failed(&kept), "one line a run");
            }
        }
    }
}
