//! A value between nothing and all, set by pulling: where a video plays, how loud it is.

use std::rc::Rc;

use gpui::{
    App, Bounds, DispatchPhase, ElementId, FocusHandle, InteractiveElement as _, IntoElement,
    KeyDownEvent, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement as _,
    Pixels, RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled as _, Window,
    canvas, div, prelude::FluentBuilder as _, px, relative,
};

use crate::Disableable;
use crate::a11y::disabled;
use crate::callback::Callback;
use crate::draw::{Cut, focus_ring, focus_visible, hatch};
use crate::theme::ActiveTheme as _;

/// The height of a slider: what the pointer can take hold of.
const HEIGHT: f32 = 20.;
/// The height of the line the value runs along.
const TRACK: f32 = 6.;
/// The mark of the value: a bar this wide and this high, in the accent.
const MARK: (f32, f32) = (4., 16.);

/// What a [`Slider`] reports as it is pulled.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Slide {
    /// The value, from 0 to 1.
    pub value: f32,
    /// Whether the pull is over: the pointer let go, or a key moved it. A player seeks once it is done and only shows
    /// the time while it is not.
    pub done: bool,
}

/// The host's callback, shared by the handlers that report a move.
type Change = Rc<dyn Fn(&Slide, &mut Window, &mut App)>;

struct Hold {
    focus: FocusHandle,
    bounds: Bounds<Pixels>,
    dragging: bool,
}

/// A value from 0 to 1 along a line: the part up to it in ink, the part a player has kept (a video's buffer) in the hair
/// colour, the rest hatched, and the value marked by an accent bar. It is a slider to assistive technology, one stop in
/// the tab order: the arrows move it by a step, Page Up and Page Down by ten, Home and End to the ends. The pointer
/// presses anywhere on it and pulls. It takes the width its parent gives it. Without [`Self::on_change`], or
/// [`Disableable::disabled`], it is dimmed and disabled: out of the tab order and deaf to the pointer and the keys.
#[derive(IntoElement)]
pub struct Slider {
    id: ElementId,
    name: SharedString,
    value: f32,
    reach: Option<f32>,
    step: f32,
    value_text: Option<SharedString>,
    change: Option<Callback<Slide>>,
    disabled: bool,
}

impl Slider {
    /// A slider with a stable id, named `name` for assistive technology.
    pub fn new(id: impl Into<ElementId>, name: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            value: 0.,
            reach: None,
            step: 0.05,
            value_text: None,
            change: None,
            disabled: false,
        }
    }

    /// Where the value stands, from 0 to 1.
    #[must_use]
    pub fn value(mut self, value: f32) -> Self {
        self.value = value.clamp(0., 1.);
        self
    }

    /// How far is kept, from 0 to 1: drawn in the hair colour past the value, and hatched beyond. Without it all past
    /// the value is the hair colour.
    #[must_use]
    pub fn reach(mut self, reach: f32) -> Self {
        self.reach = Some(reach.clamp(0., 1.));
        self
    }

    /// How far an arrow key moves the value: 0.05 by default.
    #[must_use]
    pub fn step(mut self, step: f32) -> Self {
        self.step = step.clamp(0.001, 1.);
        self
    }

    /// What assistive technology reads as the value, such as `1:05 of 3:20` or `70%`, instead of the number.
    #[must_use]
    pub fn value_text(mut self, text: impl Into<SharedString>) -> Self {
        self.value_text = Some(text.into());
        self
    }

    /// Report each move of the value.
    #[must_use]
    pub fn on_change(mut self, change: impl Fn(&Slide, &mut Window, &mut App) + 'static) -> Self {
        self.change = Some(Box::new(change));
        self
    }
}

