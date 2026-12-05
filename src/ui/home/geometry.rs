//! Where Home's diamond and its marimba stand, for a window of any size.
//!
//! Home is centred, as it has always been: its panel stands in the middle
//! of the window at its own size, whatever the window does. Two things
//! answer to the window's size, and [`home_layout`] decides both as a pure
//! function of it:
//!
//! * **The diamond** behind the panel is world-space decoration, drawn by
//!   the main camera. It stays at its own size down to a window about
//!   709 px tall, and in a shorter one shrinks through the camera's zoom
//!   ([`HomeLayout::framing`]) until its corners stay [`EDGE`] inside the
//!   window - but never below the panel's own height, so it still frames
//!   the panel. It never grows past its own size.
//! * **The hidden marimba** stands under the panel where it always has
//!   beside the panel and the diamond: its bars 17.7 px under the
//!   diamond's bottom corner, which is where the opening window draws them
//!   (measured under `bevy_ui`'s layout on 2026-11-27). The panel and the
//!   diamond are centred on the window, so in a taller window the three
//!   move together, and the marimba keeps that place in every window whose
//!   bottom leaves its bars [`EDGE`] below them there: every window at
//!   least 848 px tall, where they stand 12 px or more above the window's
//!   bottom. [`home_layout`] works that out from where the bars are drawn
//!   in the instrument ([`MARIMBA_DRAWN_INSET`]), not from the instrument's
//!   node, which draws nothing. In a shorter window its bars would come
//!   closer to the bottom edge than that, so there it stands upright beside
//!   the panel instead, on the right, its bars [`UPRIGHT_GAP`] clear of the
//!   panel or of the diamond's right corner, whichever reaches further: its
//!   low bars at the bottom, the way the upright instrument would stand,
//!   and centred on the panel. A maximised 1440x900 Mac on macOS 26 is such
//!   a window - 1440x844, under a 24 pt menu bar and a 32 pt title bar - and
//!   shows it upright beside the panel; before macOS 26, whose title bar
//!   was 28 pt, it was 1440x848 and kept the opening window's place. The
//!   tests hold the switch to 848 px exactly, and the inset to what
//!   `bevy_ui` lays out.
//!
//! One thing answers to the window's corner instead, and `bevy_ui` places
//! it without [`home_layout`]: **the version line**, which says which build
//! is running so that a bug report can name it. It stands in the window's
//! bottom-left corner, [`EDGE`] in from both edges, out of the flow the
//! panel is centred in, so nothing else on Home moves for it. The corner is
//! empty at every size. The right-hand one is not chosen because a page
//! that embeds the browser build may draw a control of its own there:
//! itch.io has a setting that shows a fullscreen button on a game embedded
//! in its page, and says the button is overlaid at the bottom right, which
//! was read from its own account of that setting on 2026-11-30 and not
//! measured against this game's frame.
//!
//! Two things round that corner off: the page the browser build runs in
//! clips its canvas to a radius of up to 0.65rem, 10.4 px at the usual
//! 16 px root size (`.canvas-frame` in `web/styles.css`), and a macOS window
//! has rounded corners of its own. A corner of radius r hides nothing that
//! lies about 0.29 r or more in from both of its edges, 3 px for the page's
//! largest, and the line starts [`EDGE`] in from both. A page too small for
//! the game draws it scaled down, and the line's inset with it, so that
//! radius could reach the line only with the game drawn at less than about
//! a quarter of its size. The line was seen whole in a Chromium browser on
//! 2026-11-30 at four page sizes, the largest radius and a page drawn at
//! about half size among them. It was seen whole in a macOS window too, on
//! 2026-12-05, on macOS 26.6.2, where the corner's curve takes up about
//! 18 px of each edge: a corner would have to be rounder than about 41 px
//! to reach the line.
//!
//! What comes nearest the line is the panel. In a window under 614 px tall
//! the panel's foot comes down level with the line, and under 638 px within
//! [`EDGE`] of it; at the 1040 px minimum width the panel's left edge is
//! 225 px from the window's, 213 px from where the line starts. So the line
//! has room for 23 characters, which keep [`EDGE`] clear of the panel there
//! as one more would not: `Version`, a space and a version of 15, where
//! `1.0.0-rc.1` is 10. The marimba's lowest bar is the next nearest, level
//! with the line in windows 848 to 881 px tall and 368.5 px from the
//! window's left edge at the minimum width. The diamond's bottom corner
//! ends above the line at every size, by a fraction of a pixel in the
//! smallest window, and it is in the middle of the window, 315 px past
//! where a line of that length ends. The tests hold a line of that length
//! [`EDGE`] clear of all three at every size, hold the room to the
//! character, and fail on a version too long for it, so that one is found
//! by `cargo test` and not on a screen.

