//! The examples of [`Skeleton`].

use saseon::draw::{Chamfer, cut};
use saseon::skeleton::Skeleton;
use saseon::{AnyElement, Context, IntoElement, ParentElement as _, Styled as _, div, px};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 3] = ["skeleton", "card", "still"];

/// The keys the page lists: none, as a skeleton takes no focus; the test below shows it.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 0] = [];

pub(super) fn draw(example: &str, _: &Demo, _: &Context<Demo>) -> AnyElement {
    match example {
        "card" => card().into_any_element(),
        "still" => still().into_any_element(),
        _ => skeleton().into_any_element(),
    }
}

fn skeleton() -> impl IntoElement {
    div().w(px(180.)).h(px(64.)).child(
        Skeleton::new()
            .id("coming")
            .accessibility_label("Loading")
            .words("Loading"),
    )
}

fn card() -> impl IntoElement {
    div().w(px(180.)).h(px(64.)).child(
        Skeleton::new()
            .id("card")
            .accessibility_label("Loading")
            .cut(cut(Chamfer::Row)),
    )
}

fn still() -> impl IntoElement {
    div().w(px(180.)).h(px(64.)).child(
        Skeleton::new()
            .id("none")
            .accessibility_label("No picture")
            .words("None")
            .still(),
    )
}

#[cfg(test)]
mod tests {
    use saseon::TestAppContext;

    use super::super::Part;
    use super::super::tests::{open, reaches_nothing};

    #[saseon::test]
    fn a_skeleton_takes_no_focus(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::Skeleton, "skeleton");
        assert!(reaches_nothing(&mut window));
    }
}
