//! The examples of [`Switch`].

use saseon::Disableable as _;
use saseon::icon::IconName;
use saseon::switch::Switch;
use saseon::{AnyElement, Context, IntoElement, ParentElement as _, Styled as _, div, px};

use super::{Demo, row};

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 3] = ["switch", "row", "disabled"];

/// The keys the page lists, each with what it does by the name of its words; the tests below press each.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 3] =
    [("Tab", "focus"), ("Space", "toggle"), ("Return", "toggle")];

/// How an example starts: on, in `row`.
pub(super) fn start(example: &str, demo: &mut Demo) {
    demo.on = example == "row";
}

pub(super) fn draw(example: &str, demo: &Demo, cx: &Context<Demo>) -> AnyElement {
    match example {
        "row" => with_a_label(demo, cx).into_any_element(),
        "disabled" => disabled().into_any_element(),
        _ => switch(demo, cx).into_any_element(),
    }
}

fn switch(demo: &Demo, cx: &Context<Demo>) -> impl IntoElement {
    Switch::new("sync")
        .accessibility_label("Sync")
        .checked(demo.on)
        .on_change(cx.listener(|demo, on: &bool, _, cx| {
            demo.on = *on;
            cx.notify();
        }))
}

fn with_a_label(demo: &Demo, cx: &Context<Demo>) -> impl IntoElement {
    div().w_full().max_w(px(320.)).child(
        Switch::new("keep")
            .label("Keep in sync")
            .icon(IconName::Link)
            .checked(demo.on)
            .on_change(cx.listener(|demo, on: &bool, _, cx| {
                demo.on = *on;
                cx.notify();
            })),
    )
}

fn disabled() -> impl IntoElement {
    row()
        .child(
            Switch::new("dimmed")
                .accessibility_label("Dimmed")
                .disabled(true),
        )
        .child(
            Switch::new("dimmed-on")
                .accessibility_label("Dimmed and on")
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
        let (demo, mut window) = open(cx, Part::Switch, "switch");
        // Tab
        window.simulate_keystrokes("tab");
        assert_eq!(
            window.update(|window, _| window.find("sync")).focused(),
            Some(true)
        );
        // Space
        window.update(|window, cx| window.press("space", cx));
        window.run_until_parked();
        assert!(demo.read_with(&window, |demo, _| demo.on));
        // Return
        window.update(|window, cx| window.press("enter", cx));
        window.run_until_parked();
        assert!(!demo.read_with(&window, |demo, _| demo.on));
    }

    #[saseon::test]
    fn a_disabled_switch_is_out_of_the_tab_order(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::Switch, "disabled");
        window.simulate_keystrokes("tab");
        let dimmed = window.update(|window, _| window.find("dimmed"));
        assert_ne!(dimmed.focused(), Some(true));
        assert_eq!(dimmed.disabled(), Some(true));
    }
}
