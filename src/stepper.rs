//! A stepper: the steps of a task in order, the ones done and the one at hand filled apart, each a button to go to it.

use std::cmp::Ordering;
use std::rc::Rc;

use gpui::{
    AnyElement, App, Axis, ClickEvent, ElementId, InteractiveElement as _, IntoElement,
    ParentElement, RenderOnce, Role, SharedString, StatefulInteractiveElement as _,
    StyleRefinement, Styled, Window, div, prelude::FluentBuilder as _, px, svg,
};
use gpui_base::{LogicalStyledExt as _, StyledExt as _};

use crate::draw::{Chamfer, Cut, Fade, SMALLEST_PLATE, cut, focus_ring, focus_visible, plate};
use crate::space::Space;
use crate::styled::ThemeStyled as _;
use crate::text::Step;
use crate::theme::unit;
use crate::theme::{ActiveTheme as _, Tone};
use crate::{Disableable, Sizable, component::Size};

/// What a press on a step does: it is told the step's place, from 0.
type OnClick = Rc<dyn Fn(&usize, &mut Window, &mut App)>;

/// The steps of a task in a row or a column, GPUI Kit's `Stepper`: each a square with its number (or an icon) and its
/// words, joined by a line. The step at hand, [`Self::selected_index`], is filled with the accent, the ones done before
/// it with the plate, joined by an ink line; the ones after are outlined in hair, their words muted. Each step is a button, one stop in the tab order, that
/// tells [`Self::on_click`] its place; the app moves the selection. A screen reader reads it as a list.
#[derive(IntoElement)]
pub struct Stepper {
    id: ElementId,
    style: StyleRefinement,
    items: Vec<StepperItem>,
    selected: usize,
    layout: Axis,
    text_center: bool,
    disabled: bool,
    size: Size,
    on_click: Option<OnClick>,
}

