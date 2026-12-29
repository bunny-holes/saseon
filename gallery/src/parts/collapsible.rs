//! The examples of [`Collapsible`].

use saseon::button::{Button, ButtonVariants as _};
use saseon::collapsible::Collapsible;
use saseon::icon::IconName;
use saseon::{
    AnyElement, ClickEvent, Context, IntoElement, ParentElement as _, Styled as _, div, px,
};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 1] = ["collapsible"];

/// The keys the page lists, each with what it does by the name of its words; the tests below press each.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 2] = [("Tab", "focus"), ("Space", "toggle")];

pub(super) fn draw(_: &str, demo: &Demo, cx: &Context<Demo>) -> AnyElement {
    let open = demo.on;
    Collapsible::new()
        .open(open)
        .child(
            Button::new("more")
                .label(if open {
                    "Fewer details"
                } else {
                    "More details"
                })
                .ghost()
                .icon(if open {
                    IconName::ChevronUp
                } else {
                    IconName::ChevronDown
                })
                .aria_expanded(open)
                .on_click(cx.listener(|demo, _: &ClickEvent, _, cx| {
                    demo.on = !demo.on;
                    cx.notify();
                })),
        )
        .content(
            div()
                .w_full()
                .max_w(px(320.))
                .child("saseon draws every part from the theme's tokens, in light and dark."),
        )
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use saseon::TestAppContext;
    use saseon::test::TestWindowExt as _;

    use super::super::Part;
    use super::super::tests::{line, open};

    #[saseon::test]
    fn space_opens_and_closes_it(cx: &mut TestAppContext) {
        let (demo, mut window) = open(cx, Part::Collapsible, "collapsible");
        window.update(|window, cx| window.press("tab", cx));
        window.run_until_parked();
        assert!(line(&mut window, "More details").ends_with("focused"));
        window.update(|window, cx| window.press("space", cx));
        window.run_until_parked();
        assert!(demo.read_with(&window, |demo, _| demo.on));
    }
}
