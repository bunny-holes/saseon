// SPDX-FileCopyrightText: 2024-2026 Longbridge <https://longbridge.com>
// SPDX-FileCopyrightText: 2026 Saseon Devs
// SPDX-License-Identifier: Apache-2.0
//
// Taken from longbridge/gpui-kit v1.2.0 (418ca938), crates/component/src/chart/candlestick_chart.rs.
// Changed by saseon: the colours are `crate::plot::PlotColors`, which the design layer sets from its theme, in place of
// Kit's theme; the `IntoPlot` derive is written out; Kit's tests, which need Kit's `init`, are left out. The tooltip's
// words (Open, High, Low, Close) are English, as saseon has no translations here; dropped the GPUI Fast branch.

use std::{cell::OnceCell, hash::Hash, rc::Rc};

use gpui::{
    AnyElement, App, Bounds, ContentMask, ElementId, Hsla, IntoElement, Pixels, Point,
    SharedString, Size, Window, fill, point, px,
};

use crate::{
    ActiveTheme,
    plot::{
        AxisLabelPlacement, Curve, PathCaches, Plot, PlotAppear, PlotAxis, origin_point,
        scale::{PlotValue, Scale, ScaleBand, ScaleLinear},
        shape::Line,
        tooltip::{CrossLine, Tooltip, TooltipState},
    },
};

use super::{
    AXIS_GAP, ChartAppear, MAX_BAND_WIDTH, PointAxes, TooltipContent, ValueExtent,
    build_band_labels, caller_id, labeled_items, reveal_mask,
};

struct PriceLine<Y> {
    name: SharedString,
    color: Hsla,
    values: Vec<Option<Y>>,
}

impl<Y: PlotValue> PriceLine<Y> {
    // The line shape skips missing points, which would join the two sides
    // of a gap. Give it only consecutive points, one run at a time.
    fn segments(
        &self,
        centers: &[Option<f32>],
        scale: &ScaleLinear<Y>,
        mut draw: impl FnMut(&[Point<f32>]),
    ) {
        let mut run = Vec::new();
        for (&x, value) in centers.iter().zip(&self.values) {
            let y = value.and_then(|v| scale.tick(&v)).filter(|v| v.is_finite());
            if let (Some(x), Some(y)) = (x, y) {
                run.push(point(x, y));
            } else {
                if run.len() >= 2 {
                    draw(&run);
                }
                run.clear();
            }
        }
        if run.len() >= 2 {
            draw(&run);
        }
    }
}

/// A candlestick chart: for each datum its open, high, low and close.
pub struct CandlestickChart<T, X, Y>
where
    T: 'static,
    X: Eq + Hash + Into<SharedString> + 'static,
    Y: PlotValue,
{
    data: Vec<T>,
    x: Option<Rc<dyn Fn(&T) -> X>>,
    /// This frame's x scale and the width it was prepared for, laid out on
    /// first read. `prepaint` starts it, so the hit test, the highlight band
    /// and the candles of one frame share it; `paint` takes it.
    frame_x_scale: Option<(Pixels, OnceCell<ScaleBand<X>>)>,
    open: Option<Rc<dyn Fn(&T) -> Y>>,
    high: Option<Rc<dyn Fn(&T) -> Y>>,
    low: Option<Rc<dyn Fn(&T) -> Y>>,
    close: Option<Rc<dyn Fn(&T) -> Y>>,
    lines: Vec<PriceLine<Y>>,
    tick_margin: usize,
    body_width_ratio: f32,
    max_band_width: Pixels,
    x_axis: bool,
    grid: bool,
    y_domain: Option<(Y, Y)>,
    axes: PointAxes,
    bullish: Option<Hsla>,
    bearish: Option<Hsla>,
    id: ElementId,
    accessibility_label: Option<SharedString>,
    interactive: bool,
    appear: ChartAppear,
    tooltip_content: TooltipContent<T>,
}

