//! A window with saseon's frame instead of the system's. [`open_window`] opens it with the system's frame off
//! (`saseon-core`'s [`saseon_core::window`] does that, on each system) and draws saseon's in its place: the behaviour
//! layer's root draws [`WindowBorder`](crate::window_border::WindowBorder) round the window, the edge, the cut corners
//! and the crosshairs, and [`TitleBar`], the title strip and its keys, stands above the
//! view, as the window's options ask. The view draws only what is the app's.
//!
//! What lies outside the cut corners shows what is behind the window, and the strip moves the window, so the window
//! is transparent and its app owns the drag. A window that fills its screen, maximised or full screen, has no cut: the
//! frame is square, and so is the strip's fill. On iOS and the web a window has no system frame to take off, and saseon
//! draws none.

use std::collections::HashMap;

use gpui::{
    AnyWindowHandle, App, AppContext as _, Entity, Global, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, SharedString, StatefulInteractiveElement as _, Styled as _, Task,
    Window, WindowId, WindowOptions, div, prelude::FluentBuilder as _,
};
use saseon_core::window::SYSTEM_FRAME;
pub use saseon_core::window::{is_put_away, put_away, view};

use crate::label::Label;
use crate::theme::ActiveTheme as _;
use crate::title_bar::{TitleBar, WindowKey};

/// Opens a window with no system frame, as `App::open_window` opens one with `options` and `build`, and gives the
/// window and the view `build` made: GPUI Kit's `open_window`, for saseon's frame. The root draws `WindowBorder` round
/// the window, as [`set_window_border`](crate::window_border::set_window_border) says, and `TitleBar` above the view, as
/// `options.titlebar` asks, so a window opened with `WindowOptions::default()` moves, minimises, fills the screen and
/// closes as a window with the system's frame does:
///
/// - `Some`, the default: saseon's strip, with the title the window opens with and the keys it can use: Close,
///   Minimize when it minimises (`is_minimizable`) and the third key when it resizes (`is_resizable`). Close does what
///   the app's Close does ([`Commands::on_close`](crate::app::Commands::on_close)).
/// - `Some` with `appears_transparent`, which asks GPUI for a title bar the app draws, as GPUI Kit's
///   [`TitleBar::title_bar_options`](crate::title_bar::TitleBar::title_bar_options) does: no strip, and the view puts its own `TitleBar` first in its rows.
/// - `None`: no strip, for a window with no title bar, such as a notice.
///
/// The bottom left corner is cut as well, so a view that paints its ground to its foot leaves a row as tall as the cut
/// ([`WINDOW_CUT`](crate::window_border::WINDOW_CUT)) there, as the gallery does. On iOS and the web, which have no
/// system frame, the window opens as `options` asks, with no edge and no strip.
///
/// The view stands under the root of the behaviour layer beneath the parts, as GPUI Kit's own `open_window` puts it.
/// The root is where that layer keeps what it needs of each window: it moves the focus on Tab and Shift-Tab and copies
/// the text selected in its parts, behind the keys saseon binds, which come first, and what floats over the window will
/// stand in it. The view is a child of the root, not the window's root: GPUI stretches only the window's root to the
/// window, so a view that fills the window, or the room under the strip, says so, with `.size_full()` on its outermost
/// element, as Kit's views do (the gallery's rows do). The app updates its view through the window as
/// `window.update(cx, |_, window, cx| view.update(cx, |view, cx| …))`, and finds the view of a window among
/// `cx.windows()` with [`view`].
///
/// The window keeps what `options` asks of it: its title, its bounds, whether it is shown and takes the keyboard
/// focus, whether it resizes and minimises, and its kind. It opens hidden and is shown as `options` asks once its frame
/// is off, so it is never seen in the system's frame: on macOS it opens windowed too and is then zoomed or made full
/// screen, and on Windows the system zooms it or makes it full screen as it shows it.
///
/// A small window of another kind opens the same way: a [`WindowKind::PopUp`](crate::WindowKind::PopUp) that stands over every window and never
/// takes the app forward (a notice, a pairing code), or a [`WindowKind::Floating`](crate::WindowKind::Floating) one that stands over the app's own
/// (a picture in picture). On macOS both stay shown while the app is in the background, as such a window should, where
/// `AppKit` would hide them; a pop-up keeps leaving the app where it was when it is pressed.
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
    // Without `init`, in a release build, the window still leaves the tables when it closes.
    keep_views(cx);
    #[cfg(all(
        feature = "driver",
        any(unix, windows),
        not(any(target_os = "ios", target_os = "android"))
    ))]
    let options = crate::driver::prepare_window(options, cx);
    let bar = SYSTEM_FRAME.then(|| Bar::of(&options)).flatten();
    saseon_core::window::open_window(
        options,
        cx,
        move |window, cx| {
            if SYSTEM_FRAME {
                crate::window_border::frame(window, cx);
            }
            if let Some(bar) = bar {
                title_bar(window, bar, cx);
            }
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
        let bar = cx
            .try_global::<Bars>()
            .and_then(|bars| bars.0.get(&window.window_handle().window_id()))
            .cloned();
        // A node only while hidden, so the flag has a node to stand on and the tree is otherwise the app's own.
        let view = div()
            .id("window-view")
            .size_full()
            .when(hidden, |view| view.role(gpui::Role::Group));
        // The strip stands behind the layers with the view, so the scrim under a dialog covers it too, as it covers a
        // strip the view draws.
        let view = match bar {
            None => view.child(self.view.clone()),
            Some(bar) => view.flex().flex_col().child(bar.draw(cx)).child(
                div()
                    .debug_selector(|| "window-content".to_owned())
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .child(self.view.clone()),
            ),
        };
        crate::a11y::hidden_when(hidden, view)
    }
}

