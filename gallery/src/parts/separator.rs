//! The examples of [`Separator`].

use saseon::separator::Separator;
use saseon::{AnyElement, Context, IntoElement, ParentElement as _, Styled as _, div, px};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 3] = ["separator", "label", "vertical"];

/// The keys the page lists: none, as a line takes no focus.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 0] = [];

pub(super) fn draw(example: &str, _: &Demo, _: &Context<Demo>) -> AnyElement {
    match example {
        "label" => label().into_any_element(),
        "vertical" => vertical().into_any_element(),
        _ => separator().into_any_element(),
    }
}

fn column() -> saseon::Div {
    div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .w_full()
        .max_w(px(320.))
}

fn separator() -> impl IntoElement {
    column()
        .child("Above")
        .child(Separator::horizontal())
        .child("Below")
        .child(Separator::horizontal_dashed())
        .child("Further")
}

fn label() -> impl IntoElement {
    column().child(Separator::horizontal().label("Or"))
}

fn vertical() -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .h(px(24.))
        .gap(px(12.))
        .child("Blog")
        .child(Separator::vertical())
        .child("Docs")
        .child(Separator::vertical_dashed())
        .child("Source")
}

#[cfg(test)]
mod tests {
    use saseon::TestAppContext;

    use super::super::Part;
    use super::super::tests::{open, reaches_nothing};

    #[saseon::test]
    fn a_line_takes_no_focus(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::Separator, "label");
        assert!(reaches_nothing(&mut window));
    }
}
