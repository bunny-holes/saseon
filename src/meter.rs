//! Where a value stands in its range: a level, a load, a signal.

use gpui::{
    App, Bounds, ElementId, Hsla, InteractiveElement as _, IntoElement, ParentElement as _,
    PathBuilder, Pixels, RenderOnce, Role, SharedString, StatefulInteractiveElement as _,
    Styled as _, Window, canvas, div, point, prelude::FluentBuilder as _, px,
};

use crate::draw::{FAINT_RING, Stroke};
use crate::theme::{ActiveTheme as _, Tone};
use crate::{Sizable, component::Size};

/// A row of strokes at 45 degrees as wide as its parent, lit up to where the value stands in its [`Self::range`]: how
/// much there is of something, such as a battery's charge or a room's loudness. How far a job has come is a
/// [`Progress`](crate::progress::Progress).
///
/// Past its [`Self::limit`] the strokes are thicker, lit or not, so the eye sees where that is before the value gets
/// there; lit, they are in the warning colour too. Assistive technology reads it as a meter with its value and its range,
/// or the words of [`Self::value_text`], where a value past its limit says so.
///
/// It is [`Sizable`]: 6, 10, 16 (the default) and 24px high.
///
/// ```
/// use saseon::IntoElement;
/// use saseon::meter::Meter;
///
/// # fn view() -> impl IntoElement {
/// Meter::new("load").accessibility_label("Load").value(72.).limit(80.).value_text("72%")
/// # }
/// ```
#[derive(IntoElement)]
pub struct Meter {
    id: ElementId,
    name: SharedString,
    value: f32,
    range: (f32, f32),
    limit: Option<f32>,
    value_text: Option<SharedString>,
    size: Size,
}

impl Meter {
    /// An empty meter from 0 to 100, with a stable id. Name it with [`Self::accessibility_label`].
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            name: SharedString::default(),
            value: 0.,
            range: (0., 100.),
            limit: None,
            value_text: None,
            size: Size::Medium,
        }
    }

    /// What assistive technology names it: what is measured.
    #[must_use]
    pub fn accessibility_label(mut self, name: impl Into<SharedString>) -> Self {
        self.name = name.into();
        self
    }

    /// Where the value stands.
    #[must_use]
    pub fn value(mut self, value: f32) -> Self {
        self.value = value;
        self
    }

    /// The least and the most it may be: 0 and 100 unless told.
    #[must_use]
    pub fn range(mut self, least: f32, most: f32) -> Self {
        self.range = (least, most);
        self
    }

    /// Warn past `limit`.
    #[must_use]
    pub fn limit(mut self, limit: f32) -> Self {
        self.limit = Some(limit);
        self
    }

    /// What assistive technology reads as the value, such as `72%` or `91%, over the limit`.
    #[must_use]
    pub fn value_text(mut self, text: impl Into<SharedString>) -> Self {
        self.value_text = Some(text.into());
        self
    }

    /// The share of the range `value` stands at.
    fn share(&self, value: f32) -> f32 {
        let (least, most) = self.range;
        if most > least {
            ((value - least) / (most - least)).clamp(0., 1.)
        } else {
            0.
        }
    }
}

impl Sizable for Meter {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = size.into();
        self
    }
}

/// How the strokes stand at `size`: how high they are, how thick, and how far from one to the next.
const fn strokes(size: Size) -> (f32, f32, f32) {
    match size {
        Size::XSmall => (6., Stroke::Mark.px(), 5.),
        Size::Small => (10., Stroke::Mark.px(), 5.),
        Size::Medium | Size::Size(_) => (16., Stroke::Bar.px(), 8.),
        Size::Large => (24., Stroke::Bar.px(), 8.),
    }
}

/// A row of strokes across a box.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Row {
    /// How many there are.
    count: usize,
    /// How far from one to the next, so that the last ends where the box does.
    step: f32,
}

impl Row {
    /// The strokes `thick` that fit in `width` when they are `high` and about `apart`.
    fn fitting(width: f32, high: f32, thick: f32, apart: f32) -> Self {
        // A stroke leans over as far as it is high.
        let room = (width - high - thick).max(0.);
        let steps = (room / apart).floor().max(1.);
        Self {
            count: steps as usize + 1,
            step: room / steps,
        }
    }

    /// How many are lit when the value stands at `share`: one as soon as there is something, all of them only at the
    /// top.
    fn lit(self, share: f32) -> usize {
        ((share * self.count as f32 - 1e-3).ceil().max(0.) as usize).min(self.count)
    }

    /// How many stand before the limit at `share`.
    fn before(self, share: Option<f32>) -> usize {
        share.map_or(self.count, |share| {
            (share * self.count as f32).round() as usize
        })
    }