/// The title strip saseon draws above the view of a window [`open_window`] took the system frame off, as the window's
/// options ask: the title, and Close with the keys the window can use.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Bar {
    title: Option<SharedString>,
    keys: Vec<WindowKey>,
}

impl Bar {
    /// The strip `options` ask for: none for a window with no title bar, nor for one whose app draws its own
    /// (`appears_transparent`); Minimize when the window minimises, and the third key when it resizes, since a window
    /// that does not can neither fill the screen nor be maximized.
    fn of(options: &WindowOptions) -> Option<Self> {
        let titlebar = options
            .titlebar
            .as_ref()
            .filter(|titlebar| !titlebar.appears_transparent)?;
        let mut keys = vec![WindowKey::Close];
        if options.is_minimizable {
            keys.push(WindowKey::Minimize);
        }
        if options.is_resizable {
            keys.push(WindowKey::Zoom);
        }
        Some(Self {
            title: titlebar.title.clone(),
            keys,
        })
    }

    /// The strip, its title in capitals as the line language's micro labels are, read as the app wrote it.
    fn draw(&self, cx: &App) -> TitleBar {
        let ink = cx.theme().ink();
        TitleBar::new()
            .keys(self.keys.iter().copied())
            .children(self.title.clone().map(|title| {
                crate::a11y::static_text(
                    "window-title",
                    title.clone(),
                    Label::micro(title.to_uppercase()).text_color(ink),
                )
            }))
    }
}

/// The strip of each window [`open_window`] draws one in, by the window.
#[derive(Default)]
struct Bars(HashMap<WindowId, Bar>);

impl Global for Bars {}

/// Has `window` draw `bar` above its view.
fn title_bar(window: &Window, bar: Bar, cx: &mut App) {
    cx.default_global::<Bars>()
        .0
        .insert(window.window_handle().window_id(), bar);
}

/// Set once saseon takes a window's strip and frame out of its tables when the window closes.
struct Kept;

impl Global for Kept {}

