//! The examples of [`Label`].

use saseon::ActiveTheme as _;
use saseon::label::Label;
use saseon::{AnyElement, Context, IntoElement, Styled as _};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 6] = [
    "label",
    "title",
    "micro",
    "spaced",
    "secondary",
    "highlights",
];

/// The keys the page lists: none, as words take no focus; the test below shows it.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 0] = [];

pub(super) fn draw(example: &str, _: &Demo, cx: &Context<Demo>) -> AnyElement {
    match example {
        "title" => title().into_any_element(),
        "micro" => micro(cx).into_any_element(),
        "spaced" => spaced().into_any_element(),
        "secondary" => secondary().into_any_element(),
        "highlights" => highlights().into_any_element(),
        _ => label().into_any_element(),
    }
}

fn label() -> impl IntoElement {
    Label::new("Inter Tight sets what a window says.")
}

fn title() -> impl IntoElement {
    Label::title("Saseon")
}

fn micro(cx: &Context<Demo>) -> impl IntoElement {
    Label::micro("SMALL, SPACED, MONO").text_color(cx.theme().ink())
}

fn spaced() -> impl IntoElement {
    Label::new("Letters set apart").letter_spacing(0.12)
}

fn secondary() -> impl IntoElement {
    Label::new("Inter Tight").secondary("Variable, 100 to 900")
}

fn highlights() -> impl IntoElement {
    Label::new("Line, outline, underline").highlights("line")
}

#[cfg(test)]
mod tests {
    use saseon::TestAppContext;

    use super::super::Part;
    use super::super::tests::{open, reaches_nothing};

    #[saseon::test]
    fn a_label_takes_no_focus(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::Label, "label");
        assert!(reaches_nothing(&mut window));
    }
}
