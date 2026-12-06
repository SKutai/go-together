//! What is written when the window comes to rest: one arrangement per
//! screen, apart from the readings the rests are told from.
//!
//! [`Rests`] knows where the window last came to rest and in which states,
//! the starting point on each screen in this run, and whether the next
//! rest is the system's. The tracker (`super::track`) tells it of each
//! rest, an ordinary window that has settled or a settled reading in a
//! state, and it writes what that rest makes the player's into the
//! document ([`Arrangements`]).
//!
//! - **An ordinary window rests on another screen than the last**: a
//!   carry. That screen's arrangement becomes the window, with neither
//!   state, and the screen is chosen over every other connected.
//! - **The window rests in a state on another screen**: a carry in that
//!   state. That screen's two states are written over its own ordinary
//!   window, or where it has none over the filling ([`Rests::filling`]).
//! - **A state is entered or left on the same screen**: that screen's two
//!   states as they are now, over its own ordinary window, or where it has
//!   none over the filling. Under Wayland,
//!   until the player's own window is written in the run, they go over
//!   the size the opening asked for instead: that of the arrangement used
//!   last, which may be an X11 session's. Where the ordinary window the
//!   player comes to on leaving a state is not the starting point there,
//!   the window is written too, unless it is the system's (below), or
//!   given by a Linux desktop on the way out of a state the opening
//!   entered.
//! - **An ordinary window changes at rest on the same screen**: that
//!   screen's arrangement becomes it, unless it is the first to settle
//!   under a Linux opening that asked for a state without reading the
//!   window, whose state has not arrived: that is the desktop's (a tile,
//!   where a tiling desktop maximises nothing), and the starting point.
//! - **The window rests at another turn among screens alike**, which share
//!   one arrangement: a use, in a state or out of one. The turn is written,
//!   so the window opens on the screen it was left on. Out of a state, the
//!   window resting there becomes the arrangement as at any rest of the
//!   player's, so moved at the same size and place only the turn changes;
//!   in a state, the turn and the two states are written, and the
//!   arrangement is otherwise as it was. In the opening's own maximise,
//!   which is no state the game holds, the turn alone is written, and the
//!   arrangement keeps its own states.
//! - **The next rest is the system's** after a change in the list of
//!   screens ([`Rests::systems_next`]): it becomes the starting point
//!   there, and nothing is written. Where that rest is in a state the
//!   system put the window in - carried from a screen that left, or onto
//!   one that joined ([`Rests::systems_put_it`]; which, the tracker says) -
//!   the ordinary window the player first comes to on leaving it is the
//!   system's too. After any other change, what the window does after that
//!   rest is the player's.
//!
//! What the opening put on a screen is the starting point there, and is
//! never written. The states written are those the game holds: what the
//! system last said of each while it could be asked. So a maximise beneath
//! a fullscreen is kept, a maximise the opening borrowed on a Mac to enter
//! fullscreen from is never among them, and a maximise a first run made
//! for itself is: on a screen where a first run maximises, a state the
//! player changes alone keeps the window opening maximised there. That is
//! so unless the screen has an arrangement of its own, which the start did
//! not open (`super::restore` says when): there the first run's maximise
//! is the opening's own, and never among them.
//!
//! The game's end goes by the last reading ([`Rests::unrested_states`]): a
//! state entered or left that has not yet come to rest is written where
//! that reading is on the screen the window last rested on, and nothing is
//! written where it is on another.

use bevy::math::{IVec2, UVec2};

use super::remembered::{Arrangements, ScreenMark, ScreenUsed, Write};
use crate::app::visuals::{WINDOW_HEIGHT, WINDOW_WIDTH};

/// An ordinary window as it is compared and written: its inside in logical
/// pixels, and its frame's corner from its screen's corner where the host
/// keeps a place.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Window {
    pub(crate) size: UVec2,
    pub(crate) place: Option<IVec2>,
}

/// The two states.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) struct States {
    pub(crate) maximised: bool,
    pub(crate) fullscreen: bool,
}

impl States {
    /// Whether the window is in either state.
    pub(crate) fn any(self) -> bool {
        self.maximised || self.fullscreen
    }
}

/// Whether `a` and `b` are one screen to the document.
fn same(a: ScreenUsed, b: ScreenUsed) -> bool {
    a.kind == b.kind && a.mark == b.mark
}

/// Where the window last came to rest, and what each rest writes. See the
/// module docs.
#[derive(Clone, Debug, Default)]
pub(crate) struct Rests {
    /// The screen the window last came to rest on, or the opening put it
    /// on.
    rested: Option<ScreenUsed>,
    /// The states it rested in there.
    states: States,
    /// The last ordinary window known on each screen in this run: the
    /// starting point there, or the last to settle.
    known: Vec<(Option<ScreenMark>, Window)>,
    /// The window the opening fitted, and the screen it fitted it on.
    fitted: Option<(Option<ScreenMark>, Window)>,
    /// The size of the ordinary window last settled in this run, or the
    /// starting point's.
    read: Option<UVec2>,
    /// Whether the ordinary window shown when the state is next left is
    /// not the player's.
    beneath_not_theirs: bool,
    /// Whether the next rest is the system's.
    systems_next: bool,
    /// Whether the system put the window where it is with the change that
    /// made the next rest its own: where that rest is in a state, the
    /// ordinary window beneath it is the system's too.
    systems_put_it: bool,
    /// Whether the opening entered or asked for a state without reading
    /// the ordinary window beneath it, as under X11 and Wayland: a state
    /// of the opening's that arrives late has the desktop's window beneath
    /// it too.
    unread: bool,
    /// Under Wayland, the size the opening asked for, until the player's
    /// own ordinary window is written: a state changed alone is written
    /// over it, not over the arrangement's own window.
    asked: Option<UVec2>,
}

