//! Buttons joined in a row or a column, one choice among them or several.

use std::rc::Rc;

use gpui::{
    App, Axis, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce,
    Styled as _, Window, div, prelude::FluentBuilder as _, px,
};
use gpui_base::StyledExt as _;

use super::{Action, Button, ButtonVariant};
use crate::draw::{Chamfer, Outline, Stroke};
use crate::theme::{ActiveTheme as _, unit};
use crate::{Disableable, component::Size};

/// What parts two filled buttons joined edge to edge, whose lines would not show: the ground through a slot, as the
/// lettering's strokes are parted.
pub(super) const SEAM: f32 = Stroke::Mark.px();

/// How far a divider holds the buttons on both sides of it apart.
const DIVIDER: f32 = 6.;
/// How long the line of a divider is among buttons with no line of their own.
const LINE: f32 = 16.;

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
    /// Before which of the children a divider stands.
    dividers: Vec<usize>,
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
            dividers: Vec::new(),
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

    /// Parts the buttons after it from those before it, inside the one group: the group's lines go on past a gap between
    /// the two. It is none of the buttons [`Self::on_click`] counts. At an end of the group it shows nothing.
    #[must_use]
    pub fn divider(mut self) -> Self {
        self.dividers.push(self.children.len());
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

    /// Draws every button with no line round it until the pointer is on it. Only a [`Self::divider`] parts them.
    #[must_use]
    pub fn ghost(self) -> Self {
        self.with_variant(ButtonVariant::Ghost)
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
                button.gives = horizontal;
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
        let rounded = matches!(
            Outline::current(cx, Chamfer::Key, true),
            Outline::Rounded(_)
        );
        let last = buttons.len().saturating_sub(1);
        let (bottom_left, top_right) = if horizontal { (0, last) } else { (last, 0) };
        let seam = px(if plate { SEAM } else { -Stroke::Hair.px() });
        // Where the buttons have a line round them it goes on past the divider, which is a gap between two of theirs.
        // Among ghosts, which have none, it is a hair line, and among filled ones the ground alone.
        let lined =
            |button: &Button| button.outline || matches!(button.kind().0, super::Kind::Line);
        let lined = buttons.iter().all(lined);
        let (ink, hair) = (cx.theme().edge(), cx.theme().hair());
        let dividers = self.dividers;
        let parted = move |ix: usize| ix > 0 && dividers.contains(&ix);
        let divider = move || {
            let gap = unit(if lined || plate {
                DIVIDER
            } else {
                DIVIDER + 3.
            });
            let divider = div()
                .debug_selector(|| "divider".to_owned())
                .flex_none()
                .flex()
                .items_center()
                .justify_center();
            let (divider, line) = if horizontal {
                (divider.w(gap), div().w(px(Stroke::Hair.px())).h(unit(LINE)))
            } else {
                (divider.h(gap), div().h(px(Stroke::Hair.px())).w(unit(LINE)))
            };
            match (lined, horizontal) {
                (true, true) => divider.border_t_1().border_b_1().border_color(ink),
                (true, false) => divider.border_l_1().border_r_1().border_color(ink),
                _ if plate => divider,
                _ => divider.child(line.bg(hair)),
            }
        };
        div()
            .id(self.id)
            .debug_selector(|| selector.to_string())
            .flex()
            .min_w_0()
            .max_w_full()
            .refine_style(&self.style)
            .when(!horizontal, gpui::Styled::flex_col)
            .children(
                buttons
                    .into_iter()
                    .enumerate()
                    .flat_map(move |(ix, mut button)| {
                        if rounded {
                            button.ends = Some(super::Ends {
                                horizontal,
                                first: ix == 0,
                                last: ix == last,
                            });
                        } else {
                            button.cut.get_or_insert_with(|| {
                                super::end_cut(case, ix == bottom_left, ix == top_right)
                            });
                        }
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
                        let parted = parted(ix);
                        let joined = ix > 0 && !parted;
                        let button = div()
                            .when(horizontal, |button| button.flex().min_w_0())
                            .when(joined && horizontal, |button| button.ml(seam))
                            .when(joined && !horizontal, |button| button.mt(seam))
                            .child(button);
                        parted.then(divider).into_iter().chain([button])
                    }),
            )
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use gpui::{Context, Modifiers, Render, TestAppContext};

    use super::*;
    use crate::icon::IconName;
    use crate::theme::{Scheme, Theme, ThemeMode};
    use crate::{Selectable as _, Sizable as _};

    /// Three buttons with a divider before the last, and one before the first, which parts nothing.
    struct Parted(Axis, bool, Rc<RefCell<Vec<Vec<usize>>>>);

    impl Render for Parted {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let key = |name: &'static str| {
                Button::icon_only(name, IconName::Plus, name).with_size(Size::Small)
            };
            let log = Rc::clone(&self.2);
            let group = ButtonGroup::new("group").layout(self.0).divider();
            let group = group
                .child(key("one"))
                .child(key("two"))
                .divider()
                .child(key("three"));
            let group = if self.1 { group.ghost() } else { group };
            let group = group.on_click(move |pressed, _, _| log.borrow_mut().push(pressed.clone()));
            div().flex().items_start().child(group)
        }
    }

    #[gpui::test]
    fn a_divider_parts_buttons_and_is_none_of_them(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        for axis in [Axis::Horizontal, Axis::Vertical] {
            for (ghost, gap) in [(false, 6.), (true, 9.)] {
                let log = Rc::default();
                let heard = Rc::clone(&log);
                let (_, window) = cx.add_window_view(move |_, _| Parted(axis, ghost, heard));
                window.run_until_parked();
                let mut at = |name| window.debug_bounds(name).expect("it is drawn");
                let (one, two, three) = (at("one"), at("two"), at("three"));
                assert_eq!(
                    one.origin,
                    at("group").origin,
                    "nothing stands before the first"
                );
                let (near, far) = match axis {
                    Axis::Horizontal => (two.left() - one.right(), three.left() - two.right()),
                    Axis::Vertical => (two.top() - one.bottom(), three.top() - two.bottom()),
                };
                assert_eq!((near, far), (px(-1.), px(gap)), "{axis:?}, ghost: {ghost}");
                window.simulate_click(three.center(), Modifiers::none());
                assert_eq!(*log.borrow(), [vec![2]], "a divider is not counted");
            }
        }
    }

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
