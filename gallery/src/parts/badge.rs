//! The examples of [`Badge`].

use saseon::badge::Badge;
use saseon::button::Button;
use saseon::icon::IconName;
use saseon::theme::Fill;
use saseon::{AnyElement, Context, IntoElement, ParentElement as _};

use super::{Demo, row};

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 3] = ["badge", "dot", "icon"];

/// The keys the page lists: none of the badge's own, as it takes no focus; the test below shows it.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 0] = [];

pub(super) fn draw(example: &str, _: &Demo, _: &Context<Demo>) -> AnyElement {
    match example {
        "dot" => dot().into_any_element(),
        "icon" => icon().into_any_element(),
        _ => badge().into_any_element(),
    }
}

fn badge() -> impl IntoElement {
    row()
        .child(
            Badge::new()
                .count(3)
                .accessibility_label("3 unread")
                .child(Button::new("inbox").label("Inbox").outline()),
        )
        .child(
            Badge::new()
                .count(240)
                .accessibility_label("More than 99 waiting")
                .child(Button::new("queue").label("Queue").outline()),
        )
}

fn dot() -> impl IntoElement {
    row().child(
        Badge::new()
            .dot()
            .color(Fill::Accent)
            .accessibility_label("New")
            .child(Button::icon_only("updates", IconName::Download, "Updates").outline()),
    )
}

fn icon() -> impl IntoElement {
    row().child(
        Badge::new()
            .icon(IconName::Check)
            .color(Fill::Success)
            .accessibility_label("Kept")
            .child(Button::icon_only("folder", IconName::Folder, "Folder").outline()),
    )
}

#[cfg(test)]
mod tests {
    use saseon::TestAppContext;

    use super::super::Part;
    use saseon::test as snap;

    use super::super::tests::open;

    #[saseon::test]
    fn a_badge_is_read_by_what_it_counts(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::Badge, "badge");
        let tree = snap::a11y_tree(&mut window);
        assert!(
            tree.lines()
                .any(|line| line.trim() == "Label  value=\"3 unread\""),
            "{tree}"
        );
    }
}
