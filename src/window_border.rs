//! The edge of a window that has no system frame: the draft's window plate, cut at the top right and bottom left, its
//! line in ink, and a crosshair in the two square corners. [`open_window`](crate::open_window) takes the system frame
//! off, and the behaviour layer's root draws this round the window's view in its place, as GPUI Kit's root draws Kit's
//! window border: the app lays its rows out in its view and wraps nothing. [`set_window_border`] changes how a window's
//! edge is drawn. A window that fills its screen, maximised or full screen, has no cut. Where the system cuts a window
//! by a region (Windows), the window takes the shape this draws; where the app draws the frame (X11 and Wayland), a
//! press on a band along its edge resizes the window, as in Kit. Drawn in a view, it is a picture of a window.

use std::collections::HashMap;
use std::rc::Rc;

use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyElement, App, Global, InteractiveElement as _, IntoElement, ParentElement, RenderOnce,
    Styled as _, Window, WindowId, canvas, div, px,
};

use saseon_kit::window_border::{resize_hit_zones, resize_on_press};

use crate::draw::{Chamfer, Corner, Cut, mark, plate};
use crate::theme::ActiveTheme as _;

mod ground;
pub use ground::{background, content_cut, paint_inside};

/// How much the window's top right and bottom left corners are cut, as in the draft's window.
pub const WINDOW_CUT: f32 = Chamfer::Window.px();

/// How far either side of the edge a press resizes a window whose frame the app draws, as in GPUI Kit.
const RESIZE_HIT_SIZE: f32 = 4.;

/// How each window [`open_window`](crate::open_window) took the system frame off has its edge drawn.
#[derive(Default)]
struct Frames(HashMap<WindowId, Style>);

impl Global for Frames {}

/// What makes a window's edge from [`WindowBorder::new`].
type Style = Rc<dyn Fn(WindowBorder) -> WindowBorder>;

/// Has the behaviour layer's root draw the draft's window edge round `window`'s view, until
/// [`set_window_border`] changes it.
pub(crate) fn frame(window: &Window, cx: &mut App) {
    cx.default_global::<Frames>()
        .0
        .insert(window.window_handle().window_id(), Rc::new(|border| border));
}

/// Forgets the edge of `window`, which has closed.
pub(crate) fn forget(window: WindowId, cx: &mut App) {
    if cx.has_global::<Frames>() {
        cx.global_mut::<Frames>().0.remove(&window);
    }
}

/// Changes how the edge of `window` is drawn: `style` is given the draft's [`WindowBorder`] and gives it back as the
/// window should have it, such as a picture in picture's `|border| border.cut(Cut::top_right(16.)).marks(false)`. Only
/// for a window [`open_window`](crate::open_window) took the system frame off; it does nothing to another.
pub fn set_window_border(
    window: &mut Window,
    cx: &mut App,
    style: impl Fn(WindowBorder) -> WindowBorder + 'static,
) {
    let id = window.window_handle().window_id();
    if let Some(frame) = cx.default_global::<Frames>().0.get_mut(&id) {
        *frame = Rc::new(style);
        window.refresh();
    }
}

/// The edge `window` is drawn with, for what stands in its corners: the draft's where nobody changed it.
pub(crate) fn frame_of(window: &Window, cx: &App) -> WindowBorder {
    let id = window.window_handle().window_id();
    let frame = cx.try_global::<Frames>().and_then(|it| it.0.get(&id));
    match frame {
        Some(style) => style(WindowBorder::new()),
        None => WindowBorder::new(),
    }
}

/// How far the cut at the bottom left of `window` comes in from the corner, which has none while it fills the screen.
#[cfg(feature = "parts")]
pub(crate) fn foot_corner(window: &Window, cx: &App) -> f32 {
    if saseon_core::window::fills_screen(window) {
        0.
    } else {
        frame_of(window, cx).cut.bottom_left.max(0.)
    }
}

