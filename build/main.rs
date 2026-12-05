//! The build script. When the game is built for Windows it gives the executable
//! its icon and its version information, as resources; for every other target
//! it does nothing. `windows_resources` writes them, and
//! `docs/DISTRIBUTION.md`, "The Windows executable", describes them.

mod windows_resources;

use std::env;
use std::fs;
use std::path::Path;

use windows_resources::{Description, Machine, Version};

/// The icon the executable shows for itself: in Explorer, on a shortcut, in
/// the Start menu and on a pinned taskbar button.
const ICON: &str = "icons/go-together.ico";

/// The file whose copyright line the version information repeats.
const LICENSE: &str = "LICENSE";

/// The game's name, as the version information gives it.
const NAME: &str = "Go Together";

/// The executable's file name without `.exe`, as `[[bin]]` in `Cargo.toml`
/// names it.
const EXECUTABLE: &str = "go-together";

fn main() {
    // On every target, so that this runs again only when one of these changes,
    // or the package's version, which gives the build a directory of its own: a
    // build script that names nothing to watch runs again after any change to
    // the package, a document included, and the crate is then compiled again
    // too.
    println!("cargo::rerun-if-changed=build");
    println!("cargo::rerun-if-changed={ICON}");
    println!("cargo::rerun-if-changed={LICENSE}");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    if let Err(message) = give_the_executable_its_resources() {
        println!("cargo::error={message}");
    }
}

/// Writes the resources' object into this build's output directory and has
/// Cargo pass it to the linker when it links the executable. Cargo runs a
/// build script in the package's own directory, which the paths above are
/// relative to.
fn give_the_executable_its_resources() -> Result<(), String> {
    let machine = Machine::of(&cargo_variable("CARGO_CFG_TARGET_ARCH")?)?;
    let version = cargo_variable("CARGO_PKG_VERSION")?;
    let version = Version::parse(&version)?;
    let icon = fs::read(ICON).map_err(|error| format!("cannot read {ICON}: {error}"))?;
    let license =
        fs::read_to_string(LICENSE).map_err(|error| format!("cannot read {LICENSE}: {error}"))?;
    let copyright = windows_resources::copyright_line(&license)?;
    let description = Description {
        name: NAME,
        executable: EXECUTABLE,
        copyright,
    };
    let object = windows_resources::object(&machine, &icon, &version, &description)?;

    let output = cargo_variable("OUT_DIR")?;
    let path = Path::new(&output).join("resources.o");
    fs::write(&path, object)
        .map_err(|error| format!("cannot write {}: {error}", path.display()))?;
    // Only the binary target is given the object: the executable, and the
    // test harness Cargo builds from the same source when it tests the
    // binary. A library has no resources, and the integration tests do not
    // need them.
    println!("cargo::rustc-link-arg-bins={}", path.display());
    Ok(())
}

/// A variable Cargo sets for a build script.
fn cargo_variable(name: &str) -> Result<String, String> {
    env::var(name).map_err(|error| format!("Cargo did not set {name} as expected: {error}"))
}
