//! The title strip of a window that has no system frame: the strip that changes fill as one under the pointer, the
//! window's three controls where the system puts them, and the handle that moves the window. The app puts its title in;
//! what the controls do beyond Close is the window's own business, so the part does it, and so is what a double click on
//! the strip does: what the system does on its own title bars.
//!
//! The controls are the draft's rings. As the system's own buttons do, they show their signs while the pointer is on
//! any of them; the one under the pointer fills with ink, and its name shows under it.

use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyElement, App, ClickEvent, Div, ElementId, InteractiveElement as _, IntoElement,
    ParentElement, RenderOnce, Role, SharedString, Stateful, StatefulInteractiveElement as _,
    Styled as _, Window, div, px, svg,
};

use crate::assets::Icon;
use crate::callback::Callback;
use crate::draw::{Cut, plate};
use crate::theme::Theme;
use crate::ui::window_frame::WINDOW_CUT;

/// How tall the strip is, as the draft's title bar.
const HEIGHT: f32 = 40.;
/// The first control stands 20px from the window's left, the draft's `pl-5`.
const START: f32 = 20.;
/// The content ends 56px from the window's right, the draft's `pr-14`, short of the cut corner.
const END: f32 = 56.;
/// The cut of the strip's fill under the pointer. The strip stands inside the frame's 1px line, so a cut this much
/// smaller than the frame's puts the fill's slant against the inside of the line's slant: the line is 1px across, the
/// slant moves `√2` along the edge for each pixel across, and the strip starts 1px in on both edges.
const HOVER_CUT: f32 = WINDOW_CUT - (2. - std::f32::consts::SQRT_2);
const RING: f32 = 14.;
const DOT: f32 = 5.;
const SIGN: f32 = 8.;
/// The group the three rings are, which shows their signs while the pointer is on any of them.
const CONTROLS: &str = "window-bar-controls";

/// Which end of the strip the controls stand at.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Side {
    /// macOS: Close, Minimize and Zoom from the left, where the system's own buttons stand.
    Start,
    /// Elsewhere: Minimize, Maximize and Close at the right.
    End,
}

impl Side {
    const OF_THIS_SYSTEM: Self = if cfg!(target_os = "macos") {
        Self::Start
    } else {
        Self::End
    };
}

/// The title strip of a frameless window. Its children are the title, laid out on the handle that moves the window.
#[derive(IntoElement)]
pub struct WindowBar {
    on_close: Callback<ClickEvent>,
    labels: [SharedString; 3],
    maximized: bool,
    side: Side,
    title: Vec<AnyElement>,
}

impl WindowBar {
    /// A strip whose Close control calls `on_close`: closing a window is the app's to decide (hide it, ask, quit).
    pub fn new(on_close: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        let zoom = if cfg!(target_os = "macos") {
            "Zoom"
        } else {
            "Maximize"
        };
        Self {
            on_close: Box::new(on_close),
            labels: ["Close".into(), "Minimize".into(), zoom.into()],
            maximized: false,
            side: Side::OF_THIS_SYSTEM,
            title: Vec::new(),
        }
    }

    /// The names the controls are read by, in the app's language: Close, Minimize, then Zoom (Maximize, or Restore
    /// while the window is maximized).
    #[must_use]
    pub fn labels(
        mut self,
        close: impl Into<SharedString>,
        minimize: impl Into<SharedString>,
        zoom: impl Into<SharedString>,
    ) -> Self {
        self.labels = [close.into(), minimize.into(), zoom.into()];
        self
    }

    /// Whether the window fills the screen now, so the zoom ring's sign is the one that restores it.
    #[must_use]
    pub fn maximized(mut self, maximized: bool) -> Self {
        self.maximized = maximized;
        self
    }

    #[cfg(test)]
    fn side(mut self, side: Side) -> Self {
        self.side = side;
        self
    }
}

