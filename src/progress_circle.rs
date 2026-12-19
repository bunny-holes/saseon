//! How far along something is, as a ring that fills.

use std::time::Duration;

use gpui::{
    Animation, AnimationExt as _, App, ElementId, Hsla, InteractiveElement as _, IntoElement,
    ParentElement as _, PathBuilder, Pixels, Point, RenderOnce, SharedString, Styled as _, Window,
    canvas, point, prelude::FluentBuilder as _, px,
};
use gpui_base as base;

use crate::draw::circle;
use crate::styled::StyledExt as _;
use crate::theme::{ActiveTheme as _, Tone};
use crate::{Sizable, component::Size};

/// How long the ring of a progress that cannot say how far it is takes to go round once.
const TURN: Duration = Duration::from_millis(1000);

/// GPUI Kit's `ProgressCircle` in saseon's lines, on the behaviour layer's progress: a ring in the hair, filled
/// clockwise from the top by [`Self::value`] (0 to 100) in its tone, the accent unless told. While [`Self::loading`] it
/// cannot say how far it is: a quarter of the ring goes round, standing at the top under reduced motion. Assistive technology reads it
/// as a progress indicator named by [`Self::accessibility_label`], with its value or [`Self::value_text`]. Sizable:
/// 16, 20, 24 (the default) and 32px.
///
/// ```
/// use gpui::IntoElement;
/// use saseon::progress_circle::ProgressCircle;
///
/// # fn view() -> impl IntoElement {
/// ProgressCircle::new("upload").value(40.).accessibility_label("Upload")
/// # }
/// ```
#[derive(IntoElement)]
pub struct ProgressCircle {
    id: ElementId,
    value: f32,
    loading: bool,
    tone: Tone,
    name: SharedString,
    value_text: Option<SharedString>,
    size: Size,
    style: gpui::StyleRefinement,
    children: Vec<gpui::AnyElement>,
}

impl ProgressCircle {
    /// An empty ring with a stable id.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            value: 0.,
            loading: false,
            tone: Tone::Accent,
            name: SharedString::default(),
            value_text: None,
            size: Size::Medium,
            style: gpui::StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Whether it cannot say how far it is.
    #[must_use]
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// The tone the ring fills in, the accent unless told: GPUI Kit's `color`, which saseon takes from the theme.
    #[must_use]
    pub fn color(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    /// How far along it is, from 0 to 100.
    #[must_use]
    pub fn value(mut self, value: f32) -> Self {
        self.value = value.clamp(0., 100.);
        self
    }

    /// What assistive technology names it: what is under way.
    #[must_use]
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.name = label.into();
        self
    }

    /// What assistive technology reads as its value instead of the number, such as "3 of 8 files".
    #[must_use]
    pub fn value_text(mut self, text: impl Into<SharedString>) -> Self {
        self.value_text = Some(text.into());
        self
    }
}

impl Sizable for ProgressCircle {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = size.into();
        self
    }
}

/// The arc of a circle of `radius` round `center` from the top, `from` to `to` of the way round clockwise.
fn arc(center: Point<Pixels>, radius: f32, from: f32, to: f32, line: f32) -> Option<gpui::Path> {
    let at = |turn: f32| {
        let angle = turn * std::f32::consts::TAU;
        point(
            center.x + px(radius * angle.sin()),
            center.y - px(radius * angle.cos()),
        )
    };
    let mut builder = PathBuilder::stroke(px(line));
    builder.move_to(at(from));
    builder.arc_to(
        point(px(radius), px(radius)),
        px(0.),
        to - from > 0.5,
        true,
        at(to),
    );
    builder.build().ok()
}

/// The ring, `side` square: the hair all round, and `filled` of it drawn from `start` of the way round in `fill`.
#[derive(IntoElement, Clone, Copy)]
struct Ring {
    side: f32,
    line: f32,
    start: f32,
    filled: f32,
    hair: Hsla,
    fill: Hsla,
}

