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
