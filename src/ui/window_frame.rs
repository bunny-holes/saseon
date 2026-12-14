//! The edge of a window that has no system frame: the draft's window plate, cut at the top right and bottom left, its
//! line in ink, and a crosshair in the two square corners. The app takes the system frame off and lays its rows out
//! inside; this draws what stands in the frame's place. A window that fills its screen, maximised or full screen, has
//! no cut. Where the system cuts a window by a region (Windows), the window takes the shape this draws.

use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyElement, App, InteractiveElement as _, IntoElement, ParentElement, RenderOnce, Styled as _,
    Window, canvas, div, px,
};

use crate::draw::{Corner, Cut, mark, plate};
use crate::theme::Theme;

/// How much the window's top right and bottom left corners are cut, as in the draft's window.
pub const WINDOW_CUT: f32 = 30.;

/// The whole window's edge. Its children stack from the top inside the line, so a title strip, the rows and a footer go
/// in as they are; what goes [`over`](Self::over) covers the line too.
#[derive(IntoElement)]
pub struct WindowFrame {
    cut: Cut,
    marks: bool,
    maximized: Option<bool>,
    rows: Vec<AnyElement>,
    over: Option<AnyElement>,
}

impl WindowFrame {
    /// The draft's window, with its crosshairs.
    pub fn new() -> Self {
        Self {
            cut: Cut::top_right_and_bottom_left(WINDOW_CUT),
            marks: true,
            maximized: None,
            rows: Vec::new(),
            over: None,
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

impl Default for WindowFrame {
    fn default() -> Self {
        Self::new()
    }
}

impl ParentElement for WindowFrame {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.rows.extend(elements);
    }
}

impl RenderOnce for WindowFrame {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.global::<Theme>();
        let cut = self.cut;
        let filled = self
            .maximized
            .unwrap_or_else(|| crate::window::fills_screen(window));
        let drawn = if filled { Cut::default() } else { cut };
        // The 1px padding keeps the rows inside the plate's line, as the draft's border does.
        div()
            .debug_selector(|| "window-frame".to_owned())
            .relative()
            .size_full()
            .p(px(1.))
            .child(plate(drawn, Some(theme.panel), Some(theme.ink)))
            // Only where the system cuts a window by a region, and never in a picture of a window. The window is told
            // the cut it has when it does not fill its screen, so it takes it back at once when it stops filling it.
            .when(cfg!(windows) && self.maximized.is_none(), |frame| {
                frame.child(
                    canvas(
                        |_, _, _| (),
                        move |bounds, (), window: &mut Window, _: &mut App| {
                            crate::window::follow_frame(window, bounds, cut);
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
                        rows.child(mark(Corner::TopLeft, theme.hair))
                            .child(mark(Corner::BottomRight, theme.hair))
                    }),
            )
            .children(self.over)
    }
}

#[cfg(test)]
mod tests {
    use gpui::{AppContext as _, Context, Render, TestAppContext, VisualTestContext, size};

    use super::*;
    use crate::a11y::static_text;
    use crate::assets::Assets;
    use crate::testing::{self, SceneTest};
    use crate::theme::{Look, Scheme};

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
            let rows = |frame: WindowFrame| {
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
                State::Plain => rows(WindowFrame::new()),
                State::NoMarks => rows(WindowFrame::new().marks(false)),
                State::Small => rows(WindowFrame::new().cut(Cut::top_right(16.)).marks(false)),
                State::Maximized => rows(WindowFrame::new().maximized(true)),
                State::Over => rows(
                    WindowFrame::new().over(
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
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, Look::Light)));
        for (state, name) in STATES {
            let (_, window) = cx.add_window_view(move |_, _| Probe(state));
            let mut window: VisualTestContext = window.clone();
            window.simulate_resize(size(px(320.), px(200.)));
            window.run_until_parked();
            insta::assert_snapshot!(
                format!("structure_{name}"),
                format!(
                    "{}\n{}",
                    testing::a11y_tree(&mut window),
                    testing::boxes(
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
        for (look, look_name) in [(Look::Light, "light"), (Look::Dark, "dark")] {
            let theme = Theme::new(&Scheme::SASEON, look);
            let mut scene = SceneTest::new(Assets);
            scene.app().update(|cx| cx.set_global(theme));
            let mut frames = String::new();
            for (state, name) in STATES {
                let frame = scene.draw(size(px(320.), px(200.)), move |_, cx| {
                    cx.new(|_| Probe(state))
                });
                assert!(
                    frame.contains(&testing::hex(theme.panel)),
                    "{name}: {frame}"
                );
                assert!(frame.contains(&testing::hex(theme.ink)), "{name}: {frame}");
                frames.push_str(name);
                frames.push('\n');
                frames.push_str(&frame);
            }
            insta::assert_snapshot!(format!("scene_{look_name}"), frames);
        }
    }

    /// The frame reads the window: full screen, it is drawn with no cut, as a picture of a maximized window is.
    #[test]
    fn a_window_that_fills_its_screen_has_no_cut() {
        let theme = Theme::new(&Scheme::SASEON, Look::Light);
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
