//! The window's icon, where the game is what gives the window one.
//!
//! Two desktops take a window's icon from the program that owns the window.
//! **Windows** shows a small one in the title bar and a large one in the
//! taskbar and the Alt-Tab list, and asks for each at the size the monitor's
//! scale makes it: 16 and 32 pixels at 100%, 24 and 48 at 150%, 32 and 64 at
//! 200%. **X11** takes one image and leaves each panel, dock and switcher to
//! scale it to the size it draws. The other hosts take the icon from
//! somewhere else, and winit, the windowing library under Bevy, ignores one
//! set on a window there: a Mac from the application's bundle, Wayland from
//! a desktop entry, and a browser from the page. So [`host_setter`] is
//! `None` on a Mac, and a Linux build sets an icon that only X11 uses.
//!
//! The images are the icon's own renders, embedded as raw pixels: four bytes
//! a pixel, red, green, blue and alpha, rows from the top. `tools/render_icons.py`
//! writes them into `icons/window/` beside the PNG of each size, and its
//! `--check` holds each to that PNG, so nothing here decodes an image and no
//! decoder is built for it. A size of 16 to 64 pixels is drawn for its own
//! pixel grid, which is why a size is picked and never scaled here: Windows
//! is given the image of exactly the size it asks for wherever there is one,
//! the next one up where there is not, and scales that down itself.
//!
//! Bevy has no window icon of its own, so this reaches winit's window
//! through `bevy::winit::WINIT_WINDOWS`, as `crate::app::window` does for
//! fullscreen, and names winit's `Icon` type, which Bevy does not re-export.
//! That is one of the two uses the code makes of the `winit` dependency in
//! `Cargo.toml` - `super::window_memory` names winit's window, monitor and
//! fullscreen types to read the window by - and the dependency also
//! switches on one of winit's features for the Linux build (the comment
//! there says why).

use bevy::prelude::Entity;
use winit::window::{Icon, Window};

/// One embedded image: its side in pixels, and its pixels.
struct Image {
    side: u32,
    rgba: &'static [u8],
}

/// Every embedded image, smallest first.
const IMAGES: [Image; 8] = [
    Image {
        side: 16,
        rgba: include_bytes!("../../icons/window/go-together-16.rgba"),
    },
    Image {
        side: 20,
        rgba: include_bytes!("../../icons/window/go-together-20.rgba"),
    },
    Image {
        side: 24,
        rgba: include_bytes!("../../icons/window/go-together-24.rgba"),
    },
    Image {
        side: 32,
        rgba: include_bytes!("../../icons/window/go-together-32.rgba"),
    },
    Image {
        side: 40,
        rgba: include_bytes!("../../icons/window/go-together-40.rgba"),
    },
    Image {
        side: 48,
        rgba: include_bytes!("../../icons/window/go-together-48.rgba"),
    },
    Image {
        side: 64,
        rgba: include_bytes!("../../icons/window/go-together-64.rgba"),
    },
    Image {
        side: 128,
        rgba: include_bytes!("../../icons/window/go-together-128.rgba"),
    },
];

/// The side of a small icon on Windows at a scale of one: the title bar's.
#[cfg(any(target_os = "windows", test))]
const SMALL_SIDE: f32 = 16.0;

/// The side of a large icon on Windows at a scale of one: the taskbar's and
/// the Alt-Tab list's.
#[cfg(any(target_os = "windows", test))]
const LARGE_SIDE: f32 = 32.0;

/// The side of the one image X11 is given. A panel draws an icon at 16 to
/// 48 pixels and a window switcher at 32 to 64 or so, and each scales what
/// it is given, so the image is the largest of those: scaled down it keeps
/// its two-pixel lines, where a larger, finer drawing would lose them.
#[cfg(not(target_os = "windows"))]
const ONE_IMAGE_SIDE: u32 = 64;

/// The smallest image at least `side` pixels across, and the largest there
/// is where none is.
fn image_for(side: u32) -> &'static Image {
    IMAGES
        .iter()
        .find(|image| image.side >= side)
        .unwrap_or(&IMAGES[IMAGES.len() - 1])
}

/// An icon `at_one` pixels across at a scale of one, as a window drawn at
/// `scale_factor` asks for it: 16 at 1.5 is 24.
#[cfg(any(target_os = "windows", test))]
fn scaled(at_one: f32, scale_factor: f32) -> u32 {
    (at_one * scale_factor).round() as u32
}

/// winit's icon from the image for `side`, or `None` where winit cannot
/// make one. An image that is not the size it says is one way, which a
/// test below rules out; on Windows the system refusing to create the icon
/// is another, which nothing here can rule out. A `None` must not reach
/// winit: handed one, it does not leave the window's icon alone but takes
/// it away, so [`apply`] sets only an icon it has.
fn icon(side: u32) -> Option<Icon> {
    let image = image_for(side);
    Icon::from_rgba(image.rgba.to_vec(), image.side, image.side).ok()
}

