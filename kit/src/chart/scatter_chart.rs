// SPDX-FileCopyrightText: 2024-2026 Longbridge <https://longbridge.com>
// SPDX-FileCopyrightText: 2026 Saseon Devs
// SPDX-License-Identifier: Apache-2.0
//
// Taken from longbridge/gpui-kit v1.2.0 (418ca938), crates/component/src/chart/scatter_chart.rs.
// Changed by saseon: the colours are `crate::plot::PlotColors`, which the design layer sets from its theme, in place of
// Kit's theme; the `IntoPlot` derive is written out; Kit's tests, which need Kit's `init`, are left out.

use std::{hash::Hash, rc::Rc};

use gpui::{
    AnyElement, App, Bounds, ElementId, Hsla, IntoElement, Pixels, Point, SharedString, TextAlign,
    Window, fill, point, px, size,
};

use crate::{
    ActiveTheme,
    plot::{
        AxisText, Plot, PlotAppear, PlotAxis,
        scale::{PlotValue, Scale, ScaleLinear},
        tooltip::{CrossLine, Dot, Tooltip, TooltipState},
    },
};

use super::{
    AXIS_GAP, ChartAppear, HOVER_DOT_SIZE, HOVER_HALO_SIZE, PointAxes, TickFormat, TooltipContent,
    ValueExtent, bar_chart::nice_extent, caller_id, format_tick, point_value_scale,
};

/// How many ticks each axis carries, evenly spaced with both ends included.
const TICK_COUNT: usize = 5;

/// The scale points are placed by along one axis, and the extent its tick labels
/// read.
type AxisScale = (ScaleLinear<f64>, ValueExtent);

/// One series of a [`ScatterChart`].
struct ScatterSeries<T, Y> {
    y: Rc<dyn Fn(&T) -> Y>,
    fill: Option<Hsla>,
    name: SharedString,
}

/// A scatter chart.
///
/// Each datum is a point placed by two numbers, one along each axis, which
/// shows how the two relate. With several series, a datum has a point in each.
pub struct ScatterChart<T, X, Y>
where
    T: 'static,
    X: PlotValue,
    Y: PlotValue,
{
    data: Vec<T>,
    x: Option<Rc<dyn Fn(&T) -> X>>,
    series: Vec<ScatterSeries<T, Y>>,
    x_domain: Option<(f64, f64)>,
    y_domain: Option<(f64, f64)>,
    x_tick_format: Option<TickFormat>,
    axes: PointAxes,
    tooltip_content: TooltipContent<T>,
    id: ElementId,
    accessibility_label: Option<SharedString>,
    interactive: bool,
    appear: ChartAppear,
}