impl Rests {
    /// The starting point: the opening put the window `on` that screen,
    /// with the ordinary `window` where it knows it, in `states`.
    /// `beneath_not_theirs` says the opening did not read the ordinary
    /// window: the one shown when its state is first left, or the first to
    /// settle while a state it asked for has not arrived, is the
    /// desktop's, not the player's. `asked` is the size the opening asked
    /// for under Wayland, and `None` elsewhere. `fitted` says `window` is
    /// the one the opening fitted on that screen, and not one it found
    /// standing on another than it planned.
    pub(crate) fn start(
        on: Option<ScreenUsed>,
        window: Option<Window>,
        states: States,
        beneath_not_theirs: bool,
        asked: Option<UVec2>,
        fitted: bool,
    ) -> Self {
        let mark = on.and_then(|on| on.mark);
        Self {
            rested: on,
            states,
            known: window.map(|window| (mark, window)).into_iter().collect(),
            fitted: window
                .filter(|_| fitted && on.is_some())
                .map(|window| (mark, window)),
            read: window.map(|window| window.size),
            beneath_not_theirs,
            systems_next: false,
            systems_put_it: false,
            unread: beneath_not_theirs,
            asked,
        }
    }

    /// A maximise the opening asked for arrived late: part of the starting
    /// point, and never written. The fullscreen stays as held.
    pub(crate) fn openings_maximise(&mut self) {
        self.states.maximised = true;
        self.beneath_not_theirs |= self.unread;
    }

    /// A fullscreen of the opening's came to stand after all: one it asked
    /// for that arrived late (`true`), or one that fell away as the window
    /// opened (`false`). Part of the starting point, and never written. The
    /// maximise stays as held.
    pub(crate) fn openings_fullscreen(&mut self, fullscreen: bool) {
        self.states.fullscreen = fullscreen;
        self.beneath_not_theirs |= self.unread && fullscreen;
    }

    /// The next rest is the system's: see the module docs. A second
    /// change before that rest leaves what the first said of the window,
    /// which the rest takes.
    pub(crate) fn systems_next(&mut self) {
        self.systems_next = true;
    }

    /// The system put the window where it is, with the change that made
    /// the next rest its own: it carried the window from a screen that
    /// left, or onto one that joined. See the module docs.
    pub(crate) fn systems_put_it(&mut self) {
        self.systems_put_it = true;
    }

    /// The screen the window last came to rest on.
    pub(crate) fn rested(&self) -> Option<ScreenUsed> {
        self.rested
    }

    /// The ordinary window a state written to `on` is made over where that
    /// screen has none of its own: the window the opening fitted there,
    /// with its place, or else the size last settled in this run, with
    /// none. Under Wayland, until the player's own window is written, the
    /// size the opening asked for.
    fn filling(&self, on: ScreenUsed) -> (UVec2, Option<IVec2>) {
        if let Some(asked) = self.asked {
            return (asked, None);
        }
        match self.fitted {
            Some((mark, window)) if mark == on.mark => (window.size, window.place),
            _ => (
                self.read.unwrap_or(UVec2::new(WINDOW_WIDTH, WINDOW_HEIGHT)),
                None,
            ),
        }
    }

    /// The last ordinary window known on the screen known by `mark`.
    pub(crate) fn known_on(&self, mark: Option<ScreenMark>) -> Option<Window> {
        self.known
            .iter()
            .find(|(known, _)| *known == mark)
            .map(|(_, window)| *window)
    }

    /// Takes `window` as the last ordinary window known `on` that screen.
    fn know(&mut self, on: ScreenUsed, window: Window) {
        self.known.retain(|(mark, _)| *mark != on.mark);
        self.known.push((on.mark, window));
        self.read = Some(window.size);
    }

    /// An ordinary `window` came to rest `on` a screen: see the module docs
    /// for what is written. `connected` are the marks of the screens listed.
    pub(crate) fn ordinary(
        &mut self,
        on: ScreenUsed,
        window: Window,
        document: &mut Arrangements,
        connected: &[ScreenMark],
    ) {
        let known = self.known_on(on.mark);
        let write = Write::Window {
            size: window.size,
            place: window.place,
        };
        // Every rest takes what the system did to the window.
        self.systems_put_it = false;
        let written = match self.rested {
            _ if std::mem::take(&mut self.systems_next) => false,
            // The first rest where the opening knew neither the window nor
            // its screen is the starting point.
            None => false,
            Some(rested) if !same(rested, on) => {
                document.use_screen(on, write, connected, true);
                true
            }
            Some(_) if self.states.any() => {
                let theirs = !std::mem::take(&mut self.beneath_not_theirs);
                if theirs && known != Some(window) {
                    document.use_screen(on, write, connected, false);
                    true
                } else {
                    // The system's window is the starting point, and the
                    // size a filling is made of.
                    self.know(on, window);
                    let states = Write::States {
                        maximised: false,
                        fullscreen: false,
                        filling: self.filling(on),
                        over_filling: self.asked.is_some(),
                    };
                    document.use_screen(on, states, connected, false);
                    false
                }
            }
            // Moved to another turn among screens alike: a use, though the
            // arrangement comes out as it was.
            Some(rested) if rested.turn != on.turn => {
                document.use_screen(on, write, connected, false);
                true
            }
            // Where the opening did not read the window, the first to settle
            // is the desktop's: the starting point, unwritten.
            Some(_) if known.is_some_and(|known| known != window) && !self.beneath_not_theirs => {
                document.use_screen(on, write, connected, false);
                true
            }
            Some(_) => false,
        };
        // The player's own window is what a state goes over from now on.
        if written {
            self.asked = None;
        }
        self.know(on, window);
        self.rested = Some(on);
        self.states = States::default();
        self.beneath_not_theirs = false;
    }

