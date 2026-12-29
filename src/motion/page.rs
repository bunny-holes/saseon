//! A page change travels along its navigation axis. Only the current page
//! participates in focus, input and accessibility while the carriage moves.

use gpui::{
    AnyElement, App, Axis, ElementId, InteractiveElement as _, IntoElement, ParentElement as _,
    RenderOnce, Styled as _, Window, div, prelude::FluentBuilder as _, px,
};
use gpui_base::motion::{Transition, transition};

use super::{Pace, standard};
use crate::draw::{Cut, hatch};
use crate::theme::ActiveTheme as _;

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
        }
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
        let target = self.index as f32;
        let position = transition(
            (self.id.clone(), "travel"),
            target,
            Transition::new(Pace::Slide.duration()).ease(standard),
            window,
            cx,
        );
        let offset = px((target - position).clamp(-1., 1.) * 112.);
        let theme = *cx.theme();
        let horizontal = self.axis == Axis::Horizontal;
        let entering = offset > px(0.);
        let selector = format!("{}-page", self.id);
        div()
            .id(self.id)
            .w_full()
            .when(!self.fit, gpui::Styled::h_full)
            .relative()
            .overflow_hidden()
            .when(offset != px(0.), |stage| {
                stage.child(
                    div()
                        .absolute()
                        .map(|strip| {
                            if horizontal {
                                strip
                                    .top_0()
                                    .h_full()
                                    .w(offset.abs())
                                    .map(|s| if entering { s.left_0() } else { s.right_0() })
                            } else {
                                strip
                                    .left_0()
                                    .w_full()
                                    .h(offset.abs())
                                    .map(|s| if entering { s.top_0() } else { s.bottom_0() })
                            }
                        })
                        .child(hatch(Cut::default(), theme.faint(), theme.panel())),
                )
            })
            .child(
                div()
                    .debug_selector(move || selector)
                    .w_full()
                    .map(|page| {
                        if self.fit {
                            page.relative()
                        } else {
                            page.absolute().h_full()
                        }
                    })
                    .map(|page| {
                        if horizontal {
                            page.top_0().left(offset)
                        } else {
                            page.left_0().top(offset)
                        }
                    })
                    .child(self.body)
                    .when(offset != px(0.), |page| {
                        page.child(div().absolute().bg(theme.signal()).map(|line| {
                            if horizontal {
                                line.top_0()
                                    .h_full()
                                    .w(px(2.))
                                    .map(|s| if entering { s.left_0() } else { s.right_0() })
                            } else {
                                line.left_0()
                                    .w_full()
                                    .h(px(2.))
                                    .map(|s| if entering { s.top_0() } else { s.bottom_0() })
                            }
                        }))
                    }),
            )
    }
}
