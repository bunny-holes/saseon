// SPDX-FileCopyrightText: 2024-2026 Longbridge <https://longbridge.com>
// SPDX-FileCopyrightText: 2026 Saseon Devs
// SPDX-License-Identifier: Apache-2.0
//
// Taken from longbridge/gpui-kit v1.2.0 (418ca938), crates/component/src/chart/radial_bar_chart.rs.
// Changed by saseon: the colours are `crate::plot::PlotColors`, which the design layer sets from its theme, in place of
// Kit's theme; the `IntoPlot` derive is written out; Kit's tests, which need Kit's `init`, are left out.

use std::{f32::consts::TAU, hash::Hash, rc::Rc};

use gpui::{
    AnyElement, App, Bounds, ElementId, Hsla, IntoElement, Pixels, Point, SharedString, Window,
    point, px,
};

use super::{ChartAppear, caller_id};
use crate::{
    ActiveTheme,
    plot::{
        PathCaches, Plot, PlotAppear,
        scale::{PlotValue, Scale, ScaleBand},
        shape::{Arc, ArcData},
        tooltip::{PlotHover, Tooltip, TooltipState},
    },
};

/// The default inner radius, as a share of the outer one: a hole wide enough
/// that the innermost bar still reads as a bar.
const DEFAULT_INNER_RATIO: f32 = 0.3;

/// The gap between two bars, as a share of the distance between their starts.
const BAR_GAP: f32 = 0.2;

/// Opacity of the track, relative to its bar's color.
const TRACK_OPACITY: f32 = 0.2;

/// How much the bars other than the hovered one fade, as a share of their opacity.
const HOVER_DIM: f32 = 0.45;

/// The hover a radial bar chart paints, sampled once per frame in [`Plot::hover`].
#[derive(Clone, Copy)]
struct RadialBarHover {
    /// The index the hover has glided to, between two bars while it moves.
    index: f32,
    /// How far the hover has faded in.
    focus: f32,
}

/// A radial bar chart.
///
/// Each datum is one bar, bent around a shared center: the first datum is the
/// innermost ring, and a bar's length is its value's share of
/// [`RadialBarChart::max_value`].
pub struct RadialBarChart<T, Y>
where
    T: 'static,
    Y: PlotValue,
{
    data: Vec<T>,
    value: Option<Rc<dyn Fn(&T) -> Y>>,
    max_value: Option<Y>,
    color: Option<Rc<dyn Fn(&T) -> Hsla>>,
    inner_radius: Option<f32>,
    outer_radius: Option<f32>,
    start_angle: f32,
    end_angle: f32,
    track: bool,
    tooltip_name: Option<Rc<dyn Fn(&T) -> SharedString>>,
    tooltip_value: Option<Rc<dyn Fn(&T, f64) -> SharedString>>,
    id: ElementId,
    accessibility_label: Option<SharedString>,
    interactive: bool,
    appear: ChartAppear,
    hover: Option<RadialBarHover>,
}

