//! The examples of [`Toggle`].

use saseon::button::Toggle;
use saseon::icon::IconName;
use saseon::{AnyElement, Context, IntoElement, ParentElement as _};
use saseon::{Disableable as _, Sizable as _};

use super::{Demo, row};

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 4] = ["toggle", "icon", "small", "disabled"];

/// The keys the page lists, each with what it does by the name of its words; the tests below press each.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 3] =
    [("Tab", "focus"), ("Space", "toggle"), ("Return", "toggle")];

pub(super) fn draw(example: &str, demo: &Demo, cx: &Context<Demo>) -> AnyElement {
    match example {
        "icon" => icon(demo, cx).into_any_element(),
        "small" => small().into_any_element(),
        "disabled" => disabled().into_any_element(),
        _ => toggle(demo, cx).into_any_element(),
    }
}

fn toggle(demo: &Demo, cx: &Context<Demo>) -> impl IntoElement {
    Toggle::new("pin")
        .label("Pin")
        .checked(demo.on)
        .on_click(cx.listener(|demo, on: &bool, _, cx| {
            demo.on = *on;
            cx.notify();
        }))
}

fn icon(demo: &Demo, cx: &Context<Demo>) -> impl IntoElement {
    Toggle::new("star")
        .icon(if demo.on {
            IconName::StarFilled
        } else {
            IconName::Star
        })
        .tooltip("Star")
        .checked(demo.on)
        .on_click(cx.listener(|demo, on: &bool, _, cx| {
            demo.on = *on;
            cx.notify();
        }))
}

fn small() -> impl IntoElement {
    row()
        .child(Toggle::new("small").label("Pin").small())
        .child(Toggle::new("xsmall").label("Pin").xsmall().checked(true))
}

fn disabled() -> impl IntoElement {
    row()
        .child(Toggle::new("off").label("Pin").disabled(true))
        .child(Toggle::new("on").label("Pin").checked(true).disabled(true))
}

#[cfg(test)]
mod tests {
    use saseon::test::TestWindowExt as _;
    use saseon::{TestAppContext, VisualTestContext};

    use super::super::Part;
    use super::super::tests::open;

    #[saseon::test]
    fn tab_reaches_it_and_space_and_return_turn_it(cx: &mut TestAppContext) {
        let (demo, mut window) = open(cx, Part::Toggle, "toggle");
        let pin = |window: &mut VisualTestContext| window.update(|window, _| window.find("pin"));
        // Tab
        window.simulate_keystrokes("tab");
        assert_eq!(pin(&mut window).focused(), Some(true));
        // Space
        window.update(|window, cx| window.press("space", cx));
        window.run_until_parked();
        assert_eq!(pin(&mut window).checked(), Some(true));
        // Return
        window.update(|window, cx| window.press("enter", cx));
        window.run_until_parked();
        assert_eq!(pin(&mut window).checked(), Some(false));
        assert!(!demo.read_with(&window, |demo, _| demo.on));
    }

    #[saseon::test]
    fn a_disabled_toggle_is_out_of_the_tab_order(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::Toggle, "disabled");
        window.simulate_keystrokes("tab");
        let off = window.update(|window, _| window.find("off"));
        assert_ne!(off.focused(), Some(true));
        assert_eq!(off.disabled(), Some(true));
    }
}
