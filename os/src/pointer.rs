//! The system's pointer, hidden while an app draws one of its own in its place, or made to look like the app's.

/// Whether [`hide`] can hide it here. X11 and Wayland let only the window's own platform code do so.
pub const CAN_HIDE: bool = cfg!(any(target_os = "macos", windows));

/// Whether [`show`] can make it look like the app's here. On Windows GPUI sets its own again before every move, so one
/// set beside it would flicker, and X11 and Wayland let only the window's own platform code set one.
pub const CAN_SHOW: bool = cfg!(target_os = "macos");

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
        system::unhide();
    }
}

/// What a pointer looks like, for [`show`].
#[derive(Clone, Copy, Debug)]
pub struct Look<'a> {
    /// How many pixels wide it is.
    pub width: u32,
    /// How many pixels high it is.
    pub height: u32,
    /// The pixel it points with, across and down from its top left.
    pub tip: (u32, u32),
    /// How many points each of its pixels takes on the screen.
    pub scale: f64,
    /// Blue, green, red and an alpha the colours are not multiplied by for each pixel, row after row.
    pub bgra: &'a [u8],
}

/// The system's pointer looks like the app's for as long as this is kept, and the system moves it as it does its own,
/// apart from any frame the app draws.
#[derive(Debug)]
#[must_use = "the system's own look comes back when this is dropped"]
pub struct Shown(system::Shown);

/// Makes the system's pointer look like `look` over the `AppKit` view whose address is `view` (the one
/// `raw-window-handle` gives for a GPUI window), each time its window is the one at the front, until what it gives back
/// is dropped. None where it cannot ([`CAN_SHOW`]), off the main thread, for a view not among the app's windows', and
/// when `look` has no pixels or not as many as it says.
pub fn show(view: usize, look: &Look<'_>) -> Option<Shown> {
    system::Shown::new(view, look).map(Shown)
}

impl Shown {
    /// Makes it look like `look` from now on, unless `look` has no pixels or not as many as it says.
    pub fn change(&mut self, look: &Look<'_>) {
        self.0.change(look);
    }
}