impl<T, X, Y> gpui::IntoElement for CandlestickChart<T, X, Y>
where
    T: 'static,
    X: Eq + Hash + Into<SharedString> + 'static,
    Y: PlotValue,
{
    type Element = gpui_base::plot::PlotElement<Self>;

    fn into_element(self) -> Self::Element {
        gpui_base::plot::PlotElement::new(self)
    }
}

impl<T, X, Y> CandlestickChart<T, X, Y>
where
    X: Eq + Hash + Into<SharedString> + 'static,
    Y: PlotValue,
{
    /// A chart of `data`, one datum to a candle.
    #[track_caller]
    pub fn new<I>(data: I) -> Self
    where
        I: IntoIterator<Item = T>,
    {
        Self {
            data: data.into_iter().collect(),
            x: None,
            frame_x_scale: None,
            open: None,
            high: None,
            low: None,
            close: None,
            lines: Vec::new(),
            tick_margin: 1,
            body_width_ratio: 0.8,
            max_band_width: px(MAX_BAND_WIDTH),
            x_axis: true,
            grid: true,
            y_domain: None,
            axes: PointAxes::default(),
            bullish: None,
            bearish: None,
            id: caller_id(),
            accessibility_label: None,
            interactive: true,
            appear: ChartAppear::default(),
            tooltip_content: TooltipContent::default(),
        }
    }

    /// Name this chart's [`ElementId`], replacing the default taken from the
    /// construction site.
    ///
    /// Pass one where a single construction site renders several of these
    /// charts as siblings: they share the default id, and with it one hover
    /// state and one path cache. The id must be unique among those siblings.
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
    /// The layer is the hitbox under the cursor and what it drives: a highlight
    /// band marks the hovered candle, and a tooltip shows its open, high, low and
    /// close. Turn it off for a chart that only decorates, or one an element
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

    /// Set the hover tooltip's title for a datum, instead of its x value.
    pub fn tooltip_title(mut self, title: impl Fn(&T) -> SharedString + 'static) -> Self {
        self.tooltip_content.set_title(title);
        self
    }

    /// Set the text of each tooltip row's value; the raw number by default.
    ///
    /// The closure receives the datum, the row's index and its value. Open,
    /// high, low and close are 0 to 3. Lines start at 4 in the order added.
    /// A missing line has no row and leaves later indices unchanged.
    pub fn tooltip_value(
        mut self,
        value: impl Fn(&T, usize, f64) -> SharedString + 'static,
    ) -> Self {
        self.tooltip_content.set_value(value);
        self
    }

    /// Color each tooltip row's value, such as green or red by its sign; the
    /// tooltip's text color by default.
    ///
    /// The closure receives the same arguments as
    /// [`tooltip_value`](Self::tooltip_value).
    pub fn tooltip_value_color<H>(mut self, color: impl Fn(&T, usize, f64) -> H + 'static) -> Self
    where
        H: Into<Hsla>,
    {
        self.tooltip_content.set_value_color(color);
        self
    }

    /// Draw the tooltip box's content for a datum yourself, in place of the
    /// title and rows, for a layout they cannot express such as a table.
    ///
    /// The highlight band and where the box sits stay the chart's, and
    /// [`tooltip_title`](Self::tooltip_title), [`tooltip_value`](Self::tooltip_value)
    /// and [`tooltip_value_color`](Self::tooltip_value_color) no longer apply.
    pub fn tooltip_content<E>(
        mut self,
        content: impl Fn(&T, &mut Window, &mut App) -> E + 'static,
    ) -> Self
    where
        E: IntoElement,
    {
        self.tooltip_content.set_content(content);
        self
    }

    /// How a datum gives its place along the x axis.
    pub fn x(mut self, x: impl Fn(&T) -> X + 'static) -> Self {
        self.x = Some(Rc::new(x));
        self
    }

    /// How a datum gives its opening value.
    pub fn open(mut self, open: impl Fn(&T) -> Y + 'static) -> Self {
        self.open = Some(Rc::new(open));
        self
    }

    /// How a datum gives its highest value.
    pub fn high(mut self, high: impl Fn(&T) -> Y + 'static) -> Self {
        self.high = Some(Rc::new(high));
        self
    }

    /// How a datum gives its lowest value.
    pub fn low(mut self, low: impl Fn(&T) -> Y + 'static) -> Self {
        self.low = Some(Rc::new(low));
        self
    }

    /// How a datum gives its closing value.
    pub fn close(mut self, close: impl Fn(&T) -> Y + 'static) -> Self {
        self.close = Some(Rc::new(close));
        self
    }

    /// Draw a line through the candle centers using prices supplied by the app.
    ///
    /// Call once per line. Each finite price extends the shared scale as
    /// needed and appears under `name` in the tooltip. Return `None` before
    /// a series starts or to leave a gap. Non-finite values also leave gaps.
    /// An isolated price still affects the scale and tooltip, but has no
    /// adjacent price to draw a segment to.
    pub fn line(
        mut self,
        name: impl Into<SharedString>,
        color: impl Into<Hsla>,
        value: impl Fn(&T) -> Option<Y>,
    ) -> Self {
        // Read each sample once for the scale, stroke and tooltip.
        let values = self
            .data
            .iter()
            .map(|d| value(d).filter(|v| v.to_f64().is_some_and(f64::is_finite)))
            .collect();
        self.lines.push(PriceLine {
            name: name.into(),
            color: color.into(),
            values,
        });
        self
    }

    /// How many labels along the x axis are skipped between two shown.
    pub fn tick_margin(mut self, tick_margin: usize) -> Self {
        self.tick_margin = tick_margin;
        self
    }

    /// How much of its band a candle's body fills, from 0 to 1.
    pub fn body_width_ratio(mut self, ratio: f32) -> Self {
        self.body_width_ratio = ratio;
        self
    }

    /// Keep every candle's band at most `width` wide, so a few candles across
    /// a wide chart stay narrow.
    ///
    /// Default is 30px.
    pub fn max_band_width(mut self, width: impl Into<Pixels>) -> Self {
        self.max_band_width = width.into();
        self
    }

    /// Show or hide the x-axis line and labels.
    ///
    /// Default is true.
    pub fn x_axis(mut self, x_axis: bool) -> Self {
        self.x_axis = x_axis;
        self
    }

    /// Whether lines of the value axis run behind the candles.
    pub fn grid(mut self, grid: bool) -> Self {
        self.grid = grid;
        self
    }

    /// Pin the y axis to `min..=max` instead of fitting the quotes and price
    /// lines.
    ///
    /// Keeps the 10px headroom above `max`, and clips candles and price lines
    /// to the plot area so values outside the range stop at its edge. Nothing
    /// is drawn when `min` equals `max`.
    pub fn y_domain(mut self, min: Y, max: Y) -> Self {
        self.y_domain = Some((min, max));
        self
    }

    /// Show the y axis's tick labels, one at each of the `y_tick_count` ticks.
    ///
    /// Default is false.
    pub fn y_axis(mut self, y_axis: bool) -> Self {
        self.axes.y_axis = y_axis;
        self
    }

    /// Set where the y-axis tick labels sit: in a gutter left of the plot, or
    /// inside it beside their grid lines.
    ///
    /// Default is [`AxisLabelPlacement::Outside`].
    pub fn y_axis_label_placement(mut self, placement: AxisLabelPlacement) -> Self {
        self.axes.y_axis_label_placement = placement;
        self
    }

    /// Set how many ticks the y axis carries, evenly spaced from the baseline
    /// to the top edge with both ends included.
    ///
    /// The ticks place the horizontal grid lines and the tick labels, and each
    /// label reads the value the scale puts at its height. Values below 2 are
    /// raised to 2.
    ///
    /// Default is 5.
    pub fn y_tick_count(mut self, count: usize) -> Self {
        self.axes.y_tick_count = count.max(2);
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

    /// Set the color of a candle that closed above its open.
    ///
    /// Defaults to the theme's `chart.bullish` color. Markets that read a rise
    /// as red set this and [`Self::bearish`] the other way round.
    pub fn bullish(mut self, color: impl Into<Hsla>) -> Self {
        self.bullish = Some(color.into());
        self
    }

    /// Set the color of a candle that closed at or below its open.
    ///
    /// Defaults to the theme's `chart.bearish` color.
    pub fn bearish(mut self, color: impl Into<Hsla>) -> Self {
        self.bearish = Some(color.into());
        self
    }

    fn has_quote(&self, d: &T) -> bool {
        [&self.open, &self.high, &self.low, &self.close]
            .iter()
            .all(|read| {
                read.as_ref()
                    .and_then(|f| f(d).to_f64())
                    .is_some_and(f64::is_finite)
            })
    }

    /// The candle colors, `(bullish, bearish)`, set or from the theme.
    fn candle_colors(&self, cx: &App) -> (Hsla, Hsla) {
        (
            self.bullish.unwrap_or(cx.theme().chart_bullish),
            self.bearish.unwrap_or(cx.theme().chart_bearish),
        )
    }

    /// The band scale along the x axis. Shared by `paint` and `tooltip_state` so
    /// the candles and the hover band stay aligned.
    fn x_scale(&self, bounds: Bounds<Pixels>) -> Option<ScaleBand<X>> {
        let x_fn = self.x.as_ref()?;
        if self.has_degenerate_y_domain() {
            return None;
        }
        let left = self.axes.plot_left();
        let right = bounds.size.width.as_f32().max(left);
        Some(
            ScaleBand::new(self.data.iter().map(|v| x_fn(v)), [left, right])
                .max_band_width(self.max_band_width.as_f32())
                .padding_inner(0.4)
                .padding_outer(0.2),
        )
    }

    /// Read the x scale for `bounds`: this frame's, laid out on first read,
    /// when `prepaint` prepared one at the same width, or else a fresh one.
    fn with_x_scale<R>(
        &self,
        bounds: Bounds<Pixels>,
        read: impl FnOnce(&ScaleBand<X>) -> R,
    ) -> Option<R> {
        match &self.frame_x_scale {
            Some((width, scale)) if *width == bounds.size.width => {
                if scale.get().is_none() {
                    let _ = scale.set(self.x_scale(bounds)?);
                }
                scale.get().map(read)
            }
            _ => self.x_scale(bounds).map(|x| read(&x)),
        }
    }

    /// The height of the plot area above the x-axis labels.
    fn plot_height(&self, bounds: Bounds<Pixels>) -> f32 {
        bounds.size.height.as_f32() - if self.x_axis { AXIS_GAP } else { 0. }
    }

    /// Collect the min/max bounds from all complete quotes in `self.data`.
    fn quote_prices(&self) -> Option<impl Iterator<Item = Y>> {
        let (open_fn, high_fn, low_fn, close_fn) = (
            self.open.as_ref()?,
            self.high.as_ref()?,
            self.low.as_ref()?,
            self.close.as_ref()?,
        );
        Some(quote_bounds(
            self.data
                .iter()
                .map(|d| [high_fn(d), low_fn(d), open_fn(d), close_fn(d)]),
        ))
    }

    fn y_scale_and_extent(
        &self,
        prices: impl Iterator<Item = Y>,
        height: f32,
    ) -> (ScaleLinear<Y>, Option<ValueExtent>) {
        let (top, bottom) = self.axes.y_padding;
        let mut lo: Option<(Y, f64)> = None;
        let mut hi: Option<(Y, f64)> = None;
        let mut observe = |v: Y| {
            let Some(f) = v.to_f64().filter(|f| f.is_finite()) else {
                return;
            };
            lo = Some(match lo {
                Some((cur, cur_f)) if cur_f <= f => (cur, cur_f),
                _ => (v, f),
            });
            hi = Some(match hi {
                Some((cur, cur_f)) if cur_f >= f => (cur, cur_f),
                _ => (v, f),
            });
        };

        if let Some((min, max)) = self.y_domain {
            observe(min);
            observe(max);
        } else {
            for v in prices {
                observe(v);
            }
            for line in &self.lines {
                for v in line.values.iter().flatten().copied() {
                    observe(v);
                }
            }
        }

        match (lo, hi) {
            (Some((lo_y, lo_f)), Some((hi_y, hi_f))) if lo_f < hi_f => {
                let extent = ValueExtent::new(lo_f, hi_f, height - bottom, top);
                (
                    ScaleLinear::new([lo_y, hi_y], [height - bottom, top]),
                    Some(extent),
                )
            }
            _ => (ScaleLinear::new([], [height - bottom, top]), None),
        }
    }

    fn resolve_y_scale(&self, height: f32) -> (ScaleLinear<Y>, Option<ValueExtent>) {
        if self.y_domain.is_some() {
            self.y_scale_and_extent(std::iter::empty(), height)
        } else if let Some(prices) = self.quote_prices() {
            self.y_scale_and_extent(prices, height)
        } else {
            let (top, bottom) = self.axes.y_padding;
            (ScaleLinear::new([], [height - bottom, top]), None)
        }
    }

    fn has_degenerate_y_domain(&self) -> bool {
        let Some((min, max)) = self.y_domain else {
            return false;
        };
        match (min.to_f64(), max.to_f64()) {
            (Some(a), Some(b)) if a.is_finite() && b.is_finite() => a == b,
            _ => true,
        }
    }
}

/// Keep both price bounds from complete quotes, then include any lines.
fn quote_bounds<Y: PlotValue>(quotes: impl IntoIterator<Item = [Y; 4]>) -> impl Iterator<Item = Y> {
    let mut extent: Option<(Y, Y)> = None;
    for values in quotes {
        if !values
            .iter()
            .all(|v| v.to_f64().is_some_and(f64::is_finite))
        {
            continue;
        }
        for v in values {
            extent = Some(match extent {
                None => (v, v),
                Some((lo, hi)) => (if v < lo { v } else { lo }, if v > hi { v } else { hi }),
            });
        }
    }
    extent.into_iter().flat_map(|(lo, hi)| [lo, hi])
}

impl<T, X, Y> Plot for CandlestickChart<T, X, Y>
where
    X: Eq + Hash + Into<SharedString> + 'static,
    Y: PlotValue,
{
    fn prepaint(
        &mut self,
        bounds: Bounds<Pixels>,
        window: &mut Window,
        _cx: &mut App,
    ) -> Vec<AnyElement> {
        // Measure the outside y-label gutter before the x scale is laid out
        // past it. When outside labels are off, keep prepaint lazy with no
        // data traversal.
        if self.axes.y_axis && self.axes.y_axis_label_placement == AxisLabelPlacement::Outside {
            let height = self.plot_height(bounds);
            if let Some(extent) = self.resolve_y_scale(height).1 {
                self.axes.measure_y_labels(extent, height, window);
            } else {
                self.axes.reset_y_label_gap();
            }
        }
        // Lay the scale out only when read: a frame without hover leaves it to
        // `paint`, and a prepaint that is retried does not traverse the data.
        self.frame_x_scale = Some((bounds.size.width, OnceCell::new()));
        vec![]
    }

    fn paint(&mut self, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
        let frame_x_scale = self.frame_x_scale.take();
        let (Some(x_fn), Some(open_fn), Some(high_fn), Some(low_fn), Some(close_fn)) = (
            self.x.as_ref(),
            self.open.as_ref(),
            self.high.as_ref(),
            self.low.as_ref(),
            self.close.as_ref(),
        ) else {
            return;
        };

        let height = self.plot_height(bounds);

        // X scale: the one hover laid out this frame, if it did.
        let Some(x) = frame_x_scale
            .filter(|(width, _)| *width == bounds.size.width)
            .and_then(|(_, x)| x.into_inner())
            .or_else(|| self.x_scale(bounds))
        else {
            return;
        };
        let band_width = x.band_width();

        // Y scale
        let (y, extent) = self.resolve_y_scale(height);

        // Draw X axis
        // The axis runs under the plot only, clear of a value-axis gutter, so
        // its labels shift back by the gutter the x scale already includes.
        let left = self.axes.plot_left();
        let axis_bounds = Bounds {
            origin: bounds.origin + point(px(left), px(0.)),
            size: Size::new(
                (bounds.size.width - px(left)).max(px(0.)),
                bounds.size.height,
            ),
        };
        let mut axis = PlotAxis::new().stroke(cx.theme().border);
        if self.x_axis {
            let labels = build_band_labels(
                &self.data,
                x_fn.as_ref(),
                &x,
                band_width,
                &labeled_items(self.data.len(), None, self.tick_margin),
                cx.theme().muted_foreground,
            )
            .into_iter()
            .map(|mut label| {
                label.tick -= px(left);
                label
            });
            axis = axis.x(height).x_label(labels);
        }
        axis.paint(&axis_bounds, window, cx);

        // Draw grid
        if self.grid {
            self.axes.paint_grid(bounds, height, window, cx);
        }

        // Draw candlesticks
        let (bullish, bearish) = self.candle_colors(cx);
        let origin = bounds.origin;
        let x_fn = x_fn.clone();
        let open_fn = open_fn.clone();
        let high_fn = high_fn.clone();
        let low_fn = low_fn.clone();
        let close_fn = close_fn.clone();

        let mask = self.y_domain.is_some().then(|| ContentMask {
            bounds: self.axes.plot_bounds(bounds, height),
        });
        // The candles draw in from the left under a mask.
        let reveal = reveal_mask(bounds, left, self.appear.get().progress());
        let candles = |window: &mut Window| {
            let mut centers = (!self.lines.is_empty()).then(|| vec![None; self.data.len()]);
            for (index, d) in self.data.iter().enumerate() {
                let x_tick = x.tick(&x_fn(d));
                let Some(x_tick) = x_tick else {
                    continue;
                };
                let center_x = x_tick + band_width / 2.;
                if let Some(centers) = &mut centers {
                    centers[index] = Some(center_x);
                }

                // Get OHLC values for the current data point
                let open = open_fn(d);
                let high = high_fn(d);
                let low = low_fn(d);
                let close = close_fn(d);

                // Convert values to pixel coordinates
                let open_y = y.tick(&open);
                let high_y = y.tick(&high);
                let low_y = y.tick(&low);
                let close_y = y.tick(&close);

                let (Some(open_y), Some(high_y), Some(low_y), Some(close_y)) =
                    (open_y, high_y, low_y, close_y)
                else {
                    continue;
                };

                if ![open_y, high_y, low_y, close_y]
                    .into_iter()
                    .all(f32::is_finite)
                {
                    continue;
                }

                // Determine if bullish (close > open) or bearish (close < open)
                let is_bullish = close > open;
                let color = if is_bullish { bullish } else { bearish };

                // Calculate candlestick body dimensions
                let body_width = band_width * self.body_width_ratio;
                let body_left = center_x - body_width / 2.;
                let body_right = center_x + body_width / 2.;

                // Draw wick (high to low line): a 1px quad, so no stroke to tessellate.
                let (wick_top, wick_bottom) = (high_y.min(low_y), high_y.max(low_y));
                let wick_bounds = Bounds::from_corners(
                    origin_point(px(center_x - 0.5), px(wick_top), origin),
                    origin_point(px(center_x + 0.5), px(wick_bottom), origin),
                );
                window.paint_quad(fill(wick_bounds, color));

                // Draw body (open to close rectangle)
                // For bullish: top is close, bottom is open
                // For bearish: top is open, bottom is close
                let (top, bottom) = if is_bullish {
                    (close_y, open_y)
                } else {
                    (open_y, close_y)
                };

                let body_bounds = Bounds::from_corners(
                    origin_point(px(body_left), px(top), origin),
                    origin_point(px(body_right), px(bottom), origin),
                );

                window.paint_quad(fill(body_bounds, color));
            }
            centers
        };
        // In one layer the candles share a draw order, so GPUI does not look
        // one up for each of their quads.
        window.with_content_mask(mask, |window| {
            window.with_content_mask(reveal, |window| {
                let centers = window.paint_layer(candles);
                if let Some(centers) = centers {
                    let caches = PathCaches::for_paint("candle-lines", window, cx);
                    caches.update(cx, |caches, _| {
                        let mut slot = 0;
                        for line in &self.lines {
                            line.segments(&centers, &y, |points| {
                                Line::new()
                                    .data(points.iter().copied())
                                    .x(|p| Some(p.x))
                                    .y(|p| Some(p.y))
                                    .curve(Curve::Linear)
                                    .stroke(line.color)
                                    .stroke_width(2.)
                                    .paint_cached(&bounds, caches.slot(slot), window);
                                slot += 1;
                            });
                        }
                    });
                }
            });
        });

        if let Some(extent) = extent {
            self.axes.paint_y_labels(extent, bounds, height, window, cx);
        }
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
        let x_fn = self.x.as_ref()?;
        if self.has_degenerate_y_domain() {
            return None;
        }

        // Ignore the x-axis and y-axis label gutters so hovering the labels
        // doesn't show a tooltip.
        if position.y.as_f32() > self.plot_height(bounds)
            || position.x.as_f32() < self.axes.plot_left()
        {
            return None;
        }

        self.with_x_scale(bounds, |x| {
            let index = x.nearest_index(position.x.as_f32());
            let d = self.data.get(index)?;
            if !self.has_quote(d) {
                return None;
            }
            let center = x.tick(&x_fn(d))? + x.band_width() / 2.;

            Some(TooltipState::new(
                index,
                point(px(center), position.y),
                vec![],
            ))
        })?
    }

    fn tooltip(
        &self,
        state: &TooltipState,
        cursor: Point<Pixels>,
        bounds: Bounds<Pixels>,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<AnyElement> {
        let (x_fn, open_fn, high_fn, low_fn, close_fn) = (
            self.x.as_ref()?,
            self.open.as_ref()?,
            self.high.as_ref()?,
            self.low.as_ref()?,
            self.close.as_ref()?,
        );
        let d = self.data.get(state.index)?;
        let (open, close) = (open_fn(d), close_fn(d));
        let (bullish, bearish) = self.candle_colors(cx);
        let color = if close > open { bullish } else { bearish };

        // Highlight the hovered candle with a translucent band the width of its
        // slot, which glides between candles, confined to the plot area above the
        // axis labels.
        let band_width = self.with_x_scale(bounds, ScaleBand::band_width)?;
        let cross_line = CrossLine::new(state.cross_line)
            .span(0., self.plot_height(bounds))
            .band(px(band_width));

        let tooltip = Tooltip::new(cursor, bounds.size)
            .gap(px(8.))
            .cross_line(cross_line);
        let mut tooltip = self.tooltip_content.apply(
            tooltip,
            d,
            || Some(x_fn(d).into()),
            || {
                [
                    ("Open", open),
                    ("High", high_fn(d)),
                    ("Low", low_fn(d)),
                    ("Close", close),
                ]
                .into_iter()
                .map(|(label, value)| Some((color, label.to_string().into(), value.to_f64()?)))
                .collect::<Option<Vec<_>>>()
            },
            window,
            cx,
        )?;

        if self.tooltip_content.content.is_none() {
            for (ix, line) in self.lines.iter().enumerate() {
                if let Some(value) = line.values[state.index].and_then(|v| v.to_f64()) {
                    tooltip = self.tooltip_content.row(
                        tooltip,
                        d,
                        4 + ix,
                        (line.color, line.name.clone(), value),
                    );
                }
            }
        }
        Some(tooltip.into_any_element())
    }
}