impl Stepper {
    /// A row of no steps, the first selected.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            items: Vec::new(),
            selected: 0,
            layout: Axis::Horizontal,
            text_center: false,
            disabled: false,
            size: Size::default(),
            on_click: None,
        }
    }

    /// Each step's square and words in the middle of its share of the row.
    #[must_use]
    pub fn text_center(mut self, center: bool) -> Self {
        self.text_center = center;
        self
    }

    /// A row of steps, or a column.
    #[must_use]
    pub fn layout(mut self, layout: Axis) -> Self {
        self.layout = layout;
        self
    }

    /// A column of steps.
    #[must_use]
    pub fn vertical(self) -> Self {
        self.layout(Axis::Vertical)
    }

    /// The step at hand, from 0: the ones before it are done.
    #[must_use]
    pub fn selected_index(mut self, index: usize) -> Self {
        self.selected = index;
        self
    }

    /// Put `item` after the steps it has.
    #[must_use]
    pub fn item(mut self, item: StepperItem) -> Self {
        self.items.push(item);
        self
    }

    /// Put `items` after the steps it has.
    #[must_use]
    pub fn items(mut self, items: impl IntoIterator<Item = StepperItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// Told the place of a step pressed, from 0.
    #[must_use]
    pub fn on_click(mut self, handler: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

/// Every step is dimmed, out of the tab order and deaf.
impl Disableable for Stepper {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// The side of the squares: 8 (without a number), 18, 24 or 32 pixels.
impl Sizable for Stepper {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = size.into();
        self
    }
}

impl Styled for Stepper {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// A step of a [`Stepper`]: its words (its children), and an icon in its square in place of its number.
#[derive(IntoElement)]
pub struct StepperItem {
    style: StyleRefinement,
    icon: Option<SharedString>,
    accessibility_label: Option<SharedString>,
    disabled: bool,
    children: Vec<AnyElement>,
    /// Handed by the stepper.
    place: Place,
}

/// Where a step stands, as its stepper tells it.
#[derive(Clone)]
struct Place {
    id: ElementId,
    step: usize,
    count: usize,
    selected: usize,
    layout: Axis,
    text_center: bool,
    size: Size,
    on_click: Option<OnClick>,
}

impl StepperItem {
    /// A step without words.
    #[must_use]
    pub fn new() -> Self {
        Self {
            style: StyleRefinement::default(),
            icon: None,
            accessibility_label: None,
            disabled: false,
            children: Vec::new(),
            place: Place {
                id: "stepper".into(),
                step: 0,
                count: 0,
                selected: 0,
                layout: Axis::Horizontal,
                text_center: false,
                size: Size::default(),
                on_click: None,
            },
        }
    }

    /// An icon in its square in place of its number.
    #[must_use]
    pub fn icon(mut self, icon: impl Into<crate::icon::Icon>) -> Self {
        self.icon = Some(crate::icon::glyph(icon));
        self
    }

    /// What a screen reader reads for the step: its words, as GPUI does not read words drawn in a box.
    #[must_use]
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }
}

impl Default for StepperItem {
    fn default() -> Self {
        Self::new()
    }
}

/// The step is dimmed, out of the tab order and deaf.
impl Disableable for StepperItem {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// Its words.
impl ParentElement for StepperItem {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for StepperItem {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Stepper {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let count = self.items.len();
        let horizontal = self.layout == Axis::Horizontal;
        let selector = self.id.clone();
        let place = Place {
            id: self.id.clone(),
            step: 0,
            count,
            selected: self.selected,
            layout: self.layout,
            text_center: self.text_center,
            size: self.size,
            on_click: self.on_click,
        };
        let disabled = self.disabled;
        div()
            .id(self.id)
            .debug_selector(|| selector.to_string())
            .role(Role::List)
            .w_full()
            .map(|stepper| {
                if horizontal {
                    stepper.flex_row_dir(cx)
                } else {
                    stepper.flex().flex_col()
                }
            })
            .refine_style(&self.style)
            .children(self.items.into_iter().enumerate().map(|(step, mut item)| {
                item.place = Place {
                    step,
                    ..place.clone()
                };
                item.disabled |= disabled;
                item
            }))
    }
}

impl RenderOnce for StepperItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let place = self.place;
        let (step, selected) = (place.step, place.selected);
        let reached = step <= selected;
        let last = step + 1 == place.count;
        let horizontal = place.layout == Axis::Horizontal;
        let side = match place.size {
            Size::XSmall => 8.,
            Size::Small => 18.,
            Size::Large => 32.,
            Size::Medium | Size::Size(_) => 24.,
        };
        let disabled = self.disabled;
        let focus = window
            .use_keyed_state(
                (place.id.clone(), SharedString::from(format!("step-{step}"))),
                cx,
                |_, cx| cx.focus_handle(),
            )
            .read(cx)
            .clone()
            .tab_stop(!disabled);
        let keyboard = focus_visible(&focus, window);
        // What is done is the plate, what is at hand the accent, what is to come a line.
        let (fill, sign) = match step.cmp(&selected) {
            Ordering::Less => (Some(theme.plate()), theme.onplate()),
            Ordering::Equal => (Some(theme.accent()), theme.onaccent()),
            Ordering::Greater => (None, theme.muted()),
        };
        let shape = if side < SMALLEST_PLATE {
            Cut::default()
        } else {
            cut(Chamfer::Key)
        };
        let square = div()
            .relative()
            .size(unit(side))
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .step(Step::Label)
            .text_color(sign)
            .map(|square| match fill {
                Some(fill) => square.child(plate(shape, Some(fill), None)),
                None => square.border_1().border_color(theme.hair()),
            })
            .when(place.size != Size::XSmall, |square| {
                square.child(match self.icon {
                    Some(icon) => svg()
                        .path(icon)
                        .size(unit(side * 0.6))
                        .text_color(sign)
                        .into_any_element(),
                    None => (step + 1).to_string().into_any_element(),
                })
            });
        let trigger = div()
            .id(("step", step))
            .debug_selector(|| format!("{}-step-{step}", place.id))
            .relative()
            .role(Role::Button)
            .when_some(self.accessibility_label, |trigger, label| {
                trigger.aria_label(label)
            })
            .aria_selected(step == selected)
            .map(|trigger| {
                if horizontal {
                    trigger.flex().flex_col().gap_by(Space::Tight)
                } else {
                    trigger.flex_row_dir(cx).gap_by(Space::Near)
                }
            })
            .items_start()
            .when(place.text_center, gpui::Styled::items_center)
            .step(Step::Label)
            .tone(if reached { Tone::Ink } else { Tone::Muted }, &theme)
            .child(square)
            .children(self.children)
            .when(keyboard, |trigger| {
                trigger.child(focus_ring(Cut::default(), theme.ring()))
            })
            .when(!disabled, |trigger| {
                let on_click = place.on_click.clone();
                trigger.track_focus(&focus).cursor_pointer().on_click(
                    move |_: &ClickEvent, window, cx| {
                        if let Some(on_click) = &on_click {
                            on_click(&step, window, cx);
                        }
                    },
                )
            });
        let trigger = if disabled {
            crate::a11y::disabled(trigger).into_any_element()
        } else {
            crate::a11y::brought_into_view(trigger).into_any_element()
        };
        // The line to the next step: ink once that step is reached, hair before.
        let line = (!last).then(|| {
            let color = if step < selected {
                theme.ink()
            } else {
                theme.hair()
            };
            if horizontal {
                div()
                    .flex_1()
                    .h(px(1.))
                    .mt(unit(side / 2.))
                    .mx(unit(8.))
                    .bg(color)
            } else {
                // The room at its ends is inside its box, so the step is as high as it says and the next stands clear.
                div()
                    .min_h(unit(24.))
                    .flex_1()
                    .ml(unit(side / 2.))
                    .py(unit(4.))
                    .child(div().w(px(1.)).h_full().min_h(unit(16.)).bg(color))
            }
        });
        div()
            .id(("stepper-item", step))
            .role(Role::ListItem)
            .aria_position_in_set(step + 1)
            .aria_size_of_set(place.count)
            .relative()
            .map(|item| {
                if horizontal {
                    item.flex_row_dir(cx)
                } else {
                    item.flex().flex_col()
                }
            })
            .when(!last, gpui::Styled::flex_1)
            .when(place.text_center, |item| item.flex_1().justify_center())
            .items_start()
            .when(disabled, |item| item.fade(Fade::Disabled))
            .refine_style(&self.style)
            .child(trigger)
            .children(line)
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use gpui::{Context, Modifiers, Render, TestAppContext};

    use super::*;
    use crate::icon::IconName;
    use crate::theme::{Scheme, Theme, ThemeMode};

    struct Probe {
        picks: Rc<RefCell<Vec<usize>>>,
    }

    fn steps() -> [StepperItem; 3] {
        [
            StepperItem::new()
                .accessibility_label("Account")
                .child("Account"),
            StepperItem::new().accessibility_label("Plan").child("Plan"),
            StepperItem::new()
                .icon(IconName::Check)
                .accessibility_label("Done")
                .child("Done"),
        ]
    }

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let picks = self.picks.clone();
            div()
                .size_full()
                .p(px(8.))
                .flex()
                .flex_col()
                .gap(px(16.))
                .bg(cx.theme().panel())
                .child(
                    Stepper::new("row")
                        .selected_index(1)
                        .items(steps())
                        .on_click(move |step, _, _| picks.borrow_mut().push(*step)),
                )
                .child(
                    Stepper::new("column")
                        .vertical()
                        .small()
                        .selected_index(0)
                        .items(steps()),
                )
        }
    }

    crate::test::states!(
        |_, _| Probe {
            picks: Rc::default()
        },
        (320., 200.),
        ["row", "column"]
    );

    #[gpui::test]
    fn a_press_tells_the_step(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let picks: Rc<RefCell<Vec<usize>>> = Rc::default();
        let held = picks.clone();
        let (_, mut window) = crate::test::open(cx, move |_, _| Probe { picks: held });
        window.simulate_resize(gpui::size(px(320.), px(200.)));
        window.run_until_parked();
        let third = window.debug_bounds("row-step-2").expect("drawn").center();
        window.simulate_click(third, Modifiers::none());
        window.run_until_parked();
        assert_eq!(*picks.borrow(), [2]);
    }
}
