//! A window with saseon's frame instead of the system's. [`open`] opens it with the system's frame off, and
//! [`WindowFrame`](crate::ui::window_frame::WindowFrame) and [`WindowBar`](crate::ui::window_bar::WindowBar) draw
//! saseon's in its place: the edge, the cut corners and the crosshairs, the title strip and its keys.
//!
//! What lies outside the cut corners shows what is behind the window, and the strip moves the window, so the window
//! is transparent and its app owns the drag. On macOS GPUI gives every window a titled frame, the one with the rounded
//! corners and the lights, even with no title bar; it comes off once GPUI has opened the window. Windows 11 rounds the
//! corners of a window too, so the window asks it not to. On X11 and Wayland the app draws the frame.

use gpui::{
    App, Entity, Render, Task, Window, WindowBackgroundAppearance, WindowBounds, WindowDecorations,
    WindowHandle, WindowKind, WindowOptions,
};

/// Opens a window with no system frame, as `App::open_window` opens one with `options` and `build`. The app draws
/// the frame: `WindowFrame` round the window's rows, `WindowBar` the first of them.
///
/// The window keeps what `options` asks of it: its title, its bounds, whether it is shown and takes the keyboard
/// focus, whether it resizes and minimises, and its kind. On macOS it opens hidden and windowed, and is shown, then zoomed or made full screen as
/// `options` asks, once its frame is off, so it is never seen in the system's frame.
///
/// A small window of another kind opens the same way: a [`WindowKind::PopUp`] that stands over every window and never
/// takes the app forward (a notice, a pairing code), or a [`WindowKind::Floating`] one that stands over the app's own
/// (a picture in picture). On macOS both stay shown while the app is in the background, as such a window should, where
/// `AppKit` would hide them; a pop-up keeps leaving the app where it was when it is pressed.
pub fn open<V: 'static + Render>(
    cx: &mut App,
    options: WindowOptions,
    build: impl FnOnce(&mut Window, &mut App) -> Entity<V> + 'static,
) -> Task<gpui::Result<WindowHandle<V>>> {
    let asked = Asked {
        bounds: options.window_bounds,
        shown: Shown::of(&options),
        resizable: options.is_resizable,
        minimizable: options.is_minimizable,
        panel: Panel::of(&options.kind),
    };
    // The system shows a window's title outside its frame too: in the task bar, the Window menu and to assistive
    // technology.
    let title = options
        .titlebar
        .as_ref()
        .and_then(|titlebar| titlebar.title.clone());
    let opened = cx.open_window(frameless(options), move |window, cx| {
        if let Some(title) = &title {
            window.set_window_title(title);
        }
        #[cfg(windows)]
        windows::square_corners(window);
        build(window, cx)
    });
    cx.spawn(async move |cx| {
        let handle = opened.await?;
        #[cfg(target_os = "macos")]
        macos::take_frame_off(handle.into(), asked, cx);
        #[cfg(not(target_os = "macos"))]
        let _ = (asked, cx);
        Ok(handle)
    })
}

/// What the app asked of the window, which on macOS is done once its frame is off.
#[derive(Clone, Copy)]
#[cfg_attr(
    not(target_os = "macos"),
    expect(dead_code, reason = "only macOS waits for the frame to come off")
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

/// `options` for a window with no system frame.
fn frameless(options: WindowOptions) -> WindowOptions {
    let later = cfg!(target_os = "macos");
    WindowOptions {
        titlebar: None,
        window_background: WindowBackgroundAppearance::Transparent,
        app_owns_titlebar_drag: true,
        window_decorations: Some(WindowDecorations::Client),
        show: options.show && !later,
        focus: options.focus && !later,
        // A zoom or full screen begun as the window opens would be under way when the frame changes.
        window_bounds: if later {
            options
                .window_bounds
                .map(|bounds| WindowBounds::Windowed(bounds.get_bounds()))
        } else {
            options.window_bounds
        },
        ..options
    }
}

#[cfg(target_os = "macos")]
mod macos {
    use gpui::{AnyWindowHandle, AsyncApp, Window, WindowBounds};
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
    use gpui::Window;
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};

    /// Asks Windows 11 to leave the window's corners square: saseon cuts them itself.
    pub(super) fn square_corners(window: &Window) {
        if let Ok(handle) = HasWindowHandle::window_handle(window)
            && let RawWindowHandle::Win32(win32) = handle.as_raw()
        {
            saseon_os::square_corners(win32.hwnd.get());
        }
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Bounds, TitlebarOptions, point, px, size};

    use super::*;

    #[test]
    fn the_window_has_no_system_frame_and_keeps_what_the_app_asked() {
        let bounds = Bounds::new(point(px(10.), px(20.)), size(px(300.), px(200.)));
        let asked = WindowOptions {
            titlebar: Some(TitlebarOptions::default()),
            window_bounds: Some(WindowBounds::Maximized(bounds)),
            is_resizable: false,
            ..WindowOptions::default()
        };
        let options = frameless(asked);
        assert!(options.titlebar.is_none());
        assert_eq!(
            options.window_background,
            WindowBackgroundAppearance::Transparent
        );
        assert!(options.app_owns_titlebar_drag);
        assert_eq!(options.window_decorations, Some(WindowDecorations::Client));
        assert!(!options.is_resizable);
        let later = cfg!(target_os = "macos");
        assert_eq!(options.show, !later);
        assert_eq!(options.focus, !later);
        let expected = if later {
            WindowBounds::Windowed(bounds)
        } else {
            WindowBounds::Maximized(bounds)
        };
        assert_eq!(options.window_bounds, Some(expected));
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
