//! What a title strip does, which a design draws: the window's three keys and where the system puts them, what each
//! does, and what a press and a double click on the strip do, as the system does on its own title bars.

use gpui::{App, Global, OperatingSystem, Window};

/// A key of a window's strip.
#[non_exhaustive]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum WindowKey {
    /// Close: what the app's Close does ([`crate::app::close`]), unless the strip is given another.
    Close,
    /// Minimize.
    Minimize,
    /// Full Screen or Exit Full Screen on macOS, Maximize or Restore elsewhere.
    Zoom,
}

/// Which end of the strip the keys stand at.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Side {
    /// macOS: Close, Minimize and Full Screen from the left, where the system's own buttons stand.
    Start,
    /// Elsewhere: Minimize, Maximize and Close at the right.
    End,
}

impl Side {
    /// Where `os` puts a window's keys.
    pub fn of(os: OperatingSystem) -> Self {
        if matches!(os, OperatingSystem::Mac) {
            Self::Start
        } else {
            Self::End
        }
    }
}

/// The system a window's keys are laid out for, when a test names one ([`lay_out_for`]); otherwise they follow the
/// system GPUI says the app runs on.
struct LaidOutFor(OperatingSystem);

impl Global for LaidOutFor {}

/// Lays out every window's keys as on `os`, whatever system the app runs on: what a test does so what it keeps is the
/// same everywhere (saseon's `test::system`).
pub fn lay_out_for(cx: &mut App, os: OperatingSystem) {
    cx.set_global(LaidOutFor(os));
}

/// The system the keys are laid out for.
pub fn system(cx: &App) -> OperatingSystem {
    cx.try_global::<LaidOutFor>()
        .map_or_else(|| cx.platform_info().os, |named| named.0)
}

/// The names of the third key on `os`, while the window does not fill the screen and while it does: the system's.
pub fn zoom_names(os: OperatingSystem) -> (&'static str, &'static str) {
    if matches!(os, OperatingSystem::Mac) {
        ("Full Screen", "Exit Full Screen")
    } else {
        ("Maximize", "Restore")
    }
}

/// What the Minimize key does.
pub fn minimize(window: &mut Window) {
    window.minimize_window();
}

/// What the third key does: on macOS what the system's green button does, the window fills a space of its own, full
/// screen, and the key brings it back; elsewhere it maximises the window and restores it.
pub fn zoom(window: &mut Window) {
    if cfg!(target_os = "macos") {
        window.toggle_fullscreen();
    } else {
        window.zoom_window();
    }
}

/// Whether the third key has done its work: the window is full screen on macOS, maximised elsewhere. Its name is then
/// the second of [`zoom_names`].
pub fn is_zoomed(window: &Window) -> bool {
    if cfg!(target_os = "macos") {
        window.is_fullscreen()
    } else {
        window.is_maximized()
    }
}

/// Whether a press on the strip moves the window here: everywhere but on Windows, where the strip is the window's
/// caption area and the system moves it.
pub const STRIP_MOVES: bool = !cfg!(windows);

/// What a press on the strip, away from its keys, does: pressed once it moves the window; pressed twice it does what the
/// system does on its own title bars: on macOS what "Double-click a window's title bar" in the system settings says
/// (Fill, Zoom, Minimize or nothing, never full screen); elsewhere, Maximize. A full screen window stays where it is.
pub fn press_strip(click_count: usize, window: &mut Window) {
    if window.is_fullscreen() {
        return;
    }
    if click_count != 2 {
        // Native movement may consume the corresponding pointer-up event.
        window.release_pointer();
        window.start_window_move();
    } else if cfg!(target_os = "macos") {
        window.titlebar_double_click();
    } else {
        window.zoom_window();
    }
}
