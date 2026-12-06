//! How a remembered window opens on the screens the game finds: the rule,
//! as functions of numbers alone.
//!
//! [`plan`] takes what was kept ([`RememberedWindow`]) and the screens the
//! system lists now, and answers an [`OpeningPlan`]. Nothing here touches a
//! window; `super::restore` carries the plan out.
//!
//! # The rule
//!
//! Where the host keeps a place ([`HostKind::Placed`], a Mac and Windows):
//!
//! 1. **The same screen.** With the place, the game kept the size and scale
//!    of the screen the window stood on. If the screen that now holds most
//!    of where the window was is that size at that scale, and the window's
//!    title bar can be reached where it was, the window opens exactly as
//!    saved, and nothing else is tested: a window the player made taller
//!    than a first run would dare is theirs to keep.
//! 2. **Another screen.** Otherwise the place is dropped and the window
//!    opens as a first run would, on the screen holding most of where it
//!    was, or on the primary screen where none holds any of it: centred as
//!    a first run is centred, at the saved size cut down to that screen
//!    less [`OPENING_ALLOWANCE`] and never under the window's minimum, and
//!    maximised as well where a first run is maximised there
//!    ([`opening_for`]).
//! 3. **Maximised and fullscreen** are flags over that ordinary window, and
//!    each returns on the screen the window was in that state on. That is
//!    the screen 1 or 2 chose, unless the game kept another for the state
//!    (`super::remembered::ScreenPlace`) and a screen of that size and
//!    scale lies there still: a window dragged to the top edge of a second
//!    screen is maximised there without ever resting on it as an ordinary
//!    window, and that is the screen a player expects it back on. Then the
//!    ordinary window is put on the state's screen as 2 puts one, and the
//!    state is entered there. The player chose that screen for the window,
//!    so the window they come to on leaving the state there is kept as
//!    theirs (`super::track`). Where the state's screen is gone, the state
//!    returns on the screen 1 or 2 chose.
//!
//! "Holds most" and not "holds the corner": a window snapped to the left
//! edge of a Windows screen has its frame's corner seven pixels onto the
//! screen beside it (read, not tried). "Most" is of
//! the rectangle the game can make again at the next start, the frame's
//! corner and the inside's size, and the screen kept with a place is found
//! by this same test as the window is read ([`screen_to_keep`]). The
//! system's own word for the screen a window is on would not do: Windows
//! judges by the whole frame, which is wider and taller than the inside,
//! so that for a window lying half and half across two unlike screens the
//! two would name different screens, and a window nobody moved would lose
//! its place. And the title bar counts as reached
//! ([`title_bar_reached`]) when some screen holds at least
//! [`REACH_ACROSS`] of its width, with its top edge no more than
//! [`REACH_ABOVE`] above that screen's top and at least [`REACH_BELOW`]
//! above its bottom: enough to take hold of, clear of a bar along the
//! bottom edge. That screen need not be the one holding most of the window,
//! since a window across two screens, one above the other, has its title
//! bar on the upper one.
//!
//! Where no place is kept and the game can still read where its window is
//! ([`HostKind::Centred`], X11) there is no place to test. The game asks
//! for the centre of the primary screen, as a first run does, and the
//! window manager has the last word on where the window goes. So the saved
//! screen is held against the primary one: the same size and scale, and
//! the window opens at its saved size; another, and the size is cut as in
//! 2. A saved state with no place in it opens the same way on a host that
//! keeps one.
//!
//! Where the game is told nothing of where its window is
//! ([`HostKind::Unplaced`], Wayland) it asks for the saved size and the
//! saved flags and tests nothing.
//!
//! With no screen listed at all - a Mac whose display is asleep as the game
//! starts - the window opens at its saved size where the platform puts it,
//! and neither flag is asked for.
//!
//! # Units
//!
//! The geometry is done in the desktop's own unit
//! (`crate::platform::DesktopUnit`): points on a Mac, pixels on Windows and
//! under X11. A window's size is kept in logical pixels, which on a Mac are
//! points, and elsewhere become pixels by the scale of the screen in
//! question.

use bevy::math::{DVec2, IVec2, UVec2, Vec2};

use super::remembered::{Arrangements, Opens, ScreenKind, ScreenMark};
use crate::app::visuals::{MIN_WINDOW_HEIGHT, MIN_WINDOW_WIDTH, WINDOW_HEIGHT, WINDOW_WIDTH};
use crate::app::window::{OPENING_ALLOWANCE, Opening, opening_for, opening_on};
use crate::platform::{DesktopUnit, HostScreen};

/// How much of a title bar's width a screen must hold for it to count as
/// reached, in logical pixels: 200, room for the pointer clear of the
/// buttons at either end.
pub(crate) const REACH_ACROSS: i32 = 200;

/// How far above a screen's top edge a title bar's top may stand and still
/// count as reached on it, in logical pixels: 8, the width of the frame
/// some desktops put around a window.
pub(crate) const REACH_ABOVE: i32 = 8;

/// How far above a screen's bottom edge a title bar's top must stand to
/// count as reached on it, in logical pixels: 80, which leaves a 32-pixel
/// title bar clear of a 48-pixel bar along that edge (the sources of both
/// numbers are on [`OPENING_ALLOWANCE`]).
pub(crate) const REACH_BELOW: i32 = 80;

/// What a host lets the game know and say about where its window is.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum HostKind {
    /// The game places its window, in this unit: a Mac and Windows.
    Placed(DesktopUnit),
    /// No place is kept, and the game can read where its window is: X11,
    /// where it asks for the centre of the primary screen and a window
    /// manager may put the window elsewhere all the same.
    Centred,
    /// The game is told nothing of where the window is: Wayland.
    Unplaced,
}

