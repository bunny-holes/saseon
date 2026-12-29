//! The examples of [`Lamp`].

use saseon::Sizable as _;
use saseon::component::Size;
use saseon::lamp::{Lamp, LampState};
use saseon::space::Space;
use saseon::styled::ThemeStyled as _;
use saseon::{AnyElement, Context, IntoElement, ParentElement as _, Styled as _, div};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 3] = ["lamp", "rings", "sizes"];

/// The keys the page lists: none, as a lamp takes no focus; the test below shows it.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 0] = [];

pub(super) fn draw(example: &str, _: &Demo, _: &Context<Demo>) -> AnyElement {
    match example {
        "rings" => rings().into_any_element(),
        "sizes" => sizes().into_any_element(),
        _ => lamp().into_any_element(),
    }
}

/// A lamp in every state, each with its word.
fn states() -> [Lamp; 6] {
    [
        Lamp::new("on", LampState::On, "Connected"),
        Lamp::new("waiting", LampState::Waiting, "Waiting for an answer"),
        Lamp::new("away", LampState::Away, "Offline"),
        Lamp::new("new", LampState::New, "Found nearby"),
        Lamp::new("failed", LampState::Failed, "Could not connect"),
        Lamp::new("off", LampState::Off, "Switched off"),
    ]
}

fn lamp() -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap_by(Space::Gap)
        .children(states())
}

fn rings() -> impl IntoElement {
    div()
        .flex()
        .gap_by(Space::Inset)
        .children(states().map(|lamp| lamp.ring_only().with_size(Size::Large)))
}

fn sizes() -> impl IntoElement {
    let sizes = [
        ("small", Size::Small),
        ("medium", Size::Medium),
        ("large", Size::Large),
    ];
    div()
        .flex()
        .items_center()
        .gap_by(Space::Section)
        .children(sizes.map(|(id, size)| Lamp::new(id, LampState::On, "Connected").with_size(size)))
}

#[cfg(test)]
mod tests {
    use saseon::TestAppContext;

    use super::super::Part;
    use super::super::tests::{open, reaches_nothing};

    #[saseon::test]
    fn a_lamp_takes_no_focus(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::Lamp, "lamp");
        assert!(reaches_nothing(&mut window));
    }
}
