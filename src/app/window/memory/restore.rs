//! Opening a remembered window: carrying out `super::fit`'s plan, in the
//! order each host needs.
//!
//! The window is made at its saved size, ordinary and with no place, and
//! hidden where the host can hide one. [`open_the_remembered_window`] then
//! runs each frame until the window is shown and each state asked of it
//! has arrived or been given up, and starts the tracker (`super::track`)
//! from what the opening did.
//!
//! # The order
//!
//! **Where the game places its window**, a Mac and Windows. On the first
//! frame the system is read, the plan made, and the size and place asked
//! for. The window then stays hidden until the system reports it standing
//! there, or for [`PLACING_PATIENCE`]: that reading is the ordinary window
//! the tracker starts from, and it is taken before either state is entered
//! because afterwards the system no longer says where the ordinary window
//! is. Then a remembered maximise is asked for and waited for, then a
//! remembered fullscreen, and last the window is shown. Maximised comes
//! first so that the window fullscreen is left for is the maximised one.
//!
//! On a Mac a fullscreen is entered from a maximised window, whether a
//! maximise was remembered or not (`StateReturn::ShownByTheSystem`).
//! AppKit has a way of its own into fullscreen, an animation from the
//! window's frame to the screen's, and winit offers no way in without it.
//! From a maximised window that animation has nowhere to go, since the
//! maximised frame and the fullscreen one all but coincide. So where a
//! fullscreen is remembered over an ordinary window, the opening maximises
//! the hidden window for itself, enters fullscreen from there, and asks
//! for the maximise back as soon as the window is fullscreen. winit keeps
//! that request while the window is fullscreen and carries it out as
//! fullscreen is left, so the first way out of such a fullscreen ends at
//! the remembered ordinary window. It took two steps where it was tried:
//! the system's way out, to the maximised frame, in 0.53 s, and the
//! un-maximise straight after it, 0.85 to 0.93 s in all (macOS 26, one
//! screen, the Dock hidden, 2026-12-05). Every later way out is the
//! system's own half second, straight to the ordinary window. The second
//! step rests on AppKit calling a fullscreen window zoomed, so the
//! tracker is told of the borrowed maximise and takes it back itself
//! where it outlives the fullscreen (`super::track`).
//!
//! Entered from a maximised window, the fullscreen window is shown by the
//! game as soon as winit reports it. AppKit would keep the hidden window
//! off screen for half a second more, with an empty window of its own over
//! the whole screen meanwhile: in a film of the screen at 60 frames a
//! second the empty window stood for 3 to 4 frames before the game's
//! first picture, against 34 when the showing was left to the system
//! (2026-12-05). With the Dock showing, the maximised frame stops short of
//! the Dock and the fullscreen one does not; what such a start shows of
//! that difference has not been seen.
//!
//! Where the maximise does not arrive within [`MAXIMISE_PATIENCE`], the
//! fullscreen is entered from the ordinary window after all, and the wait
//! for it is also a wait for the system to put the window on screen.
//! AppKit then plays its animation from the hidden window's frame and
//! shows the window as the animation ends, about half a second later
//! where it was measured. A window the game showed as soon as winit
//! reported fullscreen stood on screen empty, at its ordinary size and
//! place, for the three frames before the animation took it; left hidden,
//! nothing is seen before the animation. Showing it then, as the last step
//! does, is what gives it the keyboard.
//!
//! On Windows a maximise asked of a hidden window is not hidden
//! throughout. winit maximises such a window with `ShowWindow(SW_MAXIMIZE)`
//! and hides it again with `ShowWindow(SW_HIDE)`, and between the two the
//! maximised window is on screen: for 28 to 43 ms in a slow virtual
//! machine, where a film of the screen had only its title bar, along the
//! top edge (2026-12-05). What a real PC shows of that moment has not been
//! seen. A first run that is maximised has it too
//! (`crate::app::window`). The window still waits hidden for the maximised
//! size afterwards, so that the frame it is shown with is drawn at that
//! size, and it is never on screen as an ordinary window. A remembered
//! fullscreen with an ordinary window beneath is entered wholly hidden.
//!
//! The place is not given as the window is made. A Mac reads a place at
//! creation as the corner of the window's inside and reports the corner of
//! its frame, so a place given back at creation would move the window by a
//! title bar's height at every start.
//!
//! **Under X11** the window is sized, centred as a first run's is and
//! shown on the first frame, and the states are asked for on the next: a
//! window manager ignores a maximise asked of a window not yet mapped, and
//! Bevy applies a maximise before it shows a window.
//!
//! **Under Wayland** a window can be neither placed nor hidden, so the
//! states are asked for on the first frame, before the window's first
//! buffer where that is still to come.
//!
//! Under both, a window remembered maximised and fullscreen is asked for
//! the two straight through winit, maximised first and fullscreen at once
//! after it (`crate::platform::WindowMemoryHost::maximised_and_fullscreen`).
//! Left to Bevy the frame's fullscreen is sent before its maximise, and a
//! desktop may take no maximise of a fullscreen window: openbox under X11
//! and labwc under Wayland both went fullscreen that way with an ordinary
//! window beneath, so that leaving fullscreen did not return to the
//! maximised one. And with the maximise alone sent ahead and the
//! fullscreen left to the frame's end, openbox showed the maximised window
//! for the three frames of a film between the two (both seen on
//! 2026-12-05).
//!
//! # Waiting
//!
//! A state counts as arrived when the system reports it: maximised by
//! winit's own answer, and not by a change of size, which a window that is
//! already the maximised size never sends; fullscreen by winit's answer and
//! a window that has come to fill its screen (`has_gone_fullscreen`), since
//! winit says fullscreen under X11 from the moment it is asked. Each wait
//! has a limit - [`MAXIMISE_PATIENCE`], [`FULLSCREEN_PATIENCE`] - and at
//! the limit the opening goes on with the window as it is. A fullscreen
//! that winit never reported is taken back out of `Window::mode` then: Bevy
//! asks winit for a mode only when it differs from the last one it asked
//! for, so a mode left there would make the next press of F11 ask for
//! nothing.
//!
//! The system runs after the fullscreen keys' systems
//! (`crate::app::window`), so that the frame's reading of the system's
//! fullscreen state has been written into `Window::mode` before a mode is
//! asked for here: on the first frame that reading says windowed, and
//! would undo a mode set before it.

use std::collections::VecDeque;
use std::time::Duration;

use bevy::ecs::system::NonSendMarker;
use bevy::prelude::*;
use bevy::window::{MonitorSelection, PrimaryWindow, WindowMode, WindowPosition};

