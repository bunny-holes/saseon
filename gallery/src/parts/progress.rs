//! The examples of [`Progress`].

use saseon::progress::Progress;
use saseon::theme::Tone;
use saseon::{AnyElement, Context, IntoElement, ParentElement as _, Styled as _, div, px};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 4] = ["progress", "segments", "failed", "unknown"];

/// The keys the page lists: none, as a bar takes no focus; the test below shows it.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 0] = [];

pub(super) fn draw(example: &str, _: &Demo, _: &Context<Demo>) -> AnyElement {
    match example {
        "segments" => segments().into_any_element(),
        "failed" => failed().into_any_element(),
        "unknown" => unknown().into_any_element(),
        _ => progress().into_any_element(),
    }
}

fn progress() -> impl IntoElement {
    div().w_full().max_w(px(420.)).child(
        Progress::new("copy")
            .accessibility_label("Copy")
            .value(42.)
            .value_text("42%"),
    )
}

fn segments() -> impl IntoElement {
    div().w_full().max_w(px(420.)).child(
        Progress::new("files")
            .accessibility_label("Files")
            .value(37.5)
            .segments(8)
            .value_text("3 of 8 files"),
    )
}

fn failed() -> impl IntoElement {
    div().w_full().max_w(px(420.)).child(
        Progress::new("failed")
            .accessibility_label("Upload")
            .value(70.)
            .color(Tone::Error)
            .value_text("Failed"),
    )
}

fn unknown() -> impl IntoElement {
    div().w_full().max_w(px(420.)).child(
        Progress::new("waiting")
            .accessibility_label("Waiting")
            .loading(true),
    )
}

#[cfg(test)]
mod tests {
    use saseon::TestAppContext;

    use super::super::Part;
    use super::super::tests::{open, reaches_nothing};

    #[saseon::test]
    fn a_bar_takes_no_focus(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::Progress, "progress");
        assert!(reaches_nothing(&mut window));
    }
}
