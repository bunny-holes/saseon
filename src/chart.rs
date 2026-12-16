//! Charts, by the module GPUI Kit gives them. saseon has one, the line chart in its smallest form: a line through a few
//! recent values, such as a connection's last round trips.

use std::panic::Location;

use gpui::{
    App, Bounds, ElementId, Hsla, InteractiveElement as _, IntoElement, ParentElement as _, Pixels,
    Point, RenderOnce, SharedString, Size, Styled as _, Window, div, point, px,
};
use gpui_base::plot::scale::{Scale as _, ScaleLinear, ScalePoint};
use gpui_base::plot::shape::Line;
use gpui_base::plot::{Curve, Plot, PlotAxis, PlotElement};

use crate::theme::ActiveTheme as _;

/// How thick the line and the baseline are: the draft's SVG stroke.
const STROKE: f32 = 1.;

/// A line through recent values, oldest at the left, over a baseline along the bottom: GPUI Kit's `chart::LineChart`
/// in its smallest form, drawn as the draft draws a computer's recent round trips. Its geometry is the behaviour
/// layer's `plot`: the values are placed on its point and linear scales, and its line and axis draw the stroke and
/// the baseline.
///
/// It fills the box it is put in, as Kit's charts do; the draft's is 96 by 20. Without a range it fits its height from
/// zero to the largest value, as Kit's does; a range pins it ([`Self::y_domain`]). The line is the accent, 1px, straight
/// from value to value, and is made to stand on the panel; the baseline is the quieter `faint` line, which only says
/// where the bottom is. With fewer than two values it is the baseline alone.
///
/// It has no axes, labels, grid, dots or tooltip, and does not answer the pointer: an app writes what it needs said
/// beside it. Assistive technology reads it as one image named by [`Self::accessibility_label`] (what it shows and its
/// last value), not as its values; without a name it is left out, for a chart whose value is written beside it.
#[derive(IntoElement)]
pub struct LineChart {
    id: ElementId,
    data: Vec<f32>,
    y_domain: Option<(f32, f32)>,
    point_count: Option<usize>,
    accessibility_label: Option<SharedString>,
}

impl LineChart {
    /// A chart of `data`, oldest first. Its id is where it is made, as Kit's charts take it; [`Self::id`] names one.
    #[track_caller]
    pub fn new(data: impl IntoIterator<Item = f32>) -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
            data: data.into_iter().collect(),
            y_domain: None,
            point_count: None,
            accessibility_label: None,
        }
    }

    /// Names the chart's id in place of where it is made: give each of several charts made at one place, such as one
    /// in each row of a list, an id of its own.
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Names the chart for assistive technology: what it shows and its last value, such as `Latency, last 42 ms`.
    #[must_use]
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Pins the chart's height to `min..=max` instead of fitting it from zero to the largest value. A value past either
    /// end is drawn at that end, as the draft holds a round trip past its top at the top; with `min` equal to `max`
    /// every value is at the bottom.
    #[must_use]
    pub fn y_domain(mut self, min: f32, max: f32) -> Self {
        self.y_domain = Some((min, max));
        self
    }

    /// Lays the line out for `count` evenly spaced values instead of the data's own length: the data takes the first
    /// places, so a short history ends short of the right edge and grows to it, as the draft's does. A `count` below
    /// the data's length has no effect.
    #[must_use]
    pub fn point_count(mut self, count: usize) -> Self {
        self.point_count = Some(count);
        self
    }

    /// Where the line goes in a box of `size`, from its top left: the i-th value at the i-th of the places, its height
    /// on the range. A value that is not a number or is infinite is left out, and the line joins the values beside it.
    fn points(&self, size: Size<Pixels>) -> Vec<Point<f32>> {
        let (width, height) = (size.width.as_f32(), size.height.as_f32());
        let places = self.point_count.unwrap_or(0).max(self.data.len());
        let across = ScalePoint::new(0..places, [0., width]);
        let (low, high) = match self.y_domain {
            Some((min, max)) => (min.min(max), min.max(max)),
            None => self
                .data
                .iter()
                .filter(|value| value.is_finite())
                .fold((0_f32, 0_f32), |(low, high), value| {
                    (low.min(*value), high.max(*value))
                }),
        };
        let down = ScaleLinear::new([low, high], [height, 0.]);
        self.data
            .iter()
            .enumerate()
            .filter(|(_, value)| value.is_finite())
            .filter_map(|(place, value)| {
                let x = across.tick_at(place)?;
                // A range with no height has no tick for any value: they lie on the bottom.
                let y = down.tick(&value.max(low).min(high)).unwrap_or(height);
                y.is_finite().then_some(point(x, y))
            })
            .collect()
    }
}

impl RenderOnce for LineChart {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let (line, baseline) = (theme.accent, theme.faint);
        let selector = self.id.to_string();
        div()
            .debug_selector(move || selector)
            .size_full()
            .child(Drawn {
                chart: self,
                line,
                baseline,
            })
    }
}

/// A chart as the behaviour layer's plot paints it, in the colours the theme gave it.
struct Drawn {
    chart: LineChart,
    line: Hsla,
    baseline: Hsla,
}

impl IntoElement for Drawn {
    type Element = PlotElement<Self>;

    fn into_element(self) -> Self::Element {
        PlotElement::new(self)
    }
}

impl Plot for Drawn {
    fn paint(&mut self, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
        // The baseline: the x axis's line along the bottom, inside the box, with no labels.
        PlotAxis::new()
            .x(bounds.size.height - px(STROKE / 2.))
            .stroke(self.baseline)
            .paint(&bounds, window, cx);
        let points = self.chart.points(bounds.size);
        if points.len() < 2 {
            return;
        }
        Line::new()
            .data(points)
            .x(|at: &Point<f32>| Some(at.x))
            .y(|at: &Point<f32>| Some(at.y))
            .curve(Curve::Linear)
            .stroke(self.line)
            .stroke_width(px(STROKE))
            .paint(&bounds, window);
    }

