//! A menu the system draws, popped up over a window (`saseon-os`): `AppKit`'s on macOS, Win32's on Windows. It can
//! reach past the window's edge. Elsewhere, and in a test window, there is none, and the design draws its own.

use gpui::{App, Pixels, Point, Window};

pub use saseon_os::menu::Entry;

/// Pops `entries` up at `position` (in the window, from its top left) and, once one is chosen, calls `chosen` with its
/// count among the commands of every level, depth first ([`Entry::Item`]). The menu runs off GPUI's stack, so nothing
/// of the app is borrowed while it is open, and the window is drawn again once it closes. Says whether the system draws
/// menus here: when it does not, nothing is shown.
pub fn pop_up(
    entries: Vec<Entry>,
    position: Point<Pixels>,
    window: &mut Window,
    cx: &mut App,
    chosen: impl FnOnce(usize, &mut Window, &mut App) + 'static,
) -> bool {
    system::pop_up(entries, position, window, cx, chosen)
}

#[cfg(target_os = "macos")]
mod system {
    use gpui::{App, Pixels, Point, Window};
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};

    use super::Entry;

    pub(super) fn pop_up(
        entries: Vec<Entry>,
        position: Point<Pixels>,
        window: &mut Window,
        cx: &mut App,
        chosen: impl FnOnce(usize, &mut Window, &mut App) + 'static,
    ) -> bool {
        let Some(view) =
            HasWindowHandle::window_handle(window)
                .ok()
                .and_then(|handle| match handle.as_raw() {
                    RawWindowHandle::AppKit(appkit) => Some(appkit.ns_view.as_ptr() as usize),
                    _ => None,
                })
        else {
            return false;
        };
        let at = (
            f64::from(f32::from(position.x)),
            f64::from(f32::from(position.y)),
        );
        let handle = gpui::Window::window_handle(window);
        cx.spawn(async move |cx| {
            let choice = saseon_os::menu::pop_up(view, &entries, at);
            cx.update(move |app| {
                handle
                    .update(app, move |_, window, app| {
                        if let Some(choice) = choice {
                            chosen(choice, window, app);
                        }
                        // AppKit's loop ran outside GPUI's: the window is drawn again so it takes the pointer again.
                        window.refresh();
                    })
                    .ok();
            });
        })
        .detach();
        true
    }
}

#[cfg(windows)]
mod system {
    use gpui::{App, Pixels, Point, Window};
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};

    use super::Entry;

    pub(super) fn pop_up(
        entries: Vec<Entry>,
        position: Point<Pixels>,
        window: &mut Window,
        cx: &mut App,
        chosen: impl FnOnce(usize, &mut Window, &mut App) + 'static,
    ) -> bool {
        let Some(hwnd) =
            HasWindowHandle::window_handle(window)
                .ok()
                .and_then(|handle| match handle.as_raw() {
                    RawWindowHandle::Win32(win32) => Some(win32.hwnd.get()),
                    _ => None,
                })
        else {
            return false;
        };
        let scale = window.scale_factor();
        #[expect(
            clippy::cast_possible_truncation,
            reason = "a point in a window, in pixels, is far inside i32"
        )]
        let at = (
            (f32::from(position.x) * scale).round() as i32,
            (f32::from(position.y) * scale).round() as i32,
        );
        let handle = gpui::Window::window_handle(window);
        cx.spawn(async move |cx| {
            let choice = saseon_os::menu::pop_up(hwnd, &entries, at);
            cx.update(move |app| {
                handle
                    .update(app, move |_, window, app| {
                        if let Some(choice) = choice {
                            chosen(choice, window, app);
                        }
                        window.refresh();
                    })
                    .ok();
            });
        })
        .detach();
        true
    }
}

#[cfg(not(any(target_os = "macos", windows)))]
mod system {
    use gpui::{App, Pixels, Point, Window};

    use super::Entry;

    pub(super) fn pop_up(
        _: Vec<Entry>,
        _: Point<Pixels>,
        _: &mut Window,
        _: &mut App,
        _: impl FnOnce(usize, &mut Window, &mut App) + 'static,
    ) -> bool {
        false
    }
}
