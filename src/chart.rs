//! GPUI Kit's charts, taken into `saseon-kit` and drawn in saseon's colours: [`LineChart`], [`AreaChart`],
//! [`BarChart`], [`PieChart`], [`RadarChart`], [`RadialBarChart`], [`ScatterChart`], [`CandlestickChart`] and [`SankeyChart`], each a builder over the app's
//! data, with an axis, a grid and a tooltip over the datum under the pointer.
//!
//! The colours are [`crate::plot::PlotColors`], which [`crate::init`] sets from the theme and keeps in step with it:
//! a chart given no colour draws in the ink, a pie's slices too, parted by lines of the panel; an app that colours its
//! series takes them from `PlotColors` (the signal, the ink, the scheme's success and warning, then the muted ink) or
//! from its own theme.

pub use saseon_kit::chart::*;

#[cfg(test)]
mod tests {
    use gpui::{
        Context, InteractiveElement as _, IntoElement, ParentElement as _, Render, Styled as _,
        Window, div, px,
    };

    use super::*;
    use crate::ActiveTheme as _;

    /// A month and what was sold in it.
    struct Month(&'static str, f64);

    const MONTHS: [Month; 6] = [
        Month("Jan", 186.),
        Month("Feb", 305.),
        Month("Mar", 237.),
        Month("Apr", 73.),
        Month("May", 209.),
        Month("Jun", 214.),
    ];

    struct Probe;

    fn cell(name: &'static str, chart: impl IntoElement) -> impl IntoElement {
        div()
            .debug_selector(move || name.to_owned())
            .w(px(200.))
            .h(px(140.))
            .child(chart)
    }

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .p(px(8.))
                .bg(cx.theme().panel())
                .flex()
                .flex_wrap()
                .gap(px(8.))
                .child(cell(
                    "line",
                    LineChart::new(MONTHS)
                        .x(|month| month.0)
                        .y(|month| month.1)
                        .dot()
                        .appear(false),
                ))
                .child(cell(
                    "bar",
                    BarChart::new(MONTHS)
                        .band(|month| month.0)
                        .value(|month| month.1)
                        .appear(false),
                ))
                .child(cell(
                    "area",
                    AreaChart::new(MONTHS)
                        .x(|month| month.0)
                        .y(|month| month.1)
                        .appear(false),
                ))
                .child(cell(
                    "pie",
                    PieChart::new(MONTHS)
                        .value(|month| month.1 as f32)
                        .inner_radius(30.)
                        .outer_radius(60.)
                        .appear(false),
                ))
        }
    }

    crate::test::states!(|_, _| Probe, (440., 320.), ["line", "bar", "area", "pie"]);
}