    /// The window came to rest `on` a screen in `states`: at least one of
    /// them, or none where it rests in a maximise that is the opening's own
    /// and not held. See the module docs for what is written.
    pub(crate) fn in_state(
        &mut self,
        on: ScreenUsed,
        states: States,
        document: &mut Arrangements,
        connected: &[ScreenMark],
    ) {
        let write = Write::States {
            maximised: states.maximised,
            fullscreen: states.fullscreen,
            filling: self.filling(on),
            over_filling: self.asked.is_some(),
        };
        // Every rest takes what the system did to the window.
        let put_it = std::mem::take(&mut self.systems_put_it);
        if std::mem::take(&mut self.systems_next) {
            // Put in this state where it is by the system: the window
            // beneath is the system's.
            if put_it {
                self.beneath_not_theirs = true;
            }
        } else {
            match self.rested {
                Some(rested) if !same(rested, on) => {
                    document.use_screen(on, write, connected, true);
                    self.beneath_not_theirs = false;
                }
                // A state changed, or the window moved in it to another turn
                // among screens alike.
                _ if states != self.states
                    || self.rested.is_some_and(|rested| rested.turn != on.turn) =>
                {
                    // Moved in the opening's own maximise, the one rest given
                    // no state: no state the game holds changed, so the turn
                    // alone is written, the arrangement's own states kept.
                    let own = document
                        .find(on.kind, on.mark)
                        .and_then(|index| document.screen(index).arrangement)
                        .filter(|_| !states.any() && states == self.states);
                    let write = own.map_or(write, |own| Write::States {
                        maximised: own.maximised,
                        fullscreen: own.fullscreen,
                        filling: self.filling(on),
                        over_filling: self.asked.is_some(),
                    });
                    document.use_screen(on, write, connected, false);
                }
                _ => {}
            }
        }
        self.rested = Some(on);
        self.states = states;
    }

    /// The game's end with a state entered or left that has not come to
    /// rest, the last reading showing the window `on` a screen in
    /// `states`: where that is the screen the window last rested on, or one
    /// alike it, its two states are written with the turn the window stands
    /// at, and the window itself is not; where it is another, nothing is
    /// written for either.
    pub(crate) fn unrested_states(
        &mut self,
        on: Option<ScreenUsed>,
        states: States,
        document: &mut Arrangements,
        connected: &[ScreenMark],
    ) {
        if states == self.states || self.systems_next {
            return;
        }
        if let (Some(rested), Some(on)) = (self.rested, on)
            && same(rested, on)
        {
            let write = Write::States {
                maximised: states.maximised,
                fullscreen: states.fullscreen,
                filling: self.filling(on),
                over_filling: self.asked.is_some(),
            };
            document.use_screen(on, write, connected, false);
            self.states = states;
        }
    }
}

#[cfg(test)]
mod tests {
    /// An arrangement written before a story: its screen's name, its size,
    /// its place, and whether it was maximised and fullscreen.
    type Preset = (char, (u32, u32), Option<(i32, i32)>, bool, bool);

    use super::super::fit::{self, HostKind, Placing};
    use super::super::remembered::ScreenKind;
    use super::*;
    use crate::platform::{DesktopUnit, HostScreen};

    const MAC: HostKind = HostKind::Placed(DesktopUnit::Points);
    const L: (u32, u32) = (1710, 1107);
    const M: (u32, u32) = (1920, 1080);
    const BIG: (u32, u32) = (2560, 1440);
    const SMALL: (u32, u32) = (1512, 982);

    /// A story of the window on several screens - starts, carries, states
    /// and screens coming and going - told to the fitting and to [`Rests`]
    /// as the tracker would tell them, with what each start opens. A
    /// screen is a letter with a size in points at a scale of 1, each far
    /// from the others.
    struct Story {
        sizes: Vec<(char, (u32, u32))>,
        document: Arrangements,
        rests: Rests,
        connected: Vec<char>,
        held: States,
        /// The places the opening centred a window at, on each screen: what
        /// a story calls centred.
        centres: Vec<(char, IVec2)>,
    }

    impl Story {
        fn new(sizes: &[(char, (u32, u32))]) -> Self {
            Self {
                sizes: sizes.to_vec(),
                document: Arrangements::default(),
                rests: Rests::default(),
                connected: Vec::new(),
                held: States::default(),
                centres: Vec::new(),
            }
        }

        fn screen(&self, name: char) -> HostScreen {
            let index = self
                .sizes
                .iter()
                .position(|(known, _)| *known == name)
                .unwrap();
            let (width, height) = self.sizes[index].1;
            HostScreen {
                origin: IVec2::new(index as i32 * 10_000, 0),
                pixels: UVec2::new(width, height),
                scale: 1.0,
            }
        }

        fn mark(&self, name: char) -> ScreenMark {
            let screen = self.screen(name);
            ScreenMark::of(screen.pixels, screen.scale)
        }

        fn name_of(&self, mark: Option<ScreenMark>) -> char {
            self.sizes
                .iter()
                .map(|(name, _)| *name)
                .find(|&name| Some(self.mark(name)) == mark)
                .unwrap()
        }

        fn spot(&self, name: char) -> ScreenUsed {
            ScreenUsed {
                kind: ScreenKind::Placed,
                mark: Some(self.mark(name)),
                turn: 0,
                on_its_screen: true,
            }
        }

        fn marks(&self) -> Vec<ScreenMark> {
            self.connected.iter().map(|&name| self.mark(name)).collect()
        }

        /// Arrangements written before the story, in their order of use,
        /// and the choices between screens.
        fn preset(&mut self, arranged: &[Preset], over: &[(char, char)]) {
            for &(name, (width, height), place, maximised, fullscreen) in arranged {
                let window = Write::Window {
                    size: UVec2::new(width, height),
                    place: place.map(|(x, y)| IVec2::new(x, y)),
                };
                self.document
                    .use_screen(self.spot(name), window, &[], false);
                if maximised || fullscreen {
                    let states = Write::States {
                        maximised,
                        fullscreen,
                        filling: (UVec2::ZERO, None),
                        over_filling: false,
                    };
                    self.document
                        .use_screen(self.spot(name), states, &[], false);
                }
            }
            for &(a, b) in over {
                self.document.chosen_over(self.mark(a), self.mark(b));
            }
        }

