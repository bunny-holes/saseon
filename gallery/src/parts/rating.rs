//! The examples of [`Rating`].

use gpui::{AnyElement, Context, IntoElement, ParentElement as _, Styled as _, div, px};
use saseon::rating::Rating;
use saseon::theme::Tone;
use saseon::{Disableable as _, Sizable as _};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 2] = ["rating", "sizes"];

/// The keys the page lists, each with what it does by the name of its words; the tests below press each.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 2] = [("Tab", "next_star"), ("Return Space", "set_rating")];

pub(super) fn draw(example: &str, _: &Demo, _: &Context<Demo>) -> AnyElement {
    match example {
        "sizes" => div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .child(Rating::new("small").small().value(2))
            .child(Rating::new("medium").value(3).color(Tone::Warning))
            .child(Rating::new("large").large().value(4))
            .child(Rating::new("off").value(4).disabled(true))
            .into_any_element(),
        _ => Rating::new("rating")
            .value(3)
            .accessibility_label("How was it")
            .into_any_element(),
    }
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;
    use saseon::test::TestWindowExt as _;

    use super::super::Part;
    use super::super::tests::{line, open};

    #[gpui::test]
    fn tab_reaches_a_star_and_space_sets_the_rating(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::Rating, "rating");
        for _ in 0..5 {
            window.update(|window, cx| window.press("tab", cx));
        }
        window.update(|window, cx| window.press("space", cx));
        window.run_until_parked();
        assert!(line(&mut window, "5 of 5").contains("toggled=True"));
        window.update(|window, cx| window.press("enter", cx));
        window.run_until_parked();
        assert!(line(&mut window, "5 of 5").contains("toggled=False"));
        assert!(line(&mut window, "4 of 5").contains("toggled=True"));
    }
}