use bevy::prelude::*;

use crate::app::visuals::WorldFraming;
#[cfg(test)]
use crate::ui::text_metrics::line_width;
use crate::ui::text_metrics::text_height;

/// The margin the diamond's corners keep from the window's edges, the
/// marimba's bars, under the panel, from its bottom, and the version line
/// from its left and bottom edges and from everything else on Home.
pub(super) const EDGE: f32 = 12.0;

/// The diamond: two squares turned on their corners, the orange frame and
/// the panel-coloured face inside it, both centred this far above the
/// window's centre, in world units.
pub(super) const DIAMOND_SIDE: f32 = 470.0;
pub(super) const DIAMOND_FACE_SIDE: f32 = 430.0;
pub(super) const DIAMOND_CENTER_Y: f32 = 10.0;
/// From the diamond's centre to any of its corners.
const DIAMOND_HALF_DIAGONAL: f32 = DIAMOND_SIDE * std::f32::consts::FRAC_1_SQRT_2;

/// The panel and what it holds, top to bottom: the title, the tagline with
/// its margin below, the four menu buttons and the subtitle with its margin
/// above, with the panel's gap between each two and its padding and border
/// around them. Its height is these added up; a test lays the real panel
/// out and holds the sum to it.
pub(super) const PANEL_WIDTH: f32 = 590.0;
pub(super) const PANEL_PADDING: Vec2 = Vec2::new(54.0, 46.0);
pub(super) const PANEL_BORDER: f32 = 2.0;
pub(super) const PANEL_GAP: f32 = 16.0;
pub(super) const TITLE_SIZE: f32 = 68.0;
pub(super) const TAGLINE_SIZE: f32 = 15.0;
pub(super) const TAGLINE_MARGIN_BELOW: f32 = 20.0;
pub(super) const SUBTITLE_SIZE: f32 = 14.0;
pub(super) const SUBTITLE_MARGIN_ABOVE: f32 = 12.0;
/// The version line's size: the smallest the game sets text at, since the
/// line is secondary by its colour and its corner.
pub(super) const VERSION_SIZE: f32 = 14.0;
/// The longest version line Home has room for, in characters; the module
/// docs say what sets it. One more would come closer than [`EDGE`] to the
/// panel in the smallest window.
#[cfg(test)]
pub(super) const VERSION_LINE_ROOM: usize = 23;
/// Each menu button's height, from `ui::widgets`.
const MENU_BUTTON_HEIGHT: f32 = 54.0;
const MENU_BUTTONS: usize = 4;
pub(super) const PANEL_HEIGHT: f32 = 2.0 * (PANEL_PADDING.y + PANEL_BORDER)
    + text_height(1, TITLE_SIZE)
    + text_height(1, TAGLINE_SIZE)
    + TAGLINE_MARGIN_BELOW
    + MENU_BUTTONS as f32 * MENU_BUTTON_HEIGHT
    + SUBTITLE_MARGIN_ABOVE
    + text_height(1, SUBTITLE_SIZE)
    + (MENU_BUTTONS + 2) as f32 * PANEL_GAP;