#[cfg(target_os = "macos")]
mod system {
    #![expect(
        unsafe_code,
        reason = "a view of our own is a class of Objective-C, and AppKit takes the pixels of a picture only through \
                  pointers"
    )]

    use std::cell::RefCell;

    use objc2::rc::Retained;
    use objc2::{
        AllocAnyThread as _, DefinedClass as _, MainThreadMarker, MainThreadOnly, define_class,
        msg_send,
    };
    use objc2_app_kit::{
        NSAutoresizingMaskOptions, NSBitmapFormat, NSBitmapImageRep, NSCursor,
        NSDeviceRGBColorSpace, NSEvent, NSImage, NSView,
    };
    use objc2_foundation::{NSPoint, NSSize};

    use super::Look;
    use crate::view::view_at;

    /// `AppKit` counts each hide against an unhide, and shows the pointer over other apps whatever the count is.
    pub(super) fn hide() -> bool {
        let on_main = MainThreadMarker::new().is_some();
        if on_main {
            NSCursor::hide();
        }
        on_main
    }

    pub(super) fn unhide() {
        NSCursor::unhide();
    }

    define_class!(
        // SAFETY: `NSView` asks of a subclass that it is made and used on the main thread, which the class says of
        // itself. The methods are the view's own, with the signatures it gives them.
        #[unsafe(super(NSView))]
        #[thread_kind = MainThreadOnly]
        #[name = "SaseonPointerView"]
        #[ivars = RefCell<Option<Retained<NSCursor>>>]
        #[derive(Debug)]
        struct Cover;

        impl Cover {
            #[unsafe(method(resetCursorRects))]
            fn reset_cursor_rects(&self) {
                let cursor = self.ivars().borrow().clone();
                if let Some(cursor) = cursor {
                    self.addCursorRect_cursor(self.bounds(), &cursor);
                }
            }

            // `AppKit` takes the pointer from the view the mouse is on. What the mouse does there goes on to GPUI's view,
            // the next to answer. With no pointer to give, this one is not there for the mouse.
            #[unsafe(method_id(hitTest:))]
            fn hit_test(&self, at: NSPoint) -> Option<Retained<NSView>> {
                if self.ivars().borrow().is_some() {
                    // SAFETY: the method this one stands in for, with the point it was given.
                    unsafe { msg_send![super(self), hitTest: at] }
                } else {
                    None
                }
            }

            // Asked of the view the mouse is on, and not passed on: whether the press that brings the window to the
            // front counts, and whether one in the title bar moves the window.
            #[unsafe(method(acceptsFirstMouse:))]
            fn accepts_first_mouse(&self, event: Option<&NSEvent>) -> bool {
                self.below().is_some_and(|view| view.acceptsFirstMouse(event))
            }

            #[unsafe(method(mouseDownCanMoveWindow))]
            fn mouse_down_can_move_window(&self) -> bool {
                self.below().is_some_and(|view| view.mouseDownCanMoveWindow())
            }
        }
    );

    impl Cover {
        /// The one over `view`, put there the first time. It stays: `AppKit` gives the release to the view that had the
        /// press, and to none when that one is gone, so GPUI would think the button held.
        fn over(view: &NSView, on_main: MainThreadMarker) -> Retained<Self> {
            let there = view.subviews().iter().find_map(|view| view.downcast().ok());
            there.unwrap_or_else(|| {
                let cover = Self::alloc(on_main).set_ivars(RefCell::new(None));
                // SAFETY: `initWithFrame:` is the initialiser `NSView` names, called once on the object just allocated.
                let cover: Retained<Self> =
                    unsafe { msg_send![super(cover), initWithFrame: view.bounds()] };
                cover.setAutoresizingMask(
                    NSAutoresizingMaskOptions::ViewWidthSizable
                        | NSAutoresizingMaskOptions::ViewHeightSizable,
                );
                view.addSubview(&cover);
                cover
            })
        }

        /// GPUI's view.
        fn below(&self) -> Option<Retained<NSView>> {
            // SAFETY: `AppKit` keeps the view this one is in for as long as it is in it, and what is given back is
            // retained before anything else runs.
            unsafe { self.superview() }
        }

        /// The pointer looks like `cursor` from now on, or as GPUI says with none.
        fn give(&self, cursor: Option<Retained<NSCursor>>) {
            self.ivars().replace(cursor);
            if let Some(window) = self.window() {
                window.invalidateCursorRectsForView(self);
            }
        }
    }

    /// `AppKit` asks the views of a window what the pointer looks like over them each time it lays them out or the window
    /// comes to the front, and shows what they say. One that is only set (`NSCursor::set`) is gone with the next of
    /// these, so a clear view over GPUI's says it.
    #[derive(Debug)]
    pub(super) struct Shown {
        cover: Retained<Cover>,
        cursor: Retained<NSCursor>,
    }

    impl Shown {
        pub(super) fn new(view: usize, look: &Look<'_>) -> Option<Self> {
            let on_main = MainThreadMarker::new()?;
            let cursor = cursor(look)?;
            let view = view_at(view, on_main)?;
            let cover = Cover::over(&view, on_main);
            cover.give(Some(cursor.clone()));
            Some(Self { cover, cursor })
        }

        pub(super) fn change(&mut self, look: &Look<'_>) {
            if let Some(cursor) = cursor(look) {
                self.cover.give(Some(cursor.clone()));
                self.cursor = cursor;
            }
        }
    }

    impl Drop for Shown {
        fn drop(&mut self) {
            // The mouse may have gone straight to where another is shown, which gave its own by now.
            let is_own = |cursor: &Retained<NSCursor>| {
                Retained::as_ptr(cursor) == Retained::as_ptr(&self.cursor)
            };
            if self.cover.ivars().borrow().as_ref().is_some_and(is_own) {
                self.cover.give(None);
            }
        }
    }

    fn cursor(look: &Look<'_>) -> Option<Retained<NSCursor>> {
        let tip = NSPoint::new(
            f64::from(look.tip.0) * look.scale,
            f64::from(look.tip.1) * look.scale,
        );
        let image = image(look)?;
        Some(NSCursor::initWithImage_hotSpot(
            NSCursor::alloc(),
            &image,
            tip,
        ))
    }

    /// The pixels as a picture of the size they take on the screen.
    fn image(look: &Look<'_>) -> Option<Retained<NSImage>> {
        let pixels = pixels(look)?;
        let size = NSSize::new(
            f64::from(look.width) * look.scale,
            f64::from(look.height) * look.scale,
        );
        pixels.setSize(size);
        let image = NSImage::initWithSize(NSImage::alloc(), size);
        image.addRepresentation(&pixels);
        Some(image)
    }

    fn pixels(look: &Look<'_>) -> Option<Retained<NSBitmapImageRep>> {
        let row = usize::try_from(look.width).ok()?.checked_mul(4)?;
        let length = row.checked_mul(usize::try_from(look.height).ok()?)?;
        if length == 0 || look.bgra.len() != length {
            return None;
        }
        // AppKit wants red first.
        let mut rgba = look.bgra.to_vec();
        for pixel in rgba.as_chunks_mut::<4>().0 {
            pixel.swap(0, 2);
        }
        // SAFETY: with no planes given `AppKit` keeps memory of its own for the pixels: one plane of `height` rows of
        // `row` bytes, `length` in all, which is what is copied there. The picture is new, so nothing else reads or
        // writes that memory meanwhile. The colour space's name is a constant `AppKit` sets before any code of the app
        // runs and never changes.
        unsafe {
            let pixels = NSBitmapImageRep::initWithBitmapDataPlanes_pixelsWide_pixelsHigh_bitsPerSample_samplesPerPixel_hasAlpha_isPlanar_colorSpaceName_bitmapFormat_bytesPerRow_bitsPerPixel(
                NSBitmapImageRep::alloc(),
                std::ptr::null_mut(),
                isize::try_from(look.width).ok()?,
                isize::try_from(look.height).ok()?,
                8,
                4,
                true,
                false,
                NSDeviceRGBColorSpace,
                NSBitmapFormat::AlphaNonpremultiplied,
                isize::try_from(row).ok()?,
                32,
            )?;
            let data = pixels.bitmapData();
            if data.is_null() {
                return None;
            }
            std::ptr::copy_nonoverlapping(rgba.as_ptr(), data, length);
            Some(pixels)
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        /// Red, then blue that half shows through.
        const LOOK: Look<'_> = Look {
            width: 2,
            height: 1,
            tip: (1, 0),
            scale: 0.5,
            bgra: &[0, 0, 0xff, 0xff, 0xff, 0, 0, 0x80],
        };

        #[test]
        fn a_look_is_a_picture_with_red_first_of_the_size_it_has_on_the_screen() {
            let image = image(&LOOK).expect("two pixels");
            assert_eq!(image.size(), NSSize::new(1., 0.5));

            let pixels = pixels(&LOOK).expect("two pixels");
            // SAFETY: the picture is one row of two pixels of four bytes, and is kept until they are read.
            let bytes = unsafe { std::slice::from_raw_parts(pixels.bitmapData(), 8) };
            assert_eq!(bytes, [0xff, 0, 0, 0xff, 0, 0, 0xff, 0x80]);
        }

        #[test]
        fn a_look_without_as_many_pixels_as_it_says_is_no_picture() {
            for (width, bgra) in [(3, LOOK.bgra), (0, &[][..])] {
                assert!(
                    image(&Look {
                        width,
                        bgra,
                        ..LOOK
                    })
                    .is_none()
                );
            }
        }
    }
}

#[cfg(windows)]
mod system {
    use windows_sys::Win32::UI::WindowsAndMessaging::ShowCursor;

    pub(super) use super::nowhere::Shown;

    /// Windows counts each hide against a show, for this thread's windows alone.
    pub(super) fn hide() -> bool {
        count(false);
        true
    }

    pub(super) fn unhide() {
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
    pub(super) use super::nowhere::Shown;

    pub(super) fn hide() -> bool {
        false
    }

    pub(super) fn unhide() {}
}

/// A pointer of the app's where the system's cannot look like it: there is none.
#[cfg(not(target_os = "macos"))]
mod nowhere {
    use super::Look;

    #[derive(Debug)]
    pub(super) enum Shown {}

    impl Shown {
        pub(super) fn new(_: usize, _: &Look<'_>) -> Option<Self> {
            None
        }

        pub(super) fn change(&mut self, _: &Look<'_>) {
            match *self {}
        }
    }
}