impl HostKind {
    /// The kind of host this is, from whether it keeps a place
    /// (`crate::platform::WindowMemoryHost::place`) and whether its window
    /// reports one (`crate::platform::HostWindow::place`).
    pub(crate) fn of(kept: Option<DesktopUnit>, reported: Option<IVec2>) -> Self {
        match (kept, reported) {
            (Some(unit), _) => Self::Placed(unit),
            (None, Some(_)) => Self::Centred,
            (None, None) => Self::Unplaced,
        }
    }
}

/// Where a remembered window is put as it opens.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Placing {
    /// Its frame's corner here, in the host's desktop unit.
    At(IVec2),
    /// Centred on the primary screen as Bevy centres a first run's window.
    CentredOnPrimary,
    /// Left where the platform puts it.
    Left,
}

/// How a remembered window opens.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct OpeningPlan {
    /// The inside of the ordinary window, in logical pixels.
    pub(crate) size: UVec2,
    /// Where the ordinary window goes.
    pub(crate) placing: Placing,
    /// Whether the window was saved maximised.
    pub(crate) maximised: bool,
    /// Whether the window is maximised because a first run would be on
    /// the screen it opens on, which rule 2 or 3 chose: another screen
    /// than the saved one, or the saved one where only the title bar could
    /// not be reached.
    pub(crate) first_run_maximised: bool,
    /// Whether the window was saved fullscreen.
    pub(crate) fullscreen: bool,
    /// The screen the ordinary window is planned for, where one was
    /// chosen.
    pub(crate) screen: Option<ScreenMark>,
    /// Whether the ordinary window opens at its saved size, with nothing
    /// cut and no first run's maximising added: rule 1, a host or a
    /// document with no place whose screen is the saved one, and wherever
    /// nothing is tested - under Wayland, and with no screen listed, where
    /// the flags are dropped all the same.
    pub(crate) as_saved: bool,
    /// The index in the document of the screen whose own arrangement
    /// opens, where one does.
    pub(crate) own: Option<usize>,
}

/// The marks of `screens`, each once, in the order listed.
pub(crate) fn marks_of(screens: &[HostScreen]) -> Vec<ScreenMark> {
    let mut marks = Vec::new();
    for screen in screens {
        if !marks.contains(&mark(screen)) {
            marks.push(mark(screen));
        }
    }
    marks
}

/// The indices of the screens among `screens` known by `kept`, counted
/// from the left and then from the top.
fn alike(screens: &[HostScreen], kept: ScreenMark) -> Vec<usize> {
    let mut alike: Vec<usize> = (0..screens.len())
        .filter(|&index| mark(&screens[index]) == kept)
        .collect();
    alike.sort_by_key(|&index| (screens[index].origin.x, screens[index].origin.y));
    alike
}

/// The turn of the screen at `index` among those alike it in `screens`,
/// counted from the left and then from the top: 0 for the first.
pub(crate) fn turn_of(screens: &[HostScreen], index: usize) -> u32 {
    alike(screens, mark(&screens[index]))
        .iter()
        .position(|&alike| alike == index)
        .unwrap_or(0) as u32
}

/// Whether a window `size` logical pixels inside is no larger than
/// `screen`'s whole size in logical pixels, either way.
fn fits_within(size: UVec2, screen: &HostScreen) -> bool {
    let room = logical(screen);
    size.as_vec2().cmple(room).all()
}

/// How `saved` opens on a host of `kind` that lists `screens`, of which
/// `primary` is the primary one: on a screen with an arrangement of its
/// own as that arrangement has it, and where no connected screen has one,
/// on the primary screen from the arrangement used last. See the module
/// docs.
pub(crate) fn plan(
    saved: &Arrangements,
    kind: HostKind,
    screens: &[HostScreen],
    primary: Option<usize>,
) -> OpeningPlan {
    let last = saved.last_arrangement();
    let unplaced = OpeningPlan {
        size: last.map_or(UVec2::new(WINDOW_WIDTH, WINDOW_HEIGHT), |last| last.size),
        placing: Placing::Left,
        maximised: last.is_some_and(|last| last.maximised),
        first_run_maximised: false,
        fullscreen: last.is_some_and(|last| last.fullscreen),
        screen: None,
        as_saved: true,
        own: None,
    };
    let unit = match kind {
        HostKind::Unplaced => return unplaced,
        HostKind::Placed(unit) => Some(unit),
        HostKind::Centred => None,
    };
    let primary_screen = primary.and_then(|index| screens.get(index));
    let Some(first) = primary_screen.or(screens.first()) else {
        return OpeningPlan {
            maximised: false,
            fullscreen: false,
            ..unplaced
        };
    };
    let connected = marks_of(screens);
    let opens = match unit {
        Some(_) => saved.opens(ScreenKind::Placed, &connected, primary_screen.map(mark)),
        None => saved.opens(ScreenKind::X11, &connected, Some(mark(first))),
    };
    let centred = |target: &HostScreen, size: UVec2| match unit {
        Some(unit) => Placing::At(centred_on(unit, target, size)),
        None if primary.is_some() => Placing::CentredOnPrimary,
        None => Placing::Left,
    };
    if let Opens::Own(index) = opens
        && let (Some(own), Some(kept)) = (saved.screen(index).arrangement, saved.screen(index).mark)
    {
        // Of several screens alike, the one in the same turn, or the last.
        let target = match unit {
            Some(_) => {
                let alike = alike(screens, kept);
                let turn = (own.turn as usize).min(alike.len().saturating_sub(1));
                alike.get(turn).map_or(first, |&index| &screens[index])
            }
            None => first,
        };
        if let (Some(unit), Some(place)) = (unit, own.place) {
            let frame = frame_of(unit, target.origin + place, own.size, target.scale);
            if title_bar_reached(unit, frame, screens) && fits_within(own.size, target) {
                return OpeningPlan {
                    size: own.size,
                    placing: Placing::At(frame.origin),
                    maximised: own.maximised,
                    fullscreen: own.fullscreen,
                    screen: Some(kept),
                    own: Some(index),
                    ..unplaced
                };
            }
        }
        // Under X11, a size written on a screen alike the primary one is
        // its own; anything else is cut to fit, centred on the screen.
        let as_saved = unit.is_none() && own.on_its_screen;
        let size = if as_saved {
            own.size
        } else {
            cut_to(own.size, target)
        };
        // Under X11 a window cut to a small primary screen is maximised
        // where a first run is, as rule 2 has it.
        let first_run_maximised =
            unit.is_none() && !as_saved && opening_for(logical(target)) == Opening::Maximised;
        return OpeningPlan {
            size,
            placing: centred(target, size),
            maximised: own.maximised,
            first_run_maximised,
            fullscreen: own.fullscreen,
            screen: Some(kept),
            as_saved,
            own: Some(index),
            ..unplaced
        };
    }
    // No connected screen is arranged: the primary one, from the
    // arrangement used last, as a first run would open there.
    let size = cut_to(unplaced.size, first);
    let first_run = match primary_screen {
        Some(_) => Some(opening_for(logical(first))),
        None => opening_on(None, &screens.iter().map(logical).collect::<Vec<_>>()),
    };
    OpeningPlan {
        size,
        placing: centred(first, size),
        first_run_maximised: first_run == Some(Opening::Maximised),
        screen: Some(mark(first)),
        as_saved: false,
        ..unplaced
    }
}

