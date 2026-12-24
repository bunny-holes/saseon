//! The system's pointer, hidden while an app draws one of its own in its place.

/// Whether [`hide`] can hide it here. X11 and Wayland let only the window's own platform code do so.
pub const CAN_HIDE: bool = cfg!(any(target_os = "macos", windows));

/// The system's pointer is hidden for as long as this is kept. Kept by several at once, it comes back with the last.
#[derive(Debug)]
#[must_use = "the pointer comes back when this is dropped"]
pub struct Hidden {
    /// The system counts on one thread, so this stays on it.
    _on_this_thread: std::marker::PhantomData<*const ()>,
}

/// Hides the system's pointer over the app's windows until what it gives back is dropped. None where it cannot, and on
/// macOS off the main thread.
pub fn hide() -> Option<Hidden> {
    system::hide().then_some(Hidden {
        _on_this_thread: std::marker::PhantomData,
    })
}

impl Drop for Hidden {
    fn drop(&mut self) {
        system::show();
    }
}

#[cfg(target_os = "macos")]
mod system {
    use objc2::MainThreadMarker;
    use objc2_app_kit::NSCursor;

    /// `AppKit` counts each hide against an unhide, and shows the pointer over other apps whatever the count is.
    pub(super) fn hide() -> bool {
        let on_main = MainThreadMarker::new().is_some();
        if on_main {
            NSCursor::hide();
        }
        on_main
    }

    pub(super) fn show() {
        NSCursor::unhide();
    }
}

#[cfg(windows)]
mod system {
    use windows_sys::Win32::UI::WindowsAndMessaging::ShowCursor;

    /// Windows counts each hide against a show, for this thread's windows alone.
    pub(super) fn hide() -> bool {
        count(false);
        true
    }

    pub(super) fn show() {
        count(true);
    }

    #[expect(unsafe_code, reason = "Windows changes the count only through a call")]
    fn count(up: bool) {
        // SAFETY: it takes no pointer and touches only the count of the thread that calls it.
        let _ = unsafe { ShowCursor(i32::from(up)) };
    }
}

#[cfg(not(any(target_os = "macos", windows)))]
mod system {
    pub(super) fn hide() -> bool {
        false
    }

    pub(super) fn show() {}
}