/// The line of the edge, which the window's content stands inside.
const LINE: gpui::Pixels = px(1.);

/// The size a window's content has: the window without the line of the edge [`open_window`](crate::open_window) draws
/// round it. Lay a view out by this, not by `viewport_size`, or its columns come to more than the room they stand in.
pub fn content_size(window: &Window) -> gpui::Size<gpui::Pixels> {
    let whole = window.viewport_size();
    if saseon_core::window::SYSTEM_FRAME {
        gpui::size(whole.width - LINE * 2., whole.height - LINE * 2.)
    } else {
        whole
    }
}

/// `surface`, the window's content under the behaviour layer's root, inside the window's edge when it has one.
pub(crate) fn decorate(surface: AnyElement, window: &Window, cx: &App) -> AnyElement {
    let Some(style) = cx
        .try_global::<Frames>()
        .and_then(|frames| frames.0.get(&window.window_handle().window_id()))
        .cloned()
    else {
        return surface;
    };
    let mut border = style(WindowBorder::new());
    border.edge = true;
    border.child(surface).into_any_element()
}

/// The whole window's edge. Its children stack from the top inside the line, so a title strip, the rows and a footer go
/// in as they are; what goes [`over`](Self::over) covers the line too.
#[derive(IntoElement)]
pub struct WindowBorder {
    cut: Cut,
    marks: bool,
    maximized: Option<bool>,
    rows: Vec<AnyElement>,
    over: Option<AnyElement>,
    /// Drawn by the root as the window's own edge, not as a picture of one.
    edge: bool,
}

impl WindowBorder {
    fn drawn_cut(&self, window: &Window) -> Cut {
        if self
            .maximized
            .unwrap_or_else(|| saseon_core::window::fills_screen(window))
        {
            Cut::default()
        } else {
            self.cut
        }
    }

    /// The draft's window, with its crosshairs.
    pub fn new() -> Self {
        Self {
            cut: Cut::top_right_and_bottom_left(WINDOW_CUT),
            marks: true,
            maximized: None,
            rows: Vec::new(),
            over: None,
            edge: false,
        }
    }

    /// Which corners are cut: the top right and bottom left, 30px, by default. A small window takes a smaller cut, such
    /// as a picture in picture's `Cut::top_right(16.)`.
    #[must_use]
    pub fn cut(mut self, cut: Cut) -> Self {
        self.cut = cut;
        self
    }

    /// Whether the crosshairs stand in the top left and bottom right corners.
    #[must_use]
    pub fn marks(mut self, shown: bool) -> Self {
        self.marks = shown;
        self
    }

    pub(crate) fn has_marks(&self) -> bool {
        self.marks
    }

    /// How far its cut at the top right comes in from the corner.
    pub(crate) fn corner(&self) -> f32 {
        self.cut.top_right.max(0.)
    }

    /// Draws the frame as a window that fills its screen has it, with no cut, or as any other window has it, whatever
    /// the window it stands in does: for a picture of a window. Without it, the frame reads the window, and a frame
    /// that is the window's whole edge gives the window its shape.
    #[must_use]
    pub fn maximized(mut self, maximized: bool) -> Self {
        self.maximized = Some(maximized);
        self
    }

    /// Stands `element` over the whole window, line included: the veil under a dialog.
    #[must_use]
    pub fn over(mut self, element: impl IntoElement) -> Self {
        self.over = Some(element.into_any_element());
        self
    }
}

impl Default for WindowBorder {
    fn default() -> Self {
        Self::new()
    }
}

impl ParentElement for WindowBorder {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.rows.extend(elements);
    }
}

