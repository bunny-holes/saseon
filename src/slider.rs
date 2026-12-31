//! A value between two ends, set by pulling: where a video plays, how loud it is, a span of prices.

use gpui::{
    App, Axis, ElementId, Entity, InteractiveElement as _, IntoElement, MouseButton,
    ParentElement as _, RenderOnce, SharedString, Styled as _, Window, div,
    prelude::FluentBuilder as _, relative,
};
use gpui_base as base;
pub use gpui_base::ValueMapping;
pub use gpui_base::slider::{SliderEvent, SliderState, SliderValue};

use crate::Disableable;
use crate::a11y::value_text;
use crate::draw::{Cut, Fade, focus_ring, focus_visible, hatch};
use crate::theme::ActiveTheme as _;
use crate::theme::unit;

/// The thickness of a slider across its line: what the pointer can take hold of.
const HEIGHT: f32 = 20.;
/// The thickness of the line the value runs along.
const TRACK: f32 = 6.;
/// The mark of the value: a bar this thick and this long across the line, in the accent.
const MARK: (f32, f32) = (4., 16.);

/// GPUI Kit's `Slider` in saseon's lines: a value between the ends of a [`SliderState`] along a line, the part up to it
/// in ink (between the two values of a range), the part a player has kept, [`Self::reach`] (a video's buffer), in the
/// hair colour, the rest hatched, and each value marked by an accent bar.
///
/// The app holds the state, as GPUI Kit's does: `SliderState::new().min(0.).max(100.).step(1.).default_value(25.)`,
/// or a range with `default_value((20., 80.))`, and hears it with `cx.subscribe`: [`SliderEvent::Change`] while it is
/// pulled, [`SliderEvent::Release`] once it is let go or a key moved it. A player seeks on `Release` and only shows the
/// time on `Change`.
///
/// It is a slider to assistive technology, one stop in the tab order, named by [`Self::accessibility_label`]: the arrows
/// move it a step, Page Up and Page Down ten, Home and End to the ends. The pointer presses anywhere on the line and
/// pulls, or takes a mark. It takes the width its parent gives it, or the height when [`Self::vertical`]. Disabled
/// ([`Disableable::disabled`]), it is dimmed, out of the tab order and deaf to the pointer and the keys.
#[derive(IntoElement)]
pub struct Slider {
    state: Entity<SliderState>,
    id: Option<ElementId>,
    name: SharedString,
    axis: Axis,
    reach: Option<f32>,
    value_text: Option<SharedString>,
    disabled: bool,
    reverse: bool,
}

impl Slider {
    /// A slider that draws `state` and moves it.
    pub fn new(state: &Entity<SliderState>) -> Self {
        Self {
            state: state.clone(),
            id: None,
            name: SharedString::default(),
            axis: Axis::Horizontal,
            reach: None,
            reverse: false,
            value_text: None,
            disabled: false,
        }
    }

    /// A stable id for the slider among the elements round it, which keeps its focus: one made from its state until it
    /// is given.
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Lays the slider along the width, as it is until told otherwise.
    #[must_use]
    pub fn horizontal(self) -> Self {
        self.axis(Axis::Horizontal)
    }

    /// Lays the slider up the height, its least value at the bottom.
    #[must_use]
    pub fn vertical(self) -> Self {
        self.axis(Axis::Vertical)
    }

    /// Lays the slider along `axis`.
    #[must_use]
    fn axis(mut self, axis: Axis) -> Self {
        self.axis = axis;
        self
    }

    /// The name assistive technology says.
    #[must_use]
    pub fn accessibility_label(mut self, name: impl Into<SharedString>) -> Self {
        self.name = name.into();
        self
    }

    /// How far is kept, in the slider's own values: drawn in the hair colour past the value, and hatched beyond.
    /// Without it all past the value is the hair colour. It is laid along the line as the values are with no mapping.
    #[must_use]
    pub fn reach(mut self, reach: f32) -> Self {
        self.reach = Some(reach);
        self
    }

