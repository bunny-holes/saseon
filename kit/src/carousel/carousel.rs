// SPDX-FileCopyrightText: 2024-2026 Longbridge <https://longbridge.com>
// SPDX-FileCopyrightText: 2026 Saseon Devs
// SPDX-License-Identifier: Apache-2.0
//
// Taken from longbridge/gpui-kit v1.0.0 (9c586e3a), crates/component/src/carousel/carousel.rs.
// Changed by saseon: the controls (`CarouselPrevious`, `CarouselNext`, `CarouselPagination`,
// `CarouselPaginationItem`) are drawn in saseon on its own button, so they are not here; the root draws the focus ring the
// design layer hands it (`Carousel::focus_ring_element`) in place of Kit's theme's; the snap spring is Kit's
// `spring_move` as a value (`CarouselContent::snap_spring`) in place of the theme's motion token; the labels are Kit's
// English words in place of its locale table; a borrow Clippy finds needless is gone. The tests, which draw Kit's button
// and theme, are saseon's own (`src/carousel.rs`).

use std::{panic::Location, rc::Rc, sync::Arc, time::Duration};

use gpui::{
    AnyElement, App, Axis, Bounds, ClickEvent, Element, ElementId, Entity, FocusHandle, Focusable,
    GlobalElementId, InspectorElementId, InteractiveElement as _, IntoElement, LayoutId,
    MouseButton, ParentElement, Pixels, Point, RenderOnce, Role, SharedString,
    StatefulInteractiveElement as _, StyleRefinement, Styled, Subscription, Window, div,
    prelude::FluentBuilder as _, px,
};
use gpui_base::{
    A11yDisabledExt as _, AxisExt as _, ElementExt as _, Spring, StyledExt as _,
    actions::{SelectDown, SelectFirst, SelectLast, SelectLeft, SelectRight, SelectUp},
    spring,
};

use super::{CONTEXT, scroll_mask::CarouselScrollMask, state::CarouselState};

/// Draws the focus ring around the content frame: the design layer's, as the ring is a look.
type RingBuilder = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

/// GPUI Kit's `spring_move`, the spring a carousel snaps to its slide with.
const SPRING_MOVE: Spring = Spring::new(Duration::from_millis(280))
    .with_damping(0.85)
    .with_epsilon(0.1);

/// A composable carousel root.
///
/// Add one [`CarouselContent`] and any optional controls as children. Every
/// part must share the same [`CarouselState`].
#[derive(IntoElement)]
pub struct Carousel {
    id: ElementId,
    state: Entity<CarouselState>,
    style: StyleRefinement,
    accessibility_label: SharedString,
    focus_ring_enabled: bool,
    ring: Option<RingBuilder>,
    children: Vec<AnyElement>,
}

struct CarouselStateObserver {
    _subscription: Subscription,
}

/// Restores the focus ring once the carousel loses focus, so the next
/// keyboard focus draws it again.
struct CarouselFocusOut {
    _subscription: Subscription,
}

impl Carousel {
    /// Creates a Carousel bound to `state`.
    pub fn new(id: impl Into<ElementId>, state: &Entity<CarouselState>) -> Self {
        Self {
            id: id.into(),
            state: state.clone(),
            style: StyleRefinement::default(),
            accessibility_label: "Carousel".into(),
            focus_ring_enabled: true,
            ring: None,
            children: Vec::new(),
        }
    }

    /// Sets what is drawn over the content frame while the keyboard has the carousel's focus: the design layer's
    /// ring, filling the frame. Without it nothing is drawn.
    pub fn focus_ring_element(
        mut self,
        ring: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        self.ring = Some(Rc::new(ring));
        self
    }

    /// Sets the name announced for the carousel region.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = label.into();
        self
    }
}

impl ParentElement for Carousel {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for Carousel {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl gpui_base::FocusableExt for Carousel {
    fn focus_ring(mut self, enabled: bool) -> Self {
        self.focus_ring_enabled = enabled;
        self
    }