        /// A start with `connected` listed, `primary` the primary one, and
        /// what it should open, in a story's words.
        fn opens(&mut self, connected: &str, primary: char, wanted: &str) {
            self.connected = connected.chars().collect();
            let screens: Vec<HostScreen> = self
                .connected
                .iter()
                .map(|&name| self.screen(name))
                .collect();
            let primary = self.connected.iter().position(|&name| name == primary);
            let plan = fit::plan(&self.document, MAC, &screens, primary);
            let name = self.name_of(plan.screen);
            let target = self.screen(name);
            let Placing::At(corner) = plan.placing else {
                panic!("a placed window");
            };
            let place = corner - target.origin;
            if !plan.as_saved {
                self.centres.push((name, place));
            }
            let at = if self.centres.contains(&(name, place)) {
                "centred".to_string()
            } else {
                format!("at ({}, {})", place.x, place.y)
            };
            let held = States {
                maximised: plan.maximised || plan.first_run_maximised,
                fullscreen: plan.fullscreen,
            };
            let how = match plan.own {
                Some(_) if plan.as_saved => "its own".to_string(),
                Some(_) => "its own, fitted".to_string(),
                None if self.document.is_empty() => "a first run".to_string(),
                None => {
                    let last = self.document.used_last().unwrap();
                    format!(
                        "lent from {}",
                        self.name_of(self.document.screen(last).mark)
                    )
                }
            };
            let said = format!(
                "{name} {}x{} {at}, {} ({how})",
                plan.size.x,
                plan.size.y,
                said_states(held, "ordinary")
            );
            assert_eq!(said, wanted);
            if let Some(own) = plan.own {
                self.document.started_on(own);
            }
            self.held = held;
            let window = Window {
                size: plan.size,
                place: Some(place),
            };
            self.rests = Rests::start(Some(self.spot(name)), Some(window), held, false, None, true);
        }

        fn rest(&mut self, name: char, size: (u32, u32), place: (i32, i32)) {
            let window = Window {
                size: UVec2::new(size.0, size.1),
                place: Some(IVec2::new(place.0, place.1)),
            };
            let (on, marks) = (self.spot(name), self.marks());
            self.rests.ordinary(on, window, &mut self.document, &marks);
            self.held = States::default();
        }

        /// The window as the states now held leave it: in a state on `to`,
        /// or the rested screen, or there as the ordinary `window`, or the
        /// window known there.
        fn states_now(&mut self, to: Option<char>, window: Option<((u32, u32), (i32, i32))>) {
            let on = to.map_or_else(|| self.rests.rested().unwrap(), |to| self.spot(to));
            let marks = self.marks();
            if self.held.any() {
                self.rests
                    .in_state(on, self.held, &mut self.document, &marks);
                return;
            }
            let window = window.map_or_else(
                || self.rests.known_on(on.mark).unwrap(),
                |(size, place)| Window {
                    size: UVec2::new(size.0, size.1),
                    place: Some(IVec2::new(place.0, place.1)),
                },
            );
            self.rests.ordinary(on, window, &mut self.document, &marks);
        }

        fn maximise(
            &mut self,
            on: bool,
            to: Option<char>,
            window: Option<((u32, u32), (i32, i32))>,
        ) {
            self.held.maximised = on;
            self.states_now(to, window);
        }

        fn fullscreen(
            &mut self,
            on: bool,
            to: Option<char>,
            window: Option<((u32, u32), (i32, i32))>,
        ) {
            self.held.fullscreen = on;
            self.states_now(to, window);
        }

        fn carry(&mut self, to: char) {
            self.states_now(Some(to), None);
        }

        fn plug(&mut self, name: char) {
            self.connected.push(name);
        }

        fn unplug(&mut self, name: char) {
            self.connected.retain(|&connected| connected != name);
        }

        /// After a change in the list, the system leaves the window so, and
        /// is taken to have put it there. Whether it did is the tracker's
        /// to tell from the readings, so the stories that turn on it are
        /// told as readings in `track`'s tests as well.
        fn system(
            &mut self,
            name: char,
            window: Option<((u32, u32), (i32, i32))>,
            states: (bool, bool),
        ) {
            self.rests.systems_next();
            self.rests.systems_put_it();
            self.held = States {
                maximised: states.0,
                fullscreen: states.1,
            };
            self.states_now(Some(name), window);
        }

        /// The player leaves a state, and the game closes before the window
        /// has come to rest.
        fn leave_unrested(&mut self, maximised: bool) {
            if maximised {
                self.held.maximised = false;
            } else {
                self.held.fullscreen = false;
            }
        }

        /// The game's end, from the last reading: the window on `name`, as
        /// the ordinary `window` where it shows one, with a flag changed
        /// within the guard or not; or minimised, which counts as on the
        /// screen it last rested on.
        fn close(
            &mut self,
            name: Option<char>,
            window: Option<((u32, u32), (i32, i32))>,
            flag_recent: bool,
            minimised: bool,
        ) {
            let on = if minimised {
                self.rests.rested()
            } else {
                name.map(|name| self.spot(name))
            };
            let marks = self.marks();
            match (on, window) {
                (Some(on), Some((size, place))) if !minimised && !flag_recent => {
                    let window = Window {
                        size: UVec2::new(size.0, size.1),
                        place: Some(IVec2::new(place.0, place.1)),
                    };
                    self.rests.ordinary(on, window, &mut self.document, &marks);
                }
                _ => self
                    .rests
                    .unrested_states(on, self.held, &mut self.document, &marks),
            }
        }

