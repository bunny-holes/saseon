//! A row of slides shown one at a time, as GPUI Kit's `carousel`: the frame, its clipped track and its slides move as
//! Kit's do (`saseon_kit::carousel`), and saseon draws the ring and the controls around them.
//!
//! Every part shares one [`CarouselState`]: a [`Carousel`] holds one [`CarouselContent`] of [`CarouselItem`]s and any
//! of [`CarouselPrevious`], [`CarouselNext`] and a [`CarouselPagination`] of [`CarouselPaginationItem`]s. The arrow
//! keys of its axis, Home and End move it while it has the focus; a drag, the wheel or a trackpad swipes it.

use std::sync::Arc;

use gpui::{
    AnyElement, App, Axis, ElementId, Entity, Focusable as _, InteractiveElement as _, IntoElement,
    ParentElement, RenderOnce, Role, SharedString, StatefulInteractiveElement as _,
    StyleRefinement, Styled, Window, div, prelude::FluentBuilder as _,
};
use gpui_base::{AxisExt as _, StyledExt as _};
use saseon_kit::carousel as kit;

pub use saseon_kit::carousel::{CarouselContent, CarouselEvent, CarouselItem, CarouselState};

use crate::button::{Button, ButtonVariants as _};
use crate::draw::{Cut, focus_ring};
use crate::icon::IconName;
use crate::styled::FocusableExt;
use crate::theme::ActiveTheme as _;
use crate::theme::unit;
use crate::{Disableable as _, Selectable as _, Sizable, component::Size};

pub(crate) fn init(cx: &mut App) {
    kit::init(cx);
}

/// A carousel's frame, bound to its [`CarouselState`]: the region assistive technology names, the focus the keys move
/// it by, and saseon's ring around the slides while the keyboard holds that focus.
#[derive(IntoElement)]
pub struct Carousel {
    inner: kit::Carousel,
}

impl Carousel {
    /// Creates a carousel bound to `state`.
    pub fn new(id: impl Into<ElementId>, state: &Entity<CarouselState>) -> Self {
        Self {
            inner: kit::Carousel::new(id, state).focus_ring_element(|_, cx| {
                div()
                    .relative()
                    .size_full()
                    .child(focus_ring(Cut::default(), cx.theme().ring()))
                    .into_any_element()
            }),
        }
    }

    /// Sets the name announced for the carousel region: "Carousel" unless set.
    #[must_use]
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.inner = self.inner.accessibility_label(label);
        self
    }
}

impl ParentElement for Carousel {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.inner.extend(elements);
    }
}

impl Styled for Carousel {
    fn style(&mut self) -> &mut StyleRefinement {
        self.inner.style()
    }
}

impl FocusableExt for Carousel {
    fn focus_ring(mut self, enabled: bool) -> Self {
        self.inner = self.inner.focus_ring(enabled);
        self
    }

    fn is_focus_ring_enabled(&self) -> bool {
        self.inner.is_focus_ring_enabled()
    }
}

impl RenderOnce for Carousel {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        self.inner
    }
}

/// The control that goes back one slide, outside the frame before it: left of a row, above a column.
#[derive(IntoElement)]
pub struct CarouselPrevious {
    control: Control,
}

/// The control that goes on one slide, outside the frame after it: right of a row, below a column.
#[derive(IntoElement)]
pub struct CarouselNext {
    control: Control,
}

impl CarouselPrevious {
    /// Creates the control, bound to `state`.
    pub fn new(state: &Entity<CarouselState>) -> Self {
        Self {
            control: Control::new(state, false),
        }
    }

    /// Replaces its accessible name and tip: "Previous slide" unless set.
    #[must_use]
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.control.label = Some(label.into());
        self
    }
}

impl Sizable for CarouselPrevious {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.control.size = size.into();
        self
    }
}

impl Styled for CarouselPrevious {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.control.style
    }
}

/// What it holds is drawn in place of its chevron.
impl ParentElement for CarouselPrevious {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.control.children.extend(elements);
    }
}

impl RenderOnce for CarouselPrevious {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        self.control.render(cx)
    }
}

impl CarouselNext {
    /// Creates the control, bound to `state`.
    pub fn new(state: &Entity<CarouselState>) -> Self {
        Self {
            control: Control::new(state, true),
        }
    }

    /// Replaces its accessible name and tip: "Next slide" unless set.
    #[must_use]
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.control.label = Some(label.into());
        self
    }
}

impl Sizable for CarouselNext {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.control.size = size.into();
        self
    }
}

impl Styled for CarouselNext {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.control.style
    }
}

/// What it holds is drawn in place of its chevron.
impl ParentElement for CarouselNext {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.control.children.extend(elements);
    }
}

impl RenderOnce for CarouselNext {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        self.control.render(cx)
    }
}

/// What the previous and the next control share.
struct Control {
    state: Entity<CarouselState>,
    next: bool,
    size: Size,
    style: StyleRefinement,
    label: Option<SharedString>,
    children: Vec<AnyElement>,
}

