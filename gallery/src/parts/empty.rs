//! The examples of [`Empty`].

use saseon::button::{Button, ButtonVariants as _};
use saseon::empty::{
    Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyMediaVariant, EmptyTitle,
};
use saseon::icon::{Icon, IconName};
use saseon::{AnyElement, Context, IntoElement, ParentElement as _};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 2] = ["empty", "plain"];

/// The keys the page lists, each with what it does by the name of its words; the tests below press each.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 1] = [("Tab", "focus")];

pub(super) fn draw(example: &str, _: &Demo, _: &Context<Demo>) -> AnyElement {
    match example {
        "plain" => plain().into_any_element(),
        _ => empty().into_any_element(),
    }
}

fn empty() -> impl IntoElement {
    Empty::new()
        .header(
            EmptyHeader::new()
                .media(
                    EmptyMedia::new()
                        .with_variant(EmptyMediaVariant::Icon)
                        .child(
                            Icon::new(IconName::Inbox)
                                .id("inbox")
                                .accessibility_label("Inbox"),
                        ),
                )
                .title(
                    EmptyTitle::new()
                        .accessibility_label("No messages")
                        .child("No messages"),
                )
                .description(
                    EmptyDescription::new()
                        .accessibility_label("What comes in shows here.")
                        .child("What comes in shows here."),
                ),
        )
        .content(
            EmptyContent::new().child(
                Button::new("write")
                    .label("Write one")
                    .primary()
                    .on_click(|_, _, _| {}),
            ),
        )
}

fn plain() -> impl IntoElement {
    Empty::new().header(
        EmptyHeader::new().title(
            EmptyTitle::new()
                .accessibility_label("Nothing found")
                .child("Nothing found"),
        ),
    )
}

#[cfg(test)]
mod tests {
    use saseon::TestAppContext;
    use saseon::test::TestWindowExt as _;

    use super::super::Part;
    use super::super::tests::{line, open};

    #[saseon::test]
    fn tab_reaches_what_to_do(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::Empty, "empty");
        window.update(|window, cx| window.press("tab", cx));
        window.run_until_parked();
        assert!(line(&mut window, "Write one").ends_with("focused"));
    }
}