        fn arrangement(&self, name: char) -> String {
            let index = self
                .document
                .find(ScreenKind::Placed, Some(self.mark(name)))
                .unwrap();
            let arranged = self.document.screen(index).arrangement.unwrap();
            let at = match arranged.place {
                None => "no place".to_string(),
                Some(place) if self.centres.contains(&(name, place)) => "at centre".to_string(),
                Some(place) => format!("at ({}, {})", place.x, place.y),
            };
            let states = States {
                maximised: arranged.maximised,
                fullscreen: arranged.fullscreen,
            };
            format!(
                "{}x{} {at}, {}",
                arranged.size.x,
                arranged.size.y,
                said_states(states, "neither")
            )
        }

        /// Every arrangement, by the screen's letter.
        fn file(&self) -> String {
            let mut names: Vec<char> = self
                .document
                .screens()
                .iter()
                .filter(|known| known.arrangement.is_some())
                .map(|known| self.name_of(known.mark))
                .collect();
            names.sort_unstable();
            let each: Vec<String> = names
                .iter()
                .map(|&name| format!("'{name}': {}", self.arrangement(name)))
                .collect();
            format!("{{{}}}", each.join(", "))
        }
    }

    fn said_states(states: States, neither: &str) -> String {
        match (states.maximised, states.fullscreen) {
            (true, true) => "maximised+fullscreen".into(),
            (true, false) => "maximised".into(),
            (false, true) => "fullscreen".into(),
            (false, false) => neither.into(),
        }
    }

    /// A laptop used at a desk with a monitor and away from it by turns,
    /// from a first run on the laptop with the window dragged to the
    /// monitor. And a first run maximised on a small laptop, left on the
    /// laptop or dragged out of it to the monitor.
    #[test]
    fn a_first_run_and_a_laptop_at_a_desk() {
        let mut story = Story::new(&[('L', L), ('M', M)]);
        story.opens("LM", 'L', "L 1040x900 centred, ordinary (a first run)");
        story.rest('M', (1800, 1000), (60, 40));
        assert_eq!(story.file(), "{'M': 1800x1000 at (60, 40), neither}");
        let laptop = story
            .document
            .find(ScreenKind::Placed, Some(story.mark('L')));
        assert!(laptop.is_some_and(|laptop| story.document.screen(laptop).arrangement.is_none()));
        story.opens("L", 'L', "L 1710x947 centred, ordinary (lent from M)");
        assert_eq!(story.file(), "{'M': 1800x1000 at (60, 40), neither}");
        story.rest('L', (1710, 947), (0, 90));
        story.opens("LM", 'L', "M 1800x1000 at (60, 40), ordinary (its own)");
        story.opens("L", 'L', "L 1710x947 at (0, 90), ordinary (its own)");
        story.opens("LM", 'L', "M 1800x1000 at (60, 40), ordinary (its own)");

        let mut story = Story::new(&[('L', SMALL), ('M', BIG)]);
        story.opens("LM", 'L', "L 1040x822 centred, maximised (a first run)");
        story.maximise(false, Some('M'), Some(((1040, 822), (700, 300))));
        assert_eq!(story.file(), "{'M': 1040x822 at (700, 300), neither}");
        story.rest('M', (1800, 1300), (300, 60));
        story.opens("L", 'L', "L 1512x822 centred, maximised (lent from M)");

        let mut story = Story::new(&[('L', SMALL), ('M', BIG)]);
        story.opens("LM", 'L', "L 1040x822 centred, maximised (a first run)");
        story.maximise(false, None, None);
        assert_eq!(story.file(), "{'L': 1040x822 at centre, neither}");
        story.opens("L", 'L', "L 1040x822 centred, ordinary (its own)");
    }