impl Control {
    fn new(state: &Entity<CarouselState>, next: bool) -> Self {
        Self {
            state: state.clone(),
            next,
            size: Size::Medium,
            style: StyleRefinement::default(),
            label: None,
            children: Vec::new(),
        }
    }

    fn render(self, cx: &App) -> impl IntoElement {
        let Self {
            state,
            next,
            size,
            style,
            label,
            children,
        } = self;
        let snapshot = state.read(cx);
        let axis = snapshot.axis();
        let frame = snapshot.frame_size();
        let focus = snapshot.focus_handle(cx);
        let disabled = if next {
            !snapshot.has_next()
        } else {
            !snapshot.has_previous()
        };
        let (name, words, icon) = match (axis, next) {
            (Axis::Horizontal, false) => ("previous", "Previous slide", IconName::ChevronLeft),
            (Axis::Horizontal, true) => ("next", "Next slide", IconName::ChevronRight),
            (Axis::Vertical, false) => ("previous", "Previous slide", IconName::ChevronUp),
            (Axis::Vertical, true) => ("next", "Next slide", IconName::ChevronDown),
        };
        let label = label.unwrap_or_else(|| words.into());
        let id = ElementId::NamedChild(
            Arc::new(("carousel-control", state.entity_id()).into()),
            name.into(),
        );
        let button = if children.is_empty() {
            Button::icon_only(id, icon, label)
        } else {
            Button::new(id)
                .label(label.clone())
                .tooltip(label)
                .children(children)
        }
        .with_size(size)
        .disabled(disabled)
        .when(!disabled, |button| {
            button.on_click(move |event, window, cx| {
                state.update(cx, |state, cx| {
                    if next {
                        state.select_next(cx);
                    } else {
                        state.select_previous(cx);
                    }
                });
                kit::focus_after_pointer_click(&state, &focus, event, window, cx);
            })
        });
        // A box the frame's size over it, and in it the button just outside the frame's edge, centred along it.
        div()
            .absolute()
            .top_0()
            .left_0()
            .when_some(frame, |this, frame| this.w(frame.width).h(frame.height))
            .when(frame.is_none(), |this| this.right_0().bottom_0())
            .child(
                div()
                    .absolute()
                    .flex()
                    .items_center()
                    .justify_center()
                    .when(axis.is_horizontal(), |this| this.top_0().bottom_0())
                    .when(axis.is_vertical(), |this| this.left_0().right_0())
                    .when(axis.is_horizontal() && !next, |this| {
                        this.right_full().mr(unit(16.))
                    })
                    .when(axis.is_horizontal() && next, |this| {
                        this.left_full().ml(unit(16.))
                    })
                    .when(axis.is_vertical() && !next, |this| {
                        this.bottom_full().mb(unit(16.))
                    })
                    .when(axis.is_vertical() && next, |this| {
                        this.top_full().mt(unit(16.))
                    })
                    .child(button)
                    .refine_style(&style),
            )
    }
}

/// The row of [`CarouselPaginationItem`]s, one for each slide, named for assistive technology.
#[derive(IntoElement)]
pub struct CarouselPagination {
    id: ElementId,
    style: StyleRefinement,
    label: SharedString,
    children: Vec<AnyElement>,
}

impl CarouselPagination {
    /// Creates an empty row.
    #[track_caller]
    #[must_use]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*std::panic::Location::caller()),
            style: StyleRefinement::default(),
            label: "Carousel pagination".into(),
            children: Vec::new(),
        }
    }

    /// Sets the name announced for the row: "Carousel pagination" unless set.
    #[must_use]
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }
}

impl Default for CarouselPagination {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

impl ParentElement for CarouselPagination {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for CarouselPagination {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for CarouselPagination {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .id(self.id)
            .role(Role::Group)
            .aria_label(self.label)
            .flex()
            .items_center()
            .justify_center()
            .gap(unit(8.))
            .children(self.children)
            .refine_style(&self.style)
    }
}

/// The control that goes to one slide: a small button with its number, the plate while its slide shows.
#[derive(IntoElement)]
pub struct CarouselPaginationItem {
    id: ElementId,
    index: usize,
    state: Entity<CarouselState>,
    size: Size,
    style: StyleRefinement,
    label: Option<SharedString>,
    children: Vec<AnyElement>,
}

impl CarouselPaginationItem {
    /// Creates the control for the slide at the zero-based `index`.
    pub fn new(id: impl Into<ElementId>, index: usize, state: &Entity<CarouselState>) -> Self {
        Self {
            id: id.into(),
            index,
            state: state.clone(),
            size: Size::XSmall,
            style: StyleRefinement::default(),
            label: None,
            children: Vec::new(),
        }
    }