/// Which of `screens` to keep as the screen of a window whose frame's
/// corner is at `corner`, in `unit`, and whose inside is `size` logical
/// pixels, read at a scale of `scale`: the one holding most of that frame,
/// by the test [`plan`] puts the same place and size to at the next start,
/// so that a window nobody moved is found on its own screen. `None` where
/// no screen holds any of the window.
///
/// [`plan`] makes the frame at the kept screen's scale, so the two agree
/// wherever a window has its screen's scale. A window the system still
/// draws at the scale of a screen it is leaving is kept with the screen
/// holding most of it as it is drawn now, and the next start, which makes
/// the frame at that screen's scale, may find another under it and drop
/// the place.
pub(crate) fn screen_to_keep(
    unit: DesktopUnit,
    corner: IVec2,
    size: UVec2,
    scale: f64,
    screens: &[HostScreen],
) -> Option<usize> {
    index_holding_most(unit, frame_of(unit, corner, size, scale), screens)
}

/// How many pixels along each side the ordinary window of `plan` comes to
/// at the largest scale it may be drawn at as it opens: the scale of the
/// screen the plan chose, or, where it chose none, the largest of the
/// window's own `scale` now and those of `screens`, on any of which the
/// desktop may put it.
pub(crate) fn pixels_of(plan: &OpeningPlan, scale: f64, screens: &[HostScreen]) -> UVec2 {
    let scale = plan.screen.map_or_else(
        || {
            screens
                .iter()
                .map(|screen| screen.scale)
                .fold(scale, f64::max)
        },
        ScreenMark::scale,
    );
    (plan.size.as_dvec2() * scale).round().as_uvec2()
}

/// A rectangle in the desktop's unit.
#[derive(Clone, Copy, Debug)]
struct Span {
    origin: IVec2,
    size: IVec2,
}

impl Span {
    /// How much of `self` lies within `other`: the area the two share.
    fn shared_with(self, other: Self) -> i64 {
        let low = self.origin.max(other.origin);
        let high = (self.origin + self.size).min(other.origin + other.size);
        let shared = (high - low).max(IVec2::ZERO);
        i64::from(shared.x) * i64::from(shared.y)
    }
}

/// What the game knows `screen` by.
fn mark(screen: &HostScreen) -> ScreenMark {
    ScreenMark::of(screen.pixels, screen.scale)
}

/// `screen`'s size in logical pixels, as the first run's opening reads a
/// monitor's.
fn logical(screen: &HostScreen) -> Vec2 {
    screen.pixels.as_vec2() / screen.scale as f32
}

/// A size in logical pixels, in `unit` on a screen of `scale`: as it is in
/// points, and multiplied by the scale in pixels.
fn in_units(unit: DesktopUnit, logical: UVec2, scale: f64) -> IVec2 {
    match unit {
        DesktopUnit::Points => logical.as_ivec2(),
        DesktopUnit::Pixels => (logical.as_dvec2() * scale).round().as_ivec2(),
    }
}

/// The rectangle of a window whose frame's corner is at `corner` and
/// whose inside is `size` logical pixels on a screen of `scale`, in
/// `unit`: the frame's corner with the inside's size, which is all of a
/// window's frame the game keeps.
fn frame_of(unit: DesktopUnit, corner: IVec2, size: UVec2, scale: f64) -> Span {
    Span {
        origin: corner,
        size: in_units(unit, size, scale),
    }
}

/// `screen`'s rectangle in `unit`.
fn span(unit: DesktopUnit, screen: &HostScreen) -> Span {
    Span {
        origin: screen.origin,
        size: match unit {
            DesktopUnit::Points => (screen.pixels.as_dvec2() / screen.scale).round().as_ivec2(),
            DesktopUnit::Pixels => screen.pixels.as_ivec2(),
        },
    }
}