impl RenderOnce for WindowBorder {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let cut = self.cut;
        let drawn = self.drawn_cut(window);
        // The 1px padding keeps the rows inside the plate's line, as the draft's border does.
        div()
            .debug_selector(|| "window-frame".to_owned())
            .relative()
            .size_full()
            .p(LINE)
            .child(plate(drawn, Some(theme.panel()), Some(theme.ink())))
            // Only where the system cuts a window by a region, and never in a picture of a window. The window is told
            // the cut it has when it does not fill its screen, so it takes it back at once when it stops filling it.
            .when(cfg!(windows) && self.maximized.is_none(), |frame| {
                frame.child(
                    canvas(
                        |_, _, _| (),
                        move |bounds, (), window: &mut Window, _: &mut App| {
                            saseon_core::window::follow_frame(window, bounds, cut);
                        },
                    )
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full(),
                )
            })
            .child(
                div()
                    .debug_selector(|| "window-frame-rows".to_owned())
                    .relative()
                    .size_full()
                    .flex()
                    .flex_col()
                    .children(self.rows)
                    // Over the rows, so a fill in a row, such as a title strip under the pointer, never hides them.
                    .when(self.marks, |rows| {
                        rows.child(mark(Corner::TopLeft, theme.hair()))
                            .child(mark(Corner::BottomRight, theme.hair()))
                    }),
            )
            .children(self.over)
            // Where the app draws the frame, a press along its edge resizes the window.
            .when(self.edge, |frame| {
                let decorations = window.window_decorations();
                frame.when_some(
                    match decorations {
                        gpui::Decorations::Client { tiling } if window.is_resizable() => {
                            Some(tiling)
                        }
                        _ => None,
                    },
                    |frame, tiling| {
                        frame
                            .on_mouse_down(gpui::MouseButton::Left, |_, window, cx| {
                                resize_on_press(px(0.), px(RESIZE_HIT_SIZE), window, cx);
                            })
                            .children(resize_hit_zones(
                                window.viewport_size(),
                                px(0.),
                                px(RESIZE_HIT_SIZE),
                                &tiling,
                                gpui::point(px(0.), px(0.)),
                            ))
                    },
                )
            })
    }
}

#[cfg(test)]
mod tests {
    use gpui::{AppContext as _, Context, Render, TestAppContext, VisualTestContext, size};

    use super::*;
    use crate::a11y::static_text;
    use crate::assets::Assets;
    use crate::test::{self, SceneTest};
    use crate::theme::{Scheme, Theme, ThemeMode};

    #[derive(Clone, Copy)]
    enum State {
        Plain,
        NoMarks,
        Over,
        Small,
        /// A picture of a window that fills its screen.
        Maximized,
    }