impl ParentElement for WindowBar {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.title.extend(elements);
    }
}

impl RenderOnce for WindowBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.global::<Theme>();
        let [close_label, minimize_label, zoom_label] = self.labels;
        let on_close = self.on_close;
        let zoom_sign = if self.maximized {
            Icon::Restore
        } else {
            Icon::Maximize
        };
        // The draft's dot marks the close ring until the signs show.
        let close = ring("close", Icon::Close, close_label, theme, window, cx)
            .child(
                div()
                    .size(px(DOT))
                    .rounded_full()
                    .bg(theme.accent)
                    .group_hover(CONTROLS, |dot| dot.opacity(0.)),
            )
            .on_click(move |event, window, cx| on_close(event, window, cx));
        let minimize = ring(
            "minimize",
            Icon::Minimize,
            minimize_label,
            theme,
            window,
            cx,
        )
        .on_click(|_, window, _| window.minimize_window());
        let zoom = ring("zoom", zoom_sign, zoom_label, theme, window, cx)
            .on_click(|_, window, _| window.zoom_window());
        // Windows clicks these itself, as its own buttons: Maximize restores a maximized window and offers the snap
        // layouts.
        #[cfg(windows)]
        let (minimize, zoom) = (
            minimize.window_control_area(gpui::WindowControlArea::Min),
            zoom.window_control_area(gpui::WindowControlArea::Max),
        );
        let controls = div().group(CONTROLS).flex().flex_none().gap(px(8.));
        let controls = match self.side {
            Side::Start => controls.child(close).child(minimize).child(zoom),
            Side::End => controls.child(minimize).child(zoom).child(close),
        };
        let handle = div()
            .id("window-bar-handle")
            .debug_selector(|| "window-bar-handle".to_owned())
            .flex_1()
            .min_w(px(0.))
            .h_full()
            .flex()
            .items_center()
            .gap(px(8.))
            .children(self.title);
        // Windows moves the window from the handle itself, and maximizes or restores it on a double click there.
        #[cfg(windows)]
        let handle = handle.window_control_area(gpui::WindowControlArea::Drag);
        let strip = div()
            .debug_selector(|| "window-bar-strip".to_owned())
            .relative()
            .size_full()
            .flex()
            .items_center()
            .pl(px(START))
            .pr(px(END))
            .gap(px(16.))
            .text_color(theme.ink);
        let strip = match self.side {
            Side::Start => strip.child(controls).child(handle),
            Side::End => strip.child(handle).child(controls),
        };
        // The whole strip changes fill as one under the pointer, edge to edge inside the frame's line and along its cut
        // corner; the frame draws its crosshair over it.
        let hovered = window.use_keyed_state("window-bar-hover", cx, |_, _| false);
        let lit = *hovered.read(cx);
        div()
            .id("window-bar")
            .debug_selector(|| "window-bar".to_owned())
            .relative()
            .flex()
            .flex_none()
            .w_full()
            .h(px(HEIGHT))
            .border_b_1()
            .border_color(theme.hair)
            .on_hover(move |inside, _, cx| {
                hovered.update(cx, |value, cx| {
                    if *value != *inside {
                        *value = *inside;
                        cx.notify();
                    }
                });
            })
            .when(lit, |bar| {
                bar.child(plate(Cut::top_right(HOVER_CUT), Some(theme.panel2), None))
            })
            // Off Windows the whole strip but the controls is the handle, its ends too. Pressed, it moves the window;
            // pressed twice, it does what the system does on its own title bars: on macOS, what "Double-click a
            // window's title bar" in the system settings says (Fill, Zoom, Minimize or nothing, never full screen);
            // elsewhere, Maximize.
            .when(!cfg!(windows), |bar| {
                bar.on_mouse_down(gpui::MouseButton::Left, |event, window, _| {
                    if window.is_fullscreen() {
                        return;
                    }
                    if event.click_count != 2 {
                        window.start_window_move();
                    } else if cfg!(target_os = "macos") {
                        window.titlebar_double_click();
                    } else {
                        window.zoom_window();
                    }
                })
            })
            .child(strip)
    }
}