/// The marimba's node, standing under the panel: its length across the
/// window and its depth. Upright, the two lengths swap.
pub(super) const MARIMBA_LENGTH: f32 = 350.0;
pub(super) const MARIMBA_DEPTH: f32 = 92.0;
/// Its bars, one to a note.
pub(super) const HOME_MARIMBA_BAR_COUNT: usize = 11;
/// A bar's breadth, and its length: the lowest bar's, less this much for
/// each step up the scale.
pub(super) const BAR_BREADTH: f32 = 23.0;
pub(super) const LOWEST_BAR_LENGTH: f32 = 72.0;
pub(super) const BAR_LENGTH_STEP: f32 = 3.2;
/// The gap between two bars, and the node's padding around them: along
/// the instrument, and across it.
pub(super) const BAR_GAP: f32 = 5.0;
pub(super) const PADDING_ALONG: f32 = 9.0;
pub(super) const PADDING_ACROSS: f32 = 8.0;
/// How far inside the node, across the instrument, its bars are drawn:
/// the node centres them, and the lowest bar is the longest. So under the
/// panel the bars start this far below the node's top and end this far
/// above its bottom, and upright this far in from its sides.
pub(super) const MARIMBA_DRAWN_INSET: f32 = (MARIMBA_DEPTH - LOWEST_BAR_LENGTH) / 2.0;
const _: () = assert!(
    MARIMBA_DRAWN_INSET >= PADDING_ACROSS,
    "the lowest bar fits inside the padding, so the node centres it"
);
/// Under the panel, how far below the window's centre the node's top
/// stands: where the opening window has always put it, 780 px down a
/// 900 px window.
const UNDER_PANEL_TOP: f32 = 330.0;
/// Upright, the gap between its bars and whatever of the panel and the
/// diamond reaches further towards it: enough that the instrument reads as
/// standing beside the panel rather than against its border.
pub(super) const UPRIGHT_GAP: f32 = 38.0;

/// Where the marimba stands, and its node's top-left corner there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum MarimbaStance {
    /// Across the window under the panel, as in the opening window.
    UnderPanel(Vec2),
    /// Upright beside the panel.
    Upright(Vec2),
}

impl MarimbaStance {
    /// The node's top-left corner, in logical pixels from the window's
    /// top-left.
    pub(super) fn top_left(self) -> Vec2 {
        match self {
            Self::UnderPanel(top_left) | Self::Upright(top_left) => top_left,
        }
    }
}

/// Where Home's diamond and marimba stand in one window; every length in
/// logical pixels from the window's top-left.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct HomeLayout {
    /// The size laid out for: the window's, raised to the minimum.
    pub(super) window: Vec2,
    /// How large the diamond is drawn against its own size.
    pub(super) zoom: f32,
    pub(super) marimba: MarimbaStance,
}

/// Lays Home out for a window of `window` logical pixels, which the caller
/// has already raised to the minimum with `WindowSize::layout`.
pub(super) fn home_layout(window: Vec2) -> HomeLayout {
    let corners_inside = (window.y / 2.0 - EDGE) / (DIAMOND_HALF_DIAGONAL + DIAMOND_CENTER_Y);
    let zoom = corners_inside.clamp(PANEL_HEIGHT / (2.0 * DIAMOND_HALF_DIAGONAL), 1.0);
    let centre = window / 2.0;
    let under_panel = Vec2::new(centre.x - MARIMBA_LENGTH / 2.0, centre.y + UNDER_PANEL_TOP);
    let bars_bottom = under_panel.y + MARIMBA_DEPTH - MARIMBA_DRAWN_INSET;
    let marimba = if bars_bottom + EDGE <= window.y {
        MarimbaStance::UnderPanel(under_panel)
    } else {
        let reach = (PANEL_WIDTH / 2.0).max(DIAMOND_HALF_DIAGONAL * zoom);
        MarimbaStance::Upright(Vec2::new(
            centre.x + reach + UPRIGHT_GAP - MARIMBA_DRAWN_INSET,
            centre.y - MARIMBA_LENGTH / 2.0,
        ))
    };
    HomeLayout {
        window,
        zoom,
        marimba,
    }
}

impl HomeLayout {
    /// The main camera's framing: the diamond at its zoom, about the
    /// world's origin, which the window's centre stays on.
    pub(super) fn framing(&self) -> WorldFraming {
        WorldFraming {
            zoom: self.zoom,
            center: Vec2::ZERO,
        }
    }

