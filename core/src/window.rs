//! A window with no system frame, for a design that draws its own: [`open_window`] opens it with the system's frame off,
//! hidden until its frame is off, then shown as its options ask, with its view under the root the design gives. The
//! design (saseon's `open_window`) draws the edge, the cut corners and the title strip in the frame's place; what lies
//! outside the cut corners shows what is behind the window, and the strip moves the window, so the window is
//! transparent and its app owns the drag.
//!
//! - macOS: GPUI gives every window a titled frame, the one with the rounded corners and the lights, even with no title
//!   bar; it comes off once GPUI has opened the window. The window keeps its shadow, which `AppKit` takes from what is
//!   drawn, so it follows the cut.
//! - Windows: DWM rounds a window's corners, draws its border and its shadow round the window's rectangle, and Windows
//!   hands the window the pointer wherever that rectangle is, drawn or not. So DWM is asked to draw none of them, and
//!   the window takes as its region the shape the design draws ([`follow_frame`]), which cuts the corners away for the
//!   eye and for the pointer alike. The region also cuts away the invisible border Windows keeps round a resizable
//!   window, so the window resizes from bands along the inside of its edges instead (`shape`).
//! - X11 and Wayland: the app draws the frame. The compositor draws no shadow; the cut corners are clear but still take
//!   the pointer, and a press on a band along the inside of the edges resizes the window, as in GPUI Kit.
//! - iOS and the web: a window has no system frame to take off ([`SYSTEM_FRAME`]), and the app draws none.
//!   [`open_window`] opens it as the app asks and puts its view under the root, as on a desktop.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use gpui::{
    AnyWeakEntity, AnyWindowHandle, App, Bounds, Entity, Global, Pixels, Render, Task, Window,
    WindowBackgroundAppearance, WindowBounds, WindowDecorations, WindowId, WindowKind,
    WindowOptions,
};

use crate::geometry::Cut;

#[cfg(any(windows, test))]
mod shape;

