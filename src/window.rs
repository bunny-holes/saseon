//! A window under the behaviour layer's root. The system frames it: its corners, its shadow, its edges and, on macOS,
//! its three lights are the system's own.

use gpui::{
    AnyWindowHandle, App, AppContext as _, Entity, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, StatefulInteractiveElement as _, Styled as _, Task, Window,
    WindowOptions, div, prelude::FluentBuilder as _,
};
pub(crate) use saseon_core::window::keep_views;
pub use saseon_core::window::{is_put_away, put_away, view};

/// Opens a window as `App::open_window` opens one with `options` and `build`, and gives the window and the view `build`
/// made: GPUI Kit's `open_window`.
///
/// `options.titlebar` says who draws the strip on top. With the default the system draws its own title bar. With
/// [`TitleBar::window_options`](crate::title_bar::TitleBar::window_options) the view draws up to the top of the window,
/// puts a [`TitleBar`](crate::title_bar::TitleBar) first in its rows, and the lights of macOS stand over that.
///
/// The view stands under the root of the behaviour layer, which keeps what it needs of each window: it moves the focus
/// on Tab and Shift-Tab, copies the text selected in its parts, and holds what floats over the window. So a view that
/// fills the window says so, with `.size_full()` on its outermost element. The app finds the view of a window among
/// `cx.windows()` with [`view`].
pub fn open_window<V: 'static + Render>(
    options: WindowOptions,
    cx: &mut App,
    build: impl FnOnce(&mut Window, &mut App) -> Entity<V> + 'static,
) -> Task<gpui::Result<(AnyWindowHandle, Entity<V>)>> {
    debug_assert!(
        crate::started(cx),
        "call saseon::init once at start, before saseon::open_window: without it the fonts are not loaded and the \
         behaviour layer under the parts draws in its own colours"
    );
    #[cfg(all(
        feature = "driver",
        any(unix, windows),
        not(any(target_os = "ios", target_os = "android"))
    ))]
    let options = crate::driver::prepare_window(options, cx);
    saseon_core::window::open_window(
        options,
        cx,
        move |window, cx| {
            #[cfg(all(
                feature = "driver",
                any(unix, windows),
                not(any(target_os = "ios", target_os = "android"))
            ))]
            crate::driver::window_opened(window);
            build(window, cx)
        },
        rooted,
    )
}

/// `view` under the behaviour layer's root, as [`open_window`] puts the view of each window it opens: behind the window's
/// layers, which hide it from assistive technology while a dialog is open over it.
pub(crate) fn rooted<V: 'static + Render>(
    view: Entity<V>,
    window: &mut Window,
    cx: &mut App,
) -> Entity<gpui_base::Root> {
    cx.new(|cx| root(view.into(), window, cx))
}

/// The root [`rooted`] makes, for a window that makes its root itself.
pub(crate) fn root(
    view: gpui::AnyView,
    window: &mut Window,
    cx: &mut gpui::Context<gpui_base::Root>,
) -> gpui_base::Root {
    let behind = cx.new(|_| Behind { view });
    gpui_base::Root::new(behind, window, cx)
}

/// The app's view, behind the window's layers.
struct Behind {
    view: gpui::AnyView,
}

impl Render for Behind {
    fn render(&mut self, window: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
        // The root draws this again whenever the layers change.
        let hidden = crate::window_ext::has_active_dialog(window, cx);
        // A node only while hidden, so the flag has a node to stand on and the tree is otherwise the app's own.
        let view = div()
            .id("window-view")
            .size_full()
            .when(hidden, |view| view.role(gpui::Role::Group))
            .child(self.view.clone());
        crate::a11y::hidden_when(hidden, view)
    }
}