/// Which of `screens` holds most of `frame`, or `None` where no screen
/// holds any of it. Of two holding the same, the first listed.
fn index_holding_most(unit: DesktopUnit, frame: Span, screens: &[HostScreen]) -> Option<usize> {
    let mut most: Option<(i64, usize)> = None;
    for (index, screen) in screens.iter().enumerate() {
        let shared = frame.shared_with(span(unit, screen));
        if shared > 0 && most.is_none_or(|(held, _)| shared > held) {
            most = Some((shared, index));
        }
    }
    most.map(|(_, index)| index)
}

/// Whether the title bar of a window whose frame is `frame` can be reached
/// on one of `screens`. See the module docs.
fn title_bar_reached(unit: DesktopUnit, frame: Span, screens: &[HostScreen]) -> bool {
    screens.iter().any(|screen| {
        let across = |logical: i32| match unit {
            DesktopUnit::Points => logical,
            DesktopUnit::Pixels => (f64::from(logical) * screen.scale).round() as i32,
        };
        let on = span(unit, screen);
        let left = frame.origin.x.max(on.origin.x);
        let right = (frame.origin.x + frame.size.x).min(on.origin.x + on.size.x);
        let top = frame.origin.y;
        right - left >= across(REACH_ACROSS).min(frame.size.x)
            && top >= on.origin.y - across(REACH_ABOVE)
            && top <= on.origin.y + on.size.y - across(REACH_BELOW)
    })
}

/// `size` cut down to what a first run allows a window on `screen` - the
/// screen's logical size less [`OPENING_ALLOWANCE`] - and never under the
/// window's minimum, which a screen smaller than that cannot hold either
/// way.
fn cut_to(size: UVec2, screen: &HostScreen) -> UVec2 {
    let room = (logical(screen) - OPENING_ALLOWANCE)
        .floor()
        .max(Vec2::ZERO)
        .as_uvec2();
    size.min(room)
        .max(UVec2::new(MIN_WINDOW_WIDTH, MIN_WINDOW_HEIGHT))
}

/// Where the frame's corner of a window `size` logical pixels inside goes
/// to be centred on `screen` as Bevy centres one, in `unit`: the corner
/// stands where the inside's would if the inside were centred, so the
/// window is a title bar below the middle, as a first run's is.
///
/// In pixels this is Bevy's own sum, half the spare pixels with a half
/// rounded up. In points it is that pixel brought down to the whole point
/// at or below it, since a place is kept in whole points: on a screen of
/// scale 2 an odd pixel is half a point, and the corner is then a pixel
/// above and to the left of a first run's.
pub(crate) fn centred_on(unit: DesktopUnit, screen: &HostScreen, size: UVec2) -> IVec2 {
    let inside = (size.as_dvec2() * screen.scale).round();
    let spare = ((screen.pixels.as_dvec2() - inside).max(DVec2::ZERO) / 2.0).round();
    let spare = match unit {
        DesktopUnit::Points => (spare / screen.scale).floor(),
        DesktopUnit::Pixels => spare,
    };
    screen.origin + spare.as_ivec2()
}

#[cfg(test)]
mod tests {
    use super::super::remembered::{ScreenUsed, Write};
    use super::*;

    fn screen(origin: (i32, i32), pixels: (u32, u32), scale: f64) -> HostScreen {
        HostScreen {
            origin: IVec2::new(origin.0, origin.1),
            pixels: UVec2::new(pixels.0, pixels.1),
            scale,
        }
    }

    /// One arrangement of `size` on `on`, at `place` from its corner, of
    /// `kind`, in `states`.
    fn one(
        kind: ScreenKind,
        on: &HostScreen,
        size: (u32, u32),
        place: Option<(i32, i32)>,
        states: (bool, bool),
    ) -> Arrangements {
        let screen = ScreenUsed {
            kind,
            mark: Some(mark(on)),
            turn: 0,
            on_its_screen: true,
        };
        let mut arrangements = Arrangements::default();
        let window = Write::Window {
            size: UVec2::new(size.0, size.1),
            place: place.map(|(x, y)| IVec2::new(x, y)),
        };
        arrangements.use_screen(screen, window, &[], false);
        let (maximised, fullscreen) = states;
        let states = Write::States {
            maximised,
            fullscreen,
            filling: (UVec2::ZERO, None),
        };
        arrangements.use_screen(screen, states, &[], false);
        arrangements
    }

    const MAC: HostKind = HostKind::Placed(DesktopUnit::Points);
    const WINDOWS: HostKind = HostKind::Placed(DesktopUnit::Pixels);

    /// What a plan comes to, for a table: whether it is the saved window
    /// as it was, its size, where it goes, and whether a first run's
    /// maximising is added.
    fn outcome(plan: OpeningPlan) -> (bool, (u32, u32), Placing, bool) {
        (
            plan.as_saved,
            (plan.size.x, plan.size.y),
            plan.placing,
            plan.first_run_maximised,
        )
    }

    /// The host's kind follows what it keeps and what it reports.
    #[test]
    fn a_host_is_known_by_what_it_keeps_and_reports() {
        let somewhere = Some(IVec2::new(10, 10));
        assert_eq!(HostKind::of(Some(DesktopUnit::Points), somewhere), MAC);
        assert_eq!(HostKind::of(Some(DesktopUnit::Pixels), somewhere), WINDOWS);
        assert_eq!(HostKind::of(Some(DesktopUnit::Pixels), None), WINDOWS);
        assert_eq!(HostKind::of(None, somewhere), HostKind::Centred);
        assert_eq!(HostKind::of(None, None), HostKind::Unplaced);
    }