    fn id(&self) -> Option<ElementId> {
        Some(self.chart.id.clone())
    }

    fn accessibility_label(&self) -> Option<SharedString> {
        self.chart.accessibility_label.clone()
    }

    fn interactive(&self) -> bool {
        false
    }
}

#[cfg(test)]
mod tests {
    use gpui::{AppContext as _, Context, Render, TestAppContext, VisualTestContext, size};

    use super::*;
    use crate::assets::Assets;
    use crate::test::{self, SceneTest};
    use crate::theme::{Scheme, Theme, ThemeMode};

    /// The draft's box.
    const DRAFT: (f32, f32) = (96., 20.);

    fn points(chart: &LineChart) -> Vec<(f32, f32)> {
        chart
            .points(size(px(DRAFT.0), px(DRAFT.1)))
            .into_iter()
            .map(|at| (at.x, at.y))
            .collect()
    }

    fn near(actual: &[(f32, f32)], expected: &[(f32, f32)]) -> bool {
        actual.len() == expected.len()
            && actual.iter().zip(expected).all(|(one, other)| {
                (one.0 - other.0).abs() < 0.01 && (one.1 - other.1).abs() < 0.01
            })
    }

    #[test]
    fn the_points_follow_the_drafts_scale() {
        // The draft's round trips: forty places across 96px, 0 to 10ms up 20px.
        let step = 96. / 39.;
        let chart = LineChart::new([2., 2., 3., 4.])
            .y_domain(0., 10.)
            .point_count(40);

        let at = points(&chart);

        assert!(
            near(
                &at,
                &[(0., 16.), (step, 16.), (2. * step, 14.), (3. * step, 12.)]
            ),
            "{at:?}"
        );
    }

    #[test]
    fn a_value_past_the_range_stays_at_its_edge() {
        let at = points(&LineChart::new([15., -3.]).y_domain(0., 10.));

        assert!(near(&at, &[(0., 0.), (96., 20.)]), "{at:?}");
    }

    #[test]
    fn without_a_range_the_line_fits_from_zero_to_the_largest_value() {
        let at = points(&LineChart::new([1., 2., 4.]));

        assert!(near(&at, &[(0., 15.), (48., 10.), (96., 0.)]), "{at:?}");
    }

    #[test]
    fn values_with_no_height_between_them_lie_on_the_bottom() {
        assert!(near(
            &points(&LineChart::new([0., 0.])),
            &[(0., 20.), (96., 20.)]
        ));
        assert!(near(
            &points(&LineChart::new([3., 7.]).y_domain(5., 5.)),
            &[(0., 20.), (96., 20.)]
        ));
    }

    #[test]
    fn a_value_that_is_no_number_is_left_out_and_its_place_kept() {
        let at = points(&LineChart::new([2., f32::NAN, f32::INFINITY, 4.]));

        assert!(near(&at, &[(0., 10.), (96., 0.)]), "{at:?}");
    }

    #[test]
    fn a_count_below_the_datas_length_lays_the_line_out_for_the_data() {
        assert_eq!(
            points(&LineChart::new([1., 2., 3.]).point_count(2)),
            points(&LineChart::new([1., 2., 3.]))
        );
    }

    /// Recent round trips in milliseconds, as the draft's debug window draws them.
    const ROUND_TRIPS: [f32; 12] = [3., 4., 3.5, 6., 12., 5., 4., 4.5, 3., 3.5, 4., 3.];

    /// A chart in each state, each in the draft's box on the panel: a full history pinned to a range and named, a short
    /// one, one fitted to its values and left unnamed, and one value alone.
    struct Probe;

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let theme = *cx.theme();
            let boxed = |chart: LineChart| div().w(px(DRAFT.0)).h(px(DRAFT.1)).child(chart);
            div()
                .flex()
                .flex_col()
                .gap(px(10.))
                .p(px(10.))
                .size_full()
                .bg(theme.panel)
                .child(boxed(
                    LineChart::new(ROUND_TRIPS)
                        .id("full")
                        .y_domain(0., 10.)
                        .accessibility_label("Latency, last 3 ms"),
                ))
                .child(boxed(
                    LineChart::new(ROUND_TRIPS[..4].iter().copied())
                        .id("short")
                        .y_domain(0., 10.)
                        .point_count(ROUND_TRIPS.len())
                        .accessibility_label("Latency, last 6 ms"),
                ))
                .child(boxed(LineChart::new(ROUND_TRIPS).id("fitted")))
                .child(boxed(
                    LineChart::new([3.])
                        .id("alone")
                        .accessibility_label("Latency, measuring"),
                ))
        }
    }

    #[gpui::test]
    fn each_chart_is_one_image_by_its_name(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (_probe, window) = cx.add_window_view(|_, _| Probe);
        let mut window: VisualTestContext = window.clone();
        window.run_until_parked();
        insta::assert_snapshot!(
            "structure",
            format!(
                "{}\n{}",
                test::a11y_tree(&mut window),
                test::boxes(&mut window, &["full", "short", "fitted", "alone"])
            )
        );
    }

    #[test]
    fn the_charts_in_both_looks() {
        for (look, name) in [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")] {
            let mut scene = SceneTest::new(Assets);
            scene
                .app()
                .update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, look)));
            let frame = scene.draw(size(px(116.), px(130.)), |_, cx| cx.new(|_| Probe));
            insta::assert_snapshot!(format!("scene_{name}"), frame);
        }
    }
}
