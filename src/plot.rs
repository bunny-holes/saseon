//! The plot the charts draw on: the behaviour layer's scales, shapes, axes, grids, labels and hover, the tooltip over
//! the datum under the pointer, and [`PlotColors`], which saseon sets from its theme.

/// GPUI Kit's derive: makes a type that implements [`Plot`] an element, drawn in a [`PlotElement`].
pub use saseon_component_macros::IntoPlot;
pub use saseon_kit::plot::*;

use gpui_base::motion::Transition;

use crate::motion::Pace;
use crate::theme::{Role, Shade, Theme};

/// The colours the charts draw in, from `theme`: the series in the signal, the ink, then the scheme's success,
/// warning and muted ink; candles in success and error; the axes, the grid and the tooltip's edge in the hairline; the
/// tooltip on the panel.
pub fn colors(theme: &Theme) -> PlotColors {
    let mut colors = PlotColors::default();
    colors.background = theme.panel();
    colors.border = theme.hair();
    colors.foreground = theme.ink();
    colors.muted_foreground = theme.muted();
    colors.popover = theme.panel();
    colors.popover_foreground = theme.ink();
    colors.chart_1 = theme.signal();
    colors.chart_2 = theme.ink();
    colors.chart_3 = theme.pair(Role::Success, Shade::S700, Shade::S400);
    colors.chart_4 = theme.pair(Role::Warning, Shade::S700, Shade::S400);
    colors.chart_5 = theme.muted();
    colors.chart_bullish = theme.pair(Role::Success, Shade::S700, Shade::S400);
    colors.chart_bearish = theme.pair(Role::Error, Shade::S700, Shade::S400);
    colors.chart_grid = theme.hair();
    colors
}

/// How the charts move: the data comes in at [`Pace::Slide`], and the hover fades in and out and follows the pointer at
/// [`Pace::Answer`], along [`crate::motion::standard`]. Still while the system reduces motion.
pub(crate) fn motion() -> gpui_base::PlotTheme {
    let fast = Pace::Answer.duration();
    gpui_base::PlotTheme::new().with_motion(
        PlotMotion::default()
            .with_pointer(gpui_base::Spring::new(fast).with_epsilon(0.1))
            .with_enter(Transition::new(fast).ease(crate::motion::standard))
            .with_exit(Transition::new(fast).ease(crate::motion::standard))
            .with_appear(Transition::new(Pace::Slide.duration()).ease(crate::motion::standard)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test::{self, Need, Pair};
    use crate::theme::{Scheme, ThemeMode};

    /// GPUI Kit's derive: a plot of the app's own, which paints a square of the ink, is an element.
    mod derive {
        use gpui::{
            App, Bounds, Context, InteractiveElement as _, IntoElement, ParentElement as _, Pixels,
            Render, Styled as _, Window, div, px,
        };

        use crate::plot::{IntoPlot, Plot};
        use crate::theme::ActiveTheme as _;

        #[derive(IntoPlot)]
        struct Square;

        impl Plot for Square {
            fn paint(&mut self, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
                window.paint_quad(gpui::fill(bounds, cx.theme().ink()));
            }
        }

        struct Probe;

        impl Probe {
            fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
                Self
            }
        }

        impl Render for Probe {
            fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
                div().p(px(8.)).size_full().bg(cx.theme().ground()).child(
                    div()
                        .debug_selector(|| "square".into())
                        .size(px(24.))
                        .child(Square),
                )
            }
        }

        crate::test::states!(Probe::new, (40., 40.), ["square"]);
    }

    /// Each mark a chart draws on the panel, with the contrast a graphic needs, in every scheme and look.
    #[test]
    fn every_series_stands_out_from_the_panel() {
        for scheme in Scheme::ALL {
            for (look, name) in [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")] {
                let theme = Theme::new(scheme, look);
                let colors = colors(&theme);
                let on_panel = |what, color| Pair::new(what, color, theme.panel(), Need::Graphic);
                let pairs = [
                    on_panel("chart_1 on panel: the first series", colors.chart_1),
                    on_panel(
                        "chart_2 on panel: the second series, a chart's own colour",
                        colors.chart_2,
                    ),
                    on_panel("chart_3 on panel: the third series", colors.chart_3),
                    on_panel("chart_4 on panel: the fourth series", colors.chart_4),
                    on_panel("chart_5 on panel: the fifth series", colors.chart_5),
                    on_panel(
                        "chart_bullish on panel: a candle that closes higher",
                        colors.chart_bullish,
                    ),
                    on_panel(
                        "chart_bearish on panel: a candle that closes lower",
                        colors.chart_bearish,
                    ),
                    Pair::new(
                        "muted_foreground on panel: an axis's words",
                        colors.muted_foreground,
                        theme.panel(),
                        Need::Text,
                    ),
                ];
                insta::assert_snapshot!(
                    format!("chart_contrast_{}_{name}", scheme.name()),
                    test::contrast_table(&pairs)
                );
                let under: Vec<&str> = pairs
                    .iter()
                    .filter(|pair| !pair.passes())
                    .map(Pair::what)
                    .collect();
                assert!(under.is_empty(), "{} {name}: {under:?}", scheme.name());
            }
        }
    }
}
