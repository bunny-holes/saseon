//! The examples of [`Spinner`].

use saseon::spinner::Spinner;
use saseon::theme::Tone;
use saseon::{AnyElement, Context, IntoElement, ParentElement as _};
use saseon::{Sizable as _, component::Size};

use super::{Demo, row};

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 2] = ["spinner", "sizes"];

/// The keys the page lists: none, as a spinner takes no focus.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 0] = [];

pub(super) fn draw(example: &str, _: &Demo, _: &Context<Demo>) -> AnyElement {
    match example {
        "sizes" => sizes().into_any_element(),
        _ => spinner().into_any_element(),
    }
}

fn spinner() -> impl IntoElement {
    row()
        .child(Spinner::new().accessibility_label("Fetching the list"))
        .child(
            Spinner::new()
                .color(Tone::Signal)
                .accessibility_label("Sending"),
        )
}

fn sizes() -> impl IntoElement {
    row().children(
        [
            (Size::XSmall, "Extra small"),
            (Size::Small, "Small"),
            (Size::Medium, "Medium"),
            (Size::Large, "Large"),
        ]
        .map(|(size, name)| Spinner::new().with_size(size).accessibility_label(name)),
    )
}

#[cfg(test)]
mod tests {
    use saseon::TestAppContext;

    use super::super::Part;
    use super::super::tests::{open, reaches_nothing};

    #[saseon::test]
    fn a_spinner_takes_no_focus(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::Spinner, "spinner");
        assert!(reaches_nothing(&mut window));
    }
}
