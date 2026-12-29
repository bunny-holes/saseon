//! The examples of [`Link`].

use saseon::Disableable as _;
use saseon::a11y::static_text;
use saseon::link::Link;
use saseon::styled::ThemeStyled as _;
use saseon::text::Step;
use saseon::{AnyElement, Context, IntoElement, ParentElement as _, Styled as _, div, px};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 4] = ["link", "action", "tooltip", "disabled"];

/// The keys the page lists, each with what it does by the name of its words; the tests below press each.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 2] = [("Tab", "focus"), ("Return", "follow")];

pub(super) fn draw(example: &str, demo: &Demo, cx: &Context<Demo>) -> AnyElement {
    match example {
        "action" => action(demo, cx).into_any_element(),
        "tooltip" => tooltip().into_any_element(),
        "disabled" => disabled().into_any_element(),
        _ => link().into_any_element(),
    }
}

fn link() -> impl IntoElement {
    div()
        .flex()
        .gap(px(4.))
        .step(Step::Body)
        .child(static_text("read", "Read", div().child("Read")))
        .child(
            Link::new("guide")
                .label("the guide")
                .href("https://github.com/bunny-holes/saseon"),
        )
}

fn action(demo: &Demo, cx: &Context<Demo>) -> impl IntoElement {
    let said = match demo.presses {
        0 => "Not sent again yet".to_owned(),
        presses => format!("Sent again {presses} times"),
    };
    div()
        .flex()
        .gap(px(12.))
        .step(Step::Body)
        .child(
            Link::new("again")
                .label("Send again")
                .on_click(cx.listener(|demo, _, _, cx| {
                    demo.presses += 1;
                    cx.notify();
                })),
        )
        .child(static_text("said", said.clone(), div().child(said)))
}

fn tooltip() -> impl IntoElement {
    div().step(Step::Body).child(
        Link::new("tipped")
            .label("saseon.xiyo.dev")
            .tooltip("Open the homepage")
            .href("https://saseon.xiyo.dev"),
    )
}

fn disabled() -> impl IntoElement {
    div().step(Step::Body).child(
        Link::new("disabled")
            .label("the guide")
            .href("https://github.com/bunny-holes/saseon")
            .disabled(true),
    )
}

#[cfg(test)]
mod tests {
    use saseon::TestAppContext;
    use saseon::test::TestWindowExt as _;

    use super::super::Part;
    use super::super::tests::{line, open};

    #[saseon::test]
    fn tab_reaches_it_and_return_follows_it(cx: &mut TestAppContext) {
        let (demo, mut window) = open(cx, Part::Link, "action");
        // Tab
        window.simulate_keystrokes("tab");
        assert!(line(&mut window, "Send again").ends_with("focused"));
        // Return
        window.update(|window, cx| window.press("enter", cx));
        window.run_until_parked();
        assert_eq!(demo.read_with(&window, |demo, _| demo.presses), 1);
    }

    #[saseon::test]
    fn a_disabled_link_is_out_of_the_tab_order_with_nothing_to_do(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::Link, "disabled");
        window.simulate_keystrokes("tab");
        let link = line(&mut window, "the guide");
        assert!(!link.ends_with("focused"), "{link}");
        assert!(!link.contains("on_action"), "nothing to do: {link}");
    }
}