    /// Paints those of `which` as one path, each `thick`.
    fn paint(
        self,
        which: std::ops::Range<usize>,
        thick: f32,
        bounds: Bounds<Pixels>,
        color: Hsla,
        window: &mut Window,
    ) {
        if which.is_empty() {
            return;
        }
        let high = bounds.size.height;
        let mut path = PathBuilder::fill();
        for at in which {
            let left = bounds.left() + px(at as f32 * self.step);
            path.move_to(point(left, bounds.bottom()));
            path.line_to(point(left + high, bounds.top()));
            path.line_to(point(left + high + px(thick), bounds.top()));
            path.line_to(point(left + px(thick), bounds.bottom()));
            path.close();
        }
        if let Ok(path) = path.build() {
            window.paint_path(path, color);
        }
    }
}

/// How much thicker a stroke past the limit is.
const PAST: f32 = 1.5;

impl RenderOnce for Meter {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let (high, thick, apart) = strokes(self.size);
        let active = crate::styles::StyleSheet::current(cx)
            .instruments
            .meter
            .unwrap_or(Tone::Ink);
        // Keep the accessible value current. Only the painted bars travel.
        let value = gpui_base::motion::transition(
            (self.id.clone(), "level"),
            self.share(self.value),
            gpui_base::motion::Transition::new(crate::motion::Pace::Settle.duration())
                .ease(crate::motion::standard),
            window,
            cx,
        );
        let limit = self.limit.map(|limit| self.share(limit));
        let (least, most) = self.range;
        let selector = self.id.clone();
        div()
            .id(self.id)
            .debug_selector(move || selector.to_string())
            .role(Role::Meter)
            .aria_label(self.name)
            .aria_numeric_value(f64::from(self.value.clamp(least, most.max(least))))
            .aria_min_numeric_value(f64::from(least))
            .aria_max_numeric_value(f64::from(most))
            .when_some(
                self.value_text,
                gpui::StatefulInteractiveElement::aria_value,
            )
            .w_full()
            .h(px(high))
            .flex_none()
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, (), window: &mut Window, _: &mut App| {
                        let over = thick * PAST;
                        let row = Row::fitting(f32::from(bounds.size.width), high, over, apart);
                        let (lit, before) = (row.lit(value), row.before(limit));
                        let (ink, bare) = (theme.tone(active), theme.hair());
                        row.paint(0..lit.min(before), thick, bounds, ink, window);
                        row.paint(lit.min(before)..before, thick, bounds, bare, window);
                        // Where the limit is must be seen before the value gets there: 3:1 on any ground.
                        let warning = theme.tone(Tone::Warning);
                        let waiting = theme.muted().opacity(FAINT_RING);
                        row.paint(before..lit.max(before), over, bounds, warning, window);
                        row.paint(lit.max(before)..row.count, over, bounds, waiting, window);
                    },
                )
                .size_full(),
            )
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Context, Render};

    use super::*;

    /// A value on its way, one near its limit and one past it, a range of its own, and each size.
    struct Probe;

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let theme = *cx.theme();
            div()
                .flex()
                .flex_col()
                .gap(px(10.))
                .p(px(10.))
                .w(px(220.))
                .h_full()
                .bg(theme.panel())
                .child(
                    Meter::new("charge")
                        .accessibility_label("Charge")
                        .value(42.)
                        .value_text("42%"),
                )
                .child(
                    Meter::new("load")
                        .accessibility_label("Load")
                        .value(72.)
                        .limit(80.),
                )
                .child(
                    Meter::new("over")
                        .accessibility_label("Load")
                        .value(91.)
                        .limit(80.)
                        .value_text("91%, over the limit"),
                )
                .child(
                    Meter::new("signal")
                        .accessibility_label("Signal")
                        .range(-90., -30.)
                        .value(-60.)
                        .value_text("-60 dBm"),
                )
                .children(
                    [Size::XSmall, Size::Small, Size::Large]
                        .into_iter()
                        .enumerate()
                        .map(|(at, size)| {
                            Meter::new(("size", at))
                                .accessibility_label("Size")
                                .value(50.)
                                .limit(80.)
                                .with_size(size)
                        }),
                )
        }
    }

    crate::test::states!(
        |_, _| Probe,
        (240., 190.),
        ["charge", "load", "over", "signal"]
    );

    #[test]
    fn the_last_stroke_ends_where_the_box_does() {
        for width in [40., 97., 200., 641.] {
            let row = Row::fitting(width, 16., 6., 8.);
            let end = (row.count - 1) as f32 * row.step + 16. + 6.;
            assert!((end - width).abs() < 1e-3, "{width}: {end}");
            assert!(row.step >= 8., "{width}: they stand {} apart", row.step);
        }
    }

    #[test]
    fn something_lights_one_and_only_the_most_lights_all() {
        let row = Row::fitting(200., 16., 6., 8.);
        assert_eq!(row.lit(0.), 0);
        assert_eq!(row.lit(0.001), 1);
        assert_eq!(row.lit(0.999), row.count);
        assert_eq!(row.lit(1.), row.count);
        assert!(row.lit(0.95) < row.count);
        assert_eq!(row.before(None), row.count);
        assert_eq!(Meter::new("nothing").range(5., 5.).value(5.).share(5.), 0.);
    }
}