use super::fit::{self, HostKind, OpeningPlan, Placing};
use super::track::{Asked, Opened, Ordinary, WindowMemory};
use crate::app::window::{MAXIMISE_PATIENCE, WindowOpening};
use crate::platform::{DesktopUnit, HostWindow, StateReturn};

/// How long a hidden window is waited for to stand where it was asked to
/// before the opening goes on: half a second, as [`MAXIMISE_PATIENCE`] is,
/// and for the same reasons.
pub(crate) const PLACING_PATIENCE: Duration = Duration::from_millis(500);

/// How long a window that was asked to go fullscreen is waited for before
/// the opening goes on without it: two seconds. On a Mac the way in is an
/// animation, which took under a second where it was measured
/// (`FULLSCREEN_HOLD`), and winit gives up a fullscreen that failed to
/// start after about a second.
pub(crate) const FULLSCREEN_PATIENCE: Duration = Duration::from_secs(2);

/// One step of an opening.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Step {
    /// Wait, hidden, for the window to stand as planned; `since` is when
    /// the wait began.
    Stand { since: Duration },
    /// Ask for these states, and wait for them; `asked` is when they were
    /// asked for and the size in pixels the window had then, once they
    /// have been.
    Enter {
        maximised: bool,
        fullscreen: bool,
        asked: Option<(Duration, UVec2)>,
    },
    /// Take back the maximise the opening made for itself as its way into
    /// fullscreen, and tell the tracker of it.
    Unmaximise,
    /// Show the window.
    Show,
    /// Leave the rest to the next frame.
    NextFrame,
}

/// Where the opening of a remembered window stands.
#[derive(Resource, Debug, Default)]
pub(crate) struct RememberedOpening {
    /// The plan, once the system has been read.
    plan: Option<OpeningPlan>,
    /// The unit a place is asked for in, on a host that keeps one.
    unit: Option<DesktopUnit>,
    /// When the opening first found no window to read.
    waiting_since: Option<Duration>,
    /// What is still to do.
    steps: VecDeque<Step>,
    /// What the tracker starts from.
    opened: Opened,
}

/// The place `corner`, in `unit`, as winit takes one for a window whose
/// scale is `scale` now: pixels as they are, and points multiplied by that
/// scale, which is what winit divides them by again.
fn as_winit_takes(unit: DesktopUnit, corner: IVec2, scale: f64) -> IVec2 {
    match unit {
        DesktopUnit::Pixels => corner,
        DesktopUnit::Points => (corner.as_dvec2() * scale).round().as_ivec2(),
    }
}

/// A reading's size in logical pixels.
fn logical(reading: &HostWindow) -> UVec2 {
    (reading.pixels.as_dvec2() / reading.scale)
        .round()
        .as_uvec2()
}

/// Whether `reading` shows a window that has gone fullscreen since it was
/// `from` pixels in size: the system says fullscreen, and the window covers
/// its whole screen, or has changed size and is as wide as its screen and
/// at least nine tenths as tall.
///
/// The second is for a Mac whose screen has a camera housing, which keeps
/// a fullscreen window below it: 3420 by 2146 pixels of a screen 3420 by
/// 2214, where this was measured. The change of size is asked for with it
/// because a maximised window is that large as well, and winit under X11
/// says fullscreen of one before the window manager has made it so.
fn has_gone_fullscreen(reading: &HostWindow, from: UVec2) -> bool {
    if !reading.fullscreen {
        return false;
    }
    let Some(screen) = reading.screen else {
        return true;
    };
    let as_wide = reading.pixels.x >= screen.pixels.x;
    let covers = as_wide && reading.pixels.y >= screen.pixels.y;
    let nearly = as_wide && u64::from(reading.pixels.y) * 10 >= u64::from(screen.pixels.y) * 9;
    covers || (nearly && reading.pixels != from)
}

/// Whether `reading` shows the window standing as `plan` asks: at its
/// place and its size, each within a pixel.
fn stands(reading: &HostWindow, plan: &OpeningPlan) -> bool {
    let near = |a: IVec2, b: IVec2| (a - b).abs().max_element() <= 1;
    let placed = match plan.placing {
        Placing::At(corner) => reading.place.is_some_and(|place| near(place, corner)),
        Placing::CentredOnPrimary | Placing::Left => true,
    };
    placed && near(logical(reading).as_ivec2(), plan.size.as_ivec2())
}

/// The steps that carry `plan` out on a host of `kind`, with each state
/// returned as `maximised` and `fullscreen` say. See the module docs.
fn steps_for(
    plan: &OpeningPlan,
    kind: HostKind,
    maximised: StateReturn,
    fullscreen: StateReturn,
    now: Duration,
) -> VecDeque<Step> {
    let hides = matches!(kind, HostKind::Placed(_));
    let wanted = [plan.maximised || plan.first_run_maximised, plan.fullscreen];
    // A hidden window takes a state before it is shown unless the host
    // says the state comes only as the window is shown.
    let before = [
        wanted[0] && hides && maximised != StateReturn::AsShown,
        wanted[1] && hides && fullscreen != StateReturn::AsShown,
    ];
    let after = [wanted[0] && !before[0], wanted[1] && !before[1]];
    // Where the system has its own way into fullscreen from a hidden
    // window's frame, the opening goes in from a maximised window, which
    // leaves that way nowhere to go: one it maximises for itself where
    // none is remembered, and un-maximises again beneath the fullscreen.
    let borrows = before[1] && !wanted[0] && fullscreen == StateReturn::ShownByTheSystem;
    let mut steps = VecDeque::new();
    if hides && matches!(plan.placing, Placing::At(_)) {
        steps.push_back(Step::Stand { since: now });
    }
    if before[0] || borrows {
        steps.push_back(Step::Enter {
            maximised: true,
            fullscreen: false,
            asked: None,
        });
    }
    if before[1] {
        steps.push_back(Step::Enter {
            maximised: false,
            fullscreen: true,
            asked: None,
        });
    }
    if borrows {
        steps.push_back(Step::Unmaximise);
    }
    steps.push_back(Step::Show);
    if after[0] || after[1] {
        if kind != HostKind::Unplaced {
            steps.push_back(Step::NextFrame);
        }
        steps.push_back(Step::Enter {
            maximised: after[0],
            fullscreen: after[1],
            asked: None,
        });
    }
    steps
}