    fn is_focus_ring_enabled(&self) -> bool {
        self.focus_ring_enabled
    }
}

impl RenderOnce for Carousel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let observed_state = self.state.clone();
        let _observer = window.use_keyed_state(
            ("carousel-state-observer", self.state.entity_id()),
            cx,
            move |_, cx| CarouselStateObserver {
                _subscription: cx.observe(&observed_state, |_, _, cx| cx.notify()),
            },
        );
        let snapshot = self.state.read(cx);
        let axis = snapshot.axis();
        let frame_size = snapshot.frame_size();
        let focus_handle = snapshot.focus_handle(cx);
        let ring_suppressed = snapshot.is_focus_ring_suppressed();
        let _focus_out =
            window.use_keyed_state(("carousel-focus-out", self.state.entity_id()), cx, {
                let state = self.state.clone();
                let focus_handle = focus_handle.clone();
                move |window, cx| CarouselFocusOut {
                    _subscription: window.on_focus_out(&focus_handle, cx, move |_, _, cx| {
                        state.update(cx, |state, _| state.suppress_focus_ring(false));
                    }),
                }
            });
        let is_focused = focus_handle.is_focused(window);
        let focus_visible = is_focused && !ring_suppressed && self.focus_ring_enabled;
        let previous_state = self.state.clone();
        let next_state = self.state.clone();
        let first_state = self.state.clone();
        let last_state = self.state.clone();

        div()
            .id(self.id)
            .relative()
            .flex()
            .flex_col()
            .gap_4()
            .role(Role::Region)
            .aria_label(self.accessibility_label)
            .key_context(CONTEXT)
            .on_mouse_down(MouseButton::Left, {
                let state = self.state.clone();
                move |_, window, cx| {
                    // Runs before GPUI moves focus here. A child such as
                    // Button that keeps focus has already prevented the default.
                    if !is_focused && !window.default_prevented() {
                        state.update(cx, |state, _| state.suppress_focus_ring(true));
                    }
                }
            })
            .on_action(
                window.listener_for(&previous_state, move |state, _: &SelectLeft, _, cx| {
                    let handled = axis.is_horizontal() && state.select_previous(cx);
                    if !handled {
                        cx.propagate();
                    }
                }),
            )
            .on_action(
                window.listener_for(&next_state, move |state, _: &SelectRight, _, cx| {
                    let handled = axis.is_horizontal() && state.select_next(cx);
                    if !handled {
                        cx.propagate();
                    }
                }),
            )
            .on_action(
                window.listener_for(&previous_state, move |state, _: &SelectUp, _, cx| {
                    let handled = axis.is_vertical() && state.select_previous(cx);
                    if !handled {
                        cx.propagate();
                    }
                }),
            )
            .on_action(
                window.listener_for(&next_state, move |state, _: &SelectDown, _, cx| {
                    let handled = axis.is_vertical() && state.select_next(cx);
                    if !handled {
                        cx.propagate();
                    }
                }),
            )
            .on_action(
                window.listener_for(&first_state, |state, _: &SelectFirst, _, cx| {
                    if !state.select_first(cx) {
                        cx.propagate();
                    }
                }),
            )
            .on_action(
                window.listener_for(&last_state, |state, _: &SelectLast, _, cx| {
                    if !state.select_last(cx) {
                        cx.propagate();
                    }
                }),
            )
            .children(self.children)
            .when_some(self.ring.filter(|_| focus_visible), |this, ring| {
                this.when_some(frame_size, |this, size| {
                    this.child(
                        div()
                            .absolute()
                            .top_0()
                            .left_0()
                            .w(size.width)
                            .h(size.height)
                            .child(ring(window, cx)),
                    )
                })
            })
            .refine_style(&self.style)
            .track_control_focus(&focus_handle.tab_stop(true))
    }
}