impl<T, X, Y> ScatterChart<T, X, Y>
where
    X: PlotValue,
    Y: PlotValue,
{
    /// Start a scatter plot over `data`. Set the two coordinate accessors with [`Self::x`] and [`Self::y`].
    #[track_caller]
    pub fn new<I>(data: I) -> Self
    where
        I: IntoIterator<Item = T>,
    {
        Self {
            data: data.into_iter().collect(),
            x: None,
            series: vec![],
            x_domain: None,
            y_domain: None,
            x_tick_format: None,
            axes: PointAxes {
                y_tick_count: TICK_COUNT,
                // A vertical grid line at every x tick but the last, which is
                // the plot's right edge.
                grid_columns: TICK_COUNT - 1,
                ..PointAxes::default()
            },
            tooltip_content: TooltipContent::default(),
            id: caller_id(),
            accessibility_label: None,
            interactive: true,
            appear: ChartAppear::default(),
        }
    }

    /// Name this chart's [`ElementId`], replacing the default taken from the
    /// construction site.
    ///
    /// Pass one where a single construction site renders several of these
    /// charts as siblings: they share the default id, and with it one hover
    /// state. The id must be unique among those siblings.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Name this chart for assistive technology, such as screen readers.
    ///
    /// A chart paints its data directly, so without a label it has no
    /// accessibility node and a screen reader passes over it. With one, it is an
    /// image named by `label`: say what it shows, such as
    /// `"CPU usage, last 60 seconds"`. Leave it unset for a chart that only
    /// decorates, or one whose value is already in text next to it.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Turn this chart's interactive layer on or off. On by default.
    ///
    /// The layer is the hitbox under the cursor and what it drives: a crosshair
    /// and a halo mark the point under the cursor, and a tooltip shows its
    /// values. Turn it off for a chart that only decorates, or one an element
    /// above it wants the cursor for: without a hitbox it neither answers the
    /// mouse nor takes the hover from what sits over it.
    pub fn interactive(mut self, interactive: bool) -> Self {
        self.interactive = interactive;
        self
    }

    /// Draw the data in the first time this chart is painted. On by default.
    ///
    /// The theme sets how long it takes, and the system's reduced-motion
    /// setting skips it. Turn it off for a chart that is painted again and
    /// again as it scrolls in and out of view, such as one in each row of a
    /// long list, where it would draw in every time.
    pub fn appear(mut self, appear: bool) -> Self {
        self.appear.set_enabled(appear);
        self
    }

    /// Draw the data in again whenever `key` changes, such as the symbol or
    /// period a chart shows.
    ///
    /// Without one the data draws in once, and later data paints in place.
    pub fn appear_key(mut self, key: impl Hash) -> Self {
        self.appear.set_key(key);
        self
    }

    /// Set the value that places each datum along the x axis.
    ///
    /// A datum whose x is not finite draws no point.
    pub fn x(mut self, x: impl Fn(&T) -> X + 'static) -> Self {
        self.x = Some(Rc::new(x));
        self
    }

    /// Add a series, with the value that places each datum along the y axis.
    ///
    /// The series has no point for a datum whose value is not finite, so return
    /// a NaN for one that belongs to another series.
    pub fn y(mut self, y: impl Fn(&T) -> Y + 'static) -> Self {
        self.series.push(ScatterSeries {
            y: Rc::new(y),
            fill: None,
            name: SharedString::default(),
        });
        self
    }

    /// Set the color of the most recently added series.
    ///
    /// Call after the matching [`ScatterChart::y`]; before any series it does
    /// nothing. The series take the theme's chart colors in turn by default,
    /// starting with `chart_2`.
    pub fn fill(mut self, fill: impl Into<Hsla>) -> Self {
        if let Some(series) = self.series.last_mut() {
            series.fill = Some(fill.into());
        }
        self
    }

    /// Set the name of the most recently added series, shown in its tooltip row.
    ///
    /// Call after the matching [`ScatterChart::y`] (e.g. `.y(..).fill(..).name("Desktop")`);
    /// before any series it does nothing.
    pub fn name(mut self, name: impl Into<SharedString>) -> Self {
        if let Some(series) = self.series.last_mut() {
            series.name = name.into();
        }
        self
    }

    /// Set the hover tooltip's title for a datum, instead of its x value.
    pub fn tooltip_title(mut self, title: impl Fn(&T) -> SharedString + 'static) -> Self {
        self.tooltip_content.set_title(title);
        self
    }

    /// Set the text of each tooltip row's value; the raw number by default.
    ///
    /// The closure receives the datum, the series' index in the order `y` added
    /// them, and the value the row reads.
    pub fn tooltip_value(
        mut self,
        value: impl Fn(&T, usize, f64) -> SharedString + 'static,
    ) -> Self {
        self.tooltip_content.set_value(value);
        self
    }

    /// Show the y axis's tick labels, in a gutter left of the plot.
    ///
    /// Default is false.
    pub fn y_axis(mut self, y_axis: bool) -> Self {
        self.axes.y_axis = y_axis;
        self
    }

    /// Pin the x axis to `min..=max` instead of fitting the points from zero.
    ///
    /// Pin it where zero is not a meaningful start, such as a height or a year
    /// that would otherwise press every point against the right edge. A point
    /// outside the range is not drawn, and nothing is unless `min` is below
    /// `max`.
    pub fn x_domain(mut self, min: X, max: X) -> Self {
        self.x_domain = min.to_f64().zip(max.to_f64());
        self
    }

    /// Pin the y axis to `min..=max` instead of fitting the points from zero.
    ///
    /// A point outside the range is not drawn, and nothing is unless `min` is
    /// below `max`.
    pub fn y_domain(mut self, min: Y, max: Y) -> Self {
        self.y_domain = min.to_f64().zip(max.to_f64());
        self
    }

    /// Set the text of each x-axis tick label from the value at its tick.
    pub fn x_tick_format<S>(mut self, format: impl Fn(f64) -> S + 'static) -> Self
    where
        S: Into<SharedString> + 'static,
    {
        self.x_tick_format = Some(Rc::new(move |value| format(value).into()));
        self
    }

    /// Set the text of each y-axis tick label from the value at its tick.
    pub fn y_tick_format<S>(mut self, format: impl Fn(f64) -> S + 'static) -> Self
    where
        S: Into<SharedString> + 'static,
    {
        self.axes.y_tick_format = Some(Rc::new(move |value| format(value).into()));
        self
    }

    /// The points datum `d` draws, as `(series index, x, y)`.
    ///
    /// The scales, `paint` and the tooltip all read the data through this, so a
    /// point left out — one that is not finite, or outside a pinned axis — has
    /// no part in any of them.
    fn points<'a>(&'a self, d: &'a T) -> impl Iterator<Item = (usize, f64, f64)> + 'a {
        let x = self
            .x
            .as_ref()
            .and_then(|x_fn| drawn_value(x_fn(d), self.x_domain));
        self.series
            .iter()
            .enumerate()
            .filter_map(move |(ix, series)| {
                Some((ix, x?, drawn_value((series.y)(d), self.y_domain)?))
            })
    }

    /// Build the x and y scales for the given bounds.
    ///
    /// Shared by `paint` and `tooltip_state` so the two stay in sync. Returns `None` when there
    /// is no x accessor or no series.
    fn scales(&self, bounds: Bounds<Pixels>) -> Option<(AxisScale, AxisScale)> {
        if self.x.is_none() || self.series.is_empty() {
            return None;
        }

        let points = || self.data.iter().flat_map(|d| self.points(d));
        let x_domain = axis_domain(self.x_domain, points().map(|(_, x, _)| x));
        let y_domain = axis_domain(self.y_domain, points().map(|(_, _, y)| y));

        // `point_value_scale` runs from its height to its top padding: for the
        // x axis, from the left edge of the plot to the right one.
        let right = bounds.size.width.as_f32();
        let x = point_value_scale([], Some(x_domain), self.axes.plot_left(), (right, 0.));
        let y = point_value_scale([], Some(y_domain), plot_height(bounds), (0., 0.));
        Some((x, y))
    }

    /// The x tick labels across a plot `width` wide, each reading the value the
    /// scale puts at its tick. The outer two stay inside the plot.
    fn x_labels(&self, extent: ValueExtent, width: f32, color: Hsla) -> Vec<AxisText> {
        let left = self.axes.plot_left();
        (0..TICK_COUNT)
            .map(|ix| {
                let tick = width * ix as f32 / (TICK_COUNT - 1) as f32;
                let value = extent.value_at(left + tick);
                let text = match self.x_tick_format.as_ref() {
                    Some(format) => format(value),
                    None => format_tick(value),
                };
                let align = match ix {
                    0 => TextAlign::Left,
                    ix if ix == TICK_COUNT - 1 => TextAlign::Right,
                    _ => TextAlign::Center,
                };
                AxisText::new(text, tick, color).align(align)
            })
            .collect()
    }

    /// The color of the series at the given index, set or default.
    fn series_fill(&self, ix: usize, cx: &App) -> Hsla {
        let theme = cx.theme();
        // From the `chart_2` a chart's only series has. The chart colors are
        // often one ramp, so the order keeps its neighboring steps apart.
        let palette = [
            theme.chart_2,
            theme.chart_4,
            theme.chart_1,
            theme.chart_5,
            theme.chart_3,
        ];
        self.series[ix].fill.unwrap_or(palette[ix % palette.len()])
    }
}

/// The height of the plot area, above the x-axis labels.
fn plot_height(bounds: Bounds<Pixels>) -> f32 {
    bounds.size.height.as_f32() - AXIS_GAP
}

/// `value` as the number a point is placed by, or `None` when it has no place on
/// the axis: it is not finite, or outside the pinned `domain`.
fn drawn_value(value: impl PlotValue, domain: Option<(f64, f64)>) -> Option<f64> {
    value.to_f64().filter(|value| {
        value.is_finite() && domain.is_none_or(|(min, max)| (min..=max).contains(value))
    })
}

/// The range an axis spans: the pinned `domain`, or `values` fitted from zero and
/// widened to round ticks. The ticks are rounded in `f32`, so a value above its
/// largest (about 3.4e38) needs a pinned `domain` to be drawn.
fn axis_domain(domain: Option<(f64, f64)>, values: impl Iterator<Item = f64>) -> (f64, f64) {
    domain.unwrap_or_else(|| {
        let (lo, hi) = values.fold((0f64, 0f64), |(lo, hi), v| (lo.min(v), hi.max(v)));
        let (lo, hi) = nice_extent(lo as f32, hi as f32, TICK_COUNT);
        (lo as f64, hi as f64)
    })
}

/// Where the scales put a point, or `None` when an axis has no extent.
fn position(
    x: &ScaleLinear<f64>,
    y: &ScaleLinear<f64>,
    (_, x_value, y_value): (usize, f64, f64),
) -> Option<Point<Pixels>> {
    Some(point(px(x.tick(&x_value)?), px(y.tick(&y_value)?)))
}

impl<T, X, Y> gpui::IntoElement for ScatterChart<T, X, Y>
where
    X: PlotValue,
    Y: PlotValue,
{
    type Element = gpui_base::plot::PlotElement<Self>;

    fn into_element(self) -> Self::Element {
        gpui_base::plot::PlotElement::new(self)
    }
}

impl<T, X, Y> Plot for ScatterChart<T, X, Y>
where
    X: PlotValue,
    Y: PlotValue,
{
    fn prepaint(
        &mut self,
        bounds: Bounds<Pixels>,
        window: &mut Window,
        _cx: &mut App,
    ) -> Vec<AnyElement> {
        // The y labels' gutter is measured before the x scale is laid out past it.
        if let Some((_, (_, extent))) = self.scales(bounds) {
            let height = plot_height(bounds);
            self.axes.measure_y_labels(extent, height, window);
        }
        vec![]
    }

    fn paint(&mut self, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
        let Some(((x, x_extent), (y, y_extent))) = self.scales(bounds) else {
            return;
        };

        let height = plot_height(bounds);
        let plot = self.axes.plot_bounds(bounds, height);

        // Draw X axis
        PlotAxis::new()
            .stroke(cx.theme().border)
            .x(height)
            .x_label(self.x_labels(
                x_extent,
                plot.size.width.as_f32(),
                cx.theme().muted_foreground,
            ))
            .paint(&plot, window, cx);

        self.axes.paint_grid(bounds, height, window, cx);

        // Draw the dots, which grow in place as the chart appears.
        let dot_size = HOVER_DOT_SIZE * self.appear.get().progress();
        let dots = |window: &mut Window| {
            for d in &self.data {
                for point in self.points(d) {
                    let Some(center) = position(&x, &y, point) else {
                        continue;
                    };
                    let dot = Bounds::centered_at(bounds.origin + center, size(dot_size, dot_size));
                    let color = self.series_fill(point.0, cx);
                    window.paint_quad(fill(dot, color).corner_radii(dot_size / 2.));
                }
            }
        };
        // In one layer the dots share a draw order, so GPUI does not look one up
        // for each of them. A later dot still covers an earlier one.
        window.paint_layer(dots);

        self.axes
            .paint_y_labels(y_extent, bounds, height, window, cx);
    }

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
    }

    fn accessibility_label(&self) -> Option<SharedString> {
        self.accessibility_label.clone()
    }

    fn interactive(&self) -> bool {
        self.interactive
    }

    fn appear(&mut self, appear: PlotAppear, _window: &mut Window, _cx: &mut App) {
        self.appear.update(appear);
    }

    fn appear_generation(&self) -> Option<u64> {
        self.appear.generation()
    }

    fn tooltip_state(
        &self,
        position: Point<Pixels>,
        bounds: Bounds<Pixels>,
        _cx: &App,
    ) -> Option<TooltipState> {
        let ((x, _), (y, _)) = self.scales(bounds)?;
        let place = |point| self::position(&x, &y, point);

        // The nearest point within reach; of several in one place the last,
        // which is painted on top.
        let mut reach = (HOVER_HALO_SIZE / 2.).as_f32() as f64;
        let mut hovered = None;
        for (index, d) in self.data.iter().enumerate() {
            for center in self.points(d).filter_map(place) {
                let distance = (center - position).magnitude();
                if distance <= reach {
                    reach = distance;
                    hovered = Some((index, center));
                }
            }
        }
        let (index, center) = hovered?;

        // One dot per series with a point at the hovered datum.
        let dots = self.points(&self.data[index]).filter_map(place).collect();
        Some(TooltipState::new(index, center, dots))
    }

    fn tooltip(
        &self,
        state: &TooltipState,
        cursor: Point<Pixels>,
        bounds: Bounds<Pixels>,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<AnyElement> {
        let d = self.data.get(state.index)?;
        let points: Vec<_> = self.points(d).collect();
        let (_, x_value, _) = *points.first()?;

        // Follow the cursor; the crosshair and dots glide to the data point.
        let plot = self.axes.plot_bounds(bounds, plot_height(bounds));
        let tooltip = Tooltip::new(cursor, bounds.size)
            .gap(px(8.))
            // Confine the crosshair to the plot area so it doesn't cross the axis labels.
            .cross_line(
                CrossLine::new(state.cross_line)
                    .both()
                    .height(plot.size.height.as_f32())
                    .h_span(self.axes.plot_left(), plot.size.width.as_f32()),
            )
            .dots(state.dots.iter().zip(&points).map(|(center, (ix, ..))| {
                Dot::new(*center)
                    // The stroke rings the dot painted underneath, covering it.
                    .size(HOVER_DOT_SIZE + px(2.))
                    .halo(HOVER_HALO_SIZE)
                    .stroke(cx.theme().background)
                    .fill(self.series_fill(*ix, cx))
            }));

        // The title alone: a series without a point has no row, and the rows
        // after it keep their series' index.
        let mut tooltip = self.tooltip_content.apply(
            tooltip,
            d,
            || Some(format!("{x_value}").into()),
            || Some([]),
            window,
            cx,
        )?;
        for (ix, _, y_value) in points {
            let row = (
                self.series_fill(ix, cx),
                self.series[ix].name.clone(),
                y_value,
            );
            tooltip = self.tooltip_content.row(tooltip, d, ix, row);
        }

        Some(tooltip.into_any_element())
    }
}
