//! A window and the view in it: [`open_window`] opens one with its view under the root the design gives, and [`view`]
//! finds that view again. The system frames the window.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use gpui::{
    AnyWeakEntity, AnyWindowHandle, App, Entity, Global, Render, Task, Window, WindowId,
    WindowOptions,
};

/// Whether a window here is framed, so that someone draws buttons to close it: not on a phone or in a browser.
pub const FRAMED: bool = !cfg!(any(
    target_os = "ios",
    target_os = "android",
    target_family = "wasm"
));

/// Opens a window as `App::open_window` opens one with `options` and `build`, and gives the window and the view `build`
/// made. `root` puts the view under the window's root, as the design wants it. The app finds the view of a window among
/// `cx.windows()` with [`view`].
pub fn open_window<V: 'static + Render, R: 'static + Render>(
    options: WindowOptions,
    cx: &mut App,
    build: impl FnOnce(&mut Window, &mut App) -> Entity<V> + 'static,
    root: impl FnOnce(Entity<V>, &mut Window, &mut App) -> Entity<R> + 'static,
) -> Task<gpui::Result<(AnyWindowHandle, Entity<V>)>> {
    // Without `init`, the window still leaves the table when it closes.
    keep_views(cx);
    let made = Rc::new(RefCell::new(None));
    let opened = cx.open_window(options, {
        let made = made.clone();
        move |window, cx| {
            let view = build(window, cx);
            let id = window.window_handle().window_id();
            cx.default_global::<Views>()
                .0
                .insert(id, view.downgrade().into());
            *made.borrow_mut() = Some(view.clone());
            root(view, window, cx)
        }
    });
    cx.spawn(async move |_| {
        let window = AnyWindowHandle::from(opened.await?);
        let Some(view) = made.borrow_mut().take() else {
            unreachable!("the window ran `build` as it opened");
        };
        Ok((window, view))
    })
}

/// The view [`open_window`] put in `window`, when it is a `V`: what `AnyWindowHandle::downcast` found when the app's view was
/// the window's root, and finds no longer, the root being the behaviour layer's. It reads saseon's own table of the
/// windows `open_window` opened, so it finds the view anywhere: inside that window's update and in an action a key runs there
/// too, where GPUI holds the window out of the app's list. `None` for a window `open_window` did not open, one that has
/// closed, or a view of another type.
pub fn view<V: 'static>(window: AnyWindowHandle, cx: &App) -> Option<Entity<V>> {
    cx.try_global::<Views>()?
        .0
        .get(&window.window_id())?
        .upgrade()?
        .downcast::<V>()
        .ok()
}

/// The view of each window [`open_window`] opened, by the window: what [`view`] reads. [`crate::init`] makes it, or the
/// first `open_window` when the app has not called `init`, and a window's view leaves it when the window closes.
#[derive(Default)]
struct Views(HashMap<WindowId, AnyWeakEntity>);

impl Global for Views {}

/// Starts the table [`view`] reads, and takes a window out of it when the window closes, once: a second call keeps the
/// table and its windows. [`crate::init`] calls it, and [`open_window`] too.
pub fn keep_views(cx: &mut App) {
    if cx.has_global::<Views>() {
        return;
    }
    cx.set_global(Views::default());
    cx.on_window_closed(|cx, window| {
        cx.default_global::<Views>().0.remove(&window);
    })
    .detach();
}

/// Takes `window` off the screen and keeps it, with its view and its place, as an app does that stays in the menu bar
/// when its window is closed. `Window::activate_window` brings it back, and nothing else does. `App::hide` is another
/// thing: it hides every window of the app, and the system shows them all again when the app comes forward.
///
/// It goes once the update at hand is over. Whether it goes at all: only macOS puts a window away so, and elsewhere it
/// stays as it is.
pub fn put_away(window: &Window, cx: &App) -> bool {
    #[cfg(target_os = "macos")]
    return macos::put_away(window, cx);
    #[cfg(not(target_os = "macos"))]
    {
        let _ = (window, cx);
        false
    }
}

/// Whether `window` is off the screen since [`put_away`] took it, or since the whole app is hidden. A minimized window is
/// not: it stands in the Dock. `App::window_stack` does not tell, for the system keeps a window it does not show among
/// the app's.
pub fn is_put_away(window: &Window) -> bool {
    #[cfg(target_os = "macos")]
    return macos::is_put_away(window);
    #[cfg(not(target_os = "macos"))]
    {
        let _ = window;
        false
    }
}

/// GPUI's view in the `AppKit` window behind `window` by its address, as `saseon-os` takes it. The test platform's
/// windows have none.
#[cfg(target_os = "macos")]
pub(crate) fn appkit_view(window: &Window) -> Option<usize> {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};

    match HasWindowHandle::window_handle(window).ok()?.as_raw() {
        RawWindowHandle::AppKit(appkit) => Some(appkit.ns_view.as_ptr() as usize),
        _ => None,
    }
}

/// There is none on this system.
#[cfg(not(target_os = "macos"))]
pub(crate) fn appkit_view(_: &Window) -> Option<usize> {
    None
}

#[cfg(target_os = "macos")]
mod macos {
    use gpui::{App, Window};
    use objc2::MainThreadMarker;
    use objc2::rc::Retained;
    use objc2_app_kit::{NSApplication, NSWindow};
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};

    /// Orders the window out, outside GPUI's update: `AppKit` may tell GPUI of it before the call returns.
    pub(super) fn put_away(window: &Window, cx: &App) -> bool {
        // The test platform's windows have no AppKit view.
        let Some(native) = Native::of(window) else {
            return false;
        };
        cx.spawn(async move |_| native.window.orderOut(None))
            .detach();
        true
    }

    pub(super) fn is_put_away(window: &Window) -> bool {
        Native::of(window)
            .is_some_and(|native| !native.window.isVisible() && !native.window.isMiniaturized())
    }

    /// The `AppKit` window behind a GPUI window.
    struct Native {
        window: Retained<NSWindow>,
    }

    impl Native {
        /// Found among the app's windows by GPUI's view, which stands in the window's content view: the handle gives
        /// the view only as a pointer, and comparing pointers needs no `unsafe`.
        fn of(window: &Window) -> Option<Self> {
            let main_thread = MainThreadMarker::new()?;
            let handle = HasWindowHandle::window_handle(window).ok()?;
            let RawWindowHandle::AppKit(appkit) = handle.as_raw() else {
                return None;
            };
            let gpui_view = appkit.ns_view.as_ptr().cast_const();
            NSApplication::sharedApplication(main_thread)
                .windows()
                .iter()
                .find(|window| {
                    window.contentView().is_some_and(|content| {
                        content
                            .subviews()
                            .iter()
                            .any(|view| Retained::as_ptr(&view).cast() == gpui_view)
                    })
                })
                .map(|window| Self { window })
        }
    }
}