/// Starts the table [`view`] reads, and takes a window out of it and out of saseon's own tables (its strip, its frame)
/// when the window closes, once. [`crate::init`] calls it, and [`open_window`] too.
pub(crate) fn keep_views(cx: &mut App) {
    saseon_core::window::keep_views(cx);
    if cx.has_global::<Kept>() {
        return;
    }
    cx.set_global(Kept);
    cx.on_window_closed(|cx, window| {
        if cx.has_global::<Bars>() {
            cx.global_mut::<Bars>().0.remove(&window);
        }
        crate::window_border::forget(window, cx);
    })
    .detach();
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use gpui::{
        Bounds, Context, IntoElement, KeyBinding, TestAppContext, TitlebarOptions,
        VisualTestContext, WindowBounds, div, px, size,
    };

    use super::*;
    use crate::button::{Button, ButtonVariants as _};
    use crate::chip::Chip;
    use crate::link::Link;
    use crate::styled::ThemeStyled as _;
    use crate::test::{self as snap};
    use crate::theme::{Fill, Scheme, Theme, ThemeMode};

    /// A few parts with a name, a box and a place in the Tab order each.
    struct Parts;

    impl Render for Parts {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let theme = *cx.theme();
            div()
                .size_full()
                .flex()
                .flex_col()
                .gap(px(8.))
                .p(px(8.))
                .fill(Fill::Panel, &theme)
                .child(
                    Button::new("save")
                        .label("Save")
                        .plate()
                        .on_click(|_, _, _| {}),
                )
                .child(Button::new("cancel").label("Cancel").on_click(|_, _, _| {}))
                .child(Chip::new("queue", "Queue").count(3).on_click(|_, _, _| {}))
                .child(Link::new("guide").label("Guide").on_click(|_, _, _| {}))
        }
    }

    /// Another view, which no window here holds.
    struct Other;

    impl Render for Other {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
        }
    }

    const PARTS: [&str; 4] = ["save", "cancel", "queue", "guide"];

    /// What assistive technology reads in `window`, and where each part stands.
    fn read(window: &mut VisualTestContext) -> String {
        format!(
            "{}\n{}",
            snap::a11y_tree(window),
            snap::boxes(window, &PARTS)
        )
    }

    /// A window `open` opened, as big as the screen, with `Parts` in it.
    fn opened(cx: &mut TestAppContext) -> (AnyWindowHandle, Entity<Parts>) {
        opened_as(cx, WindowOptions::default())
    }

    /// A window `open` opened as `options` ask, as big as the screen, with `Parts` in it.
    fn opened_as(
        cx: &mut TestAppContext,
        options: WindowOptions,
    ) -> (AnyWindowHandle, Entity<Parts>) {
        let opened = Rc::new(RefCell::new(None));
        cx.update(|cx| {
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds::maximized(None, cx))),
                ..options
            };
            let opening = open_window(options, cx, |_, cx| cx.new(|_| Parts));
            let opened = opened.clone();
            cx.spawn(async move |_| {
                let window = opening.await.expect("the test platform opens a window");
                *opened.borrow_mut() = Some(window);
            })
            .detach();
        });
        cx.run_until_parked();
        opened.take().expect("the window opened")
    }

    gpui::actions!(window_tests, [Find]);

    #[gpui::test]
    fn the_view_is_found_inside_its_windows_update_and_actions_until_it_closes(
        cx: &mut TestAppContext,
    ) {
        cx.update(crate::init);
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (window, parts) = opened(cx);

        assert_eq!(
            cx.update(|cx| view::<Parts>(window, cx)),
            Some(parts.clone())
        );
        // GPUI holds a window out of the app's list while it updates it.
        let inside = window
            .update(cx, |_, _, cx| view::<Parts>(window, cx))
            .expect("the window is open");
        assert_eq!(inside, Some(parts.clone()), "inside the window's update");

        // An app-wide action, which a key pressed in the window runs, as an app's own Cancel or page keys are.
        let found = Rc::new(RefCell::new(None));
        cx.update(|cx| {
            cx.bind_keys([KeyBinding::new("f9", Find, None)]);
            let found = found.clone();
            cx.on_action(move |_: &Find, cx| {
                *found.borrow_mut() = Some(view::<Parts>(window, cx));
            });
        });
        let mut keys = VisualTestContext::from_window(window, cx);
        keys.update(|window, _| window.activate_window());
        keys.simulate_keystrokes("f9");
        assert_eq!(
            found.take(),
            Some(Some(parts)),
            "in an action a key ran in the window"
        );

        window
            .update(cx, |_, window, _| window.remove_window())
            .expect("the window is open");
        cx.run_until_parked();
        assert!(
            cx.update(|cx| view::<Parts>(window, cx)).is_none(),
            "a window that has closed has no view"
        );
    }

    #[gpui::test]
    fn a_second_init_keeps_the_views_and_each_still_leaves_when_its_window_closes(
        cx: &mut TestAppContext,
    ) {
        cx.update(crate::init);
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (first, parts) = opened(cx);
        // `init` again, and the table's own start again, as `open_window` makes it: the window keeps its view.
        cx.update(crate::init);
        cx.update(keep_views);
        assert_eq!(cx.update(|cx| view::<Parts>(first, cx)), Some(parts));
        let (second, more) = opened(cx);

        first
            .update(cx, |_, window, _| window.remove_window())
            .expect("the window is open");
        cx.run_until_parked();
        assert!(cx.update(|cx| view::<Parts>(first, cx)).is_none());
        assert_eq!(cx.update(|cx| view::<Parts>(second, cx)), Some(more));
        second
            .update(cx, |_, window, _| window.remove_window())
            .expect("the window is open");
        cx.run_until_parked();
        assert!(cx.update(|cx| view::<Parts>(second, cx)).is_none());
    }

    /// `Parts` in saseon's edge, under its title strip, as a view drew them.
    struct Edged(Entity<Parts>);

    impl Render for Edged {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            crate::window_border::WindowBorder::new().child(
                div()
                    .size_full()
                    .flex()
                    .flex_col()
                    .child(TitleBar::new())
                    .child(div().flex_1().min_h_0().w_full().child(self.0.clone())),
            )
        }
    }

    #[gpui::test]
    fn a_window_opened_here_reads_and_stands_as_its_view_in_saseon_s_edge(cx: &mut TestAppContext) {
        cx.update(crate::init);
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        // The root draws saseon's edge round the window and its strip above the view, as a view drew them round its
        // rows.
        let (_, alone) = cx.add_window_view(|_, cx| Edged(cx.new(|_| Parts)));
        let mut alone = alone.clone();
        let expected = read(&mut alone);

        let (window, parts) = opened(cx);
        let mut rooted = VisualTestContext::from_window(window, cx);
        assert_eq!(read(&mut rooted), expected);
        assert_eq!(cx.update(|cx| view::<Parts>(window, cx)), Some(parts));
        assert!(cx.update(|cx| view::<Other>(window, cx)).is_none());
        let alone = alone.update(|window, _| window.window_handle());
        assert!(
            cx.update(|cx| view::<Parts>(alone, cx)).is_none(),
            "a window `open` did not open has no view of its"
        );
    }

    /// The windows a test opens to see the strip, each with the strip its options ask for.
    const STRIPS: [(&str, Strip); 5] = [
        ("titled", Strip::Titled),
        ("fixed", Strip::Fixed),
        ("close_only", Strip::CloseOnly),
        ("drawn_by_the_view", Strip::DrawnByTheView),
        ("none", Strip::None),
    ];

    #[derive(Clone, Copy)]
    enum Strip {
        /// The default, with a title.
        Titled,
        /// A window that does not resize: no third key.
        Fixed,
        /// A window that neither resizes nor minimises.
        CloseOnly,
        /// The view draws its own strip.
        DrawnByTheView,
        /// No title bar.
        None,
    }

    impl Strip {
        fn options(self) -> WindowOptions {
            let titled = || {
                Some(TitlebarOptions {
                    title: Some("Notes".into()),
                    ..TitlebarOptions::default()
                })
            };
            match self {
                Self::Titled => WindowOptions {
                    titlebar: titled(),
                    ..WindowOptions::default()
                },
                Self::Fixed => WindowOptions {
                    titlebar: titled(),
                    is_resizable: false,
                    ..WindowOptions::default()
                },
                Self::CloseOnly => WindowOptions {
                    titlebar: titled(),
                    is_resizable: false,
                    is_minimizable: false,
                    ..WindowOptions::default()
                },
                Self::DrawnByTheView => WindowOptions {
                    titlebar: Some(TitlebarOptions {
                        title: Some("Notes".into()),
                        appears_transparent: true,
                        ..TitlebarOptions::default()
                    }),
                    ..WindowOptions::default()
                },
                Self::None => WindowOptions {
                    titlebar: None,
                    ..WindowOptions::default()
                },
            }
        }
    }

    #[test]
    fn the_strip_is_the_one_the_options_ask_for() {
        let bar = |strip: Strip| Bar::of(&strip.options());
        let notes = Some(SharedString::from("Notes"));
        assert_eq!(
            bar(Strip::Titled),
            Some(Bar {
                title: notes.clone(),
                keys: vec![WindowKey::Close, WindowKey::Minimize, WindowKey::Zoom],
            })
        );
        assert_eq!(
            bar(Strip::Fixed),
            Some(Bar {
                title: notes.clone(),
                keys: vec![WindowKey::Close, WindowKey::Minimize],
            })
        );
        assert_eq!(
            bar(Strip::CloseOnly),
            Some(Bar {
                title: notes,
                keys: vec![WindowKey::Close],
            })
        );
        assert_eq!(bar(Strip::DrawnByTheView), None);
        assert_eq!(bar(Strip::None), None);
        // `WindowOptions::default()` asks for a title bar with no title.
        assert_eq!(
            Bar::of(&WindowOptions::default()),
            Some(Bar {
                title: None,
                keys: vec![WindowKey::Close, WindowKey::Minimize, WindowKey::Zoom],
            })
        );
    }

    /// What assistive technology reads of a window's strip and view, and where the strip, its keys and the view stand.
    fn strip(window: &mut VisualTestContext) -> String {
        format!(
            "{}\n{}",
            snap::a11y_tree(window),
            snap::boxes(
                window,
                &[
                    "window-bar",
                    "window-bar-handle",
                    "window-bar-keys",
                    "window-bar-close",
                    "window-bar-minimize",
                    "window-bar-zoom",
                    "window-content",
                    "save",
                ]
            )
        )
    }

    #[gpui::test]
    fn a_window_opened_here_has_the_strip_its_options_ask_for(cx: &mut TestAppContext) {
        cx.update(crate::init);
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        cx.update(|cx| snap::system(cx, gpui::OperatingSystem::Mac));
        for (name, asked) in STRIPS {
            let (window, _) = opened_as(cx, asked.options());
            let mut window = VisualTestContext::from_window(window, cx);
            window.simulate_resize(size(px(480.), px(240.)));
            window.run_until_parked();
            insta::assert_snapshot!(format!("strip_{name}"), strip(&mut window));
            window.update(|window, _| window.remove_window());
            window.run_until_parked();
        }
    }

    #[test]
    fn the_strip_is_drawn_in_each_look() {
        for (look, look_name) in [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")] {
            let theme = Theme::new(&Scheme::SASEON, look);
            let mut scene = snap::SceneTest::new(crate::assets::Assets);
            scene.app().update(|cx| {
                cx.set_global(theme);
                snap::system(cx, gpui::OperatingSystem::Mac);
            });
            let mut frames = String::new();
            for (name, asked) in STRIPS {
                let frame = scene.draw(size(px(480.), px(240.)), move |window, cx| {
                    crate::window_border::frame(window, cx);
                    if let Some(bar) = Bar::of(&asked.options()) {
                        title_bar(window, bar, cx);
                    }
                    cx.new(|_| Parts)
                });
                frames.push_str(name);
                frames.push('\n');
                frames.push_str(&frame);
            }
            insta::assert_snapshot!(format!("strip_scene_{look_name}"), frames);
        }
    }

    /// The size told to an app is the one its rows are given inside the edge.
    #[gpui::test]
    fn the_content_size_is_the_room_inside_the_edge(cx: &mut TestAppContext) {
        cx.update(crate::init);
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (window, _) = opened(cx);
        let mut shown = VisualTestContext::from_window(window, cx);
        let told = shown.update(|window, _| crate::window_border::content_size(window));
        let rows = shown
            .debug_bounds("window-frame-rows")
            .expect("the window has its edge");
        assert_eq!(told, rows.size);
    }

    #[gpui::test]
    fn the_strip_s_close_does_what_the_app_s_close_does(cx: &mut TestAppContext) {
        cx.update(crate::init);
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        // Until the app says what Close does, the strip's Close closes the window.
        let (window, _) = opened(cx);
        let mut shown = VisualTestContext::from_window(window, cx);
        let close = shown
            .debug_bounds("window-bar-close")
            .expect("the strip has Close")
            .center();
        shown.simulate_click(close, gpui::Modifiers::none());
        shown.run_until_parked();
        assert!(
            cx.update(|cx| view::<Parts>(window, cx)).is_none(),
            "Close closed the window"
        );
        // An app that hides a window on Close has its strip hide it too.
        let hidden = Rc::new(std::cell::Cell::new(0));
        cx.update(|cx| {
            let hidden = hidden.clone();
            crate::app::install(
                cx,
                crate::app::Commands::new("Example")
                    .on_close(move |_, _| hidden.set(hidden.get() + 1)),
            );
        });
        let (window, parts) = opened(cx);
        let mut shown = VisualTestContext::from_window(window, cx);
        shown.simulate_click(close, gpui::Modifiers::none());
        shown.run_until_parked();
        assert_eq!(hidden.get(), 1);
        assert_eq!(
            cx.update(|cx| view::<Parts>(window, cx)),
            Some(parts),
            "the window stays open"
        );
    }
}
