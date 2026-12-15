//! The examples of [`Slider`].

use gpui::{AnyElement, Context, IntoElement, ParentElement as _, Styled as _, div, px};
use saseon::Disableable as _;
use saseon::slider::{Slide, Slider};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 3] = ["slider", "steps", "disabled"];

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

/// How an example starts: a quarter along, or most of the way in steps.
pub(super) fn start(example: &str, demo: &mut Demo) {
    demo.value = if example == "steps" { 0.7 } else { 0.25 };
}

pub(super) fn draw(example: &str, demo: &Demo, cx: &Context<Demo>) -> AnyElement {
    match example {
        "steps" => steps(demo, cx).into_any_element(),
        "disabled" => disabled().into_any_element(),
        _ => slider(demo, cx).into_any_element(),
    }
}

fn slider(demo: &Demo, cx: &Context<Demo>) -> impl IntoElement {
    div().w(px(320.)).child(
        Slider::new("seek", "Position")
            .value(demo.value)
            .reach(0.6)
            .on_change(cx.listener(|demo, slide: &Slide, _, cx| {
                demo.value = slide.value;
                cx.notify();
            })),
    )
}

fn steps(demo: &Demo, cx: &Context<Demo>) -> impl IntoElement {
    div().w(px(160.)).child(
        Slider::new("volume", "Volume")
            .value(demo.value)
            .step(0.1)
            .on_change(cx.listener(|demo, slide: &Slide, _, cx| {
                demo.value = slide.value;
                cx.notify();
            })),
    )
}

fn disabled() -> impl IntoElement {
    div().w(px(320.)).child(
        Slider::new("disabled", "Position")
            .value(0.4)
            .on_change(|_, _, _| {})
            .disabled(true),
    )
}

#[cfg(test)]
mod tests {
    use gpui::{TestAppContext, VisualTestContext};
    use saseon::test::TestWindowExt as _;

    use super::super::Part;
    use super::super::tests::{line, open};

    #[gpui::test]
    fn tab_reaches_it_and_the_keys_move_it_by_steps_and_to_the_ends(cx: &mut TestAppContext) {
        let (demo, mut window) = open(cx, Part::Slider, "steps");
        let press = |window: &mut VisualTestContext, key: &str| {
            window.update(|window, cx| window.press(key, cx));
            window.run_until_parked();
            demo.read_with(window, |demo, _| (demo.value * 100.).round() / 100.)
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

    #[gpui::test]
    fn a_disabled_slider_is_out_of_the_tab_order_with_nothing_to_do(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::Slider, "disabled");
        window.simulate_keystrokes("tab");
        let slider = line(&mut window, "Position");
        assert!(!slider.ends_with("focused"), "{slider}");
        assert!(!slider.contains("on_action"), "nothing to do: {slider}");
    }
}
