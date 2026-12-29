//! The examples of [`CornerLabel`].

use saseon::ActiveTheme as _;
use saseon::corner_label::CornerLabel;
use saseon::draw::Corner;
use saseon::icon::IconName;
use saseon::theme::Fill;
use saseon::{AnyElement, Context, IntoElement, ParentElement as _, Styled as _, div, px};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 3] = ["corner-label", "filled", "icon"];

/// The keys the page lists: none, as a badge takes no focus; the test below shows it.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 0] = [];

pub(super) fn draw(example: &str, _: &Demo, cx: &Context<Demo>) -> AnyElement {
    match example {
        "filled" => filled(cx).into_any_element(),
        "icon" => icon(cx).into_any_element(),
        _ => corner_label(cx).into_any_element(),
    }
}

/// A picture a badge stands on.
fn picture(cx: &Context<Demo>) -> saseon::Div {
    div()
        .relative()
        .w(px(180.))
        .h(px(100.))
        .bg(cx.theme().panel2())
}

fn corner_label(cx: &Context<Demo>) -> impl IntoElement {
    picture(cx).child(CornerLabel::new("length", "12:04").corner(Corner::BottomRight))
}

fn filled(cx: &Context<Demo>) -> impl IntoElement {
    picture(cx).child(CornerLabel::new("state", "Waiting").fill(Fill::Warning))
}

fn icon(cx: &Context<Demo>) -> impl IntoElement {
    picture(cx)
        .child(CornerLabel::icon_only("kept", IconName::Download, "Kept").corner(Corner::TopRight))
}

#[cfg(test)]
mod tests {
    use saseon::TestAppContext;

    use super::super::Part;
    use super::super::tests::{open, reaches_nothing};

    #[saseon::test]
    fn a_corner_label_takes_no_focus(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::CornerLabel, "corner-label");
        assert!(reaches_nothing(&mut window));
    }
}