    /// A screen plugged in or unplugged while the game runs: the system's
    /// doing is never written, and a window the player brings to a screen
    /// replaces its arrangement.
    #[test]
    fn screens_that_come_and_go_while_the_game_runs() {
        // A window dragged onto a screen ends the state kept there.
        let mut story = Story::new(&[('L', L), ('M', M)]);
        story.preset(
            &[
                ('M', (1040, 900), Some((473, 85)), false, true),
                ('L', (1040, 900), Some((335, 104)), false, false),
            ],
            &[('M', 'L')],
        );
        story.opens("L", 'L', "L 1040x900 at (335, 104), ordinary (its own)");
        story.plug('M');
        story.rest('M', (1040, 900), (300, 100));
        assert_eq!(
            story.file(),
            "{'L': 1040x900 at (335, 104), neither, 'M': 1040x900 at (300, 100), neither}"
        );
        story.opens("LM", 'L', "M 1040x900 at (300, 100), ordinary (its own)");

        // Fullscreen on M, M unplugged and the system carries the window to
        // L; then the player leaves fullscreen there.
        for (laptop_arranged, leaves) in [(true, false), (true, true), (false, true)] {
            let mut story = Story::new(&[('L', L), ('M', BIG)]);
            let mut arranged = vec![('M', (1800, 1300), Some((300, 60)), false, true)];
            if laptop_arranged {
                arranged.insert(0, ('L', (1300, 800), Some((200, 100)), false, false));
            }
            story.preset(&arranged, &[('M', 'L')]);
            story.opens("LM", 'L', "M 1800x1300 at (300, 60), fullscreen (its own)");
            story.unplug('M');
            story.system('L', None, (false, true));
            if leaves {
                story.fullscreen(false, None, Some(((1710, 1070), (0, 37))));
            }
            if laptop_arranged {
                assert_eq!(
                    story.file(),
                    "{'L': 1300x800 at (200, 100), neither, 'M': 1800x1300 at (300, 60), fullscreen}"
                );
                story.opens("L", 'L', "L 1300x800 at (200, 100), ordinary (its own)");
            } else {
                assert_eq!(
                    story.file(),
                    "{'L': 1710x1070 no place, neither, 'M': 1800x1300 at (300, 60), fullscreen}"
                );
                story.opens("L", 'L', "L 1710x947 centred, ordinary (its own, fitted)");
            }
            story.opens("LM", 'L', "M 1800x1300 at (300, 60), fullscreen (its own)");
        }

        // Ordinary on M, M unplugged: zooming and un-zooming on L keeps L's
        // own window; moving it there replaces it, cut at the next start.
        let mut story = Story::new(&[('L', L), ('M', BIG)]);
        story.preset(
            &[
                ('L', (1300, 800), Some((200, 100)), false, false),
                ('M', (1800, 1300), Some((300, 60)), false, false),
            ],
            &[('M', 'L')],
        );
        story.opens("LM", 'L', "M 1800x1300 at (300, 60), ordinary (its own)");
        story.unplug('M');
        story.system('L', Some(((1800, 1300), (360, 115))), (false, false));
        story.maximise(true, None, None);
        assert_eq!(story.arrangement('L'), "1300x800 at (200, 100), maximised");
        story.maximise(false, None, None);
        assert_eq!(
            story.file(),
            "{'L': 1300x800 at (200, 100), neither, 'M': 1800x1300 at (300, 60), neither}"
        );
        story.rest('L', (1800, 1300), (300, 100));
        assert_eq!(story.arrangement('L'), "1800x1300 at (300, 100), neither");
        story.opens("L", 'L', "L 1710x947 centred, ordinary (its own, fitted)");

        // Windows: maximised on M, the display goes. Shown maximised on L
        // and restored there, or brought to L ordinary and maximised again
        // on M when it returns: nothing written either way.
        for restored in [true, false] {
            let mut story = Story::new(&[('L', (1280, 800)), ('M', BIG)]);
            story.preset(
                &[
                    ('L', (1100, 700), Some((60, 40)), false, false),
                    ('M', (1800, 1300), Some((300, 60)), true, false),
                ],
                &[('M', 'L')],
            );
            story.opens("LM", 'L', "M 1800x1300 at (300, 60), maximised (its own)");
            story.unplug('M');
            if restored {
                story.system('L', None, (true, false));
                story.maximise(false, None, Some(((1280, 640), (0, 0))));
            } else {
                story.system('L', Some(((2560, 1400), (0, 0))), (false, false));
                story.plug('M');
                story.system('M', None, (true, false));
            }
            assert_eq!(
                story.file(),
                "{'L': 1100x700 at (60, 40), neither, 'M': 1800x1300 at (300, 60), maximised}"
            );
        }

        // Docked with the game open: dragged onto M, M's arrangement is the
        // window dragged; resized where it stands on L, the choice stands.
        for dragged in [true, false] {
            let mut story = Story::new(&[('L', L), ('M', BIG)]);
            story.preset(
                &[
                    ('M', (1800, 1300), Some((300, 60)), false, false),
                    ('L', (1300, 800), Some((200, 100)), false, false),
                ],
                &[('M', 'L')],
            );
            story.opens("L", 'L', "L 1300x800 at (200, 100), ordinary (its own)");
            story.plug('M');
            if dragged {
                story.rest('M', (1300, 800), (500, 200));
                assert_eq!(story.arrangement('M'), "1300x800 at (500, 200), neither");
            } else {
                story.rest('L', (1320, 800), (200, 100));
                story.opens("LM", 'L', "M 1800x1300 at (300, 60), ordinary (its own)");
            }
        }

        // The monitor away at the start with a fullscreen kept for it.
        let mut story = Story::new(&[('L', L), ('M', M)]);
        story.preset(
            &[('M', (1040, 900), Some((400, 60)), false, true)],
            &[('M', 'L')],
        );
        story.opens("L", 'L', "L 1040x900 centred, fullscreen (lent from M)");
        story.plug('M');
        story.fullscreen(false, None, None);
        assert_eq!(
            story.file(),
            "{'L': 1040x900 at centre, neither, 'M': 1040x900 at (400, 60), fullscreen}"
        );
        story.opens("LM", 'L', "M 1040x900 at (400, 60), fullscreen (its own)");
    }

    /// A state entered, left or carried between two screens: each screen
    /// keeps its own window beneath, and the screen left keeps its state.
    #[test]
    fn states_carried_between_screens() {
        const A: (u32, u32) = (1920, 1080);
        let story = || {
            let mut story = Story::new(&[('A', A), ('B', BIG)]);
            story.preset(&[('A', (1040, 900), Some((400, 90)), false, false)], &[]);
            story.opens("AB", 'A', "A 1040x900 at (400, 90), ordinary (its own)");
            story
        };
        // Dragged to B's top edge and maximised there; Restore puts it on B,
        // or back on A.
        let mut on_b = story();
        on_b.maximise(true, Some('B'), None);
        assert_eq!(
            on_b.file(),
            "{'A': 1040x900 at (400, 90), neither, 'B': 1040x900 no place, maximised}"
        );
        on_b.maximise(false, None, Some(((1037, 897), (760, 270))));
        assert_eq!(
            on_b.file(),
            "{'A': 1040x900 at (400, 90), neither, 'B': 1037x897 at (760, 270), neither}"
        );
        on_b.opens("AB", 'A', "B 1037x897 at (760, 270), ordinary (its own)");
        let mut back = story();
        back.maximise(true, Some('B'), None);
        back.maximise(false, Some('A'), Some(((1040, 900), (400, 90))));
        assert_eq!(
            back.file(),
            "{'A': 1040x900 at (400, 90), neither, 'B': 1040x900 no place, maximised}"
        );
        back.opens("AB", 'A', "A 1040x900 at (400, 90), ordinary (its own)");

        // Maximised on A and carried to B in that state: B's own window
        // stays beneath.
        let mut story = Story::new(&[('A', A), ('B', BIG)]);
        story.preset(
            &[
                ('B', (1400, 900), Some((200, 80)), false, false),
                ('A', (1800, 900), Some((60, 60)), false, false),
            ],
            &[('A', 'B')],
        );
        story.opens("AB", 'A', "A 1800x900 at (60, 60), ordinary (its own)");
        story.maximise(true, None, None);
        story.carry('B');
        assert_eq!(
            story.file(),
            "{'A': 1800x900 at (60, 60), maximised, 'B': 1400x900 at (200, 80), maximised}"
        );
        story.opens("AB", 'A', "B 1400x900 at (200, 80), maximised (its own)");

        // Fullscreen on A, carried to B, left there; the way out lands on A.
        let mut story = Story::new(&[('A', A), ('B', BIG)]);
        story.preset(&[('A', (1040, 900), Some((400, 90)), false, true)], &[]);
        story.opens("AB", 'A', "A 1040x900 at (400, 90), fullscreen (its own)");
        story.carry('B');
        story.fullscreen(false, Some('A'), Some(((1040, 900), (400, 90))));
        assert_eq!(
            story.file(),
            "{'A': 1040x900 at (400, 90), neither, 'B': 1040x900 no place, fullscreen}"
        );
        story.opens("AB", 'A', "A 1040x900 at (400, 90), ordinary (its own)");
        story.opens("A", 'A', "A 1040x900 at (400, 90), ordinary (its own)");

        // Maximised on A, carried to B, restored, dragged back to A.
        let mut story = story_on_a(A);
        story.maximise(true, None, None);
        story.carry('B');
        story.maximise(false, None, Some(((1040, 900), (500, 200))));
        story.rest('A', (1040, 900), (500, 120));
        assert_eq!(
            story.file(),
            "{'A': 1040x900 at (500, 120), neither, 'B': 1040x900 at (500, 200), neither}"
        );
        story.opens("AB", 'A', "A 1040x900 at (500, 120), ordinary (its own)");
    }