    struct Probe(State);

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let rows = |frame: WindowBorder| {
                frame
                    .child(
                        div()
                            .debug_selector(|| "strip".to_owned())
                            .h(px(40.))
                            .child(static_text("title", "Title", div().child("Title"))),
                    )
                    .child(div().debug_selector(|| "body".to_owned()).flex_1())
            };
            match self.0 {
                State::Plain => rows(WindowBorder::new()),
                State::NoMarks => rows(WindowBorder::new().marks(false)),
                State::Small => rows(WindowBorder::new().cut(Cut::top_right(16.)).marks(false)),
                State::Maximized => rows(WindowBorder::new().maximized(true)),
                State::Over => rows(
                    WindowBorder::new().over(
                        div()
                            .id("veil")
                            .debug_selector(|| "veil".to_owned())
                            .absolute()
                            .inset_0(),
                    ),
                ),
            }
        }
    }

    const STATES: [(State, &str); 5] = [
        (State::Plain, "plain"),
        (State::NoMarks, "no_marks"),
        (State::Over, "over"),
        (State::Small, "small"),
        (State::Maximized, "maximized"),
    ];

    #[gpui::test]
    fn the_rows_stand_inside_the_line(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        for (state, name) in STATES {
            let (_, window) = cx.add_window_view(move |_, _| Probe(state));
            let mut window: VisualTestContext = window.clone();
            window.simulate_resize(size(px(320.), px(200.)));
            window.run_until_parked();
            insta::assert_snapshot!(
                format!("structure_{name}"),
                format!(
                    "{}\n{}",
                    test::a11y_tree(&mut window),
                    test::boxes(
                        &mut window,
                        &[
                            "window-frame",
                            "window-frame-rows",
                            "strip",
                            "body",
                            "mark",
                            "veil"
                        ]
                    )
                )
            );
        }
    }

    #[test]
    fn the_plate_is_drawn_in_each_look() {
        for (look, look_name) in [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")] {
            let theme = Theme::new(&Scheme::SASEON, look);
            let mut scene = SceneTest::new(Assets);
            scene.app().update(|cx| cx.set_global(theme));
            let mut frames = String::new();
            for (state, name) in STATES {
                let frame = scene.draw(size(px(320.), px(200.)), move |_, cx| {
                    cx.new(|_| Probe(state))
                });
                assert!(frame.contains(&test::hex(theme.panel())), "{name}: {frame}");
                assert!(frame.contains(&test::hex(theme.ink())), "{name}: {frame}");
                frames.push_str(name);
                frames.push('\n');
                frames.push_str(&frame);
            }
            insta::assert_snapshot!(format!("scene_{look_name}"), frames);
        }
    }

    /// The rows of [`Probe`], as an app's view lays them out for the root to draw the edge round.
    struct Rows;

    impl Render for Rows {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .flex()
                .flex_col()
                .child(
                    div()
                        .debug_selector(|| "strip".to_owned())
                        .h(px(40.))
                        .child(static_text("title", "Title", div().child("Title"))),
                )
                .child(div().debug_selector(|| "body".to_owned()).flex_1())
        }
    }

    /// In a window `open_window` took the system frame off, the root draws the edge round the view as the view drew it
    /// round its rows, and as `set_window_border` says.
    #[test]
    fn the_root_draws_the_window_edge_as_a_view_drew_it() {
        let theme = Theme::new(&Scheme::SASEON, ThemeMode::Light);
        let mut scene = SceneTest::new(Assets);
        scene.app().update(|cx| cx.set_global(theme));
        let at = size(px(320.), px(200.));
        let drawn = scene.draw(at, |_, cx| cx.new(|_| Probe(State::Plain)));
        let framed = scene.draw(at, |window, cx| {
            frame(window, cx);
            cx.new(|_| Rows)
        });
        assert_eq!(framed, drawn);
        let small = scene.draw(at, |_, cx| cx.new(|_| Probe(State::Small)));
        let styled = scene.draw(at, |window, cx| {
            frame(window, cx);
            set_window_border(window, cx, |border| {
                border.cut(Cut::top_right(16.)).marks(false)
            });
            cx.new(|_| Rows)
        });
        assert_eq!(styled, small);
        // A window `open_window` did not take the frame off, such as a test's, has no edge.
        let bare = scene.draw(at, |_, cx| cx.new(|_| Rows));
        assert!(!bare.contains("path"), "{bare}");
    }

    /// The frame reads the window: full screen, it is drawn with no cut, as a picture of a maximized window is.
    #[test]
    fn a_window_that_fills_its_screen_has_no_cut() {
        let theme = Theme::new(&Scheme::SASEON, ThemeMode::Light);
        let mut scene = SceneTest::new(Assets);
        scene.app().update(|cx| cx.set_global(theme));
        let mut draw = |full_screen: bool| {
            scene.draw_after(
                size(px(320.), px(200.)),
                |_, cx| cx.new(|_| Probe(State::Plain)),
                move |window, _| {
                    if full_screen {
                        window.toggle_fullscreen();
                    }
                },
            )
        };
        let windowed = draw(false);
        let full_screen = draw(true);
        let pictured = scene.draw(size(px(320.), px(200.)), |_, cx| {
            cx.new(|_| Probe(State::Maximized))
        });
        assert_ne!(full_screen, windowed);
        assert_eq!(full_screen, pictured);
    }
}
