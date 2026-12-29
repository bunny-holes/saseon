//! The examples of [`Pagination`].

use saseon::pagination::Pagination;
use saseon::{AnyElement, Context, IntoElement};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 2] = ["pagination", "compact"];

/// The keys the page lists, each with what it does by the name of its words; the tests below press each.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 2] = [("Tab", "focus"), ("Return", "go_to_page")];

/// The page shown first.
pub(super) fn start(_: &str, demo: &mut Demo) {
    demo.chosen = 6;
}

pub(super) fn draw(example: &str, demo: &Demo, cx: &Context<Demo>) -> AnyElement {
    let pagination = Pagination::new(example.to_owned())
        .current_page(demo.chosen)
        .total_pages(12)
        .on_click(cx.listener(|demo, page: &usize, _, cx| {
            demo.chosen = *page;
            cx.notify();
        }));
    if example == "compact" {
        pagination.compact().into_any_element()
    } else {
        pagination.into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use saseon::TestAppContext;
    use saseon::test::TestWindowExt as _;

    use super::super::Part;
    use super::super::tests::{line, open};

    #[saseon::test]
    fn return_goes_to_the_focused_page(cx: &mut TestAppContext) {
        let (demo, mut window) = open(cx, Part::Pagination, "pagination");
        window.update(|window, cx| window.press("tab", cx));
        window.update(|window, cx| window.press("tab", cx));
        window.run_until_parked();
        assert!(line(&mut window, "Page 1").ends_with("focused"));
        window.update(|window, cx| window.press("enter", cx));
        window.run_until_parked();
        assert_eq!(demo.read_with(&window, |demo, _| demo.chosen), 1);
    }
}