/// One control: a small ring on the panel, its sign in ink while the pointer is on the controls, filled with ink and its
/// sign in the panel's colour while the pointer is on it, its name under it. The ring keeps the panel inside while the
/// strip around it changes fill, so what is drawn in it stands on the panel it is drawn for.
fn ring(
    name: &'static str,
    sign: Icon,
    label: SharedString,
    theme: Theme,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    let group = format!("window-bar-{name}");
    let ring = div()
        .id(name)
        .debug_selector(move || format!("window-bar-{name}"))
        .group(group.clone())
        .role(Role::Button)
        .aria_label(label.clone())
        .size(px(RING))
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .border_1()
        .border_color(theme.ink)
        .bg(theme.panel)
        .cursor_pointer()
        .hover(move |ring| ring.bg(theme.plate))
        .child(
            div()
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .opacity(0.)
                .group_hover(CONTROLS, |signs| signs.opacity(1.))
                .child(
                    svg()
                        .size(px(SIGN))
                        .path(sign.path())
                        .text_color(theme.ink)
                        .group_hover(group, move |sign| sign.text_color(theme.onplate)),
                ),
        );
    // A press on a control is the control's: it does not move the window.
    let ring = ring.when(!cfg!(windows), |ring| {
        ring.on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
    });
    super::tip::with_tip(
        ring,
        ElementId::Name(format!("window-bar-{name}-tip").into()),
        label,
        false,
        window,
        cx,
    )
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::rc::Rc;

    use gpui::{
        AppContext as _, Context, Modifiers, MouseButton, MouseDownEvent, MouseMoveEvent,
        PlatformInput, Render, TestAppContext, VisualTestContext, point, size,
    };

    use super::*;
    use crate::a11y::static_text;
    use crate::assets::Assets;
    use crate::testing::{self, SceneTest};
    use crate::theme::{Look, Scheme};
    use crate::ui::window_frame::WindowFrame;

    #[derive(Clone, Copy)]
    enum State {
        Start,
        End,
        Named,
    }

    struct Probe {
        state: State,
        closed: Rc<Cell<usize>>,
    }

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let closed = self.closed.clone();
            let bar = WindowBar::new(move |_, _, _| closed.set(closed.get() + 1))
                .child(static_text("title", "Title", div().child("Title")));
            let bar = match self.state {
                State::Start => bar.side(Side::Start),
                State::End => bar.side(Side::End),
                State::Named => bar
                    .side(Side::Start)
                    .labels("Fermer", "Réduire", "Agrandir"),
            };
            WindowFrame::new()
                .child(bar)
                .child(div().debug_selector(|| "body".to_owned()).flex_1())
        }
    }

    const STATES: [(State, &str); 3] = [
        (State::Start, "start"),
        (State::End, "end"),
        (State::Named, "named"),
    ];

    const BOXES: [&str; 9] = [
        "window-bar",
        "window-bar-strip",
        "window-bar-close",
        "window-bar-minimize",
        "window-bar-zoom",
        "window-bar-handle",
        "mark",
        "body",
        "tip",
    ];

    #[gpui::test]
    fn the_controls_stand_where_the_system_puts_them_and_close_goes_to_the_app(
        cx: &mut TestAppContext,
    ) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, Look::Light)));
        for (state, name) in STATES {
            let closed = Rc::new(Cell::new(0));
            let probe_closed = closed.clone();
            let (_, window) = cx.add_window_view(move |_, _| Probe {
                state,
                closed: probe_closed,
            });
            let mut window: VisualTestContext = window.clone();
            window.simulate_resize(size(px(480.), px(200.)));
            window.run_until_parked();
            insta::assert_snapshot!(
                format!("structure_{name}"),
                format!(
                    "{}\n{}",
                    testing::a11y_tree(&mut window),
                    testing::boxes(&mut window, &BOXES)
                )
            );
            // Under the pointer, the close ring's name shows under it.
            let at = window
                .debug_bounds("window-bar-close")
                .expect("the close ring is drawn")
                .center();
            window.simulate_mouse_move(at, None, Modifiers::none());
            window.run_until_parked();
            insta::assert_snapshot!(
                format!("structure_{name}_close_under_the_pointer"),
                testing::boxes(&mut window, &["window-bar-close", "tip"])
            );
            window.simulate_click(at, Modifiers::none());
            assert_eq!(closed.get(), 1, "{name}");
        }
    }

    /// Past the title, at the strip's right end: not in the handle's box, but still the strip's.
    const PAST_THE_TITLE: (f32, f32) = (440., 20.);

    fn press_past_the_title(cx: &mut TestAppContext, click_count: usize) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, Look::Light)));
        let (_, window) = cx.add_window_view(|_, _| Probe {
            state: State::Start,
            closed: Rc::default(),
        });
        let mut window: VisualTestContext = window.clone();
        window.simulate_resize(size(px(480.), px(200.)));
        window.run_until_parked();
        let (x, y) = PAST_THE_TITLE;
        window.simulate_event(MouseDownEvent {
            button: MouseButton::Left,
            position: point(px(x), px(y)),
            click_count,
            ..Default::default()
        });
    }

    /// A press anywhere on the strip but a control moves the window. The test window cannot move and says so, which is
    /// how this test sees the move start.
    #[cfg(not(windows))]
    #[gpui::test]
    #[should_panic(expected = "not implemented")]
    fn a_press_on_the_strip_moves_the_window(cx: &mut TestAppContext) {
        press_past_the_title(cx, 1);
    }

    /// The second press of a double click asks the system what its title bars do then, and does not move the window.
    #[cfg(target_os = "macos")]
    #[gpui::test]
    fn a_double_click_on_the_strip_does_what_the_system_does(cx: &mut TestAppContext) {
        press_past_the_title(cx, 2);
    }

    #[test]
    fn the_strip_changes_fill_as_one_and_the_rings_show_their_signs_under_the_pointer() {
        for (look, look_name) in [(Look::Light, "light"), (Look::Dark, "dark")] {
            let theme = Theme::new(&Scheme::SASEON, look);
            let mut scene = SceneTest::new(Assets);
            scene.app().update(|cx| cx.set_global(theme));
            let mut frames = String::new();
            // The close ring's centre is 20px + 7px from the window's left, 20px down: 1px of line, then the rows.
            for (step, x, y) in [
                ("idle", 240., 120.),
                ("strip", 240., 20.),
                ("minimize", 50., 21.),
                ("close", 28., 21.),
                ("leave", 240., 120.),
            ] {
                let frame = scene.draw_after(
                    size(px(480.), px(200.)),
                    |_, cx| {
                        cx.new(|_| Probe {
                            state: State::Start,
                            closed: Rc::default(),
                        })
                    },
                    |window, cx| {
                        window.dispatch_event(
                            PlatformInput::MouseMove(MouseMoveEvent {
                                position: point(px(x), px(y)),
                                ..Default::default()
                            }),
                            cx,
                        );
                    },
                );
                let strip = if y < 40. { theme.panel2 } else { theme.panel };
                assert!(frame.contains(&testing::hex(strip)), "{step}: {frame}");
                // The ring under the pointer fills with ink; the strip does not.
                if matches!(step, "minimize" | "close") {
                    assert!(
                        frame.contains(&testing::hex(theme.plate)),
                        "{step}: {frame}"
                    );
                }
                frames.push_str(step);
                frames.push('\n');
                frames.push_str(&frame);
            }
            insta::assert_snapshot!(format!("scene_{look_name}"), frames);
        }
    }
}
