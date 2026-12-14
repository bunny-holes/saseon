//! The calls saseon makes to the system that Rust cannot make safe, kept apart so saseon itself forbids `unsafe`. Each
//! says why it is sound.

#![deny(unsafe_code)]

/// Asks Windows 11 to leave the corners of the window `hwnd` square. Windows 10 has no such choice and says so, which
/// changes nothing.
#[cfg(windows)]
#[expect(
    unsafe_code,
    reason = "DWM has no safe way to set a window's corner preference"
)]
pub fn square_corners(hwnd: isize) {
    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::Graphics::Dwm::{
        DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DONOTROUND, DwmSetWindowAttribute,
    };

    let preference = DWMWCP_DONOTROUND;
    // SAFETY: `hwnd` is the handle of a live window, and the attribute's value points to a live
    // `DWM_WINDOW_CORNER_PREFERENCE`, of the size passed, for the length of the call. The result, which says only
    // whether this Windows has the choice, is let go.
    unsafe {
        DwmSetWindowAttribute(
            hwnd as HWND,
            DWMWA_WINDOW_CORNER_PREFERENCE as u32,
            std::ptr::from_ref(&preference).cast(),
            size_of_val(&preference) as u32,
        );
    }
}

/// Whether Windows animates its windows' controls and elements: "Animation effects" in its settings, off for people who
/// ask for less motion. `None` when Windows does not say.
#[cfg(windows)]
#[expect(
    unsafe_code,
    reason = "Windows reads its settings only through SystemParametersInfo"
)]
pub fn animates() -> Option<bool> {
    use windows_sys::Win32::Foundation::FALSE;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SPI_GETCLIENTAREAANIMATION, SystemParametersInfoW,
    };

    let mut on = FALSE;
    // SAFETY: SPI_GETCLIENTAREAANIMATION writes one BOOL to the pointer it is given, which points to `on`, live and of
    // that type for the length of the call; it reads no other argument and writes no setting.
    let read = unsafe {
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            std::ptr::from_mut(&mut on).cast(),
            0,
        )
    };
    (read != FALSE).then_some(on != FALSE)
}

/// Calls `changed` on the main thread each time the system's Reduce Motion is turned on or off, for as long as the
/// [`Watch`] it gives back is kept.
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub fn watch_reduce_motion(changed: impl Fn() + Send + Sync + 'static) -> Watch {
    apple::watch_reduce_motion(changed)
}

/// Watching a setting of the system: it stops when this is dropped.
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub struct Watch(
    #[expect(dead_code, reason = "kept only to be dropped, which stops the watch")] apple::Observer,
);

#[cfg(any(target_os = "macos", target_os = "ios"))]
mod apple {
    use block2::RcBlock;
    use objc2::rc::Retained;
    use objc2::runtime::{NSObjectProtocol, ProtocolObject};
    use objc2_foundation::{NSNotification, NSNotificationCenter, NSOperationQueue};

    /// The notification centre and the token of the block added to it.
    pub(super) struct Observer {
        center: Retained<NSNotificationCenter>,
        token: Retained<ProtocolObject<dyn NSObjectProtocol>>,
    }

    impl Drop for Observer {
        fn drop(&mut self) {
            #[expect(
                unsafe_code,
                reason = "Foundation removes an observer only through an unsafe method"
            )]
            // SAFETY: the token is the one `addObserverForName:object:queue:usingBlock:` gave back for this centre, and
            // is removed once, here.
            unsafe {
                let observer: &objc2::runtime::AnyObject = self.token.as_ref();
                self.center.removeObserver(observer);
            }
        }
    }

    /// Where the system says that Reduce Motion changed: `AppKit` posts it to the workspace's own centre.
    #[cfg(target_os = "macos")]
    fn center_and_name() -> (
        Retained<NSNotificationCenter>,
        &'static objc2_foundation::NSNotificationName,
    ) {
        use objc2_app_kit::{
            NSWorkspace, NSWorkspaceAccessibilityDisplayOptionsDidChangeNotification,
        };
        #[expect(
            unsafe_code,
            reason = "a static of AppKit is read through an unsafe extern"
        )]
        // SAFETY: the name is a constant `AppKit` sets before any code of the app runs and never changes.
        let name = unsafe { NSWorkspaceAccessibilityDisplayOptionsDidChangeNotification };
        (NSWorkspace::sharedWorkspace().notificationCenter(), name)
    }

    /// Where the system says that Reduce Motion changed: `UIKit` posts it to the default centre.
    #[cfg(target_os = "ios")]
    fn center_and_name() -> (
        Retained<NSNotificationCenter>,
        &'static objc2_foundation::NSNotificationName,
    ) {
        use objc2_ui_kit::UIAccessibilityReduceMotionStatusDidChangeNotification;
        #[expect(
            unsafe_code,
            reason = "a static of UIKit is read through an unsafe extern"
        )]
        // SAFETY: the name is a constant `UIKit` sets before any code of the app runs and never changes.
        let name = unsafe { UIAccessibilityReduceMotionStatusDidChangeNotification };
        (NSNotificationCenter::defaultCenter(), name)
    }

    pub(super) fn watch_reduce_motion(changed: impl Fn() + Send + Sync + 'static) -> super::Watch {
        let (center, name) = center_and_name();
        let block = RcBlock::new(move |_: std::ptr::NonNull<NSNotification>| changed());
        let queue = NSOperationQueue::mainQueue();
        #[expect(
            unsafe_code,
            reason = "Foundation adds a block observer only through an unsafe method"
        )]
        // SAFETY: no object is named, so any sender's notification of this name comes; the main queue runs the block on
        // the main thread, which is all the block asks; and the block is `Send` and `Sync`, as a block another thread
        // may hold must be. The centre keeps a copy of the block until the token is removed.
        let token = unsafe {
            center.addObserverForName_object_queue_usingBlock(
                Some(name),
                None,
                Some(&queue),
                &block,
            )
        };
        super::Watch(Observer { center, token })
    }
}