    fn story_on_a(a: (u32, u32)) -> Story {
        let mut story = Story::new(&[('A', a), ('B', BIG)]);
        story.preset(&[('A', (1040, 900), Some((400, 90)), false, false)], &[]);
        story.opens("AB", 'A', "A 1040x900 at (400, 90), ordinary (its own)");
        story
    }

    /// A state changed alone keeps the screen's own window, or the one the
    /// opening fitted where the screen had none; and a window that rests a
    /// second on a screen becomes that screen's.
    #[test]
    fn a_state_changed_alone_keeps_the_window_beneath() {
        // A window dragged onto a screen that kept a fullscreen.
        let mut story = Story::new(&[('L', SMALL), ('M', BIG)]);
        story.preset(
            &[
                ('L', (1000, 700), Some((150, 90)), false, true),
                ('M', (1200, 800), Some((380, 70)), false, false),
            ],
            &[('M', 'L')],
        );
        story.opens("LM", 'L', "M 1200x800 at (380, 70), ordinary (its own)");
        story.rest('L', (1200, 800), (100, 60));
        story.opens("LM", 'L', "L 1200x800 at (100, 60), ordinary (its own)");

        // M unplugged, the system puts the window on L, the fullscreen key.
        let mut story = Story::new(&[('L', SMALL), ('M', BIG)]);
        story.preset(
            &[
                ('L', (1000, 700), Some((150, 90)), false, false),
                ('M', (1200, 800), Some((380, 70)), false, false),
            ],
            &[('M', 'L')],
        );
        story.opens("LM", 'L', "M 1200x800 at (380, 70), ordinary (its own)");
        story.unplug('M');
        story.system('L', Some(((1200, 800), (312, 82))), (false, false));
        story.fullscreen(true, None, None);
        assert_eq!(story.arrangement('L'), "1000x700 at (150, 90), fullscreen");

        // A screen where a first run maximises; the player leaves the
        // arrangement's own maximise.
        let mut story = Story::new(&[('S', (1366, 768))]);
        story.preset(&[('S', (1600, 1000), None, true, false)], &[]);
        story.opens("S", 'S', "S 1366x608 centred, maximised (its own, fitted)");
        story.maximise(false, None, None);
        assert_eq!(story.file(), "{'S': 1600x1000 no place, neither}");
        story.opens("S", 'S', "S 1366x608 centred, ordinary (its own, fitted)");

        // A borrowed screen and the fullscreen key alone: the game's own
        // maximise is among the states.
        let mut story = Story::new(&[('S', (1440, 900)), ('M', BIG)]);
        story.preset(&[('M', (1800, 1300), Some((300, 60)), false, false)], &[]);
        story.opens("S", 'S', "S 1440x740 centred, maximised (lent from M)");
        story.fullscreen(true, None, None);
        assert_eq!(
            story.arrangement('S'),
            "1440x740 at centre, maximised+fullscreen"
        );
        story.fullscreen(false, None, None);
        assert_eq!(story.arrangement('S'), "1440x740 at centre, maximised");

        // A place that fails the title-bar test, then the fullscreen key.
        let mut story = Story::new(&[('L', L)]);
        story.preset(&[('L', (1300, 800), Some((200, -900)), false, false)], &[]);
        story.opens("L", 'L', "L 1300x800 centred, ordinary (its own, fitted)");
        story.fullscreen(true, None, None);
        assert_eq!(
            story.arrangement('L'),
            "1300x800 at (200, -900), fullscreen"
        );

        // The monitor's window rested a second on the laptop's screen.
        let mut story = Story::new(&[('L', L), ('M', BIG)]);
        story.preset(
            &[
                ('L', (1300, 800), Some((200, 100)), false, false),
                ('M', (1800, 1300), Some((300, 60)), false, false),
            ],
            &[('M', 'L')],
        );
        story.opens("LM", 'L', "M 1800x1300 at (300, 60), ordinary (its own)");
        story.rest('L', (1800, 1300), (-40, 30));
        story.rest('M', (1800, 1300), (310, 80));
        story.opens("L", 'L', "L 1710x947 centred, ordinary (its own, fitted)");
        assert_eq!(story.arrangement('L'), "1800x1300 at (-40, 30), neither");
    }

