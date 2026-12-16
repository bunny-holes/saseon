//! The examples of [`LineChart`].

use gpui::{AnyElement, Context, IntoElement, ParentElement as _, Styled as _, div, px};
use saseon::ActiveTheme as _;
use saseon::chart::LineChart;
use saseon::space::Space;
use saseon::styled::ThemeStyled as _;
use saseon::theme::Fill;

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 3] = ["line-chart", "filling", "fitted"];

/// The keys the page lists: none, as a chart takes no focus and does not answer the pointer; the test below shows it.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 0] = [];

pub(super) fn draw(example: &str, _: &Demo, cx: &Context<Demo>) -> AnyElement {
    match example {
        "filling" => filling(cx).into_any_element(),
        "fitted" => fitted(cx).into_any_element(),
        _ => line_chart(cx).into_any_element(),
    }
}

/// A connection's last forty round trips in milliseconds, oldest first.
const ROUND_TRIPS: [f32; 40] = [
    3.2, 3.4, 3.1, 3.6, 4.0, 3.8, 3.3, 3.5, 5.2, 7.9, 6.1, 4.4, 3.9, 3.6, 3.4, 3.7, 3.5, 3.2, 3.3,
    3.6, 4.1, 4.8, 4.2, 3.9, 3.5, 3.4, 3.8, 12.0, 8.4, 5.0, 4.1, 3.7, 3.6, 3.4, 3.5, 3.3, 3.6, 3.9,
    4.2, 4.0,
];

/// A copy's speed in MB/s, a reading a second, oldest first.
const SPEEDS: [f32; 12] = [1.2, 2.4, 3.1, 2.8, 4.6, 5.2, 4.9, 6.3, 5.8, 7.1, 6.4, 7.8];

/// A box on the panel, which a chart's line is made to stand on.
fn panel(cx: &Context<Demo>) -> gpui::Div {
    let theme = *cx.theme();
    div().pad(Space::Inset).fill(Fill::Panel, &theme)
}

fn line_chart(cx: &Context<Demo>) -> impl IntoElement {
    panel(cx).child(
        div().w(px(96.)).h(px(20.)).child(
            LineChart::new(ROUND_TRIPS)
                .y_domain(0., 10.)
                .point_count(40)
                .accessibility_label("Latency, last 4 ms"),
        ),
    )
}

fn filling(cx: &Context<Demo>) -> impl IntoElement {
    panel(cx).child(
        div().w(px(96.)).h(px(20.)).child(
            LineChart::new(ROUND_TRIPS[..9].iter().copied())
                .y_domain(0., 10.)
                .point_count(40)
                .accessibility_label("Latency, last 5 ms"),
        ),
    )
}

fn fitted(cx: &Context<Demo>) -> impl IntoElement {
    panel(cx).child(
        div()
            .w(px(96.))
            .h(px(20.))
            .child(LineChart::new(SPEEDS).accessibility_label("Copy speed, last 7.8 MB/s")),
    )
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;

    use super::super::Part;
    use super::super::tests::{line, open, reaches_nothing};

    #[gpui::test]
    fn a_chart_takes_no_focus(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::LineChart, "line-chart");
        assert!(reaches_nothing(&mut window));
    }

    #[gpui::test]
    fn a_chart_is_read_as_one_image_by_its_name(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::LineChart, "line-chart");
        assert_eq!(
            line(&mut window, "Latency, last 4 ms").trim(),
            "Image \"Latency, last 4 ms\""
        );
    }
}
