//! The examples of [`Meter`].

use saseon::Sizable as _;
use saseon::component::Size;
use saseon::meter::Meter;
use saseon::readout::Readout;
use saseon::space::Space;
use saseon::styled::ThemeStyled as _;
use saseon::{AnyElement, Context, IntoElement, ParentElement as _, Styled as _, div, px};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 4] = ["meter", "limit", "range", "sizes"];

/// The keys the page lists: none, as a meter takes no focus; the test below shows it.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 0] = [];

pub(super) fn draw(example: &str, _: &Demo, _: &Context<Demo>) -> AnyElement {
    match example {
        "limit" => limit().into_any_element(),
        "range" => range().into_any_element(),
        "sizes" => sizes().into_any_element(),
        _ => meter().into_any_element(),
    }
}

fn meter() -> impl IntoElement {
    div().w_full().max_w(px(420.)).child(
        Meter::new("charge")
            .accessibility_label("Charge")
            .value(62.)
            .value_text("62%"),
    )
}

fn limit() -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap_by(Space::Section)
        .w_full()
        .max_w(px(420.))
        .child(
            Meter::new("before")
                .accessibility_label("Load")
                .value(54.)
                .limit(80.)
                .value_text("54%"),
        )
        .child(
            Meter::new("past")
                .accessibility_label("Load")
                .value(91.)
                .limit(80.)
                .value_text("91%, over the limit"),
        )
}

fn range() -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap_by(Space::Near)
        .w_full()
        .max_w(px(420.))
        .child(
            Readout::new("signal")
                .label("Signal")
                .value("\u{2212}52")
                .unit("dBm")
                .widest("\u{2212}00"),
        )
        .child(
            Meter::new("signal-meter")
                .accessibility_label("Signal")
                .range(-90., -30.)
                .value(-52.)
                .value_text("-52 dBm"),
        )
}

fn sizes() -> impl IntoElement {
    let sizes = [
        ("x-small", Size::XSmall),
        ("small", Size::Small),
        ("medium", Size::Medium),
        ("large", Size::Large),
    ];
    div()
        .flex()
        .flex_col()
        .gap_by(Space::Inset)
        .w_full()
        .max_w(px(420.))
        .children(sizes.map(|(id, size)| {
            Meter::new(id)
                .accessibility_label("Charge")
                .value(62.)
                .limit(85.)
                .value_text("62%")
                .with_size(size)
        }))
}

#[cfg(test)]
mod tests {
    use saseon::TestAppContext;

    use super::super::Part;
    use super::super::tests::{open, reaches_nothing};

    #[saseon::test]
    fn a_meter_takes_no_focus(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::Meter, "meter");
        assert!(reaches_nothing(&mut window));
    }
}
