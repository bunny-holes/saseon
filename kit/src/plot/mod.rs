// SPDX-FileCopyrightText: 2024-2026 Longbridge <https://longbridge.com>
// SPDX-FileCopyrightText: 2026 Saseon Devs
// SPDX-License-Identifier: Apache-2.0
//
// Taken from longbridge/gpui-kit v1.0.0 (9c586e3a), crates/component/src/plot/mod.rs.
// Changed by saseon: the colours the charts draw in are `PlotColors`, a global the design layer sets from its own
// theme, in place of GPUI Kit's theme; the `IntoPlot` derive is written out in each chart, as saseon depends on no Kit
// macro crate.

//! Plotting for the charts: the behaviour layer's scales, shapes, axes, grids, labels, [`Plot`] and [`PlotElement`],
//! with the [`tooltip`] overlay and the colours the charts draw in.

pub use gpui_base::plot::*;

use gpui::{App, Global, Hsla, Pixels, px};
use gpui_base::Spring;

/// The overlay a chart shows over the datum under the pointer.
pub mod tooltip;

/// The colours and the shape the charts draw in, which the design layer sets from its theme.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct PlotColors {
    /// What the charts are drawn on: a slice's edge and a hover dot's ring.
    pub background: Hsla,
    /// The axes' lines and a tooltip's edge.
    pub border: Hsla,
    /// The words of a tooltip's title and the crosshair, faintly.
    pub foreground: Hsla,
    /// The axes' words and a tooltip's labels.
    pub muted_foreground: Hsla,
    /// The tooltip's box.
    pub popover: Hsla,
    /// The tooltip's words.
    pub popover_foreground: Hsla,
    /// The first series.
    pub chart_1: Hsla,
    /// The second series, and a chart's colour when it is given none.
    pub chart_2: Hsla,
    /// The third series.
    pub chart_3: Hsla,
    /// The fourth series.
    pub chart_4: Hsla,
    /// The fifth series.
    pub chart_5: Hsla,
    /// A candle that closes higher.
    pub chart_bullish: Hsla,
    /// A candle that closes lower.
    pub chart_bearish: Hsla,
    /// The grid's lines.
    pub chart_grid: Hsla,
    /// The corners of a tooltip's swatch.
    pub radius: Pixels,
    /// The spring a pie's slice rises with under the pointer.
    pub spring_control: Spring,
}

impl Default for PlotColors {
    fn default() -> Self {
        let grey = |l| gpui::hsla(0., 0., l, 1.);
        Self {
            background: grey(1.),
            border: grey(0.85),
            foreground: grey(0.1),
            muted_foreground: grey(0.45),
            popover: grey(1.),
            popover_foreground: grey(0.1),
            chart_1: grey(0.2),
            chart_2: grey(0.35),
            chart_3: grey(0.5),
            chart_4: grey(0.65),
            chart_5: grey(0.8),
            chart_bullish: grey(0.3),
            chart_bearish: grey(0.6),
            chart_grid: grey(0.9),
            radius: px(0.),
            spring_control: Spring::new(std::time::Duration::from_millis(180)),
        }
    }
}

impl Global for PlotColors {}

/// The charts' colours as the app has them: those the design layer set, or greys until it does.
pub(crate) trait ActiveTheme {
    fn theme(&self) -> &PlotColors;
}

static GREYS: std::sync::LazyLock<PlotColors> = std::sync::LazyLock::new(PlotColors::default);

impl ActiveTheme for App {
    fn theme(&self) -> &PlotColors {
        self.try_global::<PlotColors>().unwrap_or(&GREYS)
    }
}