/// Opens the window as it was remembered: see the module docs. winit's
/// windows live on the main thread, so this runs there.
pub(crate) fn open_the_remembered_window(
    mut opening: ResMut<RememberedOpening>,
    mut shown: ResMut<WindowOpening>,
    mut memory: ResMut<WindowMemory>,
    mut windows: Query<(Entity, &mut Window), With<PrimaryWindow>>,
    time: Res<Time<Real>>,
    _main_thread: NonSendMarker,
) {
    let Ok((entity, mut window)) = windows.single_mut() else {
        return;
    };
    let now = time.elapsed();
    let reading = memory.read(entity);
    let host = memory.host();

    if opening.plan.is_none() {
        let (Some(saved), Some(reading)) = (memory.saved(), reading.as_ref()) else {
            // No window to read yet: wait for one, and not for ever.
            let since = *opening.waiting_since.get_or_insert(now);
            if memory.saved().is_none() || now.saturating_sub(since) >= PLACING_PATIENCE {
                window.visible = true;
                *shown = WindowOpening::Shown;
                memory.arm(now, Opened::default(), reading.as_ref());
            }
            return;
        };
        let kind = HostKind::of(host.place, reading.place);
        let plan = fit::plan(&saved, kind, &reading.screens, reading.primary);
        if window.size() != plan.size.as_vec2() {
            window
                .resolution
                .set(plan.size.x as f32, plan.size.y as f32);
        }
        match (plan.placing, host.place) {
            (Placing::At(corner), Some(unit)) => {
                window.position = WindowPosition::At(as_winit_takes(unit, corner, reading.scale));
            }
            (Placing::CentredOnPrimary, _) => {
                window.position = WindowPosition::Centered(MonitorSelection::Primary);
            }
            (Placing::At(_), None) | (Placing::Left, _) => {}
        }
        opening.steps = steps_for(&plan, kind, host.maximised, host.fullscreen, now);
        opening.unit = host.place;
        // Where the window cannot be read ordinary before a state is
        // entered, the plan is all that is known of the window beneath.
        let enters_a_state = opening
            .steps
            .iter()
            .any(|step| matches!(step, Step::Enter { .. }));
        if !matches!(kind, HostKind::Placed(_)) && enters_a_state {
            opening.opened.ordinary = Some(Ordinary {
                size: plan.size,
                screen: plan.screen.filter(|_| kind == HostKind::Centred),
                place: None,
            });
            opening.opened.ordinary_unread = true;
        }
        opening.plan = Some(plan);
    }
    let Some(plan) = opening.plan else {
        return;
    };

    while let Some(step) = opening.steps.front().copied() {
        match step {
            Step::Stand { since } => {
                let standing = reading
                    .as_ref()
                    .is_some_and(|reading| stands(reading, &plan));
                if !standing && now.saturating_sub(since) < PLACING_PATIENCE {
                    // A place asked for at one scale and read back at
                    // another is asked for again at the scale the window
                    // has now.
                    if let (Placing::At(corner), Some(unit), Some(reading)) =
                        (plan.placing, opening.unit, reading.as_ref())
                    {
                        let ask = WindowPosition::At(as_winit_takes(unit, corner, reading.scale));
                        if reading.place != Some(corner) && window.position != ask {
                            window.position = ask;
                        }
                    }
                    return;
                }
                opening.opened.ordinary = reading.as_ref().map(|reading| {
                    let kept = memory.as_kept(reading);
                    Ordinary {
                        // A hidden window may stand on no screen the
                        // system will name: the plan's is the one meant.
                        screen: kept.screen.or(plan.screen),
                        ..kept
                    }
                });
            }
            Step::Enter {
                maximised,
                fullscreen,
                asked: None,
            } => {
                // Both: maximised first, which Bevy would send second,
                // and fullscreen straight after it. The mode is still
                // set, so that Bevy holds what the window is.
                if maximised && fullscreen {
                    (host.maximised_and_fullscreen)(entity);
                } else if maximised {
                    window.set_maximized(true);
                }
                if fullscreen {
                    window.mode = WindowMode::BorderlessFullscreen(MonitorSelection::Current);
                }
                let from = reading
                    .as_ref()
                    .map_or(UVec2::ZERO, |reading| reading.pixels);
                opening.steps[0] = Step::Enter {
                    maximised,
                    fullscreen,
                    asked: Some((now, from)),
                };
                return;
            }
            Step::Enter {
                maximised,
                fullscreen,
                asked: Some((asked, from)),
            } => {
                let is_fullscreen = reading.as_ref().is_some_and(|reading| reading.fullscreen);
                // Where the system shows a hidden window itself as its
                // way into fullscreen ends, that is the arrival: from an
                // ordinary window, whose frame it animates, which is where
                // the maximise asked for first did not arrive. Over one
                // the opening maximised there is nothing to animate, and
                // the game shows the window as soon as it is fullscreen.
                let shows_itself = fullscreen
                    && host.fullscreen == StateReturn::ShownByTheSystem
                    && opening.opened.maximised != Asked::Entered
                    && !window.visible;
                let entered_fullscreen = reading.as_ref().is_some_and(|reading| {
                    has_gone_fullscreen(reading, from)
                        && !(shows_itself && reading.shown == Some(false))
                });
                let entered_maximised = reading.as_ref().is_some_and(|reading| reading.maximised);
                // A fullscreen window says nothing of maximised, so one
                // asked for with it is not waited for past it.
                let arrived = (!fullscreen || entered_fullscreen)
                    && (!maximised || entered_maximised || (fullscreen && entered_fullscreen));
                let patience = if fullscreen {
                    FULLSCREEN_PATIENCE
                } else {
                    MAXIMISE_PATIENCE
                };
                if !arrived && now.saturating_sub(asked) < patience {
                    return;
                }
                if maximised {
                    opening.opened.maximised = if entered_maximised {
                        Asked::Entered
                    } else {
                        Asked::Awaited
                    };
                }
                if fullscreen {
                    opening.opened.fullscreen = if entered_fullscreen {
                        Asked::Entered
                    } else {
                        Asked::Awaited
                    };
                    if !is_fullscreen {
                        window.mode = WindowMode::Windowed;
                    }
                }
            }
            Step::Unmaximise => {
                // Beneath a fullscreen window winit keeps the request and
                // carries it out as fullscreen is left; of a window that
                // never went fullscreen it is carried out now.
                window.set_maximized(false);
                opening.opened.maximised = Asked::No;
                opening.opened.borrowed_maximise = true;
            }
            Step::Show => window.visible = true,
            Step::NextFrame => {
                opening.steps.pop_front();
                return;
            }
        }
        opening.steps.pop_front();
    }

    *shown = WindowOpening::Shown;
    memory.arm(now, opening.opened, reading.as_ref());
}

