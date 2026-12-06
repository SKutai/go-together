//! The window remembered from one run to the next, on a desktop.
//!
//! A desktop window opens as it was when the game last closed: at its last
//! ordinary size, on a Mac and on Windows at its last place too, and
//! maximised or fullscreen if it was. Linux gets the size and the two
//! states and no place, since there the desktop places every window. A
//! minimised window is never remembered as one, and a browser build
//! remembers nothing: this module is not part of it.
//!
//! The parts:
//!
//! - [`remembered`]: what is kept, and the document it is kept in,
//!   `window.json` beside the settings.
//! - [`fit`]: how a remembered window opens on the screens found now, as
//!   functions of numbers - on its own screen as it was, on another as a
//!   first run would open at the saved size cut to fit.
//! - [`restore`]: the opening itself, in the order each host needs.
//! - [`track`]: reading the window while the game runs, and writing the
//!   document when the player has changed something; and on a Mac, taking
//!   back a maximise the opening made for itself where the system left it.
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
//!   opened in, are the desktop's and are not written; nor is a window the
//!   system moved because a screen was unplugged (`track`). A size the
//!   desktop changes later for reasons of its own is written like the
//!   player's: the game cannot tell the two apart.
//!
//! One case the rule for a changed screen ([`fit`]) cannot catch: a screen
//! that is connected but switched off, or showing another input. The
//! system still lists it, at its size and scale, so a window remembered on
//! it opens on it, where nobody sees it. Deleting `window.json` is the way
//! back from that as well.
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
use bevy::window::{PrimaryWindow, WindowCloseRequested};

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

/// The size the window was remembered at, in logical pixels, where `app`
/// holds a remembered window: the size the window is made at.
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
