//! The examples of [`Badge`].

use gpui::{AnyElement, Context, IntoElement, ParentElement as _, Styled as _, div, px};
use saseon::ActiveTheme as _;
use saseon::badge::Badge;
use saseon::draw::Corner;
use saseon::icon::IconName;
use saseon::theme::Fill;

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 3] = ["badge", "filled", "icon"];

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
        _ => badge(cx).into_any_element(),
    }
}

/// A picture a badge stands on.
fn picture(cx: &Context<Demo>) -> gpui::Div {
    div()
        .relative()
        .w(px(180.))
        .h(px(100.))
        .bg(cx.theme().panel2())
}

fn badge(cx: &Context<Demo>) -> impl IntoElement {
    picture(cx).child(Badge::new("length", "12:04").corner(Corner::BottomRight))
}

fn filled(cx: &Context<Demo>) -> impl IntoElement {
    picture(cx).child(Badge::new("state", "Waiting").fill(Fill::Warning))
}

fn icon(cx: &Context<Demo>) -> impl IntoElement {
    picture(cx).child(Badge::icon_only("kept", IconName::Download, "Kept").corner(Corner::TopRight))
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;

    use super::super::Part;
    use super::super::tests::{open, reaches_nothing};

    #[gpui::test]
    fn a_badge_takes_no_focus(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::Badge, "badge");
        assert!(reaches_nothing(&mut window));
    }
}
