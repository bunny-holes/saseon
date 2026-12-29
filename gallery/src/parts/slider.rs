//! The examples of [`Slider`].

use saseon::Disableable as _;
use saseon::slider::{Slider, SliderState};
use saseon::{
    AnyElement, AppContext as _, Context, Entity, IntoElement, ParentElement as _, Styled as _,
    div, px,
};

use super::{Demo, row};

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 5] = ["slider", "steps", "range", "vertical", "disabled"];

/// The keys the page lists, each with what it does by the name of its words; the tests below press each.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 6] = [
    ("Tab", "focus"),
    ("→ ↑", "step_up"),
    ("← ↓", "step_down"),
    ("Page Up", "ten_steps_up"),
    ("Page Down", "ten_steps_down"),
    ("Home End", "to_the_ends"),
];

/// Makes the example's value the first time it is drawn: a quarter along, most of the way in tenths, a span of a
/// hundred, or a level.
pub(super) fn prepare(example: &str, demo: &mut Demo, cx: &mut Context<Demo>) {
    if demo.slider.is_some() {
        return;
    }
    demo.slider = Some(cx.new(|_| {
        match example {
            "steps" => SliderState::new().max(1.).step(0.1).default_value(0.7),
            "range" => SliderState::new()
                .max(100.)
                .step(5.)
                .default_value((20., 70.)),
            "vertical" => SliderState::new().max(1.).step(0.1).default_value(0.6),
            "disabled" => SliderState::new().max(1.).step(0.05).default_value(0.4),
            _ => SliderState::new().max(1.).step(0.05).default_value(0.25),
        }
    }));
}

/// The example's value, made by [`prepare`] before it is drawn.
fn state(demo: &Demo) -> &Entity<SliderState> {
    demo.slider
        .as_ref()
        .expect("prepare makes the value before the example is drawn")
}

pub(super) fn draw(example: &str, demo: &Demo, _: &Context<Demo>) -> AnyElement {
    match example {
        "steps" => steps(demo).into_any_element(),
        "range" => range(demo).into_any_element(),
        "vertical" => vertical(demo).into_any_element(),
        "disabled" => disabled(demo).into_any_element(),
        _ => slider(demo).into_any_element(),
    }
}

fn slider(demo: &Demo) -> impl IntoElement {
    div().w_full().max_w(px(320.)).child(
        Slider::new(state(demo))
            .id("seek")
            .accessibility_label("Position")
            .reach(0.6),
    )
}

fn steps(demo: &Demo) -> impl IntoElement {
    div().w(px(160.)).child(
        Slider::new(state(demo))
            .id("volume")
            .accessibility_label("Volume"),
    )
}

fn range(demo: &Demo) -> impl IntoElement {
    div().w_full().max_w(px(320.)).child(
        Slider::new(state(demo))
            .id("price")
            .accessibility_label("Price"),
    )
}

fn vertical(demo: &Demo) -> impl IntoElement {
    row().h(px(160.)).child(
        Slider::new(state(demo))
            .id("level")
            .accessibility_label("Level")
            .vertical(),
    )
}

fn disabled(demo: &Demo) -> impl IntoElement {
    div().w_full().max_w(px(320.)).child(
        Slider::new(state(demo))
            .id("disabled")
            .accessibility_label("Position")
            .disabled(true),
    )
}

#[cfg(test)]
mod tests {
    use saseon::test::TestWindowExt as _;
    use saseon::{TestAppContext, VisualTestContext};

    use super::super::Part;
    use super::super::tests::{line, open};
    use super::state;

    #[saseon::test]
    fn tab_reaches_it_and_the_keys_move_it_by_steps_and_to_the_ends(cx: &mut TestAppContext) {
        let (demo, mut window) = open(cx, Part::Slider, "steps");
        let press = |window: &mut VisualTestContext, key: &str| {
            window.update(|window, cx| window.press(key, cx));
            window.run_until_parked();
            demo.read_with(window, |demo, cx| {
                (state(demo).read(cx).value().end() * 100.).round() / 100.
            })
        };
        // Tab
        window.simulate_keystrokes("tab");
        assert!(line(&mut window, "Volume").ends_with("focused"));
        // → ↑, ← ↓: a step
        assert_eq!(press(&mut window, "right"), 0.8);
        assert_eq!(press(&mut window, "up"), 0.9);
        assert_eq!(press(&mut window, "left"), 0.8);
        assert_eq!(press(&mut window, "down"), 0.7);
        // Page Down, Page Up: ten steps, as far as the ends
        assert_eq!(press(&mut window, "pagedown"), 0.);
        assert_eq!(press(&mut window, "pageup"), 1.);
        // Home, End
        assert_eq!(press(&mut window, "home"), 0.);
        assert_eq!(press(&mut window, "end"), 1.);
    }

    #[saseon::test]
    fn a_disabled_slider_is_out_of_the_tab_order_with_nothing_to_do(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::Slider, "disabled");
        window.simulate_keystrokes("tab");
        let slider = line(&mut window, "Position");
        assert!(!slider.ends_with("focused"), "{slider}");
        assert!(!slider.contains("on_action"), "nothing to do: {slider}");
    }
}
