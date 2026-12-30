//! Buttons joined in a row or a column, one choice among them or several.

use std::rc::Rc;

use gpui::{
    App, Axis, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce,
    Styled as _, Window, div, prelude::FluentBuilder as _, px,
};
use gpui_base::StyledExt as _;

use super::{Action, Button, ButtonVariant};
use crate::draw::Stroke;
use crate::{Disableable, component::Size};

/// What parts two filled buttons joined edge to edge, whose lines would not show: the ground through a slot, as the
/// lettering's strokes are parted.
pub(super) const SEAM: f32 = Stroke::Mark.px();

type Clicks = Rc<dyn Fn(&Vec<usize>, &mut Window, &mut App)>;

/// GPUI Kit's `ButtonGroup` in saseon's lines: [`Button`]s joined edge to edge, their lines shared, in a row or a
/// column ([`Self::layout`]). Only the bottom left and top right of the group are cut by default.
/// Filled buttons are parted by a seam. [`Self::on_click`] gives the app which buttons are
/// pressed (the one pressed, or with [`Self::multiple`] every selected one with the pressed one turned over), after the
/// button's own `on_click`. The group sets its buttons' [`Self::outline`], variant, size and disabled state.
///
/// ```
/// use saseon::IntoElement;
/// use saseon::button::{Button, ButtonGroup};
/// use saseon::Selectable as _;
///
/// # fn view(left: bool) -> impl IntoElement {
/// ButtonGroup::new("align")
///     .child(Button::new("left").label("Left").selected(left))
///     .child(Button::new("right").label("Right").selected(!left))
///     .on_click(|pressed, _, _| { let _ = pressed; })
/// # }
/// ```
#[derive(IntoElement)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each is one of Kit's builder flags"
)]
pub struct ButtonGroup {
    id: ElementId,
    style: gpui::StyleRefinement,
    children: Vec<Button>,
    multiple: bool,
    disabled: bool,
    layout: Axis,
    compact: bool,
    outline: bool,
    variant: Option<ButtonVariant>,
    size: Option<Size>,
    on_click: Option<Clicks>,
}

impl ButtonGroup {
    /// Show the group when it fits the space assigned by the parent. Otherwise
    /// build the alternate control at that size. Only the visible choice receives input.
    pub fn collapse_to<E: IntoElement + 'static>(
        self,
        compact: impl FnOnce(&mut Window, &mut App) -> E + 'static,
    ) -> gpui::ContainerQuery {
        gpui::container_query(move |room, window, cx| {
            let mut buttons = self.into_any_element();
            let space = gpui::AvailableSpace::MaxContent;
            let size = buttons.layout_as_root(gpui::size(space, space), window, cx);
            if size.width > room.width || size.height > room.height {
                compact(window, cx).into_any_element()
            } else {
                buttons
            }
        })
    }

    /// A group with a stable id and no buttons yet.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            style: gpui::StyleRefinement::default(),
            children: Vec::new(),
            multiple: false,
            disabled: false,
            layout: Axis::Horizontal,
            compact: false,
            outline: false,
            variant: None,
            size: None,
            on_click: None,
        }
    }

    /// Adds a button at the end.
    #[must_use]
    pub fn child(mut self, child: Button) -> Self {
        self.children.push(child);
        self
    }

    /// Adds buttons at the end, in order.
    #[must_use]
    pub fn children(mut self, children: impl IntoIterator<Item = Button>) -> Self {
        self.children.extend(children);
        self
    }

    /// Whether several buttons may be selected at once.
    #[must_use]
    pub fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        self
    }

    /// Whether the buttons run across (the default) or down.
    #[must_use]
    pub fn layout(mut self, layout: Axis) -> Self {
        self.layout = layout;
        self
    }

    /// Draws the buttons a size smaller than the group's.
    #[must_use]
    pub fn compact(mut self) -> Self {
        self.compact = true;
        self
    }

    /// Draws every button outlined.
    #[must_use]
    pub fn outline(mut self) -> Self {
        self.outline = true;
        self
    }

    /// Draws every button as `variant`.
    #[must_use]
    pub fn with_variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = Some(variant);
        self
    }

    /// Run `clicks` with the indices of the pressed buttons after a button is pressed.
    #[must_use]
    pub fn on_click(
        mut self,
        clicks: impl Fn(&Vec<usize>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(clicks));
        self
    }
}

impl Disableable for ButtonGroup {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl crate::Sizable for ButtonGroup {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = Some(size.into());
        self
    }
}