    /// Fill from the mark to the far end, as GPUI Kit's: what is left rather than what is used. A range is filled
    /// between its marks still.
    #[must_use]
    pub fn reverse(mut self) -> Self {
        self.reverse = true;
        self
    }

    /// What assistive technology reads as the value, such as `1:05 of 3:20` or `70%`, in place of the number.
    #[must_use]
    pub fn value_text(mut self, text: impl Into<SharedString>) -> Self {
        self.value_text = Some(text.into());
        self
    }
}

/// Dims the slider and takes it out of the tab order, deaf to the pointer and the keys, as GPUI Kit's `disabled`.
impl Disableable for Slider {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl RenderOnce for Slider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        debug_assert!(
            !self.name.is_empty(),
            "a slider is read by its accessibility_label"
        );
        let theme = *cx.theme();
        let state = self.state;
        let id = self
            .id
            .unwrap_or_else(|| ElementId::Name(format!("slider-{}", state.entity_id()).into()));
        let focus = window
            .use_keyed_state(id.clone(), cx, |_, cx| cx.focus_handle().tab_stop(true))
            .read(cx)
            .clone();
        let (shown, range, ends) = {
            let state = state.read(cx);
            (
                state.percentage(),
                state.value().is_range(),
                (state.min_value(), state.max_value()),
            )
        };
        let reach = self.reach.map(|reach| {
            let (min, max) = ends;
            let kept = if max > min {
                (reach - min) / (max - min)
            } else {
                0.
            };
            kept.clamp(0., 1.).max(shown.end)
        });
        let vertical = self.axis == Axis::Vertical;
        let disabled = self.disabled;
        let filled = if self.reverse && !range {
            shown.end..1.
        } else {
            shown.clone()
        };
        let keyboard = !disabled && focus_visible(&focus, window);
        // The line along the axis, as the behaviour layer's indicator: the pointer's place on it is the value.
        let across = unit((HEIGHT - TRACK) / 2.);
        let line = base::SliderIndicator::new(&state)
            .absolute()
            .map(|line| {
                if vertical {
                    line.top_0().bottom_0().left(across).w(unit(TRACK))
                } else {
                    line.left_0().right_0().top(across).h(unit(TRACK))
                }
            })
            .bg(theme.hair())
            .when_some(reach, |line, reach| {
                let beyond = div().absolute().map(|beyond| {
                    if vertical {
                        beyond.left_0().right_0().top_0().bottom(relative(reach))
                    } else {
                        beyond.top_0().bottom_0().left(relative(reach)).right_0()
                    }
                });
                line.child(beyond.child(hatch(Cut::default(), theme.hair(), theme.panel())))
            })
            .child(div().absolute().bg(theme.ink()).map(|done| {
                let length = relative(filled.end - filled.start);
                if vertical {
                    done.left_0()
                        .right_0()
                        .bottom(relative(filled.start))
                        .h(length)
                } else {
                    done.top_0()
                        .bottom_0()
                        .left(relative(filled.start))
                        .w(length)
                }
            }));
        let mark = |start: bool, at: f32| {
            let selector = if start { "slider-start" } else { "slider-mark" };
            base::SliderThumb::new(&state)
                .axis(self.axis)
                .start(start)
                .disabled(disabled)
                .debug_selector(move || selector.to_owned())
                .absolute()
                .bg(theme.ring())
                .map(|mark| {
                    let along = unit(-MARK.0 / 2.);
                    let across = unit((HEIGHT - MARK.1) / 2.);
                    if vertical {
                        mark.left(across)
                            .bottom(relative(at))
                            .mb(along)
                            .w(unit(MARK.1))
                            .h(unit(MARK.0))
                    } else {
                        mark.top(across)
                            .left(relative(at))
                            .ml(along)
                            .w(unit(MARK.0))
                            .h(unit(MARK.1))
                    }
                })
        };
        let track = base::SliderTrack::new(&state)
            .axis(self.axis)
            .disabled(disabled)
            .absolute()
            .size_full()
            .child(line)
            .when(range, |track| track.child(mark(true, shown.start)))
            .child(mark(false, shown.end))
            .when(!disabled, |track| {
                let focus = focus.clone();
                track
                    .cursor_pointer()
                    .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                        focus.focus(window, cx);
                    })
            });
        let slider = base::Slider::new(&state)
            .axis(self.axis)
            .disabled(disabled)
            .accessibility_label(self.name)
            .when(!disabled, |slider| slider.track_focus(&focus))
            .relative()
            .flex_none()
            .map(|slider| {
                if vertical {
                    slider.h_full().w(unit(HEIGHT))
                } else {
                    slider.w_full().h(unit(HEIGHT))
                }
            })
            .when(disabled, |slider| slider.opacity(Fade::Disabled.share()))
            .child(track)
            .when(keyboard, |slider| {
                slider.child(focus_ring(Cut::default(), theme.ring()))
            });
        #[cfg(feature = "test-support")]
        let traced = id.to_string();
        let host = div()
            .debug_selector(|| id.to_string())
            .flex_none()
            .map(|host| {
                if vertical {
                    host.h_full()
                } else {
                    host.w_full()
                }
            })
            .child(value_text(self.value_text, slider.render(window, cx)));
        #[cfg(feature = "test-support")]
        let host = crate::test::ControlTrace::watch(host, traced, Some(focus), cx);
        host
    }
}