/// Opens a window with no system frame, as `App::open_window` opens one with `options` and `build`, and gives the
/// window and the view `build` made: GPUI Kit's `open_window`, for a frame the design draws. `root` puts the view under
/// the window's root, as the design wants it (saseon's puts it under the behaviour layer's root, with its edge and
/// strip).
///
/// The window keeps what `options` asks of it: its title, its bounds, whether it is shown and takes the keyboard
/// focus, whether it resizes and minimises, and its kind. It opens hidden and is shown as `options` asks once its frame
/// is off, so it is never seen in the system's frame: on macOS it opens windowed too and is then zoomed or made full
/// screen, and on Windows the system zooms it or makes it full screen as it shows it.
///
/// A small window of another kind opens the same way: a [`WindowKind::PopUp`] that stands over every window and never
/// takes the app forward (a notice, a pairing code), or a [`WindowKind::Floating`] one that stands over the app's own
/// (a picture in picture). On macOS both stay shown while the app is in the background, as such a window should, where
/// `AppKit` would hide them; a pop-up keeps leaving the app where it was when it is pressed.
///
/// The app finds the view of a window among `cx.windows()` with [`view`].
pub fn open_window<V: 'static + Render, R: 'static + Render>(
    options: WindowOptions,
    cx: &mut App,
    build: impl FnOnce(&mut Window, &mut App) -> Entity<V> + 'static,
    root: impl FnOnce(Entity<V>, &mut Window, &mut App) -> Entity<R> + 'static,
) -> Task<gpui::Result<(AnyWindowHandle, Entity<V>)>> {
    // Without `init`, the window still leaves the table when it closes.
    keep_views(cx);
    let asked = Asked {
        bounds: options.window_bounds,
        shown: Shown::of(&options),
        resizable: options.is_resizable,
        minimizable: options.is_minimizable,
        panel: Panel::of(&options.kind),
    };
    // Taking the frame off takes the title bar's options with it, and the system shows a window's title outside its
    // frame too: in the task bar, the Window menu and to assistive technology. So the title the app gave goes back on
    // the window. Where there is no frame to take off, the options go as they are, as GPUI Kit's `open_window` gives
    // them, and the platform does with the title what it does.
    let title = SYSTEM_FRAME
        .then(|| options.titlebar.as_ref()?.title.clone())
        .flatten();
    let made = Rc::new(RefCell::new(None));
    let options = if SYSTEM_FRAME {
        frameless(options)
    } else {
        options
    };
    let opened = cx.open_window(options, {
        let made = made.clone();
        move |window, cx| {
            if let Some(title) = &title {
                window.set_window_title(title);
            }
            #[cfg(windows)]
            windows::own_frame(window);
            let view = build(window, cx);
            let id = window.window_handle().window_id();
            cx.default_global::<Views>()
                .0
                .insert(id, view.downgrade().into());
            *made.borrow_mut() = Some(view.clone());
            root(view, window, cx)
        }
    });
    cx.spawn(async move |cx| {
        let window = AnyWindowHandle::from(opened.await?);
        let Some(view) = made.borrow_mut().take() else {
            unreachable!("the window ran `build` as it opened");
        };
        #[cfg(target_os = "macos")]
        macos::take_frame_off(window, asked, cx);
        #[cfg(windows)]
        windows::show(window, asked, cx);
        #[cfg(not(any(target_os = "macos", windows)))]
        let _ = (asked, cx);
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

/// Whether `window` fills its screen, maximised or full screen: its frame then has no cut.
pub fn fills_screen(window: &Window) -> bool {
    window.is_maximized() || window.is_fullscreen()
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

/// Tells the window that a frame cut by `cut` stands at `bounds`. When the frame is the window's whole edge, the window
/// takes its shape where the system cuts a window by a region (Windows); a frame drawn smaller, in a picture of a
/// window, changes nothing.
pub fn follow_frame(window: &Window, bounds: Bounds<Pixels>, cut: Cut) {
    let whole = window.viewport_size();
    let near = |a: Pixels, b: Pixels| (f32::from(a) - f32::from(b)).abs() < 0.5;
    let edge = near(bounds.origin.x, Pixels::ZERO)
        && near(bounds.origin.y, Pixels::ZERO)
        && near(bounds.size.width, whole.width)
        && near(bounds.size.height, whole.height);
    #[cfg(windows)]
    if edge {
        windows::follow_cut(window, cut);
    }
    #[cfg(not(windows))]
    let _ = (edge, cut);
}

/// What the app asked of the window, which on macOS and Windows is done once its frame is off.
#[derive(Clone, Copy)]
#[cfg_attr(
    not(target_os = "macos"),
    expect(
        dead_code,
        reason = "only macOS does all of it; Windows reads only whether to show the window"
    )
)]
struct Asked {
    bounds: Option<WindowBounds>,
    shown: Shown,
    resizable: bool,
    minimizable: bool,
    panel: Panel,
}

/// Whether the window is a panel over the others, which `AppKit` makes of a pop-up and a floating window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Panel {
    /// An ordinary window.
    None,
    /// Over the app's own windows.
    Floating,
    /// Over every window, never taking the app forward.
    PopUp,
}

impl Panel {
    fn of(kind: &WindowKind) -> Self {
        match kind {
            WindowKind::Floating => Self::Floating,
            WindowKind::PopUp => Self::PopUp,
            _ => Self::None,
        }
    }
}

/// Whether the window is shown, and whether it takes the keyboard focus when it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shown {
    Hidden,
    Unfocused,
    Focused,
}

impl Shown {
    fn of(options: &WindowOptions) -> Self {
        match (options.show, options.focus) {
            (false, _) => Self::Hidden,
            (true, false) => Self::Unfocused,
            (true, true) => Self::Focused,
        }
    }
}

/// Whether a window here has a frame of the system's for [`open_window`] to take off: not on a phone or in a browser.
/// Where it has none, a window opens as its options ask and its app draws no frame round it.
pub const SYSTEM_FRAME: bool = !cfg!(any(
    target_os = "ios",
    target_os = "android",
    target_family = "wasm"
));

/// How [`open_window`] shows a window once its frame is off, on this system.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Showing {
    /// As GPUI opens it: there is no frame to take off after GPUI makes the window.
    AtOnce,
    /// Hidden and windowed, then saseon shows it and zooms it or makes it full screen (macOS): a zoom or full screen
    /// begun as the window opens would be under way when the frame changes.
    BySaseon,
    /// Hidden, then GPUI shows it as it activates it, doing the zoom or full screen it kept and taking the focus or not
    /// as it kept that too (Windows).
    ByGpui,
}

impl Showing {
    const OF_THIS_SYSTEM: Self = if cfg!(target_os = "macos") {
        Self::BySaseon
    } else if cfg!(windows) {
        Self::ByGpui
    } else {
        Self::AtOnce
    };
}

/// `options` for a window with no system frame.
fn frameless(options: WindowOptions) -> WindowOptions {
    frameless_for(options, Showing::OF_THIS_SYSTEM)
}