    /// The screen a window is kept on is the one holding most of it, by the
    /// frame's corner and the inside's size. A window lying half and half across two unlike
    /// screens is where it matters: the system's own answer goes by the
    /// whole frame, which is wider than the inside the game keeps, and for
    /// a few pixels either side of the middle the two would name different
    /// screens.
    #[test]
    fn the_screen_kept_is_the_one_holding_most_of_the_window() {
        let two = [
            screen((0, 0), (1920, 1080), 1.0),
            screen((1920, 0), (2560, 1440), 1.0),
        ];
        let size = UVec2::new(1200, 800);
        for x in 1300..=1340 {
            let corner = IVec2::new(x, 100);
            let kept = screen_to_keep(DesktopUnit::Pixels, corner, size, 1.0, &two).unwrap();
            // 1200 pixels from x: 1920 - x of them on the left screen,
            // which has the half at 1320 and is listed first.
            assert_eq!(kept, usize::from(x > 1320), "{x}");
        }

        // Off every screen there is none to keep.
        let off = IVec2::new(9000, 9000);
        assert_eq!(
            screen_to_keep(DesktopUnit::Pixels, off, size, 1.0, &two),
            None
        );
        assert_eq!(
            screen_to_keep(DesktopUnit::Pixels, off, size, 1.0, &[]),
            None
        );

        // The frame is made at the scale the window is read at. Beside a
        // screen of scale 2, a window read at a scale of 1 from 1400 is
        // 1200 pixels wide with 680 of them on the right screen, which is
        // kept, and found again at its own scale, where the frame is twice
        // as wide and reaches further onto it.
        let unlike = [
            screen((0, 0), (1920, 1080), 1.0),
            screen((1920, 0), (3840, 2160), 2.0),
        ];
        let corner = IVec2::new(1400, 100);
        assert_eq!(
            screen_to_keep(DesktopUnit::Pixels, corner, size, 1.0, &unlike),
            Some(1)
        );
        // Read at a scale of 2 from 200 it is 2400x1600 pixels: 1720 by
        // 980 of them on the left screen and 680 by 1600 on the right, so
        // the left one is kept. Read at a scale of 1 it would be wholly on
        // the left one.
        let corner = IVec2::new(200, 100);
        for scale in [1.0, 2.0] {
            assert_eq!(
                screen_to_keep(DesktopUnit::Pixels, corner, size, scale, &unlike),
                Some(0)
            );
        }
        // And from 800 the scale decides: 1200 pixels wide it is wholly on
        // the left screen, and 2400 wide it has 1120 by 980 there against
        // 1280 by 1600 on the right.
        let corner = IVec2::new(800, 100);
        assert_eq!(
            screen_to_keep(DesktopUnit::Pixels, corner, size, 1.0, &unlike),
            Some(0)
        );
        assert_eq!(
            screen_to_keep(DesktopUnit::Pixels, corner, size, 2.0, &unlike),
            Some(1)
        );

        // On a Mac the frame is in points whatever the scale, so the
        // screen holding most of it is kept as it is. From 1000, 1200
        // points have 710 of their width on the built-in screen of scale 2
        // and 490 on the second; were the size doubled for the scale, the
        // second would hold most. From 1200 the second has 690 of them.
        let mac = [
            screen((0, 0), (3420, 2214), 2.0),
            screen((1710, 0), (1920, 1080), 1.0),
        ];
        for scale in [1.0, 2.0] {
            for (x, kept) in [(1000, 0), (1200, 1)] {
                let corner = IVec2::new(x, 100);
                assert_eq!(
                    screen_to_keep(DesktopUnit::Points, corner, size, scale, &mac),
                    Some(kept),
                    "{x} at {scale}"
                );
            }
        }
    }

    /// The title bar's limits, each at its edge and one past it, on a
    /// screen that is otherwise the saved one.
    #[test]
    fn a_title_bar_that_cannot_be_reached_drops_the_place() {
        let hd = [screen((0, 0), (1920, 1080), 1.0)];
        let as_saved = |x, y| {
            let saved = one(ScreenKind::Placed, &hd[0], (1200, 800), Some((x, y)), (false, false));
            plan(&saved, WINDOWS, &hd, Some(0)).as_saved
        };
        // Up: eight above the top is reached, nine is not.
        assert!(as_saved(100, -REACH_ABOVE));
        assert!(!as_saved(100, -REACH_ABOVE - 1));
        // Down: eighty above the bottom is reached, seventy-nine is not.
        assert!(as_saved(100, 1080 - REACH_BELOW));
        assert!(!as_saved(100, 1080 - REACH_BELOW + 1));
        // Across: two hundred on the screen is reached, less is not, at
        // either side.
        assert!(as_saved(1920 - REACH_ACROSS, 100));
        assert!(!as_saved(1920 - REACH_ACROSS + 1, 100));
        assert!(as_saved(REACH_ACROSS - 1200, 100));
        assert!(!as_saved(REACH_ACROSS - 1200 - 1, 100));

        // On Windows the limits are in pixels of the screen's scale: at
        // 150%, 200 logical is 300 pixels.
        let scaled = [screen((0, 0), (2880, 1620), 1.5)];
        let as_saved = |x, y| {
            let saved = one(ScreenKind::Placed, &scaled[0], (1200, 800), Some((x, y)), (false, false));
            plan(&saved, WINDOWS, &scaled, Some(0)).as_saved
        };
        assert!(as_saved(2880 - 300, 100));
        assert!(!as_saved(2880 - 299, 100));
        assert!(as_saved(100, 1620 - 120));
        assert!(!as_saved(100, 1620 - 119));
        assert!(as_saved(100, -12));
        assert!(!as_saved(100, -13));

        // On a Mac they are points whatever the scale: on a 13-inch
        // MacBook Air, 2880x1800 at 2 and so 1440x900 points, the same
        // 200, 8 and 80 as on a screen of scale 1.
        let laptop = [screen((0, 0), (2880, 1800), 2.0)];
        let as_saved = |x, y| {
            let saved = one(ScreenKind::Placed, &laptop[0], (1200, 800), Some((x, y)), (false, false));
            plan(&saved, MAC, &laptop, Some(0)).as_saved
        };
        assert!(as_saved(100, -REACH_ABOVE));
        assert!(!as_saved(100, -REACH_ABOVE - 1));
        assert!(as_saved(100, 900 - REACH_BELOW));
        assert!(!as_saved(100, 900 - REACH_BELOW + 1));
        assert!(as_saved(1440 - REACH_ACROSS, 100));
        assert!(!as_saved(1440 - REACH_ACROSS + 1, 100));
        assert!(as_saved(REACH_ACROSS - 1200, 100));
        assert!(!as_saved(REACH_ACROSS - 1200 - 1, 100));
    }