#[derive(Default, PartialEq)]
struct CarouselGeometry {
    viewport: Bounds<Pixels>,
    frame: Bounds<Pixels>,
    items: Vec<Bounds<Pixels>>,
    has_runway: bool,
    revision: usize,
}

impl CarouselGeometry {
    /// Reads the layout relative to the content `frame` origin.
    ///
    /// Window-space bounds move whenever an ancestor scrolls or shifts the
    /// carousel, while every snap and loop calculation uses only differences
    /// and sizes. Storing frame-relative bounds keeps those moves from being
    /// treated as layout changes.
    fn read(
        state: &CarouselState,
        frame: Bounds<Pixels>,
        has_runway: bool,
        rendered_item_count: usize,
    ) -> Self {
        let handle = state.scroll_handle();
        let item_offset = usize::from(has_runway);
        let origin = frame.origin;
        let relative = |bounds: Bounds<Pixels>| Bounds::new(bounds.origin - origin, bounds.size);
        Self {
            viewport: relative(handle.bounds()),
            frame: Bounds::new(Point::default(), frame.size),
            items: (0..state.item_count().min(rendered_item_count))
                .filter_map(|ix| handle.bounds_for_item(ix + item_offset).map(relative))
                .collect(),
            has_runway,
            revision: 0,
        }
    }

    /// Compares layouts with a sub-pixel tolerance so float noise from the
    /// frame-relative subtraction does not register as a layout change.
    fn same_layout(&self, other: &Self) -> bool {
        self.has_runway == other.has_runway
            && same_bounds(self.viewport, other.viewport)
            && same_bounds(self.frame, other.frame)
            && self.items.len() == other.items.len()
            && self
                .items
                .iter()
                .zip(&other.items)
                .all(|(left, right)| same_bounds(*left, *right))
    }
}

fn same_bounds(left: Bounds<Pixels>, right: Bounds<Pixels>) -> bool {
    const TOLERANCE: Pixels = px(0.01);
    (left.origin.x - right.origin.x).abs() <= TOLERANCE
        && (left.origin.y - right.origin.y).abs() <= TOLERANCE
        && (left.size.width - right.size.width).abs() <= TOLERANCE
        && (left.size.height - right.size.height).abs() <= TOLERANCE
}

/// The clipped viewport and snap track for Carousel items.
#[derive(IntoElement)]
pub struct CarouselContent {
    state: Entity<CarouselState>,
    style: StyleRefinement,
    track_style: StyleRefinement,
    snap_spring: Spring,
    children: Vec<AnyElement>,
}

impl CarouselContent {
    /// Creates content bound to `state`.
    pub fn new(state: &Entity<CarouselState>) -> Self {
        Self {
            state: state.clone(),
            style: StyleRefinement::default(),
            track_style: StyleRefinement::default(),
            snap_spring: SPRING_MOVE,
            children: Vec::new(),
        }
    }

    /// Sets the spring the track snaps to a slide with: GPUI Kit's `spring_move` unless set.
    pub fn snap_spring(mut self, spring: Spring) -> Self {
        self.snap_spring = spring;
        self
    }

    /// Sets style overrides for the inner flex track.
    ///
    /// Use this for paired Carousel spacing such as a negative leading margin.
    /// The [`Styled`] implementation applies to the clipped viewport itself.
    pub fn track_style(mut self, style: StyleRefinement) -> Self {
        self.track_style = style;
        self
    }
}

