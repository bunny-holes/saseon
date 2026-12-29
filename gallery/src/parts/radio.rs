//! The examples of [`Radio`] and [`RadioGroup`].

use saseon::Disableable as _;
use saseon::radio::{Radio, RadioGroup};
use saseon::{AnyElement, Context, IntoElement};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 4] = ["radio-group", "column", "one-disabled", "disabled"];

/// The keys the page lists, each with what it does by the name of its words; the tests below press each.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 3] = [
    ("Tab", "focus_chosen"),
    ("→ ↓", "next_radio"),
    ("← ↑", "previous_radio"),
];

/// How an example starts: the second chosen, where one is disabled.
pub(super) fn start(example: &str, demo: &mut Demo) {
    demo.chosen = usize::from(example == "one-disabled");
}

pub(super) fn draw(example: &str, demo: &Demo, cx: &Context<Demo>) -> AnyElement {
    match example {
        "column" => column(demo, cx).into_any_element(),
        "one-disabled" => one_disabled(demo, cx).into_any_element(),
        "disabled" => disabled().into_any_element(),
        _ => radio_group(demo, cx).into_any_element(),
    }
}

fn radio_group(demo: &Demo, cx: &Context<Demo>) -> impl IntoElement {
    RadioGroup::horizontal("columns")
        .accessibility_label("Columns")
        .child(Radio::new("one").label("One"))
        .child(Radio::new("two").label("Two"))
        .child(Radio::new("three").label("Three"))
        .selected_index(Some(demo.chosen))
        .on_click(cx.listener(|demo, at: &usize, _, cx| {
            demo.chosen = *at;
            cx.notify();
        }))
}

fn column(demo: &Demo, cx: &Context<Demo>) -> impl IntoElement {
    RadioGroup::new("quality")
        .accessibility_label("Quality")
        .child(Radio::new("auto").label("Auto"))
        .child(Radio::new("high").label("High"))
        .child(Radio::new("low").label("Low"))
        .selected_index(Some(demo.chosen))
        .on_click(cx.listener(|demo, at: &usize, _, cx| {
            demo.chosen = *at;
            cx.notify();
        }))
}

fn one_disabled(demo: &Demo, cx: &Context<Demo>) -> impl IntoElement {
    RadioGroup::horizontal("size")
        .accessibility_label("Size")
        .child(Radio::new("small").label("Small"))
        .child(Radio::new("medium").label("Medium"))
        .child(Radio::new("large").label("Large").disabled(true))
        .selected_index(Some(demo.chosen))
        .on_click(cx.listener(|demo, at: &usize, _, cx| {
            demo.chosen = *at;
            cx.notify();
        }))
}

fn disabled() -> impl IntoElement {
    RadioGroup::horizontal("look")
        .accessibility_label("Look")
        .child(Radio::new("light").label("Light"))
        .child(Radio::new("dark").label("Dark"))
        .selected_index(Some(0))
        .disabled(true)
}

#[cfg(test)]
mod tests {
    use saseon::test::TestWindowExt as _;
    use saseon::{TestAppContext, VisualTestContext};

    use super::super::Part;
    use super::super::tests::open;

    fn checked(window: &mut VisualTestContext, id: &'static str) -> Option<bool> {
        window.update(|window, _| window.find(id)).checked()
    }

    #[saseon::test]
    fn tab_reaches_the_chosen_radio_and_the_arrows_choose(cx: &mut TestAppContext) {
        let (demo, mut window) = open(cx, Part::Radio, "one-disabled");
        // Tab: the chosen radio, Medium, not the first.
        window.simulate_keystrokes("tab");
        assert_eq!(
            window.update(|window, _| window.find("medium")).focused(),
            Some(true)
        );
        // → and ↓ choose the next, passing the disabled one by, round from the last.
        window.simulate_keystrokes("right");
        window.run_until_parked();
        assert_eq!(checked(&mut window, "small"), Some(true));
        window.simulate_keystrokes("down");
        window.run_until_parked();
        assert_eq!(checked(&mut window, "medium"), Some(true));
        // ← and ↑ choose the one before, round from the first.
        window.simulate_keystrokes("left");
        window.run_until_parked();
        assert_eq!(checked(&mut window, "small"), Some(true));
        window.simulate_keystrokes("up");
        window.run_until_parked();
        assert_eq!(checked(&mut window, "medium"), Some(true));
        assert_eq!(checked(&mut window, "large"), Some(false));
        assert_eq!(demo.read_with(&window, |demo, _| demo.chosen), 1);
    }

    #[saseon::test]
    fn a_disabled_group_is_out_of_the_tab_order(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::Radio, "disabled");
        window.simulate_keystrokes("tab");
        let light = window.update(|window, _| window.find("light"));
        assert_ne!(light.focused(), Some(true));
        assert_eq!(light.disabled(), Some(true));
    }
}
