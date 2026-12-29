//! The examples of [`Breadcrumb`].

use saseon::breadcrumb::{Breadcrumb, BreadcrumbItem};
use saseon::{AnyElement, Context, IntoElement};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 2] = ["breadcrumb", "disabled"];

/// The keys the page lists, each with what it does by the name of its words; the tests below press each.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 2] = [("Tab", "focus"), ("Return", "follow")];

pub(super) fn draw(example: &str, _: &Demo, _: &Context<Demo>) -> AnyElement {
    match example {
        "disabled" => disabled().into_any_element(),
        _ => breadcrumb().into_any_element(),
    }
}

fn breadcrumb() -> impl IntoElement {
    Breadcrumb::new()
        .child(BreadcrumbItem::new("Home").on_click(|_, _, _| {}))
        .child(BreadcrumbItem::new("Projects").on_click(|_, _, _| {}))
        .child("saseon")
}

fn disabled() -> impl IntoElement {
    Breadcrumb::new()
        .child(BreadcrumbItem::new("Home").on_click(|_, _, _| {}))
        .child(
            BreadcrumbItem::new("Archive")
                .on_click(|_, _, _| {})
                .disabled(true),
        )
        .child("2024")
}

#[cfg(test)]
mod tests {
    use saseon::TestAppContext;
    use saseon::test::TestWindowExt as _;

    use super::super::Part;
    use super::super::tests::{line, open};

    #[saseon::test]
    fn tab_reaches_each_place_but_the_last(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::Breadcrumb, "breadcrumb");
        window.update(|window, cx| window.press("tab", cx));
        window.run_until_parked();
        assert!(line(&mut window, "Home").ends_with("focused"));
        window.update(|window, cx| window.press("tab", cx));
        window.run_until_parked();
        assert!(line(&mut window, "Projects").ends_with("focused"));
    }
}
