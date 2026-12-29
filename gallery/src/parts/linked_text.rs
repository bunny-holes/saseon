//! The examples of [`LinkedText`].

use saseon::ActiveTheme as _;
use saseon::a11y::static_text;
use saseon::linked_text::LinkedText;
use saseon::styled::ThemeStyled as _;
use saseon::text::Step;
use saseon::{AnyElement, Context, IntoElement, ParentElement as _, Styled as _, div, px};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 1] = ["linked-text"];

/// The keys the page lists, each with what it does by the name of its words; the tests below press each.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 3] = [
    ("Tab", "focus_part"),
    ("Return", "press"),
    ("Space", "press"),
];

pub(super) fn draw(_: &str, demo: &Demo, cx: &Context<Demo>) -> AnyElement {
    linked_text(demo, cx).into_any_element()
}

fn linked_text(demo: &Demo, cx: &Context<Demo>) -> impl IntoElement {
    let said = match demo.chosen {
        0 => "Press a time".to_owned(),
        at => format!("Pressed time {at}"),
    };
    div()
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(
            div().step(Step::Body).child(
                LinkedText::new("times", "The turn at 0:42, the end at 1:05")
                    .parts([12..16, 29..33])
                    .on_press(cx.listener(|demo, at: &usize, _, cx| {
                        demo.chosen = at + 1;
                        cx.notify();
                    })),
            ),
        )
        .child(static_text(
            "said",
            said.clone(),
            div()
                .step(Step::Small)
                .text_color(cx.theme().muted())
                .child(said),
        ))
}

#[cfg(test)]
mod tests {
    use saseon::test::TestWindowExt as _;
    use saseon::{TestAppContext, Window};

    use super::super::Part;
    use super::super::tests::open;

    #[saseon::test]
    fn tab_goes_from_part_to_part_and_return_and_space_press_it(cx: &mut TestAppContext) {
        let (demo, mut window) = open(cx, Part::LinkedText, "linked-text");
        // Tab, Return: the first part
        window.update(Window::focus_next);
        window.run_until_parked();
        window.update(|window, cx| window.press("enter", cx));
        window.run_until_parked();
        assert_eq!(demo.read_with(&window, |demo, _| demo.chosen), 1);
        // Tab, Space: the second
        window.update(Window::focus_next);
        window.run_until_parked();
        window.update(|window, cx| window.press("space", cx));
        window.run_until_parked();
        assert_eq!(demo.read_with(&window, |demo, _| demo.chosen), 2);
    }
}