#[cfg(test)]
mod tests {
    use super::super::remembered::{RememberedWindow, ScreenMark};
    use super::super::testing::memory_app;
    use super::super::track::testing::*;
    use super::*;
    use crate::platform::WindowMemoryHost;

    const MAC: Option<DesktopUnit> = Some(DesktopUnit::Points);
    const WINDOWS: Option<DesktopUnit> = Some(DesktopUnit::Pixels);

    const SAVED: &str = r#"{"version":1,"width":1200,"height":800,"maximised":false,"fullscreen":false,"screen":{"width":2560,"height":1440,"scale":1000},"place":{"x":300,"y":200}}"#;

    fn saved_with(maximised: bool, fullscreen: bool) -> String {
        SAVED
            .replace(
                r#""maximised":false"#,
                &format!(r#""maximised":{maximised}"#),
            )
            .replace(
                r#""fullscreen":false"#,
                &format!(r#""fullscreen":{fullscreen}"#),
            )
    }

    fn window(app: &mut App) -> Mut<'_, Window> {
        let world = app.world_mut();
        let mut windows = world.query_filtered::<&mut Window, With<PrimaryWindow>>();
        windows.single_mut(world).unwrap()
    }

    fn wait(app: &mut App, by: Duration) {
        app.world_mut().resource_mut::<Time<Real>>().advance_by(by);
    }

    fn is_shown(app: &App) -> bool {
        *app.world().resource::<WindowOpening>() == WindowOpening::Shown
    }

    fn armed(app: &App) -> bool {
        app.world().resource::<WindowMemory>().is_armed()
    }

    /// What the system would show once Bevy had applied what the window
    /// asks for: its place, where it asks for one in pixels, and its size.
    fn system_follows(app: &mut App) {
        let (position, size) = {
            let window = window(app);
            (window.position, window.size())
        };
        system_changes(|shown| {
            if let WindowPosition::At(corner) = position {
                shown.place = Some(corner);
            }
            shown.pixels = (size.as_dvec2() * shown.scale).round().as_uvec2();
        });
    }

    /// On Windows a window saved on the screen it is found on opens where
    /// it was: hidden while it is placed, shown once the system reports it
    /// there, and nothing written.
    #[test]
    fn a_window_on_its_own_screen_is_placed_hidden_and_then_shown() {
        let kept = Kept::holding(SAVED);
        // The system made the window where it pleased, at the saved size.
        system_shows(Some(window_at((100, 100), (1200, 800))));
        let mut app = memory_app(host(WINDOWS, StateReturn::BeforeShown), &kept);
        assert_eq!(window(&mut app).size(), Vec2::new(1200.0, 800.0));
        assert!(!window(&mut app).visible);

        app.update();
        let asked = window(&mut app);
        assert_eq!(asked.position, WindowPosition::At(IVec2::new(300, 200)));
        assert!(!asked.visible, "hidden until it stands there");
        assert!(!is_shown(&app) && !armed(&app));

        app.update();
        assert!(!window(&mut app).visible, "the system has not moved it yet");
        system_follows(&mut app);
        app.update();
        assert!(window(&mut app).visible);
        assert!(is_shown(&app) && armed(&app));
        assert_eq!(window(&mut app).internal.take_maximize_request(), None);
        assert_eq!(window(&mut app).mode, WindowMode::Windowed);

        // Left alone for a minute, it writes nothing.
        for _ in 0..240 {
            wait(&mut app, Duration::from_millis(250));
            app.update();
        }
        assert!(kept.saves.lock().unwrap().is_empty());
    }

    /// A window the system never reports where it was asked to stand is
    /// shown all the same once [`PLACING_PATIENCE`] has passed, and not a
    /// frame before.
    #[test]
    fn a_window_that_never_reports_its_place_is_shown_after_a_wait() {
        let kept = Kept::holding(SAVED);
        system_shows(Some(window_at((100, 100), (1200, 800))));
        let mut app = memory_app(host(WINDOWS, StateReturn::BeforeShown), &kept);
        app.update();
        wait(&mut app, PLACING_PATIENCE - Duration::from_millis(1));
        app.update();
        assert!(!window(&mut app).visible);
        wait(&mut app, Duration::from_millis(1));
        app.update();
        assert!(window(&mut app).visible);
        assert!(is_shown(&app) && armed(&app));
        // Where it stands instead is the starting point, so it is not
        // written back.
        for _ in 0..40 {
            wait(&mut app, Duration::from_millis(250));
            app.update();
        }
        assert!(kept.saves.lock().unwrap().is_empty());
    }

    /// On a Mac the place is kept in points, and asked of winit multiplied
    /// by the scale the window has at that moment.
    #[test]
    fn a_macs_place_is_asked_for_at_the_windows_scale() {
        let saved = r#"{"version":1,"width":1200,"height":800,"maximised":false,"fullscreen":false,"screen":{"width":3420,"height":2214,"scale":2000},"place":{"x":215,"y":153}}"#;
        let kept = Kept::holding(saved);
        let retina = crate::platform::HostScreen {
            origin: IVec2::ZERO,
            pixels: UVec2::new(3420, 2214),
            scale: 2.0,
        };
        system_shows(Some(HostWindow {
            scale: 2.0,
            screen: Some(retina),
            screens: vec![retina],
            ..window_at((60, 60), (2400, 1600))
        }));
        let mut app = memory_app(host(MAC, StateReturn::BeforeShown), &kept);
        app.update();
        assert_eq!(
            window(&mut app).position,
            WindowPosition::At(IVec2::new(430, 306))
        );
        // The system reports the frame's corner in points.
        system_changes(|shown| shown.place = Some(IVec2::new(215, 153)));
        app.update();
        assert!(window(&mut app).visible);
    }

    /// Maximised and fullscreen are entered hidden, one after the other,
    /// each once the one before has arrived, and the window is shown last.
    #[test]
    fn remembered_states_are_entered_hidden_in_order() {
        let kept = Kept::holding(&saved_with(true, true));
        system_shows(Some(window_at((100, 100), (1200, 800))));
        let mut app = memory_app(host(WINDOWS, StateReturn::BeforeShown), &kept);
        app.update();
        system_follows(&mut app);
        app.update();
        let mut asked = window(&mut app);
        assert_eq!(asked.internal.take_maximize_request(), Some(true));
        assert_eq!(asked.mode, WindowMode::Windowed, "not fullscreen yet");
        assert!(!asked.visible);

        app.update();
        assert_eq!(window(&mut app).mode, WindowMode::Windowed, "still waiting");
        system_changes(|shown| {
            shown.maximised = true;
            shown.place = Some(IVec2::new(-8, -8));
            shown.pixels = UVec2::new(2560, 1377);
        });
        app.update();
        let mut asked = window(&mut app);
        assert_eq!(asked.internal.take_maximize_request(), None, "asked once");
        assert_eq!(
            asked.mode,
            WindowMode::BorderlessFullscreen(MonitorSelection::Current)
        );
        assert!(!asked.visible);

        // winit says fullscreen before the window covers the screen.
        system_changes(|shown| {
            shown.fullscreen = true;
            shown.maximised = false;
        });
        app.update();
        assert!(!window(&mut app).visible, "not there yet");
        system_changes(|shown| {
            shown.place = Some(IVec2::ZERO);
            shown.pixels = UVec2::new(2560, 1440);
        });
        app.update();
        assert!(window(&mut app).visible);
        assert!(is_shown(&app) && armed(&app));

        // Nothing of that is written; leaving fullscreen is.
        for _ in 0..20 {
            wait(&mut app, Duration::from_millis(250));
            app.update();
        }
        assert!(kept.saves.lock().unwrap().is_empty());
        system_changes(|shown| {
            shown.fullscreen = false;
            shown.maximised = true;
            shown.place = Some(IVec2::new(-8, -8));
            shown.pixels = UVec2::new(2560, 1377);
        });
        for _ in 0..8 {
            wait(&mut app, Duration::from_millis(250));
            app.update();
        }
        let saved = RememberedWindow::from_json(&saved_with(true, true)).unwrap();
        assert_eq!(
            kept.saved(),
            [RememberedWindow {
                fullscreen: false,
                ..saved
            }]
        );
    }

    /// On a Mac a fullscreen remembered over an ordinary window goes in
    /// from a window the opening maximises for itself: the maximise is
    /// asked for and waited for hidden, then the fullscreen, and when that
    /// has arrived the game shows the window at once and asks for the
    /// maximise back in the same frame. Nothing of it is written. Leaving
    /// the fullscreen then writes the flag alone, whether the system has
    /// un-maximised the window by then, as it did where it was tried, or
    /// has left it maximised, in which case the game asks again and still
    /// writes no maximise.
    #[test]
    fn a_macs_fullscreen_goes_in_from_a_window_the_opening_maximised_for_itself() {
        let saved = r#"{"version":1,"width":1280,"height":800,"maximised":false,"fullscreen":true,"screen":{"width":3420,"height":2214,"scale":2000},"place":{"x":215,"y":153},"state_screen":{"width":3420,"height":2214,"scale":2000,"x":0,"y":0}}"#;
        let retina = crate::platform::HostScreen {
            origin: IVec2::ZERO,
            pixels: UVec2::new(3420, 2214),
            scale: 2.0,
        };
        let hidden = HostWindow {
            scale: 2.0,
            shown: Some(false),
            screen: Some(retina),
            screens: vec![retina],
            ..window_at((215, 153), (2560, 1600))
        };
        let mac = WindowMemoryHost {
            fullscreen: StateReturn::ShownByTheSystem,
            ..host(MAC, StateReturn::BeforeShown)
        };
        let zoomed = |shown: &mut HostWindow| {
            shown.fullscreen = false;
            shown.maximised = true;
            shown.place = Some(IVec2::new(0, 33));
            shown.pixels = UVec2::new(3420, 2148);
        };
        let left = RememberedWindow {
            fullscreen: false,
            state_screen: None,
            ..RememberedWindow::from_json(saved).unwrap()
        };

        for the_system_un_maximises in [true, false] {
            let kept = Kept::holding(saved);
            system_shows(Some(hidden.clone()));
            let mut app = memory_app(mac, &kept);
            app.update();
            app.update();
            let mut asked = window(&mut app);
            assert_eq!(asked.internal.take_maximize_request(), Some(true));
            assert_eq!(asked.mode, WindowMode::Windowed, "not fullscreen yet");
            assert!(!asked.visible);

            system_changes(zoomed);
            app.update();
            let mut asked = window(&mut app);
            assert_eq!(asked.internal.take_maximize_request(), None, "asked once");
            assert_eq!(
                asked.mode,
                WindowMode::BorderlessFullscreen(MonitorSelection::Current)
            );
            assert!(!asked.visible);

            // Fullscreen, below the camera housing, and by the system's
            // word not on screen yet.
            system_changes(|shown| {
                shown.maximised = false;
                shown.fullscreen = true;
                shown.place = Some(IVec2::new(0, 34));
                shown.pixels = UVec2::new(3420, 2146);
            });
            app.update();
            let mut asked = window(&mut app);
            assert!(asked.visible, "shown by the game, at once");
            assert_eq!(
                asked.internal.take_maximize_request(),
                Some(false),
                "and the maximise asked back beneath the fullscreen"
            );
            assert!(is_shown(&app) && armed(&app));
            system_changes(|shown| shown.shown = Some(true));
            for _ in 0..20 {
                wait(&mut app, Duration::from_millis(250));
                app.update();
            }
            assert!(kept.saves.lock().unwrap().is_empty());
            assert_eq!(window(&mut app).internal.take_maximize_request(), None);

            // The player leaves fullscreen.
            if the_system_un_maximises {
                system_changes(|shown| {
                    shown.fullscreen = false;
                    shown.place = Some(IVec2::new(215, 153));
                    shown.pixels = UVec2::new(2560, 1600);
                });
            } else {
                system_changes(zoomed);
            }
            for _ in 0..6 {
                wait(&mut app, Duration::from_millis(250));
                app.update();
            }
            assert_eq!(kept.saved(), [left], "the flag alone");
            assert_eq!(
                window(&mut app).internal.take_maximize_request(),
                None,
                "nothing asked a second and a half after leaving"
            );
            for _ in 0..6 {
                wait(&mut app, Duration::from_millis(250));
                app.update();
            }
            assert_eq!(
                window(&mut app).internal.take_maximize_request(),
                (!the_system_un_maximises).then_some(false),
                "asked back by the game only where the window was left maximised"
            );
            system_changes(|shown| {
                shown.maximised = false;
                shown.place = Some(IVec2::new(215, 153));
                shown.pixels = UVec2::new(2560, 1600);
            });
            for _ in 0..12 {
                wait(&mut app, Duration::from_millis(250));
                app.update();
            }
            assert_eq!(kept.saved(), [left], "and no maximise written either way");
            assert_eq!(window(&mut app).internal.take_maximize_request(), None);
        }
    }

    /// Where the maximise the opening asks for on a Mac never arrives, the
    /// fullscreen goes in from the ordinary window, by the system's own
    /// animation. A Mac whose screen has a camera housing keeps a
    /// fullscreen window below it, so the window never covers the whole
    /// screen: the opening takes it as fullscreen all the same, and then
    /// waits for the system to put the window on screen, which it does as
    /// its animation ends, and shows nothing itself before that. The
    /// control is a host where the game shows the window: the same readings
    /// there show it as soon as it is fullscreen.
    #[test]
    fn a_macs_fullscreen_is_waited_for_until_the_system_shows_the_window() {
        let saved = r#"{"version":1,"width":1280,"height":800,"maximised":false,"fullscreen":true,"screen":{"width":3420,"height":2214,"scale":2000},"place":{"x":215,"y":153},"state_screen":{"width":3420,"height":2214,"scale":2000,"x":0,"y":0}}"#;
        let retina = crate::platform::HostScreen {
            origin: IVec2::ZERO,
            pixels: UVec2::new(3420, 2214),
            scale: 2.0,
        };
        let hidden = HostWindow {
            scale: 2.0,
            shown: Some(false),
            screen: Some(retina),
            screens: vec![retina],
            ..window_at((215, 153), (2560, 1600))
        };
        let mac = WindowMemoryHost {
            fullscreen: StateReturn::ShownByTheSystem,
            ..host(MAC, StateReturn::BeforeShown)
        };

        let kept = Kept::holding(saved);
        system_shows(Some(hidden.clone()));
        let mut app = memory_app(mac, &kept);
        app.update();
        app.update();
        let mut asked = window(&mut app);
        assert_eq!(asked.internal.take_maximize_request(), Some(true));
        assert_eq!(asked.mode, WindowMode::Windowed, "the maximise first");
        wait(&mut app, MAXIMISE_PATIENCE);
        app.update();
        assert_eq!(
            window(&mut app).mode,
            WindowMode::BorderlessFullscreen(MonitorSelection::Current),
            "and the fullscreen without it"
        );
        system_changes(|shown| shown.fullscreen = true);
        app.update();
        assert!(!window(&mut app).visible, "said, and not yet so");
        system_changes(|shown| {
            shown.place = Some(IVec2::new(0, 34));
            shown.pixels = UVec2::new(3420, 2146);
        });
        for _ in 0..30 {
            wait(&mut app, Duration::from_millis(16));
            app.update();
        }
        assert!(
            !window(&mut app).visible && !is_shown(&app) && !armed(&app),
            "fullscreen, and the system's animation still running"
        );
        system_changes(|shown| shown.shown = Some(true));
        app.update();
        let mut asked = window(&mut app);
        assert!(asked.visible);
        assert_eq!(
            asked.internal.take_maximize_request(),
            Some(false),
            "the maximise is asked back though it never came"
        );
        assert!(is_shown(&app) && armed(&app));

        // The fullscreen is the opening's own; leaving it is the player's.
        for _ in 0..20 {
            wait(&mut app, Duration::from_millis(250));
            app.update();
        }
        assert!(kept.saves.lock().unwrap().is_empty());
        system_changes(|shown| {
            shown.fullscreen = false;
            shown.place = Some(IVec2::new(215, 153));
            shown.pixels = UVec2::new(2560, 1600);
        });
        for _ in 0..8 {
            wait(&mut app, Duration::from_millis(250));
            app.update();
        }
        let saved = RememberedWindow::from_json(saved).unwrap();
        assert_eq!(
            kept.saved(),
            [RememberedWindow {
                fullscreen: false,
                state_screen: None,
                ..saved
            }]
        );

        // The control.
        system_shows(Some(hidden));
        let mut app = memory_app(host(MAC, StateReturn::BeforeShown), &kept);
        app.update();
        app.update();
        system_changes(|shown| {
            shown.fullscreen = true;
            shown.place = Some(IVec2::new(0, 34));
            shown.pixels = UVec2::new(3420, 2146);
        });
        app.update();
        assert!(window(&mut app).visible);
    }

    /// Over a window the opening maximised, a Mac's fullscreen is not left
    /// to the system to show: the game shows the window as soon as it is
    /// fullscreen, while the system still says it is not on screen. The
    /// control is the same start with the maximise never arriving, where
    /// the fullscreen is entered from the ordinary window and the system's
    /// own showing is waited for.
    #[test]
    fn a_macs_fullscreen_over_a_maximised_window_is_shown_as_soon_as_it_arrives() {
        let saved = r#"{"version":1,"width":1280,"height":800,"maximised":true,"fullscreen":true,"screen":{"width":3420,"height":2214,"scale":2000},"place":{"x":215,"y":153},"state_screen":{"width":3420,"height":2214,"scale":2000,"x":0,"y":0}}"#;
        let retina = crate::platform::HostScreen {
            origin: IVec2::ZERO,
            pixels: UVec2::new(3420, 2214),
            scale: 2.0,
        };
        let hidden = HostWindow {
            scale: 2.0,
            shown: Some(false),
            screen: Some(retina),
            screens: vec![retina],
            ..window_at((215, 153), (2560, 1600))
        };
        let mac = WindowMemoryHost {
            fullscreen: StateReturn::ShownByTheSystem,
            ..host(MAC, StateReturn::BeforeShown)
        };
        let fullscreen = |shown: &mut HostWindow| {
            shown.maximised = false;
            shown.fullscreen = true;
            shown.place = Some(IVec2::new(0, 34));
            shown.pixels = UVec2::new(3420, 2146);
        };

        for maximise_arrives in [true, false] {
            let kept = Kept::holding(saved);
            system_shows(Some(hidden.clone()));
            let mut app = memory_app(mac, &kept);
            app.update();
            app.update();
            if maximise_arrives {
                system_changes(|shown| {
                    shown.maximised = true;
                    shown.place = Some(IVec2::new(0, 33));
                    shown.pixels = UVec2::new(3420, 2084);
                });
            } else {
                wait(&mut app, MAXIMISE_PATIENCE);
            }
            app.update();
            assert_eq!(
                window(&mut app).mode,
                WindowMode::BorderlessFullscreen(MonitorSelection::Current),
                "maximise arrives: {maximise_arrives}"
            );
            assert!(!window(&mut app).visible);
            system_changes(fullscreen);
            app.update();
            assert_eq!(
                window(&mut app).visible,
                maximise_arrives,
                "shown at once over the maximised window, and by the system over an ordinary one"
            );
            assert_eq!(is_shown(&app) && armed(&app), maximise_arrives);
            system_changes(|shown| shown.shown = Some(true));
            app.update();
            assert!(window(&mut app).visible && is_shown(&app) && armed(&app));
            assert!(kept.saves.lock().unwrap().is_empty());
        }
    }

    /// A fullscreen saved on a screen that is gone is entered on the screen
    /// there is, over a window the opening centred there. Leaving it shows
    /// that window, which is the game's own and is not written over the
    /// saved one: only the flag is. So when the screen returns, the old
    /// size and place come back.
    #[test]
    fn leaving_a_fullscreen_restored_elsewhere_keeps_the_saved_window_for_its_screen() {
        let second = crate::platform::HostScreen {
            origin: IVec2::new(2560, 0),
            pixels: UVec2::new(3840, 2160),
            scale: 1.0,
        };
        let saved = r#"{"version":1,"width":1500,"height":1000,"maximised":false,"fullscreen":true,"screen":{"width":3840,"height":2160,"scale":1000},"place":{"x":3000,"y":400},"state_screen":{"width":3840,"height":2160,"scale":1000,"x":2560,"y":0}}"#;
        let kept = Kept::holding(saved);

        // One start with the second screen unplugged.
        system_shows(Some(window_at((100, 100), (1500, 1000))));
        let mut app = memory_app(host(WINDOWS, StateReturn::BeforeShown), &kept);
        app.update();
        // Centred on the screen there is: (2560 - 1500) / 2 and
        // (1440 - 1000) / 2.
        assert_eq!(
            window(&mut app).position,
            WindowPosition::At(IVec2::new(530, 220))
        );
        system_follows(&mut app);
        app.update();
        assert_eq!(
            window(&mut app).mode,
            WindowMode::BorderlessFullscreen(MonitorSelection::Current)
        );
        system_changes(|shown| {
            shown.fullscreen = true;
            shown.place = Some(IVec2::ZERO);
            shown.pixels = UVec2::new(2560, 1440);
        });
        app.update();
        app.update();
        assert!(window(&mut app).visible && armed(&app));
        for _ in 0..20 {
            wait(&mut app, Duration::from_millis(250));
            app.update();
        }
        assert!(kept.saves.lock().unwrap().is_empty());

        // The player leaves fullscreen, looks at the window for a while,
        // and quits.
        system_changes(|shown| {
            shown.fullscreen = false;
            shown.place = Some(IVec2::new(530, 220));
            shown.pixels = UVec2::new(1500, 1000);
        });
        for _ in 0..40 {
            wait(&mut app, Duration::from_millis(250));
            app.update();
        }
        drop(app);
        let before = RememberedWindow::from_json(saved).unwrap();
        assert_eq!(
            kept.saved(),
            [RememberedWindow {
                fullscreen: false,
                state_screen: None,
                ..before
            }],
            "the flag, and nothing of the window the opening made"
        );

        // The screen returns: the window opens where it was on it.
        let written = kept.saves.lock().unwrap().last().cloned().unwrap();
        system_shows(Some(HostWindow {
            screens: vec![one_screen(), second],
            ..window_at((100, 100), (1500, 1000))
        }));
        let mut app = memory_app(
            host(WINDOWS, StateReturn::BeforeShown),
            &Kept::holding(&written),
        );
        app.update();
        let back = window(&mut app);
        assert_eq!(back.position, WindowPosition::At(IVec2::new(3000, 400)));
        assert_eq!(back.size(), Vec2::new(1500.0, 1000.0));
        assert_eq!(back.mode, WindowMode::Windowed);
    }

    /// A fullscreen that never arrives is given up after
    /// [`FULLSCREEN_PATIENCE`]: the window is shown as it is, the mode goes
    /// back to windowed so that F11 can ask again, and the document keeps
    /// its flag for the next start.
    #[test]
    fn a_fullscreen_that_never_arrives_is_given_up_and_keeps_its_flag() {
        let kept = Kept::holding(&saved_with(false, true));
        system_shows(Some(window_at((100, 100), (1200, 800))));
        let mut app = memory_app(host(MAC, StateReturn::BeforeShown), &kept);
        app.update();
        system_follows(&mut app);
        app.update();
        assert_eq!(
            window(&mut app).mode,
            WindowMode::BorderlessFullscreen(MonitorSelection::Current)
        );
        wait(&mut app, FULLSCREEN_PATIENCE - Duration::from_millis(1));
        app.update();
        assert!(!window(&mut app).visible);
        wait(&mut app, Duration::from_millis(1));
        app.update();
        let shown = window(&mut app);
        assert!(shown.visible);
        assert_eq!(shown.mode, WindowMode::Windowed);
        for _ in 0..40 {
            wait(&mut app, Duration::from_millis(250));
            app.update();
        }
        assert!(kept.saves.lock().unwrap().is_empty());
    }

    /// Under X11 the window is sized, centred as a first run's is and
    /// shown on the first frame, and its states are asked for on the next,
    /// never in the frame it is shown in. Asked for together, maximised
    /// goes to the host at once, ahead of the fullscreen Bevy sends at the
    /// frame's end, since a window manager may take no maximise of a
    /// fullscreen window; asked for alone it goes through Bevy.
    #[test]
    fn under_x11_the_window_is_shown_first_and_its_states_asked_next() {
        let document = saved_with(true, true).replace(r#","place":{"x":300,"y":200}"#, "");
        let kept = Kept::holding(&document);
        system_shows(Some(window_at((0, 0), (1200, 800))));
        let mut app = memory_app(host(None, StateReturn::AsShown), &kept);
        app.update();
        let mut first = window(&mut app);
        assert!(first.visible);
        assert_eq!(
            first.position,
            WindowPosition::Centered(MonitorSelection::Primary)
        );
        assert_eq!(first.size(), Vec2::new(1200.0, 800.0));
        assert_eq!(first.internal.take_maximize_request(), None);
        assert_eq!(first.mode, WindowMode::Windowed);
        assert!(!is_shown(&app), "the states are still to come");

        assert_eq!(both_asked_at_once(), 0);

        app.update();
        let mut second = window(&mut app);
        assert_eq!(both_asked_at_once(), 1, "straight through winit");
        assert_eq!(second.internal.take_maximize_request(), None);
        assert_eq!(
            second.mode,
            WindowMode::BorderlessFullscreen(MonitorSelection::Current)
        );
        system_changes(|shown| {
            shown.fullscreen = true;
            shown.pixels = UVec2::new(2560, 1440);
        });
        app.update();
        assert!(is_shown(&app) && armed(&app));
        assert_eq!(window(&mut app).internal.take_maximize_request(), None);
        assert_eq!(both_asked_at_once(), 0, "once");

        // Maximised alone is Bevy's to ask for.
        let alone = saved_with(true, false).replace(r#","place":{"x":300,"y":200}"#, "");
        system_shows(Some(window_at((0, 0), (1200, 800))));
        let mut app = memory_app(host(None, StateReturn::AsShown), &Kept::holding(&alone));
        app.update();
        app.update();
        assert_eq!(
            window(&mut app).internal.take_maximize_request(),
            Some(true)
        );
        assert_eq!(both_asked_at_once(), 0);

        // On another primary screen the size is cut as a first run's
        // would be, and that is not written back, in the state or out of
        // it.
        let laptop = crate::platform::HostScreen {
            origin: IVec2::ZERO,
            pixels: UVec2::new(1366, 768),
            scale: 1.0,
        };
        let kept = Kept::holding(&document);
        system_shows(Some(HostWindow {
            screen: Some(laptop),
            screens: vec![laptop],
            ..window_at((0, 0), (1200, 800))
        }));
        let mut app = memory_app(host(None, StateReturn::AsShown), &kept);
        app.update();
        assert_eq!(window(&mut app).size(), Vec2::new(1200.0, 608.0));
        app.update();
        system_changes(|shown| {
            shown.fullscreen = true;
            shown.pixels = UVec2::new(1366, 768);
        });
        for _ in 0..12 {
            wait(&mut app, Duration::from_millis(250));
            app.update();
        }
        assert!(kept.saves.lock().unwrap().is_empty());
        system_changes(|shown| {
            shown.fullscreen = false;
            shown.maximised = true;
            shown.pixels = UVec2::new(1366, 700);
        });
        for _ in 0..12 {
            wait(&mut app, Duration::from_millis(250));
            app.update();
        }
        let saved = RememberedWindow::from_json(&document).unwrap();
        assert_eq!(
            kept.saved(),
            [RememberedWindow {
                fullscreen: false,
                ..saved
            }],
            "the saved size and screen, with the one flag the player changed"
        );
        assert_eq!(
            saved.screen,
            Some(ScreenMark::of(UVec2::new(2560, 1440), 1.0))
        );
        // Out of maximised too, the window stands at a size the desktop
        // chose, which the opening had no chance to read: the second flag
        // is written, and that size is not.
        system_changes(|shown| {
            shown.maximised = false;
            shown.place = Some(IVec2::new(2, 50));
            shown.pixels = UVec2::new(1362, 716);
        });
        for _ in 0..12 {
            wait(&mut app, Duration::from_millis(250));
            app.update();
        }
        assert_eq!(
            kept.saved().last(),
            Some(&RememberedWindow {
                maximised: false,
                fullscreen: false,
                ..saved
            })
        );
    }

    /// Under Wayland nothing is tested and nothing waits: the saved size
    /// and both states are asked for on the first frame.
    #[test]
    fn under_wayland_the_states_are_asked_for_on_the_first_frame() {
        let document = saved_with(true, true);
        let kept = Kept::holding(&document);
        system_shows(Some(HostWindow {
            place: None,
            minimised: None,
            ..window_at((0, 0), (1200, 800))
        }));
        let mut app = memory_app(host(None, StateReturn::AsShown), &kept);
        app.update();
        let mut first = window(&mut app);
        assert!(first.visible);
        assert_eq!(first.position, WindowPosition::Automatic);
        assert_eq!(both_asked_at_once(), 1, "straight through winit");
        assert_eq!(first.internal.take_maximize_request(), None);
        assert_eq!(
            first.mode,
            WindowMode::BorderlessFullscreen(MonitorSelection::Current)
        );
    }

    /// With no window to read, the opening waits [`PLACING_PATIENCE`] and
    /// then shows the window as it is.
    #[test]
    fn with_no_window_to_read_the_window_is_shown_after_a_wait() {
        let kept = Kept::holding(SAVED);
        system_shows(None);
        let mut app = memory_app(host(WINDOWS, StateReturn::BeforeShown), &kept);
        app.update();
        assert!(!window(&mut app).visible);
        wait(&mut app, PLACING_PATIENCE);
        app.update();
        assert!(window(&mut app).visible);
        assert!(is_shown(&app));
    }

    /// The steps for each kind of host, as a table.
    #[test]
    fn the_steps_follow_the_host() {
        let saved = RememberedWindow::from_json(&saved_with(true, true)).unwrap();
        let screens = [one_screen()];
        let now = Duration::from_secs(3);
        let enter = |maximised, fullscreen| Step::Enter {
            maximised,
            fullscreen,
            asked: None,
        };
        let steps = |kind, maximised, fullscreen| {
            let plan = fit::plan(&saved, kind, &screens, Some(0));
            Vec::from(steps_for(&plan, kind, maximised, fullscreen, now))
        };
        let placed = HostKind::Placed(DesktopUnit::Pixels);
        use StateReturn::{AsShown, BeforeShown};
        assert_eq!(
            steps(placed, BeforeShown, BeforeShown),
            [
                Step::Stand { since: now },
                enter(true, false),
                enter(false, true),
                Step::Show
            ]
        );
        assert_eq!(
            steps(placed, BeforeShown, AsShown),
            [
                Step::Stand { since: now },
                enter(true, false),
                Step::Show,
                Step::NextFrame,
                enter(false, true)
            ]
        );
        assert_eq!(
            steps(HostKind::Centred, AsShown, AsShown),
            [Step::Show, Step::NextFrame, enter(true, true)]
        );
        assert_eq!(
            steps(HostKind::Unplaced, AsShown, AsShown),
            [Step::Show, enter(true, true)]
        );

        // A fullscreen the system has its own way into goes in from a
        // maximised window: the remembered one, or one borrowed for it.
        let fullscreen_alone = RememberedWindow::from_json(&saved_with(false, true)).unwrap();
        let alone = |fullscreen| {
            let plan = fit::plan(&fullscreen_alone, placed, &screens, Some(0));
            Vec::from(steps_for(&plan, placed, BeforeShown, fullscreen, now))
        };
        assert_eq!(
            alone(StateReturn::ShownByTheSystem),
            [
                Step::Stand { since: now },
                enter(true, false),
                enter(false, true),
                Step::Unmaximise,
                Step::Show
            ]
        );
        assert_eq!(
            alone(BeforeShown),
            [Step::Stand { since: now }, enter(false, true), Step::Show],
            "the control: a host with no such way borrows nothing"
        );
        assert_eq!(
            steps(placed, BeforeShown, StateReturn::ShownByTheSystem),
            [
                Step::Stand { since: now },
                enter(true, false),
                enter(false, true),
                Step::Show
            ],
            "a remembered maximise is not taken back"
        );
    }
}
