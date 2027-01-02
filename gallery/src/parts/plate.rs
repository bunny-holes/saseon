//! The examples of [`Plate`].

use std::time::Duration;

use saseon::Sizable as _;
use saseon::button::{Button, ButtonVariants as _};
use saseon::draw::{Lift, Radius, plate as outline};
use saseon::icon::IconName;
use saseon::meter::Meter;
use saseon::plate::Plate;
use saseon::readout::Readout;
use saseon::space::Space;
use saseon::styled::ThemeStyled as _;
use saseon::text::Step;
use saseon::theme::{ActiveTheme as _, Fill};
use saseon::{AnyElement, Context, IntoElement, ParentElement as _, Styled as _, div, px};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 4] = ["plate", "fills", "low", "over"];

/// The keys the page lists: none, as a plate takes no focus itself; the test below shows it.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 0] = [];

pub(super) fn draw(example: &str, demo: &Demo, cx: &Context<Demo>) -> AnyElement {
    match example {
        "fills" => fills().into_any_element(),
        "low" => low().into_any_element(),
        "over" => over(cx).into_any_element(),
        _ => plate(demo, cx).into_any_element(),
    }
}

fn plate(demo: &Demo, cx: &Context<Demo>) -> impl IntoElement {
    let said = match demo.presses {
        0 => "Sharing with 3 of 4".to_owned(),
        presses => format!("Switched {presses} times"),
    };
    Plate::new("this", Fill::Accent)
        .accessibility_label("This computer")
        .w_full()
        .max_w(px(320.))
        .child(div().step(Step::Mono).child("This computer"))
        .child(div().step(Step::Banner).child("studio-mac"))
        .child(
            div()
                .mt(px(Space::Gap.px()))
                .flex()
                .flex_wrap()
                .items_end()
                .justify_between()
                .gap_by(Space::Near)
                .child(
                    div()
                        .child(div().step(Step::Body).child(said))
                        .child(div().step(Step::Mono).child("192.168.0.12")),
                )
                .child(
                    Button::dial("power", IconName::Power, "Power")
                        .large()
                        .tooltip("Hold to switch off")
                        .on_hold(
                            Duration::from_millis(800),
                            cx.listener(|demo, (): &(), _, cx| {
                                demo.presses += 1;
                                cx.notify();
                            }),
                        ),
                ),
        )
}

fn fills() -> impl IntoElement {
    let fills = [
        ("Plate", Fill::Plate),
        ("Success", Fill::Success),
        ("Warning", Fill::Warning),
        ("Error", Fill::Error),
    ];
    div()
        .flex()
        .flex_wrap()
        .gap_by(Space::Gap)
        .children(fills.map(|(name, fill)| {
            Plate::new(name, fill)
                .radius(Radius::Row)
                .w_full()
                .max_w(saseon::theme::unit(200.))
                .gap_by(Space::Gap)
                .child(div().step(Step::Name).child(name))
                .child(Meter::new(name).accessibility_label("Load").value(64.))
                .child(
                    div()
                        .flex()
                        .gap_by(Space::Near)
                        .child(Button::new(name).label("Look"))
                        .child(Button::new(format!("{name}-go")).label("Go").plate()),
                )
        }))
}

fn low() -> impl IntoElement {
    Plate::new("low", Fill::Accent)
        .radius(Radius::Row)
        .w_full()
        .max_w(px(320.))
        .child(
            Readout::new("latency")
                .label("Latency")
                .value("7.2")
                .unit("ms"),
        )
}

/// It stands over a drawing, sheets one behind the other, whose lines go on in its shadow.
fn over(cx: &Context<Demo>) -> impl IntoElement {
    let ink = cx.theme().ink();
    let sheets = (0..8_u8).map(move |at| {
        let along = px(f32::from(at) * 20.);
        div()
            .absolute()
            .left(along)
            .bottom(along)
            .w(px(180.))
            .h(px(100.))
            .child(outline(px(0.), None, Some(ink)))
    });
    div()
        .relative()
        .w_full()
        .max_w(px(320.))
        .h(px(240.))
        .overflow_hidden()
        .children(sheets)
        .child(
            Plate::new("over", Fill::Accent)
                .absolute()
                .top(px(Space::Section.px()))
                .left(px(Space::Section.px()))
                .right_0()
                .max_w(px(232.))
                .lift(Lift::Dialog)
                .gap_by(Space::Gap)
                .child(div().step(Step::Mono).child("Exploded view 1"))
                .child(div().step(Step::Banner).child("Module 04"))
                .child(Button::new("sheet").label("Open the sheet").plate()),
        )
}

#[cfg(test)]
mod tests {
    use saseon::TestAppContext;

    use super::super::Part;
    use super::super::tests::{line, open, reaches_nothing};

    #[saseon::test]
    fn a_plate_takes_no_focus_and_what_it_holds_does(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::Plate, "low");
        assert!(reaches_nothing(&mut window));
        let (_, mut window) = open(cx, Part::Plate, "plate");
        window.simulate_keystrokes("tab");
        assert!(line(&mut window, "Power").ends_with("focused"));
    }
}