    /// What the system does as a screen leaves or returns, and a state the
    /// player then changes alone: the system's window is never written,
    /// a state it entered again on a returning screen keeps that screen's
    /// own window beneath, and the game's own first-run maximise is among
    /// the states a key alone writes, to be lent on.
    #[test]
    fn a_state_changed_alone_after_the_system() {
        // Windows: a state changed alone on a screen the system brought the
        // window to.
        let mut story = Story::new(&[('A', BIG), ('B', M)]);
        story.opens("AB", 'A', "A 1040x900 centred, ordinary (a first run)");
        story.maximise(true, Some('B'), None);
        assert_eq!(story.file(), "{'B': 1040x900 no place, maximised}");
        story.opens("AB", 'A', "B 1040x900 centred, maximised (its own, fitted)");
        story.unplug('B');
        story.system('A', Some(((1920, 1040), (0, 0))), (false, false));
        story.fullscreen(true, None, None);
        assert_eq!(
            story.file(),
            "{'A': 1920x1040 no place, fullscreen, 'B': 1040x900 no place, maximised}"
        );
        story.opens(
            "A",
            'A',
            "A 1920x1040 centred, fullscreen (its own, fitted)",
        );

        // A Mac: zoomed on M, the cable pulled and put back, the system
        // zooms it again, and the player un-zooms on M.
        let mut story = Story::new(&[('L', L), ('M', M)]);
        story.preset(
            &[
                ('L', (1710, 947), Some((0, 90)), false, false),
                ('M', (1800, 1000), Some((60, 40)), true, false),
            ],
            &[('M', 'L')],
        );
        story.opens("LM", 'L', "M 1800x1000 at (60, 40), maximised (its own)");
        story.unplug('M');
        story.system('L', Some(((1710, 1000), (0, 60))), (false, false));
        story.plug('M');
        story.system('M', None, (true, false));
        story.maximise(false, None, Some(((1700, 1000), (100, 40))));
        assert_eq!(
            story.file(),
            "{'L': 1710x947 at (0, 90), neither, 'M': 1800x1000 at (60, 40), neither}"
        );

        // The game's own first-run maximise kept after the fullscreen key
        // alone, and then lent.
        let mut story = Story::new(&[('S', (1440, 900)), ('M', BIG), ('T', M)]);
        story.preset(&[('M', (1800, 1300), Some((300, 60)), false, false)], &[]);
        story.opens("S", 'S', "S 1440x740 centred, maximised (lent from M)");
        story.fullscreen(true, None, None);
        story.fullscreen(false, None, None);
        assert_eq!(story.arrangement('S'), "1440x740 at centre, maximised");
        story.opens("T", 'T', "T 1440x740 centred, maximised (lent from S)");
    }

    /// Where the system put the window where it is, the next rest ends
    /// that, the player's ordinary one too: a later
    /// rest of the system's in a state, with the window put nowhere, leaves
    /// the window beneath it the player's, and it is written when the
    /// player leaves the state.
    #[test]
    fn a_rest_of_the_players_ends_the_systems_putting() {
        let mut story = Story::new(&[('L', L), ('M', M)]);
        story.preset(&[('M', (1800, 1000), Some((60, 40)), false, false)], &[]);
        story.opens("LM", 'L', "M 1800x1000 at (60, 40), ordinary (its own)");
        story.rests.systems_put_it();
        story.rest('M', (1700, 1000), (100, 40));
        assert_eq!(story.arrangement('M'), "1700x1000 at (100, 40), neither");
        story.rests.systems_next();
        story.maximise(true, None, None);
        assert_eq!(story.arrangement('M'), "1700x1000 at (100, 40), neither");
        story.maximise(false, None, Some(((1600, 900), (120, 50))));
        assert_eq!(story.arrangement('M'), "1600x900 at (120, 50), neither");
    }

    /// The game's end, from the last reading: an ordinary window is
    /// written where no flag changed within the guard, a carry where it is
    /// on another screen; a state left and not yet at rest is written for
    /// the screen the window last rested on, where a minimised window
    /// counts as standing; and nothing where the reading shows another.
    #[test]
    fn the_close_goes_by_the_last_reading() {
        // Dragged from M to L, and Command-Q 0.6 s later.
        let mut story = Story::new(&[('L', L), ('M', M)]);
        story.preset(
            &[
                ('L', (1710, 947), Some((0, 90)), false, false),
                ('M', (1800, 1000), Some((60, 40)), false, false),
            ],
            &[('M', 'L')],
        );
        story.opens("LM", 'L', "M 1800x1000 at (60, 40), ordinary (its own)");
        story.close(Some('L'), Some(((1800, 1000), (100, 80))), false, false);
        assert_eq!(
            story.file(),
            "{'L': 1800x1000 at (100, 80), neither, 'M': 1800x1000 at (60, 40), neither}"
        );
        story.opens("LM", 'L', "L 1710x947 centred, ordinary (its own, fitted)");

        // Windows: fullscreen left, minimised half a second later, closed
        // from the taskbar.
        let mut story = Story::new(&[('L', M)]);
        story.preset(&[('L', (1200, 800), Some((100, 100)), false, true)], &[]);
        story.opens("L", 'L', "L 1200x800 at (100, 100), fullscreen (its own)");
        story.leave_unrested(false);
        story.close(None, None, true, true);
        assert_eq!(story.file(), "{'L': 1200x800 at (100, 100), neither}");

        // Maximised on L, dragged by its title bar to M, closed within a
        // second.
        let mut story = Story::new(&[('L', L), ('M', M)]);
        story.preset(
            &[
                ('M', (1040, 900), Some((400, 60)), false, true),
                ('L', (1300, 800), Some((200, 100)), true, false),
            ],
            &[('L', 'M')],
        );
        story.opens("LM", 'L', "L 1300x800 at (200, 100), maximised (its own)");
        story.leave_unrested(true);
        story.close(Some('M'), Some(((1300, 800), (300, 100))), true, false);
        assert_eq!(
            story.file(),
            "{'L': 1300x800 at (200, 100), maximised, 'M': 1040x900 at (400, 60), fullscreen}"
        );
    }
}