impl ParentElement for CarouselContent {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for CarouselContent {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// A layout-transparent proxy that paints one real item in the closest loop
/// cycle. The child keeps its original layout id, so ScrollHandle geometry
/// continues to address logical items without cloning their elements.
struct CarouselLoopItem {
    child: AnyElement,
    index: usize,
    state: Entity<CarouselState>,
}

impl Element for CarouselLoopItem {
    type RequestLayoutState = ();
    type PrepaintState = Point<Pixels>;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        (self.child.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let offset = self.state.read(cx).loop_item_offset(self.index);
        window.with_element_offset(offset, |window| {
            self.child.prepaint(window, cx);
        });
        offset
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        _: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.paint(window, cx);
    }
}

impl RenderOnce for CarouselContent {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let entity_id = self.state.entity_id();
        let snapshot = self.state.read(cx);
        let axis = snapshot.axis();
        let selected_ix = snapshot.selected_index();
        let item_count = snapshot.item_count();
        let handle = snapshot.scroll_handle().clone();
        let interacting = snapshot.is_interacting();
        let motion_revision = snapshot.motion_revision();
        let loop_runway = snapshot.loop_runway();
        let loop_layout_transitioning = snapshot.is_loop_layout_transitioning();
        let state_snap_target = selected_ix.and_then(|ix| snapshot.motion_target_for(ix));

        let geometry = window.use_keyed_state(
            ElementId::NamedChild(
                Arc::new(("carousel-geometry", entity_id).into()),
                "content".into(),
            ),
            cx,
            |_, _| CarouselGeometry::default(),
        );
        let geometry_revision = geometry.read(cx).revision;

        let current = axis_value(handle.offset(), axis);
        let target = if loop_layout_transitioning {
            current
        } else {
            state_snap_target
                .map(|target| axis_value(target, axis))
                .or_else(|| {
                    selected_ix.and_then(|ix| {
                        snap_offset(&handle, axis, ix + usize::from(loop_runway.is_some()))
                    })
                })
                .unwrap_or(current)
        };
        let target = if interacting { current } else { target };
        let snap_spring = self.snap_spring.with_epsilon(0.5);
        let animated = spring(
            (
                ("carousel-content", entity_id),
                SharedString::from(format!("offset-{motion_revision}-{geometry_revision}")),
            ),
            target.as_f32(),
            snap_spring.with_travel(!interacting),
            window,
            cx,
        );
        let mut offset = handle.offset();
        set_axis_value(&mut offset, axis, px(animated));
        set_axis_value(
            &mut offset,
            if axis.is_horizontal() {
                Axis::Vertical
            } else {
                Axis::Horizontal
            },
            Pixels::ZERO,
        );
        handle.set_offset(offset);
        if !interacting {
            let rendered = offset;
            if let Some(rebased) = self
                .state
                .update(cx, |state, cx| state.settle_loop_motion(rendered, cx))
            {
                offset = rebased;
                handle.set_offset(offset);
            }
        }

        let geometry_state = self.state.clone();
        let viewport_id: ElementId = ("carousel-content", entity_id).into();

        let rendered_item_count = self.children.len();
        let loop_state = self.state.clone();
        let children = self
            .children
            .into_iter()
            .enumerate()
            .map(move |(index, child)| CarouselLoopItem {
                child,
                index,
                state: loop_state.clone(),
            });
        let runway_spacer = |runway: Pixels| {
            div()
                .flex_none()
                .when(axis.is_horizontal(), |this| this.w(runway))
                .when(axis.is_vertical(), |this| this.h(runway))
        };
        let has_runway = loop_runway.is_some();

