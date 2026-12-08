//! What the game keeps of its window between runs, and the document it is
//! kept in.
//!
//! The game keeps one **arrangement** of its window for each screen it has
//! been used on ([`Arrangements`]): the ordinary window - ordinary meaning
//! neither maximised, fullscreen nor minimised - by its size, and on a Mac
//! and on Windows its place measured from that screen's top-left corner;
//! and the two states, whether the window was maximised there and whether
//! it was fullscreen. A minimised window is never remembered as one.
//! Everything in it is a whole number or a flag: there is no name, model or
//! identifier of a monitor. A screen is known by its size in its own pixels
//! and its scale alone ([`ScreenMark`]). So two screens alike in both are
//! one screen to the game, on one desk or across two, and a monitor whose
//! resolution, scale, rotation or mirroring is changed is another screen
//! from then on.
//!
//! A screen the document holds is **known**, and **arranged** where it has
//! an arrangement there. With the arrangements it keeps the order in which
//! they were last used, and for each two screens which of them the player
//! chose while both were connected.
//!
//! # Which arrangement opens
//!
//! [`Arrangements::opens`] answers it for the screens listed at a start. Of
//! the connected screens that are arranged, those that another of them is
//! chosen over are set aside, and the one used last of the rest opens; where
//! that sets every one aside, as three screens chosen between two at a time
//! can, the one used last of them all. So between two screens the player
//! never used together, the one used last opens, and a screen that is
//! arranged always opens before one that is not. Where no connected screen
//! is arranged, the arrangement used last, of any kind, lends its size and
//! states to the primary screen ([`Opens::Lent`]). How either opens is
//! `super::fit`'s.
//!
//! A start that opens a screen from its own arrangement counts as a use of
//! it, for the order of use alone ([`Arrangements::started_on`]), so that a
//! desk the game opens on every day is not the one let go for want of room.
//!
//! # What a write does
//!
//! [`Arrangements::use_screen`] is the one way a write reaches the
//! document: the player's doing brought the window to rest on a screen, or
//! changed it at rest there. When to call it is `super::track`'s. The write
//! puts that screen's arrangement first in the order of use, also where it
//! comes out exactly as it was, and holds one of two things ([`Write`]):
//!
//! - an ordinary window come to rest: the arrangement becomes that window,
//!   with neither state;
//! - a state entered or left: the two states, over the arrangement's own
//!   ordinary window, or over the window the caller gives where the screen
//!   has none yet.
//!
//! A write also says which of the connected screens alike the window stood
//! on, counted from the left and then from the top, so that a start can
//! find the same one again. And it chooses: carrying the window to a screen
//! it did not last rest on chooses that screen over every other connected
//! at that moment, and any other use chooses it only over those connected
//! screens it has no choice with yet, so that it never turns a standing
//! choice round. A connected screen the document did not hold becomes
//! known then, without an arrangement, and a screen that is away is
//! neither chosen over nor under.
//!
//! On Linux there is no choosing. Under X11 an arrangement belongs to the
//! screen that is primary when it is written ([`ScreenKind::X11`]) as the
//! game reads the screens, which is the one that was primary at the start
//! until winit reads the list again (`super::track`). It keeps a flag of
//! its own, whether the window then stood on a screen alike the primary
//! one, which is all the opening needs to know whether the size fits.
//! Under Wayland the game can tell no screen from another, and keeps one
//! arrangement that belongs to none ([`ScreenKind::Wayland`]).
//! Each start takes for its own only an arrangement of its own kind; the
//! one used last lends its size and states to any.
//!
//! # The document
//!
//! ```json
//! {"version":1,"screens":[
//!  {"kind":"placed","width":3420,"height":2214,"scale":2000,"turn":0,
//!   "used":1,"size":[1280,800],"place":[215,153],"maximised":false,
//!   "fullscreen":false},
//!  {"kind":"placed","width":2560,"height":1440,"scale":1000,"turn":0,
//!   "used":2,"size":[1500,1000],"place":[530,220],"maximised":true,
//!   "fullscreen":true},
//!  {"kind":"placed","width":3840,"height":2160,"scale":1000}],
//!  "chosen":[[1,0]]}
//! ```
//!
//! Each screen gives its `kind`: `placed` for a Mac's or Windows', where the
//! game places its window, `x11` and `wayland`. `width` and `height` are the
//! screen's size in its own pixels, and `scale` its scale in thousandths, so
//! that 1.25 is 1250 and reads back as exactly what was written; Wayland's
//! one arrangement has none of the three. An arranged screen adds the rest:
//! `used`, its place in the order of use, 1 for the arrangement used
//! longest ago; `size`, the inside of the ordinary window in logical
//! pixels, rounded to the nearest whole one; `place`, the corner of that
//! window's frame measured from the screen's corner, in the unit the host's
//! desktop is measured in (`crate::platform::DesktopUnit`): points on a
//! Mac, pixels on Windows, and absent where the window was written over a
//! size alone; the two states; on a placed screen `turn`, the window's turn
//! among the connected screens alike, 0 for the first; and under X11
//! `on_its_screen`. A screen with none of these is only known. `chosen`
//! lists, by their positions in `screens`, each pair of which the first was
//! chosen over the second. The order of `screens` is the order in which
//! they became known.
//!
//! The document carries a version of its own, [`WINDOW_STATE_VERSION`], and
//! is **outside the promise that saved settings keep loading**: a later
//! version of the game may change this format without reading the old one,
//! and no migration is ever owed for it. The promise protects what a player
//! chose and would have to choose again. A window that opens as on a first
//! run costs one drag, and a promise to keep it would owe a migration for
//! every later change of this document's shape.
//!
//! # Room for sixteen
//!
//! The document keeps at most [`MAX_SCREENS`] screens, arranged or only
//! known. When one more is needed, one that is not connected goes, with
//! every choice that names it: of those, one only known first, the one
//! known longest; else the one used longest ago. Where every one is
//! connected, the same goes for them all. So a screen goes when sixteen
//! others have been used after it. The longest document the bounds allow is
//! 3,445 bytes, under the 4 KiB the storage takes. That is why a choice
//! names its screens by their positions in the document: named by size and
//! scale, the 120 choices between sixteen screens would not fit.
//!
//! # Why it is not in the settings
//!
//! The settings document is written whole, and only when the player accepts
//! an edit in Settings. Window state kept in it would write it when nobody
//! had edited anything, and would replace a settings file that had failed
//! to load before the player could see why. A browser stores that same
//! document, where a section about a window would mean nothing. And where
//! a window stood is a fact about one computer's screens, not a preference:
//! a settings file carried to another computer should not bring it along.
//!
//! # What is refused
//!
//! [`Arrangements::from_json`] takes a document only whole. Anything but a
//! JSON object with objects for its screens, an unknown version, an unknown
//! or missing field, a number that is not a whole one in its field's range,
//! and any of the bounds below, each make the whole document unusable, and
//! the caller then opens the window as a first run does. So do numbers
//! that make no sense together: no arranged screen; two arrangements with
//! one place in the order of use; a screen's fields that do not belong to
//! its kind; two screens of one kind alike in
//! size and scale; two that belong to no screen; a choice that names no
//! screen, a screen chosen over itself, a pair chosen both ways or held
//! twice, or a choice that names a screen of X11's or Wayland's; and more
//! than sixteen screens. The document the game wrote before it kept one
//! arrangement for each screen is refused as well: it does not parse as
//! this one.
//!
//! Nothing is repaired, and one thing is read as other than it was written.
//! A width or height under the window's minimum is raised to it, since a
//! window can really be that small - fullscreen on a small screen, or under
//! a window manager that ignores the minimum - and is never asked to be.
//!
//! The bounds: a window's width and height of 1 to [`MAX_REMEMBERED_SIDE`]
//! logical pixels; a place within [`MAX_PLACE`] of its screen's corner
//! either way; a turn under [`MAX_SCREENS`], and a place in the order of use
//! from 1 to it; a screen of 1 to
//! [`MAX_SCREEN_SIDE`] pixels a side at a scale of
//! [`MIN_SCALE_THOUSANDTHS`] to [`MAX_SCALE_THOUSANDTHS`]. They are far
//! outside anything a real desktop reports, and inside what the windowing
//! library can be handed: under X11 it stops the program on a window whose
//! size in pixels does not fit sixteen bits, and 8192 logical pixels stay
//! under that at any scale below eight.