impl gpui::Styled for ButtonGroup {
    fn style(&mut self) -> &mut gpui::StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for ButtonGroup {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let selected: Vec<usize> = self
            .children
            .iter()
            .enumerate()
            .filter_map(|(ix, button)| (button.selected == Some(true)).then_some(ix))
            .collect();
        let size = self.size.map(|size| {
            if self.compact {
                match size {
                    Size::Large => Size::Medium,
                    Size::Medium => Size::Small,
                    _ => Size::XSmall,
                }
            } else {
                size
            }
        });
        let horizontal = self.layout == Axis::Horizontal;
        let selector = self.id.clone();
        let buttons: Vec<Button> = self
            .children
            .into_iter()
            .map(|mut button| {
                button.outline |= self.outline;
                if let Some(variant) = self.variant {
                    button.variant = variant;
                }
                if let Some(size) = size {
                    button.size = size;
                }
                button.disabled |= self.disabled;
                button
            })
            .collect();
        let plate = buttons
            .iter()
            .all(|button| matches!(button.kind().0, super::Kind::Primary | super::Kind::Plate));
        let case = super::group_cut(cx);
        let last = buttons.len().saturating_sub(1);
        let (bottom_left, top_right) = if horizontal { (0, last) } else { (last, 0) };
        let seam = px(if plate { SEAM } else { -Stroke::Hair.px() });
        div()
            .id(self.id)
            .debug_selector(|| selector.to_string())
            .flex()
            .refine_style(&self.style)
            .when(!horizontal, gpui::Styled::flex_col)
            .children(buttons.into_iter().enumerate().map(|(ix, mut button)| {
                button.cut.get_or_insert_with(|| {
                    super::end_cut(case, ix == bottom_left, ix == top_right)
                });
                if let Some(clicks) = self.on_click.clone() {
                    let own = button.action.take();
                    let (multiple, selected) = (self.multiple, selected.clone());
                    let report = move |window: &mut Window, cx: &mut App| {
                        let pressed = if multiple {
                            let mut now = selected.clone();
                            if let Some(at) = now.iter().position(|&it| it == ix) {
                                now.remove(at);
                            } else {
                                now.push(ix);
                                now.sort_unstable();
                            }
                            now
                        } else {
                            vec![ix]
                        };
                        clicks(&pressed, window, cx);
                    };
                    button.action = Some(match own {
                        // One that is held is pressed once it was held for its time.
                        Some(Action::Hold(time, run)) => Action::Hold(
                            time,
                            Rc::new(move |held, window, cx| {
                                run(held, window, cx);
                                report(window, cx);
                            }),
                        ),
                        own => Action::Click(Box::new(move |event, window, cx| {
                            if let Some(Action::Click(own)) = &own {
                                own(event, window, cx);
                            }
                            report(window, cx);
                        })),
                    });
                }
                // Each button after the first lies over the line of the one before, so the lines are shared;
                // one filled as its neighbour has no line to share, and stands a seam apart.
                div()
                    .when(ix > 0 && horizontal, |joined| joined.ml(seam))
                    .when(ix > 0 && !horizontal, |joined| joined.mt(seam))
                    .child(button)
            }))
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use gpui::{Context, Modifiers, Render, TestAppContext};

    use super::*;
    use crate::Selectable as _;
    use crate::theme::ActiveTheme as _;

    struct Probe {
        align: usize,
        styles: Vec<usize>,
        log: Rc<RefCell<Vec<Vec<usize>>>>,
    }

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let view = cx.entity().downgrade();
            let log = self.log.clone();
            let styles = self.styles.clone();
            div()
                .flex()
                .flex_col()
                .gap(px(12.))
                .p(px(8.))
                .size_full()
                .bg(cx.theme().panel())
                .child(
                    ButtonGroup::new("align")
                        .children(["Left", "Center", "Right"].into_iter().enumerate().map(
                            |(ix, name)| Button::new(name).label(name).selected(self.align == ix),
                        ))
                        .on_click(move |pressed, _, cx| {
                            log.borrow_mut().push(pressed.clone());
                            let align = pressed[0];
                            let _ = view.update(cx, |probe, cx| {
                                probe.align = align;
                                cx.notify();
                            });
                        }),
                )
                .child(
                    ButtonGroup::new("style")
                        .multiple(true)
                        .outline()
                        .children(
                            ["Bold", "Italic"]
                                .into_iter()
                                .enumerate()
                                .map(|(ix, name)| {
                                    Button::new(name).label(name).selected(styles.contains(&ix))
                                }),
                        )
                        .on_click(|_, _, _| {}),
                )
                .child(
                    ButtonGroup::new("off")
                        .disabled(true)
                        .layout(Axis::Vertical)
                        .child(Button::new("up").label("Up").on_click(|_, _, _| {}))
                        .child(Button::new("down").label("Down").on_click(|_, _, _| {})),
                )
        }
    }

    fn probe() -> Probe {
        Probe {
            align: 0,
            styles: vec![1],
            log: Rc::default(),
        }
    }

    crate::test::states!(
        |_, _| probe(),
        (320., 220.),
        [
            "align", "Left", "Center", "Right", "style", "off", "up", "down"
        ]
    );

    #[gpui::test]
    fn pressing_a_button_chooses_it(cx: &mut TestAppContext) {
        cx.update(|cx| {
            cx.set_global(crate::theme::Theme::new(
                &crate::theme::Scheme::SASEON,
                crate::theme::ThemeMode::Light,
            ));
        });
        let (probe, mut window) = crate::test::open(cx, |_, _| probe());
        let right = window.debug_bounds("Right").expect("drawn").center();
        window.simulate_click(right, Modifiers::none());
        window.run_until_parked();
        assert_eq!(probe.read_with(&window, |p, _| p.align), 2);
        assert_eq!(
            probe.read_with(&window, |p, _| p.log.borrow().clone()),
            vec![vec![2]]
        );
    }
}