/// `options` for a window with no system frame, to be shown as `showing` says.
fn frameless_for(options: WindowOptions, showing: Showing) -> WindowOptions {
    let windowed = showing == Showing::BySaseon;
    WindowOptions {
        titlebar: None,
        window_background: WindowBackgroundAppearance::Transparent,
        app_owns_titlebar_drag: true,
        window_decorations: Some(WindowDecorations::Client),
        show: options.show && showing == Showing::AtOnce,
        focus: options.focus && !windowed,
        window_bounds: if windowed {
            options
                .window_bounds
                .map(|bounds| WindowBounds::Windowed(bounds.get_bounds()))
        } else {
            options.window_bounds
        },
        ..options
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
    use gpui::{AnyWindowHandle, App, AsyncApp, Window, WindowBounds};
    use objc2::MainThreadMarker;
    use objc2::rc::Retained;
    use objc2_app_kit::{
        NSApplication, NSView, NSWindow, NSWindowCollectionBehavior, NSWindowStyleMask,
    };
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};

    use super::{Asked, Panel, Shown};

    /// The style of a window with no frame that resizes and minimises as the app asked. GPUI gives a window with no
    /// title bar neither, so they come from what the app asked, not from the window.
    pub(super) fn style(asked: Asked) -> NSWindowStyleMask {
        let mut style = NSWindowStyleMask::Borderless;
        // GPUI makes a pop-up a panel that does not take the app forward; the new style must say so again.
        if asked.panel == Panel::PopUp {
            style |= NSWindowStyleMask::NonactivatingPanel;
        }
        if asked.resizable {
            style |= NSWindowStyleMask::Resizable;
        }
        if asked.minimizable {
            style |= NSWindowStyleMask::Miniaturizable;
        }
        style
    }

    /// Takes the system frame off the window, then shows it and zooms it or makes it full screen as the app asked.
    ///
    /// The window and its view are found inside GPUI's update and changed outside it: `AppKit` tells GPUI of the resize
    /// a new style mask makes before `setStyleMask:` returns, and GPUI, still holding its `App` inside the update,
    /// would never hear of it.
    pub(super) fn take_frame_off(handle: AnyWindowHandle, asked: Asked, cx: &mut AsyncApp) {
        // The test platform's windows have no AppKit view, and a window may close before this runs.
        let Ok(Some(native)) = handle.update(cx, |_, window, _| Native::of(window)) else {
            return;
        };
        native.take_frame_off(style(asked));
        if asked.panel != Panel::None {
            // A panel hides when its app goes to the background; a picture in picture or a notice stays.
            native.window.setHidesOnDeactivate(false);
        }
        let focus = match asked.shown {
            Shown::Hidden => return,
            Shown::Unfocused => false,
            Shown::Focused => true,
        };
        native.show(focus);
        let _ = handle.update(cx, |_, window, _| match asked.bounds {
            Some(WindowBounds::Maximized(_)) => window.zoom_window(),
            Some(WindowBounds::Fullscreen(_)) => window.toggle_fullscreen(),
            Some(WindowBounds::Windowed(_)) | None => {}
        });
    }

    /// Orders the window out, outside GPUI's update as in [`take_frame_off`]: `AppKit` may tell GPUI of it before the
    /// call returns.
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

    /// The `AppKit` window behind a GPUI window, and GPUI's view in it.
    struct Native {
        window: Retained<NSWindow>,
        view: Retained<NSView>,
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
                .find_map(|window| {
                    let view = window
                        .contentView()?
                        .subviews()
                        .iter()
                        .find(|view| Retained::as_ptr(view).cast() == gpui_view)?;
                    Some(Self { window, view })
                })
        }

        /// Gives the window `mask` for its style, and its shadow, which follows the shape the app draws.
        fn take_frame_off(&self, mask: NSWindowStyleMask) {
            let window = &self.window;
            // The window would keep its frame's size, and its content would grow by the title bar that is gone; it
            // keeps its content's place and size instead.
            let content = window.contentRectForFrameRect(window.frame());
            window.setStyleMask(mask);
            window.setFrame_display(content, false);
            window.setHasShadow(true);
            // A titled window that resizes can go full screen; one with no frame only when it is told it can.
            if mask.contains(NSWindowStyleMask::Resizable) {
                window.setCollectionBehavior(
                    window.collectionBehavior() | NSWindowCollectionBehavior::FullScreenPrimary,
                );
            }
            // The new style mask gives the window a new frame view, and AppKit makes the window its own first
            // responder: a key would reach GPUI only as a key equivalent, and its release not at all. GPUI's view takes
            // the keys back.
            window.makeFirstResponder(Some(&self.view));
            self.view.setNeedsDisplay(true);
        }

        /// As GPUI would have shown it: forward, with the keyboard focus or leaving it where it was.
        fn show(&self, focus: bool) {
            if focus {
                self.window.makeKeyAndOrderFront(None);
            } else {
                self.window.orderFront(None);
            }
        }
    }
}

