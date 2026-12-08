//! How the remembered window opens on the screens the game finds: the rule,
//! as functions of numbers alone.
//!
//! [`plan`] takes what was kept ([`Arrangements`]) and the screens the
//! system lists now, and answers an [`OpeningPlan`]. Which arrangement
//! opens is the document's to say (`super::remembered`, "Which arrangement
//! opens"); how it opens is this module's. Nothing here touches a window;
//! `super::restore` carries the plan out.
//!
//! # The rule
//!
//! Where the host keeps a place ([`HostKind::Placed`], a Mac and Windows):
//!
//! 1. **A screen's own arrangement** opens on that screen as it was: the
//!    same size, the same place measured from the screen's corner wherever
//!    the screen now lies on the desktop, and maximised or fullscreen if it
//!    was. Of several connected screens alike in size and scale, it opens on
//!    the one standing in the same turn among them, counted from the left
//!    and then from the top, as the screen it was written on stood; where
//!    fewer are connected now, on the last of them. Two things are tested:
//!    that the window's title bar can be reached where it would stand, and
//!    that the window is no larger than its screen, the inside's size
//!    against the screen's whole size, rounded as a kept size is. Nothing
//!    stricter is asked, since that would cut a window the player sized on
//!    that very screen. On a Mac the window is then shifted within that
//!    screen, below.
//! 2. **Fitted.** Where either test fails, or the arrangement has no place,
//!    the window opens on that screen centred as a first run is centred, at
//!    its size cut down to that screen less [`OPENING_ALLOWANCE`] and never
//!    under the window's minimum, with the arrangement's own states. It is
//!    not maximised merely because a first run would be there, since the
//!    screen has states of its own. On a Mac the shift comes after the cut,
//!    and moves a window cut and centred only on a screen too short to hold
//!    it centred, title bar and all.
//! 3. **No connected screen arranged.** The window opens on the primary
//!    screen, or the first listed where the system names none, as a first
//!    run would open there ([`opening_for`]): centred, at the size of the
//!    arrangement used last cut down as in 2, maximised where a first run
//!    is maximised there, and maximised or fullscreen if that arrangement
//!    was. With nothing kept, this is a first run. A Mac does not shift
//!    this window (below), as it does not shift a first run.
//!
//! **On a Mac, within its screen.** A screen's own window that lies partly
//! beyond that screen, its frame and title bar counted, is shifted before
//! it is shown as little as it takes to bring the whole frame within the
//! screen, or, where the frame is taller than the screen, its title bar to
//! the screen's top ([`within_screen`]): each way it overhangs, and never
//! resized. macOS shows a window lying across two screens wholly on one of
//! them. Both times that was seen, it was the laptop's built-in screen,
//! which was both the screen the hidden window was made on and the main
//! one; which of the two macOS goes by was not told apart. On 2026-12-07 it
//! was not the screen holding most of the window: a window with 624 of its
//! 932 points on the monitor above was shown wholly on the laptop's screen
//! below. A window past the bottom edge of a screen was shown some way from
//! where it had stood hidden as well (2026-12-05). Shifted first, the
//! window is placed on its own screen, as near to where it was left as that
//! screen allows, and macOS showed it there (2026-12-07): a window the
//! player left with 675 of its 932 points on the monitor above opened
//! wholly on the monitor, as far from its left edge as it was left. The
//! screen is winit's rectangle of it, the whole screen: the menu bar, the
//! Dock where it shows, and the camera housing of a laptop's built-in
//! screen are inside it, and what the shifted window does about them is
//! macOS's. Where macOS moves the shown window down below the menu bar,
//! that is the system's move as the window is first shown, which is not
//! written (`super::restore`). Windows shows a window lying across two
//! screens where it was left, and a Linux desktop places every window
//! itself, so the shift is the Mac's alone.
//!
//! What the opening does is not written, the cut and the Mac's shift
//! included: the window it opens is the starting point the player's doing
//! is told from (`super::track`). Only the order of use changes, where a
//! screen's own arrangement opens (`super::remembered`, "Which arrangement
//! opens").
//!
//! The title bar counts as reached ([`title_bar_reached`]) when some screen
//! holds at least [`REACH_ACROSS`] of its width, with its top edge no more
//! than [`REACH_ABOVE`] above that screen's top and at least
//! [`REACH_BELOW`] above its bottom: enough to take hold of, clear of a bar
//! along the bottom edge. That screen need not be the window's own, since a
//! window across two screens, one above the other, has its title bar on the
//! upper one. A title bar whose top lies in the lowest 80 of the upper
//! screen, and more than 8 above the lower one, is reached on neither.
//! Every screen listed counts, those left out of the choosing too
//! ([`plan_reaching`]), since they are still on the desk.
//!
//! Under X11 ([`HostKind::Centred`]) the game can read where its window is
//! but keeps no place. It asks for the centre of the primary screen, as a
//! first run does, and the window manager has the last word on where the
//! window goes. An arrangement there belongs to the screen that was primary
//! when it was written, and the one of the screen primary now opens: at
//! its size where it was written while the window stood on a screen alike
//! the primary one; else cut down as in 2, and maximised where a first run
//! is maximised there as well as in its own states. Where that screen has
//! none, as 3. Where none of the screens it chooses among is the primary
//! one, as where the primary one is left out of the choosing
//! (`super::restore`), the first of them stands for it and no place is
//! asked for, so the window goes where the window manager puts it;
//! borrowing the arrangement used last, it is then maximised as a first
//! run with no primary screen is, where every one of them is short of
//! room.
//!
//! Under Wayland ([`HostKind::Unplaced`]) the game is told nothing of where
//! its window is. It asks for the size and the states of the arrangement
//! used last and tests nothing.
//!
//! With no screen listed at all - a Mac whose display is asleep as the game
//! starts - the window opens at the size of the arrangement used last
//! where the platform puts it, and neither state is asked for.
//!
//! # The screen a window is on
//!
//! [`screen_to_keep`] says which screen a reading of the window is on, for
//! `super::track`: the listed screen holding most of the window's
//! rectangle, the first listed of equals. "Holds most" and not "holds the
//! corner": a window snapped to the left edge of a Windows screen has its
//! frame's corner seven pixels onto the screen beside it (read, not tried).
//! The rectangle is the frame's corner with the inside's size, the one a
//! start makes again. The system's own word for the screen a window is on
//! would not do. Windows judges by the whole frame, which is wider and
//! taller than the inside, so that for a window lying half and half across
//! two unlike screens the two would name different screens. And winit's
//! answer is under X11 the screen the pointer was on as the window was
//! made, kept from then on, and on a Mac the screen the pointer let the
//! window go on (read in winit's source and not tried).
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
use crate::platform::{DesktopUnit, HostScreen, HostWindow};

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