/// Dim the slider and take it out of the tab order, even with a callback, as GPUI Kit's `disabled`.
impl Disableable for Slider {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// The value at `x` across `bounds`.
fn value_at(x: Pixels, bounds: Bounds<Pixels>) -> f32 {
    let width = f32::from(bounds.size.width);
    if width <= 0. {
        return 0.;
    }
    (f32::from(x - bounds.left()) / width).clamp(0., 1.)
}

/// `value` as assistive technology reads it: to four places, without the noise of an `f32` widened.
fn spoken(value: f32) -> f64 {
    (f64::from(value) * 10_000.).round() / 10_000.
}

/// The value a key moves `value` to, by `step`, or `None` for a key that does not move it.
fn keyed(key: &str, value: f32, step: f32) -> Option<f32> {
    let to = match key {
        "left" | "down" => value - step,
        "right" | "up" => value + step,
        "pagedown" => value - step * 10.,
        "pageup" => value + step * 10.,
        "home" => 0.,
        "end" => 1.,
        _ => return None,
    };
    Some(to.clamp(0., 1.))
}

impl RenderOnce for Slider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let id = self.id;
        let hold = window.use_keyed_state(id.clone(), cx, |_, cx| Hold {
            focus: cx.focus_handle().tab_stop(true),
            bounds: Bounds::default(),
            dragging: false,
        });
        let (focus, dragging) = {
            let hold = hold.read(cx);
            (hold.focus.clone(), hold.dragging)
        };
        let value = self.value;
        let reach = self.reach.map(|reach| reach.max(value));
        let selector = id.clone();
        #[cfg(feature = "test-support")]
        let traced = id.to_string();
        let track = div()
            .absolute()
            .left_0()
            .right_0()
            .top(px((HEIGHT - TRACK) / 2.))
            .h(px(TRACK))
            .bg(theme.hair())
            .when_some(reach, |track, reach| {
                track.child(
                    div()
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .left(relative(reach))
                        .right_0()
                        .child(hatch(Cut::default(), theme.hair(), theme.panel())),
                )
            })
            .child(
                div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .left_0()
                    .w(relative(value))
                    .bg(theme.ink()),
            );
        let mark = div()
            .absolute()
            .top(px((HEIGHT - MARK.1) / 2.))
            .left(relative(value))
            .w_0()
            .h(px(MARK.1))
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left(px(-MARK.0 / 2.))
                    .w(px(MARK.0))
                    .h_full()
                    .bg(theme.accent()),
            );
        let slider = div()
            .id(id)
            .debug_selector(move || selector.to_string())
            .role(Role::Slider)
            .aria_label(self.name)
            .aria_numeric_value(spoken(value))
            .aria_min_numeric_value(0.)
            .aria_max_numeric_value(1.)
            .aria_numeric_value_step(spoken(self.step))
            .aria_orientation(accesskit::Orientation::Horizontal)
            .when_some(
                self.value_text,
                gpui::StatefulInteractiveElement::aria_value,
            )
            .relative()
            .w_full()
            .h(px(HEIGHT))
            .flex_none()
            .child(track)
            .child(mark);
        #[cfg(feature = "test-support")]
        let slider = crate::test::ControlTrace::watch(slider, traced, Some(focus.clone()), cx);
        let Some(change) = self.change.filter(|_| !self.disabled) else {
            return disabled(slider.opacity(0.45)).into_any_element();
        };
        let change: Change = Rc::from(change);
        let keyboard = focus_visible(&focus, window);
        let step = self.step;
        // Where the slider lies on screen, kept for the pointer; and while it is pulled, the pointer followed past its
        // edges, which the slider's own handlers do not see.
        let follow = canvas(
            {
                let hold = hold.clone();
                move |bounds, _, cx| hold.update(cx, |hold, _| hold.bounds = bounds)
            },
            {
                let hold = hold.clone();
                let change = change.clone();
                move |bounds, (), window, _| {
                    if !dragging {
                        return;
                    }
                    let moved = change.clone();
                    window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                        if phase == DispatchPhase::Bubble
                            && event.pressed_button == Some(MouseButton::Left)
                        {
                            let value = value_at(event.position.x, bounds);
                            moved(&Slide { value, done: false }, window, cx);
                        }
                    });
                    let hold = hold.clone();
                    let change = change.clone();
                    window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
                        if phase == DispatchPhase::Bubble && event.button == MouseButton::Left {
                            hold.update(cx, |hold, cx| {
                                hold.dragging = false;
                                cx.notify();
                            });
                            let value = value_at(event.position.x, bounds);
                            change(&Slide { value, done: true }, window, cx);
                        }
                    });
                }
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full();
        slider
            .child(follow)
            .track_focus(&focus)
            .cursor_pointer()
            .when(keyboard, |slider| {
                slider.child(focus_ring(Cut::default(), theme.ring()))
            })
            .on_mouse_down(MouseButton::Left, {
                let change = change.clone();
                let focus = focus.clone();
                move |event: &MouseDownEvent, window, cx| {
                    focus.focus(window, cx);
                    let bounds = hold.update(cx, |hold, cx| {
                        hold.dragging = true;
                        cx.notify();
                        hold.bounds
                    });
                    let value = value_at(event.position.x, bounds);
                    change(&Slide { value, done: false }, window, cx);
                }
            })
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                let Some(value) = keyed(&event.keystroke.key, value, step) else {
                    return;
                };
                cx.stop_propagation();
                change(&Slide { value, done: true }, window, cx);
            })
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use gpui::{
        AppContext as _, Context, Modifiers, Render, TestAppContext, VisualTestContext, point, size,
    };

    use super::*;
    use crate::assets::Assets;
    use crate::test::{self, SceneTest, TestWindowExt as _};
    use crate::theme::{Scheme, Theme, ThemeMode};

    #[derive(Default)]
    struct Probe {
        seek: f32,
        volume: f32,
        slides: Vec<Slide>,
    }

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .flex_col()
                .gap(px(12.))
                .p(px(10.))
                .w(px(220.))
                .child(
                    Slider::new("seek", "Position")
                        .value(self.seek)
                        .reach(0.6)
                        .value_text(format!("{:.0}%", self.seek * 100.))
                        .on_change(cx.listener(|this, slide: &Slide, _, cx| {
                            this.seek = slide.value;
                            this.slides.push(*slide);
                            cx.notify();
                        })),
                )
                .child(
                    div().w(px(100.)).child(
                        Slider::new("volume", "Volume")
                            .value(self.volume)
                            .step(0.1)
                            .on_change(cx.listener(|this, slide: &Slide, _, cx| {
                                this.volume = slide.value;
                                cx.notify();
                            })),
                    ),
                )
                .child(Slider::new("still", "Still").value(0.5))
        }
    }

    const BOXES: [&str; 4] = ["seek", "volume", "still", "focus-ring"];

    #[gpui::test]
    fn the_pointer_pulls_and_the_keys_step(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (probe, window) = cx.add_window_view(|_, _| Probe {
            seek: 0.25,
            volume: 0.5,
            slides: Vec::new(),
        });
        let mut window: VisualTestContext = window.clone();
        window.run_until_parked();
        insta::assert_snapshot!(
            "structure_idle",
            format!(
                "{}\n{}",
                test::a11y_tree(&mut window),
                test::boxes(&mut window, &BOXES)
            )
        );
        // Press at three quarters, pull past the right edge, let go there.
        let seek = window.debug_bounds("seek").expect("drawn");
        let y = seek.center().y;
        let at = |fraction: f32| point(seek.left() + seek.size.width * fraction, y);
        window.simulate_mouse_down(at(0.75), MouseButton::Left, Modifiers::none());
        window.simulate_mouse_move(at(1.5), Some(MouseButton::Left), Modifiers::none());
        window.simulate_mouse_up(at(1.5), MouseButton::Left, Modifiers::none());
        let slides = probe.read_with(&window, |p, _| p.slides.clone());
        assert_eq!(
            slides,
            [
                Slide {
                    value: 0.75,
                    done: false
                },
                Slide {
                    value: 1.,
                    done: false
                },
                Slide {
                    value: 1.,
                    done: true
                },
            ]
        );
        // The keyboard: Tab goes on to the volume; the arrows, Page Down and Home move it.
        window.update(Window::focus_next);
        window.update(|window, cx| window.press("right", cx));
        window.run_until_parked();
        window.update(|window, cx| window.press("right", cx));
        window.run_until_parked();
        assert!((probe.read_with(&window, |p, _| p.volume) - 0.7).abs() < 1e-4);
        window.update(|window, cx| window.press("pagedown", cx));
        window.run_until_parked();
        assert!(probe.read_with(&window, |p, _| p.volume) < 1e-4);
        window.update(|window, cx| window.press("end", cx));
        window.run_until_parked();
        window.update(|window, cx| window.press("left", cx));
        window.run_until_parked();
        assert!((probe.read_with(&window, |p, _| p.volume) - 0.9).abs() < 1e-4);
        insta::assert_snapshot!(
            "structure_keyboard",
            format!(
                "{}\n{}",
                test::a11y_tree(&mut window),
                test::boxes(&mut window, &BOXES)
            )
        );
    }

    /// A slider with a callback, disabled.
    struct Off(usize);

    impl Render for Off {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div().w(px(200.)).p(px(8.)).child(
                Slider::new("off", "Off")
                    .value(0.5)
                    .disabled(true)
                    .on_change(cx.listener(|this, _: &Slide, _, cx| {
                        this.0 += 1;
                        cx.notify();
                    })),
            )
        }
    }

    #[gpui::test]
    fn a_disabled_slider_is_dimmed_out_of_the_tab_order_and_deaf(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (probe, mut window) = test::open(cx, |_, _| Off(0));
        window.run_until_parked();
        let off = window.debug_bounds("off").expect("drawn");
        window.simulate_mouse_down(off.center(), MouseButton::Left, Modifiers::none());
        window.simulate_mouse_up(off.center(), MouseButton::Left, Modifiers::none());
        window.simulate_keystrokes("tab right");
        assert_eq!(probe.read_with(&window, |p, _| p.0), 0);
        test::a11y_tree(&mut window);
        let marks = test::marks();
        assert!(
            marks
                .lines()
                .any(|line| line.starts_with("off") && line.contains("disabled")),
            "the slider is read as disabled:\n{marks}"
        );
    }

    #[test]
    fn the_keys_step_and_stop_at_the_ends() {
        assert_eq!(keyed("right", 0.98, 0.05), Some(1.));
        assert_eq!(keyed("left", 0.02, 0.05), Some(0.));
        assert_eq!(keyed("home", 0.5, 0.05), Some(0.));
        assert_eq!(keyed("end", 0.5, 0.05), Some(1.));
        assert_eq!(keyed("tab", 0.5, 0.05), None);
    }

    #[test]
    fn the_sliders_in_both_looks() {
        for (look, name) in [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")] {
            let mut scene = SceneTest::new(Assets);
            scene
                .app()
                .update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, look)));
            let frame = scene.draw(size(px(220.), px(100.)), |_, cx| {
                cx.new(|_| Probe {
                    seek: 0.25,
                    volume: 0.5,
                    slides: Vec::new(),
                })
            });
            insta::assert_snapshot!(format!("scene_{name}"), frame);
        }
    }
}
