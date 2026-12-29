//! Pages sharing one travel distance along the navigation axis.

use gpui::{
    AnyElement, App, Axis, ElementId, InteractiveElement as _, IntoElement, ParentElement as _,
    RenderOnce, Styled as _, Window, div, prelude::FluentBuilder as _, relative,
};
use gpui_base::motion::{MotionStatus, Transition, TransitionState, transition};

use super::{Pace, standard};

/// The endpoints stay fixed on reversal so the two pages retrace their path.
struct Travel {
    current: usize,
    from: usize,
    to: usize,
    progress: TransitionState<f32>,
}

impl Travel {
    fn new(index: usize) -> Self {
        Self {
            current: index,
            from: index,
            to: index,
            progress: TransitionState::default(),
        }
    }

    fn sample(&mut self, index: usize, window: &mut Window, cx: &mut App) -> Option<(usize, f32)> {
        if cx.reduce_motion() || window.is_a11y_active() || window.last_input_was_keyboard() {
            *self = Self::new(index);
            return None;
        }
        let policy = Transition::new(Pace::Slide.duration()).ease(standard);
        if index != self.to && index != self.from {
            self.from = self.current;
            self.to = index;
            self.progress = TransitionState::default();
            self.progress.sample(0., policy.clone(), window, cx);
        }
        self.current = index;
        if self.from == self.to {
            return None;
        }
        let forward = index == self.to;
        let target = if forward { 1. } else { 0. };
        let position = self.progress.sample(target, policy, window, cx);
        if matches!(position.status, MotionStatus::Idle | MotionStatus::Finished) {
            *self = Self::new(index);
            return None;
        }
        let sign = if self.to > self.from { 1. } else { -1. };
        Some((
            if forward { self.from } else { self.to },
            sign * (target - position.value),
        ))
    }
}

/// A clipped page under a stationary navigation bar. Keep the id fixed and
/// change the index with the selected tab. First paint and reduced motion
/// show the page at rest.
#[derive(IntoElement)]
pub struct PageSlide {
    id: ElementId,
    index: usize,
    axis: Axis,
    body: AnyElement,
    fit: bool,
    paired: bool,
    travel: Option<(usize, f32)>,
    outgoing: Option<AnyElement>,
}

impl PageSlide {
    /// The index follows the order of the pages in the navigation bar.
    pub fn new(id: impl Into<ElementId>, index: usize, axis: Axis, body: impl IntoElement) -> Self {
        Self {
            id: id.into(),
            index,
            axis,
            body: body.into_any_element(),
            fit: false,
            paired: false,
            travel: None,
            outgoing: None,
        }
    }

    /// Track the previous page for a full push. Call every frame, then supply
    /// the page requested by [`Self::previous_index`] with [`Self::outgoing`].
    #[must_use]
    pub fn paired(mut self, window: &mut Window, cx: &mut App) -> Self {
        let state = window.use_keyed_state(
            gpui::SharedString::from(format!("{}-travel-state", self.id)),
            cx,
            |_, _| Travel::new(self.index),
        );
        self.paired = true;
        self.travel = state.update(cx, |travel, cx| travel.sample(self.index, window, cx));
        self
    }

    /// The page leaving the viewport, only while both pages are visible.
    pub fn previous_index(&self) -> Option<usize> {
        self.travel.map(|(index, _)| index)
    }

    /// Draw the previous body beside the incoming one until the slide ends.
    #[must_use]
    pub fn outgoing(mut self, body: impl IntoElement) -> Self {
        self.outgoing = Some(body.into_any_element());
        self
    }

    /// In a scrolling column use the incoming content's natural height.
    #[must_use]
    pub fn fit_content(mut self) -> Self {
        self.fit = true;
        self
    }
}

impl RenderOnce for PageSlide {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let offset = if self.paired {
            self.travel
                .filter(|_| self.outgoing.is_some())
                .map_or(0., |(_, offset)| offset)
        } else {
            let target = self.index as f32;
            let position = transition(
                (self.id.clone(), "travel"),
                target,
                Transition::new(Pace::Slide.duration()).ease(standard),
                window,
                cx,
            );
            (target - position).clamp(-1., 1.) * 0.12
        };
        let place = |page: gpui::Div, fraction| {
            if self.axis == Axis::Horizontal {
                page.top_0().left(relative(fraction))
            } else {
                page.left_0().top(relative(fraction))
            }
        };
        let old_index = self.previous_index().unwrap_or(self.index);
        div()
            .id(self.id.clone())
            .w_full()
            .when(!self.fit, gpui::Styled::h_full)
            .relative()
            .overflow_hidden()
            .when_some(self.outgoing.filter(|_| offset != 0.), |stage, old| {
                stage.child(
                    place(div().absolute().size_full(), offset - offset.signum())
                        .debug_selector(|| format!("{}-outgoing", self.id))
                        .id(("page", old_index))
                        .child(old)
                        .child(div().absolute().inset_0().occlude()),
                )
            })
            .child(
                place(
                    div()
                        .debug_selector(|| format!("{}-page", self.id))
                        .w_full()
                        .map(|page| {
                            if self.fit {
                                page.relative()
                            } else {
                                page.absolute().h_full()
                            }
                        }),
                    offset,
                )
                .id(("page", self.index))
                .child(self.body),
            )
    }
}
