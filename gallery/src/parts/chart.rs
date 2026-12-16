//! The examples of the charts.

use gpui::{AnyElement, Context, Hsla, IntoElement, ParentElement as _, Styled as _, div, px};
use saseon::ActiveTheme as _;
use saseon::chart::{AreaChart, BarChart, CandlestickChart, LineChart, PieChart, RadarChart};
use saseon::plot::PlotColors;

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 6] = ["line", "area", "bar", "pie", "radar", "candlestick"];

/// The keys the page lists: none, as a chart takes no focus; the pointer shows a datum's tooltip.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 0] = [];

/// A month: what was sold in it, and the day's open, high, low and close of a price.
struct Month {
    name: &'static str,
    sold: f64,
    price: [f64; 4],
}

const fn month(name: &'static str, sold: f64, price: [f64; 4]) -> Month {
    Month { name, sold, price }
}

const MONTHS: [Month; 6] = [
    month("Jan", 186., [40., 46., 38., 44.]),
    month("Feb", 305., [44., 52., 43., 50.]),
    month("Mar", 237., [50., 51., 41., 42.]),
    month("Apr", 73., [42., 45., 36., 38.]),
    month("May", 209., [38., 47., 37., 46.]),
    month("Jun", 214., [46., 55., 45., 53.]),
];

/// The colours of the series, in their order, as saseon sets them from the theme.
fn series(colors: &PlotColors) -> [Hsla; 5] {
    [
        colors.chart_1,
        colors.chart_2,
        colors.chart_3,
        colors.chart_4,
        colors.chart_5,
    ]
}

pub(super) fn draw(example: &str, _: &Demo, cx: &Context<Demo>) -> AnyElement {
    let chart = match example {
        "area" => AreaChart::new(MONTHS)
            .x(|month| month.name)
            .y(|month| month.sold)
            .into_any_element(),
        "bar" => BarChart::new(MONTHS)
            .band(|month| month.name)
            .value(|month| month.sold)
            .label(|month| month.sold.to_string())
            .into_any_element(),
        "pie" => {
            let colors = series(&saseon::plot::colors(cx.theme()));
            PieChart::new(
                MONTHS
                    .iter()
                    .enumerate()
                    .map(|(at, month)| (at, month.sold)),
            )
            .value(|(_, sold)| *sold as f32)
            .color(move |(at, _)| colors[at % colors.len()])
            .inner_radius_ratio(0.6)
            .pad_angle(0.02)
            .into_any_element()
        }
        "radar" => RadarChart::new(MONTHS)
            .value(|month| month.sold)
            .label(|month| month.name)
            .into_any_element(),
        "candlestick" => CandlestickChart::new(MONTHS)
            .x(|month| month.name)
            .open(|month| month.price[0])
            .high(|month| month.price[1])
            .low(|month| month.price[2])
            .close(|month| month.price[3])
            .into_any_element(),
        _ => LineChart::new(MONTHS)
            .x(|month| month.name)
            .y(|month| month.sold)
            .dot()
            .into_any_element(),
    };
    div()
        .w(px(360.))
        .h(px(220.))
        .p(px(12.))
        .bg(cx.theme().panel())
        .child(chart)
        .into_any_element()
}