use bevy::math::{IVec2, UVec2};
use serde::{Deserialize, Serialize};

use crate::app::visuals::{MIN_WINDOW_HEIGHT, MIN_WINDOW_WIDTH};

/// The version this build writes and the only one it reads.
pub(crate) const WINDOW_STATE_VERSION: u32 = 1;

/// The largest width or height a remembered window may have, in logical
/// pixels. See the module docs.
pub(crate) const MAX_REMEMBERED_SIDE: u32 = 8192;

/// How far from its screen's corner a remembered place may lie, either way
/// and in either direction.
pub(crate) const MAX_PLACE: i32 = 100_000;

/// The largest side a remembered screen may have, in its own pixels.
pub(crate) const MAX_SCREEN_SIDE: u32 = 65_535;

/// The smallest scale a remembered screen may have, in thousandths: a
/// quarter.
pub(crate) const MIN_SCALE_THOUSANDTHS: u32 = 250;

/// The largest scale a remembered screen may have, in thousandths: sixteen.
pub(crate) const MAX_SCALE_THOUSANDTHS: u32 = 16_000;

/// What the game knows a screen by: its size in its own pixels, and its
/// scale in thousandths. Two screens with the same pixels at different
/// scales are different screens to it, since a window that fits one in
/// logical pixels need not fit the other.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct ScreenMark {
    pub(crate) pixels: UVec2,
    pub(crate) scale_thousandths: u32,
}

impl ScreenMark {
    /// The mark of a screen of `pixels` at `scale`, the scale rounded to
    /// the nearest thousandth.
    pub(crate) fn of(pixels: UVec2, scale: f64) -> Self {
        Self {
            pixels,
            scale_thousandths: (scale * 1000.0).round() as u32,
        }
    }

    /// The scale as a factor: 2000 thousandths is 2.0.
    pub(crate) fn scale(self) -> f64 {
        f64::from(self.scale_thousandths) / 1000.0
    }
}

/// The most screens the document keeps, arranged or only known.
pub(crate) const MAX_SCREENS: usize = 16;

/// The kind of desktop a screen is known on. An arrangement is used only by
/// a start on its own kind, but for the arrangement used last, which lends
/// its size and states to a start on any.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum ScreenKind {
    /// A Mac's or Windows': the game places its window.
    Placed,
    /// X11's: the arrangement of a screen that was primary.
    X11,
    /// Wayland's: the one arrangement that belongs to no screen.
    Wayland,
}

/// What the game keeps of its window for one screen: the ordinary window
/// and the two states.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Arrangement {
    /// The inside of the ordinary window, in logical pixels.
    pub(crate) size: UVec2,
    /// The corner of the ordinary window's frame, measured from its
    /// screen's top-left corner in the host's desktop unit, where it has
    /// one: only a Mac and Windows keep one, and an arrangement written
    /// over a size alone has none.
    pub(crate) place: Option<IVec2>,
    /// Whether the window was maximised there.
    pub(crate) maximised: bool,
    /// Whether the window was fullscreen there.
    pub(crate) fullscreen: bool,
    /// Which of several connected screens alike the window stood on,
    /// counted from the left and then from the top: 0 for the first.
    pub(crate) turn: u32,
    /// Under X11, whether the window stood on a screen alike the primary
    /// one when its size was written; `true` everywhere else.
    pub(crate) on_its_screen: bool,
}

/// One screen the document knows, with its arrangement where it has one.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct KnownScreen {
    pub(crate) kind: ScreenKind,
    /// What the screen is known by; `None` for Wayland's one arrangement.
    pub(crate) mark: Option<ScreenMark>,
    pub(crate) arrangement: Option<Arrangement>,
    /// Its place in the order of use, the last used the highest: 1 to the
    /// number of arrangements, and 0 where there is none.
    used: u32,
}

/// The screen a write is for: where the window came to rest.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct ScreenUsed {
    pub(crate) kind: ScreenKind,
    /// The screen's mark: under X11 the primary screen's, and `None` under
    /// Wayland.
    pub(crate) mark: Option<ScreenMark>,
    /// The window's turn among the connected screens alike.
    pub(crate) turn: u32,
    /// Under X11, whether the window stands on a screen alike the primary
    /// one.
    pub(crate) on_its_screen: bool,
}

/// What a write puts in a screen's arrangement.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Write {
    /// An ordinary window came to rest: the arrangement becomes that
    /// window, with neither state.
    Window { size: UVec2, place: Option<IVec2> },
    /// The window came to rest in a state, or left one: the two states as
    /// the game holds them, over the arrangement's own ordinary window, or
    /// over `filling` where the screen has none yet or `over_filling` says.
    States {
        maximised: bool,
        fullscreen: bool,
        filling: (UVec2, Option<IVec2>),
        /// Whether the states go over `filling` even where the screen has
        /// an ordinary window of its own: under Wayland, where `filling`
        /// is the size the game asked for at this start, until the
        /// player's own window is written.
        over_filling: bool,
    },
}

/// Which arrangement a start opens.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Opens {
    /// The arrangement of the screen at this index, which is connected.
    Own(usize),
    /// No connected screen of this start's kind is arranged: the
    /// arrangement used last, at this index, lends its size and states, or
    /// there is none.
    Lent(Option<usize>),
}

/// Every arrangement the game keeps, one per screen, and what it knows of
/// the player's choices between screens. See the module docs.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct Arrangements {
    screens: Vec<KnownScreen>,
    /// Each pair `(a, b)` says the player chose screen `a` over screen `b`
    /// while both were connected, by their indices in `screens`.
    chosen: Vec<(usize, usize)>,
}