    /// The marimba node's box, in logical pixels from the window's
    /// top-left. It draws nothing, but it is a node, so it must not cover
    /// a button.
    #[cfg(test)]
    pub(super) fn marimba_rect(&self) -> Rect {
        let top_left = self.marimba.top_left();
        let size = match self.marimba {
            MarimbaStance::UnderPanel(_) => Vec2::new(MARIMBA_LENGTH, MARIMBA_DEPTH),
            MarimbaStance::Upright(_) => Vec2::new(MARIMBA_DEPTH, MARIMBA_LENGTH),
        };
        Rect::from_corners(top_left, top_left + size)
    }

    /// The box the marimba's bars are drawn in: its node's, less
    /// [`MARIMBA_DRAWN_INSET`] across the instrument and, along it, the
    /// room its row of bars leaves at each end.
    #[cfg(test)]
    pub(super) fn marimba_bars_rect(&self) -> Rect {
        let bars = HOME_MARIMBA_BAR_COUNT as f32;
        let along = (MARIMBA_LENGTH - bars * BAR_BREADTH - (bars - 1.0) * BAR_GAP) / 2.0;
        let inset = match self.marimba {
            MarimbaStance::UnderPanel(_) => Vec2::new(along, MARIMBA_DRAWN_INSET),
            MarimbaStance::Upright(_) => Vec2::new(MARIMBA_DRAWN_INSET, along),
        };
        let node = self.marimba_rect();
        Rect::from_corners(node.min + inset, node.max - inset)
    }

    /// The panel's box: centred in the window at its own size.
    #[cfg(test)]
    pub(super) fn panel_rect(&self) -> Rect {
        Rect::from_center_size(self.window / 2.0, Vec2::new(PANEL_WIDTH, PANEL_HEIGHT))
    }

    /// The box around the diamond's four corners, where it is drawn.
    #[cfg(test)]
    pub(super) fn diamond_rect(&self) -> Rect {
        let reach = DIAMOND_HALF_DIAGONAL * self.zoom;
        let centre = self.window / 2.0 - Vec2::new(0.0, DIAMOND_CENTER_Y * self.zoom);
        Rect::from_center_half_size(centre, Vec2::splat(reach))
    }

    /// The box of a version line `chars` characters long: [`EDGE`] in from
    /// the window's left and bottom edges, one line of [`VERSION_SIZE`].
    #[cfg(test)]
    pub(super) fn version_rect(&self, chars: usize) -> Rect {
        let size = Vec2::new(
            line_width(chars, VERSION_SIZE),
            text_height(1, VERSION_SIZE),
        );
        let min = Vec2::new(EDGE, self.window.y - EDGE - size.y);
        Rect::from_corners(min, min + size)
    }

    /// Whether the marimba's bars meet the diamond itself rather than only
    /// the box around it.
    #[cfg(test)]
    pub(super) fn marimba_meets_the_diamond(&self) -> bool {
        self.meets_the_diamond(self.marimba_bars_rect())
    }

