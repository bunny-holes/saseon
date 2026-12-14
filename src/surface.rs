//! An area that shows what the app draws, a picture or a video, and tells the app what the pointer does on it.

use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, ClickEvent, Div, ElementId, InteractiveElement, Interactivity,
    IntoElement, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement, Pixels,
    Point, RenderOnce, Role, SharedString, Stateful, StatefulInteractiveElement, StyleRefinement,
    Styled, Window, canvas, div,
};

use crate::callback::Callback;

/// What the app shows and what the pointer does on it: a press, the pointer moved while the press holds, the press let
/// go (on the area or off it), and a click. It draws nothing of its own and is not a control: assistive technology
/// reads it as a group with its name, and the app's keys and controls (a play button, a slider) carry what it does.
/// It takes the size and layout its host gives it, as a `div` does, and lays its children out the same way; scrolls
/// and pinches come through [`InteractiveElement`]. [`Self::on_measure`] reports the area's bounds as they are laid
/// out, for a host that fits a picture to it.
///
/// A control on the area takes its own click; the area hears the press under it too, as a hold that ends at once.
#[derive(IntoElement)]
pub struct Surface {
    base: Stateful<Div>,
    press: Option<Callback<Point<Pixels>>>,
    drag: Option<Callback<Point<Pixels>>>,
    release: Option<Callback<()>>,
    click: Option<Callback<ClickEvent>>,
    measure: Option<Callback<Bounds<Pixels>>>,
}

impl Surface {
    /// An area with a stable id, named `name` for assistive technology.
    pub fn new(id: impl Into<ElementId>, name: impl Into<SharedString>) -> Self {
        let id = id.into();
        let selector = id.to_string();
        Self {
            base: div()
                .id(id)
                .debug_selector(move || selector)
                .role(Role::Group)
                .aria_label(name.into()),
            press: None,
            drag: None,
            release: None,
            click: None,
            measure: None,
        }
    }

    /// Report where the main button went down on the area.
    #[must_use]
    pub fn on_press(
        mut self,
        press: impl Fn(&Point<Pixels>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.press = Some(Box::new(press));
        self
    }

    /// Report where the pointer is as it moves with the main button held.
    #[must_use]
    pub fn on_drag(
        mut self,
        drag: impl Fn(&Point<Pixels>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.drag = Some(Box::new(drag));
        self
    }

    /// Report that the main button went up, on the area or off it.
    #[must_use]
    pub fn on_release(mut self, release: impl Fn(&(), &mut Window, &mut App) + 'static) -> Self {
        self.release = Some(Box::new(release));
        self
    }

    /// Report a click on the area, with its count: two for a double click.
    #[must_use]
    pub fn on_click(
        mut self,
        click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.click = Some(Box::new(click));
        self
    }

    /// Report the area's bounds each time it is laid out.
    #[must_use]
    pub fn on_measure(
        mut self,
        measure: impl Fn(&Bounds<Pixels>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.measure = Some(Box::new(measure));
        self
    }
}

impl Styled for Surface {
    fn style(&mut self) -> &mut StyleRefinement {
        self.base.style()
    }
}

impl InteractiveElement for Surface {
    fn interactivity(&mut self) -> &mut Interactivity {
        self.base.interactivity()
    }
}

impl StatefulInteractiveElement for Surface {}

impl ParentElement for Surface {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.base.extend(elements);
    }
}

impl RenderOnce for Surface {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut area = self.base;
        if let Some(press) = self.press {
            area = area.on_mouse_down(
                MouseButton::Left,
                move |event: &MouseDownEvent, window, cx| {
                    press(&event.position, window, cx);
                },
            );
        }
        if let Some(drag) = self.drag {
            area = area.on_mouse_move(move |event: &MouseMoveEvent, window, cx| {
                if event.pressed_button == Some(MouseButton::Left) {
                    drag(&event.position, window, cx);
                }
            });
        }
        if let Some(release) = self.release {
            let release = Rc::new(release);
            let outside = release.clone();
            area = area
                .on_mouse_up(MouseButton::Left, move |_: &MouseUpEvent, window, cx| {
                    release(&(), window, cx);
                })
                .on_mouse_up_out(MouseButton::Left, move |_: &MouseUpEvent, window, cx| {
                    outside(&(), window, cx);
                });
        }
        if let Some(click) = self.click {
            area = area.on_click(move |event, window, cx| click(event, window, cx));
        }
        // The area's own bounds: those of its first child, laid out over the whole of it, behind the rest.
        match self.measure {
            Some(measure) => area.child(
                canvas(
                    move |bounds, window, cx| measure(&bounds, window, cx),
                    |_, (), _, _| {},
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
            ),
            None => area,
        }
    }
}

#[cfg(test)]
mod tests {
    use gpui::{
        AppContext as _, Context, Modifiers, Render, TestAppContext, VisualTestContext, point, px,
        size,
    };

    use super::*;
    use crate::Sizable as _;
    use crate::assets::Assets;
    use crate::button::Button;
    use crate::styled::StyledExt as _;
    use crate::test::{self, SceneTest};
    use crate::theme::{ActiveTheme as _, Fill, Scheme, Theme, ThemeMode};

    #[derive(Default)]
    struct Probe {
        heard: Vec<String>,
        size: Option<(f32, f32)>,
    }

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let theme = *cx.theme();
            div()
                .flex()
                .flex_col()
                .gap(px(10.))
                .p(px(10.))
                .child(Button::new("before", "Before").on_click(|_, _, _| {}))
                .child(
                    Surface::new("picture", "Picture")
                        .relative()
                        .w(px(200.))
                        .h(px(120.))
                        .fill(Fill::Panel2, &theme)
                        .on_press(cx.listener(|this, at: &Point<Pixels>, _, _| {
                            this.heard.push(format!("press {at:?}"));
                        }))
                        .on_drag(cx.listener(|this, at: &Point<Pixels>, _, _| {
                            this.heard.push(format!("drag {at:?}"));
                        }))
                        .on_release(cx.listener(|this, (): &(), _, _| {
                            this.heard.push("release".to_owned());
                        }))
                        .on_click(cx.listener(|this, event: &ClickEvent, _, _| {
                            this.heard.push(format!("click {}", event.click_count()));
                        }))
                        .on_measure(cx.listener(|this, bounds: &Bounds<Pixels>, _, _| {
                            this.size =
                                Some((f32::from(bounds.size.width), f32::from(bounds.size.height)));
                        }))
                        .child(
                            div().absolute().top(px(8.)).right(px(8.)).child(
                                Button::new("on-top", "On top")
                                    .small()
                                    .on_click(|_, _, _| {}),
                            ),
                        ),
                )
                .child(Button::new("after", "After").on_click(|_, _, _| {}))
        }
    }