    /// A window across two screens, one above the other, has its title bar
    /// on the upper one while the lower holds most of it: reached. The
    /// upper screen is larger, so that the two are not alike and the
    /// arrangement is the lower one's whatever their order.
    #[test]
    fn a_title_bar_on_the_screen_above_is_reached() {
        let stacked = [
            screen((0, 0), (1920, 1080), 1.0),
            screen((-320, -1440), (2560, 1440), 1.0),
        ];
        let across = one(ScreenKind::Placed, &stacked[0], (1200, 1000), Some((100, -300)), (false, false));
        assert!(plan(&across, WINDOWS, &stacked, Some(0)).as_saved);
        // The control: without the upper screen the same place is 300
        // above the only screen's top, and is dropped.
        assert!(!plan(&across, WINDOWS, &stacked[..1], Some(0)).as_saved);
    }

    /// With no screen listed the window opens at its saved size where the
    /// platform puts it, and neither flag is asked for.
    #[test]
    fn with_no_screen_listed_the_saved_size_opens_and_no_state_is_asked() {
        let one_screen = screen((0, 0), (1920, 1080), 1.0);
        let flagged = one(ScreenKind::Placed, &one_screen, (1200, 800), Some((100, 100)), (true, true));
        for kind in [MAC, WINDOWS, HostKind::Centred] {
            let planned = plan(&flagged, kind, &[], None);
            assert_eq!(outcome(planned), (true, (1200, 800), Placing::Left, false));
            assert!(!planned.maximised && !planned.fullscreen, "{kind:?}");
        }
        // The control: one screen, and the same state's flags are planned.
        let listed = [one_screen];
        assert!(plan(&flagged, WINDOWS, &listed, Some(0)).fullscreen);
        // A primary index past the list is no primary screen.
        assert!(plan(&flagged, WINDOWS, &listed, Some(3)).as_saved);
    }

    /// Centring is Bevy's: the frame's corner where the inside's would be
    /// if the inside were centred, which is what a first run asks for.
    #[test]
    fn a_window_is_centred_as_a_first_run_centres_one() {
        // The first run's own case: 1040x900 on 1920x1080 at a scale of 1
        // leaves 880 and 180, so (440, 90).
        let hd = screen((0, 0), (1920, 1080), 1.0);
        assert_eq!(
            centred_on(DesktopUnit::Pixels, &hd, UVec2::new(1040, 900)),
            IVec2::new(440, 90)
        );
        // On a screen with an origin of its own, from that origin.
        let second = screen((-1920, 200), (1920, 1080), 1.0);
        assert_eq!(
            centred_on(DesktopUnit::Pixels, &second, UVec2::new(1040, 900)),
            IVec2::new(-1920 + 440, 200 + 90)
        );
        // At 150% in pixels: 1560x1350 on 2880x1620.
        let scaled = screen((0, 0), (2880, 1620), 1.5);
        assert_eq!(
            centred_on(DesktopUnit::Pixels, &scaled, UVec2::new(1040, 900)),
            IVec2::new(660, 135)
        );
        // The same screen in points: 1920x1080 points, so (440, 90).
        assert_eq!(
            centred_on(DesktopUnit::Points, &scaled, UVec2::new(1040, 900)),
            IVec2::new(440, 90)
        );
        // A window larger than the screen goes to its corner, not past it.
        assert_eq!(
            centred_on(DesktopUnit::Pixels, &hd, UVec2::new(4000, 3000)),
            IVec2::ZERO
        );
        // An odd number of spare pixels: 719 and 279 leave 359.5 and
        // 139.5, and Bevy rounds the half up.
        assert_eq!(
            centred_on(DesktopUnit::Pixels, &hd, UVec2::new(1201, 801)),
            IVec2::new(360, 140)
        );
        // In points the pixel is brought down to a whole point: on a
        // screen of 3420x2214 at 2, 1200x800 points leave 510 and 307
        // pixels on each side, and 307 pixels are 153.5 points.
        let air = screen((0, 0), (3420, 2214), 2.0);
        assert_eq!(
            centred_on(DesktopUnit::Points, &air, UVec2::new(1200, 800)),
            IVec2::new(255, 153)
        );
    }

