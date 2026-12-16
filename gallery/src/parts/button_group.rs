//! The examples of [`ButtonGroup`].

use gpui::{AnyElement, Context, IntoElement};
use saseon::Selectable as _;
use saseon::button::{Button, ButtonGroup};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 2] = ["button-group", "multiple"];

/// The keys the page lists, each with what it does by the name of its words; the tests below press each.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 2] = [("Tab", "focus"), ("Space", "press")];

pub(super) fn draw(example: &str, demo: &Demo, cx: &Context<Demo>) -> AnyElement {
    let multiple = example == "multiple";
    let names: &[&str] = if multiple {
        &["Bold", "Italic", "Underline"]
    } else {
        &["Day", "Week", "Month"]
    };
    ButtonGroup::new(example.to_owned())
        .multiple(multiple)
        .children(
            names
                .iter()
                .enumerate()
                .map(|(ix, name)| Button::new(*name, *name).selected(demo.chosen & (1 << ix) != 0)),
        )
        .on_click(cx.listener(|demo, pressed: &Vec<usize>, _, cx| {
            demo.chosen = pressed.iter().fold(0, |mask, ix| mask | (1 << ix));
            cx.notify();
        }))
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;
    use saseon::test::TestWindowExt as _;

    use super::super::Part;
    use super::super::tests::{line, open};

    #[gpui::test]
    fn space_chooses_the_focused_button(cx: &mut TestAppContext) {
        let (demo, mut window) = open(cx, Part::ButtonGroup, "button-group");
        window.update(|window, cx| window.press("tab", cx));
        window.update(|window, cx| window.press("tab", cx));
        window.run_until_parked();
        assert!(line(&mut window, "Week").ends_with("focused"));
        window.update(|window, cx| window.press("space", cx));
        window.run_until_parked();
        assert_eq!(demo.read_with(&window, |demo, _| demo.chosen), 0b10);
    }
}
