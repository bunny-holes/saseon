//! The examples of [`Readout`].

use saseon::Sizable as _;
use saseon::component::Size;
use saseon::readout::Readout;
use saseon::space::Space;
use saseon::styled::ThemeStyled as _;
use saseon::text::Step;
use saseon::{AnyElement, Context, IntoElement, ParentElement as _, Styled as _, div, px};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 5] = ["readout", "code", "stale", "sizes", "in-a-row"];

/// The keys the page lists: none, as a value takes no focus; the test below shows it.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 0] = [];

pub(super) fn draw(example: &str, _: &Demo, _: &Context<Demo>) -> AnyElement {
    match example {
        "code" => code().into_any_element(),
        "stale" => stale().into_any_element(),
        "sizes" => sizes().into_any_element(),
        "in-a-row" => in_a_row().into_any_element(),
        _ => readout().into_any_element(),
    }
}

fn readout() -> impl IntoElement {
    div()
        .flex()
        .gap_by(Space::Wide)
        .child(
            Readout::new("latency")
                .label("Latency")
                .value("7.2")
                .unit("ms")
                .widest("100.0"),
        )
        .child(
            Readout::new("load")
                .label("Load")
                .value("98")
                .unit("%")
                .widest("100"),
        )
        .child(
            Readout::new("temperature")
                .label("Temperature")
                .value("\u{2212}12")
                .unit("\u{b0}C")
                .widest("\u{2212}00"),
        )
}

fn code() -> impl IntoElement {
    Readout::new("code")
        .label("Pairing code")
        .value("482913")
        .grouped(3)
        .with_size(Size::Large)
}

fn stale() -> impl IntoElement {
    div()
        .flex()
        .gap_by(Space::Wide)
        .child(
            Readout::new("old")
                .label("Latency")
                .value("12")
                .unit("ms")
                .stale("2 min ago"),
        )
        .child(Readout::new("unknown").label("Load"))
}

fn sizes() -> impl IntoElement {
    let sizes = [
        ("small", Size::Small),
        ("medium", Size::Medium),
        ("large", Size::Large),
    ];
    div()
        .flex()
        .items_end()
        .gap_by(Space::Wide)
        .children(sizes.map(|(id, size)| {
            Readout::new(id)
                .label("Latency")
                .value("5")
                .unit("ms")
                .with_size(size)
        }))
}

fn in_a_row() -> impl IntoElement {
    let rows = [("desk-pc", "3"), ("kiosk", "14"), ("surface", "105")];
    div()
        .flex()
        .flex_col()
        .gap_by(Space::Near)
        .w_full()
        .max_w(px(300.))
        .children(rows.map(|(name, latency)| {
            div()
                .flex()
                .items_center()
                .child(div().flex_1().step(Step::Name).child(name))
                .child(
                    Readout::new(name)
                        .accessibility_label("Latency")
                        .value(latency)
                        .unit("ms"),
                )
        }))
}

#[cfg(test)]
mod tests {
    use saseon::TestAppContext;

    use super::super::Part;
    use super::super::tests::{open, reaches_nothing};

    #[saseon::test]
    fn a_value_takes_no_focus(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::Readout, "readout");
        assert!(reaches_nothing(&mut window));
    }
}
