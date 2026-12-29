//! The examples of rich text.

use saseon::text::{SelectableText, TextView};
use saseon::{ActiveTheme as _, styled::ThemeStyled as _, text::Step};
use saseon::{AnyElement, Context, IntoElement, ParentElement as _, Styled as _, div, px};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 2] = ["markdown", "selectable"];

/// The keys the page lists: none, as the text takes no focus; a selection is made with the pointer.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 0] = [];

const NOTES: &str = "## Release notes\n\nThis release takes the *virtual list* and the **rich text** of the \
behaviour layer.\n\n- Rows made only in view\n- Markdown in `Step::Body`\n\nSee [the changelog](https://saseon.xiyo.dev).";

pub(super) fn draw(example: &str, _: &Demo, cx: &Context<Demo>) -> AnyElement {
    match example {
        "selectable" => selectable(cx).into_any_element(),
        _ => markdown(cx).into_any_element(),
    }
}

/// Release notes in Markdown: a heading, emphasis, a list, code and a link.
fn markdown(cx: &Context<Demo>) -> impl IntoElement {
    let theme = cx.theme();
    div()
        .w_full()
        .max_w(px(320.))
        .p(px(12.))
        .bg(theme.panel())
        .text_color(theme.ink())
        .step(Step::Body)
        .child(TextView::markdown("notes", NOTES).selectable(true))
}

/// Three lines in one run: a selection runs across them.
fn selectable(cx: &Context<Demo>) -> impl IntoElement {
    let theme = cx.theme();
    div()
        .w_full().max_w(px(320.))
        .p(px(12.))
        .bg(theme.panel())
        .text_color(theme.ink())
        .step(Step::Body)
        .child(SelectableText::new(
            "lines",
            "The first line of a document.\nA second, which a drag can reach.\nAnd a third, copied with the others.",
        ))
}
