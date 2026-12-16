//! The examples of the scroll area.

use gpui::{
    AnyElement, Context, InteractiveElement as _, IntoElement, ParentElement as _, Styled as _,
    div, px,
};
use saseon::scroll::ScrollableElement as _;
use saseon::{ActiveTheme as _, styled::ThemeStyled as _, text::Step};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 2] = ["scroll", "both"];

/// The keys the page lists: none, as the area takes no focus of its own; one in it that does is scrolled into view.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 0] = [];

pub(super) fn draw(example: &str, _: &Demo, cx: &Context<Demo>) -> AnyElement {
    match example {
        "both" => both(cx).into_any_element(),
        _ => scroll(cx).into_any_element(),
    }
}

/// Twenty releases in a column that shows six of them.
fn scroll(cx: &Context<Demo>) -> impl IntoElement {
    let theme = cx.theme();
    div()
        .id("releases")
        .w(px(280.))
        .h(px(168.))
        .bg(theme.panel())
        .overflow_y_scrollbar()
        .children((1..=20).rev().map(|minor| {
            div()
                .h(px(28.))
                .px(px(12.))
                .flex()
                .items_center()
                .step(Step::Body)
                .text_color(theme.ink())
                .child(format!("Version 0.{minor}.0"))
        }))
}

/// A grid of cells wider and taller than the area, scrolled either way.
fn both(cx: &Context<Demo>) -> impl IntoElement {
    let theme = cx.theme();
    div()
        .id("grid")
        .w(px(280.))
        .h(px(168.))
        .bg(theme.panel())
        .overflow_scrollbar()
        .child(div().flex().flex_col().children((1..=12).map(|row| {
            div().flex().children((b'A'..=b'L').map(move |column| {
                div()
                    .w(px(56.))
                    .h(px(28.))
                    .flex_none()
                    .px(px(8.))
                    .flex()
                    .items_center()
                    .step(Step::Mono)
                    .text_color(theme.muted())
                    .child(format!("{}{row}", char::from(column)))
            }))
        })))
}
