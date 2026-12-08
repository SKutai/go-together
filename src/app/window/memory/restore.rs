//! Opening a remembered window: carrying out `super::fit`'s plan, in the
//! order each host needs.
//!
//! The window is made before the game knows which arrangement opens, so it
//! is made at the size of the arrangement used last (`super::remembered`),
//! ordinary and with no place, and hidden where the host can hide one.
//! Where the plan's size is another, because another arrangement opens or
//! the size is cut to fit its screen, the first frame asks for it: on a
//! Mac and on Windows while the window is still hidden, and under X11 as
//! the window is first shown. Under Wayland the arrangement used last is
//! the one that opens. [`open_the_remembered_window`] then runs each frame
//! until the window is shown and each state asked of it has arrived or
//! been given up, and starts the tracker (`super::track`) from what the
//! opening did.
//!
//! # The order
//!
//! **Where the game places its window**, a Mac and Windows. On the first
//! frame the system is read, the plan made, and the size and place asked
//! for. The window then stays hidden until the system reports it standing
//! there, or for [`PLACING_PATIENCE`]: that reading is the ordinary window
//! the tracker starts from, and it is taken before either state is entered
//! because afterwards the system no longer says where the ordinary window
//! is. While it waits, a size or a place that did not land is asked for
//! once more: a window moved onto a screen of another scale may have its
//! size applied at the scale it came from, which on a less dense screen
//! is a larger window than the one planned. On a Mac with a monitor of
//! half the laptop's scale, a window to be opened on the monitor came out
//! twice its size, until the size was asked for again (2026-12-05);
//! Windows rescales such a window itself as it crosses. Then a remembered
//! maximise is asked for and waited for, then a remembered fullscreen, and
//! last the window is shown. Maximised comes first so that the window
//! fullscreen is left for is the maximised one.
//!
//! Where the window is to open ordinary, it is read once more as the
//! system first reports it shown, and that reading is the ordinary window
//! the tracker starts from. A Mac moves a window as it shows it where the
//! window lies partly beyond a screen: one remembered across two screens,
//! or past a screen's bottom edge, was shown some way from where it had
//! stood hidden (2026-12-05, 2026-12-07). The plan shifts such a window
//! within its own screen before it is placed (`super::fit`), as winit
//! gives the screen: the whole of it, with the menu bar, the Dock where it
//! shows, and the camera housing of a laptop's built-in screen inside it.
//! What the shifted window does about those is macOS's, and where macOS
//! moves the shown window down below the menu bar, that move is the
//! system's and no player's.
//!
//! On a Mac a fullscreen is entered from a maximised window, whether a
//! maximise was remembered or not. The Mac's own fullscreen, the one the
//! green button and Control-Command-F use, has a way in of its own, an
//! animation from the window's frame to the screen's, and is entered only
//! through AppKit's `toggleFullScreen:`, which plays it. (winit's other
//! fullscreen on a Mac, `set_simple_fullscreen`, is not that one, and Bevy
//! asks for no other.) From a maximised window that animation has next to
//! nowhere to go where the maximised frame and the fullscreen one are as
//! close as they were on the Mac this was tried on: a point apart on the
//! laptop's screen, below its camera housing, and the same on a monitor
//! with no housing, with the Dock and the menu bar hidden. So where a
//! fullscreen is remembered over an ordinary window, the opening maximises
//! the hidden window for itself, enters fullscreen from there, and asks
//! for the maximise back as soon as the window is fullscreen. winit keeps
//! that request while the window is fullscreen and carries it out as
//! fullscreen is first left, so the first way out of such a fullscreen
//! ends at the remembered ordinary window. It took two steps where it was
//! tried: the system's way out, to the maximised frame, in 0.53 to 0.54 s,
//! and the un-maximise straight after it, 0.86 to 0.93 s in all (macOS
//! 26.6.2, the Dock hidden, 2026-12-05). Every later way out is the
//! system's own half second, straight to the ordinary window. The second
//! step rests on AppKit calling a fullscreen window zoomed, so the
//! tracker is told of the opening's maximise and takes it back itself
//! where it outlives the fullscreen (`super::track`).
//!
//! Entered from a maximised window, the fullscreen window is shown by the
//! game as soon as winit reports it. AppKit would keep the hidden window
//! off screen for half a second more, with an empty window of its own over
//! the whole screen meanwhile: in a film of the screen at 60 frames a
//! second the empty window stood for four frames before the game's first
//! picture, against 34 when the showing was left to the system
//! (2026-12-05). On the monitor that empty window was preceded by a dark
//! rectangle of the ordinary window's size at its place, for four frames
//! of a 120-a-second film, drawn by the system's transition while the
//! game's window was hidden. With the Dock showing, or the menu bar on a
//! screen with no housing, the maximised frame stops short of it and the
//! fullscreen one does not; what such a start shows of that difference has
//! not been seen.
//!
//! Where the maximise does not arrive within [`MAXIMISE_PATIENCE`], the
//! fullscreen is entered from the ordinary window after all
//! (`StateReturn::ShownByTheSystem`), and the wait for it is also a wait
//! for the system to put the window on screen. That is read from the
//! code, and is what an earlier build, which always went in that way, was
//! filmed doing: AppKit plays its animation from the hidden window's frame
//! and shows the window as the animation ends, about half a second later.
//! A window the game showed as soon as winit reported fullscreen stood on
//! screen empty, at its ordinary size and place, for the three frames
//! before the animation took it; left hidden, nothing is seen before the
//! animation. Showing it then, as the last step does, is what gives it the
//! keyboard.
//!
//! On Windows a maximise asked of a hidden window is not hidden
//! throughout. winit maximises such a window with `ShowWindow(SW_MAXIMIZE)`
//! and hides it again with `ShowWindow(SW_HIDE)`, and between the two the
//! maximised window is on screen. By the window's own visibility flag that
//! lasted 43 ms on a maximised start and 28 ms on a start both maximised
//! and fullscreen, in a slow virtual machine (2026-12-05). On the screen
//! it lasted longer: a film had the window's title bar, the only part of
//! it drawn, along the top edge in that moment and fading for some 0.15 s
//! more. What a real PC shows of that moment has not been seen. A first
//! run that is maximised has it too, for 24 to 49 ms by the same flag
//! where it was timed (`crate::app::window`). The window still waits
//! hidden for the maximised size afterwards, so that the frame it is shown
//! with is drawn at that size, and it is never on screen as an ordinary
//! window. A remembered fullscreen with an ordinary window beneath is
//! entered wholly hidden.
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
//! the limit the opening goes on with the window as it is, but for a
//! maximise it made for itself on a Mac, which it asks back first. A Mac
//! whose screen was locked refused the fullscreen so on 2026-12-05, and the
//! window was shown ordinary once the two seconds had passed, with the file
//! kept for the next start until the player changes the window; what they
//! do then is written with the states as the game holds them, and the
//! fullscreen that never came is not among them. A fullscreen
//! that winit never reported is taken back out of `Window::mode` then: Bevy
//! asks winit for a mode only when it differs from the last one it asked
//! for, so a mode left there would make the next press of F11 ask for
//! nothing.
//!
//! [`open_the_remembered_window`] runs after the fullscreen keys' systems
//! (`crate::app::window`), so that the frame's reading of what winit says
//! of fullscreen has been written into `Window::mode` before a mode is
//! asked for here: on the first frame that reading says windowed, and
//! would undo a mode set before it.
//!
//! # A document the screens cannot take
//!
//! One thing about a document can only be judged here, where the scale is
//! first known: how many pixels its window comes to. The graphics device
//! draws a window of at most so many pixels a side ([`largest_side`]), and
//! Bevy ends the game when a window's first picture is asked for at more.
//! The document's own bounds hold its size in logical pixels, so one made
//! by hand near those bounds, opened on a screen of scale 3, passes them
//! and comes to half as many pixels again as such a device draws. So where
//! the plan chose a screen and its window is past the device's limit at
//! that screen's own scale, the document is given up as one the game
//! cannot use: a line in the log, and from there the start is a first
//! run's. A hand-made document of 8192 by 8192 under Xvfb at a scale of 3
//! ended the game at every start before this was here (2026-12-05).
//!
//! A window the game wrote gets past the limit only at the scale it is made
//! at, which it is drawn at until it stands on its screen: the plan cuts a
//! window larger than the screen it opens on, but a monitor's own window of
//! 7680 pixels across, made on a laptop's screen at 300%, would be 23,040
//! until it stood on the monitor. So the window is also judged at the scale
//! it is made at, where that is the larger ([`fit::scale_of`] gives the
//! other). Past the limit only there, the document is kept, and the start
//! is planned again with that screen, and any alike it, left out of the
//! choosing, so that the screen the same rules then give opens as they have
//! it: at a desk where the monitor is chosen over the laptop, the laptop's
//! own arrangement, at every start. It is left out of the choosing alone:
//! it is still on the desk, so the test that the window's title bar can be
//! reached still reads it ([`fit::plan_reaching`]), and a laptop's window
//! whose title bar stands on the monitor above opens as it was. Under X11
//! every plan chooses the primary screen where one is named, and the game
//! asks only for its centre, so a start planned again, having left that
//! screen out of the choosing, always asks for no place, and the window
//! manager puts the window where it will (`fit`, "The rule"). Where the
//! window planned again is past the limit as well, its screen is left out
//! of the choosing in turn, and so on until a plan is not, which is no more
//! plans than there are screens. Only where no screen is left to choose, or
//! the plan chose none to leave out - under Wayland, where the largest
//! scale listed stands for the window's own, and with no screen listed,
//! where the scale the window is made at does - does the start open as a
//! first run's, the document still kept. Either way a line in the log says
//! so, and what the player then changes is written into the file as it is,
//! every other screen's arrangement with it.
//!
//! A first run maximises on a screen of little room. Where that screen
//! has an arrangement of its own, which this start did not open, the
//! maximise is the opening's own ([`Opened::maximise_its_own`]): never
//! among the states held, so neither it nor its leaving is written, and
//! that screen's own window stays as it was. With screens listed, that
//! takes every one of them left out of the choosing, the screen the window
//! is made on among them: there a window no larger than the screen is past
//! the limit only where the screen itself has more pixels a side than the
//! device draws.

use std::collections::VecDeque;
use std::time::Duration;

use bevy::ecs::system::NonSendMarker;
use bevy::prelude::*;
use bevy::render::renderer::RenderDevice;
use bevy::window::{MonitorSelection, PrimaryWindow, WindowMode, WindowPosition};

use super::fit::{self, HostKind, OpeningPlan, Placing};
use super::remembered::{Arrangements, ScreenKind, ScreenMark};
use super::rest;
use super::track::{Asked, Opened, Ordinary, WindowMemory, not_used};
use crate::app::window::{MAXIMISE_PATIENCE, WindowOpening};
use crate::platform::{DesktopUnit, HostScreen, HostWindow, StateReturn, WINDOW_STATE_FILE_NAME};

/// How long a hidden window is waited for to stand where it was asked to
/// before the opening goes on: half a second, as [`MAXIMISE_PATIENCE`] is,
/// and for the same reasons.
pub(crate) const PLACING_PATIENCE: Duration = Duration::from_millis(500);

/// How long a window that was asked to go fullscreen is waited for before
/// the opening goes on without it: two seconds. The longest way in is a
/// Mac's from an ordinary window, the fallback in the module docs, which is
/// macOS's own animation and ended about half a second after it was asked
/// for where it was measured; the two seconds cover it with room. Nothing
/// tells the opening that a fullscreen failed: winit puts such a window
/// back as it was at once and reports nothing, so "failed" reads the same
/// as "not yet", and the whole wait passes with the window still hidden.
pub(crate) const FULLSCREEN_PATIENCE: Duration = Duration::from_secs(2);

/// The most pixels along a side a window is taken to be drawable at where
/// there is no graphics device to ask, as in a test: 16,384, which is what
/// the device answered where an oversized window was tried (Mesa's software
/// driver under Xvfb, 2026-12-05).
pub(crate) const LARGEST_SIDE_UNASKED: u32 = 16_384;

/// The most pixels along a side a window's picture can have on `device`:
/// the largest texture it makes, which is what a window's surface is held
/// to. See the module docs.
fn largest_side(device: Option<&RenderDevice>) -> u32 {
    device.map_or(LARGEST_SIDE_UNASKED, |device| {
        device.limits().max_texture_dimension_2d
    })
}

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
    /// Ask for the maximise the opening made for itself as its way into
    /// fullscreen back, and tell the tracker of it: winit carries the
    /// request out as fullscreen is first left.
    Unmaximise,
    /// Show the window.
    Show,
    /// Wait for the system to report the window shown, and take the
    /// ordinary window as it stands then; `since` is when the wait began,
    /// once it has.
    Seen { since: Option<Duration> },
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
    // leaves that way next to nowhere to go: one it maximises for itself
    // where none is remembered, and asks to have un-maximised while it is
    // fullscreen.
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
    // An ordinary window the game placed is read once more as the system
    // shows it: see the module docs.
    if hides && matches!(plan.placing, Placing::At(_)) && !wanted[0] && !wanted[1] {
        steps.push_back(Step::Seen { since: None });
    }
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