#[cfg(windows)]
mod windows {
    use std::cell::{Cell, RefCell};
    use std::collections::HashMap;
    use std::rc::{Rc, Weak};

    use gpui::{AnyWindowHandle, AsyncApp, Window};
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};

    use super::{Asked, Shown, shape};
    use crate::geometry::Cut;

    /// The cut of a window's own frame, which Windows asks for each time the window moves or resizes.
    struct Frame {
        cut: Cell<Cut>,
    }

    impl saseon_os::OwnFrame for Frame {
        fn region(&self, place: &saseon_os::Place) -> Vec<(i32, i32)> {
            shape::region(&place_of(place), self.cut.get())
        }

        fn edge(&self, place: &saseon_os::Place, at: (i32, i32)) -> Option<saseon_os::Edge> {
            shape::edge(&place_of(place), self.cut.get(), at).map(|edge| match edge {
                shape::Edge::Left => saseon_os::Edge::Left,
                shape::Edge::Right => saseon_os::Edge::Right,
                shape::Edge::Top => saseon_os::Edge::Top,
                shape::Edge::Bottom => saseon_os::Edge::Bottom,
                shape::Edge::TopLeft => saseon_os::Edge::TopLeft,
                shape::Edge::TopRight => saseon_os::Edge::TopRight,
                shape::Edge::BottomLeft => saseon_os::Edge::BottomLeft,
                shape::Edge::BottomRight => saseon_os::Edge::BottomRight,
            })
        }
    }

    fn place_of(place: &saseon_os::Place) -> shape::Place {
        shape::Place {
            origin: place.origin,
            size: place.size,
            scale: place.dpi as f32 / 96.,
            fills_screen: place.fills_screen,
            resizable: place.resizable,
            band: place.band,
        }
    }

    thread_local! {
        /// The frame of each window `own_frame` took, by its handle. `saseon-os` holds the frame for as long as the
        /// window lives.
        static FRAMES: RefCell<HashMap<isize, Weak<Frame>>> = RefCell::new(HashMap::new());
    }

    /// The window's handle; the test platform's windows have none.
    fn hwnd(window: &Window) -> Option<isize> {
        let handle = HasWindowHandle::window_handle(window).ok()?;
        match handle.as_raw() {
            RawWindowHandle::Win32(win32) => Some(win32.hwnd.get()),
            _ => None,
        }
    }

    /// Takes the window's frame from DWM. Until a `WindowBorder` says its cut, the window is its client area whole.
    pub(super) fn own_frame(window: &Window) {
        let Some(hwnd) = hwnd(window) else {
            return;
        };
        let frame = Rc::new(Frame {
            cut: Cell::new(Cut::default()),
        });
        FRAMES.with_borrow_mut(|frames| {
            frames.retain(|_, frame| frame.strong_count() > 0);
            frames.insert(hwnd, Rc::downgrade(&frame));
        });
        saseon_os::own_frame(hwnd, frame);
    }

    /// Shows the window, opened hidden, as the app asked now that its frame is off. GPUI shows a window it opened hidden
    /// as it activates it, in the place it was given, zoomed or full screen if asked, and taking the keyboard focus or
    /// not as it was opened (a windowed one that does not take it is shown without being activated). A window asked to
    /// stay hidden stays hidden: the app shows it when it activates it.
    pub(super) fn show(handle: AnyWindowHandle, asked: Asked, cx: &mut AsyncApp) {
        if asked.shown == Shown::Hidden {
            return;
        }
        // A window may close before this runs.
        let _ = handle.update(cx, |_, window, _| window.activate_window());
    }

    /// Gives the window the shape of a frame cut by `cut`, when that is not its shape already.
    pub(super) fn follow_cut(window: &Window, cut: Cut) {
        let Some(hwnd) = hwnd(window) else {
            return;
        };
        let Some(frame) = FRAMES.with_borrow(|frames| frames.get(&hwnd).and_then(Weak::upgrade))
        else {
            return;
        };
        if frame.cut.get() != cut {
            frame.cut.set(cut);
            saseon_os::reshape(hwnd);
        }
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Bounds, TestAppContext, TitlebarOptions, point, px, size};

    use super::*;

    /// The test platform has no `AppKit` window, so this is what every system but macOS says.
    #[gpui::test]
    fn a_window_the_system_does_not_put_away_stays(cx: &mut TestAppContext) {
        let window = cx.add_empty_window();

        assert!(!window.update(|window, cx| put_away(window, cx)));

        assert!(!window.update(|window, _| is_put_away(window)));
        assert_eq!(window.windows().len(), 1);
    }

    #[test]
    fn the_window_has_no_system_frame_and_keeps_what_the_app_asked() {
        let bounds = Bounds::new(point(px(10.), px(20.)), size(px(300.), px(200.)));
        let asked = |show, focus| WindowOptions {
            titlebar: Some(TitlebarOptions::default()),
            window_bounds: Some(WindowBounds::Maximized(bounds)),
            is_resizable: false,
            show,
            focus,
            ..WindowOptions::default()
        };
        // Shown, with the focus or without it, or kept hidden.
        for (show, focus) in [(true, true), (true, false), (false, false)] {
            for showing in [Showing::AtOnce, Showing::BySaseon, Showing::ByGpui] {
                let options = frameless_for(asked(show, focus), showing);
                assert!(options.titlebar.is_none());
                assert_eq!(
                    options.window_background,
                    WindowBackgroundAppearance::Transparent
                );
                assert!(options.app_owns_titlebar_drag);
                assert_eq!(options.window_decorations, Some(WindowDecorations::Client));
                assert!(!options.is_resizable);
                match showing {
                    // Where the frame is not taken off after GPUI makes the window, it opens as asked.
                    Showing::AtOnce => {
                        assert_eq!((options.show, options.focus), (show, focus));
                        assert_eq!(options.window_bounds, Some(WindowBounds::Maximized(bounds)));
                    }
                    // macOS: hidden and windowed; saseon shows it, with the focus as asked, then zooms it.
                    Showing::BySaseon => {
                        assert_eq!((options.show, options.focus), (false, false));
                        assert_eq!(options.window_bounds, Some(WindowBounds::Windowed(bounds)));
                    }
                    // Windows: hidden; GPUI keeps the zoom and whether it takes the focus, and does both as it shows
                    // the window when saseon activates it, once its frame is off.
                    Showing::ByGpui => {
                        assert_eq!((options.show, options.focus), (false, focus));
                        assert_eq!(options.window_bounds, Some(WindowBounds::Maximized(bounds)));
                    }
                }
            }
        }
        // Here it is this system's.
        assert_eq!(
            frameless(asked(true, true)).show,
            Showing::OF_THIS_SYSTEM == Showing::AtOnce
        );
        assert_eq!(
            Showing::OF_THIS_SYSTEM,
            if cfg!(target_os = "macos") {
                Showing::BySaseon
            } else if cfg!(windows) {
                Showing::ByGpui
            } else {
                Showing::AtOnce
            }
        );
    }

    /// GPUI gives a window with no title bar a style that neither resizes nor minimises, so a zoom, a double click on
    /// the strip and Minimize would do nothing: the style comes from what the app asked.
    #[cfg(target_os = "macos")]
    #[test]
    fn the_window_resizes_and_minimises_as_the_app_asked() {
        use objc2_app_kit::NSWindowStyleMask;

        let asked = |resizable, minimizable| Asked {
            bounds: None,
            shown: Shown::Focused,
            resizable,
            minimizable,
            panel: Panel::None,
        };
        assert_eq!(
            macos::style(asked(true, true)),
            NSWindowStyleMask::Resizable | NSWindowStyleMask::Miniaturizable
        );
        assert_eq!(
            macos::style(asked(false, true)),
            NSWindowStyleMask::Miniaturizable
        );
        assert_eq!(
            macos::style(asked(false, false)),
            NSWindowStyleMask::Borderless
        );
        assert!(!macos::style(asked(true, true)).contains(NSWindowStyleMask::Titled));
        // A pop-up stays a panel that does not take the app forward; a floating window is an ordinary panel.
        let popup = Asked {
            panel: Panel::PopUp,
            ..asked(false, false)
        };
        assert_eq!(
            macos::style(popup),
            NSWindowStyleMask::Borderless | NSWindowStyleMask::NonactivatingPanel
        );
        let floating = Asked {
            panel: Panel::Floating,
            ..asked(true, false)
        };
        assert_eq!(macos::style(floating), NSWindowStyleMask::Resizable);
    }

    #[test]
    fn a_pop_up_and_a_floating_window_keep_their_kind() {
        for (kind, panel) in [
            (WindowKind::Normal, Panel::None),
            (WindowKind::Floating, Panel::Floating),
            (WindowKind::PopUp, Panel::PopUp),
        ] {
            let options = WindowOptions {
                kind: kind.clone(),
                ..WindowOptions::default()
            };
            assert_eq!(Panel::of(&options.kind), panel);
            assert_eq!(frameless(options).kind, kind);
        }
    }
}
