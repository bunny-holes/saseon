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