/// The behaviour layer's own, at the names GPUI Kit's `slider` gives them.
#[expect(
    deprecated,
    reason = "GPUI Kit re-exports it, deprecated in favour of `ValueMapping`, for the apps that still name it"
)]
pub use gpui_base::slider::SliderScale;

#[cfg(test)]
mod tests {
    use gpui::{
        AppContext as _, Context, Modifiers, Render, Subscription, TestAppContext,
        VisualTestContext, point, size,
    };

    use super::*;
    use crate::assets::Assets;
    use crate::test::{self, SceneTest, TestWindowExt as _};
    use crate::theme::{Scheme, Theme, ThemeMode};
    use gpui::px;

    /// A seek bar with a reach, a volume in tenths, a disabled one, a range and a vertical level.
    struct Probe {
        seek: Entity<SliderState>,
        volume: Entity<SliderState>,
        still: Entity<SliderState>,
        span: Entity<SliderState>,
        level: Entity<SliderState>,
        heard: Vec<String>,
        _hearing: Vec<Subscription>,
    }

    impl Probe {
        fn new(cx: &mut Context<Self>) -> Self {
            let state = |value: SliderValue, step: f32, cx: &mut Context<Self>| {
                cx.new(|_| {
                    SliderState::new()
                        .min(0.)
                        .max(1.)
                        .step(step)
                        .default_value(value)
                })
            };
            let seek = state(0.25.into(), 0.05, cx);
            let volume = state(0.5.into(), 0.1, cx);
            let still = state(0.5.into(), 0.05, cx);
            let span = state((0.2, 0.7).into(), 0.05, cx);
            let level = state(0.6.into(), 0.1, cx);
            let hear = |name: &'static str, state: &Entity<SliderState>, cx: &mut Context<Self>| {
                cx.subscribe(state, move |this, _, event: &SliderEvent, cx| {
                    this.heard.push(match event {
                        SliderEvent::Change(value) => format!("{name} change {value}"),
                        SliderEvent::Release(value) => format!("{name} release {value}"),
                    });
                    cx.notify();
                })
            };
            let hearing = vec![
                hear("seek", &seek, cx),
                hear("volume", &volume, cx),
                hear("still", &still, cx),
            ];
            Self {
                seek,
                volume,
                still,
                span,
                level,
                heard: Vec::new(),
                _hearing: hearing,
            }
        }
    }

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let seek = self.seek.read(cx).value().end();
            div()
                .flex()
                .gap(px(12.))
                .p(px(10.))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(12.))
                        .w(px(200.))
                        .child(
                            Slider::new(&self.seek)
                                .id("seek")
                                .accessibility_label("Position")
                                .reach(0.6)
                                .value_text(format!("{:.0}%", seek * 100.)),
                        )
                        .child(
                            div().w(px(100.)).child(
                                Slider::new(&self.volume)
                                    .id("volume")
                                    .accessibility_label("Volume"),
                            ),
                        )
                        .child(
                            Slider::new(&self.still)
                                .id("still")
                                .accessibility_label("Still")
                                .disabled(true),
                        )
                        .child(
                            Slider::new(&self.span)
                                .id("span")
                                .accessibility_label("Span"),
                        ),
                )
                .child(
                    div().h(px(100.)).child(
                        Slider::new(&self.level)
                            .id("level")
                            .accessibility_label("Level")
                            .vertical(),
                    ),
                )
        }
    }

    const BOXES: [&str; 8] = [
        "seek",
        "volume",
        "still",
        "span",
        "level",
        "slider-mark",
        "slider-start",
        "focus-ring",
    ];

    #[gpui::test]
    fn the_pointer_pulls_and_the_keys_step(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (probe, window) = cx.add_window_view(|_, cx| Probe::new(cx));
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
        // The first move starts the drag, the next one pulls.
        window.simulate_mouse_move(at(0.8), Some(MouseButton::Left), Modifiers::none());
        window.simulate_mouse_move(at(1.5), Some(MouseButton::Left), Modifiers::none());
        window.simulate_mouse_up(at(1.5), MouseButton::Left, Modifiers::none());
        window.run_until_parked();
        let heard = probe.read_with(&window, |p, _| p.heard.clone());
        assert_eq!(
            heard.first().map(String::as_str),
            Some("seek change 0.75"),
            "{heard:?}"
        );
        assert_eq!(
            heard.last().map(String::as_str),
            Some("seek release 1"),
            "{heard:?}"
        );
        // The keyboard: Tab goes on to the volume; the arrows, Page Down and Home move it a step each, and each step
        // is a change let go at once.
        window.update(Window::focus_next);
        window.update(|window, cx| window.press("right", cx));
        window.run_until_parked();
        window.update(|window, cx| window.press("right", cx));
        window.run_until_parked();
        let volume = |window: &mut VisualTestContext| {
            probe.read_with(window, |p, cx| p.volume.read(cx).value().end())
        };
        assert!((volume(&mut window) - 0.7).abs() < 1e-4);
        window.update(|window, cx| window.press("pagedown", cx));
        window.run_until_parked();
        assert!(volume(&mut window) < 1e-4);
        window.update(|window, cx| window.press("end", cx));
        window.run_until_parked();
        window.update(|window, cx| window.press("left", cx));
        window.run_until_parked();
        assert!((volume(&mut window) - 0.9).abs() < 1e-4);
        insta::assert_snapshot!(
            "structure_keyboard",
            format!(
                "{}\n{}",
                test::a11y_tree(&mut window),
                test::boxes(&mut window, &BOXES)
            )
        );
    }

    #[gpui::test]
    fn a_disabled_slider_is_out_of_the_tab_order_and_deaf(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (probe, window) = cx.add_window_view(|_, cx| Probe::new(cx));
        let mut window: VisualTestContext = window.clone();
        window.run_until_parked();
        let still = window.debug_bounds("still").expect("drawn");
        window.simulate_mouse_down(still.center(), MouseButton::Left, Modifiers::none());
        window.simulate_mouse_up(still.center(), MouseButton::Left, Modifiers::none());
        window.run_until_parked();
        assert!(
            probe
                .read_with(&window, |p, _| p.heard.clone())
                .iter()
                .all(|heard| !heard.starts_with("still")),
            "a disabled slider takes no press"
        );
        let tree = test::a11y_tree(&mut window);
        let line = tree
            .lines()
            .find(|line| line.contains("\"Still\""))
            .expect("the slider is in the tree");
        assert!(
            !line.contains("on_action=Focus"),
            "it takes no focus: {line}"
        );
    }

    #[test]
    fn the_sliders_in_both_looks() {
        for (look, name) in [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")] {
            let mut scene = SceneTest::new(Assets);
            scene
                .app()
                .update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, look)));
            let frame = scene.draw(size(px(260.), px(140.)), |_, cx| cx.new(Probe::new));
            insta::assert_snapshot!(format!("scene_{name}"), frame);
        }
    }
}