/// The height of a Mac window's title bar, in points, which the window's
/// frame holds above the inside whose size is kept: 32 on macOS 26 (the
/// source is on [`OPENING_ALLOWANCE`]), and less before it, which was not
/// measured. Counted as 32 everywhere, the shift ([`within_screen`]) may
/// leave a window on an older macOS a few points higher than it had to.
const MAC_TITLE_BAR: i32 = 32;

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
    /// Whether the arrangement that opens was maximised.
    pub(crate) maximised: bool,
    /// Whether the window is maximised because a first run would be on
    /// the screen it opens on: where no connected screen is arranged, and
    /// under X11 where the size is cut. See the module docs.
    pub(crate) first_run_maximised: bool,
    /// Whether the arrangement that opens was fullscreen.
    pub(crate) fullscreen: bool,
    /// The screen the ordinary window is planned for, where one was
    /// chosen: the arrangement's own, or the primary one.
    pub(crate) screen: Option<ScreenMark>,
    /// Whether the ordinary window opens as its arrangement has it, with
    /// nothing cut and no first run's maximising added, shifted within its
    /// screen on a Mac or not: a screen's own arrangement that passes its
    /// tests, under X11 one written on a screen alike the primary one, and
    /// wherever nothing is tested - under Wayland, and with no screen
    /// listed, where the states are dropped all the same.
    pub(crate) as_saved: bool,
    /// The index in the document of the screen whose own arrangement
    /// opens, where one does.
    pub(crate) own: Option<usize>,
}

/// `reading` with every screen whose size or scale is outside the
/// document's bounds left out, once, as the window is read: such a screen,
/// were it known, would make the document unreadable, and one of 0 by 0
/// pixels can hold no window. The primary screen stays the same screen in
/// the list that is left, and is none where it was left out; a list left
/// empty is no screen listed.
pub(crate) fn within_bounds(reading: HostWindow) -> HostWindow {
    let kept = |screen: &HostScreen| mark(screen).within_bounds();
    let (screens, primary) = keeping(&reading.screens, reading.primary, kept);
    HostWindow {
        screen: reading.screen.filter(kept),
        screens,
        primary,
        ..reading
    }
}