impl RenderOnce for Ring {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            side,
            line,
            start,
            filled,
            hair,
            fill,
        } = self;
        canvas(
            |_, _, _| (),
            move |bounds, (), window, _| {
                let center = bounds.center();
                let radius = (side - line) / 2.;
                if let Some(path) = circle(center, radius, PathBuilder::stroke(px(line))) {
                    window.paint_path(path, hair);
                }
                let filled = filled.clamp(0., 1.);
                if filled >= 1. {
                    if let Some(path) = circle(center, radius, PathBuilder::stroke(px(line))) {
                        window.paint_path(path, fill);
                    }
                } else if filled > 0.
                    && let Some(path) = arc(center, radius, start, start + filled, line)
                {
                    window.paint_path(path, fill);
                }
            },
        )
        .size(px(side))
        .flex_none()
    }
}
/// As GPUI Kit's, what the app styles is laid over how it is drawn.
impl gpui::Styled for ProgressCircle {
    fn style(&mut self) -> &mut gpui::StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for ProgressCircle {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let (side, line) = match self.size {
            Size::XSmall => (16., 2.),
            Size::Small => (20., 2.),
            Size::Large => (32., 3.),
            Size::Medium => (24., 2.5),
            // Three quarters of a size given in pixels, as GPUI Kit's.
            Size::Size(side) => (f32::from(side) * 0.75, 2.5),
        };
        let ring = Ring {
            side,
            line,
            start: 0.,
            filled: if self.loading {
                0.25
            } else {
                self.value / 100.
            },
            hair: theme.hair(),
            fill: theme.tone(self.tone),
        };
        // GPUI draws a repeating animation at its start under reduced motion, which is the quarter at the top.
        let drawn = if self.loading && !cx.reduce_motion() {
            ring.with_animation(
                "progress-circle-turn",
                Animation::new(TURN).repeat(),
                |ring, delta| Ring {
                    start: delta,
                    ..ring
                },
            )
            .into_any_element()
        } else {
            ring.into_any_element()
        };
        let selector = self.id.clone();
        base::Progress::new(self.id)
            .accessibility_label(self.name)
            .value(self.value)
            .indeterminate(self.loading)
            .debug_selector(move || selector.to_string())
            .when_some(
                self.value_text,
                gpui::StatefulInteractiveElement::aria_value,
            )
            .flex_none()
            .size(px(side))
            .refine_style(&self.style)
            .relative()
            .child(drawn)
            .when(!self.children.is_empty(), |circle| {
                circle.child(
                    gpui::div()
                        .absolute()
                        .inset_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .children(self.children),
                )
            })
    }
}

/// What it holds is drawn at its centre, over the ring, as GPUI Kit's: a percentage, an icon.
impl gpui::ParentElement for ProgressCircle {
    fn extend(&mut self, elements: impl IntoIterator<Item = gpui::AnyElement>) {
        self.children.extend(elements);
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Context, Render, div};

    use super::*;

    #[test]
    fn an_arc_starts_at_the_top() {
        let path = arc(point(px(10.), px(10.)), 8., 0., 0.25, 2.);
        assert!(path.is_some());
    }

    struct Probe;

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .p(px(8.))
                .bg(cx.theme().panel())
                .child(
                    ProgressCircle::new("none")
                        .accessibility_label("Queued")
                        .with_size(Size::XSmall),
                )
                .child(
                    ProgressCircle::new("third")
                        .value(33.)
                        .accessibility_label("Upload")
                        .with_size(Size::Small),
                )
                .child(
                    ProgressCircle::new("most")
                        .value(75.)
                        .color(Tone::Success)
                        .accessibility_label("Sync")
                        .value_text("3 of 4 files"),
                )
                .child(
                    ProgressCircle::new("done")
                        .value(100.)
                        .accessibility_label("Backup")
                        .with_size(Size::Large),
                )
        }
    }

    crate::test::states!(|_, _| Probe, (160., 48.), ["none", "third", "most", "done"]);
}