    /// Replaces its accessible name: "Go to slide N" unless set.
    #[must_use]
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
}

impl Sizable for CarouselPaginationItem {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = size.into();
        self
    }
}

/// What it holds is drawn in place of its number.
impl ParentElement for CarouselPaginationItem {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for CarouselPaginationItem {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for CarouselPaginationItem {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let snapshot = self.state.read(cx);
        let selected = snapshot.selected_index() == Some(self.index);
        let disabled = self.index >= snapshot.item_count();
        let focus = snapshot.focus_handle(cx);
        let number = self.index.saturating_add(1);
        let label = self
            .label
            .unwrap_or_else(|| format!("Go to slide {number}").into());
        let state = self.state;
        let index = self.index;
        div()
            .flex_none()
            .child(
                Button::new(self.id)
                    .label(number.to_string())
                    .ghost()
                    .accessibility_label(label)
                    .with_size(self.size)
                    .selected(selected)
                    .disabled(disabled)
                    .children(self.children)
                    .when(!disabled, |button| {
                        button.on_click(move |event, window, cx| {
                            state.update(cx, |state, cx| {
                                state.select_index(index, cx);
                            });
                            kit::focus_after_pointer_click(&state, &focus, event, window, cx);
                        })
                    }),
            )
            .refine_style(&self.style)
    }
}

#[cfg(test)]
mod tests {
    use gpui::{AppContext as _, Context, Render, TestAppContext};
    use saseon_kit::test::TestWindowExt as _;

    use super::*;
    use crate::theme::{Scheme, ThemeMode};
    use gpui::px;

    /// A row of three on its second slide with its controls and numbers, a column of three, and controls of words.
    struct Probe {
        row: Entity<CarouselState>,
        column: Entity<CarouselState>,
        words: Entity<CarouselState>,
        changes: Vec<usize>,
    }

    impl Probe {
        fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
            let row = cx.new(|_| CarouselState::new(3).with_selected_index(1));
            let column = cx.new(|_| CarouselState::new(3).with_axis(Axis::Vertical));
            let words = cx.new(|_| CarouselState::new(2).with_looping(true));
            cx.subscribe(&row, |probe: &mut Self, _, event: &CarouselEvent, _| {
                let CarouselEvent::Change(index) = event;
                probe.changes.push(*index);
            })
            .detach();
            Self {
                row,
                column,
                words,
                changes: Vec::new(),
            }
        }

        fn slides(
            state: &Entity<CarouselState>,
            prefix: &'static str,
            n: usize,
        ) -> CarouselContent {
            (0..n).fold(CarouselContent::new(state), |content, index| {
                content.child(
                    CarouselItem::new((prefix, index), index, state).child(
                        div()
                            .h(px(80.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .border_1()
                            .child(format!("{}", index + 1)),
                    ),
                )
            })
        }
    }

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .flex()
                .flex_col()
                .gap(px(56.))
                .px(px(120.))
                .py(px(56.))
                .bg(cx.theme().ground())
                .text_color(cx.theme().ink())
                .child(
                    div().debug_selector(|| "row".into()).child(
                        Carousel::new("row", &self.row)
                            .w(px(240.))
                            .child(Self::slides(&self.row, "row", 3))
                            .child(CarouselPrevious::new(&self.row).small())
                            .child(CarouselNext::new(&self.row).small())
                            .child(CarouselPagination::new().children((0..3).map(|index| {
                                CarouselPaginationItem::new(("page", index), index, &self.row)
                            }))),
                    ),
                )
                .child(
                    div().debug_selector(|| "column".into()).child(
                        Carousel::new("column", &self.column)
                            .w(px(160.))
                            .child(Self::slides(&self.column, "column", 3).h(px(96.)))
                            .child(CarouselPrevious::new(&self.column).xsmall())
                            .child(CarouselNext::new(&self.column).xsmall()),
                    ),
                )
                .child(
                    div().debug_selector(|| "words".into()).child(
                        Carousel::new("words", &self.words)
                            .accessibility_label("Projects")
                            .w(px(240.))
                            .child(Self::slides(&self.words, "words", 2))
                            .child(
                                CarouselPrevious::new(&self.words)
                                    .accessibility_label("Previous project")
                                    .child("Back"),
                            )
                            .child(
                                CarouselNext::new(&self.words)
                                    .accessibility_label("Next project")
                                    .child("Forward"),
                            ),
                    ),
                )
        }
    }

    crate::test::states!(Probe::new, (560., 640.), ["row", "column", "words"]);

    #[gpui::test]
    fn the_keys_and_the_numbers_move_it(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(crate::Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (probe, mut window) = crate::test::open(cx, Probe::new);
        window.simulate_resize(gpui::size(px(560.), px(640.)));
        window.run_until_parked();
        let focus = probe.read_with(&window, |probe, cx| probe.row.read(cx).focus_handle(cx));
        window.update(|window, cx| window.focus(&focus, cx));
        for key in ["right", "home", "end", "left"] {
            window.update(|window, cx| window.press(key, cx));
        }
        window.run_until_parked();
        let (changes, at) = probe.read_with(&window, |probe, cx| {
            (probe.changes.clone(), probe.row.read(cx).selected_index())
        });
        assert_eq!(changes, [2, 0, 2, 1]);
        assert_eq!(at, Some(1));
    }
}