/// Sets the icon of the window `entity` names for the scale factor it is
/// drawn at, and answers whether winit had a window by that name yet: an
/// icon that could not be made is not a reason to ask again every frame,
/// and the next change of scale or repeat tries again. On the main thread
/// only, where winit's windows live.
fn set(entity: Entity, scale_factor: f32) -> bool {
    bevy::winit::WINIT_WINDOWS.with_borrow(|windows| {
        let Some(window) = windows.get_window(entity) else {
            return false;
        };
        apply(window, scale_factor);
        true
    })
}

/// On Windows: the small icon and the large one, each at the size the
/// scale factor makes it. One that could not be made is left out, and the
/// window keeps what it was showing.
#[cfg(target_os = "windows")]
fn apply(window: &Window, scale_factor: f32) {
    use winit::platform::windows::WindowExtWindows;

    if let Some(small) = icon(scaled(SMALL_SIDE, scale_factor)) {
        window.set_window_icon(Some(small));
    }
    if let Some(large) = icon(scaled(LARGE_SIDE, scale_factor)) {
        window.set_taskbar_icon(Some(large));
    }
}

/// Everywhere else: one image, whatever the scale factor, for the desktop
/// to scale. If it could not be made, the window keeps what it was showing.
#[cfg(not(target_os = "windows"))]
fn apply(window: &Window, _scale_factor: f32) {
    if let Some(image) = icon(ONE_IMAGE_SIDE) {
        window.set_window_icon(Some(image));
    }
}

/// How this host's window is given its icon: [`set`], or `None` on a Mac,
/// where the icon is the application bundle's and one set on a window is
/// ignored.
pub(super) fn host_setter() -> Option<fn(Entity, f32) -> bool> {
    if cfg!(target_os = "macos") {
        None
    } else {
        Some(set)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_embedded_image_is_the_size_it_says() {
        for image in &IMAGES {
            assert_eq!(
                image.rgba.len(),
                (image.side * image.side * 4) as usize,
                "the {}-pixel image",
                image.side
            );
            assert!(
                Icon::from_rgba(image.rgba.to_vec(), image.side, image.side).is_ok(),
                "winit refuses the {}-pixel image",
                image.side
            );
        }
        assert!(
            IMAGES.windows(2).all(|pair| pair[0].side < pair[1].side),
            "image_for takes the first that is large enough, so they stand smallest first"
        );
    }

    /// The icon is a board with three stones on it, so no image is blank:
    /// each has opaque pixels, and both a near-white and a near-black one
    /// among them. A file of zeros, or one that was cut short and padded,
    /// would pass the test of its length and fail this.
    #[test]
    fn every_embedded_image_shows_a_light_and_a_dark_stone() {
        for image in &IMAGES {
            let (pixels, _) = image.rgba.as_chunks::<4>();
            let opaque: Vec<&[u8; 4]> = pixels.iter().filter(|pixel| pixel[3] == 255).collect();
            assert!(
                opaque.len() * 2 > image.rgba.len() / 4,
                "most of the {}-pixel image is the opaque board",
                image.side
            );
            assert!(
                opaque
                    .iter()
                    .any(|pixel| pixel[..3].iter().all(|&c| c >= 240)),
                "the {}-pixel image has no white stone",
                image.side
            );
            assert!(
                opaque
                    .iter()
                    .any(|pixel| pixel[..3].iter().all(|&c| c <= 48)),
                "the {}-pixel image has no black stone",
                image.side
            );
        }
    }

    #[test]
    fn an_image_is_picked_whole_and_never_smaller_than_asked() {
        // Every size Windows asks for at its common scales has an image of
        // its own.
        for exact in [16, 20, 24, 32, 40, 48, 64] {
            assert_eq!(image_for(exact).side, exact);
        }
        // Between two, the next one up, for the system to scale down.
        assert_eq!(image_for(28).side, 32);
        assert_eq!(image_for(56).side, 64);
        assert_eq!(image_for(96).side, 128);
        // Past the largest, the largest.
        assert_eq!(image_for(1).side, 16);
        assert_eq!(image_for(512).side, 128);
    }

    #[test]
    fn windows_icon_sizes_follow_the_scale_factor() {
        for (scale_factor, small, large) in [
            (1.0, 16, 32),
            (1.25, 20, 40),
            (1.5, 24, 48),
            (1.75, 28, 56),
            (2.0, 32, 64),
            (3.0, 48, 96),
        ] {
            assert_eq!(scaled(SMALL_SIDE, scale_factor), small);
            assert_eq!(scaled(LARGE_SIDE, scale_factor), large);
        }
    }

    #[test]
    fn a_mac_is_the_one_desktop_given_no_window_icon() {
        assert_eq!(host_setter().is_none(), cfg!(target_os = "macos"));
    }
}
