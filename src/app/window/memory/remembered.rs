//! What the game keeps of its window between runs, and the document it is
//! kept in.
//!
//! A [`RememberedWindow`] is the window's last ordinary size and place -
//! ordinary meaning neither maximised, fullscreen nor minimised - the screen
//! it stood on then, two flags, whether it was maximised and whether it
//! was fullscreen when last seen, and while either flag is set the screen
//! the window stood on in that state, which need not be the ordinary
//! window's: a maximised window can be carried to another screen without
//! ever resting there as an ordinary one. A minimised window is never
//! remembered as one. Everything in it is a whole number or a flag: there
//! is no name, model or identifier of a monitor. The ordinary window's
//! screen is known by its size in its own pixels and its scale alone
//! ([`ScreenMark`]), and the state's screen by those and where it lies
//! ([`ScreenPlace`]), since two screens of one make side by side differ in
//! nothing else.
//!
//! # The document
//!
//! ```json
//! {"version":1,"width":1280,"height":800,"maximised":true,
//!  "fullscreen":false,"screen":{"width":3420,"height":2214,"scale":2000},
//!  "place":{"x":215,"y":153},
//!  "state_screen":{"width":2560,"height":1440,"scale":1000,"x":1710,"y":0}}
//! ```
//!
//! `width` and `height` are the inside of the ordinary window in logical
//! pixels, rounded to the nearest whole one. `screen` is the screen that
//! window stood on: its size in its own pixels, and its scale in
//! thousandths, so that 1.25 is 1250 and reads back as exactly what was
//! written. `place` is the corner of the window's frame, in the unit the
//! host's desktop is measured in (`crate::platform::DesktopUnit`): points on
//! a Mac, pixels on Windows. `state_screen` is the screen a maximised or
//! fullscreen window stood on, with its corner in that same unit. All three
//! are optional. Linux never writes a place or a state's screen, since
//! there the desktop places every window, and a state's screen read with
//! neither flag set is dropped.
//!
//! The document carries a version of its own, [`WINDOW_STATE_VERSION`], and
//! is **outside the promise that saved settings keep loading**: a later
//! version of the game may change this format without reading the old one,
//! and no migration is ever owed for it. The promise protects what a player
//! chose and would have to choose again. A window that opens as on a first
//! run costs one drag, and a promise to keep it would owe a migration for
//! every later change of this document's shape.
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
//! [`RememberedWindow::from_json`] takes a document only whole. Anything
//! but a JSON object with objects for its screens and its place, an unknown
//! version, an unknown or missing field, a number that is not a whole one
//! in its field's range, and any of the bounds below, each make the whole
//! document unusable, and the caller then opens the window as a first run
//! does. Nothing is repaired, and two things are read as other than they
//! were written. A width or height under the window's minimum is raised to
//! it, since a window can really be that small - fullscreen on a small
//! screen, or under a window manager that ignores the minimum - and is
//! never asked to be. And a state's screen with neither flag set is
//! dropped, as above.
//!
//! The bounds: a width and a height of 1 to [`MAX_REMEMBERED_SIDE`] logical
//! pixels; a place, and a screen's corner, within [`MAX_PLACE`] of the
//! origin either way; a screen of 1 to [`MAX_SCREEN_SIDE`] pixels a side at
//! a scale of [`MIN_SCALE_THOUSANDTHS`] to [`MAX_SCALE_THOUSANDTHS`]. They
//! are far outside anything a real desktop reports, and inside what the
//! windowing library can be handed: under X11 it stops the program on a
//! window whose size in pixels does not fit sixteen bits, and 8192 logical
//! pixels stay under that at any scale below eight.

use bevy::math::{IVec2, UVec2};
use serde::{Deserialize, Serialize};

use crate::app::visuals::{MIN_WINDOW_HEIGHT, MIN_WINDOW_WIDTH, WINDOW_HEIGHT, WINDOW_WIDTH};

/// The version this build writes and the only one it reads.
pub(crate) const WINDOW_STATE_VERSION: u32 = 1;

