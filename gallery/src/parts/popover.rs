//! The examples of [`Popover`].

use saseon::button::{Button, ButtonVariants as _};
use saseon::popover::Popover;
use saseon::{AnyElement, Context, IntoElement, ParentElement as _, Styled as _, div, px};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 1] = ["popover"];

/// The keys the page lists, each with what it does by the name of its words; the tests below press each.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 3] = [
    ("Tab", "focus"),
    ("Return Space", "open_popover"),
    ("Escape", "close_popover"),
];

pub(super) fn draw(_: &str, _: &Demo, _: &Context<Demo>) -> AnyElement {
    Popover::new("share")
        .trigger(Button::new("share-button").label("Share"))
        .content(|_, _, _| {
            div()
                .w(px(240.))
                .flex()
                .flex_col()
                .gap(px(12.))
                .child("Anyone with the link can see this page.")
                .child(
                    Button::new("copy-link")
                        .label("Copy link")
                        .primary()
                        .on_click(|_, _, _| {}),
                )
        })
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use saseon::TestAppContext;
    use saseon::test::TestWindowExt as _;

    use super::super::Part;
    use super::super::tests::{line, open};

    #[saseon::test]
    fn return_opens_it_and_escape_closes_it(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::Popover, "popover");
        window.update(|window, cx| window.press("tab", cx));
        window.run_until_parked();
        assert!(line(&mut window, "Share").ends_with("focused"));
        window.update(|window, cx| window.press("enter", cx));
        window.run_until_parked();
        assert!(line(&mut window, "Share").contains("expanded=true"));
        window.update(|window, cx| window.press("escape", cx));
        window.run_until_parked();
        assert!(line(&mut window, "Share").contains("expanded=false"));
        window.update(|window, cx| window.press("space", cx));
        window.run_until_parked();
        assert!(line(&mut window, "Share").contains("expanded=true"));
    }
}