    #[gpui::test]
    fn the_area_reports_the_pointer_and_its_size(cx: &mut TestAppContext) {
        cx.update(|cx| {
            cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light));
            crate::app::install(cx, crate::app::Commands::new("saseon"));
        });
        let (probe, window) = cx.add_window_view(|_, _| Probe::default());
        let mut window: VisualTestContext = window.clone();
        window.update(|window, _| window.activate_window());
        window.run_until_parked();
        insta::assert_snapshot!(
            "structure",
            format!(
                "{}\n{}",
                test::a11y_tree(&mut window),
                test::boxes(&mut window, &["picture", "on-top"])
            )
        );
        assert_eq!(probe.read_with(&window, |p, _| p.size), Some((200., 120.)));
        // A press, a pull and a let go, then a click.
        let at = window.debug_bounds("picture").expect("drawn").center();
        window.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
        window.simulate_mouse_move(
            at + point(px(12.), px(0.)),
            MouseButton::Left,
            Modifiers::none(),
        );
        window.simulate_mouse_up(
            at + point(px(12.), px(0.)),
            MouseButton::Left,
            Modifiers::none(),
        );
        window.simulate_click(at, Modifiers::none());
        insta::assert_snapshot!("heard", probe.read_with(&window, |p, _| p.heard.join("\n")));
        // The area is not a control: Tab goes from the button before it to the control on it, then past it.
        window.simulate_keystrokes("tab tab");
        window.run_until_parked();
        assert!(test::a11y_tree(&mut window).contains("Button \"On top\""));
        window.simulate_keystrokes("tab");
        window.run_until_parked();
        insta::assert_snapshot!("keyboard", test::a11y_tree(&mut window));
    }

    #[test]
    fn the_area_in_both_looks() {
        for (look, name) in [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")] {
            let mut scene = SceneTest::new(Assets);
            scene
                .app()
                .update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, look)));
            let frame = scene.draw(size(px(240.), px(240.)), |_, cx| {
                cx.new(|_| Probe::default())
            });
            insta::assert_snapshot!(format!("scene_{name}"), frame);
        }
    }
}