    /// The pixels a plan's window comes to are taken at its screen's
    /// scale, and where the plan chose no screen at the largest scale the
    /// window may meet.
    #[test]
    fn a_plans_pixels_are_taken_at_the_largest_scale_it_may_open_at() {
        let dense = [
            screen((0, 0), (5760, 3240), 3.0),
            screen((5760, 0), (1920, 1080), 1.0),
        ];
        // Under X11, on the primary screen whichever that is.
        let large = one(ScreenKind::X11, &dense[0], (8192, 8192), None, (false, false));
        let on_the_dense = plan(&large, HostKind::Centred, &dense, Some(0));
        assert!(on_the_dense.as_saved);
        assert_eq!(pixels_of(&on_the_dense, 1.0, &dense), UVec2::splat(24_576));
        // Under Wayland no screen is chosen: the largest scale listed, or
        // the window's own where that is larger.
        let unplaced = plan(&large, HostKind::Unplaced, &dense, Some(1));
        assert_eq!(unplaced.screen, None);
        assert_eq!(pixels_of(&unplaced, 1.0, &dense), UVec2::splat(24_576));
        assert_eq!(pixels_of(&unplaced, 1.0, &dense[1..]), UVec2::splat(8192));
        assert_eq!(pixels_of(&unplaced, 2.0, &dense[1..]), UVec2::splat(16_384));
        assert_eq!(pixels_of(&unplaced, 1.5, &[]), UVec2::splat(12_288));
        // A plan that cut the window for its screen is counted as cut.
        let cut = plan(&large, HostKind::Centred, &dense, Some(1));
        assert!(!cut.as_saved);
        assert_eq!(pixels_of(&cut, 3.0, &dense), UVec2::new(1920, 920));
    }
}

#[cfg(test)]
mod arranged_tests {
    use super::super::remembered::{ScreenUsed, Write};
    use super::*;

    fn screen(origin: (i32, i32), pixels: (u32, u32), scale: f64) -> HostScreen {
        HostScreen {
            origin: IVec2::new(origin.0, origin.1),
            pixels: UVec2::new(pixels.0, pixels.1),
            scale,
        }
    }

    /// One arrangement written to the screen `on`, as the player would
    /// leave it: `window` is its size and place from the screen's corner,
    /// and `states` its two states.
    struct Left {
        on: HostScreen,
        turn: u32,
        window: ((u32, u32), Option<(i32, i32)>),
        states: (bool, bool),
    }

    /// The arrangements `left` describe, written in order, the last the one
    /// used last, with no choice between screens.
    fn arranged(kind: ScreenKind, left: &[Left]) -> Arrangements {
        let mut arrangements = Arrangements::default();
        for left in left {
            let ((width, height), place) = left.window;
            let screen = ScreenUsed {
                kind,
                mark: (kind != ScreenKind::Wayland).then_some(mark(&left.on)),
                turn: left.turn,
                on_its_screen: true,
            };
            let window = Write::Window {
                size: UVec2::new(width, height),
                place: place.map(|(x, y)| IVec2::new(x, y)),
            };
            arrangements.use_screen(screen, window, &[], false);
            let (maximised, fullscreen) = left.states;
            if maximised || fullscreen {
                let filling = (UVec2::ZERO, None);
                let states = Write::States {
                    maximised,
                    fullscreen,
                    filling,
                };
                arrangements.use_screen(screen, states, &[], false);
            }
        }
        arrangements
    }

    const MAC: HostKind = HostKind::Placed(DesktopUnit::Points);
    const WINDOWS: HostKind = HostKind::Placed(DesktopUnit::Pixels);

    /// A screen's own window opens at its place, measured from the screen's
    /// corner wherever the screen now lies, and in its own states: on a Mac
    /// whose monitor stood above the laptop's screen and now stands beside
    /// it.
    #[test]
    fn a_screens_own_window_opens_at_its_place_wherever_the_screen_lies() {
        let laptop = screen((0, 0), (3420, 2214), 2.0);
        let above = screen((-105, -1080), (1920, 1080), 1.0);
        let arrangements = arranged(
            ScreenKind::Placed,
            &[
                Left {
                    on: laptop,
                    turn: 0,
                    window: ((1200, 700), Some((100, 80))),
                    states: (false, false),
                },
                Left {
                    on: above,
                    turn: 0,
                    window: ((1600, 900), Some((60, 40))),
                    states: (true, false),
                },
            ],
        );
        let planned = plan(&arrangements, MAC, &[laptop, above], Some(0));
        assert_eq!(planned.placing, Placing::At(IVec2::new(-45, -1040)));
        assert_eq!(planned.size, UVec2::new(1600, 900));
        assert!(planned.as_saved && planned.maximised && !planned.first_run_maximised);
        assert_eq!(planned.own, Some(1));

        let beside = HostScreen {
            origin: IVec2::new(1710, 0),
            ..above
        };
        let planned = plan(&arrangements, MAC, &[laptop, beside], Some(0));
        assert_eq!(planned.placing, Placing::At(IVec2::new(1770, 40)));

        // The laptop's own, with the monitor away.
        let planned = plan(&arrangements, MAC, &[laptop], Some(0));
        assert_eq!(planned.placing, Placing::At(IVec2::new(100, 80)));
        assert_eq!((planned.size, planned.maximised), (UVec2::new(1200, 700), false));
    }

