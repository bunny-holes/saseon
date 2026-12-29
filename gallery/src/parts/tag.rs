//! The examples of [`Tag`].

use saseon::Sizable as _;
use saseon::tag::Tag;
use saseon::{AnyElement, Context, IntoElement, ParentElement as _};

use super::{Demo, row};

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 3] = ["tag", "outline", "small"];

/// The keys the page lists: none, as a tag takes no focus; the test below shows it.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 0] = [];

pub(super) fn draw(example: &str, _: &Demo, _: &Context<Demo>) -> AnyElement {
    match example {
        "outline" => outline().into_any_element(),
        "small" => small().into_any_element(),
        _ => tag().into_any_element(),
    }
}

fn tag() -> impl IntoElement {
    row()
        .child(Tag::primary().accessibility_label("New").child("New"))
        .child(Tag::secondary().accessibility_label("Draft").child("Draft"))
        .child(Tag::success().accessibility_label("Synced").child("Synced"))
        .child(Tag::warning().accessibility_label("Stale").child("Stale"))
        .child(Tag::danger().accessibility_label("Failed").child("Failed"))
        .child(Tag::info().accessibility_label("Beta").child("Beta"))
}

fn outline() -> impl IntoElement {
    row()
        .child(
            Tag::primary()
                .outline()
                .accessibility_label("New")
                .child("New"),
        )
        .child(
            Tag::secondary()
                .outline()
                .accessibility_label("Draft")
                .child("Draft"),
        )
        .child(
            Tag::success()
                .outline()
                .accessibility_label("Synced")
                .child("Synced"),
        )
        .child(
            Tag::danger()
                .outline()
                .accessibility_label("Failed")
                .child("Failed"),
        )
}

fn small() -> impl IntoElement {
    row()
        .child(
            Tag::primary()
                .small()
                .accessibility_label("v0.6")
                .child("v0.6"),
        )
        .child(
            Tag::secondary()
                .small()
                .accessibility_label("MIT")
                .child("MIT"),
        )
}

#[cfg(test)]
mod tests {
    use saseon::TestAppContext;

    use super::super::Part;
    use saseon::test as snap;

    use super::super::tests::{open, reaches_nothing};

    #[saseon::test]
    fn a_tag_is_read_as_its_words_and_takes_no_focus(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::Tag, "tag");
        let tree = snap::a11y_tree(&mut window);
        assert!(
            tree.lines()
                .any(|line| line.trim() == "Label  value=Synced"),
            "{tree}"
        );
        assert!(reaches_nothing(&mut window));
    }
}