/// `screens` with every screen known by `left_out` left out, and which of
/// those left is the primary one, `primary` being the primary one's index
/// in `screens`: none where the primary one was left out.
pub(crate) fn leaving_out(
    screens: &[HostScreen],
    primary: Option<usize>,
    left_out: ScreenMark,
) -> (Vec<HostScreen>, Option<usize>) {
    keeping(screens, primary, |screen| mark(screen) != left_out)
}

/// The screens of `screens` that `kept` keeps, in the order listed, and
/// the index among them of the one at `primary` in `screens`, where it is
/// kept.
fn keeping(
    screens: &[HostScreen],
    primary: Option<usize>,
    kept: impl Fn(&HostScreen) -> bool,
) -> (Vec<HostScreen>, Option<usize>) {
    let primary = primary.and_then(|index| {
        let primary = screens.get(index)?;
        kept(primary).then(|| screens[..index].iter().filter(|s| kept(s)).count())
    });
    (
        screens.iter().copied().filter(|s| kept(s)).collect(),
        primary,
    )
}

/// The marks of `screens`, each once, in the order listed, leaving out a
/// screen whose size or scale is outside the document's bounds: such a
/// screen, were it known, would make the document unreadable.
pub(crate) fn marks_of(screens: &[HostScreen]) -> Vec<ScreenMark> {
    let mut marks = Vec::new();
    for screen in screens {
        let mark = mark(screen);
        if mark.within_bounds() && !marks.contains(&mark) {
            marks.push(mark);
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
/// `screen`'s whole size either way, compared as a size is kept: against
/// the screen's size in logical pixels, rounded to a whole one as a kept
/// size is. At a fractional scale a window exactly as large as its screen
/// is kept a fraction of a pixel larger than the screen's logical size,
/// and rounding keeps the order, so every window no larger than its screen
/// fits, at any scale.
fn fits_within(size: UVec2, screen: &HostScreen) -> bool {
    let logical = (screen.pixels.as_dvec2() / screen.scale).round();
    size.as_dvec2().cmple(logical).all()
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
    plan_reaching(saved, kind, screens, primary, screens)
}

/// As [`plan`], choosing among `screens` alone, with the title bar counted
/// as reached on any of `listed`: every screen listed now, of which
/// `screens` may leave some out. A screen left out of the choosing is still
/// on the desk, and a window's title bar may stand on it.
pub(crate) fn plan_reaching(
    saved: &Arrangements,
    kind: HostKind,
    screens: &[HostScreen],
    primary: Option<usize>,
    listed: &[HostScreen],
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
            if title_bar_reached(unit, frame, listed) && fits_within(own.size, target) {
                return OpeningPlan {
                    size: own.size,
                    placing: Placing::At(placed_on(unit, frame.origin, own.size, target)),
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
        // where a first run would be.
        let first_run_maximised =
            unit.is_none() && !as_saved && opening_for(logical(target)) == Opening::Maximised;
        // On a Mac the shift comes after the cut.
        let placing = match (unit, centred(target, size)) {
            (Some(unit), Placing::At(corner)) => Placing::At(placed_on(unit, corner, size, target)),
            (_, placing) => placing,
        };
        return OpeningPlan {
            size,
            placing,
            maximised: own.maximised,
            first_run_maximised,
            fullscreen: own.fullscreen,
            screen: Some(kept),
            as_saved,
            own: Some(index),
        };
    }
    // No connected screen is arranged: the primary one, from the
    // arrangement used last, as a first run would open there.
    let size = cut_to(unplaced.size, first);
    let placing = centred(first, size);
    // Maximised by the screen the window opens on, where the game puts it
    // there; where the window manager does, under X11 with none of
    // `screens` the primary one, as a first run with no primary screen is.
    let first_run = match placing {
        Placing::At(_) | Placing::CentredOnPrimary => Some(opening_for(logical(first))),
        Placing::Left => opening_on(None, &screens.iter().map(logical).collect::<Vec<_>>()),
    };
    OpeningPlan {
        size,
        placing,
        first_run_maximised: first_run == Some(Opening::Maximised),
        screen: Some(mark(first)),
        as_saved: false,
        ..unplaced
    }
}

/// Which of `screens` to keep as the screen of a window whose frame's
/// corner is at `corner`, in `unit`, and whose inside is `size` logical
/// pixels, read at a scale of `scale`: the one holding most of that frame,
/// the first listed of equals, or `None` where no screen holds any of the
/// window. See the module docs. A window the system still draws at the
/// scale of a screen it is leaving is measured as it is drawn now.
pub(crate) fn screen_to_keep(
    unit: DesktopUnit,
    corner: IVec2,
    size: UVec2,
    scale: f64,
    screens: &[HostScreen],
) -> Option<usize> {
    index_holding_most(unit, frame_of(unit, corner, size, scale), screens)
}

/// The scale the ordinary window of `plan` is drawn at once it stands on
/// its screen: that of the screen the plan chose, or, where it chose none,
/// the largest of `screens`, on any of which the desktop may put it.
/// `None` where it chose none and none is listed.
pub(crate) fn scale_of(plan: &OpeningPlan, screens: &[HostScreen]) -> Option<f64> {
    plan.screen
        .map(ScreenMark::scale)
        .or_else(|| screens.iter().map(|screen| screen.scale).reduce(f64::max))
}

/// How many pixels along each side the ordinary window of `plan` comes to
/// at `scale`.
pub(crate) fn pixels_at(plan: &OpeningPlan, scale: f64) -> UVec2 {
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

/// Where a window `size` logical pixels inside, planned with its frame's
/// corner at `corner` on `target`, is put, in `unit`: on a Mac shifted
/// within `target` ([`within_screen`]), and elsewhere where it was planned.
/// See the module docs.
fn placed_on(unit: DesktopUnit, corner: IVec2, size: UVec2, target: &HostScreen) -> IVec2 {
    match unit {
        DesktopUnit::Points => within_screen(corner, size, target),
        DesktopUnit::Pixels => corner,
    }
}

/// `corner`, the frame's corner of a Mac window `size` points inside, moved
/// as little as it takes for the whole frame, its title bar
/// ([`MAC_TITLE_BAR`]) included, to lie within `screen`: a shift each way
/// the frame overhangs, never a resize. A frame taller or wider than the
/// screen has its corner at the screen's, so that its title bar is on it.
fn within_screen(corner: IVec2, size: UVec2, screen: &HostScreen) -> IVec2 {
    let on = span(DesktopUnit::Points, screen);
    let frame = size.as_ivec2() + IVec2::new(0, MAC_TITLE_BAR);
    corner.min(on.origin + on.size - frame).max(on.origin)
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
            over_filling: false,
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
    /// frame's corner and the inside's size. A window lying half and half
    /// across two unlike screens is where it matters: the system's own
    /// answer goes by the whole frame, which is wider than the inside the
    /// game keeps, and for a few pixels either side of the middle the two
    /// would name different screens.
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

    /// At the scales laptops and monitors are commonly set to under
    /// Windows, 125% and 150%, the frame is the inside's size times the
    /// scale, rounded, and that is what decides which of two screens holds
    /// the window.
    #[test]
    fn at_125_or_150_percent_the_frame_in_pixels_decides_the_screen() {
        let laptop_and_monitor = [
            screen((0, 0), (1920, 1200), 1.25),
            screen((1920, 0), (3840, 2160), 1.5),
        ];
        let keep = |x: i32, size: (u32, u32), scale: f64| {
            let corner = IVec2::new(x, 100);
            let size = UVec2::new(size.0, size.1);
            screen_to_keep(
                DesktopUnit::Pixels,
                corner,
                size,
                scale,
                &laptop_and_monitor,
            )
        };
        // 1200x800 at 150% is 1800x1200 pixels: from 1900, 20 of them
        // across are on the laptop and 1780 on the monitor.
        assert_eq!(keep(1900, (1200, 800), 1.5), Some(1));
        // From 1100 the scale decides. At 125% the frame is 1500x1000, with
        // 820 by 1000 pixels on the laptop and 680 by 1000 on the monitor;
        // at 150% it is 1800x1200, with 820 by 1100 on the laptop, whose
        // screen ends at 1200, and 980 by 1200 on the monitor.
        assert_eq!(keep(1100, (1200, 800), 1.25), Some(0));
        assert_eq!(keep(1100, (1200, 800), 1.5), Some(1));
        // The pixels are rounded, not cut: 1043x600 at 150% is 1565x900,
        // wholly within both screens' height, so from 1138 the monitor
        // holds 783 columns of it against the laptop's 782. Cut to 1564
        // the two would hold 782 each, and the laptop, listed first, would
        // be kept. From 1137 the laptop holds 783.
        assert_eq!(keep(1138, (1043, 600), 1.5), Some(1));
        assert_eq!(keep(1137, (1043, 600), 1.5), Some(0));
    }

    /// The title bar's limits, each at its edge and one past it, on a
    /// screen that is otherwise the saved one.
    #[test]
    fn a_title_bar_that_cannot_be_reached_drops_the_place() {
        let hd = [screen((0, 0), (1920, 1080), 1.0)];
        let as_saved = |x, y| {
            let saved = one(
                ScreenKind::Placed,
                &hd[0],
                (1200, 800),
                Some((x, y)),
                (false, false),
            );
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
            let saved = one(
                ScreenKind::Placed,
                &scaled[0],
                (1200, 800),
                Some((x, y)),
                (false, false),
            );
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
            let saved = one(
                ScreenKind::Placed,
                &laptop[0],
                (1200, 800),
                Some((x, y)),
                (false, false),
            );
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
        let across = one(
            ScreenKind::Placed,
            &stacked[0],
            (1200, 1000),
            Some((100, -300)),
            (false, false),
        );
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
        let flagged = one(
            ScreenKind::Placed,
            &one_screen,
            (1200, 800),
            Some((100, 100)),
            (true, true),
        );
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

    /// The scale a plan's window is drawn at on its screen is that
    /// screen's, and where the plan chose no screen the largest listed, on
    /// any of which the desktop may put it.
    #[test]
    fn a_plans_window_is_counted_at_its_screens_scale() {
        let dense = [
            screen((0, 0), (5760, 3240), 3.0),
            screen((5760, 0), (1920, 1080), 1.0),
        ];
        // Under X11, on the primary screen whichever that is.
        let large = one(
            ScreenKind::X11,
            &dense[0],
            (8192, 8192),
            None,
            (false, false),
        );
        let on_the_dense = plan(&large, HostKind::Centred, &dense, Some(0));
        assert!(on_the_dense.as_saved);
        assert_eq!(scale_of(&on_the_dense, &dense), Some(3.0));
        assert_eq!(pixels_at(&on_the_dense, 3.0), UVec2::splat(24_576));
        // Under Wayland no screen is chosen: the largest scale listed.
        let unplaced = plan(&large, HostKind::Unplaced, &dense, Some(1));
        assert_eq!(unplaced.screen, None);
        assert_eq!(scale_of(&unplaced, &dense), Some(3.0));
        assert_eq!(scale_of(&unplaced, &dense[1..]), Some(1.0));
        assert_eq!(scale_of(&unplaced, &[]), None);
        // A plan that cut the window for its screen is counted as cut.
        let cut = plan(&large, HostKind::Centred, &dense, Some(1));
        assert!(!cut.as_saved);
        assert_eq!(scale_of(&cut, &dense), Some(1.0));
        assert_eq!(pixels_at(&cut, 1.0), UVec2::new(1920, 920));
        assert_eq!(pixels_at(&cut, 3.0), UVec2::new(5760, 2760));
        // A monitor's own window that fits it is counted at the monitor's
        // scale, though it is made on a laptop's screen at a scale of 3:
        // at that scale it would be 23,040 pixels across.
        let monitor = screen((0, 0), (7680, 4320), 1.0);
        let laptop = screen((7680, 0), (5760, 3240), 3.0);
        let own = one(
            ScreenKind::Placed,
            &monitor,
            (7680, 4000),
            Some((0, 100)),
            (false, false),
        );
        let on_the_monitor = plan(&own, WINDOWS, &[laptop, monitor], Some(0));
        assert!(on_the_monitor.as_saved);
        assert_eq!(scale_of(&on_the_monitor, &[laptop, monitor]), Some(1.0));
        assert_eq!(pixels_at(&on_the_monitor, 1.0), UVec2::new(7680, 4000));
        assert_eq!(pixels_at(&on_the_monitor, 3.0), UVec2::new(23_040, 12_000));
    }

    /// A reading keeps only the screens within the document's bounds, here
    /// leaving out one of 0 by 0 pixels listed first, and the primary
    /// screen stays the same screen in the list that is left: listed after
    /// the one left out, it is found one place earlier, and left out
    /// itself, there is none. The window's own screen is none where it was
    /// left out, and a list of nothing else is no screen listed. Under X11,
    /// with the primary screen left out, the window is left where the
    /// platform puts it rather than centred on a primary screen of no size.
    #[test]
    fn a_reading_keeps_the_screens_within_the_bounds_and_its_primary_one() {
        let out = screen((-100, 0), (0, 0), 1.0);
        let a = screen((0, 0), (2560, 1440), 1.0);
        let b = screen((2560, 0), (1920, 1080), 1.0);
        let read = |screen: Option<HostScreen>, screens: Vec<HostScreen>, primary| {
            let reading = within_bounds(HostWindow {
                screen,
                screens,
                primary,
                ..super::super::track::testing::window_at((40, 40), (1200, 800))
            });
            (reading.screen, reading.screens, reading.primary)
        };
        assert_eq!(
            read(Some(a), vec![out, a, b], Some(2)),
            (Some(a), vec![a, b], Some(1)),
            "the primary listed after the one left out"
        );
        assert_eq!(
            read(Some(a), vec![out, a, b], Some(0)),
            (Some(a), vec![a, b], None),
            "the primary left out"
        );
        assert_eq!(
            read(Some(out), vec![out, a, b], Some(1)),
            (None, vec![a, b], Some(0)),
            "the window's own screen left out"
        );
        assert_eq!(
            read(Some(out), vec![out], Some(0)),
            (None, Vec::new(), None),
            "nothing left"
        );

        let first_run = Arrangements::default();
        let (_, screens, primary) = read(Some(a), vec![out, a, b], Some(0));
        let left_out = plan(&first_run, HostKind::Centred, &screens, primary);
        assert_eq!(left_out.placing, Placing::Left);
        // The control: the same list with the primary screen kept.
        let (_, screens, primary) = read(Some(a), vec![out, a, b], Some(1));
        let kept = plan(&first_run, HostKind::Centred, &screens, primary);
        assert_eq!(kept.placing, Placing::CentredOnPrimary);
    }

    /// Leaving a screen out of a list leaves out every screen alike it, and
    /// the primary screen stays the same screen in the list that is left,
    /// or is none where it was left out.
    #[test]
    fn leaving_a_screen_out_leaves_out_those_alike_it() {
        let a = screen((0, 0), (2560, 1440), 1.0);
        let b = screen((2560, 0), (1920, 1080), 1.0);
        let alike_a = screen((4480, 0), (2560, 1440), 1.0);
        let screens = [a, b, alike_a];
        let a_mark = mark(&a);
        assert_eq!(leaving_out(&screens, Some(1), a_mark), (vec![b], Some(0)));
        assert_eq!(leaving_out(&screens, Some(2), a_mark), (vec![b], None));
        assert_eq!(
            leaving_out(&screens, None, mark(&b)),
            (vec![a, alike_a], None)
        );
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
                    over_filling: false,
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
        assert_eq!(
            (planned.size, planned.maximised),
            (UVec2::new(1200, 700), false)
        );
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

        // Left on the third of three, with two of them connected: the last
        // of those two, not the first.
        let third = screen((3840, 0), (1920, 1080), 1.0);
        let arrangements = arranged(
            ScreenKind::Placed,
            &[Left {
                on: third,
                turn: 2,
                window: ((1200, 700), Some((100, 100))),
                states: (false, false),
            }],
        );
        let planned = plan(&arrangements, WINDOWS, &[left_one, right_one], Some(0));
        assert_eq!(planned.placing, Placing::At(IVec2::new(2020, 100)));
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

    /// A window as large as its screen fits it at any scale, and one
    /// logical pixel larger does not. A size is kept rounded to a whole
    /// logical pixel, so a window as wide as a 2560-pixel screen at 150% is
    /// kept as 1707 (2560 / 1.5 is 1706.67), which is 2560.5 again at that
    /// scale; at 125% one as wide as 1366 pixels is kept as 1093, at 175%
    /// one as wide as 2880 as 1646, and at 225% one as wide as 3840 as
    /// 1707. Each of these fits, as does a window as tall as its screen.
    #[test]
    fn a_window_as_large_as_its_screen_fits_at_any_scale() {
        for (pixels, scale, (width, height)) in [
            ((1366, 768), 1.25, (1093, 614)),
            ((2560, 1600), 1.5, (1707, 1067)),
            ((2560, 1440), 1.5, (1707, 960)),
            ((2880, 1800), 1.75, (1646, 1029)),
            ((3840, 2160), 2.25, (1707, 960)),
            ((2560, 1440), 1.0, (2560, 1440)),
            ((3420, 2214), 2.0, (1710, 1107)),
        ] {
            let small = screen((0, 0), pixels, scale);
            for (size, fits) in [
                ((width, height), true),
                ((width + 1, height), false),
                ((width, height + 1), false),
            ] {
                let arrangements = arranged(
                    ScreenKind::Placed,
                    &[Left {
                        on: small,
                        turn: 0,
                        window: (size, Some((0, 0))),
                        states: (false, false),
                    }],
                );
                let planned = plan(&arrangements, WINDOWS, &[small], Some(0));
                assert_eq!(planned.as_saved, fits, "{pixels:?} at {scale}: {size:?}");
            }
        }
    }

    /// On a Mac a screen's own window that lies partly beyond that screen,
    /// its title bar counted, is shifted within it as little as it takes:
    /// each way it overhangs, and never resized. One larger than its screen
    /// is cut and centred first and shifted after, which moves it only on a
    /// screen too short to hold it centred. A window lent by another
    /// screen's arrangement, which opens as a first run would, is not
    /// shifted. On Windows the same screens and window, at a scale of 1 so
    /// that pixels are the Mac's points, are planned where the window was
    /// left, and under X11 the plan asks for the primary screen's centre,
    /// as it did before.
    #[test]
    fn on_a_mac_a_window_partly_beyond_its_screen_is_shifted_within_it() {
        let laptop = screen((0, 0), (3420, 2214), 2.0);
        let above = screen((-105, -1080), (1920, 1080), 1.0);
        let beside = screen((1710, 0), (1920, 1080), 1.0);
        let short = screen((0, 0), (1024, 640), 1.0);
        let at_one = |screen: HostScreen| HostScreen {
            pixels: (screen.pixels.as_dvec2() / screen.scale).round().as_uvec2(),
            scale: 1.0,
            ..screen
        };
        let planned = |kind: HostKind, on: HostScreen, listed: &[HostScreen], window| {
            let arrangements = arranged(
                ScreenKind::Placed,
                &[Left {
                    on,
                    turn: 0,
                    window,
                    states: (false, false),
                }],
            );
            plan(&arrangements, kind, listed, Some(0))
        };
        // The screen the window was left on, the screens listed, its size
        // and place from that screen's corner, and its frame's corner as it
        // was left and as a Mac puts it.
        let cases = [
            // 624 of its 932 points on the monitor above, the rest on the
            // laptop's screen: up by the 308 below the monitor, its title
            // bar 148 below the monitor's top.
            (
                above,
                vec![laptop, above],
                (1040, 900),
                (688, 456),
                (583, -624),
                (583, -932),
            ),
            // Mostly on the laptop's screen, its top 200 above it: down.
            (
                laptop,
                vec![laptop, above],
                (1000, 700),
                (300, -200),
                (300, -200),
                (300, 0),
            ),
            // Side by side, over the right edge and over the left.
            (
                laptop,
                vec![laptop, beside],
                (1000, 600),
                (1000, 100),
                (1000, 100),
                (710, 100),
            ),
            (
                beside,
                vec![laptop, beside],
                (1000, 600),
                (-210, 100),
                (1500, 100),
                (1710, 100),
            ),
            // Past the bottom edge of the one screen.
            (
                laptop,
                vec![laptop],
                (1000, 700),
                (100, 500),
                (100, 500),
                (100, 375),
            ),
            // An inside that fits, in a frame 25 taller than the screen:
            // the title bar at the screen's top.
            (
                laptop,
                vec![laptop],
                (1200, 1100),
                (100, 5),
                (100, 5),
                (100, 0),
            ),
            // Wholly within: as it was.
            (
                laptop,
                vec![laptop],
                (1200, 700),
                (100, 80),
                (100, 80),
                (100, 80),
            ),
        ];
        for (on, listed, size, place, left, shifted) in cases {
            let window = (size, Some(place));
            let mac = planned(MAC, on, &listed, window);
            assert_eq!(mac.placing, Placing::At(IVec2::from(shifted)), "{left:?}");
            assert_eq!(mac.size, UVec2::from(size));
            assert_eq!((mac.own, mac.screen), (Some(0), Some(mark(&on))));
            assert!(mac.as_saved);

            let flat: Vec<HostScreen> = listed.iter().copied().map(at_one).collect();
            let windows = planned(WINDOWS, at_one(on), &flat, window);
            assert_eq!(windows.placing, Placing::At(IVec2::from(left)), "{left:?}");
            assert_eq!(windows.size, UVec2::from(size));
        }

        // Larger than its screen: cut and centred, then shifted, which on
        // the laptop's screen leaves it where the centring put it.
        let window = ((1800, 1200), Some((300, 400)));
        let cut = UVec2::new(1710, 947);
        let mac = planned(MAC, laptop, &[laptop], window);
        assert_eq!(
            (mac.size, mac.placing),
            (cut, Placing::At(IVec2::new(0, 80)))
        );
        assert_eq!(
            mac.placing,
            Placing::At(centred_on(DesktopUnit::Points, &laptop, cut))
        );
        assert!(!mac.as_saved);
        let windows = planned(WINDOWS, at_one(laptop), &[at_one(laptop)], window);
        assert_eq!(
            (windows.size, windows.placing),
            (cut, Placing::At(IVec2::new(0, 80)))
        );
        // On a screen 640 tall, cut to the window's least height and
        // centred 20 from the top, the frame's 632 overhangs by 12: up 12.
        let window = ((1200, 800), Some((0, 0)));
        let least = UVec2::new(MIN_WINDOW_WIDTH, MIN_WINDOW_HEIGHT);
        let mac = planned(MAC, short, &[short], window);
        assert_eq!(
            (mac.size, mac.placing),
            (least, Placing::At(IVec2::new(0, 8)))
        );
        let windows = planned(WINDOWS, short, &[short], window);
        assert_eq!(
            (windows.size, windows.placing),
            (least, Placing::At(IVec2::new(0, 20)))
        );
        // The same window left on the laptop's screen, which is away, is
        // lent to the short screen as a first run would open there: cut
        // and centred the same, and not shifted.
        for kind in [MAC, WINDOWS] {
            let lent = planned(kind, laptop, &[short], window);
            assert_eq!(
                (lent.size, lent.placing, lent.own, lent.as_saved),
                (least, Placing::At(IVec2::new(0, 20)), None, false),
                "{kind:?}"
            );
        }

        // Under X11 the window asks for the primary screen's centre.
        let arrangements = arranged(
            ScreenKind::X11,
            &[Left {
                on: laptop,
                turn: 0,
                window: ((1040, 900), None),
                states: (false, false),
            }],
        );
        let x11 = plan(&arrangements, HostKind::Centred, &[laptop, above], Some(0));
        assert_eq!(
            (x11.size, x11.placing),
            (UVec2::new(1040, 900), Placing::CentredOnPrimary)
        );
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

    /// Under X11, where no screen listed has an arrangement of its own and
    /// the one used last is borrowed, the window is maximised as a first run
    /// is: by the primary screen where one is named, since the game asks
    /// for its centre, and where none is, only where every screen is short
    /// of room, since the window manager puts the window where it will.
    #[test]
    fn under_x11_a_borrowed_window_is_maximised_as_a_first_run_is() {
        let short = screen((0, 0), (1366, 768), 1.0);
        let also_short = screen((1366, 0), (1280, 800), 1.0);
        let roomy = screen((1366, 0), (2560, 1440), 1.0);
        let elsewhere = screen((0, 0), (3840, 2160), 1.0);
        let arrangements = arranged(
            ScreenKind::X11,
            &[Left {
                on: elsewhere,
                turn: 0,
                window: ((1800, 1000), None),
                states: (false, false),
            }],
        );

        // A short primary screen named beside a roomy one.
        let planned = plan(&arrangements, HostKind::Centred, &[short, roomy], Some(0));
        assert_eq!(
            (planned.placing, planned.screen),
            (Placing::CentredOnPrimary, Some(mark(&short)))
        );
        assert!(planned.first_run_maximised);

        // No primary screen, and every screen short.
        let planned = plan(&arrangements, HostKind::Centred, &[short, also_short], None);
        assert_eq!(planned.placing, Placing::Left);
        assert!(planned.first_run_maximised);

        // No primary screen, the first short and the other roomy.
        let planned = plan(&arrangements, HostKind::Centred, &[short, roomy], None);
        assert_eq!(
            (planned.placing, planned.screen),
            (Placing::Left, Some(mark(&short)))
        );
        assert!(!planned.first_run_maximised);
    }
}
