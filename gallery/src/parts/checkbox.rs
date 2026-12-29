//! The examples of [`Checkbox`].

use saseon::Disableable as _;
use saseon::checkbox::Checkbox;
use saseon::{AnyElement, Context, IntoElement, ParentElement as _};

use super::{Demo, row};

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 3] = ["checkbox", "checked", "disabled"];

/// The keys the page lists, each with what it does by the name of its words; the tests below press each.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 3] =
    [("Tab", "focus"), ("Space", "toggle"), ("Return", "toggle")];

/// How an example starts: checked, in `checked`.
pub(super) fn start(example: &str, demo: &mut Demo) {
    demo.on = example == "checked";
}

pub(super) fn draw(example: &str, demo: &Demo, cx: &Context<Demo>) -> AnyElement {
    match example {
        "checked" => checked(demo, cx).into_any_element(),
        "disabled" => disabled().into_any_element(),
        _ => checkbox(demo, cx).into_any_element(),
    }
}

fn checkbox(demo: &Demo, cx: &Context<Demo>) -> impl IntoElement {
    Checkbox::new("wrap")
        .label("Wrap lines")
        .checked(demo.on)
        .on_click(cx.listener(|demo, on: &bool, _, cx| {
            demo.on = *on;
            cx.notify();
        }))
}

fn checked(demo: &Demo, cx: &Context<Demo>) -> impl IntoElement {
    Checkbox::new("replace")
        .label("Replace the old one")
        .checked(demo.on)
        .on_click(cx.listener(|demo, on: &bool, _, cx| {
            demo.on = *on;
            cx.notify();
        }))
}

fn disabled() -> impl IntoElement {
    row()
        .child(Checkbox::new("off").label("Not now").disabled(true))
        .child(
            Checkbox::new("on")
                .label("Always on")
                .checked(true)
                .disabled(true),
        )
}

#[cfg(test)]
mod tests {
    use saseon::TestAppContext;
    use saseon::test::TestWindowExt as _;

    use super::super::Part;
    use super::super::tests::open;

    #[saseon::test]
    fn tab_reaches_it_and_space_and_return_turn_it(cx: &mut TestAppContext) {
        let (demo, mut window) = open(cx, Part::Checkbox, "checkbox");
        let checked = |window: &mut saseon::VisualTestContext| {
            window.update(|window, _| window.find("wrap")).checked()
        };
        // Tab
        window.simulate_keystrokes("tab");
        assert_eq!(
            window.update(|window, _| window.find("wrap")).focused(),
            Some(true)
        );
        // Space
        window.update(|window, cx| window.press("space", cx));
        window.run_until_parked();
        assert_eq!(checked(&mut window), Some(true));
        // Return
        window.update(|window, cx| window.press("enter", cx));
        window.run_until_parked();
        assert_eq!(checked(&mut window), Some(false));
        assert!(!demo.read_with(&window, |demo, _| demo.on));
    }

    #[saseon::test]
    fn a_disabled_checkbox_is_out_of_the_tab_order(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::Checkbox, "disabled");
        window.simulate_keystrokes("tab");
        let off = window.update(|window, _| window.find("off"));
        assert_ne!(off.focused(), Some(true));
        assert_eq!(off.disabled(), Some(true));
    }
}