impl<T, Y> RadialBarChart<T, Y>
where
    Y: PlotValue,
{
    /// Start a chart with one bar per datum, from the inside out.
    #[track_caller]
    pub fn new<I>(data: I) -> Self
    where
        I: IntoIterator<Item = T>,
    {
        Self {
            data: data.into_iter().collect(),
            value: None,
            max_value: None,
            color: None,
            inner_radius: None,
            outer_radius: None,
            start_angle: 0.,
            end_angle: TAU,
            track: true,
            tooltip_name: None,
            tooltip_value: None,
            id: caller_id(),
            accessibility_label: None,
            interactive: true,
            appear: ChartAppear::default(),
            hover: None,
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
    /// The layer is the hitbox under the cursor and what it drives: the other
    /// bars fade behind the hovered one, and a tooltip shows its value. Turn it
    /// off for a chart that only decorates, or one an element above it wants
    /// the cursor for: without a hitbox it neither answers the mouse nor takes
    /// the hover from what sits over it.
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

    /// Set the value each bar's length stands for.
    ///
    /// Zero, a negative value, and one that is not finite draw no bar, only
    /// its track.
    pub fn value(mut self, value: impl Fn(&T) -> Y + 'static) -> Self {
        self.value = Some(Rc::new(value));
        self
    }

    /// Set the value a bar reaches the end angle at; a larger one stops there.
    ///
    /// Defaults to the largest value in the data.
    pub fn max_value(mut self, max_value: Y) -> Self {
        self.max_value = Some(max_value);
        self
    }

    /// Set the color of each bar (defaults to `cx.theme().chart_2`).
    ///
    /// The track takes the same color, fainter.
    pub fn color<H>(mut self, color: impl Fn(&T) -> H + 'static) -> Self
    where
        H: Into<Hsla> + 'static,
    {
        self.color = Some(Rc::new(move |d| color(d).into()));
        self
    }

    /// Set the radius the innermost bar starts at, in pixels.
    ///
    /// Defaults to 30% of the outer radius.
    pub fn inner_radius(mut self, inner_radius: f32) -> Self {
        self.inner_radius = Some(inner_radius);
        self
    }

    /// Set the radius the outermost bar ends at, in pixels.
    ///
    /// Defaults to 40% of the bounds height.
    pub fn outer_radius(mut self, outer_radius: f32) -> Self {
        self.outer_radius = Some(outer_radius);
        self
    }

    /// Set the angle every bar starts at, in radians clockwise from 12 o'clock.
    ///
    /// Defaults to `0.`.
    pub fn start_angle(mut self, start_angle: f32) -> Self {
        self.start_angle = start_angle;
        self
    }

    /// Set the angle a full bar ends at, in radians clockwise from 12 o'clock.
    ///
    /// Defaults to a full turn. Bars run clockwise for at most one turn, so a
    /// half gauge over the top goes from `-FRAC_PI_2` to `FRAC_PI_2`.
    pub fn end_angle(mut self, end_angle: f32) -> Self {
        self.end_angle = end_angle;
        self
    }

    /// Show or hide the track behind each bar, which marks its full length.
    ///
    /// Default is true.
    pub fn track(mut self, track: bool) -> Self {
        self.track = track;
        self
    }

    /// Name the bar under the cursor in the hover tooltip's row, beside its
    /// value. Unset, the row carries no name at all.
    pub fn tooltip_name(mut self, name: impl Fn(&T) -> SharedString + 'static) -> Self {
        self.tooltip_name = Some(Rc::new(name));
        self
    }

    /// Set the text of the hover tooltip's row; the raw number by default.
    ///
    /// The closure receives the datum and the value `value` returned for it.
    pub fn tooltip_value(mut self, value: impl Fn(&T, f64) -> SharedString + 'static) -> Self {
        self.tooltip_value = Some(Rc::new(value));
        self
    }

    /// The radii the bars are laid out between, as `(inner, outer)`.
    fn radii(&self, bounds: &Bounds<Pixels>) -> (f32, f32) {
        let outer = self
            .outer_radius
            .unwrap_or(bounds.size.height.as_f32() * 0.4)
            .max(0.);
        let inner = self
            .inner_radius
            .unwrap_or(outer * DEFAULT_INNER_RATIO)
            .max(0.)
            .min(outer);
        (inner, outer)
    }

    /// The band each datum's bar takes between the `(inner, outer)` radii, by
    /// index. Shared by `paint` and `tooltip_state` so the two stay in sync.
    fn band_scale(&self, (inner, outer): (f32, f32)) -> ScaleBand<usize> {
        // A gap has no second bar to clear when there is only one, which then
        // takes the radii it was given.
        let gap = if self.data.len() > 1 { BAR_GAP } else { 0. };
        ScaleBand::new(0..self.data.len(), [inner, outer]).padding_inner(gap)
    }

    /// The angle a full bar spans: up to one turn, and none when the angles
    /// run backwards or are not numbers.
    fn sweep(&self) -> f32 {
        let sweep = self.end_angle - self.start_angle;
        if sweep > 0. { sweep.min(TAU) } else { 0. }
    }

    /// The arc of bar `ix`, `sweep` long from the start angle.
    fn arc(&self, ix: usize, sweep: f32) -> ArcData<'static, ()> {
        ArcData::new(&(), ix, 0., self.start_angle, self.start_angle + sweep)
    }

    /// The value of datum `ix`, or `None` when it has no finite one.
    fn finite_value(&self, ix: usize) -> Option<f64> {
        let value_fn = self.value.as_ref()?;
        let value = value_fn(self.data.get(ix)?).to_f64()?;
        value.is_finite().then_some(value)
    }

    /// The value a full bar stands for: the set one, or the largest finite one.
    fn resolve_max_value(&self) -> f64 {
        match self.max_value {
            Some(max_value) => max_value.to_f64().unwrap_or(0.),
            None => (0..self.data.len())
                .filter_map(|ix| self.finite_value(ix))
                .fold(0., f64::max),
        }
    }

    /// The share of the sweep the bar of datum `ix` fills, `0..=1`.
    fn share(&self, ix: usize, max_value: f64) -> f32 {
        match self.finite_value(ix) {
            Some(value) if max_value.is_finite() && max_value > 0. => {
                (value / max_value).clamp(0., 1.) as f32
            }
            _ => 0.,
        }
    }

    /// The bar under the cursor at `position`, or `None` when it is off the
    /// bars or on one without a finite value.
    ///
    /// Hit-tests the whole length of the bars, not only the filled part, so a
    /// short bar is as easy to reach as a long one. The gap between two bars
    /// belongs to the nearer one.
    fn hovered_index(&self, position: Point<Pixels>, bounds: Bounds<Pixels>) -> Option<usize> {
        let (inner, outer) = self.radii(&bounds);
        let position = point(position.x.as_f32(), position.y.as_f32());
        let ring = Arc::new().inner_radius(inner).outer_radius(outer);
        if !ring.contains(&self.arc(0, self.sweep()), position, &bounds) {
            return None;
        }

        let dx = position.x - bounds.size.width.as_f32() / 2.;
        let dy = position.y - bounds.size.height.as_f32() / 2.;
        let index = self.band_scale((inner, outer)).nearest_index(dx.hypot(dy));
        self.finite_value(index).map(|_| index)
    }

    /// The color of a bar: the per-datum one, or the theme's.
    fn bar_color(&self, datum: &T, cx: &App) -> Hsla {
        match self.color.as_ref() {
            Some(color_fn) => color_fn(datum),
            None => cx.theme().chart_2,
        }
    }

    /// The opacity of bar `ix` this frame: the hovered bar keeps its color and
    /// the others fade by their distance from where the hover has glided to.
    fn emphasis(&self, ix: usize) -> f32 {
        let Some(hover) = self.hover else {
            return 1.;
        };
        let distance = (ix as f32 - hover.index).abs().min(1.);
        1. - HOVER_DIM * hover.focus * distance
    }
}

impl<T, Y> gpui::IntoElement for RadialBarChart<T, Y>
where
    Y: PlotValue,
{
    type Element = gpui_base::plot::PlotElement<Self>;

    fn into_element(self) -> Self::Element {
        gpui_base::plot::PlotElement::new(self)
    }
}

impl<T, Y> Plot for RadialBarChart<T, Y>
where
    Y: PlotValue,
{
    fn paint(&mut self, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
        if self.value.is_none() {
            return;
        }

        let scale = self.band_scale(self.radii(&bounds));
        let width = scale.band_width();
        let sweep = self.sweep();
        let max_value = self.resolve_max_value();
        // Every bar grows out of the start angle together as the chart appears.
        let appear = self.appear.get().progress();

        let caches = PathCaches::for_paint("bars", window, cx);
        for (ix, d) in self.data.iter().enumerate() {
            let Some(inner_radius) = scale.tick(&ix) else {
                continue;
            };
            let shape = Arc::new()
                .inner_radius(inner_radius)
                .outer_radius(inner_radius + width);
            let color = self.bar_color(d, cx);
            let track = self.arc(ix, sweep);
            let bar = self.arc(ix, sweep * self.share(ix, max_value) * appear);

            caches.update(cx, |caches, _| {
                let (track_cache, bar_cache) = caches.slot_pair(ix);
                if self.track {
                    let color = color.opacity(TRACK_OPACITY);
                    shape.paint_cached(&track, color, &bounds, track_cache, window);
                }
                let color = color.opacity(self.emphasis(ix));
                shape.paint_cached(&bar, color, &bounds, bar_cache, window);
            });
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
        let index = self.hovered_index(position, bounds)?;
        Some(TooltipState::new(index, position, vec![]))
    }

    fn hover(&mut self, hover: Option<&PlotHover>, window: &mut Window, cx: &mut App) {
        self.hover = hover.map(|hover| {
            // Glide over the index rather than a radius, which needs the bounds;
            // the focus hands over from bar to bar all the same.
            let target = px(hover.state().index as f32);
            let index = hover.glide(("radial-bar-chart", "bar"), target, window, cx);
            RadialBarHover {
                index: index.as_f32(),
                focus: hover.progress(),
            }
        });
    }

    fn tooltip(
        &self,
        state: &TooltipState,
        cursor: Point<Pixels>,
        bounds: Bounds<Pixels>,
        _window: &mut Window,
        cx: &mut App,
    ) -> Option<AnyElement> {
        let d = self.data.get(state.index)?;
        let value = self.finite_value(state.index)?;
        let name = match self.tooltip_name.as_ref() {
            Some(tooltip_name) => tooltip_name(d),
            None => SharedString::default(),
        };
        let value_text = match self.tooltip_value.as_ref() {
            Some(tooltip_value) => tooltip_value(d, value),
            None => format!("{value}").into(),
        };

        Some(
            // Follow the cursor; the bar that keeps its color marks the datum.
            Tooltip::new(cursor, bounds.size)
                .gap(px(8.))
                .row(self.bar_color(d, cx), name, value_text)
                .into_any_element(),
        )
    }
}
