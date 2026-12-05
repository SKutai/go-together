//! Thin binary entry point. All crate modules - the headless core and the
//! Bevy client alike - live in the `go_together` library crate (`src/lib.rs`);
//! this binary only starts the Bevy application.
//!
//! A release build for Windows is a program of the Windows subsystem, not
//! the console's, so that starting it opens the game's window and no
//! console beside it. That also means it has no console of its own to write
//! to: Bevy's log and a panic's message go to standard error, which is
//! lost unless whatever started the game handed it somewhere. A debug build
//! keeps the console, where that output is wanted while working on the
//! game. Other targets ignore the attribute. "The Windows executable" in
//! `docs/DISTRIBUTION.md` says what a player sees, and how to keep the log.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    go_together::run();
}