    /// Of several screens alike, the window opens on the one in the same
    /// turn from the left as the one it was left on, and on the last of
    /// them where fewer are connected.
    #[test]
    fn of_screens_alike_the_one_in_the_same_turn_opens() {
        let left_one = screen((0, 0), (1920, 1080), 1.0);
        let right_one = screen((1920, 0), (1920, 1080), 1.0);
        let arrangements = arranged(
            ScreenKind::Placed,
            &[Left {
                on: right_one,
                turn: 1,
                window: ((1200, 700), Some((100, 100))),
                states: (false, false),
            }],
        );
        for listed in [[left_one, right_one], [right_one, left_one]] {
            let planned = plan(&arrangements, WINDOWS, &listed, Some(0));
            assert_eq!(planned.placing, Placing::At(IVec2::new(2020, 100)));
        }
        let planned = plan(&arrangements, WINDOWS, &[left_one], Some(0));
        assert_eq!(planned.placing, Placing::At(IVec2::new(100, 100)));
        assert_eq!(turn_of(&[right_one, left_one], 0), 1);
        assert_eq!(turn_of(&[right_one, left_one], 1), 0);
    }

    /// A screen's own window whose title bar cannot be reached, or that is
    /// larger than its screen, or that has no place, opens centred on that
    /// screen and cut to fit, in its own states only: not maximised because
    /// a first run would be there.
    #[test]
    fn a_screens_own_window_that_cannot_stand_there_is_centred_and_cut() {
        let small = screen((0, 0), (1366, 768), 1.0);
        for (window, states) in [
            (((1100, 600), Some((100, 700))), (false, true)),
            (((1400, 700), Some((0, 0))), (false, false)),
            (((1100, 700), None), (false, false)),
        ] {
            let arrangements = arranged(
                ScreenKind::Placed,
                &[Left {
                    on: small,
                    turn: 0,
                    window,
                    states,
                }],
            );
            let planned = plan(&arrangements, WINDOWS, &[small], Some(0));
            let cut = UVec2::new(window.0.0.min(1366), window.0.1.min(608));
            assert_eq!(planned.size, cut, "{window:?}");
            assert_eq!(
                planned.placing,
                Placing::At(centred_on(DesktopUnit::Pixels, &small, cut))
            );
            assert!(!planned.as_saved && !planned.first_run_maximised && !planned.maximised);
            assert_eq!(planned.fullscreen, states.1);
            assert_eq!(planned.own, Some(0));
        }
    }

    /// Where no connected screen has an arrangement, the primary screen
    /// opens as a first run would there, at the size of the arrangement
    /// used last cut to fit, in that arrangement's states, and maximised
    /// as well where a first run is.
    #[test]
    fn with_no_screen_arranged_the_primary_one_borrows_the_last() {
        let monitor = screen((0, 0), (2560, 1440), 1.0);
        let small = screen((0, 0), (1366, 768), 1.0);
        let other = screen((1366, 0), (1920, 1080), 1.0);
        let arrangements = arranged(
            ScreenKind::Placed,
            &[Left {
                on: monitor,
                turn: 0,
                window: ((1800, 1000), Some((300, 60))),
                states: (false, true),
            }],
        );
        let planned = plan(&arrangements, WINDOWS, &[other, small], Some(1));
        assert_eq!(planned.size, UVec2::new(1366, 608));
        assert_eq!(
            planned.placing,
            Placing::At(centred_on(DesktopUnit::Pixels, &small, planned.size))
        );
        assert!(planned.first_run_maximised && planned.fullscreen && !planned.as_saved);
        assert_eq!(planned.own, None);
        assert_eq!(planned.screen, Some(mark(&small)));

        // With no screen listed, the size alone and neither state.
        let planned = plan(&arrangements, WINDOWS, &[], None);
        assert_eq!(
            (planned.size, planned.placing),
            (UVec2::new(1800, 1000), Placing::Left)
        );
        assert!(!planned.fullscreen && !planned.maximised);
    }

    /// Under X11 the primary screen's own arrangement opens at its size
    /// where it was written on a screen alike the primary one and cut to
    /// fit where it was not, and a primary screen with none borrows the
    /// one used last. Under Wayland the one used last opens, untested.
    #[test]
    fn linux_opens_the_primary_screens_own_or_the_last() {
        let laptop = screen((0, 0), (1920, 1200), 1.0);
        let monitor = screen((1920, 0), (3840, 2160), 1.0);
        let mut arrangements = arranged(
            ScreenKind::X11,
            &[Left {
                on: laptop,
                turn: 0,
                window: ((1900, 1100), None),
                states: (true, false),
            }],
        );
        let planned = plan(
            &arrangements,
            HostKind::Centred,
            &[laptop, monitor],
            Some(0),
        );
        assert_eq!(
            (planned.size, planned.placing),
            (UVec2::new(1900, 1100), Placing::CentredOnPrimary)
        );
        assert!(planned.as_saved && planned.maximised);

        let written_elsewhere = ScreenUsed {
            kind: ScreenKind::X11,
            mark: Some(mark(&laptop)),
            turn: 0,
            on_its_screen: false,
        };
        let window = Write::Window {
            size: UVec2::new(1900, 1100),
            place: None,
        };
        arrangements.use_screen(written_elsewhere, window, &[], false);
        let planned = plan(
            &arrangements,
            HostKind::Centred,
            &[laptop, monitor],
            Some(0),
        );
        assert_eq!(planned.size, UVec2::new(1900, 1040));
        assert!(!planned.as_saved && !planned.maximised);

        let planned = plan(
            &arrangements,
            HostKind::Centred,
            &[laptop, monitor],
            Some(1),
        );
        assert_eq!((planned.size, planned.own), (UVec2::new(1900, 1100), None));
        assert_eq!(planned.screen, Some(mark(&monitor)));

        let planned = plan(&arrangements, HostKind::Unplaced, &[], None);
        assert_eq!(
            (planned.size, planned.placing),
            (UVec2::new(1900, 1100), Placing::Left)
        );
        assert!(planned.as_saved);
    }
}