    /// Whether `rect` meets the diamond itself rather than only the box
    /// around it: the diamond is a square turned on its corners, so the
    /// point of a box nearest the diamond's centre is inside it exactly
    /// when its distance in x and y, added, is under the half-diagonal.
    #[cfg(test)]
    pub(super) fn meets_the_diamond(&self, rect: Rect) -> bool {
        let diamond = self.diamond_rect();
        let centre = diamond.center();
        let nearest = centre.clamp(rect.min, rect.max);
        let reach = (nearest - centre).abs();
        reach.x + reach.y < DIAMOND_HALF_DIAGONAL * self.zoom
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::visuals::{WindowSize, layout_sweep};

    /// In the opening window Home is what it always was: the diamond at its
    /// own size about the origin, and the marimba under the panel, where it
    /// was always spawned, its bars 17.7 px under the diamond's bottom
    /// corner.
    #[test]
    fn the_opening_window_keeps_homes_diamond_and_marimba_as_they_were() {
        let opening = home_layout(WindowSize::OPENING.0);
        assert_eq!(opening.zoom, 1.0);
        assert_eq!(opening.framing(), WorldFraming::IDENTITY);
        assert_eq!(
            opening.marimba,
            MarimbaStance::UnderPanel(Vec2::new(345.0, 780.0))
        );
        assert_eq!(
            opening.marimba_rect(),
            Rect::new(345.0, 780.0, 695.0, 872.0)
        );
        assert_eq!(
            opening.marimba_bars_rect(),
            Rect::new(368.5, 790.0, 671.5, 862.0)
        );
        let below_the_corner = opening.marimba_bars_rect().min.y - opening.diamond_rect().max.y;
        assert!(
            (17.6..17.7).contains(&below_the_corner),
            "{below_the_corner}"
        );
    }

    /// At every size the diamond's corners stand inside the window, and the
    /// diamond is never drawn smaller than the panel is tall, nor larger
    /// than its own size. The marimba's bars stand at least [`EDGE`] inside
    /// the window, clear of the panel and of the diamond, and its node clear
    /// of the panel. Under the panel it stands exactly where the opening
    /// window has it beside the panel and the diamond, which is in every
    /// window at least 848 px tall and in no other; upright, its bars stand
    /// [`UPRIGHT_GAP`] beside whichever of the two reaches further. Both
    /// stances occur.
    #[test]
    fn the_diamond_and_the_marimba_keep_inside_the_window_and_clear_of_the_panel() {
        let opening = home_layout(WindowSize::OPENING.0);
        let opening_place = opening.marimba_bars_rect().min - opening.window / 2.0;
        let mut stances = [false, false];
        for size in layout_sweep() {
            let layout = home_layout(size);
            let window = Rect::from_corners(Vec2::ZERO, size).inflate(-EDGE + 1e-3);
            let diamond = layout.diamond_rect();
            assert!(
                window.contains(diamond.min) && window.contains(diamond.max),
                "{size}: the diamond's corners {diamond:?}"
            );
            assert!(layout.zoom <= 1.0, "{size}");
            assert!(diamond.height() >= PANEL_HEIGHT - 1e-3, "{size}");
            let (node, bars, panel) = (
                layout.marimba_rect(),
                layout.marimba_bars_rect(),
                layout.panel_rect(),
            );
            assert!(
                window.contains(bars.min) && window.contains(bars.max),
                "{size}: the marimba's bars {bars:?}"
            );
            for (what, rect) in [("node", node), ("bars", bars)] {
                assert!(
                    rect.intersect(panel).is_empty(),
                    "{size}: the marimba's {what} {rect:?} meets the panel {panel:?}"
                );
            }
            assert!(
                !layout.marimba_meets_the_diamond(),
                "{size}: the marimba's bars {bars:?} meet the diamond {diamond:?}"
            );
            match layout.marimba {
                MarimbaStance::UnderPanel(_) => {
                    assert_eq!(layout.zoom, 1.0, "{size}: the diamond at its own size");
                    let place = bars.min - size / 2.0;
                    assert!(place.distance(opening_place) < 1e-3, "{size}: {place}");
                }
                MarimbaStance::Upright(_) => {
                    let reach = panel.max.x.max(diamond.max.x);
                    assert!((bars.min.x - reach - UPRIGHT_GAP).abs() < 1e-3, "{size}");
                    assert!((bars.center().y - panel.center().y).abs() < 1e-3, "{size}");
                }
            }
            let upright = matches!(layout.marimba, MarimbaStance::Upright(_));
            assert_eq!(upright, size.y < 848.0, "{size}");
            stances[usize::from(upright)] = true;
        }
        assert_eq!(stances, [true, true], "both stances occur");
    }

    /// The switch itself, a pixel either side of it, which the sweep's
    /// 20 px steps cannot pin: in a window 848 px tall the marimba stands
    /// under the panel with its bars exactly [`EDGE`] above the window's
    /// bottom, and in one 847 px tall it stands upright. The width does not
    /// matter, so three are tried.
    #[test]
    fn the_marimba_turns_upright_below_848_px_with_its_bars_12_px_up() {
        for width in [1040.0, 1440.0, 2560.0] {
            let at = home_layout(Vec2::new(width, 848.0));
            assert!(
                matches!(at.marimba, MarimbaStance::UnderPanel(_)),
                "{width}x848: {:?}",
                at.marimba
            );
            assert_eq!(848.0 - at.marimba_bars_rect().max.y, EDGE, "{width}x848");
            assert_eq!(EDGE, 12.0);
            let below = home_layout(Vec2::new(width, 847.0));
            assert!(
                matches!(below.marimba, MarimbaStance::Upright(_)),
                "{width}x847: {:?}",
                below.marimba
            );
        }
    }

    /// The diamond shrinks only in a window shorter than about 709 px, the
    /// height that holds it at its own size with its corners [`EDGE`]
    /// inside, to 0.84 of its size in the smallest.
    #[test]
    fn the_diamond_shrinks_only_in_a_shorter_window() {
        let smallest = home_layout(WindowSize::MINIMUM.0).zoom;
        assert!((0.835..0.845).contains(&smallest), "{smallest}");
        let full_size_from = 2.0 * (DIAMOND_HALF_DIAGONAL + DIAMOND_CENTER_Y + EDGE);
        assert_eq!(full_size_from.round(), 709.0, "{full_size_from}");
        for size in layout_sweep() {
            let zoom = home_layout(size).zoom;
            if size.y >= full_size_from {
                assert_eq!(zoom, 1.0, "{size}");
            } else {
                assert!(zoom < 1.0, "{size}");
            }
        }
    }

    /// At every size a version line as long as Home has room for, in the
    /// box [`HomeLayout::version_rect`] reckons for it, keeps [`EDGE`] clear
    /// of the panel, of the marimba's bars in either stance and of the
    /// diamond. The room is exact: in the smallest window one character more
    /// comes closer than that to the panel. And what says the line is clear
    /// of the diamond can say otherwise: at every size it finds the panel
    /// over the diamond, and a box just inside the diamond's bottom corner
    /// meeting it where one just below that corner does not. `ui::home`'s
    /// own tests hold the line `bevy_ui` draws to the box reckoned here.
    #[test]
    fn the_version_line_keeps_clear_of_the_panel_the_diamond_and_the_marimba() {
        for size in layout_sweep() {
            let layout = home_layout(size);
            assert!(
                layout.meets_the_diamond(layout.panel_rect()),
                "{size}: the panel stands over the diamond"
            );
            let diamond = layout.diamond_rect();
            let bottom_corner = Vec2::new(diamond.center().x, diamond.max.y);
            let beside = |offset: f32| {
                Rect::from_center_size(bottom_corner + Vec2::new(0.0, offset), Vec2::ONE)
            };
            assert!(layout.meets_the_diamond(beside(-2.0)), "{size}");
            assert!(!layout.meets_the_diamond(beside(2.0)), "{size}");
            let line = layout.version_rect(VERSION_LINE_ROOM);
            let kept = line.inflate(EDGE - 1e-3);
            for (what, rect) in [
                ("panel", layout.panel_rect()),
                ("marimba's bars", layout.marimba_bars_rect()),
            ] {
                assert!(
                    kept.intersect(rect).is_empty(),
                    "{size}: the version line {line:?} comes within {EDGE} px of the {what} \
                     {rect:?}"
                );
            }
            assert!(
                !layout.meets_the_diamond(kept),
                "{size}: the version line {line:?} comes within {EDGE} px of the diamond"
            );
        }
        let smallest = home_layout(WindowSize::MINIMUM.0);
        let longer = smallest
            .version_rect(VERSION_LINE_ROOM + 1)
            .inflate(EDGE - 1e-3);
        assert!(
            !longer.intersect(smallest.panel_rect()).is_empty(),
            "one more character has room too: {VERSION_LINE_ROOM} is not the room"
        );
    }

    /// A window below the minimum is laid out at it.
    #[test]
    fn a_window_below_the_minimum_is_laid_out_at_the_minimum() {
        assert_eq!(
            home_layout(WindowSize(Vec2::new(800.0, 480.0)).layout()),
            home_layout(WindowSize::MINIMUM.0)
        );
    }
}