/// The largest width or height a remembered window may have, in logical
/// pixels. See the module docs.
pub(crate) const MAX_REMEMBERED_SIDE: u32 = 8192;

/// How far from the desktop's origin a remembered place may lie, either
/// way and in either direction.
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

/// A screen and where it lies: what the game knows the screen a maximised
/// or fullscreen window stood on by.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct ScreenPlace {
    pub(crate) mark: ScreenMark,
    /// The screen's top-left corner, in the host's desktop unit.
    pub(crate) origin: IVec2,
}

/// What is kept of the window from one run to the next. See the module
/// docs.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct RememberedWindow {
    /// The inside of the ordinary window, in logical pixels.
    pub(crate) size: UVec2,
    /// Whether the window was maximised when last seen.
    pub(crate) maximised: bool,
    /// Whether the window was fullscreen when last seen.
    pub(crate) fullscreen: bool,
    /// The screen the ordinary window stood on, where that is known.
    pub(crate) screen: Option<ScreenMark>,
    /// The corner of the ordinary window's frame, in the host's desktop
    /// unit, where the host keeps a place.
    pub(crate) place: Option<IVec2>,
    /// The screen the window stood on maximised or fullscreen, while either
    /// flag is set and where the host keeps a place.
    pub(crate) state_screen: Option<ScreenPlace>,
}