/// The document as serde reads and writes it.
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct ArrangementsDocument {
    version: u32,
    screens: Vec<KnownDocument>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    chosen: Vec<[u32; 2]>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct KnownDocument {
    kind: ScreenKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    width: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    height: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    scale: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    turn: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    used: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    size: Option<[u32; 2]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    place: Option<[i32; 2]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    maximised: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    fullscreen: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    on_its_screen: Option<bool>,
}

/// Whether `along` lies within [`MAX_PLACE`] of 0. The range and not the
/// absolute value: the smallest 32-bit number has none.
fn within_reach(along: i32) -> bool {
    (-MAX_PLACE..=MAX_PLACE).contains(&along)
}

impl ScreenMark {
    /// Whether this mark is within the document's bounds.
    pub(crate) fn within_bounds(self) -> bool {
        self.out_of_bounds().is_none()
    }

    /// Which of the bounds this mark is outside, in words.
    fn out_of_bounds(self) -> Option<String> {
        let side = 1..=MAX_SCREEN_SIDE;
        if !side.contains(&self.pixels.x) || !side.contains(&self.pixels.y) {
            return Some(format!(
                "a screen is {} by {}, outside 1 to {MAX_SCREEN_SIDE} a side",
                self.pixels.x, self.pixels.y
            ));
        }
        if !(MIN_SCALE_THOUSANDTHS..=MAX_SCALE_THOUSANDTHS).contains(&self.scale_thousandths) {
            return Some(format!(
                "a screen's scale is {} thousandths, outside {MIN_SCALE_THOUSANDTHS} to \
                 {MAX_SCALE_THOUSANDTHS}",
                self.scale_thousandths
            ));
        }
        None
    }
}

impl Arrangement {
    /// Which of the bounds this arrangement is outside, in words, or `None`
    /// where it is within them all.
    pub(crate) fn out_of_bounds(&self) -> Option<String> {
        let side = 1..=MAX_REMEMBERED_SIDE;
        if !side.contains(&self.size.x) || !side.contains(&self.size.y) {
            return Some(format!(
                "a window is {} by {}, outside 1 to {MAX_REMEMBERED_SIDE} a side",
                self.size.x, self.size.y
            ));
        }
        if let Some(place) = self.place
            && !(within_reach(place.x) && within_reach(place.y))
        {
            return Some(format!(
                "a place is ({}, {}), more than {MAX_PLACE} from its screen's corner",
                place.x, place.y
            ));
        }
        if self.turn >= MAX_SCREENS as u32 {
            return Some(format!(
                "a window's turn among screens alike is {}, past {}",
                self.turn,
                MAX_SCREENS - 1
            ));
        }
        None
    }
}

impl Arrangements {
    /// Whether any screen is arranged: a document with none is no use.
    #[cfg(test)]
    pub(crate) fn is_empty(&self) -> bool {
        self.used_last().is_none()
    }

    /// The screen at `index`.
    pub(crate) fn screen(&self, index: usize) -> &KnownScreen {
        &self.screens[index]
    }

    /// Every screen the document knows, in the order they became known.
    #[cfg(test)]
    pub(crate) fn screens(&self) -> &[KnownScreen] {
        &self.screens
    }

    /// Whether the player chose the screen at `a` over the one at `b`.
    pub(crate) fn chose(&self, a: usize, b: usize) -> bool {
        self.chosen.contains(&(a, b))
    }

    /// The index of the screen of `kind` known by `mark`, where it is known.
    pub(crate) fn find(&self, kind: ScreenKind, mark: Option<ScreenMark>) -> Option<usize> {
        self.screens
            .iter()
            .position(|known| known.kind == kind && known.mark == mark)
    }

    /// The index of the arrangement used last, of any kind.
    pub(crate) fn used_last(&self) -> Option<usize> {
        self.screens
            .iter()
            .enumerate()
            .filter(|(_, known)| known.arrangement.is_some())
            .max_by_key(|(_, known)| known.used)
            .map(|(index, _)| index)
    }

    /// The arrangement used last, of any kind: what the window is made at
    /// before the game knows which arrangement opens.
    pub(crate) fn last_arrangement(&self) -> Option<Arrangement> {
        self.used_last()
            .and_then(|index| self.screens[index].arrangement)
    }

    /// Which arrangement a start of `kind` opens, with `connected` the marks
    /// of the screens listed now and `primary` the primary one's. See the
    /// module docs.
    pub(crate) fn opens(
        &self,
        kind: ScreenKind,
        connected: &[ScreenMark],
        primary: Option<ScreenMark>,
    ) -> Opens {
        match kind {
            ScreenKind::Wayland => Opens::Lent(self.used_last()),
            ScreenKind::X11 => match self.find(ScreenKind::X11, primary) {
                Some(index) if primary.is_some() => Opens::Own(index),
                _ => Opens::Lent(self.used_last()),
            },
            ScreenKind::Placed => {
                let candidates: Vec<usize> = (0..self.screens.len())
                    .filter(|&index| {
                        let known = &self.screens[index];
                        known.kind == ScreenKind::Placed
                            && known.arrangement.is_some()
                            && known.mark.is_some_and(|mark| connected.contains(&mark))
                    })
                    .collect();
                let free: Vec<usize> = candidates
                    .iter()
                    .copied()
                    .filter(|&b| !candidates.iter().any(|&a| self.chose(a, b)))
                    .collect();
                let among = if free.is_empty() { &candidates } else { &free };
                match among.iter().max_by_key(|&&index| self.screens[index].used) {
                    Some(&index) => Opens::Own(index),
                    None => Opens::Lent(self.used_last()),
                }
            }
        }
    }

    /// A start opened the screen at `index` from its own arrangement: that
    /// arrangement becomes the one used last, and nothing else changes.
    /// Answers whether that changed the document.
    pub(crate) fn started_on(&mut self, index: usize) -> bool {
        if self.used_last() == Some(index) || self.screens[index].arrangement.is_none() {
            return false;
        }
        self.screens[index].used = u32::MAX;
        self.number_the_uses();
        true
    }

    /// The player's doing brought the window to rest on `screen`, or
    /// changed it at rest there, and `write` says what it holds;
    /// `connected` are the marks of the screens listed then, and `carried`
    /// says whether the window last rested on another screen. See the
    /// module docs. A write whose arrangement is outside the bounds is not
    /// made.
    pub(crate) fn use_screen(
        &mut self,
        screen: ScreenUsed,
        write: Write,
        connected: &[ScreenMark],
        carried: bool,
    ) {
        let index = self.find(screen.kind, screen.mark);
        let before = index.and_then(|index| self.screens[index].arrangement);
        let arrangement = match (write, before) {
            (Write::Window { size, place }, _) => Arrangement {
                size,
                place,
                maximised: false,
                fullscreen: false,
                turn: screen.turn,
                on_its_screen: screen.on_its_screen,
            },
            (
                Write::States {
                    maximised,
                    fullscreen,
                    over_filling: false,
                    ..
                },
                Some(before),
            ) => Arrangement {
                maximised,
                fullscreen,
                turn: screen.turn,
                ..before
            },
            (
                Write::States {
                    maximised,
                    fullscreen,
                    filling: (size, place),
                    ..
                },
                _,
            ) => Arrangement {
                size,
                place,
                maximised,
                fullscreen,
                turn: screen.turn,
                on_its_screen: screen.on_its_screen,
            },
        };
        if arrangement.out_of_bounds().is_some()
            || screen
                .mark
                .is_some_and(|mark| mark.out_of_bounds().is_some())
        {
            return;
        }
        let index = index.unwrap_or_else(|| self.know(screen.kind, screen.mark));
        self.screens[index].arrangement = Some(arrangement);
        self.screens[index].used = u32::MAX;
        if screen.kind == ScreenKind::Placed {
            for &other in connected {
                if Some(other) == screen.mark {
                    continue;
                }
                let other = self
                    .find(ScreenKind::Placed, Some(other))
                    .unwrap_or_else(|| self.know(ScreenKind::Placed, Some(other)));
                if carried || !(self.chose(other, index) || self.chose(index, other)) {
                    self.chosen.retain(|&pair| pair != (other, index));
                    if !self.chose(index, other) {
                        self.chosen.push((index, other));
                    }
                }
            }
        }
        self.make_room(index, screen.kind, connected);
        self.number_the_uses();
    }

    /// Says the player chose the screen known by `a` over the one known by
    /// `b`, knowing either where it is not known yet.
    #[cfg(test)]
    pub(crate) fn chosen_over(&mut self, a: ScreenMark, b: ScreenMark) {
        let mut index = |mark| {
            self.find(ScreenKind::Placed, Some(mark))
                .unwrap_or_else(|| self.know(ScreenKind::Placed, Some(mark)))
        };
        let pair = (index(a), index(b));
        self.chosen.push(pair);
    }

    /// Adds a screen the document did not know, without an arrangement,
    /// and answers its index.
    fn know(&mut self, kind: ScreenKind, mark: Option<ScreenMark>) -> usize {
        self.screens.push(KnownScreen {
            kind,
            mark,
            arrangement: None,
            used: 0,
        });
        self.screens.len() - 1
    }

    /// Numbers the arrangements 1 up in their order of use, keeping that
    /// order, so that the numbers stay within their bound.
    fn number_the_uses(&mut self) {
        let mut order: Vec<usize> = (0..self.screens.len())
            .filter(|&index| self.screens[index].arrangement.is_some())
            .collect();
        order.sort_by_key(|&index| self.screens[index].used);
        for (count, index) in (1..).zip(order) {
            self.screens[index].used = count;
        }
        for known in &mut self.screens {
            if known.arrangement.is_none() {
                known.used = 0;
            }
        }
    }

    /// Lets screens go until no more than [`MAX_SCREENS`] are known, never
    /// the one at `keep`: first one that is not connected, of those one
    /// without an arrangement, the one known longest, else the one used
    /// longest ago; and where every one is connected, the same of them all.
    fn make_room(&mut self, keep: usize, kind: ScreenKind, connected: &[ScreenMark]) {
        let mut keep = keep;
        while self.screens.len() > MAX_SCREENS {
            let is_connected = |known: &KnownScreen| {
                known.kind == kind
                    && (kind == ScreenKind::Wayland
                        || known.mark.is_some_and(|mark| connected.contains(&mark)))
            };
            let pick = |only_away: bool| {
                let candidates = (0..self.screens.len()).filter(|&index| {
                    index != keep && !(only_away && is_connected(&self.screens[index]))
                });
                candidates.min_by_key(|&index| {
                    let known = &self.screens[index];
                    (known.arrangement.is_some(), known.used, index)
                })
            };
            let Some(gone) = pick(true).or_else(|| pick(false)) else {
                return;
            };
            self.screens.remove(gone);
            let shift = |index: usize| if index > gone { index - 1 } else { index };
            self.chosen = self
                .chosen
                .iter()
                .filter(|&&(a, b)| a != gone && b != gone)
                .map(|&(a, b)| (shift(a), shift(b)))
                .collect();
            keep = shift(keep);
        }
    }

    /// The document for these arrangements, on one line.
    pub(crate) fn to_json(&self) -> String {
        let document = ArrangementsDocument {
            version: WINDOW_STATE_VERSION,
            screens: self
                .screens
                .iter()
                .map(|known| {
                    let arranged = known.arrangement;
                    KnownDocument {
                        kind: known.kind,
                        width: known.mark.map(|mark| mark.pixels.x),
                        height: known.mark.map(|mark| mark.pixels.y),
                        scale: known.mark.map(|mark| mark.scale_thousandths),
                        turn: arranged
                            .filter(|_| known.kind == ScreenKind::Placed)
                            .map(|arranged| arranged.turn),
                        used: arranged.map(|_| known.used),
                        size: arranged.map(|arranged| arranged.size.to_array()),
                        place: arranged
                            .and_then(|arranged| arranged.place)
                            .map(|place| place.to_array()),
                        maximised: arranged.map(|arranged| arranged.maximised),
                        fullscreen: arranged.map(|arranged| arranged.fullscreen),
                        on_its_screen: arranged
                            .filter(|_| known.kind == ScreenKind::X11)
                            .map(|arranged| arranged.on_its_screen),
                    }
                })
                .collect(),
            chosen: self
                .chosen
                .iter()
                .map(|&(a, b)| [a as u32, b as u32])
                .collect(),
        };
        // Whole numbers, flags and strings with string keys: serde_json
        // has nothing to refuse in it.
        serde_json::to_string(&document).unwrap_or_default()
    }

    /// The arrangements a document describes, or why the document is
    /// unusable. See the module docs for what is refused.
    pub(crate) fn from_json(json: &str) -> Result<Self, String> {
        let value: serde_json::Value =
            serde_json::from_str(json).map_err(|error| format!("it does not parse: {error}"))?;
        // serde reads a struct from a list of its fields' values in order
        // as readily as from an object. The document is an object, and so
        // is each of its screens.
        let screens_are_objects = value
            .get("screens")
            .and_then(serde_json::Value::as_array)
            .is_none_or(|screens| screens.iter().all(serde_json::Value::is_object));
        if !value.is_object() || !screens_are_objects {
            return Err("it is not a JSON object of the document's shape".into());
        }
        if let Some(version) = value.get("version").and_then(serde_json::Value::as_u64)
            && version != u64::from(WINDOW_STATE_VERSION)
        {
            return Err(format!(
                "its version is {version}, and this build reads version {WINDOW_STATE_VERSION}"
            ));
        }
        let document: ArrangementsDocument =
            serde_json::from_value(value).map_err(|error| format!("it does not parse: {error}"))?;
        Self::read(document)
    }

    /// The arrangements `document` holds, where its numbers make sense.
    fn read(document: ArrangementsDocument) -> Result<Self, String> {
        if document.screens.len() > MAX_SCREENS {
            return Err(format!(
                "it keeps {} screens, more than {MAX_SCREENS}",
                document.screens.len()
            ));
        }
        let mut read = Self::default();
        for known in document.screens {
            let screen = Self::read_screen(known)?;
            if read.find(screen.kind, screen.mark).is_some() {
                return Err("it keeps one screen twice".into());
            }
            read.screens.push(screen);
        }
        let mut uses: Vec<u32> = read
            .screens
            .iter()
            .filter(|known| known.arrangement.is_some())
            .map(|known| known.used)
            .collect();
        uses.sort_unstable();
        if uses.is_empty() {
            return Err("it keeps no window".into());
        }
        if uses.windows(2).any(|pair| pair[0] == pair[1]) {
            return Err("two of its windows were used at once".into());
        }
        for [a, b] in document.chosen {
            let (a, b) = (a as usize, b as usize);
            let placed = |index: usize| {
                read.screens
                    .get(index)
                    .is_some_and(|known| known.kind == ScreenKind::Placed)
            };
            if !placed(a) || !placed(b) {
                return Err(format!(
                    "a choice names a screen it does not keep: ({a}, {b})"
                ));
            }
            if a == b || read.chose(a, b) || read.chose(b, a) {
                return Err(format!("a choice makes no sense: ({a}, {b})"));
            }
            read.chosen.push((a, b));
        }
        Ok(read)
    }

    /// One screen of a document, where its fields make sense for its kind.
    fn read_screen(known: KnownDocument) -> Result<KnownScreen, String> {
        let kind = known.kind;
        let mark = match (known.width, known.height, known.scale) {
            (Some(width), Some(height), Some(scale)) if kind != ScreenKind::Wayland => {
                Some(ScreenMark {
                    pixels: UVec2::new(width, height),
                    scale_thousandths: scale,
                })
            }
            (None, None, None) if kind == ScreenKind::Wayland => None,
            _ => return Err("a screen is not known by what its kind is known by".into()),
        };
        if let Some(reason) = mark.and_then(ScreenMark::out_of_bounds) {
            return Err(reason);
        }
        // Each field where its kind writes it, and nowhere else: a place
        // alone may be missing, from an arrangement written without one.
        let arranged = known.size.is_some();
        let placed = kind == ScreenKind::Placed;
        let shaped = known.used.is_some() == arranged
            && (arranged || placed)
            && known.maximised.is_some() == arranged
            && known.fullscreen.is_some() == arranged
            && known.turn.is_some() == (arranged && placed)
            && (known.place.is_none() || (arranged && placed))
            && known.on_its_screen.is_some() == (arranged && kind == ScreenKind::X11);
        if !shaped {
            return Err("a screen's fields do not belong together".into());
        }
        let used = known.used.unwrap_or(0);
        if arranged && !(1..=MAX_SCREENS as u32).contains(&used) {
            return Err(format!(
                "a window's use is {used}, outside 1 to {MAX_SCREENS}"
            ));
        }
        let arrangement = known.size.map(|[width, height]| Arrangement {
            size: UVec2::new(width, height),
            place: known.place.map(IVec2::from_array),
            maximised: known.maximised.unwrap_or(false),
            fullscreen: known.fullscreen.unwrap_or(false),
            turn: known.turn.unwrap_or(0),
            on_its_screen: known.on_its_screen.unwrap_or(kind != ScreenKind::X11),
        });
        if let Some(reason) = arrangement.as_ref().and_then(Arrangement::out_of_bounds) {
            return Err(reason);
        }
        Ok(KnownScreen {
            kind,
            mark,
            arrangement: arrangement.map(|arrangement| Arrangement {
                size: arrangement
                    .size
                    .max(UVec2::new(MIN_WINDOW_WIDTH, MIN_WINDOW_HEIGHT)),
                ..arrangement
            }),
            used,
        })
    }
}

#[cfg(test)]
mod arrangements_tests {
    use super::*;

    /// A screen known by `pixels` at a scale of 1.
    fn mark(width: u32, height: u32) -> ScreenMark {
        ScreenMark::of(UVec2::new(width, height), 1.0)
    }

    /// The names the stories give their screens.
    const NAMES: &str = "LMWHABCDNT2";

    /// The screen a story calls `name`, each a size of its own.
    fn named(name: char) -> ScreenMark {
        let index = NAMES.find(name).expect("a screen the stories name") as u32;
        mark(1000 + 10 * index, 800)
    }

    fn placed(mark: ScreenMark) -> ScreenUsed {
        ScreenUsed {
            kind: ScreenKind::Placed,
            mark: Some(mark),
            turn: 0,
            on_its_screen: true,
        }
    }

    fn window(width: u32, height: u32, place: Option<(i32, i32)>) -> Write {
        Write::Window {
            size: UVec2::new(width, height),
            place: place.map(|(x, y)| IVec2::new(x, y)),
        }
    }

    /// Plays a story of which screen opens, step by step. `mS/C` carries
    /// the window to screen `S` with the screens `C` connected, `uS/C` uses
    /// `S` where the window already stood, `sC=S` is a start with `C`
    /// connected that opens `S` from its own arrangement, and `sC<S` one
    /// that lends the arrangement used last, `S`'s, or none where `S` is
    /// `-`.
    fn story(title: &str, steps: &str) {
        let mut arrangements = Arrangements::default();
        let connected = |names: &str| names.chars().map(named).collect::<Vec<_>>();
        for step in steps.split(' ') {
            let (op, rest) = step.split_at(1);
            match op {
                "m" | "u" => {
                    let (screen, on) = rest.split_once('/').unwrap();
                    let screen = named(screen.chars().next().unwrap());
                    arrangements.use_screen(
                        placed(screen),
                        window(1040, 700, Some((10, 10))),
                        &connected(on),
                        op == "m",
                    );
                }
                _ => {
                    let at = rest.find(['=', '<']).unwrap();
                    let (on, wanted) = rest.split_at(at);
                    let opens = arrangements.opens(ScreenKind::Placed, &connected(on), None);
                    let name = |index: Option<usize>| {
                        index.map(|index| {
                            let mark = arrangements.screen(index).mark.unwrap();
                            NAMES.chars().find(|&name| named(name) == mark).unwrap()
                        })
                    };
                    let target = wanted[1..].chars().next().filter(|&name| name != '-');
                    match (opens, &wanted[..1]) {
                        (Opens::Own(index), "=") => {
                            assert_eq!(name(Some(index)), target, "{title}: {step}");
                            arrangements.started_on(index);
                        }
                        (Opens::Lent(index), "<") => {
                            assert_eq!(name(index), target, "{title}: {step}");
                        }
                        _ => panic!("{title}: {step} gave {opens:?}"),
                    }
                }
            }
            let json = arrangements.to_json();
            assert_eq!(
                Arrangements::from_json(&json).as_ref(),
                Ok(&arrangements),
                "{title}"
            );
        }
    }

    /// Stories of which screen opens, each with what every start opens.
    /// The document is read back whole after each step.
    #[test]
    fn the_screen_that_opens_is_the_one_the_player_last_chose() {
        for (title, steps) in [
            (
                "dragged to the monitor",
                "mM/LM sL<M uL/L sLM=M sL=L uL/L sLM=M",
            ),
            ("resized on the monitor", "uM/LM sL<M uL/L sLM=M sL=L"),
            ("the lid closed when docked", "uM/M sL<M uL/L sM=M sL=L"),
            (
                "dragged to the laptop docked",
                "uM/LM mL/LM sLM=L uL/L sLM=L mM/LM sLM=M",
            ),
            (
                "weeks on the monitor, the lid opened",
                "uL/L uM/M uM/M sLM=M uM/LM uL/L sLM=M",
            ),
            ("a trip, then the lid opened docked", "uM/M uL/L sLM=L"),
            (
                "two desks, work first",
                "uW/LW uL/L uH/HL mL/LW sLW=L sHL=H",
            ),
            (
                "two desks, home first",
                "uH/HL uL/L uW/LW mL/HL sHL=L sLW=W",
            ),
            ("there and back", "uA/AB mB/AB mA/AB sAB=A"),
            ("a standing choice stays", "uM/LM uL/L uL/LM sLM=M sL=L"),
            ("docked while running, first time", "uM/M uL/L uL/LM sLM=L"),
            ("docked while running, dragged", "uM/LM uL/L mM/LM sLM=M"),
            (
                "two monitors and a lid",
                "uB/B mL/ABL mA/ABL sABL=A mB/AB sAB=B sABL=B",
            ),
            ("a television never used", "uM/LM uL/L sLMT=M"),
            ("a television alone", "uM/LMT uL/L sLT=L sT<L"),
            (
                "a monitor replaced",
                "uM/LM uL/L sLN=L mN/LN sLN=N mL/LN sLN=L sN=N",
            ),
            (
                "a monitor's scale changed",
                "uM/LM uL/L sL2=L m2/L2 sL2=2 sLM=M",
            ),
            ("a changed monitor alone", "uM/M s2<M"),
            ("three in a circle", "uA/AB uB/BC uC/AC sABC=C"),
            (
                "three in a circle and a fourth alone",
                "uA/AB uB/BC uC/AC uD/D sABCD=D",
            ),
            (
                "the first screen used with both stays chosen until a carry",
                "uL/LM uM/M sM=M uM/LM sLM=L mM/LM sLM=M",
            ),
            (
                "one desk leaves another alone",
                "uW/LW uH/HL mL/LW sHL=H sLW=L",
            ),
            (
                "months on the monitor untouched",
                "uL/L uM/M sL=L uL/L sM=M sM=M sLM=M",
            ),
            ("docked straight after a trip", "uM/M uL/L sM=M sL=L sLM=L"),
            ("a hotel television", "uH/H uW/W uH/H sW=W sT<W"),
            ("a start changes no choice", "uM/LM mL/LM sM=M sM=M sLM=L"),
            (
                "a carry turns a carried choice round",
                "mL/LM uM/M sM=M mM/LM sLM=M",
            ),
        ] {
            story(title, steps);
        }
        let untouched = Arrangements::default();
        assert_eq!(
            untouched.opens(
                ScreenKind::Placed,
                &[named('L'), named('M')],
                Some(named('L'))
            ),
            Opens::Lent(None)
        );
    }

    /// Seventeen desks, each used alone: the one used longest ago goes. And
    /// a desk the game opens on, at every start and never touched, is not
    /// the one that goes, since a start counts as a use. A screen only known
    /// goes first, and of two, the one known longest; one connected is
    /// spared while one away can go. Each document left reads back as it
    /// was written.
    #[test]
    fn the_screen_used_longest_ago_makes_room() {
        let desk = |count: u32| mark(2000 + count, 1000);
        let reads_back = |arrangements: &Arrangements| {
            let json = arrangements.to_json();
            assert_eq!(
                Arrangements::from_json(&json).as_ref(),
                Ok(arrangements),
                "{json}"
            );
        };
        let mut arrangements = Arrangements::default();
        for count in 1..=17 {
            let screen = desk(count);
            arrangements.use_screen(placed(screen), window(1040, 700, None), &[screen], false);
        }
        assert_eq!(arrangements.screens().len(), MAX_SCREENS);
        assert_eq!(arrangements.find(ScreenKind::Placed, Some(desk(1))), None);
        assert!(
            arrangements
                .find(ScreenKind::Placed, Some(desk(17)))
                .is_some()
        );
        reads_back(&arrangements);

        let mut arrangements = Arrangements::default();
        for count in 1..=16 {
            let screen = desk(count);
            arrangements.use_screen(placed(screen), window(1040, 700, None), &[screen], false);
        }
        let Opens::Own(first) = arrangements.opens(ScreenKind::Placed, &[desk(1)], None) else {
            panic!("the first desk's own");
        };
        assert!(arrangements.started_on(first));
        assert!(
            !arrangements.started_on(first),
            "only where it was not used last"
        );
        let screen = desk(17);
        arrangements.use_screen(placed(screen), window(1040, 700, None), &[screen], false);
        assert!(
            arrangements
                .find(ScreenKind::Placed, Some(desk(1)))
                .is_some()
        );
        assert_eq!(arrangements.find(ScreenKind::Placed, Some(desk(2))), None);
        reads_back(&arrangements);

        // A screen only known goes before one arranged, and the choices that
        // name it go with it.
        let mut arrangements = Arrangements::default();
        let (laptop, monitor) = (desk(100), desk(101));
        arrangements.use_screen(
            placed(monitor),
            window(1040, 700, None),
            &[laptop, monitor],
            false,
        );
        assert_eq!(arrangements.chosen, vec![(0, 1)]);
        for count in 1..=15 {
            let screen = desk(count);
            arrangements.use_screen(placed(screen), window(1040, 700, None), &[screen], false);
        }
        assert_eq!(arrangements.find(ScreenKind::Placed, Some(laptop)), None);
        assert!(
            arrangements
                .find(ScreenKind::Placed, Some(monitor))
                .is_some()
        );
        assert!(arrangements.chosen.is_empty());
        reads_back(&arrangements);

        // Of two screens only known, both away, the one known longest goes:
        // a television met in January before one met in June.
        let mut arrangements = Arrangements::default();
        let (january, june) = (desk(200), desk(201));
        for count in 0..15 {
            let screen = desk(count);
            let connected = match count {
                0 => vec![screen, january],
                8 => vec![screen, june],
                _ => vec![screen],
            };
            arrangements.use_screen(placed(screen), window(1040, 700, None), &connected, false);
        }
        assert_eq!(arrangements.find(ScreenKind::Placed, Some(january)), None);
        assert!(arrangements.find(ScreenKind::Placed, Some(june)).is_some());
        assert_eq!(arrangements.screens().len(), MAX_SCREENS);
        reads_back(&arrangements);

        // A screen connected is spared while one away can go: the desk used
        // longest ago stays where it is connected with the new one, and the
        // next oldest, away, goes. With every one of them connected, the one
        // used longest ago of all goes.
        for all_connected in [false, true] {
            let mut arrangements = Arrangements::default();
            for count in 1..=16 {
                let screen = desk(count);
                arrangements.use_screen(placed(screen), window(1040, 700, None), &[screen], false);
            }
            let new = desk(17);
            let connected: Vec<ScreenMark> = if all_connected {
                (1..=17).map(desk).collect()
            } else {
                vec![desk(1), new]
            };
            arrangements.use_screen(placed(new), window(1040, 700, None), &connected, false);
            let kept = |count| {
                arrangements
                    .find(ScreenKind::Placed, Some(desk(count)))
                    .is_some()
            };
            assert_eq!(
                (kept(1), kept(2), kept(17)),
                (!all_connected, all_connected, true),
                "all connected: {all_connected}"
            );
            reads_back(&arrangements);
        }
    }

    /// A write over a screen's states keeps its ordinary window, and one to
    /// a screen with none yet is made over the filling it is given.
    #[test]
    fn states_are_written_over_the_screens_own_window_or_the_filling() {
        let (laptop, monitor) = (mark(1710, 1107), mark(1920, 1080));
        let states = |maximised, fullscreen| Write::States {
            maximised,
            fullscreen,
            filling: (UVec2::new(1300, 800), None),
            over_filling: false,
        };
        let mut arrangements = Arrangements::default();
        let on_the_laptop = placed(laptop);
        arrangements.use_screen(
            on_the_laptop,
            window(1200, 700, Some((40, 50))),
            &[laptop],
            false,
        );
        arrangements.use_screen(on_the_laptop, states(false, true), &[laptop], false);
        let kept = arrangements.screen(0).arrangement.unwrap();
        assert_eq!(
            (kept.size, kept.place),
            (UVec2::new(1200, 700), Some(IVec2::new(40, 50)))
        );
        assert!(kept.fullscreen && !kept.maximised);

        arrangements.use_screen(
            placed(monitor),
            states(true, false),
            &[laptop, monitor],
            true,
        );
        let carried = arrangements.screen(1).arrangement.unwrap();
        assert_eq!((carried.size, carried.place), (UVec2::new(1300, 800), None));
        assert!(carried.maximised);
        assert!(
            arrangements.screen(0).arrangement.unwrap().fullscreen,
            "the screen left stays"
        );
        assert_eq!(arrangements.used_last(), Some(1));

        // Out of bounds is not written at all.
        let before = arrangements.clone();
        arrangements.use_screen(placed(laptop), window(9000, 700, None), &[laptop], false);
        assert_eq!(arrangements, before);
    }

    /// Under X11 the arrangements are the primary screens', with no choice
    /// between them, and under Wayland there is one that belongs to no
    /// screen; a start of either kind may borrow the one used last of
    /// another.
    #[test]
    fn linux_keeps_the_primary_screens_and_waylands_one() {
        let (laptop, monitor) = (mark(2560, 1600), mark(3840, 2160));
        let x11 = |mark, on_its_screen| ScreenUsed {
            kind: ScreenKind::X11,
            mark: Some(mark),
            turn: 0,
            on_its_screen,
        };
        let wayland = ScreenUsed {
            kind: ScreenKind::Wayland,
            mark: None,
            turn: 0,
            on_its_screen: true,
        };
        let mut arrangements = Arrangements::default();
        arrangements.use_screen(
            x11(laptop, false),
            window(1200, 700, None),
            &[laptop, monitor],
            false,
        );
        assert!(arrangements.chosen.is_empty());
        assert_eq!(arrangements.screens().len(), 1, "no screen is merely known");
        assert_eq!(
            arrangements.opens(ScreenKind::X11, &[laptop, monitor], Some(laptop)),
            Opens::Own(0)
        );
        assert_eq!(
            arrangements.opens(ScreenKind::X11, &[monitor], Some(monitor)),
            Opens::Lent(Some(0))
        );
        arrangements.use_screen(wayland, window(1100, 600, None), &[], false);
        assert_eq!(
            arrangements.opens(ScreenKind::Wayland, &[], None),
            Opens::Lent(Some(1))
        );
        let json = arrangements.to_json();
        assert_eq!(
            json,
            r#"{"version":1,"screens":[{"kind":"x11","width":2560,"height":1600,"scale":1000,"used":1,"size":[1200,700],"maximised":false,"fullscreen":false,"on_its_screen":false},{"kind":"wayland","used":2,"size":[1100,600],"maximised":false,"fullscreen":false}]}"#
        );
        assert_eq!(Arrangements::from_json(&json), Ok(arrangements));
    }

    /// The longest document the bounds allow - sixteen screens, every
    /// choice between them, every number at its longest and both flags
    /// `false` - is 3,445 bytes, under the 4 KiB the storage takes, and
    /// reads back.
    #[test]
    fn a_full_document_fits_the_storage() {
        let mut arrangements = Arrangements::default();
        for index in 0..MAX_SCREENS as u32 {
            arrangements.screens.push(KnownScreen {
                kind: ScreenKind::Placed,
                mark: Some(ScreenMark {
                    pixels: UVec2::new(MAX_SCREEN_SIDE - index, MAX_SCREEN_SIDE),
                    scale_thousandths: MAX_SCALE_THOUSANDTHS,
                }),
                arrangement: Some(Arrangement {
                    size: UVec2::splat(MAX_REMEMBERED_SIDE),
                    place: Some(IVec2::splat(-MAX_PLACE)),
                    maximised: false,
                    fullscreen: false,
                    turn: MAX_SCREENS as u32 - 1,
                    on_its_screen: true,
                }),
                used: index + 1,
            });
        }
        for a in 0..MAX_SCREENS {
            for b in a + 1..MAX_SCREENS {
                arrangements.chosen.push((b, a));
            }
        }
        let json = arrangements.to_json();
        assert_eq!(json.len(), 3445);
        assert!(json.len() <= 4096);
        assert_eq!(Arrangements::from_json(&json), Ok(arrangements));
    }

    /// The bounds themselves are within; a size under the window's minimum
    /// is raised to it, each side by itself, and nothing else changes.
    #[test]
    fn what_is_within_the_bounds_is_read() {
        const ONE: &str = r#"{"kind":"placed","width":3420,"height":2214,"scale":2000,"turn":0,"used":1,"size":[1280,800],"place":[215,-153],"maximised":false,"fullscreen":true}"#;
        let with = |from: &str, to: &str| {
            format!(
                r#"{{"version":1,"screens":[{}]}}"#,
                ONE.replacen(from, to, 1)
            )
        };
        for json in [
            with("[1280,800]", "[8192,800]"),
            with("[1280,800]", "[1280,8192]"),
            with("[215,-153]", "[100000,-153]"),
            with("[215,-153]", "[-100000,-153]"),
            with("[215,-153]", "[215,100000]"),
            with("[215,-153]", "[215,-100000]"),
            with(r#""height":2214"#, r#""height":65535"#),
            with(r#""width":3420"#, r#""width":1"#),
            with(r#""scale":2000"#, r#""scale":250"#),
            with(r#""scale":2000"#, r#""scale":16000"#),
            with(r#""turn":0"#, r#""turn":15"#),
        ] {
            assert!(Arrangements::from_json(&json).is_ok(), "{json}");
        }

        let size = |width: u32, height: u32| {
            let read = Arrangements::from_json(&with("[1280,800]", &format!("[{width},{height}]")))
                .unwrap();
            let arranged = read.screen(0).arrangement.unwrap();
            assert_eq!(arranged.place, Some(IVec2::new(215, -153)));
            assert!(arranged.fullscreen && !arranged.maximised);
            arranged.size
        };
        assert_eq!(size(1, 1), UVec2::new(1040, 600));
        assert_eq!(size(640, 2000), UVec2::new(1040, 2000));
        assert_eq!(size(2000, 480), UVec2::new(2000, 600));
        assert_eq!(size(1040, 600), UVec2::new(1040, 600));
        assert_eq!(size(1041, 601), UVec2::new(1041, 601));
    }

    /// A screen's scale is kept in thousandths, so the ones desktops offer
    /// come back as they were, and one X11 works out from its dots an inch
    /// is kept to the nearest thousandth.
    #[test]
    fn a_scale_is_kept_in_thousandths() {
        for (scale, thousandths) in [
            (1.0, 1000),
            (1.25, 1250),
            (1.5, 1500),
            (1.75, 1750),
            (2.0, 2000),
        ] {
            let mark = ScreenMark::of(UVec2::new(2560, 1440), scale);
            assert_eq!(mark.scale_thousandths, thousandths);
            assert_eq!(mark.scale(), scale);
        }
        // 96 dots an inch on a 109 one.
        assert_eq!(
            ScreenMark::of(UVec2::new(2560, 1440), 1.135_416_666_7).scale_thousandths,
            1135
        );
    }

    /// A version this build does not read is named as that in the reason,
    /// whatever else the document holds, since a later version's fields
    /// are not this one's. A document of this version that is wrong is not
    /// blamed on its version.
    #[test]
    fn another_version_is_named_as_the_reason() {
        let later = r#"{"version":2,"screens":[{"kind":"wide"}]}"#;
        let reason = Arrangements::from_json(later).unwrap_err();
        assert!(reason.contains("version is 2"), "{reason}");
        for listed in [
            r#"[1,[]]"#,
            r#"{"version":1,"screens":[["placed",1920,1080,1000]]}"#,
        ] {
            let reason = Arrangements::from_json(listed).unwrap_err();
            assert!(reason.contains("object"), "{listed}: {reason}");
        }
        let earlier =
            r#"{"version":1,"width":1200,"height":800,"maximised":false,"fullscreen":false}"#;
        let reason = Arrangements::from_json(earlier).unwrap_err();
        assert!(!reason.contains("version is"), "{reason}");
        assert!(reason.contains("does not parse"), "{reason}");
    }

    /// What is refused, each on its own: the document is then no use as a
    /// whole, as though it were absent. The shape the game's window state had
    /// before it kept one arrangement per screen is among them.
    #[test]
    fn a_document_that_makes_no_sense_is_refused() {
        const ONE: &str = r#"{"kind":"placed","width":1920,"height":1080,"scale":1000,"turn":0,"used":1,"size":[1200,800],"place":[300,200],"maximised":false,"fullscreen":false}"#;
        const KNOWN: &str = r#"{"kind":"placed","width":1710,"height":1107,"scale":2000}"#;
        let document = |screens: &[&str], chosen: &str| {
            format!(
                r#"{{"version":1,"screens":[{}]{chosen}}}"#,
                screens.join(",")
            )
        };
        let good = document(&[ONE, KNOWN], r#","chosen":[[0,1]]"#);
        let read = Arrangements::from_json(&good).unwrap();
        assert_eq!(read.to_json(), good, "byte for byte");
        assert_eq!(
            read.screen(0).arrangement.unwrap().place,
            Some(IVec2::new(300, 200))
        );

        let wayland =
            r#"{"kind":"wayland","used":2,"size":[1100,600],"maximised":false,"fullscreen":false}"#;
        let x11 = r#"{"kind":"x11","width":2560,"height":1440,"scale":1000,"used":1,"size":[1200,800],"maximised":false,"fullscreen":false,"on_its_screen":true}"#;
        assert!(Arrangements::from_json(&document(&[x11, wayland], "")).is_ok());
        let seventeen: Vec<String> = (1..=MAX_SCREENS + 1)
            .map(|count| {
                ONE.replace("1920", &(1000 + count).to_string()).replace(
                    r#""used":1"#,
                    &format!(r#""used":{}"#, count.min(MAX_SCREENS)),
                )
            })
            .collect();
        for refused in [
            // The earlier shape, one window for every screen.
            r#"{"version":1,"width":1200,"height":800,"maximised":false,"fullscreen":false,"screen":{"width":2560,"height":1440,"scale":1000},"place":{"x":300,"y":200}}"#.to_string(),
            r#"{"version":2,"screens":[]}"#.to_string(),
            r#"[1,[]]"#.to_string(),
            document(&[r#"["placed",1920,1080,1000]"#], ""),
            document(&[], ""),
            document(&[KNOWN], ""),
            document(&[ONE, &ONE.replace(r#""used":1"#, r#""used":2"#)], ""),
            document(&[ONE, wayland, wayland], ""),
            document(&[ONE, &ONE.replace("1920", "1921")], ""),
            document(&[&ONE.replace(r#""used":1"#, r#""used":17"#)], ""),
            document(&[&ONE.replace(r#""used":1"#, r#""used":0"#)], ""),
            document(&[&ONE.replace(r#""turn":0"#, r#""turn":16"#)], ""),
            document(&[&ONE.replace("[300,200]", "[100001,200]")], ""),
            document(&[&ONE.replace("[1200,800]", "[8193,800]")], ""),
            document(&[&ONE.replace(r#""scale":1000"#, r#""scale":100"#)], ""),
            document(&[&ONE.replace(r#""width":1920,"#, "")], ""),
            document(&[&ONE.replace(r#""used":1,"#, "")], ""),
            // An arranged screen lacking a field its kind writes.
            document(&[&ONE.replace(r#""maximised":false,"#, "")], ""),
            document(&[&ONE.replace(r#","fullscreen":false"#, "")], ""),
            document(&[&ONE.replace(r#""turn":0,"#, "")], ""),
            document(&[&x11.replace(r#","on_its_screen":true"#, "")], ""),
            document(&[&KNOWN.replace("}", r#","maximised":true}"#)], ""),
            document(&[&ONE.replace(r#""kind":"placed""#, r#""kind":"wayland""#)], ""),
            document(&[&ONE.replace(r#""kind":"placed""#, r#""kind":"x11""#)], ""),
            document(&[&ONE.replace("}", r#","on_its_screen":true}"#)], ""),
            document(&[&ONE.replace("}", r#","name":"DELL"}"#)], ""),
            document(&[ONE, KNOWN], r#","chosen":[[0,2]]"#),
            document(&[ONE, KNOWN], r#","chosen":[[0,0]]"#),
            document(&[ONE, KNOWN], r#","chosen":[[0,1],[1,0]]"#),
            document(&[ONE, KNOWN], r#","chosen":[[0,1],[0,1]]"#),
            document(&[ONE, wayland], r#","chosen":[[0,1]]"#),
            document(&seventeen.iter().map(String::as_str).collect::<Vec<_>>(), ""),
        ] {
            assert!(Arrangements::from_json(&refused).is_err(), "{refused}");
        }
    }
}