/// Whether `saved` holds an arrangement of its own for the screen known by
/// `mark`, of the kind a host of `kind` writes.
fn arranged(saved: &Arrangements, kind: HostKind, mark: ScreenMark) -> bool {
    let kind = match kind {
        HostKind::Placed(_) => ScreenKind::Placed,
        HostKind::Centred => ScreenKind::X11,
        HostKind::Unplaced => return false,
    };
    saved
        .find(kind, Some(mark))
        .is_some_and(|index| saved.screen(index).arrangement.is_some())
}

/// Whether `ordinary`, as a reading measures it, stands on another screen
/// than the one `plan` was made for.
fn off_its_screen(ordinary: Option<Ordinary>, plan: &OpeningPlan) -> bool {
    ordinary
        .and_then(|ordinary| ordinary.on)
        .is_some_and(|on| on.mark != plan.screen)
}

/// Opens the window as it was remembered: see the module docs. winit's
/// windows live on the main thread, so this runs there.
pub(crate) fn open_the_remembered_window(
    mut opening: ResMut<RememberedOpening>,
    mut shown: ResMut<WindowOpening>,
    mut memory: ResMut<WindowMemory>,
    mut windows: Query<(Entity, &mut Window), With<PrimaryWindow>>,
    time: Res<Time<Real>>,
    device: Option<Res<RenderDevice>>,
    _main_thread: NonSendMarker,
) {
    let Ok((entity, mut window)) = windows.single_mut() else {
        return;
    };
    let now = time.elapsed();
    let reading = memory.read(entity);
    let host = memory.host();

    if opening.plan.is_none() {
        let (Some(saved), Some(reading)) = (memory.saved().cloned(), reading.as_ref()) else {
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
        let mut plan = fit::plan(&saved, kind, &reading.screens, reading.primary);
        // A window of more pixels than the graphics device draws: see the
        // module docs.
        let limit = largest_side(device.as_deref());
        let past = |plan: &OpeningPlan, scale: f64| {
            let pixels = fit::pixels_at(plan, scale);
            (pixels.max_element() > limit).then_some(pixels)
        };
        // At the scale of the screen it stands on, or of the one it is
        // made on, whichever is the larger.
        let past_where_drawn = |plan: &OpeningPlan, screens: &[HostScreen]| {
            let scale =
                fit::scale_of(plan, screens).map_or(reading.scale, |its| its.max(reading.scale));
            past(plan, scale)
        };
        let first_run = || {
            fit::plan(
                &Arrangements::default(),
                kind,
                &reading.screens,
                reading.primary,
            )
        };
        if let Some(pixels) = plan.screen.and_then(|mark| past(&plan, mark.scale())) {
            warn!(
                "{}",
                not_used(&format!(
                    "its window would be {} by {} pixels on its screen, and no more than \
                     {limit} a side can be drawn",
                    pixels.x, pixels.y
                ))
            );
            memory.forget_the_document();
            plan = first_run();
        } else if let Some(pixels) = past_where_drawn(&plan, &reading.screens) {
            // Each screen planned for whose window is past the limit is left
            // out of the choosing in turn, with any alike it, until a plan
            // is not: each pass leaves out at least one screen, so there are
            // no more passes than screens listed. The title bar may still be
            // reached on every screen listed.
            let (mut screens, mut primary) = (reading.screens.clone(), reading.primary);
            let mut planned = plan;
            let mut elsewhere = None;
            while let Some(mark) = planned.screen {
                (screens, primary) = fit::leaving_out(&screens, primary, mark);
                if screens.is_empty() {
                    break;
                }
                planned = fit::plan_reaching(&saved, kind, &screens, primary, &reading.screens);
                if past_where_drawn(&planned, &screens).is_none() {
                    elsewhere = Some(planned);
                    break;
                }
            }
            let at_first = (pixels.x, pixels.y);
            if let Some(elsewhere) = elsewhere {
                warn!(
                    "The window's remembered state ({WINDOW_STATE_FILE_NAME}) for its screen \
                     would be {} by {} pixels where the window is made, and no more than \
                     {limit} a side can be drawn: the window opens on the screen the rules \
                     give with every screen where it is too large passed over, and the file \
                     is kept",
                    at_first.0, at_first.1
                );
                plan = elsewhere;
            } else {
                warn!(
                    "{}",
                    not_used(&format!(
                        "its window could be {} by {} pixels, and no more than {limit} a side \
                         can be drawn; the file is kept",
                        at_first.0, at_first.1
                    ))
                );
                plan = first_run();
                // A first run's maximise on a screen with an arrangement of
                // its own is the opening's, and never among the states held.
                opening.opened.maximise_its_own = plan.first_run_maximised
                    && plan.screen.is_some_and(|mark| arranged(&saved, kind, mark));
            }
        }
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
        opening.opened.own = plan.own;
        // Under Wayland a state the player changes alone is written over
        // the size asked for here.
        if kind == HostKind::Unplaced {
            opening.opened.asked = Some(plan.size);
        }
        // Where the window cannot be read ordinary before a state is
        // entered, the plan is all that is known of the window beneath.
        let enters_a_state = opening
            .steps
            .iter()
            .any(|step| matches!(step, Step::Enter { .. }));
        if !matches!(kind, HostKind::Placed(_)) && enters_a_state {
            opening.opened.ordinary = Some(Ordinary {
                window: rest::Window {
                    size: plan.size,
                    place: None,
                },
                on: None,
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
                    // So is a size that Bevy has since been told is another:
                    // one sent in pixels worked out at the scale of the
                    // screen the window was made on, and applied after the
                    // move had given the window its new screen's scale.
                    // Asked now, it is worked out at the scale Bevy holds
                    // now. Only where Bevy holds another size than the
                    // plan's: a size the system will not give is asked for
                    // again only when the system has answered with another.
                    let asked = (window.size() - plan.size.as_vec2()).abs().max_element() <= 1.0;
                    if !asked {
                        window
                            .resolution
                            .set(plan.size.x as f32, plan.size.y as f32);
                    }
                    return;
                }
                // The screen is found from the place and the list of
                // screens, as the tracker finds it, so a hidden window
                // that the system says stands on no screen has one here.
                opening.opened.ordinary = reading.as_ref().map(|reading| memory.as_kept(reading));
                opening.opened.off_its_screen = off_its_screen(opening.opened.ordinary, &plan);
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
                // Where the maximise asked for first did not arrive, the
                // fullscreen goes in from the ordinary window, whose frame
                // the system animates, and the system shows the hidden
                // window itself as that animation ends: that is the
                // arrival. Over a window the opening maximised, the game
                // shows the window as soon as it is fullscreen.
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
                // winit decides when: while it holds the window
                // fullscreen it keeps the request and carries it out as
                // fullscreen is left, and where it does not, the request
                // is carried out at the end of the frame.
                window.set_maximized(false);
                opening.opened.maximised = Asked::No;
                opening.opened.borrowed_maximise = true;
            }
            Step::Show => window.visible = true,
            Step::Seen { since } => {
                let hidden = reading
                    .as_ref()
                    .is_some_and(|reading| reading.shown == Some(false));
                match since {
                    // The frame the window was shown in: its reading was
                    // taken before that.
                    None if hidden => {
                        opening.steps[0] = Step::Seen { since: Some(now) };
                        return;
                    }
                    Some(since) if hidden && now.saturating_sub(since) < PLACING_PATIENCE => {
                        return;
                    }
                    _ => {}
                }
                // Where the system put the window as it showed it is the
                // opening's doing, and no move of the player's. Where the
                // system never says the window is shown, the reading at
                // the end of the wait is taken all the same.
                if let Some(reading) = reading.as_ref() {
                    opening.opened.ordinary = Some(memory.as_kept(reading));
                    opening.opened.off_its_screen = off_its_screen(opening.opened.ordinary, &plan);
                }
            }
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
    use super::super::remembered::Opens;
    use super::super::testing::memory_app;
    use super::super::track::testing::*;
    use super::*;
    use crate::app::visuals::{WINDOW_HEIGHT, WINDOW_WIDTH};
    use crate::platform::WindowMemoryHost;

    const MAC: Option<DesktopUnit> = Some(DesktopUnit::Points);
    const WINDOWS: Option<DesktopUnit> = Some(DesktopUnit::Pixels);

    const SAVED: &str = r#"{"version":1,"screens":[{"kind":"placed","width":2560,"height":1440,"scale":1000,"turn":0,"used":1,"size":[1200,800],"place":[300,200],"maximised":false,"fullscreen":false}]}"#;

    /// The same under X11, where the primary screen keeps no place.
    const SAVED_UNDER_X11: &str = r#"{"version":1,"screens":[{"kind":"x11","width":2560,"height":1440,"scale":1000,"used":1,"size":[1200,800],"maximised":false,"fullscreen":false,"on_its_screen":true}]}"#;

    fn saved_with(maximised: bool, fullscreen: bool) -> String {
        with_states(SAVED, maximised, fullscreen)
    }

    fn x11_saved_with(maximised: bool, fullscreen: bool) -> String {
        with_states(SAVED_UNDER_X11, maximised, fullscreen)
    }

    /// `document` with its one window in the states given.
    fn with_states(document: &str, maximised: bool, fullscreen: bool) -> String {
        document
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

    /// The window is made at the size of the arrangement used last, here a
    /// television's, and where the screen connected has its own, it is
    /// resized to that before it is shown: on Windows while still hidden,
    /// under X11 in the frame it is shown in. The start is a use of that
    /// screen, written once, and the television's arrangement is left as it
    /// was. The control: with that screen's own used last, nothing is
    /// written.
    #[test]
    fn a_window_made_at_another_screens_size_opens_at_its_own() {
        let placed_document = |own_used: u32| {
            format!(
                r#"{{"version":1,"screens":[{{"kind":"placed","width":2560,"height":1440,"scale":1000,"turn":0,"used":{own_used},"size":[1200,800],"place":[300,200],"maximised":false,"fullscreen":false}},{{"kind":"placed","width":3840,"height":2160,"scale":1500,"turn":0,"used":{},"size":[1600,1000],"place":[440,300],"maximised":false,"fullscreen":false}}]}}"#,
                3 - own_used
            )
        };
        let x11_document = |own_used: u32| {
            format!(
                r#"{{"version":1,"screens":[{{"kind":"x11","width":2560,"height":1440,"scale":1000,"used":{own_used},"size":[1200,800],"maximised":false,"fullscreen":false,"on_its_screen":true}},{{"kind":"x11","width":3840,"height":2160,"scale":1500,"used":{},"size":[1600,1000],"maximised":false,"fullscreen":false,"on_its_screen":true}}]}}"#,
                3 - own_used
            )
        };
        let televisions = |document: &Arrangements, kind| {
            document
                .find(kind, Some(ScreenMark::of(UVec2::new(3840, 2160), 1.5)))
                .and_then(|index| document.screen(index).arrangement)
        };
        for (kind, place) in [(ScreenKind::Placed, WINDOWS), (ScreenKind::X11, None)] {
            for own_used_last in [false, true] {
                let document = if kind == ScreenKind::Placed {
                    placed_document(if own_used_last { 2 } else { 1 })
                } else {
                    x11_document(if own_used_last { 2 } else { 1 })
                };
                let kept = Kept::holding(&document);
                let made = if own_used_last {
                    (1200, 800)
                } else {
                    (1600, 1000)
                };
                system_shows(Some(window_at((100, 100), made)));
                let mut app = memory_app(host(place, StateReturn::BeforeShown), &kept);
                let case = format!("{kind:?}, its own used last: {own_used_last}");
                assert_eq!(
                    window(&mut app).size(),
                    Vec2::new(made.0 as f32, made.1 as f32),
                    "{case}"
                );
                app.update();
                let first = window(&mut app);
                assert_eq!(first.size(), Vec2::new(1200.0, 800.0), "{case}");
                if kind == ScreenKind::Placed {
                    assert!(!first.visible, "{case}");
                    assert_eq!(
                        first.position,
                        WindowPosition::At(IVec2::new(300, 200)),
                        "{case}"
                    );
                    system_follows(&mut app);
                    app.update();
                } else {
                    assert!(first.visible, "{case}");
                    system_follows(&mut app);
                }
                assert!(window(&mut app).visible && armed(&app), "{case}");
                for _ in 0..240 {
                    wait(&mut app, Duration::from_millis(250));
                    app.update();
                }
                let saves = kept.documents();
                let before = Arrangements::from_json(&document).unwrap();
                if own_used_last {
                    assert!(saves.is_empty(), "{case}");
                } else {
                    assert_eq!(saves.len(), 1, "{case}");
                    assert_eq!(
                        kept.saved()[0].size,
                        UVec2::new(1200, 800),
                        "{case}: the start's screen used last"
                    );
                    assert_eq!(
                        televisions(&saves[0], kind),
                        televisions(&before, kind),
                        "{case}"
                    );
                }
            }
        }
    }

    /// A window the opening fitted on one screen and that is read on
    /// another is not the window fitted there: a state the player then
    /// changes alone on that screen, which has no arrangement, is written
    /// over the window's size with no place. So where the window is placed
    /// across two screens with most of it on the one to the left, which
    /// Windows shows where it is placed; and on a Mac, where the plan would
    /// shift such a window within its own screen first (`super::fit`), with
    /// a window wholly on its own screen that the system carries onto the
    /// other as it shows it.
    #[test]
    fn a_window_read_on_another_screen_than_planned_is_not_fitted_there() {
        let saved = r#"{"version":1,"screens":[{"kind":"placed","width":2560,"height":1440,"scale":1000,"turn":0,"used":1,"size":[1600,1000],"place":[-1000,100],"maximised":false,"fullscreen":false}]}"#;
        let kept = Kept::holding(saved);
        let left = crate::platform::HostScreen {
            origin: IVec2::ZERO,
            pixels: UVec2::new(1920, 1080),
            scale: 1.0,
        };
        let right = crate::platform::HostScreen {
            origin: IVec2::new(1920, 0),
            ..one_screen()
        };
        system_shows(Some(HostWindow {
            screen: Some(right),
            screens: vec![left, right],
            ..window_at((2000, 100), (1600, 1000))
        }));
        let mut app = memory_app(host(WINDOWS, StateReturn::BeforeShown), &kept);
        app.update();
        assert_eq!(
            window(&mut app).position,
            WindowPosition::At(IVec2::new(920, 100))
        );
        system_follows(&mut app);
        system_changes(|shown| shown.screen = Some(left));
        app.update();
        assert!(window(&mut app).visible && armed(&app));
        for _ in 0..8 {
            wait(&mut app, Duration::from_millis(250));
            app.update();
        }
        system_changes(|shown| {
            shown.fullscreen = true;
            shown.place = Some(IVec2::ZERO);
            shown.pixels = left.pixels;
        });
        for _ in 0..12 {
            wait(&mut app, Duration::from_millis(250));
            app.update();
        }
        assert_eq!(
            kept.saved(),
            [UsedLast {
                size: UVec2::new(1600, 1000),
                place: None,
                maximised: false,
                fullscreen: true,
                screen: Some(ScreenMark::of(left.pixels, 1.0)),
            }]
        );

        // A Mac: the window stands where it was asked to, hidden, on its
        // own screen, and is on the one to the right once it is shown.
        let kept = Kept::holding(SAVED);
        let planned = one_screen();
        let other = crate::platform::HostScreen {
            origin: IVec2::new(2560, 0),
            pixels: UVec2::new(1920, 1080),
            scale: 1.0,
        };
        system_shows(Some(HostWindow {
            shown: Some(false),
            screen: Some(planned),
            screens: vec![planned, other],
            ..window_at((100, 100), (1200, 800))
        }));
        let mut app = memory_app(host(MAC, StateReturn::BeforeShown), &kept);
        app.update();
        system_follows(&mut app);
        app.update();
        assert!(window(&mut app).visible && !armed(&app));
        system_changes(|shown| {
            shown.shown = Some(true);
            shown.screen = Some(other);
            shown.place = Some(IVec2::new(2900, 140));
        });
        app.update();
        assert!(armed(&app));
        for _ in 0..8 {
            wait(&mut app, Duration::from_millis(250));
            app.update();
        }
        system_changes(|shown| {
            shown.fullscreen = true;
            shown.place = Some(other.origin);
            shown.pixels = other.pixels;
        });
        for _ in 0..12 {
            wait(&mut app, Duration::from_millis(250));
            app.update();
        }
        assert_eq!(
            kept.saved(),
            [UsedLast {
                size: UVec2::new(1200, 800),
                place: None,
                maximised: false,
                fullscreen: true,
                screen: Some(ScreenMark::of(other.pixels, 1.0)),
            }],
            "a Mac"
        );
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
        let saved = r#"{"version":1,"screens":[{"kind":"placed","width":3420,"height":2214,"scale":2000,"turn":0,"used":1,"size":[1200,800],"place":[215,153],"maximised":false,"fullscreen":false}]}"#;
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
        let saved = UsedLast::of_json(&saved_with(true, true));
        assert_eq!(
            kept.saved(),
            [UsedLast {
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
    /// the fullscreen then writes the flag alone, once the window has come
    /// to rest after the wait for that maximise: whether the system has
    /// un-maximised the window by then, as it did where it was tried, or
    /// has left it maximised, in which case the game asks again and still
    /// writes no maximise.
    #[test]
    fn a_macs_fullscreen_goes_in_from_a_window_the_opening_maximised_for_itself() {
        let saved = r#"{"version":1,"screens":[{"kind":"placed","width":3420,"height":2214,"scale":2000,"turn":0,"used":1,"size":[1280,800],"place":[215,153],"maximised":false,"fullscreen":true}]}"#;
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
            shown.pixels = UVec2::new(3420, 2084);
        };
        let left = UsedLast {
            fullscreen: false,
            ..UsedLast::of_json(saved)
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
            assert!(
                kept.saves.lock().unwrap().is_empty(),
                "nothing read of the window within the wait"
            );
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
        let saved = r#"{"version":1,"screens":[{"kind":"placed","width":3420,"height":2214,"scale":2000,"turn":0,"used":1,"size":[1280,800],"place":[215,153],"maximised":false,"fullscreen":true}]}"#;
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
            shown.pixels = UVec2::new(3420, 2084);
        };
        let ordinary = |shown: &mut HostWindow| {
            shown.fullscreen = false;
            shown.maximised = false;
            shown.place = Some(IVec2::new(215, 153));
            shown.pixels = UVec2::new(2560, 1600);
        };
        let left = UsedLast {
            fullscreen: false,
            ..UsedLast::of_json(saved)
        };

        for left_maximised in [false, true] {
            let kept = Kept::holding(saved);
            system_shows(Some(hidden.clone()));
            let mut app = memory_app(mac, &kept);
            app.update();
            app.update();
            let mut asked = window(&mut app);
            assert_eq!(asked.internal.take_maximize_request(), Some(true));
            assert_eq!(asked.mode, WindowMode::Windowed, "the maximise first");
            wait(&mut app, MAXIMISE_PATIENCE - Duration::from_millis(1));
            app.update();
            assert_eq!(window(&mut app).mode, WindowMode::Windowed, "waited for");
            wait(&mut app, Duration::from_millis(1));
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

            // The fullscreen is the opening's own; leaving it is the
            // player's, to the ordinary window or, where the system leaves
            // one, to a maximised window that is the opening's and is
            // asked back once the wait is over.
            for _ in 0..20 {
                wait(&mut app, Duration::from_millis(250));
                app.update();
            }
            assert!(kept.saves.lock().unwrap().is_empty());
            system_changes(if left_maximised { zoomed } else { ordinary });
            for _ in 0..12 {
                wait(&mut app, Duration::from_millis(250));
                app.update();
            }
            assert!(
                kept.saves.lock().unwrap().is_empty(),
                "nothing at rest a second after the wait"
            );
            assert_eq!(
                window(&mut app).internal.take_maximize_request(),
                left_maximised.then_some(false),
                "asked back only where the window was left maximised"
            );
            system_changes(ordinary);
            for _ in 0..12 {
                wait(&mut app, Duration::from_millis(250));
                app.update();
            }
            assert_eq!(kept.saved(), [left], "and no maximise written");

            // A maximise the player makes after that is theirs.
            system_changes(zoomed);
            for _ in 0..8 {
                wait(&mut app, Duration::from_millis(250));
                app.update();
            }
            assert_eq!(window(&mut app).internal.take_maximize_request(), None);
            let last = kept.saved().last().copied().unwrap();
            assert!(last.maximised && !last.fullscreen, "{left_maximised}");
        }

        // The control.
        let kept = Kept::holding(saved);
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

    /// A Mac whose screen is locked maximises the hidden window and refuses
    /// the fullscreen, as three starts on 2026-12-05 showed. After
    /// [`FULLSCREEN_PATIENCE`] the window is shown, windowed, and its
    /// maximise asked back by the opening, the only asking: the tracker's
    /// own wait runs from the arming. Nothing is written while the zoomed
    /// window stands and goes, so the file keeps its fullscreen for the
    /// next start, and a maximise the player makes once the wait is over is
    /// written, with the states as the game holds them: the fullscreen that
    /// never came is not among them. The second leg has the maximise never
    /// arriving either: the window stays hidden to the end of the system's
    /// showing, and is then shown by the game, with nothing written. In the
    /// third the system keeps the zoom the opening asked back, and the
    /// tracker asks once more, two seconds (`TAKING_BACK`) after the arming
    /// and not before.
    #[test]
    fn a_macs_fullscreen_refused_by_a_locked_screen_keeps_the_file() {
        let saved = r#"{"version":1,"screens":[{"kind":"placed","width":3420,"height":2214,"scale":2000,"turn":0,"used":1,"size":[1280,800],"place":[215,153],"maximised":false,"fullscreen":true}]}"#;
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
            shown.maximised = true;
            shown.place = Some(IVec2::new(0, 33));
            shown.pixels = UVec2::new(3420, 2084);
        };
        let ordinary = |shown: &mut HostWindow| {
            shown.maximised = false;
            shown.place = Some(IVec2::new(215, 153));
            shown.pixels = UVec2::new(2560, 1600);
        };
        let samples = |app: &mut App, count: usize| {
            for _ in 0..count {
                wait(app, Duration::from_millis(250));
                app.update();
            }
        };

        for (maximise_arrives, zoom_kept) in [(true, false), (false, false), (true, true)] {
            let kept = Kept::holding(saved);
            system_shows(Some(hidden.clone()));
            let mut app = memory_app(mac, &kept);
            app.update();
            app.update();
            assert_eq!(
                window(&mut app).internal.take_maximize_request(),
                Some(true)
            );
            if maximise_arrives {
                system_changes(zoomed);
            } else {
                wait(&mut app, MAXIMISE_PATIENCE);
            }
            app.update();
            assert_eq!(
                window(&mut app).mode,
                WindowMode::BorderlessFullscreen(MonitorSelection::Current)
            );
            // The fullscreen never comes.
            wait(&mut app, FULLSCREEN_PATIENCE - Duration::from_millis(1));
            app.update();
            assert!(
                !window(&mut app).visible && !armed(&app),
                "{maximise_arrives}"
            );
            wait(&mut app, Duration::from_millis(1));
            app.update();
            let mut asked = window(&mut app);
            assert!(asked.visible, "{maximise_arrives}");
            assert_eq!(asked.mode, WindowMode::Windowed);
            assert_eq!(asked.internal.take_maximize_request(), Some(false));
            assert!(is_shown(&app) && armed(&app));
            system_changes(|shown| shown.shown = Some(true));
            if zoom_kept {
                // Seven samples are 1.75 s, and the eighth comes two
                // seconds after the arming.
                samples(&mut app, 7);
                assert_eq!(window(&mut app).internal.take_maximize_request(), None);
                samples(&mut app, 1);
                assert_eq!(
                    window(&mut app).internal.take_maximize_request(),
                    Some(false),
                    "the tracker's asking"
                );
            }
            if maximise_arrives {
                samples(&mut app, 1);
                system_changes(ordinary);
            }
            samples(&mut app, 12);
            assert!(kept.saves.lock().unwrap().is_empty(), "{maximise_arrives}");
            assert_eq!(
                window(&mut app).internal.take_maximize_request(),
                None,
                "the opening's asking was the only one"
            );

            system_changes(zoomed);
            samples(&mut app, 8);
            let last = kept.saved().last().copied().unwrap();
            assert!(last.maximised && !last.fullscreen, "the player's maximise");
        }
    }

    /// Over a window the opening maximised, a Mac's fullscreen is not left
    /// to the system to show: the game shows the window as soon as it is
    /// fullscreen, while the system still says it is not on screen. The
    /// control is the same start with the maximise never arriving, where
    /// the fullscreen is entered from the ordinary window and the system's
    /// own showing is waited for.
    #[test]
    fn a_macs_fullscreen_over_a_maximised_window_is_shown_as_soon_as_it_arrives() {
        let saved = r#"{"version":1,"screens":[{"kind":"placed","width":3420,"height":2214,"scale":2000,"turn":0,"used":1,"size":[1280,800],"place":[215,153],"maximised":true,"fullscreen":true}]}"#;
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

            // Left for the maximised window beneath, which is remembered:
            // nothing is asked back, and the flag alone is written.
            window(&mut app).internal.take_maximize_request();
            for _ in 0..8 {
                wait(&mut app, Duration::from_millis(250));
                app.update();
            }
            system_changes(|shown| {
                shown.fullscreen = false;
                shown.maximised = true;
                shown.place = Some(IVec2::new(0, 33));
                shown.pixels = UVec2::new(3420, 2084);
            });
            for _ in 0..16 {
                wait(&mut app, Duration::from_millis(250));
                app.update();
            }
            assert_eq!(window(&mut app).internal.take_maximize_request(), None);
            let saved = UsedLast::of_json(saved);
            assert_eq!(
                kept.saved(),
                [UsedLast {
                    fullscreen: false,
                    ..saved
                }],
                "maximise arrives: {maximise_arrives}"
            );
        }
    }

    /// A fullscreen saved on a screen that is gone is entered on the screen
    /// there is, over a window the opening centred there. Leaving it shows
    /// that window, which is the game's own, so it is written only as the
    /// window beneath the flag: that screen gets an arrangement, and the
    /// saved screen keeps its own, fullscreen and all. When that screen
    /// returns, the window opens on it, which the player chose over the
    /// first.
    #[test]
    fn leaving_a_fullscreen_restored_elsewhere_keeps_the_saved_screens_arrangement() {
        let second = crate::platform::HostScreen {
            origin: IVec2::new(2560, 0),
            pixels: UVec2::new(3840, 2160),
            scale: 1.0,
        };
        // The second screen chosen over the first.
        let saved = r#"{"version":1,"screens":[{"kind":"placed","width":3840,"height":2160,"scale":1000,"turn":0,"used":1,"size":[1500,1000],"place":[440,400],"maximised":false,"fullscreen":true},{"kind":"placed","width":2560,"height":1440,"scale":1000}],"chosen":[[0,1]]}"#;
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
        assert_eq!(
            kept.saved(),
            [UsedLast {
                size: UVec2::new(1500, 1000),
                place: Some(IVec2::new(530, 220)),
                maximised: false,
                fullscreen: false,
                screen: Some(ScreenMark::of(UVec2::new(2560, 1440), 1.0)),
            }],
            "the window the opening made there, and the flag"
        );
        let seconds = Some(ScreenMark::of(second.pixels, 1.0));
        let kept_for = |document: &Arrangements| {
            document
                .find(ScreenKind::Placed, seconds)
                .and_then(|index| document.screen(index).arrangement)
        };
        assert_eq!(
            kept_for(&kept.documents()[0]),
            kept_for(&Arrangements::from_json(saved).unwrap()),
            "the second screen's own, fullscreen and all"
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
        assert_eq!(back.mode, WindowMode::Windowed, "fullscreen once it stands");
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
        let document = x11_saved_with(true, true);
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
        let alone = x11_saved_with(true, false);
        system_shows(Some(window_at((0, 0), (1200, 800))));
        let mut app = memory_app(host(None, StateReturn::AsShown), &Kept::holding(&alone));
        app.update();
        app.update();
        assert_eq!(
            window(&mut app).internal.take_maximize_request(),
            Some(true)
        );
        assert_eq!(both_asked_at_once(), 0);

        // On another primary screen the window is lent the arrangement used
        // last, its size cut as a first run's would be. A state the player
        // changes there is written for that screen, over the cut size and
        // with no place, and the screen it was saved on keeps its own.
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
        let cut = UsedLast {
            size: UVec2::new(1200, 608),
            place: None,
            maximised: true,
            fullscreen: false,
            screen: Some(ScreenMark::of(laptop.pixels, 1.0)),
        };
        assert_eq!(
            kept.saved(),
            [cut],
            "the cut size, with the flag the player changed"
        );
        let first = Some(ScreenMark::of(UVec2::new(2560, 1440), 1.0));
        let kept_for = |document: &Arrangements| {
            document
                .find(ScreenKind::X11, first)
                .and_then(|index| document.screen(index).arrangement)
        };
        assert_eq!(
            kept_for(&kept.documents()[0]),
            kept_for(&Arrangements::from_json(&document).unwrap())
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
            Some(&UsedLast {
                maximised: false,
                ..cut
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

    /// Under Wayland the opening asks for the size of the arrangement used
    /// last, here an X11 session's in a data folder the two share, and a
    /// state the player then changes alone is written over that size, not
    /// over the Wayland arrangement's own: one the player enters, and the
    /// one the opening entered, which the player leaves.
    #[test]
    fn under_wayland_a_state_changed_alone_goes_over_the_size_asked_for() {
        let shared = r#"{"version":1,"screens":[{"kind":"x11","width":2560,"height":1440,"scale":1000,"used":2,"size":[1600,900],"maximised":false,"fullscreen":false,"on_its_screen":true},{"kind":"wayland","used":1,"size":[1200,700],"maximised":false,"fullscreen":false}]}"#;
        let waylands = |written: &Arrangements| {
            written
                .find(ScreenKind::Wayland, None)
                .and_then(|index| written.screen(index).arrangement)
                .expect("the Wayland arrangement")
        };

        // The X11 session's window was left fullscreen: the opening asks
        // for that too, and the compositor gives its own window on the way
        // out.
        let kept = Kept::holding(&shared.replace(
            r#""fullscreen":false,"on_its_screen""#,
            r#""fullscreen":true,"on_its_screen""#,
        ));
        system_shows(Some(HostWindow {
            place: None,
            minimised: None,
            primary: None,
            fullscreen: true,
            ..window_at((0, 0), (2560, 1440))
        }));
        let mut app = memory_app(host(None, StateReturn::AsShown), &kept);
        app.update();
        assert_eq!(window(&mut app).size(), Vec2::new(1600.0, 900.0));
        for _ in 0..12 {
            wait(&mut app, Duration::from_millis(250));
            app.update();
        }
        assert!(armed(&app) && kept.saves.lock().unwrap().is_empty());
        system_changes(|shown| {
            shown.fullscreen = false;
            shown.pixels = UVec2::new(640, 480);
        });
        for _ in 0..12 {
            wait(&mut app, Duration::from_millis(250));
            app.update();
        }
        let written = kept
            .documents()
            .pop()
            .expect("the opening's fullscreen left");
        let left = waylands(&written);
        assert_eq!(
            (left.size, left.maximised, left.fullscreen),
            (UVec2::new(1600, 900), false, false),
            "left"
        );

        let kept = Kept::holding(shared);
        system_shows(Some(HostWindow {
            place: None,
            minimised: None,
            primary: None,
            ..window_at((0, 0), (1600, 900))
        }));
        let mut app = memory_app(host(None, StateReturn::AsShown), &kept);
        app.update();
        assert_eq!(window(&mut app).size(), Vec2::new(1600.0, 900.0));
        for _ in 0..12 {
            wait(&mut app, Duration::from_millis(250));
            app.update();
        }
        assert!(armed(&app) && kept.saves.lock().unwrap().is_empty());
        system_changes(|shown| {
            shown.fullscreen = true;
            shown.pixels = UVec2::new(2560, 1440);
        });
        for _ in 0..12 {
            wait(&mut app, Duration::from_millis(250));
            app.update();
        }
        let written = kept.documents().pop().expect("the player's fullscreen");
        let entered = waylands(&written);
        assert_eq!(
            (entered.size, entered.fullscreen),
            (UVec2::new(1600, 900), true),
            "entered"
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
        let saved = Arrangements::from_json(&saved_with(true, true)).unwrap();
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
        let fullscreen_alone = Arrangements::from_json(&saved_with(false, true)).unwrap();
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

    /// A window that opens on a screen with no room for it is maximised as
    /// a first run there is, over the saved window cut to fit: hidden and
    /// before the showing on a host that hides its window, and after the
    /// showing under X11. Nothing is written while it stands. The player
    /// leaving the maximise writes that screen's states over the window
    /// the opening fitted, which becomes the screen's own arrangement, and
    /// the screen the window was saved on keeps its own. On a Mac with
    /// fullscreen remembered that maximise is the way in as well; being a
    /// first run's it is not asked back, and leaving the fullscreen keeps
    /// it among the states written.
    #[test]
    fn a_window_is_maximised_where_a_first_run_is_and_none_of_it_is_written() {
        let small = crate::platform::HostScreen {
            origin: IVec2::ZERO,
            pixels: UVec2::new(1366, 768),
            scale: 1.0,
        };
        let made = HostWindow {
            screen: Some(small),
            screens: vec![small],
            ..window_at((30, 30), (1200, 800))
        };
        let quiet_for = |app: &mut App, quarters: u32| {
            for _ in 0..quarters {
                wait(app, Duration::from_millis(250));
                app.update();
            }
        };

        // Windows. The screen's height less its allowance is 608, and the
        // window is centred: (1366 - 1200) / 2 and (768 - 608) / 2.
        let kept = Kept::holding(SAVED);
        system_shows(Some(made.clone()));
        let mut app = memory_app(host(WINDOWS, StateReturn::BeforeShown), &kept);
        app.update();
        let cut = window(&mut app);
        assert_eq!(cut.size(), Vec2::new(1200.0, 608.0));
        assert_eq!(cut.position, WindowPosition::At(IVec2::new(83, 80)));
        system_follows(&mut app);
        app.update();
        let mut asked = window(&mut app);
        assert_eq!(asked.internal.take_maximize_request(), Some(true));
        assert!(!asked.visible, "maximised before it is shown");
        // It has arrived when the system says so, by its own answer and
        // not by a change of size, which here comes a frame later.
        system_changes(|shown| shown.maximised = true);
        app.update();
        assert!(window(&mut app).visible && armed(&app));
        system_changes(|shown| {
            shown.place = Some(IVec2::new(-8, -8));
            shown.pixels = UVec2::new(1366, 705);
        });
        quiet_for(&mut app, 20);
        assert!(kept.saves.lock().unwrap().is_empty());
        system_changes(|shown| {
            shown.maximised = false;
            shown.place = Some(IVec2::new(83, 80));
            shown.pixels = UVec2::new(1200, 608);
        });
        quiet_for(&mut app, 20);
        let fitted = UsedLast {
            size: UVec2::new(1200, 608),
            place: Some(IVec2::new(83, 80)),
            maximised: false,
            fullscreen: false,
            screen: Some(ScreenMark::of(small.pixels, 1.0)),
        };
        assert_eq!(kept.saved(), [fitted]);
        let saved_screen = |document: &Arrangements, kind| {
            document
                .find(kind, Some(ScreenMark::of(UVec2::new(2560, 1440), 1.0)))
                .and_then(|index| document.screen(index).arrangement)
        };
        assert_eq!(
            saved_screen(&kept.documents()[0], ScreenKind::Placed),
            saved_screen(&Arrangements::from_json(SAVED).unwrap(), ScreenKind::Placed)
        );

        // X11: shown first, at the cut size, and maximised on the next
        // frame.
        let kept = Kept::holding(SAVED_UNDER_X11);
        system_shows(Some(made));
        let mut app = memory_app(host(None, StateReturn::AsShown), &kept);
        app.update();
        let mut shown = window(&mut app);
        assert!(shown.visible);
        assert_eq!(shown.size(), Vec2::new(1200.0, 608.0));
        assert_eq!(shown.internal.take_maximize_request(), None);
        app.update();
        assert_eq!(
            window(&mut app).internal.take_maximize_request(),
            Some(true)
        );
        system_changes(|shown| {
            shown.maximised = true;
            shown.pixels = UVec2::new(1366, 705);
        });
        quiet_for(&mut app, 20);
        assert!(kept.saves.lock().unwrap().is_empty());
        system_changes(|shown| {
            shown.maximised = false;
            shown.pixels = UVec2::new(1200, 608);
        });
        quiet_for(&mut app, 20);
        assert_eq!(
            kept.saved(),
            [UsedLast {
                place: None,
                ..fitted
            }]
        );
        assert_eq!(
            saved_screen(&kept.documents()[0], ScreenKind::X11),
            saved_screen(
                &Arrangements::from_json(SAVED_UNDER_X11).unwrap(),
                ScreenKind::X11
            )
        );

        // A Mac, fullscreen remembered: the same screen at a scale of 2.
        let dense = crate::platform::HostScreen {
            origin: IVec2::ZERO,
            pixels: UVec2::new(2732, 1536),
            scale: 2.0,
        };
        let mac = WindowMemoryHost {
            fullscreen: StateReturn::ShownByTheSystem,
            ..host(MAC, StateReturn::BeforeShown)
        };
        let saved = saved_with(false, true);
        let kept = Kept::holding(&saved);
        system_shows(Some(HostWindow {
            scale: 2.0,
            shown: Some(false),
            screen: Some(dense),
            screens: vec![dense],
            ..window_at((60, 60), (2400, 1600))
        }));
        let mut app = memory_app(mac, &kept);
        app.update();
        assert_eq!(window(&mut app).size(), Vec2::new(1200.0, 608.0));
        system_changes(|shown| {
            shown.place = Some(IVec2::new(83, 80));
            shown.pixels = UVec2::new(2400, 1216);
        });
        app.update();
        assert_eq!(
            window(&mut app).internal.take_maximize_request(),
            Some(true)
        );
        system_changes(|shown| {
            shown.maximised = true;
            shown.place = Some(IVec2::new(0, 25));
            shown.pixels = UVec2::new(2732, 1422);
        });
        app.update();
        assert_eq!(
            window(&mut app).mode,
            WindowMode::BorderlessFullscreen(MonitorSelection::Current)
        );
        system_changes(|shown| {
            shown.fullscreen = true;
            shown.place = Some(IVec2::ZERO);
            shown.pixels = UVec2::new(2732, 1536);
        });
        app.update();
        let mut entered = window(&mut app);
        assert!(entered.visible, "shown as soon as it is fullscreen");
        assert_eq!(
            entered.internal.take_maximize_request(),
            None,
            "a first run's maximise is not asked back"
        );
        assert!(armed(&app));
        quiet_for(&mut app, 20);
        assert!(kept.saves.lock().unwrap().is_empty());
        // Left, the window is maximised, and stays so.
        system_changes(|shown| {
            shown.fullscreen = false;
            shown.shown = Some(true);
            shown.place = Some(IVec2::new(0, 25));
            shown.pixels = UVec2::new(2732, 1422);
        });
        quiet_for(&mut app, 20);
        assert_eq!(window(&mut app).internal.take_maximize_request(), None);
        assert_eq!(
            kept.saved(),
            [UsedLast {
                maximised: true,
                screen: Some(ScreenMark::of(dense.pixels, 2.0)),
                ..fitted
            }],
            "the flag the player changed, and the first run's maximise"
        );
    }

    /// A window is made on one screen and may be placed on another of a
    /// different scale. A size sent with the place went out in pixels
    /// worked out at the first screen's scale, and where the move gives the
    /// window its new scale first, the system takes those pixels at the new
    /// one: the window is the wrong size, and Bevy, told of the new scale,
    /// holds it so. The opening asks for the plan's size again, which is
    /// then worked out at the scale Bevy holds now, and for a place that
    /// did not land, at the scale the window has now, and shows the window
    /// once it stands. Here a Mac's own screen at a scale of 2 and a
    /// monitor above it at 1, and a window saved on the monitor, taller
    /// than it.
    #[test]
    fn a_size_and_a_place_that_landed_at_another_scale_are_asked_for_again() {
        let saved = r#"{"version":1,"screens":[{"kind":"placed","width":1920,"height":1080,"scale":1000,"turn":0,"used":1,"size":[1800,1300],"place":[305,180],"maximised":false,"fullscreen":false}]}"#;
        let retina = crate::platform::HostScreen {
            origin: IVec2::ZERO,
            pixels: UVec2::new(3420, 2214),
            scale: 2.0,
        };
        let monitor = crate::platform::HostScreen {
            origin: IVec2::new(-105, -1080),
            pixels: UVec2::new(1920, 1080),
            scale: 1.0,
        };
        let kept = Kept::holding(saved);
        system_shows(Some(HostWindow {
            scale: 2.0,
            screen: Some(retina),
            screens: vec![retina, monitor],
            ..window_at((60, 60), (3600, 2600))
        }));
        let mut app = memory_app(host(MAC, StateReturn::BeforeShown), &kept);
        // Bevy makes the window at the scale of the screen it is made on.
        window(&mut app)
            .resolution
            .set_scale_factor_and_apply_to_physical_size(2.0);
        assert_eq!(window(&mut app).size(), Vec2::new(1800.0, 1300.0));

        // Cut to the monitor's height less its allowance and centred on
        // it: 60 points in from its left edge and 80 down from its top.
        app.update();
        let asked = window(&mut app);
        assert_eq!(asked.physical_size(), UVec2::new(3600, 1840));
        assert_eq!(asked.position, WindowPosition::At(IVec2::new(-90, -2000)));

        // The window is on the monitor, short of its place, and the pixels
        // meant for a scale of 2 were taken at 1.
        system_changes(|shown| {
            shown.scale = 1.0;
            shown.screen = Some(monitor);
            shown.place = Some(IVec2::new(-60, -1000));
            shown.pixels = UVec2::new(3600, 1840);
        });
        window(&mut app).resolution.set_scale_factor(1.0);
        assert_eq!(window(&mut app).size(), Vec2::new(3600.0, 1840.0));
        app.update();
        let asked = window(&mut app);
        assert!(!asked.visible, "not as planned yet");
        assert_eq!(asked.physical_size(), UVec2::new(1800, 920));
        assert_eq!(asked.position, WindowPosition::At(IVec2::new(-45, -1000)));

        system_changes(|shown| {
            shown.place = Some(IVec2::new(-45, -1000));
            shown.pixels = UVec2::new(1800, 920);
        });
        app.update();
        assert!(window(&mut app).visible);
        assert!(is_shown(&app) && armed(&app));
        // The fitting is the game's own.
        for _ in 0..40 {
            wait(&mut app, Duration::from_millis(250));
            app.update();
        }
        assert!(kept.saves.lock().unwrap().is_empty());
    }

    /// On a Mac a window that lies partly beyond its own screen is shifted
    /// within it before it is placed (`super::fit`), and the menu bar,
    /// which winit's rectangle of a screen includes, is left to macOS.
    /// Where macOS moves the shown window down below it, as it put the
    /// window it moved on 2026-12-07 below the laptop's menu bar, that move
    /// comes before the player could have made one, so the window read as
    /// the system first reports it shown is the one the tracker starts
    /// from, and nothing is written. Here the window, left with 100 of its
    /// points above the built-in screen and the rest on it, is placed at
    /// that screen's top and shown 33 points lower. The controls: the same
    /// move a frame after the window was reported shown is written, as any
    /// move is, and a window never reported shown is waited for no longer
    /// than [`PLACING_PATIENCE`].
    #[test]
    fn where_the_system_puts_the_window_as_it_shows_it_is_not_written() {
        let saved = r#"{"version":1,"screens":[{"kind":"placed","width":3420,"height":2214,"scale":2000,"turn":0,"used":1,"size":[1040,900],"place":[30,-100],"maximised":false,"fullscreen":false}]}"#;
        let retina = crate::platform::HostScreen {
            origin: IVec2::ZERO,
            pixels: UVec2::new(3420, 2214),
            scale: 2.0,
        };
        let monitor = crate::platform::HostScreen {
            origin: IVec2::new(-105, -1080),
            pixels: UVec2::new(1920, 1080),
            scale: 1.0,
        };
        // The window placed hidden and standing, and the frame that shows
        // it.
        let placed = |kept: &Kept| {
            system_shows(Some(HostWindow {
                scale: 2.0,
                screen: Some(retina),
                screens: vec![retina, monitor],
                shown: Some(false),
                ..window_at((335, 69), (2080, 1800))
            }));
            let mut app = memory_app(host(MAC, StateReturn::BeforeShown), kept);
            window(&mut app)
                .resolution
                .set_scale_factor_and_apply_to_physical_size(2.0);
            app.update();
            assert_eq!(
                window(&mut app).position,
                WindowPosition::At(IVec2::new(60, 0)),
                "shifted down within the built-in screen"
            );
            system_changes(|shown| shown.place = Some(IVec2::new(30, 0)));
            app.update();
            assert!(window(&mut app).visible, "shown, where it stood as planned");
            assert!(!is_shown(&app) && !armed(&app), "and not yet seen shown");
            app
        };
        let a_while = |app: &mut App| {
            for _ in 0..40 {
                wait(app, Duration::from_millis(250));
                app.update();
            }
        };
        let moved_down = r#""place":[30,33]"#;

        let kept = Kept::holding(saved);
        let mut app = placed(&kept);
        system_changes(|shown| {
            shown.shown = Some(true);
            shown.place = Some(IVec2::new(30, 33));
        });
        app.update();
        assert!(is_shown(&app) && armed(&app));
        a_while(&mut app);
        assert!(kept.saves.lock().unwrap().is_empty());
        // What the player does next is written, from where the system put
        // the window.
        system_changes(|shown| shown.place = Some(IVec2::new(200, 150)));
        a_while(&mut app);
        let saves = kept.saves.lock().unwrap().clone();
        assert_eq!(saves.len(), 1);
        assert!(saves[0].contains(r#""place":[200,150]"#));

        // The control: reported shown where it was placed, and moved the
        // frame after.
        let kept = Kept::holding(saved);
        let mut app = placed(&kept);
        system_changes(|shown| shown.shown = Some(true));
        app.update();
        assert!(is_shown(&app) && armed(&app));
        system_changes(|shown| shown.place = Some(IVec2::new(30, 33)));
        a_while(&mut app);
        let saves = kept.saves.lock().unwrap().clone();
        assert_eq!(saves.len(), 1);
        assert!(saves[0].contains(moved_down));

        // Never reported shown: the hidden window's reading stands, and
        // the tracker starts once the patience is spent.
        let kept = Kept::holding(saved);
        let mut app = placed(&kept);
        wait(&mut app, PLACING_PATIENCE - Duration::from_millis(1));
        app.update();
        assert!(!is_shown(&app) && !armed(&app));
        wait(&mut app, Duration::from_millis(1));
        app.update();
        assert!(is_shown(&app) && armed(&app));
        a_while(&mut app);
        assert!(kept.saves.lock().unwrap().is_empty());
    }

    /// A document can ask for more pixels than the graphics device draws:
    /// its bounds are in logical pixels, and the scale is known only once
    /// there is a window. A window that fits its screen fits the pixels
    /// the screen has, so it takes a screen of more pixels than can be
    /// drawn, here 8192 logical pixels across at a scale of 3. Such a
    /// document is given up before anything is drawn. The window opens as
    /// a first run's, the file is left as it is, and what the player then
    /// changes is written as after any first run. The control is the same
    /// window at a scale that keeps it within what can be drawn, which
    /// opens as saved.
    #[test]
    fn a_window_of_more_pixels_than_can_be_drawn_opens_as_a_first_run() {
        let document = |scale: u32| {
            let (width, height) = (8192 * scale / 1000, 4320 * scale / 1000);
            format!(
                r#"{{"version":1,"screens":[{{"kind":"placed","width":{width},"height":{height},"scale":{scale},"turn":0,"used":1,"size":[8192,4000],"place":[0,100],"maximised":false,"fullscreen":false}}]}}"#
            )
        };
        let made_at = |scale: f64| {
            let vast = crate::platform::HostScreen {
                origin: IVec2::ZERO,
                pixels: (UVec2::new(8192, 4320).as_dvec2() * scale).as_uvec2(),
                scale,
            };
            HostWindow {
                scale,
                pixels: (UVec2::new(8192, 4000).as_dvec2() * scale).as_uvec2(),
                screen: Some(vast),
                screens: vec![vast],
                ..window_at((40, 40), (0, 0))
            }
        };

        // At a scale of 3 it would be 24,576 pixels across.
        let kept = Kept::holding(&document(3000));
        system_shows(Some(made_at(3.0)));
        let mut app = memory_app(host(WINDOWS, StateReturn::BeforeShown), &kept);
        assert_eq!(window(&mut app).size(), Vec2::new(8192.0, 4000.0));
        app.update();
        let first_run = window(&mut app);
        assert_eq!(first_run.size(), Vec2::new(1040.0, 900.0));
        // Centred, in pixels: (24576 - 3120) / 2 and (12960 - 2700) / 2.
        assert_eq!(
            first_run.position,
            WindowPosition::At(IVec2::new(10728, 5130))
        );
        assert_eq!(app.world().resource::<WindowMemory>().saved(), None);
        system_follows(&mut app);
        app.update();
        assert!(window(&mut app).visible);
        assert!(is_shown(&app) && armed(&app));
        for _ in 0..40 {
            wait(&mut app, Duration::from_millis(250));
            app.update();
        }
        assert!(kept.saves.lock().unwrap().is_empty(), "the file is left");
        system_changes(|shown| shown.place = Some(IVec2::new(2400, 900)));
        for _ in 0..8 {
            wait(&mut app, Duration::from_millis(250));
            app.update();
        }
        assert_eq!(kept.saved().len(), 1);
        assert_eq!(kept.saved()[0].size, UVec2::new(1040, 900));
        assert_eq!(kept.saved()[0].place, Some(IVec2::new(2400, 900)));

        // The control: at a scale of 2 it is 16,384 across, which is drawn.
        let kept = Kept::holding(&document(2000));
        system_shows(Some(made_at(2.0)));
        let mut app = memory_app(host(WINDOWS, StateReturn::BeforeShown), &kept);
        app.update();
        let as_saved = window(&mut app);
        assert_eq!(as_saved.size(), Vec2::new(8192.0, 4000.0));
        assert_eq!(as_saved.position, WindowPosition::At(IVec2::new(0, 100)));
        assert!(app.world().resource::<WindowMemory>().saved().is_some());
    }

    /// A document the game wrote can come to more pixels than can be drawn
    /// only at the scale the window is made at: a monitor's own window of
    /// 7680 by 4000 at 100%, with the window made on a laptop's screen at
    /// 300%, would be 23,040 pixels across until it stood on the monitor.
    /// That start is planned again with the monitor left out of the
    /// choosing, and the screen that then opens by the same rules does: here
    /// the laptop's own arrangement. The document is kept. With the monitor
    /// chosen over the laptop, as a carry to the monitor leaves it, every
    /// start at that desk is such a start: the laptop's own opens each
    /// time, the player's moves there are written to it, and the monitor's
    /// arrangement and the choice stay as they were. A document past what
    /// can be drawn on its own screen, as above, is given up.
    #[test]
    fn a_document_past_what_is_drawn_only_where_the_window_is_made_opens_the_next_screen() {
        let document = r#"{"version":1,"screens":[{"kind":"placed","width":5760,"height":3240,"scale":3000,"turn":0,"used":1,"size":[1200,800],"place":[100,100],"maximised":false,"fullscreen":false},{"kind":"placed","width":7680,"height":4320,"scale":1000,"turn":0,"used":2,"size":[7680,4000],"place":[0,100],"maximised":false,"fullscreen":false}],"chosen":[[1,0]]}"#;
        let monitor = crate::platform::HostScreen {
            origin: IVec2::ZERO,
            pixels: UVec2::new(7680, 4320),
            scale: 1.0,
        };
        let laptop = crate::platform::HostScreen {
            origin: IVec2::new(7680, 0),
            pixels: UVec2::new(5760, 3240),
            scale: 3.0,
        };
        let (monitors_mark, laptops_mark) = (
            ScreenMark::of(monitor.pixels, monitor.scale),
            ScreenMark::of(laptop.pixels, laptop.scale),
        );
        let mut json = document.to_string();
        for start in 0..3 {
            let kept = Kept::holding(&json);
            system_shows(Some(HostWindow {
                place: Some(IVec2::new(7780, 100)),
                pixels: UVec2::new(3600, 2400),
                scale: 3.0,
                screen: Some(laptop),
                screens: vec![monitor, laptop],
                primary: Some(1),
                ..window_at((0, 0), (1, 1))
            }));
            let mut app = memory_app(host(WINDOWS, StateReturn::BeforeShown), &kept);
            app.update();
            // Each start opens where the player last left the window.
            let moved = 30 * start;
            let opened = window(&mut app);
            assert_eq!(
                (opened.size(), opened.position),
                (
                    Vec2::new(1200.0, 800.0),
                    WindowPosition::At(IVec2::new(7780 + moved, 100 + moved))
                ),
                "start {start}: the laptop's own"
            );
            assert!(app.world().resource::<WindowMemory>().saved().is_some());
            system_follows(&mut app);
            app.update();
            for _ in 0..8 {
                wait(&mut app, Duration::from_millis(250));
                app.update();
            }
            assert!(armed(&app));
            system_changes(|shown| {
                shown.place = shown.place.map(|place| place + IVec2::new(30, 30));
            });
            for _ in 0..12 {
                wait(&mut app, Duration::from_millis(250));
                app.update();
            }
            let written = kept.documents().pop().expect("the player's move");
            let arranged = |mark: ScreenMark| {
                written
                    .find(ScreenKind::Placed, Some(mark))
                    .and_then(|index| written.screen(index).arrangement)
            };
            let monitors = arranged(monitors_mark).expect("the monitor's arrangement");
            assert_eq!(
                (monitors.size, monitors.place),
                (UVec2::new(7680, 4000), Some(IVec2::new(0, 100))),
                "start {start}"
            );
            let laptops = arranged(laptops_mark).expect("the laptop's arrangement");
            assert_eq!(
                (laptops.size, laptops.place),
                (
                    UVec2::new(1200, 800),
                    Some(IVec2::new(130 + moved, 130 + moved))
                ),
                "start {start}"
            );
            let the_monitor = written.find(ScreenKind::Placed, Some(monitors_mark));
            assert_eq!(
                Some(written.opens(
                    ScreenKind::Placed,
                    &[monitors_mark, laptops_mark],
                    Some(laptops_mark)
                )),
                the_monitor.map(Opens::Own),
                "start {start}: the monitor still chosen"
            );
            json = written.to_json();
        }
    }

    /// A screen whose window is too large where the window is made is left
    /// out of the choosing alone: it is still on the desk, and the window's
    /// title bar may be reached on it. Here a laptop's screen at 300%, the
    /// primary one, where the window is made, has a monitor of 7680 by 4320
    /// at 100% above it, whose own window of 7680 by 4000 would be 23,040
    /// pixels across as the window is made. The laptop's own window, 1200 by
    /// 700 at (40, -100), lies mostly on the laptop, with its title bar
    /// reached only on the monitor. With the monitor chosen, and so left
    /// out, the laptop's own window opens as it does with the laptop chosen:
    /// as it was, not centred and cut. Nothing is written as it opens, and
    /// the document is kept.
    #[test]
    fn a_screen_left_out_of_the_choosing_still_reaches_the_title_bar() {
        let laptop = crate::platform::HostScreen {
            origin: IVec2::ZERO,
            pixels: UVec2::new(3840, 2400),
            scale: 3.0,
        };
        let monitor = crate::platform::HostScreen {
            origin: IVec2::new(-1920, -4320),
            pixels: UVec2::new(7680, 4320),
            scale: 1.0,
        };
        let start = |chosen: &str| {
            let document = format!(
                r#"{{"version":1,"screens":[{{"kind":"placed","width":3840,"height":2400,"scale":3000,"turn":0,"used":1,"size":[1200,700],"place":[40,-100],"maximised":false,"fullscreen":false}},{{"kind":"placed","width":7680,"height":4320,"scale":1000,"turn":0,"used":2,"size":[7680,4000],"place":[0,100],"maximised":false,"fullscreen":false}}],"chosen":{chosen}}}"#
            );
            let kept = Kept::holding(&document);
            system_shows(Some(HostWindow {
                place: Some(IVec2::new(120, 150)),
                pixels: UVec2::new(3600, 2100),
                scale: 3.0,
                screen: Some(laptop),
                screens: vec![laptop, monitor],
                primary: Some(0),
                ..window_at((0, 0), (1, 1))
            }));
            let mut app = memory_app(host(WINDOWS, StateReturn::BeforeShown), &kept);
            app.update();
            assert!(
                app.world().resource::<WindowMemory>().saved().is_some(),
                "{chosen}: the document kept"
            );
            assert!(kept.documents().is_empty(), "{chosen}: nothing written");
            let opened = window(&mut app);
            (opened.size(), opened.position)
        };
        let as_it_was = (
            Vec2::new(1200.0, 700.0),
            WindowPosition::At(IVec2::new(40, -100)),
        );
        assert_eq!(start("[[0,1]]"), as_it_was, "the laptop chosen");
        assert_eq!(start("[[1,0]]"), as_it_was, "the monitor chosen");
    }

    /// A monitor of 7680 by 4320 at 100%, the primary screen and the only
    /// one arranged, has its own window of 7680 by 4000, which would be
    /// 23,040 pixels across as the window is made on a laptop's screen at
    /// 300%. With the monitor left out of the choosing, no screen left is
    /// arranged and none is the primary one, so the window opens on the
    /// first screen left, the laptop's, from the monitor's window cut down:
    /// 1280 by 640, centred there. The laptop's screen, 1280 by 800 logical
    /// pixels, is short of a first run's room, so the window is maximised,
    /// as a first run is there, by that screen alone: the same with a third
    /// screen of room listed after the laptop's, which the window never
    /// touches.
    #[test]
    fn a_start_planned_again_is_maximised_by_the_screen_it_opens_on() {
        let monitor = crate::platform::HostScreen {
            origin: IVec2::ZERO,
            pixels: UVec2::new(7680, 4320),
            scale: 1.0,
        };
        let laptop = crate::platform::HostScreen {
            origin: IVec2::new(7680, 0),
            pixels: UVec2::new(3840, 2400),
            scale: 3.0,
        };
        let third = crate::platform::HostScreen {
            origin: IVec2::new(11520, 0),
            pixels: UVec2::new(2560, 1440),
            scale: 1.0,
        };
        let document = r#"{"version":1,"screens":[{"kind":"placed","width":7680,"height":4320,"scale":1000,"turn":0,"used":1,"size":[7680,4000],"place":[0,100],"maximised":false,"fullscreen":false}]}"#;
        for screens in [vec![monitor, laptop], vec![monitor, laptop, third]] {
            let listed = screens.len();
            let kept = Kept::holding(document);
            system_shows(Some(HostWindow {
                place: Some(IVec2::new(7800, 100)),
                pixels: UVec2::new(3120, 2700),
                scale: 3.0,
                screen: Some(laptop),
                screens,
                primary: Some(0),
                ..window_at((0, 0), (1, 1))
            }));
            let mut app = memory_app(host(WINDOWS, StateReturn::BeforeShown), &kept);
            app.update();
            let cut = window(&mut app);
            assert_eq!(
                (cut.size(), cut.position),
                (
                    Vec2::new(1280.0, 640.0),
                    WindowPosition::At(IVec2::new(7680, 240))
                ),
                "{listed} listed: on the laptop's screen"
            );
            assert!(app.world().resource::<WindowMemory>().saved().is_some());
            system_follows(&mut app);
            app.update();
            assert_eq!(
                window(&mut app).internal.take_maximize_request(),
                Some(true),
                "{listed} listed: maximised"
            );
        }
    }

    /// The primary screen is still the primary one where a screen listed
    /// before it is left out of the choosing. Here a monitor of 7680 by
    /// 4320 at 100%, listed first, is the only screen arranged, with its own
    /// window of 7680 by 4000, which would be 23,040 pixels across as the
    /// window is made on a laptop's screen at 300%, the primary one, listed
    /// second; a third screen of 2560 by 1440 is listed after it. With the
    /// monitor left out, no screen left is arranged, so the window opens on
    /// the primary screen from the monitor's window cut down: 1280 by 640,
    /// centred on the laptop's screen, not on the third.
    #[test]
    fn a_start_planned_again_keeps_the_primary_screen_where_one_before_it_is_left_out() {
        let monitor = crate::platform::HostScreen {
            origin: IVec2::new(-7680, 0),
            pixels: UVec2::new(7680, 4320),
            scale: 1.0,
        };
        let laptop = crate::platform::HostScreen {
            origin: IVec2::ZERO,
            pixels: UVec2::new(3840, 2400),
            scale: 3.0,
        };
        let third = crate::platform::HostScreen {
            origin: IVec2::new(3840, 0),
            pixels: UVec2::new(2560, 1440),
            scale: 1.0,
        };
        let document = r#"{"version":1,"screens":[{"kind":"placed","width":7680,"height":4320,"scale":1000,"turn":0,"used":1,"size":[7680,4000],"place":[0,100],"maximised":false,"fullscreen":false}]}"#;
        let kept = Kept::holding(document);
        system_shows(Some(HostWindow {
            place: Some(IVec2::new(120, 150)),
            pixels: UVec2::new(3600, 2100),
            scale: 3.0,
            screen: Some(laptop),
            screens: vec![monitor, laptop, third],
            primary: Some(1),
            ..window_at((0, 0), (1, 1))
        }));
        let mut app = memory_app(host(WINDOWS, StateReturn::BeforeShown), &kept);
        app.update();
        let opened = window(&mut app);
        assert_eq!(
            (opened.size(), opened.position),
            (
                Vec2::new(1280.0, 640.0),
                WindowPosition::At(IVec2::new(0, 240))
            )
        );
        assert!(app.world().resource::<WindowMemory>().saved().is_some());
    }

    /// Under Wayland the game is told nothing of the window's screen, so
    /// the plan chooses none, and the largest scale listed stands for the
    /// window's own: a window the game wrote of 7000 by 3800, on a monitor
    /// at 100% with a screen at 300% listed beside it, would be 21,000
    /// pixels across. That start opens as a first run, and the document is
    /// kept, so the player's first change is written beside an X11
    /// session's arrangement, which stays.
    #[test]
    fn under_wayland_a_document_past_what_is_drawn_opens_as_a_first_run_and_is_kept() {
        let shared = r#"{"version":1,"screens":[{"kind":"x11","width":2560,"height":1440,"scale":1000,"used":1,"size":[1600,900],"maximised":false,"fullscreen":false,"on_its_screen":true},{"kind":"wayland","used":2,"size":[7000,3800],"maximised":false,"fullscreen":false}]}"#;
        let kept = Kept::holding(shared);
        let monitor = crate::platform::HostScreen {
            origin: IVec2::ZERO,
            pixels: UVec2::new(7680, 4320),
            scale: 1.0,
        };
        let laptop = crate::platform::HostScreen {
            origin: IVec2::ZERO,
            pixels: UVec2::new(2880, 1800),
            scale: 3.0,
        };
        system_shows(Some(HostWindow {
            place: None,
            minimised: None,
            primary: None,
            screen: Some(monitor),
            screens: vec![monitor, laptop],
            ..window_at((0, 0), (7000, 3800))
        }));
        let mut app = memory_app(host(None, StateReturn::AsShown), &kept);
        app.update();
        assert_eq!(
            window(&mut app).size(),
            Vec2::new(WINDOW_WIDTH as f32, WINDOW_HEIGHT as f32),
            "a first run's"
        );
        assert!(app.world().resource::<WindowMemory>().saved().is_some());
        system_follows(&mut app);
        for _ in 0..8 {
            wait(&mut app, Duration::from_millis(250));
            app.update();
        }
        assert!(armed(&app));
        assert!(kept.saves.lock().unwrap().is_empty(), "the file is left");
        system_changes(|shown| shown.pixels = UVec2::new(1500, 800));
        for _ in 0..12 {
            wait(&mut app, Duration::from_millis(250));
            app.update();
        }
        let written = kept.documents().pop().expect("the player's resize");
        let arrangement = |kind: ScreenKind, mark: Option<ScreenMark>| {
            written
                .find(kind, mark)
                .and_then(|index| written.screen(index).arrangement)
                .map(|arrangement| arrangement.size)
        };
        assert_eq!(
            arrangement(ScreenKind::Wayland, None),
            Some(UVec2::new(1500, 800))
        );
        assert_eq!(
            arrangement(
                ScreenKind::X11,
                Some(ScreenMark::of(UVec2::new(2560, 1440), 1.0))
            ),
            Some(UVec2::new(1600, 900)),
            "the X11 session's arrangement stays"
        );
    }

    /// With no screen listed, as on a Mac whose display is asleep as the
    /// game starts, the plan chooses none either, and the scale the window
    /// is made at stands for its own: here a monitor's window of 7000 by
    /// 3800, used last, made at a scale of 3, would be 21,000 pixels across.
    /// That start opens as a first run, 1040 by 900 in neither state, and
    /// the document is kept, so that once a screen is listed the player's
    /// first change is written beside the other entries, which stay.
    #[test]
    fn with_no_screen_listed_a_document_past_what_is_drawn_opens_as_a_first_run_and_is_kept() {
        let document = r#"{"version":1,"screens":[{"kind":"placed","width":5760,"height":3240,"scale":3000,"turn":0,"used":1,"size":[1200,700],"place":[40,40],"maximised":false,"fullscreen":false},{"kind":"placed","width":7680,"height":4320,"scale":1000,"turn":0,"used":2,"size":[7000,3800],"place":[0,100],"maximised":false,"fullscreen":false}]}"#;
        let kept = Kept::holding(document);
        let laptop = crate::platform::HostScreen {
            origin: IVec2::ZERO,
            pixels: UVec2::new(5760, 3240),
            scale: 3.0,
        };
        system_shows(Some(HostWindow {
            scale: 3.0,
            screen: None,
            screens: vec![],
            primary: None,
            ..window_at((0, 0), (1, 1))
        }));
        let mut app = memory_app(host(MAC, StateReturn::BeforeShown), &kept);
        app.update();
        assert_eq!(
            window(&mut app).size(),
            Vec2::new(WINDOW_WIDTH as f32, WINDOW_HEIGHT as f32),
            "a first run's"
        );
        assert_eq!(window(&mut app).internal.take_maximize_request(), None);
        assert_eq!(window(&mut app).mode, WindowMode::Windowed);
        assert!(app.world().resource::<WindowMemory>().saved().is_some());
        system_follows(&mut app);
        for _ in 0..8 {
            wait(&mut app, Duration::from_millis(250));
            app.update();
        }
        assert!(armed(&app));
        assert!(kept.saves.lock().unwrap().is_empty(), "the file is left");
        // The display wakes, and lists the laptop's screen.
        system_changes(|shown| {
            shown.place = Some(IVec2::new(300, 300));
            shown.pixels = UVec2::new(3120, 2700);
            shown.screen = Some(laptop);
            shown.screens = vec![laptop];
            shown.primary = Some(0);
        });
        for _ in 0..12 {
            wait(&mut app, Duration::from_millis(250));
            app.update();
        }
        assert!(kept.saves.lock().unwrap().is_empty(), "the system's doing");
        system_changes(|shown| shown.pixels = UVec2::new(3300, 2400));
        for _ in 0..12 {
            wait(&mut app, Duration::from_millis(250));
            app.update();
        }
        let written = kept.documents().pop().expect("the player's resize");
        let arrangement = |mark: ScreenMark| {
            written
                .find(ScreenKind::Placed, Some(mark))
                .and_then(|index| written.screen(index).arrangement)
                .map(|arrangement| (arrangement.size, arrangement.place))
        };
        assert_eq!(
            arrangement(ScreenMark::of(laptop.pixels, laptop.scale)),
            Some((UVec2::new(1100, 800), Some(IVec2::new(300, 300))))
        );
        assert_eq!(
            arrangement(ScreenMark::of(UVec2::new(7680, 4320), 1.0)),
            Some((UVec2::new(7000, 3800), Some(IVec2::new(0, 100)))),
            "the monitor's arrangement stays"
        );
    }

    /// Where the screen planned again is past what can be drawn as well, it
    /// is left out of the choosing in turn, and so on until a plan is not.
    /// Here the window is made on a laptop's screen at 300%, the primary
    /// one, whose own window is 1200x700 at (40, 40); a monitor of 7680 by
    /// 4320 at 100% is chosen over it and over a second monitor of 6400 by
    /// 3600, which is chosen over the laptop. The monitor's own window,
    /// 7680 across, and the second's, 6000, would be 23,040 and 18,000
    /// pixels across as the window is made: both are left out, one after
    /// the other, and the laptop's own arrangement opens, the document
    /// kept. The player's move there is written to it, and the monitors'
    /// arrangements and the choices stay.
    #[test]
    fn each_screen_past_what_is_drawn_where_the_window_is_made_is_left_out_in_turn() {
        let monitor = crate::platform::HostScreen {
            origin: IVec2::new(3840, 0),
            pixels: UVec2::new(7680, 4320),
            scale: 1.0,
        };
        let laptop = crate::platform::HostScreen {
            origin: IVec2::ZERO,
            pixels: UVec2::new(3840, 2400),
            scale: 3.0,
        };
        let second = crate::platform::HostScreen {
            origin: IVec2::new(11520, 0),
            pixels: UVec2::new(6400, 3600),
            scale: 1.0,
        };
        let document = r#"{"version":1,"screens":[{"kind":"placed","width":3840,"height":2400,"scale":3000,"turn":0,"used":1,"size":[1200,700],"place":[40,40],"maximised":false,"fullscreen":false},{"kind":"placed","width":7680,"height":4320,"scale":1000,"turn":0,"used":2,"size":[7680,4000],"place":[0,100],"maximised":false,"fullscreen":false},{"kind":"placed","width":6400,"height":3600,"scale":1000,"turn":0,"used":3,"size":[6000,3400],"place":[100,100],"maximised":false,"fullscreen":false}],"chosen":[[1,0],[1,2],[2,0]]}"#;
        let kept = Kept::holding(document);
        system_shows(Some(HostWindow {
            place: Some(IVec2::new(120, 150)),
            pixels: UVec2::new(3600, 2100),
            scale: 3.0,
            screen: Some(laptop),
            screens: vec![laptop, monitor, second],
            primary: Some(0),
            ..window_at((0, 0), (1, 1))
        }));
        let mut app = memory_app(host(WINDOWS, StateReturn::BeforeShown), &kept);
        app.update();
        let opened = window(&mut app);
        assert_eq!(
            (opened.size(), opened.position),
            (
                Vec2::new(1200.0, 700.0),
                WindowPosition::At(IVec2::new(40, 40))
            ),
            "the laptop's own"
        );
        assert!(app.world().resource::<WindowMemory>().saved().is_some());
        system_follows(&mut app);
        app.update();
        for _ in 0..8 {
            wait(&mut app, Duration::from_millis(250));
            app.update();
        }
        assert!(armed(&app));
        system_changes(|shown| shown.place = Some(IVec2::new(70, 70)));
        for _ in 0..12 {
            wait(&mut app, Duration::from_millis(250));
            app.update();
        }
        let written = kept.documents().pop().expect("the player's move");
        let marks =
            [laptop, monitor, second].map(|screen| ScreenMark::of(screen.pixels, screen.scale));
        let arranged = |mark: ScreenMark| {
            written
                .find(ScreenKind::Placed, Some(mark))
                .and_then(|index| written.screen(index).arrangement)
                .map(|arrangement| (arrangement.size, arrangement.place))
        };
        assert_eq!(
            marks.map(arranged),
            [
                Some((UVec2::new(1200, 700), Some(IVec2::new(70, 70)))),
                Some((UVec2::new(7680, 4000), Some(IVec2::new(0, 100)))),
                Some((UVec2::new(6000, 3400), Some(IVec2::new(100, 100)))),
            ]
        );
        assert_eq!(
            Some(written.opens(ScreenKind::Placed, &marks, Some(marks[0]))),
            written
                .find(ScreenKind::Placed, Some(marks[1]))
                .map(Opens::Own),
            "the monitor still chosen"
        );
    }

    /// A first run maximises on a screen of little room, as one of 1700 by
    /// 1000. Where that screen has an arrangement of its own, the maximise
    /// is the opening's, and never among the states held: the fullscreen
    /// key writes the fullscreen alone, leaving it back to the maximise
    /// writes neither state, and leaving that for the first run's window
    /// writes nothing, so the screen's own window stays as it was. A
    /// maximise the player enters after that is theirs, and written.
    ///
    /// With screens listed, a first run takes every one of them left out of
    /// the choosing. Here the screen of little room is the primary one, at
    /// 100%, and its own window of 1600 by 900 would be 19,200 pixels across
    /// as the window is made, on a screen at a scale of 12 that has more
    /// pixels a side than can be drawn, as its own window of 1650 by 950
    /// does. The document also holds a screen not connected now, used last,
    /// with a window small enough to draw: with no screen left the start is
    /// still a first run, and is not lent that window.
    ///
    /// The control is the same first run on a screen the document only
    /// knows, with no window of its own: there the maximise is held, as a
    /// first run's is, and the fullscreen key writes it beneath.
    #[test]
    fn a_first_runs_maximise_on_an_arranged_screen_is_never_written() {
        let small = crate::platform::HostScreen {
            origin: IVec2::ZERO,
            pixels: UVec2::new(1700, 1000),
            scale: 1.0,
        };
        let dense = crate::platform::HostScreen {
            origin: IVec2::new(1700, 0),
            pixels: UVec2::new(20_400, 12_000),
            scale: 12.0,
        };
        let document = r#"{"version":1,"screens":[{"kind":"placed","width":1700,"height":1000,"scale":1000,"turn":0,"used":2,"size":[1600,900],"place":[40,40],"maximised":false,"fullscreen":false},{"kind":"placed","width":20400,"height":12000,"scale":12000,"turn":0,"used":1,"size":[1650,950],"place":[20,20],"maximised":false,"fullscreen":false},{"kind":"placed","width":1280,"height":720,"scale":1000,"turn":0,"used":3,"size":[800,600],"place":[10,10],"maximised":false,"fullscreen":false}]}"#;
        let kept = Kept::holding(document);
        let screens = vec![small, dense];
        system_shows(Some(HostWindow {
            place: Some(IVec2::new(1720, 20)),
            pixels: UVec2::new(9600, 7200),
            scale: 12.0,
            screen: Some(dense),
            screens: screens.clone(),
            primary: Some(0),
            ..window_at((0, 0), (1, 1))
        }));
        let mut app = memory_app(host(WINDOWS, StateReturn::BeforeShown), &kept);
        app.update();
        let first_run = fit::plan(
            &Arrangements::default(),
            HostKind::Placed(DesktopUnit::Pixels),
            &screens,
            Some(0),
        );
        assert!(first_run.first_run_maximised);
        let Placing::At(corner) = first_run.placing else {
            panic!("{first_run:?}");
        };
        assert_eq!(window(&mut app).size(), first_run.size.as_vec2());
        assert_eq!(window(&mut app).position, WindowPosition::At(corner));
        assert!(app.world().resource::<WindowMemory>().saved().is_some());
        // The system puts the window where it was asked to, on the small
        // screen.
        let the_first_runs = HostWindow {
            place: Some(corner),
            pixels: first_run.size,
            scale: 1.0,
            screen: Some(small),
            screens: screens.clone(),
            primary: Some(0),
            ..window_at((0, 0), (1, 1))
        };
        system_shows(Some(the_first_runs.clone()));
        app.update();
        let maximised = |shown: &mut HostWindow| {
            shown.maximised = true;
            shown.fullscreen = false;
            shown.place = Some(IVec2::new(-8, -8));
            shown.pixels = UVec2::new(1716, 961);
        };
        system_changes(maximised);
        for _ in 0..4 {
            app.update();
        }
        assert!(armed(&app));
        let a_while = |app: &mut App| {
            for _ in 0..12 {
                wait(app, Duration::from_millis(250));
                app.update();
            }
        };
        a_while(&mut app);
        assert!(
            kept.saves.lock().unwrap().is_empty(),
            "the start wrote nothing"
        );
        let smalls = || {
            let written = kept.documents().pop().expect("a write");
            let index = written
                .find(
                    ScreenKind::Placed,
                    Some(ScreenMark::of(small.pixels, small.scale)),
                )
                .expect("the small screen");
            let arrangement = written.screen(index).arrangement.expect("arranged");
            (
                arrangement.size,
                arrangement.place,
                arrangement.maximised,
                arrangement.fullscreen,
            )
        };
        let its_own = (UVec2::new(1600, 900), Some(IVec2::new(40, 40)));

        // The fullscreen key: the fullscreen alone.
        system_changes(|shown| {
            shown.fullscreen = true;
            shown.maximised = false;
            shown.place = Some(IVec2::ZERO);
            shown.pixels = small.pixels;
        });
        a_while(&mut app);
        assert_eq!(smalls(), (its_own.0, its_own.1, false, true));

        // Back to the maximise: neither state.
        system_changes(maximised);
        a_while(&mut app);
        assert_eq!(smalls(), (its_own.0, its_own.1, false, false));

        // Out of it, to the first run's window: nothing.
        let saves = kept.saves.lock().unwrap().len();
        system_changes(|shown| *shown = the_first_runs.clone());
        a_while(&mut app);
        assert_eq!(kept.saves.lock().unwrap().len(), saves);

        // The player's own maximise.
        system_changes(maximised);
        a_while(&mut app);
        assert_eq!(smalls(), (its_own.0, its_own.1, true, false));

        // The control: the small screen only known, named by a choice with
        // no window of its own, and no screen listed arranged. The window
        // lent it, 1600 by 840 once cut, is past what can be drawn as the
        // window is made, as on the dense screen, so the start is a first
        // run, maximised on the small screen; with no arrangement there,
        // the maximise is held, and the fullscreen key writes it beneath.
        let document = r#"{"version":1,"screens":[{"kind":"placed","width":1700,"height":1000,"scale":1000},{"kind":"placed","width":1280,"height":720,"scale":1000,"turn":0,"used":1,"size":[1600,900],"place":[10,10],"maximised":false,"fullscreen":false}],"chosen":[[1,0]]}"#;
        let kept = Kept::holding(document);
        system_shows(Some(HostWindow {
            place: Some(IVec2::new(1720, 20)),
            pixels: UVec2::new(9600, 7200),
            scale: 12.0,
            screen: Some(dense),
            screens: screens.clone(),
            primary: Some(0),
            ..window_at((0, 0), (1, 1))
        }));
        let mut app = memory_app(host(WINDOWS, StateReturn::BeforeShown), &kept);
        app.update();
        assert_eq!(window(&mut app).size(), first_run.size.as_vec2());
        assert_eq!(window(&mut app).position, WindowPosition::At(corner));
        assert!(app.world().resource::<WindowMemory>().saved().is_some());
        system_shows(Some(the_first_runs.clone()));
        app.update();
        system_changes(maximised);
        for _ in 0..4 {
            app.update();
        }
        assert!(armed(&app));
        a_while(&mut app);
        assert!(
            kept.saves.lock().unwrap().is_empty(),
            "the start wrote nothing"
        );
        system_changes(|shown| {
            shown.fullscreen = true;
            shown.maximised = false;
            shown.place = Some(IVec2::ZERO);
            shown.pixels = small.pixels;
        });
        a_while(&mut app);
        let written = kept.documents().pop().expect("the fullscreen key");
        let smalls = written
            .find(
                ScreenKind::Placed,
                Some(ScreenMark::of(small.pixels, small.scale)),
            )
            .and_then(|index| written.screen(index).arrangement)
            .expect("the small screen arranged");
        assert_eq!(
            (smalls.maximised, smalls.fullscreen),
            (true, true),
            "{smalls:?}"
        );
    }

    /// Only a first run that maximises makes its maximise the opening's
    /// own. Here the primary screen, 2560 by 1440 at 100%, has room for a
    /// first run, and a window of its own of 2400 by 1300, which would be
    /// 28,800 pixels across as the window is made, on a screen at a scale
    /// of 12 that has more pixels a side than can be drawn, as the primary
    /// screen's window cut down to it does. Both are left out of the
    /// choosing in turn, and the first run opens centred on the primary
    /// screen, not maximised. A maximise the player enters there is theirs,
    /// and written.
    #[test]
    fn a_first_run_with_room_on_an_arranged_screen_writes_the_players_maximise() {
        let primary = crate::platform::HostScreen {
            origin: IVec2::ZERO,
            pixels: UVec2::new(2560, 1440),
            scale: 1.0,
        };
        let dense = crate::platform::HostScreen {
            origin: IVec2::new(2560, 0),
            pixels: UVec2::new(20_400, 12_000),
            scale: 12.0,
        };
        let document = r#"{"version":1,"screens":[{"kind":"placed","width":2560,"height":1440,"scale":1000,"turn":0,"used":1,"size":[2400,1300],"place":[40,40],"maximised":false,"fullscreen":false}]}"#;
        let kept = Kept::holding(document);
        let screens = vec![primary, dense];
        system_shows(Some(HostWindow {
            place: Some(IVec2::new(2600, 20)),
            pixels: UVec2::new(9600, 7200),
            scale: 12.0,
            screen: Some(dense),
            screens: screens.clone(),
            primary: Some(0),
            ..window_at((0, 0), (1, 1))
        }));
        let mut app = memory_app(host(WINDOWS, StateReturn::BeforeShown), &kept);
        app.update();
        let first_run = fit::plan(
            &Arrangements::default(),
            HostKind::Placed(DesktopUnit::Pixels),
            &screens,
            Some(0),
        );
        assert!(!first_run.first_run_maximised, "{first_run:?}");
        let Placing::At(corner) = first_run.placing else {
            panic!("{first_run:?}");
        };
        assert_eq!(window(&mut app).size(), first_run.size.as_vec2());
        assert_eq!(window(&mut app).position, WindowPosition::At(corner));
        assert!(app.world().resource::<WindowMemory>().saved().is_some());
        // The system puts the window where it was asked to, on the primary
        // screen.
        system_shows(Some(HostWindow {
            place: Some(corner),
            pixels: first_run.size,
            scale: 1.0,
            screen: Some(primary),
            screens,
            primary: Some(0),
            ..window_at((0, 0), (1, 1))
        }));
        for _ in 0..4 {
            app.update();
        }
        assert!(armed(&app));
        assert_eq!(window(&mut app).internal.take_maximize_request(), None);
        let a_while = |app: &mut App| {
            for _ in 0..12 {
                wait(app, Duration::from_millis(250));
                app.update();
            }
        };
        a_while(&mut app);
        assert!(
            kept.saves.lock().unwrap().is_empty(),
            "the start wrote nothing"
        );
        // The player maximises.
        system_changes(|shown| {
            shown.maximised = true;
            shown.place = Some(IVec2::new(-8, -8));
            shown.pixels = UVec2::new(2576, 1401);
        });
        a_while(&mut app);
        let written = kept.documents().pop().expect("the player's maximise");
        let own = written
            .find(
                ScreenKind::Placed,
                Some(ScreenMark::of(primary.pixels, primary.scale)),
            )
            .and_then(|index| written.screen(index).arrangement)
            .expect("the primary screen arranged");
        assert_eq!(
            (own.size, own.place, own.maximised, own.fullscreen),
            (
                UVec2::new(2400, 1300),
                Some(IVec2::new(40, 40)),
                true,
                false
            )
        );
    }

    /// A screen listed outside the document's bounds, here one of 0 by 0
    /// pixels listed as the primary one beside a real screen, is left out
    /// of the list as the window is read: it can be neither known nor
    /// opened on. The window opens on the real screen, as it would where
    /// that was the only one listed and the system named no primary one.
    #[test]
    fn a_screen_listed_outside_the_bounds_is_never_opened_on() {
        let saved = r#"{"version":1,"screens":[{"kind":"placed","width":1920,"height":1080,"scale":1000,"turn":0,"used":1,"size":[1200,800],"place":[100,100],"maximised":false,"fullscreen":false}]}"#;
        let kept = Kept::holding(saved);
        let nothing = crate::platform::HostScreen {
            origin: IVec2::new(5000, 5000),
            pixels: UVec2::ZERO,
            scale: 1.0,
        };
        let real = crate::platform::HostScreen {
            origin: IVec2::ZERO,
            pixels: UVec2::new(2560, 1440),
            scale: 1.0,
        };
        system_shows(Some(HostWindow {
            screen: Some(real),
            screens: vec![nothing, real],
            primary: Some(0),
            ..window_at((40, 40), (1040, 900))
        }));
        let mut app = memory_app(host(WINDOWS, StateReturn::BeforeShown), &kept);
        app.update();
        let only_the_real = fit::plan(
            &Arrangements::from_json(saved).unwrap(),
            HostKind::Placed(DesktopUnit::Pixels),
            &[real],
            None,
        );
        let Placing::At(corner) = only_the_real.placing else {
            panic!("{only_the_real:?}");
        };
        assert_eq!(window(&mut app).position, WindowPosition::At(corner));
    }

    /// The system that shows a hidden window itself as its way into
    /// fullscreen ends may never do so. The opening waits
    /// [`FULLSCREEN_PATIENCE`] for it and then shows the window itself, so
    /// that no start ends without a window: fullscreen, as the system says
    /// it is, and with nothing written.
    #[test]
    fn a_window_the_system_never_shows_is_shown_by_the_game_in_the_end() {
        let saved = r#"{"version":1,"screens":[{"kind":"placed","width":3420,"height":2214,"scale":2000,"turn":0,"used":1,"size":[1280,800],"place":[215,153],"maximised":false,"fullscreen":true}]}"#;
        let retina = crate::platform::HostScreen {
            origin: IVec2::ZERO,
            pixels: UVec2::new(3420, 2214),
            scale: 2.0,
        };
        let mac = WindowMemoryHost {
            fullscreen: StateReturn::ShownByTheSystem,
            ..host(MAC, StateReturn::BeforeShown)
        };
        let kept = Kept::holding(saved);
        system_shows(Some(HostWindow {
            scale: 2.0,
            shown: Some(false),
            screen: Some(retina),
            screens: vec![retina],
            ..window_at((215, 153), (2560, 1600))
        }));
        let mut app = memory_app(mac, &kept);
        app.update();
        app.update();
        // The maximise never comes, and the fullscreen is asked without it.
        wait(&mut app, MAXIMISE_PATIENCE);
        app.update();
        assert_eq!(
            window(&mut app).mode,
            WindowMode::BorderlessFullscreen(MonitorSelection::Current)
        );
        // Fullscreen below the camera housing, and never put on screen.
        system_changes(|shown| {
            shown.fullscreen = true;
            shown.place = Some(IVec2::new(0, 34));
            shown.pixels = UVec2::new(3420, 2146);
        });
        wait(&mut app, FULLSCREEN_PATIENCE - Duration::from_millis(1));
        app.update();
        assert!(
            !window(&mut app).visible && !is_shown(&app) && !armed(&app),
            "the system's to show, for this long"
        );
        wait(&mut app, Duration::from_millis(1));
        app.update();
        let shown = window(&mut app);
        assert!(shown.visible);
        assert_eq!(
            shown.mode,
            WindowMode::BorderlessFullscreen(MonitorSelection::Current),
            "fullscreen, as the system says"
        );
        assert!(is_shown(&app) && armed(&app));
        for _ in 0..40 {
            wait(&mut app, Duration::from_millis(250));
            app.update();
        }
        assert!(kept.saves.lock().unwrap().is_empty());
    }
}