/// The document as serde reads and writes it.
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Document {
    version: u32,
    width: u32,
    height: u32,
    maximised: bool,
    fullscreen: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    screen: Option<ScreenDocument>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    place: Option<PlaceDocument>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    state_screen: Option<StateScreenDocument>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct ScreenDocument {
    width: u32,
    height: u32,
    scale: u32,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct PlaceDocument {
    x: i32,
    y: i32,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct StateScreenDocument {
    width: u32,
    height: u32,
    scale: u32,
    x: i32,
    y: i32,
}

impl RememberedWindow {
    /// A first run's window, said as a remembered one: the opening size,
    /// neither flag, and no screen or place, which opens as a first run
    /// does (`super::fit`). It is what the game holds where there is no
    /// usable document, and it is never written as it stands.
    pub(crate) const FIRST_RUN: Self = Self {
        size: UVec2::new(WINDOW_WIDTH, WINDOW_HEIGHT),
        maximised: false,
        fullscreen: false,
        screen: None,
        place: None,
        state_screen: None,
    };

    /// The window a document describes, or why the document is unusable.
    /// See the module docs for what is refused.
    pub(crate) fn from_json(json: &str) -> Result<Self, String> {
        let value: serde_json::Value =
            serde_json::from_str(json).map_err(|error| format!("it does not parse: {error}"))?;
        // serde reads a struct from a list of its fields' values in order
        // as readily as from an object. The document is an object, and so
        // are its screens and its place.
        let object_or_absent = |field: &str| value.get(field).is_none_or(|inner| inner.is_object());
        if !value.is_object()
            || !["screen", "place", "state_screen"]
                .into_iter()
                .all(object_or_absent)
        {
            return Err("it is not a JSON object of the document's shape".into());
        }
        if let Some(version) = value.get("version").and_then(serde_json::Value::as_u64)
            && version != u64::from(WINDOW_STATE_VERSION)
        {
            return Err(format!(
                "its version is {version}, and this build reads version {WINDOW_STATE_VERSION}"
            ));
        }
        let document: Document =
            serde_json::from_value(value).map_err(|error| format!("it does not parse: {error}"))?;
        let read = Self {
            size: UVec2::new(document.width, document.height),
            maximised: document.maximised,
            fullscreen: document.fullscreen,
            screen: document.screen.map(|screen| ScreenMark {
                pixels: UVec2::new(screen.width, screen.height),
                scale_thousandths: screen.scale,
            }),
            place: document.place.map(|place| IVec2::new(place.x, place.y)),
            state_screen: document.state_screen.map(|screen| ScreenPlace {
                mark: ScreenMark {
                    pixels: UVec2::new(screen.width, screen.height),
                    scale_thousandths: screen.scale,
                },
                origin: IVec2::new(screen.x, screen.y),
            }),
        };
        read.out_of_bounds().map_or(Ok(()), Err)?;
        Ok(Self {
            size: read
                .size
                .max(UVec2::new(MIN_WINDOW_WIDTH, MIN_WINDOW_HEIGHT)),
            state_screen: read
                .state_screen
                .filter(|_| read.maximised || read.fullscreen),
            ..read
        })
    }

    /// Which of the bounds this window is outside, in words, or `None`
    /// where it is within them all. What is outside them is neither read
    /// nor written: a window the game would refuse to read back is not
    /// worth a write.
    pub(crate) fn out_of_bounds(&self) -> Option<String> {
        let side = 1..=MAX_REMEMBERED_SIDE;
        if !side.contains(&self.size.x) || !side.contains(&self.size.y) {
            return Some(format!(
                "its window is {} by {}, outside 1 to {MAX_REMEMBERED_SIDE} a side",
                self.size.x, self.size.y
            ));
        }
        // The range and not the absolute value: the smallest 32-bit number
        // has none.
        let within = |along: i32| (-MAX_PLACE..=MAX_PLACE).contains(&along);
        if let Some(place) = self.place
            && !(within(place.x) && within(place.y))
        {
            return Some(format!(
                "its place is ({}, {}), more than {MAX_PLACE} from the origin",
                place.x, place.y
            ));
        }
        if let Some(origin) = self.state_screen.map(|screen| screen.origin)
            && !(within(origin.x) && within(origin.y))
        {
            return Some(format!(
                "its state's screen lies at ({}, {}), more than {MAX_PLACE} from the origin",
                origin.x, origin.y
            ));
        }
        let marks = [self.screen, self.state_screen.map(|screen| screen.mark)];
        for screen in marks.into_iter().flatten() {
            let side = 1..=MAX_SCREEN_SIDE;
            if !side.contains(&screen.pixels.x) || !side.contains(&screen.pixels.y) {
                return Some(format!(
                    "its screen is {} by {}, outside 1 to {MAX_SCREEN_SIDE} a side",
                    screen.pixels.x, screen.pixels.y
                ));
            }
            if !(MIN_SCALE_THOUSANDTHS..=MAX_SCALE_THOUSANDTHS).contains(&screen.scale_thousandths)
            {
                return Some(format!(
                    "its screen's scale is {} thousandths, outside {MIN_SCALE_THOUSANDTHS} to \
                     {MAX_SCALE_THOUSANDTHS}",
                    screen.scale_thousandths
                ));
            }
        }
        None
    }

    /// The document for this window, on one line.
    pub(crate) fn to_json(self) -> String {
        let document = Document {
            version: WINDOW_STATE_VERSION,
            width: self.size.x,
            height: self.size.y,
            maximised: self.maximised,
            fullscreen: self.fullscreen,
            screen: self.screen.map(|screen| ScreenDocument {
                width: screen.pixels.x,
                height: screen.pixels.y,
                scale: screen.scale_thousandths,
            }),
            place: self.place.map(|place| PlaceDocument {
                x: place.x,
                y: place.y,
            }),
            state_screen: self.state_screen.map(|screen| StateScreenDocument {
                width: screen.mark.pixels.x,
                height: screen.mark.pixels.y,
                scale: screen.mark.scale_thousandths,
                x: screen.origin.x,
                y: screen.origin.y,
            }),
        };
        // A struct of whole numbers and flags with string keys: serde_json
        // has nothing to refuse in it.
        serde_json::to_string(&document).unwrap_or_default()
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
    /// over `filling` where the screen has none yet.
    States {
        maximised: bool,
        fullscreen: bool,
        filling: (UVec2, Option<IVec2>),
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
    pub(crate) fn is_empty(&self) -> bool {
        self.used_last().is_none()
    }

    /// The screen at `index`.
    pub(crate) fn screen(&self, index: usize) -> &KnownScreen {
        &self.screens[index]
    }

    /// Every screen the document knows, in the order they became known.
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
                },
                None,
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
        self.number_the_uses();
        self.make_room(index, screen.kind, connected);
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
        let arranged = known.size.is_some();
        let placed = kind == ScreenKind::Placed;
        let shaped = known.used.is_some() == arranged
            && (arranged || kind == ScreenKind::Placed)
            && (known.turn.is_none() || (arranged && placed))
            && (known.place.is_none() || (arranged && placed))
            && (known.on_its_screen.is_none() || kind == ScreenKind::X11)
            && (arranged || (known.maximised.is_none() && known.fullscreen.is_none()));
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
mod tests {
    use super::*;

    const WHOLE: &str = r#"{"version":1,"width":1280,"height":800,"maximised":false,"fullscreen":true,"screen":{"width":3420,"height":2214,"scale":2000},"place":{"x":215,"y":-153}}"#;

    fn whole() -> RememberedWindow {
        RememberedWindow {
            size: UVec2::new(1280, 800),
            maximised: false,
            fullscreen: true,
            screen: Some(ScreenMark {
                pixels: UVec2::new(3420, 2214),
                scale_thousandths: 2000,
            }),
            place: Some(IVec2::new(215, -153)),
            state_screen: None,
        }
    }

    /// The state's screen round-trips with the document, byte for byte, is
    /// dropped on reading where neither flag is set, and is refused with
    /// the whole document where it is not an object, lacks a field, or is
    /// past the bounds.
    #[test]
    fn a_states_screen_round_trips_and_means_nothing_without_a_flag() {
        const CARRIED: &str = r#"{"version":1,"width":1280,"height":800,"maximised":true,"fullscreen":false,"screen":{"width":3420,"height":2214,"scale":2000},"place":{"x":215,"y":-153},"state_screen":{"width":2560,"height":1440,"scale":1000,"x":1710,"y":-333}}"#;
        let carried = RememberedWindow {
            maximised: true,
            fullscreen: false,
            state_screen: Some(ScreenPlace {
                mark: ScreenMark {
                    pixels: UVec2::new(2560, 1440),
                    scale_thousandths: 1000,
                },
                origin: IVec2::new(1710, -333),
            }),
            ..whole()
        };
        assert_eq!(RememberedWindow::from_json(CARRIED), Ok(carried));
        assert_eq!(carried.to_json(), CARRIED);

        let unflagged = CARRIED.replace(r#""maximised":true"#, r#""maximised":false"#);
        assert_eq!(
            RememberedWindow::from_json(&unflagged),
            Ok(RememberedWindow {
                maximised: false,
                state_screen: None,
                ..carried
            })
        );

        let state = r#""state_screen":{"width":2560,"height":1440,"scale":1000,"x":1710,"y":-333}"#;
        for wrong in [
            r#""state_screen":[2560,1440,1000,1710,-333]"#,
            r#""state_screen":null"#,
            r#""state_screen":{"width":2560,"height":1440,"scale":1000}"#,
            r#""state_screen":{"width":2560,"height":1440,"scale":1000,"x":1710,"y":-333,"name":"left"}"#,
            r#""state_screen":{"width":0,"height":1440,"scale":1000,"x":1710,"y":-333}"#,
            r#""state_screen":{"width":2560,"height":65536,"scale":1000,"x":1710,"y":-333}"#,
            r#""state_screen":{"width":2560,"height":1440,"scale":249,"x":1710,"y":-333}"#,
            r#""state_screen":{"width":2560,"height":1440,"scale":1000,"x":100001,"y":-333}"#,
            r#""state_screen":{"width":2560,"height":1440,"scale":1000,"x":1710,"y":-100001}"#,
            r#""state_screen":{"width":2560,"height":1440,"scale":1000,"x":-2147483648,"y":-333}"#,
            r#""state_screen":{"width":2560,"height":1440,"scale":1000,"x":1710,"y":-2147483648}"#,
            r#""state_screen":{"width":2560,"height":1440,"scale":1000,"x":2147483647,"y":-333}"#,
            r#""state_screen":{"width":2560,"height":1440,"scale":1000,"x":1710.5,"y":-333}"#,
        ] {
            let document = CARRIED.replace(state, wrong);
            assert_ne!(document, CARRIED, "{wrong}");
            assert!(RememberedWindow::from_json(&document).is_err(), "{wrong}");
        }
    }

    /// A document reads as the window it describes, and that window writes
    /// the same document, byte for byte: the literal above is what a file
    /// on disk holds.
    #[test]
    fn a_window_and_its_document_round_trip() {
        assert_eq!(RememberedWindow::from_json(WHOLE), Ok(whole()));
        assert_eq!(whole().to_json(), WHOLE);

        // With no screen and no place, neither field is written, and the
        // document without them reads back.
        let bare = RememberedWindow {
            screen: None,
            place: None,
            ..whole()
        };
        assert_eq!(
            bare.to_json(),
            r#"{"version":1,"width":1280,"height":800,"maximised":false,"fullscreen":true}"#
        );
        assert_eq!(RememberedWindow::from_json(&bare.to_json()), Ok(bare));

        // White space and field order are the document's own business.
        let spaced = r#"
            { "fullscreen": true, "maximised": false,
              "place": { "y": -153, "x": 215 },
              "screen": { "scale": 2000, "height": 2214, "width": 3420 },
              "height": 800, "width": 1280, "version": 1 }
        "#;
        assert_eq!(RememberedWindow::from_json(spaced), Ok(whole()));
    }

    /// A scale is kept in thousandths, so the common fractional scales read
    /// back as exactly what was written, and a factor comes back from it.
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
        // 96 dots an inch on a 109 one: a scale X11 can report.
        assert_eq!(
            ScreenMark::of(UVec2::new(2560, 1440), 1.135_416_666_7).scale_thousandths,
            1135
        );
    }

    /// Each way a document can be wrong makes the whole of it unusable.
    /// The first case is the control: the same check takes a good document.
    #[test]
    fn a_document_that_is_wrong_anywhere_is_refused_whole() {
        assert!(RememberedWindow::from_json(WHOLE).is_ok());
        let with = |from: &str, to: &str| {
            assert!(WHOLE.contains(from), "{from} is in the document");
            WHOLE.replacen(from, to, 1)
        };
        for (what, json) in [
            ("nothing at all", String::new()),
            ("not JSON", "window".into()),
            ("cut short", WHOLE[..WHOLE.len() - 20].into()),
            ("an array", "[1,1280,800,false,true]".into()),
            ("null", "null".into()),
            ("two documents", format!("{WHOLE}{WHOLE}")),
            ("a later version", with(r#""version":1"#, r#""version":2"#)),
            ("version zero", with(r#""version":1"#, r#""version":0"#)),
            ("no version", with(r#""version":1,"#, "")),
            (
                "a version in words",
                with(r#""version":1"#, r#""version":"1""#),
            ),
            ("no width", with(r#""width":1280,"#, "")),
            ("no height", with(r#""height":800,"#, "")),
            ("no maximised flag", with(r#""maximised":false,"#, "")),
            ("no fullscreen flag", with(r#""fullscreen":true,"#, "")),
            (
                "another spelling of maximised",
                with(r#""maximised""#, r#""maximized""#),
            ),
            (
                "an unknown field",
                with(r#""width""#, r#""monitor":"Studio","width""#),
            ),
            ("a width of zero", with(r#""width":1280"#, r#""width":0"#)),
            ("a height of zero", with(r#""height":800"#, r#""height":0"#)),
            (
                "a negative width",
                with(r#""width":1280"#, r#""width":-1280"#),
            ),
            (
                "a fractional width",
                with(r#""width":1280"#, r#""width":1280.5"#),
            ),
            (
                "a width in words",
                with(r#""width":1280"#, r#""width":"1280""#),
            ),
            (
                "a width past the bound",
                with(r#""width":1280"#, r#""width":8193"#),
            ),
            (
                "a height past the bound",
                with(r#""height":800"#, r#""height":8193"#),
            ),
            (
                "a width past thirty-two bits",
                with(r#""width":1280"#, r#""width":4294967296"#),
            ),
            (
                "a width with an exponent",
                with(r#""width":1280"#, r#""width":1e3"#),
            ),
            (
                "a flag as a number",
                with(r#""maximised":false"#, r#""maximised":0"#),
            ),
            (
                "a flag as null",
                with(r#""fullscreen":true"#, r#""fullscreen":null"#),
            ),
            ("a place too far right", with(r#""x":215"#, r#""x":100001"#)),
            ("a place too far up", with(r#""y":-153"#, r#""y":-100001"#)),
            (
                "a place at the smallest number its field holds, across",
                with(r#""x":215"#, r#""x":-2147483648"#),
            ),
            (
                "a place at the smallest number its field holds, down",
                with(r#""y":-153"#, r#""y":-2147483648"#),
            ),
            (
                "a place at the largest number its field holds",
                with(r#""x":215"#, r#""x":2147483647"#),
            ),
            (
                "a place past the smallest number its field holds",
                with(r#""x":215"#, r#""x":-2147483649"#),
            ),
            ("a place with no y", with(r#","y":-153"#, "")),
            ("a place with a z", with(r#""y":-153"#, r#""y":-153,"z":0"#)),
            ("a fractional place", with(r#""x":215"#, r#""x":215.5"#)),
            (
                "a place as a list",
                with(r#"{"x":215,"y":-153}"#, "[215,-153]"),
            ),
            ("a place of null", with(r#"{"x":215,"y":-153}"#, "null")),
            (
                "a screen as a list",
                with(
                    r#"{"width":3420,"height":2214,"scale":2000}"#,
                    "[3420,2214,2000]",
                ),
            ),
            ("a screen with no width", with(r#""width":3420,"#, "")),
            (
                "a screen of no width",
                with(r#""width":3420"#, r#""width":0"#),
            ),
            (
                "a screen too tall",
                with(r#""height":2214"#, r#""height":65536"#),
            ),
            ("a screen with no scale", with(r#","scale":2000"#, "")),
            ("a scale of zero", with(r#""scale":2000"#, r#""scale":0"#)),
            (
                "a scale too small",
                with(r#""scale":2000"#, r#""scale":249"#),
            ),
            (
                "a scale too large",
                with(r#""scale":2000"#, r#""scale":16001"#),
            ),
            (
                "a scale as a factor",
                with(r#""scale":2000"#, r#""scale":2.0"#),
            ),
            (
                "a named screen",
                with(r#""scale":2000"#, r#""scale":2000,"name":"DELL""#),
            ),
        ] {
            assert!(
                RememberedWindow::from_json(&json).is_err(),
                "{what} is refused: {json}"
            );
        }
    }

    /// The numbers at the bounds themselves are taken, so each refusal
    /// above is of the number past the bound and not of the field.
    #[test]
    fn the_bounds_themselves_are_within() {
        let with = |from: &str, to: &str| WHOLE.replacen(from, to, 1);
        for json in [
            with(r#""width":1280"#, r#""width":8192"#),
            with(r#""height":800"#, r#""height":8192"#),
            with(r#""x":215"#, r#""x":100000"#),
            with(r#""x":215"#, r#""x":-100000"#),
            with(r#""y":-153"#, r#""y":100000"#),
            with(r#""y":-153"#, r#""y":-100000"#),
            with(r#""height":2214"#, r#""height":65535"#),
            with(r#""width":3420"#, r#""width":1"#),
            with(r#""scale":2000"#, r#""scale":250"#),
            with(r#""scale":2000"#, r#""scale":16000"#),
        ] {
            assert!(RememberedWindow::from_json(&json).is_ok(), "{json}");
        }
    }

    /// A version this build does not read is named as that in the reason,
    /// whatever else the document holds, since a later version's fields
    /// are not this one's.
    #[test]
    fn another_version_is_named_as_the_reason() {
        let later = r#"{"version":2,"frame":[0,0,1280,800],"state":"zoomed"}"#;
        let reason = RememberedWindow::from_json(later).unwrap_err();
        assert!(reason.contains("version is 2"), "{reason}");
        // A document of this version that is wrong is not blamed on its
        // version.
        for listed in [
            "[1,1280,800,false,true]",
            r#"{"version":1,"width":1280,"height":800,"maximised":false,"fullscreen":true,"place":[215,-153]}"#,
            r#"{"version":1,"width":1280,"height":800,"maximised":false,"fullscreen":true,"screen":null}"#,
        ] {
            let reason = RememberedWindow::from_json(listed).unwrap_err();
            assert!(reason.contains("object"), "{listed}: {reason}");
        }
        let wrong = r#"{"version":1,"frame":[0,0,1280,800]}"#;
        let reason = RememberedWindow::from_json(wrong).unwrap_err();
        assert!(!reason.contains("version is"), "{reason}");
        assert!(reason.contains("does not parse"), "{reason}");
    }

    /// A size under the window's minimum is raised to it, each side by
    /// itself, and nothing else of the document changes; a size at or over
    /// the minimum is kept as it is.
    #[test]
    fn a_size_under_the_minimum_is_raised_to_it() {
        let with = |width: u32, height: u32| {
            let json = WHOLE
                .replacen(r#""width":1280"#, &format!(r#""width":{width}"#), 1)
                .replacen(r#""height":800"#, &format!(r#""height":{height}"#), 1);
            RememberedWindow::from_json(&json).unwrap()
        };
        assert_eq!(with(1, 1).size, UVec2::new(1040, 600));
        assert_eq!(with(640, 2000).size, UVec2::new(1040, 2000));
        assert_eq!(with(2000, 480).size, UVec2::new(2000, 600));
        assert_eq!(with(1040, 600).size, UVec2::new(1040, 600));
        assert_eq!(with(1041, 601).size, UVec2::new(1041, 601));
        assert_eq!(
            with(1, 1),
            RememberedWindow {
                size: UVec2::new(1040, 600),
                ..whole()
            }
        );
    }
}

#[cfg(test)]
mod arrangements_tests {
    use super::*;

    /// A screen known by `pixels` at a scale of 1.
    fn mark(width: u32, height: u32) -> ScreenMark {
        ScreenMark::of(UVec2::new(width, height), 1.0)
    }

    /// The screen a story calls `name`, each a size of its own.
    fn named(name: char) -> ScreenMark {
        let index = "LMWHABCNT2".find(name).expect("a screen the stories name") as u32;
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

    /// Plays one of the stories the choice between screens was agreed by,
    /// step by step. `mS/C` carries the window to screen `S` with the
    /// screens `C` connected, `uS/C` uses `S` where the window already
    /// stood, `sC=S` is a start with `C` connected that opens `S` from its
    /// own arrangement, and `sC<S` one that lends the arrangement used last,
    /// `S`'s, or none where `S` is `-`.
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
                            "LMWHABCNT2"
                                .chars()
                                .find(|&name| named(name) == mark)
                                .unwrap()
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

    /// The stories the choice between screens was agreed by, each with what
    /// every start opens. The document is read back whole after each step.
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
    /// the one that goes, since a start counts as a use.
    #[test]
    fn the_screen_used_longest_ago_makes_room() {
        let desk = |count: u32| mark(2000 + count, 1000);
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

    /// A full document - sixteen screens, every choice between them, and
    /// every number at its bound - stays under the 4 KiB the storage takes
    /// and reads back.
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
                    maximised: true,
                    fullscreen: true,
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
        assert!(json.len() <= 4096, "{} bytes", json.len());
        assert_eq!(Arrangements::from_json(&json), Ok(arrangements));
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