        div()
            .relative()
            .w_full()
            .flex()
            .when(axis.is_horizontal(), |this| this.flex_row())
            .when(axis.is_vertical(), |this| this.flex_col())
            .refine_style(&self.style)
            .overflow_hidden()
            .child(
                // As a flex child the track grows by its negative leading
                // margin, so the padded items fill the frame on both edges.
                div()
                    .id(viewport_id.clone())
                    .flex_1()
                    .flex()
                    .when(axis.is_horizontal(), |this| {
                        this.flex_row().min_w_0().ml_neg_4()
                    })
                    .when(axis.is_vertical(), |this| {
                        this.flex_col().min_h_0().mt_neg_4()
                    })
                    .track_scroll(&handle)
                    .when_some(loop_runway, |this, runway| {
                        this.child(runway_spacer(runway))
                    })
                    .children(children)
                    .when_some(loop_runway, |this, runway| {
                        this.child(runway_spacer(runway))
                    })
                    .refine_style(&self.track_style),
            )
            .child(CarouselScrollMask::new(axis, &self.state).id(viewport_id))
            .on_prepaint(move |frame, _, cx| {
                let next = CarouselGeometry::read(
                    geometry_state.read(cx),
                    frame,
                    has_runway,
                    rendered_item_count,
                );
                if !geometry.read(cx).same_layout(&next) {
                    geometry_state.update(cx, |state, _| {
                        state.set_geometry_with_runway(
                            next.viewport,
                            next.frame,
                            next.items.clone(),
                            next.has_runway,
                        );
                    });
                    geometry.update(cx, |current, cx| {
                        current.viewport = next.viewport;
                        current.frame = next.frame;
                        current.items = next.items;
                        current.has_runway = next.has_runway;
                        current.revision = current.revision.wrapping_add(1);
                        cx.notify();
                    });
                }
            })
            .when(item_count == 0, |this| this.invisible())
    }
}

/// One logical slide in a [`CarouselContent`].
#[derive(IntoElement)]
pub struct CarouselItem {
    id: ElementId,
    index: usize,
    state: Entity<CarouselState>,
    style: StyleRefinement,
    accessibility_label: Option<SharedString>,
    children: Vec<AnyElement>,
}

impl CarouselItem {
    /// Creates the item at the zero-based `index` used by `state`.
    pub fn new(id: impl Into<ElementId>, index: usize, state: &Entity<CarouselState>) -> Self {
        Self {
            id: id.into(),
            index,
            state: state.clone(),
            style: StyleRefinement::default(),
            accessibility_label: None,
            children: Vec::new(),
        }
    }

    /// Replaces the generated "Slide N of M" accessibility label.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }
}

impl ParentElement for CarouselItem {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for CarouselItem {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for CarouselItem {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = self.state.read(cx);
        let axis = state.axis();
        let count = state.item_count();
        let label = self.accessibility_label.unwrap_or_else(|| {
            format!("Slide {} of {}", self.index.saturating_add(1), count).into()
        });

        div()
            .id(self.id)
            .role(Role::Group)
            .aria_label(label)
            .aria_position_in_set(self.index.saturating_add(1))
            .aria_size_of_set(count)
            .min_w_0()
            .min_h_0()
            .flex_none()
            .when(axis.is_horizontal(), |this| this.w_full().pl_4())
            .when(axis.is_vertical(), |this| this.h_full().pt_4())
            .children(self.children)
            .refine_style(&self.style)
    }
}

/// Moves keyboard focus to the carousel after a pointer click on one of its
/// controls, so the arrow keys keep working without drawing the ring. A
/// keyboard activation leaves focus on the control.
pub fn focus_after_pointer_click(
    state: &Entity<CarouselState>,
    focus_handle: &FocusHandle,
    event: &ClickEvent,
    window: &mut Window,
    cx: &mut App,
) {
    if event.is_keyboard() || focus_handle.contains_focused(window, cx) {
        return;
    }
    state.update(cx, |state, _| state.suppress_focus_ring(true));
    window.focus(focus_handle, cx);
}

fn axis_value(point: Point<Pixels>, axis: Axis) -> Pixels {
    if axis.is_horizontal() {
        point.x
    } else {
        point.y
    }
}

fn set_axis_value(point: &mut Point<Pixels>, axis: Axis, value: Pixels) {
    if axis.is_horizontal() {
        point.x = value;
    } else {
        point.y = value;
    }
}

fn snap_offset(handle: &gpui::ScrollHandle, axis: Axis, index: usize) -> Option<Pixels> {
    let viewport = handle.bounds();
    let item = handle.bounds_for_item(index)?;
    let target = if axis.is_horizontal() {
        viewport.left() - item.left()
    } else {
        viewport.top() - item.top()
    };
    let max = axis_value(handle.max_offset(), axis).max(Pixels::ZERO);
    Some(target.clamp(-max, Pixels::ZERO))
}
